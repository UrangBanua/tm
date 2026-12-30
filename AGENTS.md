# Agent instructions

## Project

`tm` is a Windows 11 taskbar traffic monitor and system metrics display written in Rust 2024. It uses Windows APIs through the `windows` crate and does not require administrator elevation. Displays network traffic (download/upload), CPU usage, RAM usage, GPU utilization, and VRAM usage.

## Project structure

- `src/main.rs` owns the sampling loop and dispatches overlay menu actions.
- `src/taskbar.rs` manages the Win32 overlay and taskbar geometry.
- `src/context_menu.rs` builds the overlay menu and maps menu commands.
- `src/display.rs` formats transfer rates, system metrics, and defines speed units.
- `src/network.rs` calculates rates; `src/windows_network.rs` reads Windows network counters and routes.
- `src/system_metrics.rs` defines CPU/RAM/GPU/VRAM data structures and aggregation logic.
- `src/windows_system.rs` implements Windows-specific system metrics reading:
  - CPU usage via `GetSystemTimes`
  - RAM usage via `GlobalMemoryStatusEx`
  - GPU utilization via PDH `\GPU Engine(*)\Utilization Percentage` counters
  - VRAM usage via PDH `\GPU Adapter Memory(*)\Dedicated Usage` counters (more reliable than `IDXGIAdapter3::QueryVideoMemoryInfo` on hybrid GPU systems)
  - GPU adapter enumeration via DXGI with LUID-based identification
- `src/settings.rs` loads and saves all application settings (speed unit, polling interval, network interface, font, overlay position, metric visibility, GPU selection).

## Key implementation details

### VRAM Reading
VRAM is read using PDH performance counter `\GPU Adapter Memory(luid_0x{high:08x}_0x{low:08x}_phys_0)\Dedicated Usage` instead of `IDXGIAdapter3::QueryVideoMemoryInfo`. This approach:
- Matches Task Manager's data source
- Works reliably on hybrid GPU systems (Intel + NVIDIA/AMD)
- Uses LUID-based instance naming to identify specific GPU adapters

### GPU Adapter Priority
GPU adapters are enumerated via DXGI and sorted by `DedicatedVideoMemory` descending, so discrete GPUs (largest VRAM) become priority (index 0) by default.

### Speed Unit Auto Mode
The `Auto` unit uses bits (b/s, kb/s, Mb/s, Gb/s) with decimal base (1000) to match ISP speed standards (e.g., 100 Mbps package), not bytes.

Follow the existing module boundaries and Win32 patterns. Keep changes focused,
preserve existing behavior, and report Windows API failures using the project's
existing error handling and debug logging patterns. Add focused unit tests for
new or changed behavior in the relevant module.

## Build and verification

- Run `cargo fmt` after Rust code changes.
- Run `cargo test` for code changes (includes unit tests for system metrics, display formatting, and settings).
- Run `cargo clippy --all-targets -- -D warnings` for Rust code changes.
- Run `cargo build --release` when verifying a production build. Use a Visual Studio developer environment with the MSVC toolchain.
- For VRAM/system metrics changes, create diagnostic test scripts in `src/bin/` to verify PDH counter readings before committing.
- Documentation-only changes do not require a build or test run.

## Testing guidelines

- Add unit tests for new display formatting functions in `src/display_tests.rs`.
- Add unit tests for new system metrics logic in `src/system_metrics_tests.rs`.
- Add unit tests for new settings in `src/settings_tests.rs`.
- For Windows API integration (PDH counters, DXGI), use diagnostic binaries in `src/bin/` for manual verification before relying on unit tests.
