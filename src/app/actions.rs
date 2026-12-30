use super::*;
use tm::context_menu::MenuAction;
use tm::settings::{
    save_gpu_luid, save_hide_when_idle, save_network_interface, save_overlay_font,
    save_overlay_movement_locked, save_overlay_position, save_poll_interval_ms, save_show_cpu,
    save_show_gpu, save_show_ram, save_show_vram, save_speed_unit,
};
use tm::windows_network::list_network_interfaces;
use tm::windows_system::list_gpu_adapters;

impl App {
    pub(super) fn handle_context_menu(&mut self) -> bool {
        let interfaces = match list_network_interfaces() {
            Ok(interfaces) => interfaces,
            Err(error) => {
                debug(&format!("tm: network interface listing failed: {error:?}"));
                Vec::new()
            }
        };
        let gpus = list_gpu_adapters().unwrap_or_else(|error| {
            debug(&format!("tm: GPU adapter listing failed: {error:?}"));
            Vec::new()
        });
        let action = {
            let Some(window) = self.overlay.as_ref() else {
                return true;
            };
            window.show_context_menu(
                self.current_unit,
                self.poll_interval_ms,
                self.current_interface,
                self.hide_when_idle,
                &interfaces,
                self.show_cpu,
                self.show_ram,
                self.show_gpu,
                self.show_vram,
                self.current_gpu_luid,
                &gpus,
            )
        };

        match action {
            Some(MenuAction::Exit) => false,
            Some(MenuAction::SelectSpeedUnit(unit)) => {
                self.current_unit = unit;
                if let Err(error) = save_speed_unit(self.current_unit) {
                    debug(&format!("tm: speed unit save failed: {error:?}"));
                }
                self.render_overlay();
                true
            }
            Some(MenuAction::ChooseFont) => {
                if let Some(window) = self.overlay.as_mut() {
                    match window.choose_font(&self.current_font) {
                        Ok(Some(font)) => {
                            self.current_font = font;
                            if let Err(error) = save_overlay_font(&self.current_font) {
                                debug(&format!("tm: overlay font save failed: {error:?}"));
                            }
                            if let Err(error) = window.set_font(&self.current_font) {
                                debug(&format!("tm: overlay font update failed: {error:?}"));
                            }
                        }
                        Ok(None) => {}
                        Err(error) => debug(&format!("tm: font picker failed: {error:?}")),
                    }
                }
                true
            }
            Some(MenuAction::SelectPollInterval(interval_ms)) => {
                self.poll_interval_ms = interval_ms;
                self.last_sample = Instant::now();
                if let Err(error) = save_poll_interval_ms(interval_ms) {
                    debug(&format!("tm: polling interval save failed: {error:?}"));
                }
                true
            }
            Some(MenuAction::SelectInterface(interface)) => {
                self.current_interface = interface;
                self.previous = None;
                self.latest_rates = None;
                self.traffic_active = true;
                self.last_sample = Instant::now();
                if let Err(error) = save_network_interface(self.current_interface) {
                    debug(&format!("tm: network interface save failed: {error:?}"));
                }
                if let Some(window) = self.overlay.as_mut() {
                    window.set_traffic_active(self.traffic_active);
                }
                self.render_overlay();
                true
            }
            Some(MenuAction::ToggleAutomaticPosition) => {
                if let Some(window) = self.overlay.as_mut() {
                    if self.manual_position.is_some() {
                        self.manual_position = None;
                        window.use_automatic_position();
                        if let Err(error) = save_overlay_position(None) {
                            debug(&format!("tm: overlay position save failed: {error:?}"));
                        }
                    } else {
                        match window.set_manual_position_from_window() {
                            Ok(position) => {
                                self.manual_position = Some(position);
                                if let Err(error) = save_overlay_position(Some(position)) {
                                    debug(&format!("tm: overlay position save failed: {error:?}"));
                                }
                            }
                            Err(error) => {
                                debug(&format!("tm: overlay position update failed: {error:?}"));
                            }
                        }
                    }
                }
                true
            }
            Some(MenuAction::ToggleHideWhenIdle) => {
                self.hide_when_idle = !self.hide_when_idle;
                if let Err(error) = save_hide_when_idle(self.hide_when_idle) {
                    debug(&format!(
                        "tm: idle visibility setting save failed: {error:?}"
                    ));
                }
                if let Some(window) = self.overlay.as_mut() {
                    window.set_hide_when_idle(self.hide_when_idle);
                }
                true
            }
            Some(MenuAction::ToggleOverlayMovementLock) => {
                self.overlay_movement_locked = !self.overlay_movement_locked;
                if let Err(error) = save_overlay_movement_locked(self.overlay_movement_locked) {
                    debug(&format!("tm: overlay movement lock save failed: {error:?}"));
                }
                if let Some(window) = self.overlay.as_mut() {
                    window.set_overlay_movement_locked(self.overlay_movement_locked);
                }
                true
            }
            Some(MenuAction::ToggleShowCpu) => {
                self.show_cpu = !self.show_cpu;
                self.apply_metric_toggle(self.show_cpu, save_show_cpu, "show CPU");
                true
            }
            Some(MenuAction::ToggleShowRam) => {
                self.show_ram = !self.show_ram;
                self.apply_metric_toggle(self.show_ram, save_show_ram, "show RAM");
                true
            }
            Some(MenuAction::ToggleShowGpu) => {
                self.show_gpu = !self.show_gpu;
                self.apply_metric_toggle(self.show_gpu, save_show_gpu, "show GPU");
                true
            }
            Some(MenuAction::ToggleShowVram) => {
                self.show_vram = !self.show_vram;
                self.apply_metric_toggle(self.show_vram, save_show_vram, "show VRAM");
                true
            }
            Some(MenuAction::SelectGpu(luid)) => {
                self.current_gpu_luid = luid;
                if let Err(error) = save_gpu_luid(luid) {
                    debug(&format!("tm: GPU LUID setting save failed: {error:?}"));
                }
                // Segarkan metrik GPU/VRAM agar langsung menampilkan adapter yang dipilih.
                self.sample_system_metrics();
                self.render_overlay();
                true
            }
            None => true,
        }
    }

    /// Menyimpan status toggle metrik sistem lalu memperbarui tampilan overlay.
    fn apply_metric_toggle(
        &mut self,
        enabled: bool,
        save: fn(bool) -> std::io::Result<()>,
        setting_name: &str,
    ) {
        if let Err(error) = save(enabled) {
            debug(&format!(
                "tm: {setting_name} setting save failed: {error:?}"
            ));
        }
        self.sample_system_metrics();
        self.render_overlay();
    }

    pub(super) fn handle_overlay_drag(&mut self, message: u32) {
        let Some(window) = self.overlay.as_mut() else {
            return;
        };
        match window.set_manual_position_from_window() {
            Ok(position) => {
                self.manual_position = Some(position);
                if message == WM_OVERLAY_POSITION_CHANGED
                    && let Err(error) = save_overlay_position(Some(position))
                {
                    debug(&format!("tm: overlay position save failed: {error:?}"));
                }
            }
            Err(error) => debug(&format!("tm: overlay position update failed: {error:?}")),
        }
    }
}
