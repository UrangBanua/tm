pub fn should_show_overlay(taskbar_visible: bool, taskbar_height: i32, auto_hidden: bool) -> bool {
    let _ = auto_hidden;
    taskbar_visible && taskbar_height > 2
}

pub fn should_show_overlay_for_traffic(
    taskbar_should_show: bool,
    hide_when_idle: bool,
    traffic_active: bool,
) -> bool {
    taskbar_should_show && (!hide_when_idle || traffic_active)
}

pub fn taskbar_sync_interval_ms() -> u64 {
    100
}

pub fn overlay_needs_render(overlay_visible: bool, title_changed: bool) -> bool {
    overlay_visible && title_changed
}

pub fn taskbar_geometry_sync_needed(taskbar_should_show: bool, overlay_visible: bool) -> bool {
    taskbar_should_show || overlay_visible
}

pub fn format_overlay_rates(download: &str, upload: &str) -> (String, String) {
    (format!("↓ {download}"), format!("↑ {upload}"))
}

/// Baris metrik sistem opsional untuk kolom tambahan pada overlay taskbar.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SystemMetricLines {
    pub cpu: Option<String>,
    pub ram: Option<String>,
    pub gpu: Option<String>,
    pub vram: Option<String>,
}

fn push_metric_column(columns: &mut Vec<[String; 2]>, top: Option<&str>, bottom: Option<&str>) {
    match (top, bottom) {
        (Some(t), Some(b)) => columns.push([t.to_string(), b.to_string()]),
        (Some(t), None) => columns.push([t.to_string(), String::new()]),
        (None, Some(b)) => columns.push([b.to_string(), String::new()]),
        (None, None) => {}
    }
}

/// Menyusun kolom 2-baris overlay: jaringan (wajib), CPU/RAM, dan GPU/VRAM.
pub fn build_overlay_columns(
    download: &str,
    upload: &str,
    metrics: &SystemMetricLines,
) -> Vec<[String; 2]> {
    let (dl, ul) = format_overlay_rates(download, upload);
    let mut columns = vec![[dl, ul]];
    push_metric_column(&mut columns, metrics.cpu.as_deref(), metrics.ram.as_deref());
    push_metric_column(
        &mut columns,
        metrics.gpu.as_deref(),
        metrics.vram.as_deref(),
    );
    columns
}

/// Memformat grid overlay menjadi teks 2 baris dengan pemisah kolom `\t`.
pub fn format_overlay_grid(download: &str, upload: &str, metrics: &SystemMetricLines) -> String {
    let columns = build_overlay_columns(download, upload, metrics);
    let line0: Vec<&str> = columns.iter().map(|col| col[0].as_str()).collect();
    let line1: Vec<&str> = columns.iter().map(|col| col[1].as_str()).collect();
    format!("{}\n{}", line0.join("\t"), line1.join("\t"))
}
