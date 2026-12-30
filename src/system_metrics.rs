/// Snapshot waktu CPU dari sistem Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuSnapshot {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

/// Informasi adapter GPU yang terdeteksi dari DXGI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuAdapter {
    pub index: usize,
    pub original_index: usize,
    pub luid: u64,
    pub name: String,
    pub dedicated_video_memory: u64,
}

/// Error pembacaan metrik sistem dari Windows API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemError {
    WindowsApi { function: &'static str, code: u32 },
}

/// Menggabungkan LUID Windows (`HighPart`, `LowPart`) menjadi nilai 64-bit.
pub fn encode_luid(high_part: i32, low_part: u32) -> u64 {
    ((high_part as u32 as u64) << 32) | u64::from(low_part)
}

/// Memecah LUID 64-bit menjadi `(HighPart, LowPart)`.
pub fn decode_luid(luid: u64) -> (u32, u32) {
    (
        ((luid >> 32) & 0xFFFF_FFFF) as u32,
        (luid & 0xFFFF_FFFF) as u32,
    )
}

/// Menghitung persentase pemakaian CPU (0.0..=100.0) dari dua snapshot berurutan.
/// Pada Windows, nilai `kernel` sudah mencakup waktu `idle`.
pub fn calculate_cpu_usage(previous: Option<&CpuSnapshot>, current: &CpuSnapshot) -> Option<f64> {
    let previous = previous?;
    if current.idle < previous.idle
        || current.kernel < previous.kernel
        || current.user < previous.user
    {
        return None;
    }

    let idle_delta = current.idle - previous.idle;
    let kernel_delta = current.kernel - previous.kernel;
    let user_delta = current.user - previous.user;
    let total = kernel_delta.saturating_add(user_delta);
    if total == 0 {
        return None;
    }

    let busy = total.saturating_sub(idle_delta);
    Some(((busy as f64 / total as f64) * 100.0).clamp(0.0, 100.0))
}

/// Menghitung persentase pemakaian RAM dari total dan sisa memori fisik.
pub fn calculate_ram_usage_percent(total_bytes: u64, available_bytes: u64) -> Option<f64> {
    if total_bytes == 0 {
        return None;
    }
    let used = total_bytes.saturating_sub(available_bytes);
    Some(((used as f64 / total_bytes as f64) * 100.0).clamp(0.0, 100.0))
}

/// Mengonversi ukuran byte VRAM menjadi gigabyte biner (GiB, dilabeli GB seperti Task Manager).
pub fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

/// Mengagregasi persentase utilisasi engine GPU dari instance counter PDH untuk LUID tertentu.
/// Menjumlahkan pemakaian tiap proses pada engine yang sama, lalu mengambil nilai maksimum antar engine.
pub fn aggregate_gpu_engine_usage<'a>(
    samples: impl IntoIterator<Item = (&'a str, f64)>,
    luid: u64,
) -> Option<f64> {
    let (high, low) = decode_luid(luid);
    let luid_marker = format!("luid_0x{high:08x}_0x{low:08x}");

    let mut per_engine: Vec<(&'a str, f64)> = Vec::new();
    let mut found = false;

    for (instance, value) in samples {
        let lower = instance.to_ascii_lowercase();
        if !lower.contains(&luid_marker) {
            continue;
        }
        found = true;

        // Kunci engine dimulai dari "phys_" atau "eng_" agar semua PID pada engine yang sama dijumlahkan.
        let engine_key = lower
            .find("phys_")
            .or_else(|| lower.find("eng_"))
            .map(|offset| &instance[offset..])
            .unwrap_or(instance);

        let clamped = if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        };

        if let Some((_, total)) = per_engine
            .iter_mut()
            .find(|(key, _)| key.eq_ignore_ascii_case(engine_key))
        {
            *total += clamped;
        } else {
            per_engine.push((engine_key, clamped));
        }
    }

    if !found {
        return None;
    }

    let max_usage = per_engine
        .into_iter()
        .map(|(_, total)| total)
        .fold(0.0_f64, f64::max);
    Some(max_usage.clamp(0.0, 100.0))
}

#[cfg(test)]
#[path = "system_metrics_tests.rs"]
mod tests;
