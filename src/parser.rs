//! LCDSirReal-style configuration parser.
//!
//! Same limits, duplicate-key rules, quoting/escaping, include semantics,
//! and file/line diagnostics as the original Go implementation.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::config::{
    parse_processor_list, validate, validate_config_string, Config, FileSignature,
    DEFAULT_HEADSET_POLL, DEFAULT_HEADSET_STALE_AFTER, MAX_CONFIG_AGGREGATE_BYTES,
    MAX_CONFIG_FILES, MAX_CONFIG_INCLUDE_DIRECTIVES, MAX_CONFIG_LINES, MAX_CONFIG_LIST_ITEMS,
    MAX_CONFIG_STRING_BYTES, MAX_CONFIG_TOKEN_BYTES, MAX_INCLUDES,
};

#[cfg(test)]
thread_local! {
    static LOAD_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub fn test_load_calls() -> usize {
    LOAD_CALLS.get()
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    pub file: String,
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

impl ParseError {
    pub fn watch_dependency(&self) -> bool {
        // These guards reject the include graph before looking at the named
        // child. Only changes to the consumed graph can repair the rejection.
        !self.message.starts_with("include depth exceeds ")
            && !self
                .message
                .starts_with("config file count exceeds limit of ")
    }
}

#[derive(Debug)]
pub struct LoadedConfig {
    pub config: Config,
    /// Canonical paths of every file in the include graph, primary first.
    pub files: Vec<PathBuf>,
    /// WO-OPT01 (C1): the signature of the EXACT bytes this parse consumed, one
    /// entry per file in `files`, in the same order. A path is listed only when
    /// its bytes were read and handed to the line parser, so a caller that
    /// records "applied" from this table can never record a version that was
    /// never parsed. A path is missing from the table only when its metadata
    /// could not be read, which the watcher treats as pending, never applied.
    pub signatures: Vec<(PathBuf, FileSignature)>,
}

struct ParseContext {
    cfg: Config,
    headset_poll_explicit: bool,
    stack: Vec<String>,
    files: Vec<PathBuf>,
    signatures: Vec<(PathBuf, FileSignature)>,
    completed: Vec<String>,
    seen_in_file: HashMap<String, usize>,
    total_bytes: usize,
    total_lines: usize,
    include_directives: usize,
}

/// Load and parse a configuration file from disk (includes allowed).
pub fn load(path: &Path) -> Result<LoadedConfig, ParseError> {
    let mut consumed = Vec::new();
    load_with_consumed(path, &mut consumed)
}

/// WO-OPT01R (F-AUD-OPT01-1): `load`, plus the signature of EVERY file this
/// attempt consumed, on success AND on failure, handed back through `consumed`.
/// A rejected load reports only the file that failed, yet the watcher must know
/// all the bytes that attempt read - the root plus every include, named by an
/// error or not - to re-verify the whole consumed graph at its bounded full
/// recheck. The signatures are the parser's own, produced from the bytes it
/// consumed (C1), so no caller has to re-read anything to learn the set.
pub fn load_with_consumed(
    path: &Path,
    consumed: &mut Vec<(PathBuf, FileSignature)>,
) -> Result<LoadedConfig, ParseError> {
    #[cfg(test)]
    LOAD_CALLS.set(LOAD_CALLS.get() + 1);
    *consumed = Vec::new();
    let canonical = std::fs::canonicalize(path).map_err(|e| ParseError {
        file: path.display().to_string(),
        line: 0,
        message: format!("cannot resolve configuration path: {}", e),
    })?;
    let mut ctx = ParseContext {
        cfg: Config::default(),
        headset_poll_explicit: false,
        stack: Vec::new(),
        files: Vec::new(),
        signatures: Vec::new(),
        completed: Vec::new(),
        seen_in_file: HashMap::new(),
        total_bytes: 0,
        total_lines: 0,
        include_directives: 0,
    };
    let parsed = ctx.parse_file(&canonical, 0);
    *consumed = ctx.signatures;
    parsed?;
    ctx.cfg.path = ctx.files[0].display().to_string();
    validate_parsed(&mut ctx.cfg, ctx.headset_poll_explicit).map_err(|message| ParseError {
        file: canonical.display().to_string(),
        line: 0,
        message,
    })?;
    Ok(LoadedConfig {
        config: ctx.cfg,
        files: ctx.files,
        signatures: consumed.clone(),
    })
}

/// Parse one immutable byte slice with identical semantics; includes are
/// rejected so the effective configuration binds to exactly these bytes.
/// Production caller: the installed-template preflight at `src/runtime.rs:118`.
pub fn parse_standalone(contents: &[u8]) -> Result<Config, ParseError> {
    const SOURCE: &str = "standalone-configuration";
    let mut ctx = ParseContext {
        cfg: Config::default(),
        headset_poll_explicit: false,
        stack: Vec::new(),
        files: vec![PathBuf::from(SOURCE)],
        signatures: Vec::new(),
        completed: Vec::new(),
        seen_in_file: HashMap::new(),
        total_bytes: 0,
        total_lines: 0,
        include_directives: 0,
    };
    let text = std::str::from_utf8(contents).map_err(|_| ParseError {
        file: SOURCE.into(),
        line: 0,
        message: "configuration must be valid UTF-8".into(),
    })?;
    ctx.parse_lines(SOURCE, text, 0, true)?;
    validate_parsed(&mut ctx.cfg, ctx.headset_poll_explicit).map_err(|message| ParseError {
        file: SOURCE.into(),
        line: 0,
        message,
    })?;
    Ok(ctx.cfg)
}

fn validate_parsed(cfg: &mut Config, headset_poll_explicit: bool) -> Result<(), String> {
    if !headset_poll_explicit && cfg.headset_stale_after < DEFAULT_HEADSET_POLL {
        // Keep the old auto cadence when a saved stale timeout needs it.
        cfg.headset_poll = Duration::from_secs(15);
    }
    validate(cfg)
}

impl ParseContext {
    fn parse_file(&mut self, path: &Path, depth: usize) -> Result<(), ParseError> {
        if depth > MAX_INCLUDES {
            return Err(ParseError {
                file: path.display().to_string(),
                line: 0,
                message: format!("include depth exceeds {}", MAX_INCLUDES),
            });
        }
        let key = path.display().to_string().to_lowercase();
        if self.stack.contains(&key) {
            return Err(ParseError {
                file: path.display().to_string(),
                line: 0,
                message: format!("include cycle involving {}", path.display()),
            });
        }
        if self.completed.contains(&key) {
            return Ok(());
        }
        if self.files.len() >= MAX_CONFIG_FILES {
            return Err(ParseError {
                file: path.display().to_string(),
                line: 0,
                message: format!("config file count exceeds limit of {}", MAX_CONFIG_FILES),
            });
        }
        let remaining = MAX_CONFIG_AGGREGATE_BYTES - self.total_bytes;
        let raw = read_config_prefix(path, remaining).map_err(|e| ParseError {
            file: path.display().to_string(),
            line: 0,
            message: format!("cannot read configuration: {}", e),
        })?;
        if raw.len() > remaining {
            if let Some(signature) = FileSignature::over_limit(path, remaining) {
                self.signatures.push((path.to_path_buf(), signature));
            }
            return Err(ParseError {
                file: path.display().to_string(),
                line: 0,
                message: format!(
                    "config input exceeds aggregate limit of {} bytes",
                    MAX_CONFIG_AGGREGATE_BYTES
                ),
            });
        }
        self.total_bytes += raw.len();
        self.files.push(path.to_path_buf());
        // WO-OPT01 (C1): the signature is produced from `raw`, the very bytes this
        // parse is about to hand to the line parser, so "read bytes" and
        // "signature" share one read. The watcher records applied state from
        // this table, so no post-parse rehash of the disk is involved.
        if let Some(signature) = FileSignature::of_bytes(path, &raw) {
            self.signatures.push((path.to_path_buf(), signature));
        }
        let text = std::str::from_utf8(&raw).map_err(|_| ParseError {
            file: path.display().to_string(),
            line: 0,
            message: "configuration must be valid UTF-8".into(),
        })?;
        self.stack.push(key.clone());
        let source = path.display().to_string();
        self.parse_lines(&source, text, depth, false)?;
        self.stack.pop();
        self.completed.push(key);
        Ok(())
    }

    fn parse_lines(
        &mut self,
        source: &str,
        text: &str,
        depth: usize,
        standalone: bool,
    ) -> Result<(), ParseError> {
        // Duplicate-key tracking is per file: fresh map here, parent's map
        // restored on return (mirrors the Go parser's defer semantics).
        let parent_seen = std::mem::take(&mut self.seen_in_file);
        let mut line_no = 0usize;
        for line in text.lines() {
            line_no += 1;
            self.total_lines += 1;
            if self.total_lines > MAX_CONFIG_LINES {
                return Err(ParseError {
                    file: source.into(),
                    line: line_no,
                    message: format!("config line count exceeds limit of {}", MAX_CONFIG_LINES),
                });
            }
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields = match tokenize(line) {
                Ok(fields) => fields,
                Err(message) => {
                    return Err(ParseError {
                        file: source.into(),
                        line: line_no,
                        message,
                    })
                }
            };
            if fields.is_empty() {
                continue;
            }
            let key = fields[0].to_lowercase();
            let values = &fields[1..];
            if standalone && key == "include" {
                return Err(ParseError {
                    file: source.into(),
                    line: line_no,
                    message: "standalone configuration does not permit include directives".into(),
                });
            }
            if key != "include" {
                if let Some(prev) = self.seen_in_file.get(&key) {
                    return Err(ParseError {
                        file: source.into(),
                        line: line_no,
                        message: format!("duplicate key {:?}; first defined at line {}", key, prev),
                    });
                }
                self.seen_in_file.insert(key.clone(), line_no);
            }
            if key == "include" {
                self.include_directives += 1;
                if self.include_directives > MAX_CONFIG_INCLUDE_DIRECTIVES {
                    return Err(ParseError {
                        file: source.into(),
                        line: line_no,
                        message: format!(
                            "config include directive count exceeds limit of {}",
                            MAX_CONFIG_INCLUDE_DIRECTIVES
                        ),
                    });
                }
                if values.len() != 1 {
                    return Err(ParseError {
                        file: source.into(),
                        line: line_no,
                        message: "include requires exactly one relative path".into(),
                    });
                }
                let resolved = match resolve_include_path(Path::new(source), &values[0]) {
                    Ok(path) => path,
                    Err(message) => {
                        return Err(ParseError {
                            file: source.into(),
                            line: line_no,
                            message,
                        })
                    }
                };
                self.parse_file(&resolved, depth + 1)?;
                continue;
            }
            if let Err(message) = self.apply(&key, values) {
                return Err(ParseError {
                    file: source.into(),
                    line: line_no,
                    message,
                });
            }
        }
        self.seen_in_file = parent_seen;
        Ok(())
    }

    fn apply(&mut self, key: &str, v: &[String]) -> Result<(), String> {
        if v.len() > MAX_CONFIG_LIST_ITEMS {
            return Err(format!(
                "{} exceeds limit of {} values",
                key, MAX_CONFIG_LIST_ITEMS
            ));
        }
        for value in v {
            validate_config_string(key, value)?;
        }
        let one = |v: &[String]| -> Result<String, String> {
            if v.len() != 1 {
                Err(format!("{} requires one value", key))
            } else {
                Ok(v[0].clone())
            }
        };
        let boolv = |v: &[String]| -> Result<bool, String> {
            match one(v)?.to_lowercase().as_str() {
                "1" | "true" | "yes" | "on" => Ok(true),
                "0" | "false" | "no" | "off" => Ok(false),
                _ => Err(format!("{} must be 0/1 or true/false", key)),
            }
        };
        let intv = |v: &[String]| -> Result<i64, String> {
            one(v)?
                .parse()
                .map_err(|_| format!("{} must be an integer", key))
        };
        let floatv = |v: &[String]| -> Result<f64, String> {
            let n: f64 = one(v)?
                .parse()
                .map_err(|_| format!("{} must be a finite number", key))?;
            if !n.is_finite() {
                Err(format!("{} must be a finite number", key))
            } else {
                Ok(n)
            }
        };
        let msv = |v: &[String]| -> Result<Duration, String> {
            let n: i64 = one(v)?
                .parse()
                .map_err(|_| format!("{} must be an integer", key))?;
            if n < 0 {
                Err(format!("{} must be a non-negative integer", key))
            } else {
                Ok(Duration::from_millis(n as u64))
            }
        };
        // "auto" accepted for auto-capable interval selectors: maps to default.
        let ms_auto = |v: &[String], default: Duration| -> Result<Duration, String> {
            if v.len() == 1 && v[0].eq_ignore_ascii_case("auto") {
                return Ok(default);
            }
            msv(v)
        };
        let lower_one =
            |v: &[String]| -> Result<String, String> { one(v).map(|s| s.to_lowercase()) };
        let joined = |v: &[String]| -> Result<String, String> {
            if v.is_empty() {
                return Err(format!("{} requires a value", key));
            }
            // WO-U46H #17: `validate_config_string` runs per token, so the JOINED
            // value was never measured: the widest legal directive (256 tokens of
            // MAX_CONFIG_STRING_BYTES, plus the separators the join inserts) built
            // a 1,048,831-byte value for a single setting. Cap the COMPLETE value
            // at the documented per-byte limit - the same limit the processor-list
            // joined value already carries (`config.rs:748`) - and reject on the
            // summed token lengths, before the join allocates the value.
            let total = v.iter().map(|token| token.len()).sum::<usize>() + v.len() - 1;
            if total > MAX_CONFIG_STRING_BYTES {
                return Err(format!(
                    "{} exceeds limit of {} bytes",
                    key, MAX_CONFIG_STRING_BYTES
                ));
            }
            Ok(v.join(" "))
        };
        let cfg = &mut self.cfg;
        match key {
            "config_refresh_ms" => cfg.config_refresh = ms_auto(v, Duration::from_secs(1))?,
            "telemetry_interval_ms" => {
                cfg.telemetry_interval = ms_auto(v, Duration::from_millis(300))?
            }
            "render_interval_ms" => cfg.render_interval = ms_auto(v, Duration::from_millis(100))?,
            "main_display" => cfg.main_display = checked_i32(key, intv(v)?)?,
            "network_bars_swap" => cfg.network_bars_swap = boolv(v)?,
            "preview_mode" => cfg.preview_mode = lower_one(v)?,
            "preview_scale" => cfg.preview_scale = checked_i32(key, intv(v)?)?,
            "start_minimized" => cfg.start_minimized = boolv(v)?,
            "start_at_login" => cfg.start_at_login = boolv(v)?,
            "safe_mode" => cfg.safe_mode = boolv(v)?,
            "clock_time_format" => {
                cfg.clock_time_format = normalize_clock_time_format(&lower_one(v)?)
            }
            "date_format" => cfg.date_format = joined(v)?,
            "time_format" => cfg.time_format = joined(v)?,
            "slot_0" | "slot_1" | "slot_2" | "slot_3" => {
                let i = key.as_bytes()[5] - b'0';
                if v.is_empty() {
                    return Err(format!("{} requires at least one module", key));
                }
                let mut modules: Vec<_> = v
                    .iter()
                    .map(|module| module.to_uppercase())
                    .filter(|module| !matches!(module.as_str(), "ALERTS" | "BOTTLENECK"))
                    .collect();
                if modules.is_empty() {
                    modules.push("CLOCK".into());
                }
                cfg.slots[i as usize] = modules;
            }
            "cpu_bar_mode" => cfg.cpu_bar_mode = lower_one(v)?,
            "ccd_source" => cfg.ccd_source = lower_one(v)?,
            "ccd_cache_processors" => {
                cfg.ccd_cache_processors = parse_processor_list(&joined(v)?)?;
            }
            "ccd_frequency_processors" => {
                cfg.ccd_frequency_processors = parse_processor_list(&joined(v)?)?;
            }
            "logitech_backend" => cfg.logitech_backend = lower_one(v)?,
            "logitech_reconnect_ms" => {
                cfg.logitech_reconnect = ms_auto(v, Duration::from_secs(5))?;
            }
            "logitech_reconnect_max_ms" => {
                cfg.logitech_reconnect_max = ms_auto(v, Duration::from_secs(60))?;
            }
            "logitech_button_poll_ms" => {
                cfg.logitech_button_poll = ms_auto(v, Duration::from_millis(50))?;
            }
            "logitech_button_debounce_ms" => {
                cfg.logitech_button_debounce = ms_auto(v, Duration::from_millis(40))?;
            }
            "logitech_friendly_name" => cfg.logitech_friendly_name = joined(v)?,
            "logitech_orientation" => cfg.logitech_orientation = lower_one(v)?,
            "logitech_invert" => cfg.logitech_invert = boolv(v)?,
            "lhm_mode" => cfg.lhm_mode = lower_one(v)?,
            "lhm_url" => cfg.lhm_url = one(v)?,
            "lhm_interval_ms" => cfg.lhm_interval = ms_auto(v, Duration::from_millis(300))?,
            "lhm_stale_ms" => cfg.lhm_stale_after = ms_auto(v, Duration::from_secs(3))?,
            "lhm_cpu_temp_sensor"
            | "lhm_gpu_temp_sensor"
            | "lhm_vrm_temp_sensor"
            | "lhm_chipset_temp_sensor"
            | "lhm_motherboard_temp_sensor"
            | "lhm_cpu_fan_control_sensor"
            | "lhm_cpu_fan_rpm_sensor"
            | "lhm_pump_control_sensor"
            | "lhm_pump_rpm_sensor"
            | "lhm_total_power_sensor"
            | "lhm_cpu_power_sensor"
            | "lhm_gpu_power_sensor" => {
                cfg.lhm_sensors
                    .insert(key.trim_start_matches("lhm_").to_string(), one(v)?);
            }
            "cpu_fan_max_rpm" => cfg.cpu_fan_max_rpm = nonnegative_u32(key, intv(v)?)?,
            "pump_max_rpm" => cfg.pump_max_rpm = nonnegative_u32(key, intv(v)?)?,
            "hwinfo_cpu_temp_sensor" => cfg.hwinfo_cpu_temp_sensor = one(v)?,
            "hwinfo_cpu_temp_reading" => cfg.hwinfo_cpu_temp_reading = one(v)?,
            "hwinfo_custom_temp_sensor" => cfg.hwinfo_custom_temp_sensor = one(v)?,
            "hwinfo_custom_temp_reading" => cfg.hwinfo_custom_temp_reading = one(v)?,
            "custom_temp_label" => cfg.custom_temp_label = joined(v)?,
            "custom_temp_decimals" => cfg.custom_temp_decimals = checked_i32(key, intv(v)?)?,
            "hwinfo_total_power_sensor" => cfg.hwinfo_total_power_sensor = one(v)?,
            "hwinfo_total_power_reading" => cfg.hwinfo_total_power_reading = one(v)?,
            "hwinfo_cpu_power_sensor" => cfg.hwinfo_cpu_power_sensor = one(v)?,
            "hwinfo_cpu_power_reading" => cfg.hwinfo_cpu_power_reading = one(v)?,
            "hwinfo_gpu_power_sensor" => cfg.hwinfo_gpu_power_sensor = one(v)?,
            "hwinfo_gpu_power_reading" => cfg.hwinfo_gpu_power_reading = one(v)?,
            "hwinfo_stale_ms" => cfg.hwinfo_stale_after = msv(v)?,
            "gpu_provider" => cfg.gpu_provider = lower_one(v)?,
            "presentmon_enabled" => cfg.presentmon_enabled = boolv(v)?,
            "presentmon_path" => cfg.presentmon_path = joined(v)?,
            "presentmon_interval_ms" => {
                cfg.presentmon_interval = ms_auto(v, Duration::from_secs(1))?;
            }
            "presentmon_window_ms" => {
                cfg.presentmon_window = ms_auto(v, Duration::from_secs(60))?;
            }
            "presentmon_target_mode" => cfg.presentmon_target_mode = lower_one(v)?,
            "presentmon_deferred" => cfg.presentmon_deferred = boolv(v)?,
            "presentmon_persist" => cfg.presentmon_persist = boolv(v)?,
            "presentmon_process_name" => cfg.presentmon_process_name = one(v)?,
            "presentmon_exclude" => cfg.presentmon_exclude = v.to_vec(),
            "stutter_threshold_ms" => cfg.stutter_threshold_ms = floatv(v)?,
            "headset_enabled" => cfg.headset_enabled = boolv(v)?,
            "headset_poll_ms" => {
                cfg.headset_poll = ms_auto(v, DEFAULT_HEADSET_POLL)?;
                self.headset_poll_explicit = !v[0].eq_ignore_ascii_case("auto");
            }
            "headset_query_timeout_ms" => {
                cfg.headset_query_timeout = ms_auto(v, Duration::from_millis(1200))?;
            }
            "headset_stale_ms" => {
                cfg.headset_stale_after = ms_auto(v, DEFAULT_HEADSET_STALE_AFTER)?
            }
            // Older profiles can retain the removed alert/bottleneck controls.
            "warning"
            | "temperature_warning_enabled"
            | "memory_warning_enabled"
            | "headset_estimate_hours" => {
                boolv(v)?;
            }
            "headset_warn_percent" | "headset_critical_percent" => {
                intv(v)?;
            }
            "critical_alert_linger_ms" | "bottleneck_sustain_ms" => {
                msv(v)?;
            }
            "cpu_temp_warning"
            | "cpu_temp_critical"
            | "gpu_temp_warning"
            | "gpu_temp_critical"
            | "memory_warning"
            | "vmem_warning"
            | "bottleneck_cpu_percent"
            | "bottleneck_gpu_percent"
            | "bottleneck_memory_percent"
            | "bottleneck_disk_mbps" => {
                floatv(v)?;
            }
            "controller_enabled" => cfg.controller_enabled = boolv(v)?,
            "controller_index" => cfg.controller_index = checked_i32(key, intv(v)?)?,
            "controller_poll_ms" => cfg.controller_poll = ms_auto(v, Duration::from_secs(10))?,
            "network_probe_enabled" => cfg.network_probe_enabled = boolv(v)?,
            "network_probe_method" => cfg.network_probe_method = lower_one(v)?,
            "network_probe_target" => cfg.network_probe_target = one(v)?,
            "network_probe_interval_ms" => {
                cfg.network_probe_interval = ms_auto(v, Duration::from_secs(1))?;
            }
            "network_probe_timeout_ms" => {
                cfg.network_probe_timeout = ms_auto(v, Duration::from_millis(1500))?;
            }
            "network_probe_window" => cfg.network_probe_window = checked_i32(key, intv(v)?)?,
            "network_graph_ceiling_download_mbps" => {
                cfg.network_graph_ceiling_download_mbps = floatv(v)?
            }
            "network_graph_ceiling_upload_mbps" => {
                cfg.network_graph_ceiling_upload_mbps = floatv(v)?
            }
            "network_graph_ceiling_mbps" => {
                let ceiling = floatv(v)?;
                cfg.network_graph_ceiling_download_mbps = ceiling;
                cfg.network_graph_ceiling_upload_mbps = ceiling;
            }
            "disk_graph_ceiling_mbps" => cfg.disk_graph_ceiling_mbps = floatv(v)?,
            "fps_graph_ceiling" => cfg.fps_graph_ceiling = floatv(v)?,
            "cpu_temp_max_c" => cfg.cpu_temp_max_c = floatv(v)?,
            "gpu_temp_max_c" => cfg.gpu_temp_max_c = floatv(v)?,
            "audio_enabled" => cfg.audio_enabled = boolv(v)?,
            "audio_poll_ms" => cfg.audio_poll = ms_auto(v, Duration::from_secs(1))?,
            "discord_enabled" => cfg.discord_enabled = boolv(v)?,
            "discord_fulldash" => cfg.discord_fulldash = boolv(v)?,
            "discord_client_id" => cfg.discord_client_id = one(v)?,
            "discord_redirect_uri" => cfg.discord_redirect_uri = one(v)?,
            "discord_linger_ms" => cfg.discord_linger = msv(v)?,
            "discord_max_speakers" => cfg.discord_max_speakers = checked_i32(key, intv(v)?)?,
            "discord_show_self" => cfg.discord_show_self = boolv(v)?,
            "discord_show_channel" => cfg.discord_show_channel = boolv(v)?,
            "hang_enabled" => cfg.hang_enabled = boolv(v)?,
            "hang_button" => cfg.hang_button = checked_i32(key, intv(v)?)?,
            "hang_hold_ms" => cfg.hang_hold = msv(v)?,
            "hang_probe_interval_ms" => cfg.hang_probe_interval = msv(v)?,
            "hang_probe_timeout_ms" => cfg.hang_probe_timeout = msv(v)?,
            "hang_failures_required" => cfg.hang_failures = checked_i32(key, intv(v)?)?,
            "hang_minimum_ms" => cfg.hang_minimum = msv(v)?,
            "hang_ignore" => cfg.hang_ignore = v.to_vec(),
            "log_level" => cfg.log_level = lower_one(v)?,
            "log_max_bytes" => {
                let n = intv(v)?;
                if n < 0 {
                    return Err(format!("{} must be a non-negative integer", key));
                }
                cfg.log_max_bytes = n as u64;
            }
            "log_backups" => cfg.log_backups = checked_i32(key, intv(v)?)?,
            other => return Err(format!("unknown key {:?}", other)),
        }
        Ok(())
    }
}

fn normalize_clock_time_format(value: &str) -> String {
    match value {
        "hh:mm" => "HH:mm".into(),
        "hh:mm:ss" => "HH:mm:ss".into(),
        other => other.into(),
    }
}

fn nonnegative_u32(key: &str, value: i64) -> Result<u32, String> {
    u32::try_from(value).map_err(|_| format!("{key} must be a non-negative integer"))
}

fn checked_i32(key: &str, value: i64) -> Result<i32, String> {
    i32::try_from(value).map_err(|_| format!("{key} must fit in a 32-bit integer"))
}

/// Read one extra byte to distinguish a file at the limit from an oversized file.
pub(crate) fn read_config_prefix(path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
    let mut raw = Vec::new();
    std::fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut raw)?;
    Ok(raw)
}

fn resolve_include_path(source: &Path, include: &str) -> Result<PathBuf, String> {
    validate_config_string("include path", include)?;
    if include.contains('$') || include.contains('%') {
        return Err("include path must not contain environment-variable syntax".into());
    }
    let normalized = include.replace('\\', "/");
    for component in normalized.split('/') {
        if component == ".." {
            return Err("include path must not contain parent traversal".into());
        }
    }
    let candidate = Path::new(include);
    if candidate.has_root() || has_drive_prefix(include) {
        return Err("include path must be relative".into());
    }
    let dir = source.parent().unwrap_or(Path::new("."));
    Ok(dir.join(include))
}

fn has_drive_prefix(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        return true;
    }
    path.starts_with("\\\\")
}

/// Whitespace-separated tokenizer with `"..."`/`'...'` quoting. Only the
/// active quote delimiter and backslash are escaped inside quotes; ordinary
/// Windows path separators are preserved verbatim.
#[allow(unused_assignments)]
pub fn tokenize(line: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    let mut b = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut token_started = false;
    let mut raw_token_bytes = 0usize;

    macro_rules! flush {
        () => {
            if token_started {
                out.push(std::mem::take(&mut b));
                if out.len() > MAX_CONFIG_LIST_ITEMS + 1 {
                    return Err(format!(
                        "config directive exceeds limit of {} values",
                        MAX_CONFIG_LIST_ITEMS
                    ));
                }
                token_started = false;
                raw_token_bytes = 0;
            }
        };
    }
    macro_rules! write_rune {
        ($r:expr) => {
            b.push($r);
            if b.len() > MAX_CONFIG_TOKEN_BYTES {
                return Err(format!(
                    "config token exceeds limit of {} bytes",
                    MAX_CONFIG_TOKEN_BYTES
                ));
            }
        };
    }

    for r in line.chars() {
        let raw_len = r.len_utf8();
        if !escaped && quote.is_none() && (r == ' ' || r == '\t') {
            flush!();
            continue;
        }
        if !escaped && quote.is_none() && r == '#' && !token_started {
            break;
        }
        raw_token_bytes += raw_len;
        if raw_token_bytes > MAX_CONFIG_TOKEN_BYTES {
            return Err(format!(
                "config token exceeds limit of {} bytes",
                MAX_CONFIG_TOKEN_BYTES
            ));
        }
        if escaped {
            if r != quote.unwrap() && r != '\\' {
                write_rune!('\\');
            }
            write_rune!(r);
            token_started = true;
            escaped = false;
            continue;
        }
        if r == '\\' && quote.is_some() {
            escaped = true;
            token_started = true;
            continue;
        }
        if let Some(q) = quote {
            if r == q {
                quote = None;
            } else {
                write_rune!(r);
            }
            token_started = true;
            continue;
        }
        if r == '"' || r == '\'' {
            quote = Some(r);
            token_started = true;
            continue;
        }
        write_rune!(r);
        token_started = true;
    }
    if quote.is_some() {
        return Err("unterminated quote".into());
    }
    if escaped {
        write_rune!('\\');
    }
    flush!();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizer_handles_quotes_escapes_and_comments() {
        assert_eq!(tokenize("key one two").unwrap(), vec!["key", "one", "two"]);
        assert_eq!(
            tokenize("name \"John Smith\"").unwrap(),
            vec!["name", "John Smith"]
        );
        assert_eq!(
            tokenize("path C:\\dir\\file.txt").unwrap(),
            vec!["path", "C:\\dir\\file.txt"]
        );
        assert_eq!(
            tokenize("quoted \"back\\\\slash\"").unwrap(),
            vec!["quoted", "back\\slash"]
        );
        assert_eq!(tokenize("a b # trailing").unwrap(), vec!["a", "b"]);
        assert_eq!(tokenize("a#notcomment").unwrap(), vec!["a#notcomment"]);
        assert!(tokenize("bad \"unterminated").is_err());
        assert_eq!(tokenize("").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn standalone_rejects_includes_and_unknown_keys() {
        let err = parse_standalone(b"include foo.txt\n").unwrap_err();
        assert!(err.message.contains("standalone"));
        let err = parse_standalone(b"bogus_key 1\n").unwrap_err();
        assert!(err.message.contains("unknown key"));
    }

    #[test]
    fn standalone_parses_slots_and_defaults() {
        let cfg = parse_standalone(
            b"slot_0 HEADSET_BATTERY CPU_TEMP\nslot_1 FPS_CURRENT\nslot_2 GPU_TEMP\nslot_3 PACKET_LOSS\n",
        )
        .unwrap();
        assert_eq!(cfg.slots[0], vec!["HEADSET_BATTERY", "CPU_TEMP"]);
        assert_eq!(cfg.slots[1], vec!["FPS_CURRENT"]);
        assert_eq!(cfg.slots[2], vec!["GPU_TEMP"]);
        assert_eq!(cfg.slots[3], vec!["PACKET_LOSS"]);
        // A config touching no slots keeps all defaults.
        let cfg = parse_standalone(b"preview_scale 2\n").unwrap();
        assert_eq!(
            cfg.slots[0],
            vec!["HEADSET_BATTERY", "CPU_TEMP", "CONTROLLER_BATTERY"]
        );
    }

    #[test]
    fn legacy_discord_redirect_uri_is_accepted_as_a_no_op() {
        let cfg =
            parse_standalone(b"discord_redirect_uri https://legacy.invalid/callback\n").unwrap();
        assert_eq!(cfg.discord_redirect_uri, "https://legacy.invalid/callback");
    }

    /// WO-U46H #17: the joined value is capped, not only every token inside it.
    /// The real bounds, recomputed from the parser's own consts: the widest legal
    /// directive is `MAX_CONFIG_LIST_ITEMS` (256) tokens of
    /// `MAX_CONFIG_STRING_BYTES` (4,096) bytes plus the `MAX_CONFIG_LIST_ITEMS - 1`
    /// separators the join inserts = 1,048,831 bytes, which the shipped per-token
    /// check accepted for `date_format`, `time_format`, `logitech_friendly_name`
    /// and `presentmon_path`. The cap is `MAX_CONFIG_STRING_BYTES`, the unit the
    /// processor-list joined value already carries (`config.rs:748`), and the
    /// rejection happens on the summed token lengths, before the join allocates.
    #[test]
    fn joined_values_are_capped_at_the_documented_byte_limit() {
        let limit = MAX_CONFIG_STRING_BYTES;
        let read = |cfg: &Config, key: &str| -> String {
            match key {
                "date_format" => cfg.date_format.clone(),
                "time_format" => cfg.time_format.clone(),
                "logitech_friendly_name" => cfg.logitech_friendly_name.clone(),
                "custom_temp_label" => cfg.custom_temp_label.clone(),
                "presentmon_path" => cfg.presentmon_path.clone(),
                other => unreachable!("unmapped key {other}"),
            }
        };
        for key in [
            "date_format",
            "time_format",
            "logitech_friendly_name",
            "custom_temp_label",
            "presentmon_path",
        ] {
            // Exact limit as one token: accepted, and stored whole.
            let exact = parse_standalone(format!("{key} {}\n", "a".repeat(limit)).as_bytes())
                .unwrap_or_else(|error| panic!("{key} exact limit rejected: {error}"));
            assert_eq!(read(&exact, key).len(), limit, "{key} exact limit");
            // Exact limit spread over tokens: 2,047 + 1 + 2,048 = 4,096.
            let joined = format!(
                "{key} {} {}\n",
                "b".repeat(limit / 2 - 1),
                "c".repeat(limit / 2)
            );
            let exact = parse_standalone(joined.as_bytes())
                .unwrap_or_else(|error| panic!("{key} exact joined limit rejected: {error}"));
            assert_eq!(read(&exact, key).len(), limit, "{key} exact joined limit");
            // Over the limit by one byte through the join: every token is legal
            // per-token, so only the complete-value check can catch it.
            let over = format!(
                "{key} {} {}\n",
                "b".repeat(limit / 2),
                "c".repeat(limit / 2)
            );
            let error = reject(key, over);
            assert_eq!(error.line, 1, "{key}");
            assert_eq!(
                error.message,
                format!("{key} exceeds limit of {limit} bytes"),
                "{key}: over-join must name the key and the limit"
            );
            // The widest shipped-legal token shape: 256 x 4,096 bytes.
            let widest = format!(
                "{key} {}\n",
                vec!["a".repeat(limit); MAX_CONFIG_LIST_ITEMS].join(" ")
            );
            let error = reject(key, widest);
            assert_eq!(
                error.message,
                format!("{key} exceeds limit of {limit} bytes"),
                "{key}: the 1,048,831-byte value is refused, not built"
            );
        }
        // Unicode length: the unit is bytes, so 2,048 two-byte runes land exactly
        // on the limit and one more rune is over it.
        let exact_unicode =
            parse_standalone(format!("date_format {}\n", "\u{e9}".repeat(limit / 2)).as_bytes())
                .unwrap();
        assert_eq!(exact_unicode.date_format.chars().count(), limit / 2);
        assert_eq!(exact_unicode.date_format.len(), limit);
        let over_unicode = parse_standalone(
            format!("date_format {}\n", "\u{e9}".repeat(limit / 2 + 1)).as_bytes(),
        )
        .unwrap_err();
        assert!(
            over_unicode.message.contains("exceeds limit of 4096 bytes"),
            "{over_unicode}"
        );
        // Two multibyte tokens that each pass the per-token check, joined over it.
        let joined_unicode = parse_standalone(
            format!(
                "date_format {} {}\n",
                "\u{e9}".repeat(limit / 4),
                "\u{e9}".repeat(limit / 4)
            )
            .as_bytes(),
        )
        .unwrap_err();
        assert_eq!(
            joined_unicode.message,
            "date_format exceeds limit of 4096 bytes".to_string(),
            "the joined multibyte value is 4,097 bytes"
        );
        // The processor-list keys keep the same cap and now report the key, since
        // the complete value is checked before the list is parsed.
        let ccd = parse_standalone(
            format!(
                "ccd_cache_processors {} {}\n",
                "0".repeat(limit / 2),
                "1".repeat(limit / 2)
            )
            .as_bytes(),
        )
        .unwrap_err();
        assert_eq!(
            ccd.message,
            "ccd_cache_processors exceeds limit of 4096 bytes"
        );
        // A legal short multi-token value still joins, so the cap is not a ban.
        let ok = parse_standalone(b"date_format dd MMM yyyy\ntime_format HH:mm:ss\n").unwrap();
        assert_eq!(ok.date_format, "dd MMM yyyy");
        assert_eq!(ok.time_format, "HH:mm:ss");
    }

    /// The parse error of a directive whose value is over the joined cap; a value
    /// that parses is the defect this test is written for.
    fn reject(key: &str, line: String) -> ParseError {
        match parse_standalone(line.as_bytes()) {
            Ok(_) => panic!("{key} accepted a value over the joined cap"),
            Err(error) => error,
        }
    }

    #[test]
    fn duplicate_keys_rejected_with_line_diagnostics() {
        let err = parse_standalone(b"preview_scale 3\npreview_scale 4\n").unwrap_err();
        assert_eq!(err.line, 2);
        assert!(err.message.contains("duplicate key"));
    }

    #[test]
    fn discord_fulldash_is_an_opt_in_boolean() {
        assert!(
            parse_standalone(b"discord_fulldash 1\n")
                .unwrap()
                .discord_fulldash
        );
        assert!(
            !parse_standalone(b"discord_fulldash 0\n")
                .unwrap()
                .discord_fulldash
        );
        assert!(!parse_standalone(b"").unwrap().discord_fulldash);
        assert!(parse_standalone(b"discord_fulldash 2\n").is_err());
    }

    #[test]
    fn auto_intervals_map_to_defaults() {
        let cfg =
            parse_standalone(b"telemetry_interval_ms auto\nrender_interval_ms 250\n").unwrap();
        assert_eq!(cfg.telemetry_interval, Duration::from_millis(300));
        assert_eq!(cfg.render_interval, Duration::from_millis(250));
        assert_eq!(cfg.headset_poll, Duration::from_secs(300));
        assert_eq!(cfg.headset_stale_after, Duration::from_secs(1200));

        let cfg = parse_standalone(b"headset_poll_ms auto\nheadset_stale_ms auto\n").unwrap();
        assert_eq!(cfg.headset_poll, Duration::from_secs(300));
        assert_eq!(cfg.headset_stale_after, Duration::from_secs(1200));

        let cfg = parse_standalone(b"headset_poll_ms 15000\nheadset_stale_ms 45000\n").unwrap();
        assert_eq!(cfg.headset_poll, Duration::from_secs(15));
        assert_eq!(cfg.headset_stale_after, Duration::from_secs(45));
    }

    #[test]
    fn legacy_headset_stale_timeout_preserves_the_automatic_poll() {
        for profile in [
            b"headset_poll_ms AUTO\nheadset_stale_ms 30000\n".as_slice(),
            b"headset_stale_ms 15000\nheadset_poll_ms auto\n".as_slice(),
            b"headset_stale_ms 299999\n".as_slice(),
        ] {
            let parsed = parse_standalone(profile).unwrap();
            assert_eq!(parsed.headset_poll, Duration::from_secs(15));
        }
        assert_eq!(
            parse_standalone(b"headset_stale_ms 30000\n")
                .unwrap()
                .headset_stale_after,
            Duration::from_secs(30)
        );
        assert!(parse_standalone(b"headset_poll_ms 300000\nheadset_stale_ms 30000\n").is_err());
        assert!(parse_standalone(b"headset_poll_ms auto\nheadset_stale_ms 14999\n").is_err());
        let parsed = parse_standalone(b"headset_poll_ms 4000\nheadset_stale_ms 5000\n").unwrap();
        assert_eq!(parsed.headset_poll, Duration::from_secs(4));
    }

    #[test]
    fn presentmon_pane_modes_use_standard_boolean_grammar() {
        let cfg = parse_standalone(b"presentmon_deferred 0\npresentmon_persist yes\n").unwrap();
        assert!(!cfg.presentmon_deferred);
        assert!(cfg.presentmon_persist);
        for key in ["presentmon_deferred", "presentmon_persist"] {
            let error = parse_standalone(format!("{key} maybe\n").as_bytes()).unwrap_err();
            assert_eq!(error.line, 1);
            assert!(error.message.contains("must be 0/1 or true/false"));
        }
    }

    /// WO-REMOVE-ALERTS: `render_interval_ms` keeps its own grammar and `25..5000` bound; the
    /// retired rule that coupled a slow cadence to the temperature-warning switches is gone.
    #[test]
    fn render_interval_accepts_auto_and_its_own_bounds_without_any_warning_rule() {
        let cfg = parse_standalone(b"render_interval_ms auto\n").unwrap();
        assert_eq!(cfg.render_interval, Duration::from_millis(100));
        for value in ["101", "5000"] {
            assert!(
                parse_standalone(format!("render_interval_ms {value}\n").as_bytes()).is_ok(),
                "rejected {value} with no warning setting present"
            );
        }
        for value in ["24", "5001"] {
            assert!(
                parse_standalone(format!("render_interval_ms {value}\n").as_bytes()).is_err(),
                "accepted the out-of-bound {value}"
            );
        }
    }

    #[test]
    fn older_alert_settings_do_not_block_startup_or_change_active_settings() {
        let cfg = parse_standalone(
            b"headset_poll_ms auto\nheadset_stale_ms auto\n\
              headset_warn_percent 25\nheadset_critical_percent 0\nheadset_estimate_hours 1\n\
              warning 1\ntemperature_warning_enabled 1\nmemory_warning_enabled 1\n\
              cpu_temp_warning 85\ncpu_temp_critical 95\n\
              gpu_temp_warning 80\ngpu_temp_critical 90\nmemory_warning 90\nvmem_warning 90\n\
              critical_alert_linger_ms 1000\nbottleneck_sustain_ms 6000\n\
              bottleneck_cpu_percent 85\nbottleneck_gpu_percent 95\n\
              bottleneck_memory_percent 90\nbottleneck_disk_mbps 60\n\
              render_interval_ms 250\nslot_0 HEADSET_BATTERY bottleneck CPU_TEMP\n\
              slot_1 ALERTS BOTTLENECK\nslot_2 PROC_HANG FPS_1LOW\n",
        )
        .unwrap();
        assert_eq!(cfg.headset_poll, Duration::from_secs(300));
        assert_eq!(cfg.headset_stale_after, Duration::from_secs(1200));
        assert_eq!(cfg.render_interval, Duration::from_millis(250));
        assert_eq!(cfg.slots[0], ["HEADSET_BATTERY", "CPU_TEMP"]);
        assert_eq!(cfg.slots[1], ["CLOCK"]);
        assert_eq!(cfg.slots[2], ["PROC_HANG", "FPS_1LOW"]);
        let error = parse_standalone(b"headset_warning_percent 25\n").unwrap_err();
        assert!(error.message.contains("unknown key"));
    }

    #[test]
    fn other_retired_and_unknown_module_tokens_are_rejected_in_slot_lists() {
        for token in ["CPU_CACHE_TEMP", "cpu_freq_temp", "BOGUS_OPTION"] {
            let error =
                parse_standalone(format!("slot_3 {token} THERMALS\n").as_bytes()).unwrap_err();
            assert!(
                error.message.contains("unknown button option")
                    && error.message.to_uppercase().contains(&token.to_uppercase()),
                "{token}: {error}"
            );
        }
        assert!(parse_standalone(b"slot_3 THERMALS POWER_LIMIT\n").is_ok());
        assert!(parse_standalone(b"slot_2 PROC_HANG FPS_1LOW\n").is_ok());
    }

    #[test]
    fn main_display_accepts_only_current_integer_layouts() {
        for value in 1..=3 {
            assert_eq!(
                parse_standalone(format!("main_display {value}\n").as_bytes())
                    .unwrap()
                    .main_display,
                value
            );
        }
        for value in ["0", "4", "1.5", "9223372036854775808"] {
            assert!(
                parse_standalone(format!("main_display {value}\n").as_bytes()).is_err(),
                "accepted {value}"
            );
        }
    }

    #[test]
    fn parses_network_modules_and_asymmetric_graph_ceilings() {
        let cfg = parse_standalone(
            b"slot_0 NET_IN NET_OUT NET_BOTH NET_IN_GRAPH NET_OUT_GRAPH NET_GRAPH\nnetwork_graph_ceiling_download_mbps 2500.5\nnetwork_graph_ceiling_upload_mbps 40\n",
        )
        .unwrap();
        assert_eq!(cfg.network_graph_ceiling_download_mbps, 2500.5);
        assert_eq!(cfg.network_graph_ceiling_upload_mbps, 40.0);
        assert_eq!(
            cfg.slots[0],
            vec![
                "NET_IN",
                "NET_OUT",
                "NET_BOTH",
                "NET_IN_GRAPH",
                "NET_OUT_GRAPH",
                "NET_GRAPH"
            ]
        );
        for key in [
            "network_graph_ceiling_download_mbps",
            "network_graph_ceiling_upload_mbps",
            "network_graph_ceiling_mbps",
        ] {
            assert!(parse_standalone(format!("{key} 0\n").as_bytes()).is_err());
            assert!(parse_standalone(format!("{key} NaN\n").as_bytes()).is_err());
        }
    }

    #[test]
    fn legacy_network_ceiling_sets_both_and_mixed_spelling_order_wins() {
        let legacy = parse_standalone(b"network_graph_ceiling_mbps 75\n").unwrap();
        assert_eq!(legacy.network_graph_ceiling_download_mbps, 75.0);
        assert_eq!(legacy.network_graph_ceiling_upload_mbps, 75.0);

        let canonical_last = parse_standalone(
            b"network_graph_ceiling_mbps 75\nnetwork_graph_ceiling_download_mbps 1000\nnetwork_graph_ceiling_upload_mbps 40\n",
        )
        .unwrap();
        assert_eq!(canonical_last.network_graph_ceiling_download_mbps, 1000.0);
        assert_eq!(canonical_last.network_graph_ceiling_upload_mbps, 40.0);

        let legacy_last = parse_standalone(
            b"network_graph_ceiling_download_mbps 1000\nnetwork_graph_ceiling_upload_mbps 40\nnetwork_graph_ceiling_mbps 75\n",
        )
        .unwrap();
        assert_eq!(legacy_last.network_graph_ceiling_download_mbps, 75.0);
        assert_eq!(legacy_last.network_graph_ceiling_upload_mbps, 75.0);

        for key in [
            "network_graph_ceiling_download_mbps",
            "network_graph_ceiling_upload_mbps",
            "network_graph_ceiling_mbps",
        ] {
            let error = parse_standalone(format!("{key} 10\n{key} 20\n").as_bytes()).unwrap_err();
            assert!(error.message.contains("duplicate key"), "{key}: {error}");
        }
    }

    #[test]
    fn parses_module_expansion_contract_and_keeps_old_configs_valid() {
        let cfg = parse_standalone(
            b"cpu_temp_max_c 88\ngpu_temp_max_c 89\ndisk_graph_ceiling_mbps 2000\nfps_graph_ceiling 360\ncpu_fan_max_rpm 1800\nhwinfo_cpu_temp_sensor \"CPU Exact Case\"\nhwinfo_cpu_temp_reading \"CPU Package\"\nhwinfo_custom_temp_sensor \"ASUS EC\"\nhwinfo_custom_temp_reading \"Water_In\"\ncustom_temp_label WATER\ncustom_temp_decimals 1\nhwinfo_total_power_sensor System\nhwinfo_total_power_reading Total\nslot_0 cpu_load_graph system_battery power_limit custom_temp\n",
        )
        .unwrap();
        assert_eq!(
            cfg.slots[0],
            vec![
                "CPU_LOAD_GRAPH",
                "SYSTEM_BATTERY",
                "POWER_LIMIT",
                "CUSTOM_TEMP"
            ]
        );
        assert_eq!(cfg.cpu_temp_max_c, 88.0);
        assert_eq!(cfg.gpu_temp_max_c, 89.0);
        assert_eq!(cfg.cpu_fan_max_rpm, 1800);
        assert_eq!(cfg.hwinfo_cpu_temp_sensor, "CPU Exact Case");
        assert_eq!(cfg.hwinfo_cpu_temp_reading, "CPU Package");
        assert_eq!(cfg.hwinfo_custom_temp_sensor, "ASUS EC");
        assert_eq!(cfg.hwinfo_custom_temp_reading, "Water_In");
        assert_eq!(cfg.custom_temp_label, "WATER");
        assert_eq!(cfg.custom_temp_decimals, 1);
        assert!(parse_standalone(b"preview_scale 2\nhang_button 3\n").is_ok());
        assert!(parse_standalone(b"hwinfo_cpu_temp_sensor CPU\n").is_err());
        assert!(parse_standalone(b"hwinfo_custom_temp_sensor \"ASUS EC\"\n").is_err());
        assert!(parse_standalone(b"hwinfo_custom_temp_reading \"Water_In\"\n").is_err());
        assert!(parse_standalone(b"custom_temp_label \"\"\n").is_err());
        assert!(parse_standalone(b"custom_temp_decimals 2\n").is_err());
        assert!(parse_standalone(b"custom_temp_decimals -1\n").is_err());
        assert!(parse_standalone(b"hwinfo_cpu_power_sensor CPU\n").is_err());
    }

    #[test]
    fn invalid_values_report_file_and_line() {
        // Value-level errors are caught by post-parse validation, which
        // carries no line info (matching the Go implementation's Validate).
        let err = parse_standalone(b"preview_mode bogus\n").unwrap_err();
        assert_eq!(err.file, "standalone-configuration");
        assert!(err.message.contains("preview_mode"));
        // Tokenizer-level errors do carry line diagnostics.
        let err = parse_standalone(b"preview_scale 3\nbad \"quote\n").unwrap_err();
        assert_eq!(err.line, 2);
    }

    #[test]
    fn integer_fields_reject_lossy_i32_conversion() {
        for key in [
            "preview_scale",
            "main_display",
            "custom_temp_decimals",
            "controller_index",
            "network_probe_window",
            "discord_max_speakers",
            "hang_button",
            "hang_failures_required",
            "log_backups",
        ] {
            for value in [i64::from(i32::MIN) - 1, i64::from(i32::MAX) + 1] {
                let error = parse_standalone(format!("{key} {value}\n").as_bytes()).unwrap_err();
                assert!(error.message.contains("32-bit"), "{key}: {error}");
                assert_eq!(error.line, 1);
            }
        }
        assert!(checked_i32("test", i64::from(i32::MIN)).is_ok());
        assert!(checked_i32("test", i64::from(i32::MAX)).is_ok());
        assert!(parse_standalone(b"cpu_fan_max_rpm 4294967296\n")
            .unwrap_err()
            .message
            .contains("non-negative"));
    }

    #[test]
    fn include_rejects_traversal_and_absolute() {
        let dir = std::env::temp_dir().join(format!("lcdsirplus-cfg-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let main = dir.join("main.txt");
        std::fs::write(&main, "include ..\\escape.txt\n").unwrap();
        let err = load(&main).unwrap_err();
        assert!(err.message.contains("parent traversal"));
        std::fs::write(&main, "include C:\\Windows\\evil.txt\n").unwrap();
        let err = load(&main).unwrap_err();
        assert!(err.message.contains("relative"));
        for include in [r"\override.txt", "/override.txt"] {
            assert_eq!(
                resolve_include_path(&main, include).unwrap_err(),
                "include path must be relative"
            );
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn include_cycle_detected() {
        let dir = std::env::temp_dir().join(format!("lcdsirplus-cfg-cycle-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let main = dir.join("main.txt");
        let inc = dir.join("inc.txt");
        std::fs::write(&main, "preview_scale 2\ninclude inc.txt\n").unwrap();
        std::fs::write(&inc, "include main.txt\n").unwrap();
        let err = load(&main).unwrap_err();
        assert!(err.message.contains("cycle"), "got: {}", err.message);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn include_overrides_primary_values() {
        let dir = std::env::temp_dir().join(format!("lcdsirplus-cfg-ovr-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let main = dir.join("main.txt");
        std::fs::write(&main, "preview_scale 2\ninclude local.txt\n").unwrap();
        std::fs::write(dir.join("local.txt"), "preview_scale 5\n").unwrap();
        let loaded = load(&main).unwrap();
        assert_eq!(loaded.config.preview_scale, 5);
        assert_eq!(loaded.files.len(), 2);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn headset_compatibility_uses_the_last_poll_setting_across_includes() {
        let dir = std::env::temp_dir().join(format!("lcdsirplus-headset-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("main.txt");
        let included = dir.join("headset.txt");
        std::fs::write(
            &path,
            "headset_poll_ms 300000\ninclude headset.txt\nheadset_stale_ms 30000\n",
        )
        .unwrap();
        std::fs::write(&included, "headset_poll_ms auto\n").unwrap();
        let auto = load(&path);
        std::fs::write(&included, "headset_poll_ms 300000\n").unwrap();
        let explicit = load(&path);
        std::fs::remove_file(included).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();

        let auto = auto.unwrap().config;
        assert_eq!(auto.headset_poll, Duration::from_secs(15));
        assert_eq!(auto.headset_stale_after, Duration::from_secs(30));
        assert!(explicit.is_err());
    }

    #[test]
    fn network_ceiling_assignments_follow_include_position() {
        let dir =
            std::env::temp_dir().join(format!("lcdsirplus-net-ceiling-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let main = dir.join("main.txt");
        let local = dir.join("local.txt");
        std::fs::write(
            &main,
            "network_graph_ceiling_download_mbps 1000\ninclude local.txt\nnetwork_graph_ceiling_upload_mbps 40\n",
        )
        .unwrap();
        std::fs::write(&local, "network_graph_ceiling_mbps 75\n").unwrap();
        let loaded = load(&main).unwrap();
        assert_eq!(loaded.config.network_graph_ceiling_download_mbps, 75.0);
        assert_eq!(loaded.config.network_graph_ceiling_upload_mbps, 40.0);

        std::fs::write(&main, "network_graph_ceiling_mbps 75\ninclude local.txt\n").unwrap();
        std::fs::write(&local, "network_graph_ceiling_download_mbps 1000\n").unwrap();
        let loaded = load(&main).unwrap();
        assert_eq!(loaded.config.network_graph_ceiling_download_mbps, 1000.0);
        assert_eq!(loaded.config.network_graph_ceiling_upload_mbps, 75.0);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn clock_time_format_parses_two_supported_options_and_preserves_legacy_time_format() {
        let defaults = parse_standalone(b"").unwrap();
        assert_eq!(defaults.clock_time_format, "HH:mm");
        assert_eq!(defaults.time_format, "HH:mm:ss");

        let with_seconds = parse_standalone(b"clock_time_format HH:mm:ss\n").unwrap();
        assert_eq!(with_seconds.clock_time_format, "HH:mm:ss");

        let lowercase = parse_standalone(b"clock_time_format hh:mm:ss\n").unwrap();
        assert_eq!(lowercase.clock_time_format, "HH:mm:ss");

        let lowercase_minutes = parse_standalone(b"clock_time_format hh:mm\n").unwrap();
        assert_eq!(lowercase_minutes.clock_time_format, "HH:mm");

        // Legacy compatibility key continues accepting arbitrary non-empty values independently.
        let legacy = parse_standalone(b"time_format h:mm tt\nclock_time_format HH:mm\n").unwrap();
        assert_eq!(legacy.time_format, "h:mm tt");
        assert_eq!(legacy.clock_time_format, "HH:mm");

        for bad in [
            "clock_time_format\n",
            "clock_time_format \"\"\n",
            "clock_time_format bogus\n",
            "clock_time_format HH:mm extra\n",
        ] {
            assert!(
                parse_standalone(bad.as_bytes()).is_err(),
                "accepted {bad:?}"
            );
        }
    }

    #[test]
    fn cpu_bar_mode_parses_combined_and_per_core_case_insensitively() {
        let defaults = parse_standalone(b"").unwrap();
        assert_eq!(defaults.cpu_bar_mode, "combined");

        let per_core = parse_standalone(b"cpu_bar_mode per_core\n").unwrap();
        assert_eq!(per_core.cpu_bar_mode, "per_core");

        let uppercase = parse_standalone(b"cpu_bar_mode PER_CORE\n").unwrap();
        assert_eq!(uppercase.cpu_bar_mode, "per_core");

        let combined = parse_standalone(b"cpu_bar_mode COMBINED\n").unwrap();
        assert_eq!(combined.cpu_bar_mode, "combined");

        for bad in [
            "cpu_bar_mode\n",
            "cpu_bar_mode \"\"\n",
            "cpu_bar_mode bogus\n",
            "cpu_bar_mode per_core extra\n",
        ] {
            assert!(
                parse_standalone(bad.as_bytes()).is_err(),
                "accepted {bad:?}"
            );
        }
    }

    #[test]
    fn network_bars_swap_parses_boolean_values() {
        let defaults = parse_standalone(b"").unwrap();
        assert!(!defaults.network_bars_swap);

        assert!(
            parse_standalone(b"network_bars_swap 1\n")
                .unwrap()
                .network_bars_swap
        );
        assert!(
            parse_standalone(b"network_bars_swap true\n")
                .unwrap()
                .network_bars_swap
        );
        assert!(
            !parse_standalone(b"network_bars_swap 0\n")
                .unwrap()
                .network_bars_swap
        );

        for bad in [
            "network_bars_swap\n",
            "network_bars_swap bogus\n",
            "network_bars_swap 1 extra\n",
        ] {
            assert!(
                parse_standalone(bad.as_bytes()).is_err(),
                "accepted {bad:?}"
            );
        }
    }
}
