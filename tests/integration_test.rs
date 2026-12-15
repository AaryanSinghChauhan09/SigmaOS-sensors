use sigmaos_sensors::{format_label, format_value, scan_all, Reading};
use std::fs;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    let base = std::env::temp_dir().join(format!(
        "sensors-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let hw = base.join("hwmon0");
    fs::create_dir_all(&hw).unwrap();
    fs::write(hw.join("name"), "testchip\n").unwrap();
    fs::write(hw.join("temp1_input"), "45000\n").unwrap();
    fs::write(hw.join("temp1_label"), "Core 0\n").unwrap();
    fs::write(hw.join("temp2_input"), "46000\n").unwrap();
    fs::write(hw.join("fan1_input"), "3000\n").unwrap();
    fs::write(hw.join("in0_input"), "12150\n").unwrap();
    fs::write(hw.join("in0_label"), "Vcore\n").unwrap();
    base
}

#[test]
fn scans_hwmon_inputs() {
    let base = fixture();
    let chips = scan_all(&base).unwrap();
    assert_eq!(chips.len(), 1);
    let c = &chips[0];
    assert_eq!(c.name, "testchip");
    assert_eq!(c.readings.len(), 4);
    let t1 = c
        .readings
        .iter()
        .find(|r| r.kind == "temp" && r.index == 1)
        .unwrap();
    assert_eq!(t1.raw, 45000);
    assert_eq!(t1.label, "Core 0");
    assert_eq!(format_value(t1), "+45.0°C");
    let in0 = c.readings.iter().find(|r| r.kind == "in").unwrap();
    assert_eq!(format_value(in0), "12.150 V");
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn formats_all_kinds() {
    let r = |kind: &str, raw: i64| Reading {
        kind: kind.into(),
        index: 1,
        label: String::new(),
        raw,
        unit: "",
    };
    assert_eq!(format_value(&r("fan", 2500)), "2500 RPM");
    assert_eq!(format_value(&r("curr", 500)), "0.500 A");
    assert_eq!(format_value(&r("power", 5_500_000)), "5.500 W");
    assert_eq!(format_label(&r("temp", 0)), "temp1");
}
