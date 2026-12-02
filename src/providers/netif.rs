//! Network throughput from `GetIfTable2` interface byte counters.
//! Deltas between samples; software and loopback interfaces excluded.

#![cfg(windows)]

use windows::Win32::Foundation::NO_ERROR;
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
};
use windows::Win32::NetworkManagement::Ndis::IF_OPER_STATUS;

const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24;
const IF_OPER_STATUS_UP: i32 = 1;

fn physical_and_up(interface_type: u32, status: IF_OPER_STATUS, flags: u8) -> bool {
    // The first MIB_IF_ROW2 flag is HardwareInterface.
    flags & 1 != 0
        && interface_type != IF_TYPE_SOFTWARE_LOOPBACK
        && status == IF_OPER_STATUS(IF_OPER_STATUS_UP)
}

#[derive(Clone, Copy, Debug)]
pub struct NetThroughput {
    /// Receive bytes/second across all physical interfaces.
    pub in_bps: f64,
    /// Transmit bytes/second across all physical interfaces.
    pub out_bps: f64,
    /// Wall-clock time of the counter sample used for this rate.
    pub sampled_at: std::time::SystemTime,
}

impl Default for NetThroughput {
    fn default() -> Self {
        Self {
            in_bps: 0.0,
            out_bps: 0.0,
            sampled_at: std::time::SystemTime::UNIX_EPOCH,
        }
    }
}

#[derive(Default)]
pub struct NetProvider {
    prev: Option<SystemCounters>,
    prev_at: Option<std::time::Instant>,
}

#[derive(Default)]
struct SystemCounters {
    entries: Vec<(usize, u64, u64)>, // (interface index, inOctets, outOctets)
}

fn snapshot() -> Result<SystemCounters, String> {
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        let status = GetIfTable2(&mut table);
        if status != NO_ERROR || table.is_null() {
            return Err(format!("GetIfTable2 failed with status {}", status.0));
        }
        let mut out = SystemCounters::default();
        let rows = std::ptr::addr_of!((*table).Table) as *const MIB_IF_ROW2;
        let slice = std::slice::from_raw_parts(rows, (*table).NumEntries as usize);
        for row in slice {
            if physical_and_up(
                row.Type,
                row.OperStatus,
                row.InterfaceAndOperStatusFlags._bitfield,
            ) {
                out.entries
                    .push((row.InterfaceIndex as usize, row.InOctets, row.OutOctets));
            }
        }
        FreeMibTable(table.cast());
        Ok(out)
    }
}

impl NetProvider {
    pub fn new() -> Self {
        NetProvider::default()
    }

    /// A period with no consumer is unobserved, not a long sampling interval.
    pub fn reset(&mut self) {
        self.prev = None;
        self.prev_at = None;
    }

    /// Sample throughput. `Ok(None)` means a baseline was captured but no
    /// rate exists yet; a real idle delta is `Ok(Some(0, 0))`.
    pub fn update(&mut self) -> Result<Option<NetThroughput>, String> {
        self.update_from(
            snapshot(),
            std::time::Instant::now(),
            std::time::SystemTime::now(),
        )
    }

    fn update_from(
        &mut self,
        current: Result<SystemCounters, String>,
        now: std::time::Instant,
        sampled_at: std::time::SystemTime,
    ) -> Result<Option<NetThroughput>, String> {
        let current = match current {
            Ok(current) => current,
            Err(error) => {
                self.prev = None;
                self.prev_at = None;
                return Err(error);
            }
        };
        let Some(prev) = self.prev.take() else {
            self.prev = Some(current);
            self.prev_at = Some(now);
            return Ok(None);
        };
        let elapsed = now
            .duration_since(self.prev_at.unwrap_or(now))
            .as_secs_f64();
        self.prev_at = Some(now);
        let mut result = NetThroughput {
            sampled_at,
            ..Default::default()
        };
        if elapsed <= 0.0 {
            self.prev = Some(current);
            return Ok(Some(result));
        }
        for (luid, in_octets, out_octets) in &current.entries {
            if let Some((_, p_in, p_out)) =
                prev.entries.iter().find(|(p_luid, _, _)| p_luid == luid)
            {
                // Counter wrap: saturating delta.
                let d_in = in_octets.saturating_sub(*p_in);
                let d_out = out_octets.saturating_sub(*p_out);
                result.in_bps += d_in as f64 / elapsed;
                result.out_bps += d_out as f64 / elapsed;
            }
        }
        self.prev = Some(current);
        Ok(Some(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_active_physical_interfaces_contribute() {
        let up = IF_OPER_STATUS(IF_OPER_STATUS_UP);
        assert!(physical_and_up(6, up, 1)); // Ethernet
        assert!(!physical_and_up(131, up, 0)); // Tunnel
        assert!(!physical_and_up(IF_TYPE_SOFTWARE_LOOPBACK, up, 1));
        assert!(!physical_and_up(6, IF_OPER_STATUS(2), 1)); // Down
    }

    #[test]
    fn failure_clears_baseline_and_recovery_requires_a_new_interval() {
        let mut p = NetProvider::new();
        let now = std::time::Instant::now();
        let counters = |in_octets, out_octets| SystemCounters {
            entries: vec![(1, in_octets, out_octets)],
        };
        let sampled_at = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(10);
        assert!(p
            .update_from(Ok(counters(100, 200)), now, sampled_at)
            .unwrap()
            .is_none());
        let n = p
            .update_from(
                Ok(counters(100, 200)),
                now + std::time::Duration::from_secs(1),
                sampled_at + std::time::Duration::from_secs(1),
            )
            .unwrap()
            .unwrap();
        assert_eq!(n.in_bps, 0.0);
        assert_eq!(n.out_bps, 0.0);
        assert_eq!(n.sampled_at, sampled_at + std::time::Duration::from_secs(1));
        assert!(p
            .update_from(
                Err("failed".into()),
                now + std::time::Duration::from_secs(2),
                sampled_at + std::time::Duration::from_secs(2),
            )
            .is_err());
        assert!(p.prev.is_none());
        assert!(p.prev_at.is_none());

        assert!(p
            .update_from(
                Ok(counters(10_000, 20_000)),
                now + std::time::Duration::from_secs(3),
                sampled_at + std::time::Duration::from_secs(3),
            )
            .unwrap()
            .is_none());
        let recovered = p
            .update_from(
                Ok(counters(10_100, 20_200)),
                now + std::time::Duration::from_secs(4),
                sampled_at + std::time::Duration::from_secs(4),
            )
            .unwrap()
            .unwrap();
        assert_eq!(recovered.in_bps, 100.0);
        assert_eq!(recovered.out_bps, 200.0);
        assert_eq!(
            recovered.sampled_at,
            sampled_at + std::time::Duration::from_secs(4)
        );
    }
    #[test]
    fn inactive_interval_is_not_reported_as_current_throughput() {
        let mut provider = NetProvider::new();
        let t = std::time::Instant::now();
        let wall = std::time::SystemTime::UNIX_EPOCH;
        let counters = |n| {
            Ok(SystemCounters {
                entries: vec![(1, n, n)],
            })
        };
        assert!(provider
            .update_from(counters(0), t, wall)
            .unwrap()
            .is_none());
        assert!(provider
            .update_from(counters(100), t + std::time::Duration::from_secs(1), wall)
            .unwrap()
            .is_some());
        provider.reset();
        assert!(provider
            .update_from(
                counters(600_000_100),
                t + std::time::Duration::from_secs(61),
                wall
            )
            .unwrap()
            .is_none());
        let resumed = provider
            .update_from(
                counters(600_000_100),
                t + std::time::Duration::from_secs(62),
                wall,
            )
            .unwrap()
            .unwrap();
        assert_eq!(resumed.in_bps, 0.0);
        assert_eq!(resumed.out_bps, 0.0);
    }
}
