mod ipc;
mod nt_sys;
mod pdh_dxgi;
mod rules;
mod telemetry;
mod updater;
mod windows_extra;

use std::path::PathBuf;
use std::process::Command;

use tracing::{error, info, warn};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, FindWindowW, GetForegroundWindow, GetMessageW, KillTimer, MSG,
    PostMessageW, PostQuitMessage, SW_RESTORE, SetForegroundWindow, SetTimer, ShowWindow,
    TranslateMessage, WM_CLOSE, WM_HOTKEY, WM_TIMER,
};
use windows::core::w;

use crate::ipc::spawn_ipc_server;
use crate::telemetry::{TelemetryState, spawn_collector};

const HOTKEY_PEEK_ID: i32 = 1;
const HOTKEY_ALTAR_ID: i32 = 2;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "marzanna_daemon=info".into()),
        )
        .init();

    info!("Awakening Marzanna Windows-native daemon...");

    let state = TelemetryState::new();
    let state_bg = std::sync::Arc::clone(&state);

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("failed to build Tokio runtime");
        rt.block_on(async move {
            spawn_collector(std::sync::Arc::clone(&state_bg));
            spawn_ipc_server(state_bg);
            std::future::pending::<()>().await;
        });
    });

    // Build tray menu with live system monitor readout & procedural meter icon.
    let tray_menu = Menu::new();
    let live_stats_item = MenuItem::new(
        format!("Marzanna v{} • CPU --% | RAM --", marzanna_protocol::APP_VERSION),
        false,
        None,
    );
    let top_proc_item = MenuItem::new("Top Spirit: --", false, None);
    let peek_item = MenuItem::new("Quick-Peek Frost HUD (Ctrl+Alt+M)", true, None);
    let summon_item = MenuItem::new("Summon Marzanna Altar (Ctrl+Alt+Shift+M)", true, None);
    let trim_item = MenuItem::new("Rite of Purging (Trim RAM)", true, None);
    let log_item = MenuItem::new("Log Quick Snapshot", true, None);
    let quit_item = MenuItem::new("Banish Daemon", true, None);

    let peek_id = peek_item.id().clone();
    let summon_id = summon_item.id().clone();
    let trim_id = trim_item.id().clone();
    let log_id = log_item.id().clone();
    let quit_id = quit_item.id().clone();

    let _ = tray_menu.append_items(&[
        &live_stats_item,
        &top_proc_item,
        &PredefinedMenuItem::separator(),
        &peek_item,
        &summon_item,
        &trim_item,
        &log_item,
        &PredefinedMenuItem::separator(),
        &quit_item,
    ]);

    let icon = build_live_tray_icon(10.0, 20.0, false);
    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("Marzanna — Winter's Watch (Click: Quick-Peek | Double-Click: Altar)")
        .with_icon(icon)
        .build()
        .expect("failed to create system tray icon");

    let menu_rx = MenuEvent::receiver();
    let tray_rx = TrayIconEvent::receiver();

    // Register global Windows hotkeys and a 1.5s Win32 tray monitor timer
    let timer_id = unsafe {
        if RegisterHotKey(
            None,
            HOTKEY_PEEK_ID,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            0x4D,
        )
        .is_err()
        {
            warn!("Could not register Ctrl+Alt+M global hotkey (already in use)");
        }
        if RegisterHotKey(
            None,
            HOTKEY_ALTAR_ID,
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            0x4D,
        )
        .is_err()
        {
            warn!("Could not register Ctrl+Alt+Shift+M global hotkey (already in use)");
        }
        SetTimer(None, 0, 1500, None)
    };

    let mut last_quantized: (u8, u8, bool) = (255, 255, false);

    // Win32 message pump for tray-icon + muda menu + WM_HOTKEY + WM_TIMER events.
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_HOTKEY {
                match msg.wParam.0 as i32 {
                    HOTKEY_PEEK_ID => toggle_or_summon_quick_peek(true),
                    HOTKEY_ALTAR_ID => summon_godot_hud(),
                    _ => {}
                }
            } else if msg.message == WM_TIMER {
                let snap = state.snapshot();
                if snap.perf.mem_total_bytes > 0 {
                    let cpu = snap.perf.cpu_total_percent;
                    let mem_used_g = snap.perf.mem_used_bytes as f64 / 1_073_741_824.0;
                    let mem_tot_g = (snap.perf.mem_total_bytes as f64 / 1_073_741_824.0).max(0.1);
                    let mem_pct = ((mem_used_g / mem_tot_g) * 100.0) as f32;
                    let gpu_pct = snap
                        .perf
                        .gpus
                        .first()
                        .and_then(|g| g.utilization_percent)
                        .unwrap_or(0.0);
                    let freq_g = snap.perf.cpu_freq_mhz as f32 / 1000.0;

                    let top_str = snap
                        .processes
                        .first()
                        .map(|p| format!("{} ({:.0}%)", p.name, p.cpu_percent))
                        .unwrap_or_else(|| "-".to_string());

                    live_stats_item.set_text(format!(
                        "CPU {cpu:.0}% ({freq_g:.1}GHz) | RAM {mem_used_g:.1}/{mem_tot_g:.0}G | GPU {gpu_pct:.0}%"
                    ));
                    top_proc_item.set_text(format!("Top Spirit: {top_str}"));

                    let mut tip = format!(
                        "Marzanna • CPU {cpu:.0}% ({freq_g:.1}G) • RAM {mem_used_g:.1}/{mem_tot_g:.0}G • GPU {gpu_pct:.0}%\nTop: {top_str}"
                    );
                    if tip.chars().count() > 120 {
                        tip = tip.chars().take(120).collect();
                    }
                    let _ = tray_icon.set_tooltip(Some(tip));

                    let is_wrath = cpu >= 80.0 || mem_pct >= 88.0;
                    let quant = (
                        ((cpu / 5.0).round() as u8).min(20),
                        ((mem_pct / 5.0).round() as u8).min(20),
                        is_wrath,
                    );
                    if quant != last_quantized {
                        last_quantized = quant;
                        let new_icon = build_live_tray_icon(cpu, mem_pct, is_wrath);
                        let _ = tray_icon.set_icon(Some(new_icon));
                    }
                }
            }

            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);

            while let Ok(event) = menu_rx.try_recv() {
                if event.id == peek_id {
                    toggle_or_summon_quick_peek(false);
                } else if event.id == summon_id {
                    summon_godot_hud();
                } else if event.id == trim_id {
                    match windows_extra::trim_all_working_sets() {
                        Ok(msg) => info!("{msg}"),
                        Err(e) => warn!("Trim failed: {e}"),
                    }
                } else if event.id == log_id {
                    let snap = state.snapshot();
                    info!(
                        "Quick Snapshot | CPU: {:.1}% ({} MHz) | RAM: {:.2}/{:.2} GiB | Procs: {} | Handles: {}",
                        snap.perf.cpu_total_percent,
                        snap.perf.cpu_freq_mhz,
                        snap.perf.mem_used_bytes as f64 / 1073741824.0,
                        snap.perf.mem_total_bytes as f64 / 1073741824.0,
                        snap.processes.len(),
                        snap.perf.total_handles,
                    );
                } else if event.id == quit_id {
                    info!("Banishing Marzanna daemon...");
                    PostQuitMessage(0);
                }
            }

            while let Ok(event) = tray_rx.try_recv() {
                match event {
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } => toggle_or_summon_quick_peek(false),
                    TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => summon_godot_hud(),
                    _ => {}
                }
            }
        }

        if timer_id != 0 {
            let _ = KillTimer(None, timer_id);
        }
        let _ = UnregisterHotKey(None, HOTKEY_PEEK_ID);
        let _ = UnregisterHotKey(None, HOTKEY_ALTAR_ID);
    }
}

fn toggle_or_summon_quick_peek(allow_toggle_close: bool) {
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, w!("Marzanna Quick-Peek"))
            && !hwnd.is_invalid()
        {
            if allow_toggle_close && GetForegroundWindow() == hwnd {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            } else {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
            return;
        }
    }

    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let peek_exe = dir.join("marzanna-peek.exe");
        if peek_exe.exists() {
            if let Err(e) = Command::new(peek_exe).spawn() {
                error!("Failed to launch marzanna-peek: {e}");
            }
            return;
        }
    }
    info!("marzanna-peek.exe not built next to daemon; falling back to Godot HUD");
    summon_godot_hud();
}

fn summon_godot_hud() {
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, w!("Marzanna — Winter's Watch"))
            && !hwnd.is_invalid()
        {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
            return;
        }
    }

    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let standalone = dir.join("Marzanna.exe");
        if standalone.exists() {
            info!("Summoning standalone Marzanna HUD: {:?}", standalone);
            if let Err(e) = Command::new(standalone).current_dir(dir).spawn() {
                error!("Failed to launch Marzanna.exe: {e}");
            }
            return;
        }
    }

    let project_dir = locate_godot_project();
    info!("Summoning Godot HUD from {:?}", project_dir);

    let mut cmd = Command::new("godot");
    if let Some(dir) = project_dir {
        cmd.arg("--path").arg(dir);
    }
    if let Err(e) = cmd.spawn() {
        error!("Failed to launch Godot HUD (`godot` on PATH): {e}");
    }
}

fn locate_godot_project() -> Option<PathBuf> {
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join("godot");
        if candidate.join("project.godot").exists() {
            return Some(candidate);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().take(5) {
            let candidate = ancestor.join("godot");
            if candidate.join("project.godot").exists() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Generates a live 32x32 Windows System Tray monitor icon:
/// Left bar = CPU %, Right bar = RAM %, Center = Slavic frost-star rune.
fn build_live_tray_icon(cpu_pct: f32, mem_pct: f32, is_wrath: bool) -> Icon {
    const SIZE: usize = 32;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    let center = (SIZE as f32 - 1.0) / 2.0;

    let cpu_fill_y = SIZE as f32 - (cpu_pct.clamp(0.0, 100.0) / 100.0) * 28.0 - 2.0;
    let mem_fill_y = SIZE as f32 - (mem_pct.clamp(0.0, 100.0) / 100.0) * 28.0 - 2.0;

    let cpu_col = if cpu_pct >= 80.0 {
        [250u8, 86, 52]
    } else if cpu_pct >= 55.0 {
        [252, 194, 78]
    } else {
        [82, 224, 255]
    };

    let mem_col = if mem_pct >= 85.0 {
        [244u8, 82, 118]
    } else {
        [142, 178, 255]
    };

    let rune_col = if is_wrath {
        [255u8, 105, 65]
    } else {
        [152, 240, 255]
    };

    for y in 0..SIZE {
        for x in 0..SIZE {
            let idx = (y * SIZE + x) * 4;
            let yf = y as f32;

            // Left CPU meter bar (x = 1..=4, y = 2..=29)
            if (1..=4).contains(&x) && (2..=29).contains(&y) {
                if yf >= cpu_fill_y {
                    rgba[idx] = cpu_col[0];
                    rgba[idx + 1] = cpu_col[1];
                    rgba[idx + 2] = cpu_col[2];
                    rgba[idx + 3] = 255;
                } else {
                    rgba[idx] = 20;
                    rgba[idx + 1] = 32;
                    rgba[idx + 2] = 48;
                    rgba[idx + 3] = 220;
                }
                continue;
            }

            // Right RAM meter bar (x = 27..=30, y = 2..=29)
            if (27..=30).contains(&x) && (2..=29).contains(&y) {
                if yf >= mem_fill_y {
                    rgba[idx] = mem_col[0];
                    rgba[idx + 1] = mem_col[1];
                    rgba[idx + 2] = mem_col[2];
                    rgba[idx + 3] = 255;
                } else {
                    rgba[idx] = 20;
                    rgba[idx + 1] = 32;
                    rgba[idx + 2] = 48;
                    rgba[idx + 3] = 220;
                }
                continue;
            }

            // Center Slavic frost-star crest
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= 10.5 {
                let on_cross = dx.abs() <= 1.1 || dy.abs() <= 1.1;
                let on_diag = (dx.abs() - dy.abs()).abs() <= 1.1 && dist <= 8.2;
                let on_ring = (dist - 9.2).abs() <= 1.0;

                if on_cross || on_diag || on_ring {
                    rgba[idx] = rune_col[0];
                    rgba[idx + 1] = rune_col[1];
                    rgba[idx + 2] = rune_col[2];
                    rgba[idx + 3] = 255;
                } else {
                    rgba[idx] = 10;
                    rgba[idx + 1] = 16;
                    rgba[idx + 2] = 26;
                    rgba[idx + 3] = 245;
                }
            }
        }
    }

    Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).expect("valid RGBA icon")
}
