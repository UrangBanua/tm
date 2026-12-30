use super::*;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempPath(PathBuf);

impl TempPath {
    fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        Self(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target")
                .join(format!(
                    "settings-test-{timestamp}-{}-{id}",
                    std::process::id()
                ))
                .join("config.json"),
        )
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn directory(&self) -> &std::path::Path {
        self.0.parent().unwrap()
    }
}

impl Drop for TempPath {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.directory());
    }
}

#[test]
fn missing_config_uses_defaults() {
    let path = TempPath::new();
    assert_eq!(load_settings(path.path()).unwrap(), AppSettings::default());
}

#[test]
fn settings_round_trip_in_one_json_file() {
    let path = TempPath::new();
    let settings = AppSettings {
        speed_unit: SpeedUnit::Mebibyte,
        overlay_font: OverlayFont {
            family: "A font with spaces".to_owned(),
            point_size_tenths: 125,
            weight: 700,
            italic: true,
        },
        poll_interval_ms: 5000,
        network_interface: Some(12),
        overlay_position: Some(1230),
        hide_when_idle: true,
        overlay_movement_locked: true,
        show_cpu: false,
        show_ram: false,
        show_gpu: false,
        show_vram: false,
        gpu_luid: Some(9_876_543_210),
    };

    write_settings(path.path(), &settings).unwrap();
    assert_eq!(load_settings(path.path()).unwrap(), settings);
    let config = fs::read_to_string(path.path()).unwrap();
    assert!(config.contains("\"speed_unit\""));
    assert!(config.contains("\"overlay_font\""));
    assert!(config.contains("\"poll_interval_ms\""));
    assert!(config.contains("\"overlay_position_ratio\": 1230"));
    assert!(config.contains("\"show_cpu\": false"));
    assert!(config.contains("\"show_ram\": false"));
    assert!(config.contains("\"show_gpu\": false"));
    assert!(config.contains("\"show_vram\": false"));
    assert!(config.contains("\"gpu_luid\": 9876543210"));
}

#[test]
fn invalid_config_values_use_individual_defaults() {
    let path = TempPath::new();
    fs::create_dir_all(path.directory()).unwrap();
    fs::write(
        path.path(),
        r#"{
            "speed_unit": "unknown",
            "overlay_font": {"family": " ", "point_size_tenths": 900, "weight": -1},
            "poll_interval_ms": 750,
            "network_interface": "invalid",
            "overlay_position": -1,
            "hide_when_idle": "invalid",
            "overlay_movement_locked": true,
            "show_cpu": "yes",
            "show_ram": 1,
            "show_gpu": null,
            "show_vram": [],
            "gpu_luid": -5
        }"#,
    )
    .unwrap();

    let expected = AppSettings {
        overlay_movement_locked: true,
        ..AppSettings::default()
    };
    assert_eq!(load_settings(path.path()).unwrap(), expected);
}

#[test]
fn legacy_pixel_position_is_ignored() {
    let path = TempPath::new();
    fs::create_dir_all(path.directory()).unwrap();
    fs::write(path.path(), r#"{"overlay_position": 640}"#).unwrap();

    let settings = load_settings(path.path()).unwrap();
    assert_eq!(settings.overlay_position, None);
}

#[test]
fn saving_a_setting_preserves_the_other_settings() {
    let path = TempPath::new();
    let settings = AppSettings {
        hide_when_idle: true,
        ..AppSettings::default()
    };
    write_settings(path.path(), &settings).unwrap();

    let mut loaded = load_settings(path.path()).unwrap();
    loaded.speed_unit = SpeedUnit::Kilobyte;
    write_settings(path.path(), &loaded).unwrap();

    let loaded = load_settings(path.path()).unwrap();
    assert_eq!(loaded.speed_unit, SpeedUnit::Kilobyte);
    assert!(loaded.hide_when_idle);
}

#[test]
fn legacy_setting_files_are_ignored() {
    let path = TempPath::new();
    fs::create_dir_all(path.directory()).unwrap();
    fs::write(path.directory().join("speed-unit"), "MiB").unwrap();

    let settings = load_settings(path.path()).unwrap();
    assert_eq!(settings, AppSettings::default());
    assert!(!path.path().exists());
    assert!(path.directory().join("speed-unit").is_file());
}

#[test]
fn unsupported_values_cannot_be_saved() {
    assert!(save_poll_interval_ms(750).is_err());
    assert!(save_overlay_position(Some(10_001)).is_err());
}

// Pastikan nilai bawaan metrik sistem aktif dan GPU LUID kosong
#[test]
fn metric_and_gpu_defaults_match_expected_values() {
    let defaults = AppSettings::default();
    assert!(defaults.show_cpu);
    assert!(defaults.show_ram);
    assert!(defaults.show_gpu);
    assert!(defaults.show_vram);
    assert_eq!(defaults.gpu_luid, None);
}

// Uji round-trip campuran untuk metrik sistem dan GPU LUID 64-bit penuh
#[test]
fn metric_and_gpu_settings_round_trip() {
    let path = TempPath::new();
    let settings = AppSettings {
        show_cpu: false,
        show_ram: true,
        show_gpu: false,
        show_vram: true,
        gpu_luid: Some(u64::MAX),
        ..AppSettings::default()
    };

    write_settings(path.path(), &settings).unwrap();
    assert_eq!(load_settings(path.path()).unwrap(), settings);

    let without_gpu = AppSettings {
        gpu_luid: None,
        ..settings
    };
    write_settings(path.path(), &without_gpu).unwrap();
    assert_eq!(load_settings(path.path()).unwrap(), without_gpu);
}

// Pastikan nilai gpu_luid dan show_* yang tidak valid kembali ke default masing-masing
#[test]
fn invalid_metric_and_gpu_values_fall_back_to_defaults() {
    let cases = [
        r#"{"show_cpu": false, "gpu_luid": "0x1234"}"#,
        r#"{"show_cpu": false, "gpu_luid": 1.5}"#,
        r#"{"show_cpu": false, "gpu_luid": true}"#,
        r#"{"show_cpu": false, "gpu_luid": 18446744073709551616}"#,
    ];

    for raw in cases {
        let path = TempPath::new();
        fs::create_dir_all(path.directory()).unwrap();
        fs::write(path.path(), raw).unwrap();

        let loaded = load_settings(path.path()).unwrap();
        assert!(!loaded.show_cpu);
        assert!(loaded.show_ram);
        assert!(loaded.show_gpu);
        assert!(loaded.show_vram);
        assert_eq!(loaded.gpu_luid, None);
    }
}
