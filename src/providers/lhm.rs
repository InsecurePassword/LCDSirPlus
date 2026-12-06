//! LibreHardwareMonitor sensor selection shared by the loopback HTTP client
//! and the bundled local collector.

#![cfg(windows)]
#![allow(dead_code)]

use std::{
    io::{BufRead, BufReader, Read, Write},
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant, SystemTime},
};

use crate::json::Json;

pub fn start_sign_in() -> i32 {
    use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;

    let Ok(exe) = std::env::current_exe() else {
        return 1;
    };
    let Some(root) = exe.parent() else {
        return 1;
    };
    let mut windows = [0u16; 260];
    let size = unsafe { GetWindowsDirectoryW(Some(&mut windows)) } as usize;
    if size == 0 || size >= windows.len() {
        return 1;
    }
    let system_root = String::from_utf16_lossy(&windows[..size]);
    let directory = root.join("thermal");
    // Do not let per-user environment variables configure the elevated CLR.
    Command::new(directory.join("LCDSirPlus.Thermal.exe"))
        .arg("--sign-in")
        .current_dir(&directory)
        .env_clear()
        .env("SystemRoot", &system_root)
        .env("WINDIR", system_root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()
        .and_then(|status| status.code())
        .unwrap_or(1)
}

#[derive(Clone, Debug, Default)]
pub struct Sensor {
    pub id: String,
    pub name: String,
    pub kind: String, // temperature | load | data | smalldata | throughput | ...
    pub value: f64,
    pub valid: bool,
    pub hardware_id: Arc<str>,
    pub hardware_type: Arc<str>, // cpu | gpu | memory | network | other
}

/// Flatten the LHM data.json tree into sensors with hardware context.
pub fn collect(doc: &Json) -> Vec<Sensor> {
    let mut out = Vec::new();
    collect_node(doc, None, None, &mut out);
    out
}

fn collect_node(
    node: &Json,
    inherited_id: Option<&Arc<str>>,
    inherited_type: Option<&Arc<str>>,
    out: &mut Vec<Sensor>,
) {
    let hardware_id = node
        .get("HardwareId")
        .and_then(|v| v.as_str())
        .map(Arc::<str>::from);
    let hardware_type = node
        .get("HardwareType")
        .and_then(|v| v.as_str())
        .map(|value| Arc::<str>::from(value.to_ascii_lowercase()));
    let hardware_id = hardware_id.as_ref().or(inherited_id);
    let hardware_type = hardware_type.as_ref().or(inherited_type);
    if let Some(sensor) = parse_leaf(node, hardware_id, hardware_type) {
        out.push(sensor);
    }
    if let Some(children) = node.get("Children").and_then(|c| c.as_arr()) {
        for child in children {
            collect_node(child, hardware_id, hardware_type, out);
        }
    }
}

fn parse_leaf(
    leaf: &Json,
    inherited_id: Option<&Arc<str>>,
    inherited_type: Option<&Arc<str>>,
) -> Option<Sensor> {
    let id = leaf
        .get("SensorId")
        .or_else(|| leaf.get("Path"))
        .and_then(|p| p.as_str())?
        .to_string();
    let name = leaf
        .get("Text")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();
    let segments: Vec<&str> = id.split('/').collect();
    // /<hardware>/<index>/<type>/<n>
    let hardware_type = match segments.get(1).copied().unwrap_or("") {
        "amdcpu" | "intelcpu" | "cpu" => "cpu",
        "gpu-nvidia" | "gpu-amd" | "gpu-intel" | "gpu" => "gpu",
        "ram" => "memory",
        "nic" => "network",
        _ => "other",
    };
    let kind = leaf
        .get("Type")
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| segments.get(3).copied().unwrap_or(""))
        .to_ascii_lowercase();
    let temperature = kind == "temperature";
    let raw = leaf.get("RawValue");
    let (value, valid) = if let Some(value) = raw.and_then(|value| value.as_f64()) {
        (value, value.is_finite())
    } else if let Some(value) = raw
        .and_then(|value| value.as_str())
        .filter(|_| temperature)
        .and_then(|value| {
            let parsed = value.trim().replace(',', ".").parse::<f64>().ok();
            let (formatted, valid) = parse_value(value, &id, true);
            parsed
                .filter(|value| value.is_finite())
                .or(valid.then_some(formatted))
        })
    {
        (value, true)
    } else {
        parse_value(
            leaf.get("Value").and_then(|v| v.as_str()).unwrap_or(""),
            &id,
            temperature,
        )
    };
    let hardware_id = inherited_id
        .filter(|id| !id.is_empty())
        .cloned()
        .unwrap_or_else(|| {
            format!(
                "/{}/{}",
                segments.get(1).copied().unwrap_or(""),
                segments.get(2).copied().unwrap_or("0")
            )
            .into()
        });
    Some(Sensor {
        id,
        name,
        kind,
        value,
        valid,
        hardware_id,
        hardware_type: inherited_type
            .filter(|kind| !kind.is_empty())
            .cloned()
            .unwrap_or_else(|| hardware_type.into()),
    })
}

/// Parse LHM's formatted value ("67.500 °C", "34.2 %", "12.3 GB") into a
/// plain f64. Data units are LHM's 1024-based KB/MB/GB/TB.
fn parse_value(text: &str, id: &str, temperature: bool) -> (f64, bool) {
    let text = text.trim();
    if text.is_empty() || text == "-" {
        return (0.0, false);
    }
    let mut end = 0usize;
    let bytes = text.as_bytes();
    while end < bytes.len()
        && (bytes[end].is_ascii_digit()
            || bytes[end] == b'.'
            || bytes[end] == b','
            || bytes[end] == b'-'
            || bytes[end] == b'+'
            || bytes[end] == b'e'
            || bytes[end] == b'E')
    {
        end += 1;
    }
    let number_text = text[..end].replace(',', ".");
    let Ok(value) = number_text.parse::<f64>() else {
        return (0.0, false);
    };
    let unit = text[end..].trim().to_lowercase();
    if temperature {
        let celsius = match unit.as_str() {
            "°c" | "c" => value,
            "°f" | "f" => (value - 32.0) * 5.0 / 9.0,
            _ => return (0.0, false),
        };
        return (celsius, celsius.is_finite());
    }
    let multiplier = if id.contains("/data/") || id.contains("/smalldata/") {
        match unit.as_str() {
            "kb" => 1024.0,
            "mb" => 1024.0 * 1024.0,
            "gb" => 1024.0 * 1024.0 * 1024.0,
            "tb" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
            _ => 1.0,
        }
    } else {
        1.0
    };
    (value * multiplier, true)
}

fn valid_temperature(value: f64) -> bool {
    value.is_finite() && (-50.0..=200.0).contains(&value)
}

/// One selection outcome with an exact failure reason when absent.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    pub cpu_temp: Option<Sensor>,
    pub gpu_temp: Option<Sensor>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ExtendedSelectors {
    pub vrm_temp: String,
    pub chipset_temp: String,
    pub motherboard_temp: String,
    pub cpu_fan_control: String,
    pub cpu_fan_rpm: String,
    pub pump_control: String,
    pub pump_rpm: String,
    pub total_power: String,
    pub cpu_package_power: String,
    pub gpu_board_power: String,
}

#[derive(Clone, Debug, Default)]
pub struct ExtendedSample {
    pub local: bool,
    pub legacy: Selection,
    pub vrm_temp: Option<Sensor>,
    pub chipset_temp: Option<Sensor>,
    pub motherboard_temp: Option<Sensor>,
    pub cpu_fan_control: Option<Sensor>,
    pub cpu_fan_rpm: Option<Sensor>,
    pub pump_control: Option<Sensor>,
    pub pump_rpm: Option<Sensor>,
    pub total_power: Option<Sensor>,
    pub cpu_package_power: Option<Sensor>,
    pub gpu_board_power: Option<Sensor>,
    pub errors: Vec<String>,
}

fn exact(
    sensors: &[Sensor],
    id: &str,
    kind: &str,
    range: std::ops::RangeInclusive<f64>,
) -> Result<Option<Sensor>, String> {
    if id.is_empty() {
        return Ok(None);
    }
    let mut matches = sensors.iter().filter(|sensor| sensor.id == id);
    let sensor = matches.next();
    if sensor.is_none() || matches.next().is_some() {
        return Err(format!("LHM sensor ID {id:?} was missing or ambiguous"));
    }
    let sensor = sensor.unwrap();
    if !sensor.valid
        || sensor.kind != kind
        || !sensor.value.is_finite()
        || !range.contains(&sensor.value)
    {
        return Err(format!("LHM sensor ID {id:?} has invalid type or value"));
    }
    Ok(Some(sensor.clone()))
}

pub fn select_extended(
    sensors: &[Sensor],
    overrides: &std::collections::BTreeMap<String, String>,
    selectors: &ExtendedSelectors,
) -> ExtendedSample {
    let mut out = ExtendedSample {
        legacy: select(sensors, overrides),
        ..Default::default()
    };
    macro_rules! assign {
        ($field:ident, $kind:literal, $max:expr) => {
            match exact(sensors, &selectors.$field, $kind, 0.0..=$max) {
                Ok(value) => out.$field = value,
                Err(error) => out.errors.push(error),
            }
        };
    }
    assign!(vrm_temp, "temperature", 200.0);
    assign!(chipset_temp, "temperature", 200.0);
    assign!(motherboard_temp, "temperature", 200.0);
    assign!(cpu_fan_control, "control", 100.0);
    assign!(cpu_fan_rpm, "fan", 100_000.0);
    assign!(pump_control, "control", 100.0);
    assign!(pump_rpm, "fan", 100_000.0);
    assign!(total_power, "power", 100_000.0);
    assign!(cpu_package_power, "power", 100_000.0);
    assign!(gpu_board_power, "power", 100_000.0);
    out
}

fn best(
    sensors: &[Sensor],
    mut filter: impl FnMut(&Sensor) -> bool,
    score: impl Fn(&Sensor) -> i32,
    validate: impl Fn(&Sensor) -> bool,
) -> Option<Sensor> {
    let mut usable = sensors.iter().filter(|s| filter(s) && validate(s));
    let first = usable.next()?;
    let Some(second) = usable.next() else {
        return Some(first.clone());
    };
    let mut winner = first;
    let mut best_rank = score(first);
    for sensor in std::iter::once(second).chain(usable) {
        let rank = score(sensor);
        if rank > best_rank || (rank == best_rank && sensor.id < winner.id) {
            winner = sensor;
            best_rank = rank;
        }
    }
    Some(winner.clone())
}

fn cpu_temp_name_score(name: &str) -> i32 {
    let name = name.trim().to_lowercase();
    if name.contains("package") {
        300
    } else if name.contains("tctl") || name.contains("tdie") {
        290
    } else if name == "cpu" {
        280
    } else if name.contains("core") {
        100
    } else {
        -1
    }
}

/// Select the dashboard's values from a sensor snapshot. Overrides are
/// exact-ID matches from configuration (`lhm_cpu_temp_sensor`, ...).
pub fn select(
    sensors: &[Sensor],
    overrides: &std::collections::BTreeMap<String, String>,
) -> Selection {
    let mut sel = Selection::default();

    let override_lookup =
        |sel: &mut Selection, key: &'static str, assign: fn(&mut Selection, Sensor)| -> bool {
            match overrides.get(key) {
                Some(id) => {
                    let mut matches = sensors.iter().filter(|sensor| sensor.id == *id);
                    match (matches.next(), matches.next()) {
                        (Some(sensor), None)
                            if sensor.valid
                                && sensor.kind == "temperature"
                                && valid_temperature(sensor.value) =>
                        {
                            assign(sel, sensor.clone());
                            true
                        }
                        _ => {
                            sel.errors.push(format!(
                            "configured LHM sensor {key}={id:?} was missing, ambiguous, or invalid"
                        ));
                            true
                        }
                    }
                }
                None => false,
            }
        };

    // CPU temperature.
    if !override_lookup(&mut sel, "cpu_temp_sensor", |s, v| s.cpu_temp = Some(v)) {
        sel.cpu_temp = best(
            sensors,
            |s| s.hardware_type.as_ref() == "cpu" && s.kind == "temperature",
            |s| cpu_temp_name_score(&s.name),
            |s| s.valid && valid_temperature(s.value),
        );
    }

    // GPU: prefer NVIDIA, then AMD, then Intel (deterministic vendor order).
    let gpu_prefix = ["/gpu-nvidia", "/gpu-amd", "/gpu-intel"]
        .into_iter()
        .find(|p| sensors.iter().any(|s| s.hardware_id.starts_with(p)));
    let gpu_overridden = override_lookup(&mut sel, "gpu_temp_sensor", |s, v| s.gpu_temp = Some(v));
    if !gpu_overridden {
        let Some(prefix) = gpu_prefix else {
            return sel;
        };
        let in_gpu = |s: &Sensor| s.hardware_id.starts_with(prefix);
        sel.gpu_temp = best(
            sensors,
            |s| in_gpu(s) && s.kind == "temperature",
            |s| i32::from(s.name.to_lowercase().contains("core")) * 100,
            |s| s.valid && valid_temperature(s.value),
        );
    }

    sel
}

pub fn sample_extended(
    url: &str,
    overrides: &std::collections::BTreeMap<String, String>,
    selectors: &ExtendedSelectors,
    timeout: Duration,
) -> Result<(ExtendedSample, std::time::SystemTime), String> {
    let body = crate::http::get(url, timeout)?;
    select_payload(&body, overrides, selectors)
}

fn select_payload(
    body: &[u8],
    overrides: &std::collections::BTreeMap<String, String>,
    selectors: &ExtendedSelectors,
) -> Result<(ExtendedSample, SystemTime), String> {
    let text = std::str::from_utf8(body).map_err(|_| "LHM response is not UTF-8".to_string())?;
    let doc = Json::parse(text).map_err(|e| format!("LHM JSON: {e}"))?;
    let sensors = collect(&doc);
    if sensors.is_empty() {
        return Err("LHM returned no sensors".into());
    }
    Ok((
        select_extended(&sensors, overrides, selectors),
        std::time::SystemTime::now(),
    ))
}

pub struct LocalSampler {
    session: Option<LocalSession>,
    retry: Option<(Instant, Duration, String)>,
    native_gpu_current: Arc<AtomicBool>,
}

struct LocalSession {
    child: Child,
    responses: mpsc::Receiver<Vec<u8>>,
    gpu: bool,
}

impl LocalSession {
    fn start(board: bool, gpu: bool) -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|_| "LHM local executable path unavailable")?;
        let dir = exe
            .parent()
            .ok_or("LHM local executable directory unavailable")?;
        let helper = dir.join("thermal/LCDSirPlus.Thermal.exe");
        let mut command = Command::new(helper);
        command
            .current_dir(dir.join("thermal"))
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if board {
            command.arg("board");
        }
        if gpu {
            command.arg("gpu");
        }
        let mut child = command
            .spawn()
            .map_err(|_| "LHM local helper could not start")?;
        let output = child.stdout.take().expect("piped stdout");
        let (sender, responses) = mpsc::sync_channel(1);
        let session = Self {
            child,
            responses,
            gpu,
        };
        std::thread::Builder::new()
            .name("lhm-local-output".into())
            .spawn(move || {
                let mut reader = BufReader::new(output);
                loop {
                    let mut bytes = Vec::new();
                    let read = reader.by_ref().take(65_537).read_until(b'\n', &mut bytes);
                    if !matches!(read, Ok(1..=65_536))
                        || !bytes.ends_with(b"\n")
                        || sender.try_send(bytes).is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|_| "LHM local output reader could not start")?;
        Ok(session)
    }
}

impl Drop for LocalSession {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        // Do not wait indefinitely on a pending driver request.
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            if let Err(error) = self.child.kill() {
                if !matches!(self.child.try_wait(), Ok(Some(_))) {
                    crate::log_warn!("LHM local helper could not be stopped: {error}");
                }
            }
        }
    }
}

impl LocalSampler {
    pub fn new(native_gpu_current: Arc<AtomicBool>) -> Self {
        Self {
            session: None,
            retry: None,
            native_gpu_current,
        }
    }

    pub fn reset(&mut self) {
        self.session = None;
        self.retry = None;
    }

    pub fn sample(
        &mut self,
        overrides: &std::collections::BTreeMap<String, String>,
        selectors: &ExtendedSelectors,
        shutdown: &AtomicBool,
    ) -> Result<(ExtendedSample, SystemTime), String> {
        if let Some((after, _, error)) = &self.retry {
            if Instant::now() < *after {
                return Err(error.clone());
            }
        }
        let result = self.read(overrides, selectors, shutdown);
        if let Err(error) = &result {
            crate::log_debug!("{error}");
            self.session = None;
            let delay = self
                .retry
                .as_ref()
                .map_or(Duration::from_secs(1), |(_, delay, _)| {
                    (*delay * 2).min(Duration::from_secs(30))
                });
            self.retry = Some((Instant::now() + delay, delay, error.clone()));
        } else {
            self.retry = None;
        }
        result
    }

    fn read(
        &mut self,
        overrides: &std::collections::BTreeMap<String, String>,
        selectors: &ExtendedSelectors,
        shutdown: &AtomicBool,
    ) -> Result<(ExtendedSample, SystemTime), String> {
        let gpu = !self.native_gpu_current.load(Ordering::Relaxed)
            || !selectors.gpu_board_power.is_empty();
        let starting = !self
            .session
            .as_ref()
            .is_some_and(|session| session.gpu == gpu);
        if starting {
            self.session = None;
            let board = [
                &selectors.vrm_temp,
                &selectors.chipset_temp,
                &selectors.motherboard_temp,
                &selectors.cpu_fan_control,
                &selectors.cpu_fan_rpm,
                &selectors.pump_control,
                &selectors.pump_rpm,
                &selectors.total_power,
            ]
            .iter()
            .any(|id| !id.is_empty());
            self.session = Some(LocalSession::start(board, gpu)?);
        }
        let session = self.session.as_mut().expect("started local helper");
        // A helper with no driver may already have exited after writing its error.
        let sent = session
            .child
            .stdin
            .as_mut()
            .expect("piped stdin")
            .write_all(&[1]);
        // Opening the hardware can exceed a regular polling deadline on the first request.
        let deadline = Instant::now() + Duration::from_secs(if starting { 5 } else { 2 });
        let bytes = loop {
            if shutdown.load(Ordering::Relaxed) {
                return Err("LHM local sampling cancelled".into());
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(if sent.is_ok() {
                    "LHM local helper did not reply".into()
                } else {
                    "LHM local helper stopped".into()
                });
            }
            match session
                .responses
                .recv_timeout(remaining.min(Duration::from_millis(100)))
            {
                Ok(bytes) => break bytes,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("LHM local helper stopped".into());
                }
            }
        };
        let result = select_local_payload(&bytes, overrides, selectors)?;
        if starting {
            crate::log_debug!(
                "LHM local helper ready: CPU temperature={}, GPU temperature={}",
                result.0.legacy.cpu_temp.is_some(),
                result.0.legacy.gpu_temp.is_some()
            );
        }
        Ok(result)
    }
}

fn select_local_payload(
    bytes: &[u8],
    overrides: &std::collections::BTreeMap<String, String>,
    selectors: &ExtendedSelectors,
) -> Result<(ExtendedSample, SystemTime), String> {
    if bytes.starts_with(b"{\"Error\":\"missing-driver\"}") {
        return Err("LHM local requires PawnIO".into());
    }
    let (mut selection, at) = select_payload(bytes, overrides, selectors)
        .map_err(|_| "LHM local returned no usable sensors")?;
    selection.local = true;
    Ok((selection, at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_payload_uses_the_same_exact_ids_and_reports_missing_driver() {
        let selectors = ExtendedSelectors {
            cpu_fan_rpm: "/testboard/0/fan/0".into(),
            ..Default::default()
        };
        let overrides = std::collections::BTreeMap::new();
        let (sample, _) = select_local_payload(
            br#"{"Children":[{"SensorId":"/amdcpu/0/temperature/2","Text":"Core (Tctl/Tdie)","Type":"Temperature","HardwareType":"Cpu","RawValue":55.25},{"SensorId":"/testboard/0/fan/0","Type":"Fan","RawValue":933}]}"#,
            &overrides,
            &selectors,
        )
        .unwrap();
        assert!(sample.local);
        assert_eq!(sample.legacy.cpu_temp.unwrap().value, 55.25);
        assert_eq!(sample.cpu_fan_rpm.unwrap().value, 933.0);
        assert_eq!(
            select_local_payload(br#"{"Error":"missing-driver"}"#, &overrides, &selectors)
                .unwrap_err(),
            "LHM local requires PawnIO"
        );
    }

    #[test]
    fn sibling_sensors_share_inherited_hardware_metadata() {
        let id = "x".repeat(16 * 1024);
        let doc = Json::parse(&format!(
            r#"{{"HardwareId":"{id}","HardwareType":"CPU","Children":[{{"SensorId":"one"}},{{"Children":[{{"SensorId":"two"}}]}}]}}"#
        )).unwrap();
        let [a, b]: [Sensor; 2] = collect(&doc).try_into().unwrap();
        assert_eq!(a.hardware_id.as_ref(), id);
        assert_eq!(a.hardware_type.as_ref(), "cpu");
        assert!(Arc::ptr_eq(&a.hardware_id, &b.hardware_id));
        assert!(Arc::ptr_eq(&a.hardware_type, &b.hardware_type));
    }

    #[test]
    fn lhm_eligible_singleton_does_not_need_a_score() {
        let rows = [
            sensor("/amdcpu/0/temperature/0", "CPU CORE", 45.0, true),
            sensor("/amdcpu/0/temperature/1", "CPU PACKAGE", 999.0, true),
        ];
        let scores = std::cell::Cell::new(0);
        let chosen = best(
            &rows,
            |s| s.hardware_type.as_ref() == "cpu",
            |s| {
                scores.set(scores.get() + 1);
                cpu_temp_name_score(&s.name)
            },
            |s| valid_temperature(s.value),
        );
        assert_eq!(chosen.unwrap().id, rows[0].id);
        assert_eq!(scores.get(), 0, "one eligible sensor needs no score");
    }

    #[test]
    fn lhm_winner_scores_usable_rows_once_and_keeps_first_complete_tie() {
        let mut sensors = (1..=96)
            .rev()
            .map(|i| {
                let id = format!("/amdcpu/0/temperature/{i:03}");
                sensor(&id, "CPU CORE", 60.0 + f64::from(i) / 100.0, true)
            })
            .collect::<Vec<_>>();
        sensors.push(sensor("/amdcpu/0/temperature/001", "CPU CORE", 99.0, true));
        sensors.push(sensor(
            "/amdcpu/0/temperature/000",
            "CPU PACKAGE",
            999.0,
            true,
        ));
        sensors.push(sensor(
            "/gpu-nvidia/0/temperature/000",
            "CPU PACKAGE",
            42.0,
            true,
        ));
        let scores = std::cell::Cell::new(0);
        let winner = best(
            &sensors,
            |s| s.hardware_type.as_ref() == "cpu" && s.kind == "temperature",
            |s| {
                scores.set(scores.get() + 1);
                cpu_temp_name_score(&s.name)
            },
            |s| valid_temperature(s.value),
        )
        .unwrap();
        assert_eq!(winner.id, "/amdcpu/0/temperature/001");
        assert_eq!(winner.value, 60.01);
        assert_eq!(
            scores.get(),
            97,
            "score each eligible candidate exactly once"
        );
    }

    #[test]
    fn lhm_legacy_fallback_skips_invalid_cpu_and_keeps_preferred_vendor() {
        let sensors = [
            sensor("/amdcpu/0/temperature/0", "CPU Package", 0.0, false),
            sensor("/amdcpu/0/temperature/1", "Unrecognized Ä", 43.0, true),
            sensor("/gpu-nvidia/0/load/0", "GPU Load", 70.0, true),
            sensor("/gpu-amd/0/temperature/0", "GPU Core", 51.0, true),
        ];
        let selected = select_extended(&sensors, &Default::default(), &Default::default());
        assert_eq!(selected.legacy.cpu_temp.unwrap().value, 43.0);
        assert!(selected.legacy.gpu_temp.is_none());
        assert!(selected.legacy.errors.is_empty());
        assert!(selected.errors.is_empty());
    }

    fn sensor(id: &str, name: &str, value: f64, valid: bool) -> Sensor {
        let segments: Vec<&str> = id.split('/').collect();
        let hardware_type = match segments.get(1).copied().unwrap_or("") {
            "amdcpu" | "intelcpu" | "cpu" => "cpu",
            "gpu-nvidia" | "gpu-amd" | "gpu-intel" | "gpu" => "gpu",
            "ram" => "memory",
            "nic" => "network",
            _ => "other",
        };
        Sensor {
            id: id.into(),
            name: name.into(),
            kind: segments.get(3).copied().unwrap_or("").into(),
            value,
            valid,
            hardware_id: format!(
                "/{}/{}",
                segments.get(1).copied().unwrap_or(""),
                segments.get(2).copied().unwrap_or("0")
            )
            .into(),
            hardware_type: hardware_type.into(),
        }
    }

    #[test]
    fn value_parsing() {
        assert_eq!(
            parse_value("67.500 °C", "/amdcpu/0/temperature/2", true),
            (67.5, true)
        );
        assert_eq!(parse_value("34.2 %", "/ram/0/load/0", false), (34.2, true));
        assert_eq!(
            parse_value("12.5 GB", "/ram/0/data/0", false),
            (12.5 * 1024.0 * 1024.0 * 1024.0, true)
        );
        assert_eq!(parse_value("", "/ram/0/data/0", false), (0.0, false));
        assert_eq!(parse_value("-", "/ram/0/data/0", false), (0.0, false));
    }

    #[test]
    fn lhm_temperature_accepts_raw_celsius_and_converts_formatted_fahrenheit() {
        let document = Json::parse(
            r#"{"Children":[
                {"SensorId":"/amdcpu/0/temperature/0","RawValue":"50.0 °C","Value":"140.0 °F"},
                {"SensorId":"/amdcpu/0/temperature/1","Value":"122.0 °F"},
                {"SensorId":"/amdcpu/0/temperature/2","Value":"323 K"}
            ]}"#,
        )
        .unwrap();
        let sensors = collect(&document);
        assert_eq!((sensors[0].value, sensors[0].valid), (50.0, true));
        assert_eq!((sensors[1].value, sensors[1].valid), (50.0, true));
        assert!(!sensors[2].valid);
    }

    #[test]
    fn selection_prefers_package_and_tctl() {
        let sensors = vec![
            sensor("/amdcpu/0/temperature/0", "Core #0", 90.0, true),
            sensor("/amdcpu/0/temperature/1", "Core #1", 91.0, true),
            sensor("/amdcpu/0/temperature/2", "Core (Tctl/Tdie)", 67.5, true),
        ];
        let sel = select(&sensors, &Default::default());
        assert_eq!(sel.cpu_temp.unwrap().value, 67.5);
    }

    #[test]
    fn selection_rejects_out_of_range_and_picks_fallback() {
        let sensors = vec![
            sensor("/intelcpu/0/temperature/0", "CPU Package", 999.0, true),
            sensor("/intelcpu/0/temperature/1", "Core #0", 55.0, true),
        ];
        let sel = select(&sensors, &Default::default());
        assert_eq!(sel.cpu_temp.unwrap().value, 55.0);
    }

    #[test]
    fn gpu_temperature_selection_prefers_nvidia_and_core_only() {
        let sensors = vec![
            sensor("/gpu-amd/0/load/0", "GPU Core", 40.0, true),
            sensor("/gpu-nvidia/0/load/0", "GPU Core", 91.0, true),
            sensor("/gpu-nvidia/0/load/1", "GPU Memory", 72.0, true),
            sensor("/gpu-nvidia/0/temperature/0", "GPU Core", 74.0, true),
            sensor("/gpu-nvidia/0/temperature/1", "GPU Hot Spot", 84.0, true),
            sensor("/gpu-nvidia/0/smalldata/0", "GPU Memory Used", 11.5, true),
            sensor("/gpu-nvidia/0/smalldata/1", "GPU Memory Free", 4.5, true),
        ];
        let sel = select(&sensors, &Default::default());
        assert_eq!(
            sel.gpu_temp.unwrap().value,
            74.0,
            "GPU Core outranks Hot Spot"
        );
    }

    #[test]
    fn overrides_pin_exact_ids() {
        let sensors = vec![
            sensor("/amdcpu/0/temperature/0", "Core (Tctl/Tdie)", 67.0, true),
            sensor("/amdcpu/0/temperature/9", "Custom Probe", 42.0, true),
        ];
        let mut overrides = std::collections::BTreeMap::new();
        overrides.insert(
            "cpu_temp_sensor".to_string(),
            "/amdcpu/0/temperature/9".to_string(),
        );
        let sel = select(&sensors, &overrides);
        assert_eq!(sel.cpu_temp.unwrap().value, 42.0);

        let mut bad = std::collections::BTreeMap::new();
        bad.insert("cpu_temp_sensor".to_string(), "/missing".to_string());
        let sel = select(&sensors, &bad);
        assert!(sel.cpu_temp.is_none());
        assert!(sel.errors.iter().any(|e| e.contains("/missing")));

        let gpu = vec![sensor(
            "/gpu-amd/0/temperature/9",
            "Custom GPU Probe",
            51.0,
            true,
        )];
        let mut gpu_override = std::collections::BTreeMap::new();
        gpu_override.insert(
            "gpu_temp_sensor".to_string(),
            "/gpu-amd/0/temperature/9".to_string(),
        );
        assert_eq!(select(&gpu, &gpu_override).gpu_temp.unwrap().value, 51.0);

        let duplicate = vec![
            sensor("/amdcpu/0/temperature/9", "First", 42.0, true),
            sensor("/amdcpu/0/temperature/9", "Second", 43.0, true),
        ];
        let selected = select(&duplicate, &overrides);
        assert!(selected.cpu_temp.is_none());
        assert!(selected
            .errors
            .iter()
            .any(|error| error.contains("ambiguous")));
    }

    #[test]
    fn collect_walks_real_lhm_shape() {
        let doc = Json::parse(
            r#"{"Children":[{"Text":"AMD Ryzen 9","Children":[
                {"Text":"Temperatures","Children":[
                    {"Text":"Core (Tctl/Tdie)","Value":"67.500 °C","Path":"/amdcpu/0/temperature/2"}]}]}]}"#,
        )
        .unwrap();
        let sensors = collect(&doc);
        assert_eq!(sensors.len(), 1);
        assert_eq!(sensors[0].hardware_type.as_ref(), "cpu");
        assert_eq!(sensors[0].kind, "temperature");
        assert!((sensors[0].value - 67.5).abs() < 1e-9);
    }

    #[test]
    fn modern_recursive_shape_and_exact_extended_selectors_fail_closed() {
        let doc = Json::parse(
            r#"{"Children":[{"HardwareId":"board0","HardwareType":"Motherboard","Children":[
                {"Children":[{"SensorId":"/board/vrm","Type":"Temperature","RawValue":61.25,"Text":"VRM"},
                {"SensorId":"/board/power","Type":"Power","RawValue":315.5,"Text":"Total"}]}]}]}"#,
        )
        .unwrap();
        let mut sensors = collect(&doc);
        assert_eq!(sensors[0].hardware_id.as_ref(), "board0");
        assert_eq!(sensors[0].kind, "temperature");
        let selectors = ExtendedSelectors {
            vrm_temp: "/board/vrm".into(),
            total_power: "/board/power".into(),
            ..Default::default()
        };
        let selected = select_extended(&sensors, &Default::default(), &selectors);
        assert_eq!(selected.vrm_temp.unwrap().value, 61.25);
        assert_eq!(selected.total_power.unwrap().value, 315.5);
        sensors.push(sensors[0].clone());
        let duplicate = select_extended(&sensors, &Default::default(), &selectors);
        assert!(duplicate.vrm_temp.is_none());
        assert!(!duplicate.errors.is_empty());
    }
}
