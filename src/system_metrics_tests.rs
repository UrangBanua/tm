use super::*;

#[test]
fn cpu_usage_returns_none_without_baseline() {
    let current = CpuSnapshot {
        idle: 100,
        kernel: 200,
        user: 50,
    };
    assert_eq!(calculate_cpu_usage(None, &current), None);
}

#[test]
fn cpu_usage_computes_percentage_from_deltas() {
    let prev = CpuSnapshot {
        idle: 1_000,
        kernel: 1_500,
        user: 500,
    };
    let curr = CpuSnapshot {
        idle: 1_300,
        kernel: 2_000,
        user: 1_000,
    };
    // Total delta = 500 + 500 = 1000, idle delta = 300, busy = 700 -> 70%
    let usage = calculate_cpu_usage(Some(&prev), &curr).expect("nilai CPU valid");
    assert!((usage - 70.0).abs() < 1e-6);
}

#[test]
fn cpu_usage_handles_zero_total_or_rollback() {
    let prev = CpuSnapshot {
        idle: 100,
        kernel: 200,
        user: 50,
    };
    assert_eq!(calculate_cpu_usage(Some(&prev), &prev), None);
    let smaller = CpuSnapshot {
        idle: 90,
        kernel: 200,
        user: 50,
    };
    assert_eq!(calculate_cpu_usage(Some(&prev), &smaller), None);
}

#[test]
fn ram_usage_computes_percentage() {
    let total = 16 * 1024 * 1024 * 1024;
    let avail = 4 * 1024 * 1024 * 1024;
    let usage = calculate_ram_usage_percent(total, avail).expect("nilai RAM valid");
    assert!((usage - 75.0).abs() < 1e-6);
    assert_eq!(calculate_ram_usage_percent(0, 0), None);
}

#[test]
fn bytes_to_gb_converts_binary_gigabytes() {
    let two_gb = 2 * 1024 * 1024 * 1024;
    assert!((bytes_to_gb(two_gb) - 2.0).abs() < 1e-6);
}

#[test]
fn aggregate_gpu_engine_sums_per_engine_and_takes_max() {
    let luid = encode_luid(0, 0x0001_2ABC);
    let samples = [
        (
            "pid_100_luid_0x00000000_0x00012ABC_phys_0_eng_0_engtype_3D",
            25.0,
        ),
        (
            "pid_200_luid_0x00000000_0x00012ABC_phys_0_eng_0_engtype_3D",
            15.0,
        ),
        (
            "pid_100_luid_0x00000000_0x00012ABC_phys_0_eng_1_engtype_Copy",
            10.0,
        ),
        // Adapter lain harus diabaikan
        (
            "pid_300_luid_0x00000000_0x00099999_phys_0_eng_0_engtype_3D",
            95.0,
        ),
    ];

    let usage = aggregate_gpu_engine_usage(samples, luid).expect("nilai GPU valid");
    assert!((usage - 40.0).abs() < 1e-6);
}

#[test]
fn aggregate_gpu_engine_returns_none_when_luid_missing() {
    let luid = encode_luid(0, 0x0000_DEAD);
    let samples = [(
        "pid_100_luid_0x00000000_0x00012ABC_phys_0_eng_0_engtype_3D",
        50.0,
    )];
    assert_eq!(aggregate_gpu_engine_usage(samples, luid), None);
}
