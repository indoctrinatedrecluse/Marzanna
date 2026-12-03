# Marzanna Sensors & ETW Bridge (Planned)

This directory is reserved for the **optional elevated C# (.NET NativeAOT) sidecar** planned for a later milestone.

## Planned Responsibilities
- **Hardware Sensors**: Motherboard temperatures, fan RPMs, voltages, and package power via `LibreHardwareMonitorLib`.
- **Kernel Telemetry (ETW)**: Low-overhead per-process Disk I/O and TCP/UDP socket attribution via `Microsoft.Diagnostics.Tracing.TraceEvent`.
- **IPC Integration**: Streams enriched sensor/ETW events into `marzanna-daemon` over a dedicated Named Pipe (`\\.\pipe\marzanna-sensors`) so the unprivileged Rust daemon and Godot 4 HUD never require permanent elevation.
