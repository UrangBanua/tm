use super::MenuAction;
use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use crate::system_metrics::GpuAdapter;

pub(super) const MENU_COMMAND_FIRST: u32 = 1000;
pub(super) const MENU_COMMAND_EXIT: u32 = MENU_COMMAND_FIRST + 7;
pub(super) const MENU_COMMAND_AUTOMATIC_POSITION: u32 = MENU_COMMAND_FIRST + 8;
pub(super) const MENU_COMMAND_HIDE_WHEN_IDLE: u32 = MENU_COMMAND_FIRST + 9;
pub(super) const MENU_COMMAND_CHOOSE_FONT: u32 = MENU_COMMAND_FIRST + 10;
pub(super) const MENU_COMMAND_LOCK_OVERLAY_MOVEMENT: u32 = MENU_COMMAND_FIRST + 11;
pub(super) const MENU_COMMAND_SHOW_CPU: u32 = MENU_COMMAND_FIRST + 12;
pub(super) const MENU_COMMAND_SHOW_RAM: u32 = MENU_COMMAND_FIRST + 13;
pub(super) const MENU_COMMAND_SHOW_GPU: u32 = MENU_COMMAND_FIRST + 14;
pub(super) const MENU_COMMAND_SHOW_VRAM: u32 = MENU_COMMAND_FIRST + 15;
pub(super) const POLL_INTERVAL_COMMAND_FIRST: u32 = 1100;
pub(super) const INTERFACE_COMMAND_FIRST: u32 = 1200;
pub(super) const GPU_COMMAND_FIRST: u32 = 1300;
pub(super) const UNITS: [SpeedUnit; 7] = [
    SpeedUnit::Auto,
    SpeedUnit::Kilobyte,
    SpeedUnit::Kilobit,
    SpeedUnit::Kibibyte,
    SpeedUnit::Kibibit,
    SpeedUnit::Megabyte,
    SpeedUnit::Mebibyte,
];
pub(super) const POLL_INTERVALS: [u64; 4] = [500, 1000, 2000, 5000];

pub(super) fn menu_action_from_command(
    id: u32,
    interfaces: &[NetworkInterface],
    gpus: &[GpuAdapter],
) -> Option<MenuAction> {
    if id == MENU_COMMAND_EXIT {
        Some(MenuAction::Exit)
    } else if id == MENU_COMMAND_CHOOSE_FONT {
        Some(MenuAction::ChooseFont)
    } else if id == MENU_COMMAND_AUTOMATIC_POSITION {
        Some(MenuAction::ToggleAutomaticPosition)
    } else if id == MENU_COMMAND_HIDE_WHEN_IDLE {
        Some(MenuAction::ToggleHideWhenIdle)
    } else if id == MENU_COMMAND_LOCK_OVERLAY_MOVEMENT {
        Some(MenuAction::ToggleOverlayMovementLock)
    } else if id == MENU_COMMAND_SHOW_CPU {
        Some(MenuAction::ToggleShowCpu)
    } else if id == MENU_COMMAND_SHOW_RAM {
        Some(MenuAction::ToggleShowRam)
    } else if id == MENU_COMMAND_SHOW_GPU {
        Some(MenuAction::ToggleShowGpu)
    } else if id == MENU_COMMAND_SHOW_VRAM {
        Some(MenuAction::ToggleShowVram)
    } else if let Some(index) = id
        .checked_sub(POLL_INTERVAL_COMMAND_FIRST)
        .and_then(|index| POLL_INTERVALS.get(index as usize).copied())
    {
        Some(MenuAction::SelectPollInterval(index))
    } else if id == GPU_COMMAND_FIRST {
        // Pilihan GPU otomatis mengembalikan None agar mengikuti GPU utama sistem.
        Some(MenuAction::SelectGpu(None))
    } else if let Some(gpu) = id
        .checked_sub(GPU_COMMAND_FIRST + 1)
        .and_then(|index| gpus.get(index as usize))
    {
        Some(MenuAction::SelectGpu(Some(gpu.luid)))
    } else if id == INTERFACE_COMMAND_FIRST {
        Some(MenuAction::SelectInterface(None))
    } else if let Some(interface) = id
        .checked_sub(INTERFACE_COMMAND_FIRST + 1)
        .and_then(|index| interfaces.get(index as usize))
    {
        Some(MenuAction::SelectInterface(Some(interface.index)))
    } else {
        id.checked_sub(MENU_COMMAND_FIRST)
            .and_then(|index| UNITS.get(index as usize).copied())
            .map(MenuAction::SelectSpeedUnit)
    }
}

pub(super) fn format_poll_interval_label(interval_ms: u64) -> Vec<u16> {
    let label = if interval_ms < 1000 {
        format!("{interval_ms} ms")
    } else {
        format!("{} s", interval_ms / 1000)
    };
    label.encode_utf16().chain(Some(0)).collect()
}
