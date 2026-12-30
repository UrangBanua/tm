#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpeedUnit {
    Auto,
    Kilobyte,
    Kilobit,
    Kibibyte,
    Kibibit,
    Megabyte,
    Mebibyte,
}

impl SpeedUnit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Kilobyte => "kB",
            Self::Kilobit => "kb",
            Self::Kibibyte => "KiB",
            Self::Kibibit => "Kib",
            Self::Megabyte => "MB",
            Self::Mebibyte => "MiB",
        }
    }

    pub fn config_value(self) -> &'static str {
        self.label()
    }

    pub fn from_config_value(value: &str) -> Option<Self> {
        match value {
            "Auto" => Some(Self::Auto),
            "kB" => Some(Self::Kilobyte),
            "kb" => Some(Self::Kilobit),
            "KiB" => Some(Self::Kibibyte),
            "Kib" => Some(Self::Kibibit),
            "MB" => Some(Self::Megabyte),
            "MiB" => Some(Self::Mebibyte),
            _ => None,
        }
    }
}

pub fn format_rate(bytes_per_second: f64) -> String {
    format_rate_with_unit(bytes_per_second, SpeedUnit::Auto)
}

pub fn format_rate_with_unit(bytes_per_second: f64, unit: SpeedUnit) -> String {
    if bytes_per_second < 0.0 {
        return "--".to_string();
    }

    let (divisor, suffix) = match unit {
        SpeedUnit::Auto => return format_rate_auto(bytes_per_second),
        SpeedUnit::Kilobyte => (1_000.0, "kB"),
        SpeedUnit::Kilobit => (1_000.0 / 8.0, "kb"),
        SpeedUnit::Kibibyte => (1_024.0, "KiB"),
        SpeedUnit::Kibibit => (1_024.0 / 8.0, "Kib"),
        SpeedUnit::Megabyte => (1_000_000.0, "MB"),
        SpeedUnit::Mebibyte => (1_048_576.0, "MiB"),
    };

    format!("{:.1} {suffix}/s", bytes_per_second / divisor)
}

fn format_rate_auto(bytes_per_second: f64) -> String {
    // Standar kecepatan internet menggunakan bit (1 Byte = 8 bits)
    // Menggunakan basis desimal (1000) sesuai standar ISP (kbps, Mbps, Gbps)
    const KB_BITS: f64 = 1_000.0;
    const MB_BITS: f64 = 1_000_000.0;
    const GB_BITS: f64 = 1_000_000_000.0;

    let bits_per_second = bytes_per_second * 8.0;

    if bits_per_second >= GB_BITS {
        return format!("{:.1} Gb/s", bits_per_second / GB_BITS);
    }
    if bits_per_second >= MB_BITS {
        return format!("{:.1} Mb/s", bits_per_second / MB_BITS);
    }
    if bits_per_second >= KB_BITS {
        return format!("{:.1} kb/s", bits_per_second / KB_BITS);
    }
    format!("{:.0} b/s", bits_per_second)
}

/// Memformat persentase metrik sistem dengan label, atau "--" jika tidak tersedia.
pub fn format_percent(label: &str, percent: Option<f64>) -> String {
    match percent {
        Some(v) if v.is_finite() && v >= 0.0 => {
            let clamped = v.clamp(0.0, 100.0);
            format!("{label} {clamped:.0}%")
        }
        _ => format!("{label} --"),
    }
}

/// Memformat penggunaan RAM dalam satuan GB, atau "RAM --" jika tidak tersedia.
pub fn format_ram_gb(ram_gb: Option<f64>) -> String {
    match ram_gb {
        Some(v) if v.is_finite() && v >= 0.0 => format!("RAM {v:.1} GB"),
        _ => "RAM --".to_string(),
    }
}

/// Memformat penggunaan VRAM dalam satuan GB, atau "VRAM --" jika tidak tersedia.
pub fn format_vram_gb(vram_gb: Option<f64>) -> String {
    match vram_gb {
        Some(v) if v.is_finite() && v >= 0.0 => format!("VRAM {v:.1} GB"),
        _ => "VRAM --".to_string(),
    }
}

#[cfg(test)]
#[path = "display_tests.rs"]
mod tests;
