use std::ffi::c_void;
use std::mem::{size_of, size_of_val};

use windows::core::{s, w};
use windows::Win32::Foundation::{
    STATUS_BUFFER_TOO_SMALL, STATUS_INFO_LENGTH_MISMATCH, STATUS_INVALID_INFO_CLASS,
    STATUS_NOT_IMPLEMENTED, STATUS_SUCCESS,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

use super::{lcore_name, lcore_pid};

// Available starting with Windows 11 build 26100.4770. Resolve it at run time
// and keep Toolhelp for systems without this information class.
const SYSTEM_BASIC_PROCESS_INFORMATION: u32 = 252;
const MAX_WORDS: usize = 4 * 1024 * 1024 / size_of::<u64>();
const AMBIGUOUS: &str = "multiple running LCore.exe processes make SDK selection ambiguous";
const INVALID: &str = "invalid Windows basic process census";
type Query = unsafe extern "system" fn(u32, *mut c_void, u32, *mut u32) -> i32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Identity {
    pid: usize,
    sequence: u64,
}

#[repr(C)]
struct Entry {
    next: u32,
    pid: usize,
    parent: usize,
    sequence: u64,
    name_bytes: u16,
    name_capacity: u16,
    name_address: usize,
}

struct Census {
    query: Query,
    buffer: Vec<u64>,
}

enum Observation {
    Unsupported,
    Owner(Option<Identity>),
}

impl Census {
    fn resolve() -> Result<Option<Self>, String> {
        let library = unsafe { GetModuleHandleW(w!("ntdll.dll")) }
            .map_err(|error| format!("find Windows basic process census: {error}"))?;
        Ok(
            unsafe { GetProcAddress(library, s!("NtQuerySystemInformation")) }.map(|query| Self {
                // The export uses the NtQuerySystemInformation signature with a 32-bit NTSTATUS.
                query: unsafe {
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, Query>(query)
                },
                buffer: vec![0; 4096],
            }),
        )
    }

    fn observe(&mut self) -> Result<Observation, String> {
        loop {
            let mut written = 0;
            let bytes = size_of_val(self.buffer.as_slice());
            let status = unsafe {
                (self.query)(
                    SYSTEM_BASIC_PROCESS_INFORMATION,
                    self.buffer.as_mut_ptr().cast(),
                    bytes as u32,
                    &mut written,
                )
            };
            match status {
                status if status == STATUS_SUCCESS.0 => {
                    let written = written as usize;
                    if written > bytes {
                        return Err(INVALID.into());
                    }
                    // The buffer is initialized and Windows reports the length of this result.
                    let data =
                        unsafe { std::slice::from_raw_parts(self.buffer.as_ptr().cast(), written) };
                    return read_owner(data)
                        .map(Observation::Owner)
                        .map_err(str::to_owned);
                }
                status
                    if status == STATUS_INVALID_INFO_CLASS.0
                        || status == STATUS_NOT_IMPLEMENTED.0 =>
                {
                    return Ok(Observation::Unsupported);
                }
                status
                    if status == STATUS_INFO_LENGTH_MISMATCH.0
                        || status == STATUS_BUFFER_TOO_SMALL.0 =>
                {
                    let required = (written as usize).div_ceil(size_of::<u64>());
                    let words = (self.buffer.len() * 2).max(required).min(MAX_WORDS);
                    if words <= self.buffer.len() || words < required {
                        return Err("Windows basic process census exceeds its buffer bound".into());
                    }
                    self.buffer.resize(words, 0);
                }
                _ => {
                    return Err(format!(
                        "Windows basic process census failed: {status:#010x}"
                    ))
                }
            }
        }
    }
}

fn read_owner(data: &[u8]) -> Result<Option<Identity>, &'static str> {
    let mut offset = 0;
    let mut owner = None;
    loop {
        let header = data
            .get(offset..offset + size_of::<Entry>())
            .ok_or(INVALID)?;
        // The C header has only integer fields; its layout does not rely on Rust references.
        let entry = unsafe { header.as_ptr().cast::<Entry>().read_unaligned() };
        let length = usize::from(entry.name_bytes);
        if length != 0 {
            let start = entry
                .name_address
                .checked_sub(data.as_ptr() as usize)
                .ok_or(INVALID)?;
            let end = start.checked_add(length).ok_or(INVALID)?;
            let name = data.get(start..end).ok_or(INVALID)?;
            if !length.is_multiple_of(2)
                || length > usize::from(entry.name_capacity)
                || !entry
                    .name_address
                    .is_multiple_of(std::mem::align_of::<u16>())
            {
                return Err(INVALID);
            }
            // Use the checked range in our allocation, never the address in the header.
            let units = unsafe { std::slice::from_raw_parts(name.as_ptr().cast(), length / 2) };
            if lcore_name(units)
                && owner
                    .replace(Identity {
                        pid: entry.pid,
                        sequence: entry.sequence,
                    })
                    .is_some()
            {
                return Err(AMBIGUOUS);
            }
        }
        let next = entry.next as usize;
        if next == 0 {
            return Ok(owner);
        }
        if next < size_of::<Entry>() {
            return Err(INVALID);
        }
        offset = offset
            .checked_add(next)
            .filter(|offset| *offset <= data.len())
            .ok_or(INVALID)?;
    }
}

pub(super) struct ConnectedOwner {
    pid: u32,
    basic: Option<(Identity, Census)>,
}

impl ConnectedOwner {
    pub(super) fn new(pid: u32) -> Result<Self, String> {
        if let Some(mut census) = Census::resolve()? {
            match census.observe()? {
                Observation::Owner(Some(expected)) if expected.pid == pid as usize => {
                    crate::log_info!("connected SDK owner census: basic process information");
                    return Ok(Self {
                        pid,
                        basic: Some((expected, census)),
                    });
                }
                Observation::Owner(_) => {
                    return Err("LCore.exe changed before SDK discovery".into())
                }
                Observation::Unsupported => {}
            }
        }
        crate::log_info!("connected SDK owner census: Toolhelp fallback");
        Ok(Self { pid, basic: None })
    }

    pub(super) fn changed(&mut self) -> Result<bool, String> {
        match &mut self.basic {
            Some((expected, census)) => match census.observe()? {
                Observation::Owner(owner) => Ok(owner != Some(*expected)),
                Observation::Unsupported => {
                    Err("Windows basic process census became unavailable".into())
                }
            },
            None => Ok(lcore_pid()? != Some(self.pid)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD_SIZE: usize = size_of::<Entry>() + 32;

    fn snapshot(records: &[(&str, usize, u64)]) -> Vec<u8> {
        let mut buffer = vec![0; records.len() * RECORD_SIZE];
        for (index, &(name, pid, sequence)) in records.iter().enumerate() {
            let end = records.len() - 1 == index;
            let start = index * RECORD_SIZE;
            let name_address = buffer.as_ptr() as usize + start + size_of::<Entry>();
            let name: Vec<u16> = name.encode_utf16().collect();
            let length = size_of_val(name.as_slice()) as u16;
            let entry = Entry {
                next: if end { 0 } else { RECORD_SIZE as u32 },
                pid,
                parent: 0,
                sequence,
                name_bytes: length,
                name_capacity: length,
                name_address,
            };
            unsafe {
                buffer
                    .as_mut_ptr()
                    .add(start)
                    .cast::<Entry>()
                    .write_unaligned(entry);
            }
            let name_bytes = &mut buffer[start + size_of::<Entry>()..start + RECORD_SIZE];
            for (dst, unit) in name_bytes.chunks_exact_mut(2).zip(name) {
                dst.copy_from_slice(&unit.to_ne_bytes());
            }
        }
        buffer
    }

    #[test]
    fn snapshot_distinguishes_absence_presence_replacement_and_ambiguity() {
        let original = Identity {
            pid: 18,
            sequence: 23,
        };
        assert_eq!(read_owner(&snapshot(&[("other.exe", 3, 10)])), Ok(None));
        assert_eq!(
            read_owner(&snapshot(&[("other.exe", 3, 10), ("LCore.Exe", 18, 23)])),
            Ok(Some(original))
        );
        assert_ne!(
            read_owner(&snapshot(&[("LCore.exe", 18, 24)])).unwrap(),
            Some(original),
            "PID reuse must not match the connected process"
        );
        assert_eq!(
            read_owner(&snapshot(&[("LCore.exe", 18, 23), ("lcore.exe", 45, 67)])),
            Err(AMBIGUOUS)
        );
    }

    #[test]
    fn malformed_snapshot_cannot_authorize_an_owner() {
        let mut data = snapshot(&[("LCore.exe", 18, 23)]);
        assert_eq!(read_owner(&data[..size_of::<Entry>()]), Err(INVALID));
        data[..4].copy_from_slice(&1u32.to_ne_bytes());
        assert_eq!(read_owner(&data), Err(INVALID));
    }

    #[test]
    fn compatibility_status_differs_from_a_failed_probe() {
        unsafe extern "system" fn unsupported(_: u32, _: *mut c_void, _: u32, _: *mut u32) -> i32 {
            STATUS_INVALID_INFO_CLASS.0
        }
        unsafe extern "system" fn failed(_: u32, _: *mut c_void, _: u32, _: *mut u32) -> i32 {
            windows::Win32::Foundation::STATUS_ACCESS_DENIED.0
        }
        let mut census = Census {
            query: unsupported,
            buffer: vec![0; 16],
        };
        assert!(matches!(census.observe(), Ok(Observation::Unsupported)));
        census.query = failed;
        assert!(census.observe().is_err());
    }
}
