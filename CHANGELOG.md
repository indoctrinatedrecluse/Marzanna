# Changelog

All notable changes to **Marzanna** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-03

### Added
- **Split Windows-Exclusive Architecture**:
  - `marzanna-daemon`: Always-on background Rust daemon & Windows system tray monitor (`\\.\pipe\marzanna` Named Pipe IPC, 1,800-sample telemetry ring buffer, global hotkeys `Ctrl+Alt+M` for Quick-Peek and `Ctrl+Alt+Shift+M` for the Godot Altar).
  - `marzanna-peek`: Lightweight `eframe`/`egui` Quick-Peek flyout HUD with Windows system fonts, custom vector-painted titlebar & action buttons, live CPU/RAM/GPU bars, per-core equalizer, hover sparkline, per-process Windows icons, and instant Freeze/Thaw/Throttle/Exorcise/Trim RAM controls.
  - `marzanna-gdext`: Godot 4.7 GDExtension (`cdylib`) bridge with zero-copy `ImageTexture` conversion for extracted Windows executable icons.
  - `marzanna-protocol`: Shared versioned IPC contract (`APP_VERSION`, `GITHUB_REPO`, `UpdateInfo`) and semver comparison utilities.
- **Deep Win32 / NT / PDH / DXGI / SCM / IPHelper Telemetry**:
  - Native NT `NtQuerySystemInformation` per-core CPU deltas, process/thread snapshots, suspended-state detection, and kernel `SystemExtendedHandleInformation` object-type breakdown.
  - `CallNtPowerInformation` + PDH `\Processor Information(_Total)\% Processor Performance` live core clock speeds.
  - DXGI `IDXGIAdapter3` + PDH `\GPU Engine(*)` & `\GPU Adapter Memory(*)` live GPU 3D/Copy/Video utilization and dedicated/shared VRAM telemetry.
  - PDH `\PhysicalDisk(_Total)` throughput/active % and `\Thermal Zone Information(*)` ACPI temperature readouts, Registry BIOS/motherboard/OS build info, and `GetSystemPowerStatus`.
  - IPHelper (`GetIfTable2`, `GetAdaptersAddresses`, IPv4 & IPv6 `GetExtendedTcpTable` / `GetExtendedUdpTable` with owning process names), Windows Services (`EnumServicesStatusExW` + `QueryServiceConfigW` + Start/Stop), extended Registry/Startup folder inspection, `SHGetFileInfoW` icon extraction, CPU affinity bitmask control (`SetProcessAffinityMask`), `KillProcessTree`, `EmptyWorkingSet` RAM trimming, and `NtSuspendProcess`/`NtResumeProcess`.
- **Gamified Dark-Fantasy Godot 4 UI & Mechanics**:
  - Forward+ Canvas HDR bloom/glow, custom GLSL shaders (`frost_obsidian`, `rune_panel`, `portrait_aura`), CC0 Kenney Particle Pack GPU snow/ember emitters & textured shockwaves, RPG floating combat text, and procedural `SoundForge` winter drone & synth SFX.
  - Wired custom Flow art (`marzanna_portrait.png` inside a spinning `slavic_rune_ring.png` astrolabe + `marzanna_altar_loop.ogv` Altar Theater) and 5 animated `ElementalOrb` liquid gauges.
  - **Hearth Defense & Raid Combat**: Hearth Shield, Frost Focus mana, Solstice Charge, `Szał Zimy` Combo Multiplier, Mythic Raid Boss waves, and 5 active combat abilities (`Ward Strike`, `Frost Lance`, `Perun's Bolt`, `Cleansing Pyre`, `Solstice Nova`).
  - **Rune Forge (`Kuźnia Run`) & Progression**: 5 craftable/equippable Talismans (3 active slots), 4 unlockable Elemental Auras, Hearthkeeper Trials (`Próby Zimy`), repeatable Winter Hunts (`Łowy Zimy`), Sacred Relics (`Relikwie`), Spirit Codex (`Bestiariusz`), Automation Wards, and persistent save state (`user://marzanna_save.json`).
- **Herald of Renewal Auto-Updater & Launch Tooling**:
  - Built-in GitHub Releases version check (`CheckForUpdates`) and staged Windows zip self-updater (`ApplyUpdate`) with themed update prophecy UI.
  - `scripts/run.ps1` and `scripts/stop.ps1` for local building, daemon startup, Quick-Peek, and Godot launch.
  - Tag-triggered GitHub Actions release workflow (`.github/workflows/release.yml`).

[0.1.0]: https://github.com/indoctrinatedrecluse/Marzanna/releases/tag/v0.1.0
