mod commands;
mod menu;

pub use menu::show_context_menu;

use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use crate::system_metrics::GpuAdapter;
use windows::Win32::Foundation::HWND;

pub struct MenuOptions<'a> {
    pub owner: HWND,
    pub foreground: HWND,
    pub current: SpeedUnit,
    pub current_poll_interval_ms: u64,
    pub current_interface: Option<u32>,
    pub manual_overlay_position: bool,
    pub hide_when_idle: bool,
    pub overlay_movement_locked: bool,
    pub show_cpu: bool,
    pub show_ram: bool,
    pub show_gpu: bool,
    pub show_vram: bool,
    pub current_gpu_luid: Option<u64>,
    pub interfaces: &'a [NetworkInterface],
    pub gpus: &'a [GpuAdapter],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    SelectSpeedUnit(SpeedUnit),
    ChooseFont,
    SelectPollInterval(u64),
    SelectInterface(Option<u32>),
    ToggleAutomaticPosition,
    ToggleHideWhenIdle,
    ToggleOverlayMovementLock,
    ToggleShowCpu,
    ToggleShowRam,
    ToggleShowGpu,
    ToggleShowVram,
    SelectGpu(Option<u64>),
    Exit,
}

#[cfg(test)]
use commands::{
    GPU_COMMAND_FIRST, INTERFACE_COMMAND_FIRST, MENU_COMMAND_CHOOSE_FONT, MENU_COMMAND_SHOW_CPU,
    MENU_COMMAND_SHOW_GPU, MENU_COMMAND_SHOW_RAM, MENU_COMMAND_SHOW_VRAM, menu_action_from_command,
};
#[cfg(test)]
use menu::track_menu_with_owner;

#[cfg(test)]
#[path = "context_menu_tests.rs"]
mod tests;
