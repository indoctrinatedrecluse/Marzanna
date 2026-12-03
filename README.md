# Marzanna

> *Goddess of winter and death. Task Manager, reborn.*

## Theme & Brief

**Marzanna** (named after the Polish name for the Slavic goddess of death and winter) is a Windows-exclusive dark-fantasy Task Manager alternative built around frosted obsidian surfaces, ice and ash shaders, shattering termination effects, RPG Hearth-Defense mechanics, and crisp real-time telemetry.

To deliver dramatic visuals without turning into a permanent background memory hog, Marzanna splits its runtime into two parts: a featherweight **always-on Rust daemon & system tray** that records system history in the background, and a **summoned Godot 4 foreground HUD** that spins up on demand with full Forward+ bloom, shaders, particles, and instant historical graphs—then unloads cleanly back to the tray when closed.

## Quick Start (Portable Windows Release)

Download and unzip `Marzanna-vX.Y.Z-windows-x86_64.zip` anywhere (no Rust, Cargo, or Godot installation required):

- **Full Altar UI**: Double-click `Marzanna.exe` (automatically awakens `marzanna-daemon.exe` in the system tray).
- **Tray Monitor Only**: Double-click `Marzanna-Tray.cmd` (or run `marzanna-daemon.exe`).
- **Quick-Peek Flyout**: Double-click `Marzanna-QuickPeek.cmd`, click the system tray icon, or press `Ctrl+Alt+M` (`Ctrl+Alt+Shift+M` summons the full Altar).
- **Stop Background Processes**: Double-click `Marzanna-Stop.cmd` or right-click the tray icon -> *Banish Daemon*.

## Building & Running from Source (Windows)

```powershell
# Build Rust workspace + start daemon + launch Godot 4 Altar (add -WithPeek for Quick-Peek too)
.\scripts\run.ps1 -WithPeek

# Release build
.\scripts\run.ps1 -Release
```

## Scope

- **Processes Tab (`Księga Dusz`)**
  - Live Win32/NT process list & tree view with per-process Windows icons, search, filtering, and multi-column sorting
  - Process actions: terminate (*Exorcise*), kill process tree (*Banish Tree*), suspend/resume (*Freeze* / *Thaw*), priority class (`Idle`..`Realtime`), and CPU core affinity bitmask (`SetProcessAffinityMask`)
  - Deep inspection: command line, user/SID, integrity level, architecture, GDI/USER objects, loaded modules/DLLs, kernel handle object-type breakdown, threads, and per-process open sockets
  - Automated rules engine (alerts, auto-throttling, or auto-suspending/terminating runaway tasks)
- **Performance Tab (`Puls Żywiołów`) & Gamified RPG Layer**
  - Real-time glowing telemetry graphs backed by an always-on 1,800-sample daemon ring buffer
  - Native NT/PDH/DXGI telemetry: aggregate & per-core CPU + GHz frequencies, Memory & Commit/Kernel Pools, DXGI + PDH GPU engines & VRAM, PhysicalDisk I/O, and IPHelper Network throughput
  - Hearth Defense & Raid Combat (`Hearth Shield`, `Frost Focus`, `Szał Zimy` Combo Multiplier, Mythic Raid Boss waves, 5 active abilities, Rune Forge Talismans, Spirit Codex, Winter Hunts, and Elemental Auras)
- **System Info (`Kronika Sprzętu`) & Wardens (`Strażnicy`)**
  - Motherboard/BIOS, UEFI, OS build, power/battery, ACPI thermal zone, DXGI GPUs, storage drives, and network adapters
  - Windows Services (`Start`/`Stop`), Startup Registry & Startup Folder entries, IPv4/IPv6 TCP/UDP open sockets, and **Herald of Renewal** GitHub Releases auto-updater
