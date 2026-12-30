# tm

`tm` is a lightweight network traffic monitor and system metrics display for the Windows 11 taskbar. It displays download and upload rates, CPU usage, RAM usage, GPU utilization, and VRAM usage beside the primary taskbar clock. No administrator privileges required.

<img width="234" height="43" alt="image" src="https://github.com/user-attachments/assets/3791eec8-f07b-4914-8e1f-1c29a984b131" />


## Features

### Network Monitoring
- Samples network traffic at a configurable interval of 500 ms, 1 s, 2 s, or 5 s (1 s by default).
- Automatically selects an active network interface using the default IPv4 and IPv6 routes, or lets you choose an adapter.
- Shows download and upload rates on separate lines with selectable units.
- **Auto unit uses bits** (b/s, kb/s, Mb/s, Gb/s) matching ISP speed standards (e.g., 100 Mbps package).
- Manual unit selection available: kB, kb, KiB, Kib, MB, MiB.
- Clears the rate baseline when an interface or its counters reset. Sampling and Windows API failures are shown as `--`, not as zero traffic.

### System Metrics
- **CPU usage**: Real-time processor utilization percentage.
- **RAM usage**: Current memory usage in GB (not percentage).
- **GPU utilization**: Graphics processor usage percentage via PDH performance counters.
- **VRAM usage**: Video memory usage in GB, read from PDH `\GPU Adapter Memory(*)\Dedicated Usage` counter for accuracy on hybrid GPU systems.
- Toggle individual metrics on/off from the context menu.
- Multi-GPU support: Choose which GPU to monitor from the context menu (automatically prioritizes discrete GPU with largest VRAM).

### Display & Interaction
- Lets you choose the font and adjust the overlay position, visibility, and movement from the context menu.
- Follows taskbar geometry, hides with an auto-hidden taskbar, and retries discovery after Explorer restarts.

## Build and run

You need Rust and the MSVC C++ build tools. From a Visual Studio developer
environment, run:

```powershell
cargo build --release
.\target\release\tm.exe
```

## Settings

Right-click the overlay to open its context menu. Use it to:

- **Speed Unit**: Choose Auto (bits), kB, kb, KiB, Kib, MB, or MiB.
- **Polling Interval**: 500 ms, 1 s, 2 s, or 5 s.
- **Network Interface**: Select a specific adapter or use automatic detection.
- **System Metrics**: Toggle CPU, RAM, GPU, and VRAM display individually.
- **GPU Selection**: Choose which GPU to monitor (defaults to discrete GPU with largest VRAM).
- **Font**: Customize font family, size, weight, and style.
- **Overlay Position**: Adjust horizontal position on the taskbar.
- **Hide When Idle**: Automatically hide overlay when network traffic is low.
- **Lock Movement**: Prevent accidental overlay repositioning.

Settings are saved to `%LOCALAPPDATA%\tm\config.json` and restored when the application starts.

## Note

Windows taskbar internals may change between Windows updates.
