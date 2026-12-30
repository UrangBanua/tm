use super::*;

#[test]
fn speed_unit_labels_round_trip_through_config_values() {
    let units = [
        (SpeedUnit::Auto, "Auto"),
        (SpeedUnit::Kilobyte, "kB"),
        (SpeedUnit::Kilobit, "kb"),
        (SpeedUnit::Kibibyte, "KiB"),
        (SpeedUnit::Kibibit, "Kib"),
        (SpeedUnit::Megabyte, "MB"),
        (SpeedUnit::Mebibyte, "MiB"),
    ];

    for (unit, label) in units {
        assert_eq!(unit.label(), label);
        assert_eq!(unit.config_value(), label);
        assert_eq!(SpeedUnit::from_config_value(label), Some(unit));
    }
    assert_eq!(SpeedUnit::from_config_value("unknown"), None);
}

#[test]
fn auto_unit_uses_bit_formatting_for_network_speeds() {
    assert_eq!(format_rate_with_unit(0.0, SpeedUnit::Auto), "0 b/s");
    assert_eq!(format_rate_with_unit(1536.0, SpeedUnit::Auto), "12.3 kb/s");
    assert_eq!(
        format_rate_with_unit(1_572_864.0, SpeedUnit::Auto),
        "12.6 Mb/s"
    );
    assert_eq!(
        format_rate_with_unit(1_572_864_000.0, SpeedUnit::Auto),
        "12.6 Gb/s"
    );
}

#[test]
fn formats_fixed_byte_and_bit_units() {
    assert_eq!(
        format_rate_with_unit(1536.0, SpeedUnit::Kilobyte),
        "1.5 kB/s"
    );
    assert_eq!(
        format_rate_with_unit(1536.0, SpeedUnit::Kilobit),
        "12.3 kb/s"
    );
    assert_eq!(
        format_rate_with_unit(1536.0, SpeedUnit::Kibibyte),
        "1.5 KiB/s"
    );
    assert_eq!(
        format_rate_with_unit(1536.0, SpeedUnit::Kibibit),
        "12.0 Kib/s"
    );
    assert_eq!(
        format_rate_with_unit(1_000_000.0, SpeedUnit::Megabyte),
        "1.0 MB/s"
    );
    assert_eq!(
        format_rate_with_unit(1_048_576.0, SpeedUnit::Mebibyte),
        "1.0 MiB/s"
    );
}

#[test]
fn fixed_units_reject_negative_rates() {
    for unit in [
        SpeedUnit::Kilobyte,
        SpeedUnit::Kilobit,
        SpeedUnit::Kibibyte,
        SpeedUnit::Kibibit,
        SpeedUnit::Megabyte,
        SpeedUnit::Mebibyte,
    ] {
        assert_eq!(format_rate_with_unit(-1.0, unit), "--");
    }
}

#[test]
fn formats_zero_bytes_per_second() {
    assert_eq!(format_rate(0.0), "0 b/s");
}

#[test]
fn formats_auto_kilobits_per_second() {
    assert_eq!(format_rate(1536.0), "12.3 kb/s");
}

#[test]
fn formats_auto_megabits_per_second() {
    assert_eq!(format_rate(1_572_864.0), "12.6 Mb/s");
}

// Pengujian helper format persentase dan VRAM.
#[test]
fn formats_percent_normal_values() {
    assert_eq!(format_percent("CPU", Some(25.0)), "CPU 25%");
    assert_eq!(format_percent("GPU", Some(18.0)), "GPU 18%");
    assert_eq!(format_percent("CPU", Some(0.0)), "CPU 0%");
    assert_eq!(format_percent("GPU", Some(100.0)), "GPU 100%");
}

#[test]
fn formats_ram_gb_normal_and_rounded_values() {
    assert_eq!(format_ram_gb(Some(0.0)), "RAM 0.0 GB");
    assert_eq!(format_ram_gb(Some(4.2)), "RAM 4.2 GB");
    assert_eq!(format_ram_gb(Some(4.26)), "RAM 4.3 GB");
    assert_eq!(format_ram_gb(Some(16.0)), "RAM 16.0 GB");
}

#[test]
fn formats_ram_gb_invalid_or_missing_as_placeholder() {
    assert_eq!(format_ram_gb(None), "RAM --");
    assert_eq!(format_ram_gb(Some(-0.1)), "RAM --");
    assert_eq!(format_ram_gb(Some(f64::NAN)), "RAM --");
    assert_eq!(format_ram_gb(Some(f64::INFINITY)), "RAM --");
    assert_eq!(format_ram_gb(Some(f64::NEG_INFINITY)), "RAM --");
}

#[test]
fn formats_percent_clamps_and_rounds() {
    assert_eq!(format_percent("CPU", Some(24.6)), "CPU 25%");
    assert_eq!(format_percent("RAM", Some(61.4)), "RAM 61%");
    assert_eq!(format_percent("GPU", Some(150.0)), "GPU 100%");
}

#[test]
fn formats_percent_invalid_or_missing_as_placeholder() {
    assert_eq!(format_percent("CPU", None), "CPU --");
    assert_eq!(format_percent("RAM", Some(-1.0)), "RAM --");
    assert_eq!(format_percent("GPU", Some(f64::NAN)), "GPU --");
    assert_eq!(format_percent("CPU", Some(f64::INFINITY)), "CPU --");
    assert_eq!(format_percent("RAM", Some(f64::NEG_INFINITY)), "RAM --");
}

#[test]
fn formats_vram_gb_normal_and_rounded_values() {
    assert_eq!(format_vram_gb(Some(0.0)), "VRAM 0.0 GB");
    assert_eq!(format_vram_gb(Some(2.4)), "VRAM 2.4 GB");
    assert_eq!(format_vram_gb(Some(2.46)), "VRAM 2.5 GB");
    assert_eq!(format_vram_gb(Some(12.0)), "VRAM 12.0 GB");
}

#[test]
fn formats_vram_gb_invalid_or_missing_as_placeholder() {
    assert_eq!(format_vram_gb(None), "VRAM --");
    assert_eq!(format_vram_gb(Some(-0.1)), "VRAM --");
    assert_eq!(format_vram_gb(Some(f64::NAN)), "VRAM --");
    assert_eq!(format_vram_gb(Some(f64::INFINITY)), "VRAM --");
    assert_eq!(format_vram_gb(Some(f64::NEG_INFINITY)), "VRAM --");
}
