mod actions;
mod messages;
mod sampling;

use std::thread;
use std::time::{Duration, Instant};
use tm::{
    display::SpeedUnit,
    network::CounterSnapshot,
    settings::{
        OverlayFont, load_gpu_luid, load_hide_when_idle, load_network_interface, load_overlay_font,
        load_overlay_movement_locked, load_overlay_position, load_poll_interval_ms, load_show_cpu,
        load_show_gpu, load_show_ram, load_show_vram, load_speed_unit, save_overlay_position,
    },
    system_metrics::CpuSnapshot,
    taskbar::{
        OverlayWindow, SystemMetricLines, WM_OVERLAY_CONTEXT_MENU, WM_OVERLAY_DRAG_MOVED,
        WM_OVERLAY_DRAG_STARTED, WM_OVERLAY_POSITION_CHANGED, taskbar_sync_interval_ms,
    },
    windows_system::GpuUsageSampler,
};

struct App {
    current_unit: SpeedUnit,
    current_font: OverlayFont,
    poll_interval_ms: u64,
    current_interface: Option<u32>,
    manual_position: Option<u16>,
    hide_when_idle: bool,
    overlay_movement_locked: bool,
    show_cpu: bool,
    show_ram: bool,
    show_gpu: bool,
    show_vram: bool,
    current_gpu_luid: Option<u64>,
    overlay: Option<OverlayWindow>,
    previous: Option<CounterSnapshot>,
    previous_cpu: Option<CpuSnapshot>,
    gpu_sampler: Option<GpuUsageSampler>,
    latest_rates: Option<(f64, f64)>,
    latest_metrics: SystemMetricLines,
    traffic_active: bool,
    last_sample: Instant,
    last_taskbar_sync: Instant,
}

pub fn run() {
    App::new().run_loop();
}

impl App {
    fn new() -> Self {
        let current_unit = match load_speed_unit() {
            Ok(unit) => unit,
            Err(error) => {
                debug(&format!("tm: speed unit load failed: {error:?}"));
                SpeedUnit::Auto
            }
        };
        let current_font = match load_overlay_font() {
            Ok(font) => font,
            Err(error) => {
                debug(&format!("tm: overlay font load failed: {error:?}"));
                OverlayFont::default()
            }
        };
        let poll_interval_ms = match load_poll_interval_ms() {
            Ok(interval_ms) => interval_ms,
            Err(error) => {
                debug(&format!("tm: polling interval load failed: {error:?}"));
                1000
            }
        };
        let current_interface = match load_network_interface() {
            Ok(interface) => interface,
            Err(error) => {
                debug(&format!("tm: network interface load failed: {error:?}"));
                None
            }
        };
        let mut manual_position = match load_overlay_position() {
            Ok(position) => position,
            Err(error) => {
                debug(&format!("tm: overlay position load failed: {error:?}"));
                None
            }
        };
        let hide_when_idle = match load_hide_when_idle() {
            Ok(hide_when_idle) => hide_when_idle,
            Err(error) => {
                debug(&format!(
                    "tm: idle visibility setting load failed: {error:?}"
                ));
                false
            }
        };
        let overlay_movement_locked = match load_overlay_movement_locked() {
            Ok(locked) => locked,
            Err(error) => {
                debug(&format!("tm: overlay movement lock load failed: {error:?}"));
                false
            }
        };
        // Muat preferensi metrik sistem dan GPU pilihan dari konfigurasi.
        let show_cpu = match load_show_cpu() {
            Ok(show) => show,
            Err(error) => {
                debug(&format!("tm: show CPU setting load failed: {error:?}"));
                true
            }
        };
        let show_ram = match load_show_ram() {
            Ok(show) => show,
            Err(error) => {
                debug(&format!("tm: show RAM setting load failed: {error:?}"));
                true
            }
        };
        let show_gpu = match load_show_gpu() {
            Ok(show) => show,
            Err(error) => {
                debug(&format!("tm: show GPU setting load failed: {error:?}"));
                true
            }
        };
        let show_vram = match load_show_vram() {
            Ok(show) => show,
            Err(error) => {
                debug(&format!("tm: show VRAM setting load failed: {error:?}"));
                true
            }
        };
        let current_gpu_luid = match load_gpu_luid() {
            Ok(luid) => luid,
            Err(error) => {
                debug(&format!("tm: GPU LUID setting load failed: {error:?}"));
                None
            }
        };
        let gpu_sampler = match GpuUsageSampler::new() {
            Ok(sampler) => Some(sampler),
            Err(error) => {
                debug(&format!("tm: GPU sampler init failed: {error:?}"));
                None
            }
        };
        let mut overlay =
            match OverlayWindow::create(manual_position, overlay_movement_locked, &current_font) {
                Ok(window) => {
                    update_manual_position_setting(&mut manual_position, &window);
                    Some(window)
                }
                Err(error) => {
                    debug(&format!("tm: taskbar lookup failed: {error:?}"));
                    None
                }
            };
        let traffic_active = true;
        if let Some(window) = overlay.as_mut() {
            window.set_hide_when_idle(hide_when_idle);
            window.set_traffic_active(traffic_active);
        }

        Self {
            current_unit,
            current_font,
            poll_interval_ms,
            current_interface,
            manual_position,
            hide_when_idle,
            overlay_movement_locked,
            show_cpu,
            show_ram,
            show_gpu,
            show_vram,
            current_gpu_luid,
            overlay,
            previous: None,
            previous_cpu: None,
            gpu_sampler,
            latest_rates: None,
            latest_metrics: SystemMetricLines::default(),
            traffic_active,
            last_sample: Instant::now(),
            last_taskbar_sync: Instant::now(),
        }
    }

    fn run_loop(mut self) {
        loop {
            while let Some(message) = messages::peek_message() {
                if message.message == messages::WM_QUIT {
                    return;
                }
                if message.message == WM_OVERLAY_CONTEXT_MENU {
                    if !self.handle_context_menu() {
                        return;
                    }
                    continue;
                }
                if matches!(
                    message.message,
                    WM_OVERLAY_DRAG_STARTED | WM_OVERLAY_DRAG_MOVED | WM_OVERLAY_POSITION_CHANGED
                ) {
                    self.handle_overlay_drag(message.message);
                    continue;
                }
                messages::dispatch(&message);
            }

            // Ambil sampel jaringan sekaligus metrik sistem setiap interval polling terlewati.
            if self.last_sample.elapsed() >= Duration::from_millis(self.poll_interval_ms) {
                self.sample_network();
            }

            if self.last_taskbar_sync.elapsed() >= Duration::from_millis(taskbar_sync_interval_ms())
            {
                self.sync_taskbar();
            }

            thread::sleep(Duration::from_millis(10));
        }
    }
}

fn update_manual_position_setting(manual_position: &mut Option<u16>, window: &OverlayWindow) {
    let updated_position = window.saved_manual_position();
    if updated_position == *manual_position {
        return;
    }

    *manual_position = updated_position;
    if let Some(position) = updated_position
        && let Err(error) = save_overlay_position(Some(position))
    {
        debug(&format!("tm: overlay position save failed: {error:?}"));
    }
}

fn debug(message: &str) {
    let text = message.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    unsafe { OutputDebugStringW(text.as_ptr()) };
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OutputDebugStringW(text: *const u16);
}
