#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Color32, ColorImage, CornerRadius, FontData, FontDefinitions, FontFamily, Pos2, Rect,
    Sense, Stroke, TextureHandle, Vec2,
};
use marzanna_protocol::{
    APP_VERSION, DaemonRequest, DaemonResponse, PIPE_NAME, PerfSample, ProcessPriority,
    TelemetrySnapshot, decode_base64,
};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([476.0, 660.0])
            .with_decorations(false)
            .with_always_on_top()
            .with_resizable(false)
            .with_transparent(false),
        ..Default::default()
    };

    eframe::run_native(
        "Marzanna Quick-Peek",
        options,
        Box::new(|cc| Ok(Box::new(QuickPeekApp::new(cc)))),
    )
}

struct PipeClient {
    reader: Option<BufReader<File>>,
    writer: Option<File>,
}

impl PipeClient {
    fn new() -> Self {
        Self {
            reader: None,
            writer: None,
        }
    }

    fn connect(&mut self) -> bool {
        if self.writer.is_some() && self.reader.is_some() {
            return true;
        }
        let Ok(file) = OpenOptions::new().read(true).write(true).open(PIPE_NAME) else {
            return false;
        };
        let Ok(reader_file) = file.try_clone() else {
            return false;
        };
        self.writer = Some(file);
        self.reader = Some(BufReader::new(reader_file));
        true
    }

    fn send(&mut self, req: &DaemonRequest) -> Result<DaemonResponse, String> {
        if !self.connect() {
            return Err("Daemon offline".to_string());
        }
        let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
        line.push('\n');

        let writer = self.writer.as_mut().ok_or("No writer")?;
        if let Err(e) = writer.write_all(line.as_bytes()).and_then(|_| writer.flush()) {
            self.reader = None;
            self.writer = None;
            return Err(e.to_string());
        }

        let mut resp = String::new();
        let reader = self.reader.as_mut().ok_or("No reader")?;
        match reader.read_line(&mut resp) {
            Ok(0) => {
                self.reader = None;
                self.writer = None;
                Err("Pipe closed".to_string())
            }
            Ok(_) => serde_json::from_str::<DaemonResponse>(&resp).map_err(|e| e.to_string()),
            Err(e) => {
                self.reader = None;
                self.writer = None;
                Err(e.to_string())
            }
        }
    }
}

#[derive(Clone, Copy)]
enum TitleIconKind {
    Pin,
    Refresh,
    Close,
}

#[derive(Clone, Copy)]
enum ActionIconKind {
    Freeze,
    Thaw,
    Throttle,
    Kill,
}

struct QuickPeekApp {
    client: PipeClient,
    snapshot: Option<TelemetrySnapshot>,
    history: Vec<PerfSample>,
    last_poll: Instant,
    status_msg: String,
    search: String,
    sort_by_mem: bool,
    always_on_top: bool,
    icons: HashMap<String, Option<TextureHandle>>,
    positioned_once: bool,
}

impl QuickPeekApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_windows_fonts(&cc.egui_ctx);

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(8, 13, 21);
        visuals.window_fill = Color32::from_rgb(8, 13, 21);
        visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(14, 22, 34);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(18, 30, 46);
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(18, 30, 46);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(28, 54, 80);
        visuals.widgets.active.bg_fill = Color32::from_rgb(38, 76, 110);
        visuals.selection.bg_fill = Color32::from_rgb(54, 175, 224);
        cc.egui_ctx.set_visuals(visuals);

        let mut app = Self {
            client: PipeClient::new(),
            snapshot: None,
            history: Vec::new(),
            last_poll: Instant::now() - Duration::from_secs(5),
            status_msg: "Attuning to Winter's Watch...".to_string(),
            search: String::new(),
            sort_by_mem: false,
            always_on_top: true,
            icons: HashMap::new(),
            positioned_once: false,
        };
        app.poll(&cc.egui_ctx);
        app
    }

    fn poll(&mut self, ctx: &egui::Context) {
        if let Ok(DaemonResponse::Snapshot(snap)) = self.client.send(&DaemonRequest::GetSnapshot) {
            let paths: Vec<String> = snap
                .processes
                .iter()
                .take(28)
                .map(|p| p.exe_path.clone())
                .filter(|p| !p.is_empty() && !self.icons.contains_key(p))
                .collect();
            if !paths.is_empty() {
                self.fetch_missing_icons(ctx, paths);
            }
            self.status_msg = format!(
                "{} • {} MHz • {} threads • {} handles",
                snap.system_info.hostname,
                snap.perf.cpu_freq_mhz,
                snap.perf.total_threads,
                snap.perf.total_handles
            );
            self.snapshot = Some(snap);
        } else {
            self.status_msg = "Daemon offline — click Awaken Daemon".to_string();
        }
        if let Ok(DaemonResponse::History(hist)) =
            self.client.send(&DaemonRequest::GetHistory { max_samples: 60 })
        {
            self.history = hist;
        }
        self.last_poll = Instant::now();
    }

    fn fetch_missing_icons(&mut self, ctx: &egui::Context, paths: Vec<String>) {
        let mut unique = Vec::new();
        let mut seen = HashSet::new();
        for p in paths {
            if seen.insert(p.clone()) {
                unique.push(p);
            }
        }
        if let Ok(DaemonResponse::ProcessIcons(entries)) =
            self.client.send(&DaemonRequest::GetProcessIcons {
                paths: unique.clone(),
            })
        {
            let mut got = HashSet::new();
            for entry in entries {
                got.insert(entry.path.clone());
                if let Some(rgba) = decode_base64(&entry.rgba_base64)
                    && entry.width > 0
                    && entry.height > 0
                {
                    let img = ColorImage::from_rgba_unmultiplied(
                        [entry.width as usize, entry.height as usize],
                        &rgba,
                    );
                    let tex = ctx.load_texture(
                        format!("proc_icon_{}", entry.path),
                        img,
                        egui::TextureOptions::LINEAR,
                    );
                    self.icons.insert(entry.path, Some(tex));
                }
            }
            for p in unique {
                if !got.contains(&p) {
                    self.icons.insert(p, None);
                }
            }
        }
    }
}

impl eframe::App for QuickPeekApp {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if !self.positioned_once
            && let Some(mon) = ctx.input(|i| i.viewport().monitor_size)
        {
            let x = (mon.x - 492.0).max(16.0);
            let y = (mon.y - 720.0).max(16.0);
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(x, y)));
            self.positioned_once = true;
        }

        if self.last_poll.elapsed() >= Duration::from_secs(1) {
            self.poll(&ctx);
        }
        ctx.request_repaint_after(Duration::from_millis(350));

        let frost_cyan = Color32::from_rgb(92, 224, 255);
        let ember = Color32::from_rgb(248, 94, 54);
        let amber = Color32::from_rgb(252, 194, 78);
        let mint = Color32::from_rgb(112, 240, 194);
        let slate_dim = Color32::from_rgb(138, 165, 192);

        let border_col = if let Some(ref s) = self.snapshot {
            if s.perf.cpu_total_percent >= 80.0 {
                ember
            } else if s.perf.cpu_total_percent >= 55.0 {
                amber
            } else {
                Color32::from_rgb(52, 146, 194)
            }
        } else {
            Color32::from_rgb(52, 146, 194)
        };

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(8, 13, 21))
                    .stroke(Stroke::new(1.5, border_col))
                    .inner_margin(12.0),
            )
            .show(root_ui, |ui| {
                // Custom vector-painted draggable titlebar
                let bar_h = 30.0;
                let (bar_rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), bar_h),
                    Sense::hover(),
                );
                let painter = ui.painter_at(bar_rect);
                painter.rect_filled(
                    bar_rect,
                    CornerRadius::same(6),
                    Color32::from_rgb(13, 22, 35),
                );
                painter.rect_stroke(
                    bar_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0, Color32::from_rgb(38, 86, 120)),
                    egui::StrokeKind::Inside,
                );

                // Frost crest icon + title on left
                let crest_center = Pos2::new(bar_rect.left() + 16.0, bar_rect.center().y);
                paint_frost_crest(&painter, crest_center, 7.5, frost_cyan);
                painter.text(
                    Pos2::new(bar_rect.left() + 30.0, bar_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    format!("MARZANNA  QUICK-PEEK  v{APP_VERSION}"),
                    egui::FontId::proportional(13.0),
                    Color32::from_rgb(222, 244, 255),
                );

                // Vector titlebar buttons on right (Pin, Refresh, Close)
                let btn_sz = Vec2::new(26.0, 22.0);
                let close_rect = Rect::from_center_size(
                    Pos2::new(bar_rect.right() - 18.0, bar_rect.center().y),
                    btn_sz,
                );
                let refresh_rect = Rect::from_center_size(
                    Pos2::new(bar_rect.right() - 48.0, bar_rect.center().y),
                    btn_sz,
                );
                let pin_rect = Rect::from_center_size(
                    Pos2::new(bar_rect.right() - 78.0, bar_rect.center().y),
                    btn_sz,
                );

                let drag_rect = Rect::from_min_max(
                    bar_rect.min,
                    Pos2::new(pin_rect.left() - 6.0, bar_rect.max.y),
                );
                if ui.interact(drag_rect, ui.scope_id().with("title_drag"), Sense::drag()).dragged() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

                if paint_title_btn(ui, pin_rect, TitleIconKind::Pin, self.always_on_top, frost_cyan, "Toggle Always-on-Top") {
                    self.always_on_top = !self.always_on_top;
                    let level = if self.always_on_top {
                        egui::WindowLevel::AlwaysOnTop
                    } else {
                        egui::WindowLevel::Normal
                    };
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                }
                if paint_title_btn(ui, refresh_rect, TitleIconKind::Refresh, false, frost_cyan, "Refresh Telemetry") {
                    self.poll(&ctx);
                }
                if paint_title_btn(ui, close_rect, TitleIconKind::Close, false, ember, "Close Quick-Peek (Esc)") {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.colored_label(slate_dim, egui::RichText::new(&self.status_msg).size(11.5));
                    if self.snapshot.is_none() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Awaken Daemon").clicked() && summon_daemon() {
                                self.poll(&ctx);
                            }
                        });
                    }
                });
                ui.add_space(4.0);

                if let Some(snap) = self.snapshot.clone() {
                    let cpu = snap.perf.cpu_total_percent;
                    let mem_used = snap.perf.mem_used_bytes as f32 / 1_073_741_824.0;
                    let mem_tot = (snap.perf.mem_total_bytes as f32 / 1_073_741_824.0).max(0.1);
                    let mem_pct = (mem_used / mem_tot) * 100.0;
                    let gpu_pct = snap
                        .perf
                        .gpus
                        .first()
                        .and_then(|g| g.utilization_percent)
                        .unwrap_or(0.0);

                    let (season, season_col) = if cpu > 80.0 || mem_pct > 88.0 {
                        ("GNIEW MARZANNY • WRATH", ember)
                    } else if cpu > 55.0 {
                        ("ZAMIEĆ • BLIZZARD", amber)
                    } else if cpu > 25.0 {
                        ("ZIMA • DEEP FROST", frost_cyan)
                    } else {
                        ("PRZEDWIOŚNIE • CALM", mint)
                    };

                    // Season pill + thermal
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(13, 21, 33))
                        .stroke(Stroke::new(1.0, season_col.gamma_multiply(0.55)))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(season_col, egui::RichText::new(season).strong().size(12.0));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if let Some(temp) = snap.system_info.thermal_c {
                                        ui.colored_label(amber, format!("{temp:.0} C"));
                                        ui.colored_label(slate_dim, " | ");
                                    }
                                    ui.colored_label(slate_dim, format!("Procs: {}", snap.processes.len()));
                                });
                            });
                        });

                    ui.add_space(6.0);

                    // CPU / RAM / GPU Meter Bars
                    draw_meter_bar(ui, "CPU", &format!("{cpu:.1}% ({:.2} GHz)", snap.perf.cpu_freq_mhz as f32 / 1000.0), cpu / 100.0, if cpu > 80.0 { ember } else { frost_cyan });
                    draw_meter_bar(ui, "RAM", &format!("{mem_used:.1} / {mem_tot:.1} GiB ({mem_pct:.0}%)"), mem_pct / 100.0, Color32::from_rgb(136, 178, 255));
                    draw_meter_bar(ui, "GPU", &format!("{gpu_pct:.0}% • DISK R{:.1}/W{:.1}M • NET ↓{:.0}/↑{:.0}K",
                        snap.perf.disk_read_bytes_per_sec as f32 / 1_048_576.0,
                        snap.perf.disk_write_bytes_per_sec as f32 / 1_048_576.0,
                        snap.perf.net_rx_bytes_per_sec as f32 / 1024.0,
                        snap.perf.net_tx_bytes_per_sec as f32 / 1024.0,
                    ), gpu_pct / 100.0, mint);

                    ui.add_space(4.0);
                    draw_core_equalizer(ui, &snap.perf.cpu_per_core, frost_cyan, ember);
                    ui.add_space(5.0);
                    draw_sparkline(ui, &self.history, frost_cyan, ember);
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.colored_label(frost_cyan, egui::RichText::new("Top Spirits").strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search)
                                .hint_text("Filter name or PID...")
                                .desired_width(210.0),
                        );
                        let sort_label = if self.sort_by_mem { "Sort: RAM" } else { "Sort: CPU" };
                        if ui.button(sort_label).clicked() {
                            self.sort_by_mem = !self.sort_by_mem;
                        }
                    });
                    ui.add_space(4.0);

                    let q = self.search.trim().to_lowercase();
                    let mut list = snap.processes.clone();
                    if self.sort_by_mem {
                        list.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
                    }
                    let filtered: Vec<_> = list
                        .into_iter()
                        .filter(|p| {
                            q.is_empty()
                                || p.name.to_lowercase().contains(&q)
                                || p.pid.to_string().contains(&q)
                        })
                        .take(18)
                        .collect();

                    egui::ScrollArea::vertical().max_height(232.0).show(ui, |ui| {
                        for proc_ in filtered {
                            let is_frozen = proc_.status == "Frozen";
                            let row_fill = if is_frozen {
                                Color32::from_rgb(16, 34, 54)
                            } else {
                                Color32::from_rgb(14, 21, 33)
                            };
                            let stroke_col = if is_frozen {
                                frost_cyan.gamma_multiply(0.55)
                            } else if proc_.cpu_percent >= 25.0 {
                                ember.gamma_multiply(0.55)
                            } else {
                                Color32::from_rgb(26, 46, 68)
                            };

                            egui::Frame::NONE
                                .fill(row_fill)
                                .stroke(Stroke::new(1.0, stroke_col))
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(egui::Margin::symmetric(8, 5))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if let Some(Some(tex)) = self.icons.get(&proc_.exe_path) {
                                            ui.image((tex.id(), Vec2::splat(16.0)));
                                        } else {
                                            let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                            paint_frost_crest(&ui.painter_at(r), r.center(), 5.5, slate_dim);
                                        }

                                        let name = truncate_chars(&proc_.name, 19);
                                        ui.strong(name).on_hover_text(format!(
                                            "{} (PID {})\n{}\nThreads: {} | Handles: {} | {}",
                                            proc_.name,
                                            proc_.pid,
                                            proc_.exe_path,
                                            proc_.thread_count,
                                            proc_.handle_count,
                                            proc_.priority_label
                                        ));
                                        ui.colored_label(
                                            if proc_.cpu_percent >= 25.0 { ember } else { slate_dim },
                                            format!(
                                                "{:.1}%  {:.0}M",
                                                proc_.cpu_percent,
                                                proc_.memory_bytes as f32 / 1_048_576.0
                                            ),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if paint_action_btn(ui, ActionIconKind::Kill, ember, "Exorcise (Terminate)")
                                                    && let Ok(DaemonResponse::ActionResult {
                                                        message,
                                                        ..
                                                    }) = self.client.send(&DaemonRequest::KillProcess {
                                                        pid: proc_.pid,
                                                    })
                                                {
                                                    self.status_msg = message;
                                                }
                                                let (kind, col, tip) = if is_frozen {
                                                    (ActionIconKind::Thaw, amber, "Thaw (Resume)")
                                                } else {
                                                    (ActionIconKind::Freeze, frost_cyan, "Freeze (Suspend)")
                                                };
                                                if paint_action_btn(ui, kind, col, tip) {
                                                    let req = if is_frozen {
                                                        DaemonRequest::ResumeProcess { pid: proc_.pid }
                                                    } else {
                                                        DaemonRequest::SuspendProcess { pid: proc_.pid }
                                                    };
                                                    if let Ok(DaemonResponse::ActionResult {
                                                        message,
                                                        ..
                                                    }) = self.client.send(&req)
                                                    {
                                                        self.status_msg = message;
                                                    }
                                                }
                                                if paint_action_btn(ui, ActionIconKind::Throttle, slate_dim, "Throttle to Below Normal")
                                                    && let Ok(DaemonResponse::ActionResult {
                                                        message,
                                                        ..
                                                    }) = self.client.send(
                                                        &DaemonRequest::SetProcessPriority {
                                                            pid: proc_.pid,
                                                            priority: ProcessPriority::BelowNormal,
                                                        },
                                                    )
                                                {
                                                    self.status_msg = message;
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(3.0);
                        }
                    });
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        let purge_btn = egui::Button::new(
                            egui::RichText::new("Trim RAM")
                                .color(frost_cyan)
                                .strong(),
                        )
                        .fill(Color32::from_rgb(16, 30, 48))
                        .stroke(Stroke::new(1.0, frost_cyan.gamma_multiply(0.6)))
                        .min_size(Vec2::new(112.0, 32.0));
                        if ui.add(purge_btn).clicked()
                            && let Ok(DaemonResponse::ActionResult { message, .. }) =
                                self.client.send(&DaemonRequest::TrimWorkingSets)
                        {
                            self.status_msg = message;
                        }

                        let btn = egui::Button::new(
                            egui::RichText::new("Summon Marzanna Altar (Godot)")
                                .color(Color32::from_rgb(8, 13, 21))
                                .strong(),
                        )
                        .fill(frost_cyan)
                        .min_size(Vec2::new(ui.available_width(), 32.0));

                        if ui.add(btn).clicked() {
                            summon_godot();
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
            });
    }
}

fn install_windows_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut loaded_any = false;
    for (name, path) in [
        ("win_segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
        ("win_segoe_sym", r"C:\Windows\Fonts\seguisym.ttf"),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(if name == "win_segoe_ui" { 0 } else { 1 }, name.to_owned());
            loaded_any = true;
        }
    }
    if loaded_any {
        ctx.set_fonts(fonts);
    }
}

fn paint_frost_crest(painter: &egui::Painter, center: Pos2, radius: f32, col: Color32) {
    for i in 0..4 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let d = Vec2::new(ang.cos(), ang.sin()) * radius;
        painter.line_segment([center - d, center + d], Stroke::new(1.4, col));
    }
    painter.circle_stroke(center, radius * 0.45, Stroke::new(1.1, col));
}

fn paint_title_btn(
    ui: &mut egui::Ui,
    rect: Rect,
    kind: TitleIconKind,
    active: bool,
    accent: Color32,
    tooltip: &str,
) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(tooltip), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter_at(rect);

    let bg = if hovered {
        accent.gamma_multiply(0.28)
    } else if active {
        accent.gamma_multiply(0.18)
    } else {
        Color32::from_rgb(20, 32, 48)
    };
    let border = if hovered || active {
        accent
    } else {
        Color32::from_rgb(48, 86, 118)
    };
    painter.rect_filled(rect, CornerRadius::same(4), bg);
    painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, border), egui::StrokeKind::Inside);

    let c = rect.center();
    let fg = if hovered || active { Color32::WHITE } else { Color32::from_rgb(190, 224, 245) };
    let stroke = Stroke::new(1.6, fg);

    match kind {
        TitleIconKind::Close => {
            let d = Vec2::splat(4.5);
            painter.line_segment([c - d, c + d], stroke);
            painter.line_segment([Pos2::new(c.x - d.x, c.y + d.y), Pos2::new(c.x + d.x, c.y - d.y)], stroke);
        }
        TitleIconKind::Refresh => {
            let r = 5.0;
            let mut pts = Vec::with_capacity(14);
            for i in 0..=12 {
                let t = (i as f32 / 12.0) * std::f32::consts::PI * 1.55 - 0.5;
                pts.push(Pos2::new(c.x + t.cos() * r, c.y + t.sin() * r));
            }
            if let Some(&end) = pts.last() {
                painter.add(egui::Shape::line(pts, stroke));
                painter.line_segment([end, end + Vec2::new(-3.5, -1.0)], stroke);
                painter.line_segment([end, end + Vec2::new(-0.5, -3.8)], stroke);
            }
        }
        TitleIconKind::Pin => {
            let pts = vec![
                Pos2::new(c.x, c.y - 5.5),
                Pos2::new(c.x + 4.5, c.y),
                Pos2::new(c.x, c.y + 5.5),
                Pos2::new(c.x - 4.5, c.y),
            ];
            if active {
                painter.add(egui::Shape::convex_polygon(pts, accent, Stroke::NONE));
            } else {
                painter.add(egui::Shape::closed_line(pts, stroke));
            }
        }
    }

    resp.on_hover_text(tooltip).clicked()
}

fn paint_action_btn(
    ui: &mut egui::Ui,
    kind: ActionIconKind,
    accent: Color32,
    tooltip: &str,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter_at(rect);

    let bg = if hovered {
        accent.gamma_multiply(0.32)
    } else {
        Color32::from_rgb(20, 32, 48)
    };
    painter.rect_filled(rect, CornerRadius::same(4), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0, if hovered { accent } else { Color32::from_rgb(42, 72, 98) }),
        egui::StrokeKind::Inside,
    );

    let c = rect.center();
    let stroke = Stroke::new(1.5, if hovered { Color32::WHITE } else { accent });
    match kind {
        ActionIconKind::Kill => {
            let d = Vec2::splat(4.0);
            painter.line_segment([c - d, c + d], stroke);
            painter.line_segment([Pos2::new(c.x - d.x, c.y + d.y), Pos2::new(c.x + d.x, c.y - d.y)], stroke);
        }
        ActionIconKind::Freeze => {
            paint_frost_crest(&painter, c, 5.0, if hovered { Color32::WHITE } else { accent });
        }
        ActionIconKind::Thaw => {
            // Triangle play/resume glyph
            let pts = vec![
                Pos2::new(c.x - 3.5, c.y - 4.5),
                Pos2::new(c.x + 4.5, c.y),
                Pos2::new(c.x - 3.5, c.y + 4.5),
            ];
            painter.add(egui::Shape::convex_polygon(pts, if hovered { Color32::WHITE } else { accent }, Stroke::NONE));
        }
        ActionIconKind::Throttle => {
            painter.line_segment([Pos2::new(c.x, c.y - 4.5), Pos2::new(c.x, c.y + 4.0)], stroke);
            painter.line_segment([Pos2::new(c.x - 3.5, c.y + 0.8), Pos2::new(c.x, c.y + 4.2)], stroke);
            painter.line_segment([Pos2::new(c.x + 3.5, c.y + 0.8), Pos2::new(c.x, c.y + 4.2)], stroke);
        }
    }
    resp.on_hover_text(tooltip).clicked()
}

fn draw_meter_bar(ui: &mut egui::Ui, label: &str, value_text: &str, frac: f32, col: Color32) {
    let desired = Vec2::new(ui.available_width(), 19.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(12, 20, 31));
    let fill_w = (rect.width() * frac.clamp(0.0, 1.0)).max(2.0);
    let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
    painter.rect_filled(fill_rect, CornerRadius::same(4), col.gamma_multiply(0.32));
    painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgb(32, 66, 94)), egui::StrokeKind::Inside);

    painter.text(
        Pos2::new(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(11.5),
        col,
    );
    painter.text(
        Pos2::new(rect.right() - 8.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        value_text,
        egui::FontId::proportional(11.5),
        Color32::from_rgb(218, 236, 250),
    );
    ui.add_space(2.0);
}

fn draw_core_equalizer(ui: &mut egui::Ui, cores: &[f32], frost: Color32, ember: Color32) {
    if cores.is_empty() {
        return;
    }
    let desired = Vec2::new(ui.available_width(), 22.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(11, 18, 29));

    let n = cores.len();
    let pad = 4.0;
    let gap = 2.0;
    let avail_w = rect.width() - pad * 2.0 - gap * (n.saturating_sub(1)) as f32;
    let bar_w = (avail_w / n as f32).max(2.0);
    for (i, &pct) in cores.iter().enumerate() {
        let t = (pct / 100.0).clamp(0.0, 1.0);
        let h = ((rect.height() - 6.0) * t).max(2.0);
        let x = rect.left() + pad + i as f32 * (bar_w + gap);
        let r = Rect::from_min_max(
            Pos2::new(x, rect.bottom() - 3.0 - h),
            Pos2::new(x + bar_w, rect.bottom() - 3.0),
        );
        let col = if t > 0.75 { ember } else { frost };
        painter.rect_filled(r, CornerRadius::same(1), col);
    }
    resp.on_hover_text(format!("{} logical cores live equalizer", n));
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn draw_sparkline(ui: &mut egui::Ui, history: &[PerfSample], frost: Color32, ember: Color32) {
    let desired = Vec2::new(ui.available_width(), 64.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(13, 20, 31));
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, Color32::from_rgb(35, 72, 98)),
        egui::StrokeKind::Inside,
    );

    if history.len() < 2 {
        return;
    }

    let n = history.len();
    let mut cpu_pts = Vec::with_capacity(n);
    let mut mem_pts = Vec::with_capacity(n);

    for (idx, s) in history.iter().enumerate() {
        let t = idx as f32 / (n - 1) as f32;
        let x = rect.left() + 6.0 + t * (rect.width() - 12.0);
        let cpu_norm = (s.cpu_total_percent / 100.0).clamp(0.0, 1.0);
        let mem_norm = if s.mem_total_bytes > 0 {
            (s.mem_used_bytes as f32 / s.mem_total_bytes as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        cpu_pts.push(Pos2::new(x, rect.bottom() - 6.0 - cpu_norm * (rect.height() - 12.0)));
        mem_pts.push(Pos2::new(x, rect.bottom() - 6.0 - mem_norm * (rect.height() - 12.0)));
    }

    painter.add(egui::Shape::line(mem_pts, Stroke::new(1.4, Color32::from_rgb(135, 165, 255))));
    let last_cpu = history.last().map(|s| s.cpu_total_percent).unwrap_or(0.0);
    let cpu_col = if last_cpu > 80.0 { ember } else { frost };
    painter.add(egui::Shape::line(cpu_pts, Stroke::new(2.0, cpu_col)));

    if let Some(hover_pos) = resp.hover_pos() {
        let frac = ((hover_pos.x - (rect.left() + 6.0)) / (rect.width() - 12.0)).clamp(0.0, 1.0);
        let idx = ((frac * (n - 1) as f32).round() as usize).min(n - 1);
        let s = &history[idx];
        let mem_pct = if s.mem_total_bytes > 0 {
            (s.mem_used_bytes as f32 / s.mem_total_bytes as f32) * 100.0
        } else {
            0.0
        };
        resp.on_hover_text(format!(
            "CPU: {:.1}% ({} MHz)\nRAM: {:.1}%",
            s.cpu_total_percent, s.cpu_freq_mhz, mem_pct
        ));
    }
}

fn summon_daemon() -> bool {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let daemon_exe = dir.join("marzanna-daemon.exe");
        if daemon_exe.exists() {
            return Command::new(daemon_exe)
                .creation_flags(0x0800_0008)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok();
        }
    }
    false
}

fn summon_godot() {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let standalone = dir.join("Marzanna.exe");
        if standalone.exists() {
            let _ = Command::new(standalone).current_dir(dir).spawn();
            return;
        }
    }

    let mut cmd = Command::new("godot");
    if let Some(dir) = locate_godot_project() {
        cmd.arg("--path").arg(dir);
    }
    let _ = cmd.spawn();
}

fn locate_godot_project() -> Option<PathBuf> {
    if let Ok(cwd) = std::env::current_dir() {
        let p = cwd.join("godot");
        if p.join("project.godot").exists() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().take(5) {
            let p = anc.join("godot");
            if p.join("project.godot").exists() {
                return Some(p);
            }
        }
    }
    None
}
