#![forbid(unsafe_code)]

//! sensors — hardware monitor reader.

use sigmaos_sensors::{format_label, format_value, scan_all};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "sensors [OPTIONS]
Show hardware sensor readings.

Options:
  -u, --no-fan       hide fan sensors
  -c, --no-current   hide current sensors
  -A, --no-adapter   hide adapter lines
  -j, --json         JSON output (subset)
  -m, --min          min values (not supported)
  -h, --help         this help
  -V, --version      version
";

fn main() -> ExitCode {
    let mut no_fan = false;
    let mut no_current = false;
    let mut no_adapter = false;
    let mut json = false;
    for a in env::args().skip(1) {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("sensors 0.1.0 (SigmaOS)");
                return ExitCode::SUCCESS;
            }
            "-u" | "--no-fan" => no_fan = true,
            "-c" | "--no-current" => no_current = true,
            "-A" | "--no-adapter" => no_adapter = true,
            "-j" | "--json" => json = true,
            "-m" | "--min" => {}
            _ if a.starts_with('-') => {
                eprintln!("sensors: invalid option: {a}");
                return ExitCode::from(1);
            }
            _ => {}
        }
    }
    let hwmon = PathBuf::from("/sys/class/hwmon");
    let chips = match scan_all(&hwmon) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("sensors: {e}");
            return ExitCode::from(1);
        }
    };
    if json {
        let mut out = String::from("{\"chips\":[");
        let mut first = true;
        for chip in &chips {
            if !first {
                out.push(',');
            }
            first = false;
            out.push_str(&format!(
                "{{\"name\":\"{}\",\"adapter\":\"{}\",\"sensors\":[",
                chip.name, chip.adapter
            ));
            let mut sf = true;
            for r in &chip.readings {
                if (no_fan && r.kind == "fan") || (no_current && r.kind == "curr") {
                    continue;
                }
                if !sf {
                    out.push(',');
                }
                sf = false;
                out.push_str(&format!(
                    "{{\"label\":\"{}\",\"value\":\"{}\"}}",
                    format_label(r),
                    format_value(r)
                ));
            }
            out.push_str("]}");
        }
        out.push_str("]}");
        println!("{out}");
        return ExitCode::SUCCESS;
    }
    let mut out = String::new();
    for chip in &chips {
        out.push_str(&format!("{}\n", chip.name));
        if !no_adapter {
            out.push_str(&format!("Adapter: {}\n", chip.adapter));
        }
        for r in &chip.readings {
            if (no_fan && r.kind == "fan") || (no_current && r.kind == "curr") {
                continue;
            }
            out.push_str(&format!("  {}: {}\n", format_label(r), format_value(r)));
        }
        out.push('\n');
    }
    print!("{out}");
    ExitCode::SUCCESS
}
