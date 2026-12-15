//! SigmaOS-sensors — sensors(1)-compatible hwmon reader.
//!
//! Scans `/sys/class/hwmon/hwmonN` (parameterizable): chip `name`,
//! `tempN_input`/`tempN_label`, `fanN_input`/`fanN_label`,
//! `inN_input`/`inN_label`, `currN_*`, `powerN_*`. Renders
//! lm-sensors-style grouped output.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// I/O failure.
    #[error("{0}")]
    Io(#[from] io::Error),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// One sensor reading.
#[derive(Debug, Clone)]
pub struct Reading {
    /// Sensor kind: temp/fan/in/curr/power/energy.
    pub kind: String,
    /// Index N.
    pub index: u32,
    /// Label (e.g. "Core 0", "Vcore").
    pub label: String,
    /// Raw value from sysfs.
    pub raw: i64,
    /// Unit string.
    pub unit: &'static str,
}

/// One hwmon chip.
#[derive(Debug, Clone, Default)]
pub struct Chip {
    /// Device name (e.g. "coretemp", "nvme").
    pub name: String,
    /// hwmon directory name.
    pub dir_name: String,
    /// Adapter description.
    pub adapter: String,
    /// Readings.
    pub readings: Vec<Reading>,
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_i64(path: &Path) -> Option<i64> {
    read_trim(path)?.parse().ok()
}

fn detect_adapter(hwmon_dir: &Path) -> String {
    // Resolve device symlink: /sys/class/hwmon/hwmonN/device -> ...
    if let Ok(target) = fs::read_link(hwmon_dir.join("device")) {
        // Resolve fully — bus type may be several levels up.
        let resolved = fs::canonicalize(hwmon_dir.join("device")).unwrap_or(target);
        let s = resolved.to_string_lossy().to_string();
        if s.contains("/acpi/") || s.contains("ACPI") {
            return "ACPI interface".into();
        }
        if s.contains("isa") {
            return "ISA adapter".into();
        }
        if s.contains("pci") {
            return "PCI adapter".into();
        }
        if s.contains("platform") {
            return "Platform adapter".into();
        }
    }
    "Virtual device".into()
}

/// Scan one hwmon directory.
pub fn scan_chip(dir: &Path) -> ComponentResult<Chip> {
    let name = read_trim(&dir.join("name"))
        .unwrap_or_else(|| dir.file_name().unwrap().to_string_lossy().to_string());
    let dir_name = dir.file_name().unwrap().to_string_lossy().to_string();
    let adapter = detect_adapter(dir);
    let mut chip = Chip {
        name,
        dir_name,
        adapter,
        readings: Vec::new(),
    };

    // Collect input files: <kind><N>_input
    let mut inputs: BTreeMap<(String, u32), i64> = BTreeMap::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().to_string();
            // pattern: kind + digits + "_input"
            if !fname.ends_with("_input") {
                continue;
            }
            let stem = &fname[..fname.len() - 6];
            // split trailing digits
            let digits_start = stem
                .find(|c: char| c.is_ascii_digit())
                .unwrap_or(stem.len());
            if digits_start == stem.len() {
                continue;
            }
            let kind = stem[..digits_start].to_string();
            let idx: u32 = stem[digits_start..].parse().unwrap_or(0);
            if let Some(v) = read_i64(&e.path()) {
                inputs.insert((kind.clone(), idx), v);
            }
        }
    }
    for ((kind, idx), raw) in inputs {
        // find label: <kind><idx>_label
        let label_path = dir.join(format!("{kind}{idx}_label"));
        let label = read_trim(&label_path).unwrap_or_default();
        let unit = match kind.as_str() {
            "temp" => "°C",
            "fan" => "RPM",
            "in" => "V",
            "curr" => "A",
            "power" => "W",
            "energy" => "J",
            _ => "",
        };
        chip.readings.push(Reading {
            kind,
            index: idx,
            label,
            raw,
            unit,
        });
    }
    Ok(chip)
}

/// Scan all hwmon devices under `class_hwmon` (e.g. /sys/class/hwmon).
pub fn scan_all(class_hwmon: &Path) -> ComponentResult<Vec<Chip>> {
    let mut chips = Vec::new();
    let rd = match fs::read_dir(class_hwmon) {
        Ok(r) => r,
        Err(_) => return Ok(chips),
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            chips.push(scan_chip(&p)?);
        }
    }
    Ok(chips)
}

/// Format a reading value in lm-sensors style.
pub fn format_value(r: &Reading) -> String {
    match r.kind.as_str() {
        "temp" => {
            let c = r.raw as f64 / 1000.0;
            format!("{:+.1}°C", c)
        }
        "fan" => format!("{} RPM", r.raw),
        "in" => {
            // millivolts → volts with 3 decimals
            format!("{:.3} V", r.raw as f64 / 1000.0)
        }
        "curr" => format!("{:.3} A", r.raw as f64 / 1000.0),
        "power" => format!("{:.3} W", r.raw as f64 / 1_000_000.0),
        _ => r.raw.to_string(),
    }
}

/// lm-sensors-style label for a reading.
pub fn format_label(r: &Reading) -> String {
    if !r.label.is_empty() {
        r.label.clone()
    } else {
        match r.kind.as_str() {
            "temp" => format!("temp{}", r.index),
            "fan" => format!("fan{}", r.index),
            "in" => format!("in{}", r.index),
            "curr" => format!("curr{}", r.index),
            "power" => format!("power{}", r.index),
            _ => format!("{}{}", r.kind, r.index),
        }
    }
}
