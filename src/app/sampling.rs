use super::*;
use tm::display::{format_percent, format_ram_gb, format_rate_with_unit, format_vram_gb};
use tm::network::calculate_rate;
use tm::system_metrics::calculate_cpu_usage;
use tm::windows_network::read_network_counters;
use tm::windows_system::{
    GpuUsageSampler, list_gpu_adapters, read_cpu_snapshot, read_gpu_vram_gb, read_ram_usage_gb,
};

impl App {
    pub(super) fn sample_network(&mut self) {
        let elapsed = self.last_sample.elapsed();
        self.last_sample = Instant::now();

        match read_network_counters(self.current_interface) {
            Ok(current) => {
                let has_baseline = self.previous.is_some();
                match calculate_rate(self.previous.as_ref(), &current, elapsed) {
                    Ok(rate) => {
                        self.traffic_active = !has_baseline
                            || rate.download_bytes_per_second > 0.0
                            || rate.upload_bytes_per_second > 0.0;
                        self.latest_rates =
                            Some((rate.download_bytes_per_second, rate.upload_bytes_per_second));
                        if let Some(window) = self.overlay.as_mut() {
                            window.set_traffic_active(self.traffic_active);
                        }
                    }
                    Err(error) => {
                        debug(&format!("tm: network rate error: {error:?}"));
                        self.latest_rates = None;
                        self.traffic_active = true;
                        if let Some(window) = self.overlay.as_mut() {
                            window.set_traffic_active(self.traffic_active);
                        }
                    }
                }
                self.previous = Some(current);
            }
            Err(error) => {
                debug(&format!("tm: network sample failed: {error:?}"));
                self.previous = None;
                self.latest_rates = None;
                self.traffic_active = true;
                if let Some(window) = self.overlay.as_mut() {
                    window.set_traffic_active(self.traffic_active);
                }
            }
        }

        // Perbarui metrik sistem dan render ulang seluruh kolom overlay.
        self.sample_system_metrics();
        self.render_overlay();
    }

    /// Membaca metrik CPU, RAM, GPU, dan VRAM sesuai kolom yang diaktifkan.
    pub(super) fn sample_system_metrics(&mut self) {
        let cpu = if self.show_cpu {
            match read_cpu_snapshot() {
                Ok(snapshot) => {
                    let usage = calculate_cpu_usage(self.previous_cpu.as_ref(), &snapshot);
                    self.previous_cpu = Some(snapshot);
                    Some(format_percent("CPU", usage))
                }
                Err(error) => {
                    debug(&format!("tm: CPU sample failed: {error:?}"));
                    self.previous_cpu = None;
                    Some(format_percent("CPU", None))
                }
            }
        } else {
            self.previous_cpu = None;
            None
        };

        let ram = if self.show_ram {
            let usage_gb = match read_ram_usage_gb() {
                Ok(gb) => gb,
                Err(error) => {
                    debug(&format!("tm: RAM sample failed: {error:?}"));
                    None
                }
            };
            Some(format_ram_gb(usage_gb))
        } else {
            None
        };

        // Gunakan GPU pilihan user atau fallback ke adapter hardware pertama.
        let target_luid = if self.show_gpu || self.show_vram {
            self.current_gpu_luid.or_else(|| match list_gpu_adapters() {
                Ok(adapters) => adapters.first().map(|gpu| gpu.luid),
                Err(error) => {
                    debug(&format!("tm: GPU adapter listing failed: {error:?}"));
                    None
                }
            })
        } else {
            None
        };

        let gpu = if self.show_gpu {
            if self.gpu_sampler.is_none() {
                match GpuUsageSampler::new() {
                    Ok(sampler) => self.gpu_sampler = Some(sampler),
                    Err(error) => debug(&format!("tm: GPU sampler init failed: {error:?}")),
                }
            }
            let usage = match (self.gpu_sampler.as_mut(), target_luid) {
                (Some(sampler), Some(luid)) => match sampler.sample(luid) {
                    Ok(percent) => percent,
                    Err(error) => {
                        debug(&format!("tm: GPU usage sample failed: {error:?}"));
                        None
                    }
                },
                _ => None,
            };
            Some(format_percent("GPU", usage))
        } else {
            None
        };

        let vram = if self.show_vram {
            let vram_gb = match read_gpu_vram_gb(target_luid.or(self.current_gpu_luid)) {
                Ok(value) => value,
                Err(error) => {
                    debug(&format!("tm: VRAM sample failed: {error:?}"));
                    None
                }
            };
            Some(format_vram_gb(vram_gb))
        } else {
            None
        };

        self.latest_metrics = SystemMetricLines {
            cpu,
            ram,
            gpu,
            vram,
        };
    }

    /// Merender teks laju jaringan dan metrik sistem terbaru ke overlay.
    pub(super) fn render_overlay(&mut self) {
        let Some(window) = self.overlay.as_mut() else {
            return;
        };
        let (download, upload) = match self.latest_rates {
            Some((dl, ul)) => (
                format_rate_with_unit(dl, self.current_unit),
                format_rate_with_unit(ul, self.current_unit),
            ),
            None => ("--".to_string(), "--".to_string()),
        };
        window.set_metrics(&download, &upload, &self.latest_metrics);
    }

    pub(super) fn sync_taskbar(&mut self) {
        self.last_taskbar_sync = Instant::now();
        if let Some(window) = self.overlay.as_mut() {
            if let Err(error) = window.sync_taskbar() {
                debug(&format!("tm: taskbar sync failed: {error:?}"));
            }
            return;
        }

        match OverlayWindow::create(
            self.manual_position,
            self.overlay_movement_locked,
            &self.current_font,
        ) {
            Ok(mut window) => {
                update_manual_position_setting(&mut self.manual_position, &window);
                window.set_hide_when_idle(self.hide_when_idle);
                window.set_traffic_active(self.traffic_active);
                self.overlay = Some(window);
                // Segarkan teks overlay agar seluruh kolom langsung muncul setelah jendela dibuat ulang.
                self.render_overlay();
            }
            Err(error) => {
                debug(&format!("tm: taskbar discovery failed: {error:?}"));
            }
        }
    }
}
