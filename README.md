# Marzanna

> *Goddess of winter and death. Task Manager, reborn.*

## Theme & Brief

**Marzanna** (named after the Polish name for the Slavic goddess of death and winter) is a flashy, feature-rich Windows Task Manager alternative built around a dark-fantasy winter aesthetic—frosted obsidian surfaces, ice and ash shaders, shattering termination effects, and crisp real-time telemetry.

To deliver dramatic visuals without turning into a permanent background memory hog, Marzanna splits its runtime into two parts: a featherweight **always-on Rust daemon & system tray** that records system history in the background, and a **summoned Godot 4 foreground HUD** that spins up on demand with full shaders, particles, and instant historical graphs—then unloads cleanly back to the tray when closed.

## Scope

- **Processes Tab**
  - Live process list & tree view with search, filtering, and multi-column sorting
  - Process actions: terminate (*exorcise*), suspend/resume (*freeze*), priority class, and CPU core affinity
  - Deep inspection: command line, environment, loaded modules/DLLs, open handles, and per-process I/O
  - Automated rules engine (alerts, auto-throttling, or auto-suspending runaway tasks)
- **Performance Tab**
  - Real-time, high-FPS telemetry graphs backed by an always-on daemon ring buffer (instant history on open)
  - CPU (aggregate & per-core/thread utilization, frequencies), Memory (working set, commit, pagefile), GPU (utilization, VRAM, encoder/decoder), Disk I/O, and Network throughput
- **System Info Tab**
  - Full hardware & OS summary (CPU architecture/cache, motherboard/BIOS, memory DIMMs, GPUs, storage drives, network adapters, OS build & uptime)
  - Live hardware telemetry (temperatures, clocks, fan RPMs, power draw)
- **Additional Task Manager Features**
  - **Services & Startup Manager**: inspect/start/stop Windows services and manage startup entries
  - **Network & Open Sockets**: live per-process TCP/UDP connections and port bindings
  - **System Tray & Quick-Peek HUD**: always-on tray icon with instant top-consumers popup and one-click kill/freeze
  - **Global Hotkey Summon**: replace or complement `Ctrl+Shift+Esc` workflow

## Tech Stack (Fusion A)

| Layer | Technology | Role |
| :--- | :--- | :--- |
| **Background Daemon & Tray** | **Rust** (`windows`, `sysinfo`, `tray-icon`) | Always-on (~5–10 MB) process polling, ring-buffer telemetry history, rules engine, Named Pipe IPC server, system tray & lightweight Quick-Peek popup |
| **Foreground App** | **Godot 4** + **Rust GDExtension** (`godot-rust` / `gdext`) | On-demand dark-fantasy winter UI, custom GLSL shaders, GPU particles, procedural audio, and high-FPS telemetry visualizations |
| **Shared IPC Protocol** | **Rust** (`serde` / binary framing over Named Pipes) | Shared snapshot, command, and event contract between daemon and foreground UI |
| **Sensor & ETW Bridge** *(Planned)* | **C# (.NET NativeAOT)** (`LibreHardwareMonitorLib`, `TraceEvent`) | Optional elevated headless sidecar for motherboard/fan/voltage sensors, kernel ETW disk/network tracing, and protected-process actions |
