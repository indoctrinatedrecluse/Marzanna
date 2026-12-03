use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture};
use godot::prelude::*;
use marzanna_protocol::{
    APP_VERSION, AutomationRule, DaemonRequest, DaemonResponse, PIPE_NAME, ProcessPriority,
    decode_base64,
};

#[derive(GodotClass)]
#[class(base=Node)]
pub struct MarzannaBridge {
    base: Base<Node>,
    reader: Option<BufReader<File>>,
    writer: Option<File>,
    icon_cache: HashMap<String, Option<Gd<ImageTexture>>>,
}

#[godot_api]
impl INode for MarzannaBridge {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            reader: None,
            writer: None,
            icon_cache: HashMap::new(),
        }
    }
}

#[godot_api]
impl MarzannaBridge {
    #[func]
    pub fn get_app_version(&self) -> GString {
        GString::from(APP_VERSION)
    }

    #[func]
    pub fn check_for_updates_json(&mut self) -> GString {
        self.request_json(&DaemonRequest::CheckForUpdates)
    }

    #[func]
    pub fn apply_update(&mut self, download_url: GString, asset_name: GString) -> VarDictionary {
        self.send_action(DaemonRequest::ApplyUpdate {
            download_url: download_url.to_string(),
            asset_name: asset_name.to_string(),
        })
    }

    #[func]
    pub fn connect_daemon(&mut self) -> bool {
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

    #[func]
    pub fn disconnect_daemon(&mut self) {
        self.reader = None;
        self.writer = None;
    }

    #[func]
    pub fn is_daemon_connected(&self) -> bool {
        self.writer.is_some() && self.reader.is_some()
    }

    /// Spawns `marzanna-daemon` if the Named Pipe is not currently reachable.
    #[func]
    pub fn summon_daemon_if_needed(&mut self) -> bool {
        if self.connect_daemon() {
            return true;
        }

        if let Some(daemon_exe) = locate_sibling_exe("marzanna-daemon.exe")
            && Command::new(daemon_exe)
                .creation_flags(0x0800_0008) // CREATE_NO_WINDOW | DETACHED_PROCESS
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok()
        {
            for _ in 0..12 {
                std::thread::sleep(std::time::Duration::from_millis(125));
                if self.connect_daemon() {
                    return true;
                }
            }
        }
        false
    }

    #[func]
    pub fn summon_quick_peek(&self) -> bool {
        if let Some(peek_exe) = locate_sibling_exe("marzanna-peek.exe") {
            return Command::new(peek_exe).spawn().is_ok();
        }
        false
    }

    #[func]
    pub fn fetch_snapshot_json(&mut self) -> GString {
        self.request_json(&DaemonRequest::GetSnapshot)
    }

    #[func]
    pub fn fetch_history_json(&mut self, max_samples: i32) -> GString {
        let clamped = max_samples.max(1) as usize;
        self.request_json(&DaemonRequest::GetHistory {
            max_samples: clamped,
        })
    }

    #[func]
    pub fn fetch_services_and_net_json(&mut self) -> GString {
        self.request_json(&DaemonRequest::GetServicesAndNet)
    }

    #[func]
    pub fn fetch_process_details_json(&mut self, pid: i32) -> GString {
        self.request_json(&DaemonRequest::GetProcessDetails {
            pid: pid.max(0) as u32,
        })
    }

    #[func]
    pub fn fetch_rules_json(&mut self) -> GString {
        self.request_json(&DaemonRequest::GetRules)
    }

    /// Fetches per-process Windows executable icons and returns `{ exe_path: ImageTexture }`.
    #[func]
    pub fn fetch_process_icons(&mut self, paths: PackedStringArray) -> VarDictionary {
        let mut out = VarDictionary::new();
        let mut missing = Vec::new();
        let mut seen = HashSet::new();

        for i in 0..paths.len() {
            let p = paths[i].to_string();
            if p.is_empty() || !seen.insert(p.clone()) {
                continue;
            }
            if let Some(cached) = self.icon_cache.get(&p) {
                if let Some(tex) = cached {
                    out.set(&GString::from(&p), tex);
                }
            } else {
                missing.push(p);
            }
        }

        if !missing.is_empty()
            && let Ok(DaemonResponse::ProcessIcons(entries)) = self.send_request(
                &DaemonRequest::GetProcessIcons {
                    paths: missing.clone(),
                },
            )
        {
            let mut returned = HashSet::new();
            for entry in entries {
                returned.insert(entry.path.clone());
                if let Some(rgba) = decode_base64(&entry.rgba_base64)
                    && entry.width > 0
                    && entry.height > 0
                {
                    let packed = PackedByteArray::from(rgba.as_slice());
                    if let Some(img) = Image::create_from_data(
                        entry.width as i32,
                        entry.height as i32,
                        false,
                        Format::RGBA8,
                        &packed,
                    ) && let Some(tex) = ImageTexture::create_from_image(&img)
                    {
                        out.set(&GString::from(&entry.path), &tex);
                        self.icon_cache.insert(entry.path, Some(tex));
                        continue;
                    }
                }
                self.icon_cache.insert(entry.path, None);
            }
            for p in missing {
                if !returned.contains(&p) {
                    self.icon_cache.insert(p, None);
                }
            }
        }

        out
    }

    #[func]
    pub fn kill_process(&mut self, pid: i32) -> VarDictionary {
        self.send_action(DaemonRequest::KillProcess {
            pid: pid.max(0) as u32,
        })
    }

    #[func]
    pub fn kill_process_tree(&mut self, pid: i32) -> VarDictionary {
        self.send_action(DaemonRequest::KillProcessTree {
            pid: pid.max(0) as u32,
        })
    }

    #[func]
    pub fn suspend_process(&mut self, pid: i32) -> VarDictionary {
        self.send_action(DaemonRequest::SuspendProcess {
            pid: pid.max(0) as u32,
        })
    }

    #[func]
    pub fn resume_process(&mut self, pid: i32) -> VarDictionary {
        self.send_action(DaemonRequest::ResumeProcess {
            pid: pid.max(0) as u32,
        })
    }

    #[func]
    pub fn set_os_process_priority(&mut self, pid: i32, priority_name: GString) -> VarDictionary {
        let priority = match priority_name.to_string().to_lowercase().as_str() {
            "idle" => ProcessPriority::Idle,
            "below_normal" | "belownormal" => ProcessPriority::BelowNormal,
            "above_normal" | "abovenormal" => ProcessPriority::AboveNormal,
            "high" => ProcessPriority::High,
            "realtime" => ProcessPriority::Realtime,
            _ => ProcessPriority::Normal,
        };
        self.send_action(DaemonRequest::SetProcessPriority {
            pid: pid.max(0) as u32,
            priority,
        })
    }

    #[func]
    pub fn set_process_affinity(&mut self, pid: i32, mask: i64) -> VarDictionary {
        self.send_action(DaemonRequest::SetProcessAffinity {
            pid: pid.max(0) as u32,
            mask: mask.max(0) as u64,
        })
    }

    #[func]
    pub fn trim_working_sets(&mut self) -> VarDictionary {
        self.send_action(DaemonRequest::TrimWorkingSets)
    }

    #[func]
    pub fn thaw_all_frozen(&mut self) -> VarDictionary {
        self.send_action(DaemonRequest::ThawAllFrozen)
    }

    #[func]
    pub fn control_service(&mut self, name: GString, start: bool) -> VarDictionary {
        self.send_action(DaemonRequest::ControlService {
            name: name.to_string(),
            start,
        })
    }

    #[func]
    pub fn upsert_rule_json(&mut self, rule_json: GString) -> VarDictionary {
        match serde_json::from_str::<AutomationRule>(&rule_json.to_string()) {
            Ok(rule) => self.send_action(DaemonRequest::UpsertRule(rule)),
            Err(e) => {
                let mut dict = VarDictionary::new();
                dict.set("ok", false);
                dict.set("message", &GString::from(&format!("Invalid rule JSON: {e}")));
                dict
            }
        }
    }

    #[func]
    pub fn delete_rule(&mut self, id: GString) -> VarDictionary {
        self.send_action(DaemonRequest::DeleteRule { id: id.to_string() })
    }

    fn request_json(&mut self, req: &DaemonRequest) -> GString {
        match self.send_request(req) {
            Ok(resp) => match serde_json::to_string(&resp) {
                Ok(s) => GString::from(&s),
                Err(_) => GString::new(),
            },
            Err(_) => GString::new(),
        }
    }

    fn send_action(&mut self, req: DaemonRequest) -> VarDictionary {
        let mut dict = VarDictionary::new();
        match self.send_request(&req) {
            Ok(DaemonResponse::ActionResult { ok, message }) => {
                dict.set("ok", ok);
                dict.set("message", &GString::from(&message));
            }
            Ok(DaemonResponse::Error { message }) => {
                dict.set("ok", false);
                dict.set("message", &GString::from(&message));
            }
            Ok(_) => {
                dict.set("ok", false);
                dict.set("message", &GString::from("Unexpected daemon response"));
            }
            Err(e) => {
                dict.set("ok", false);
                dict.set("message", &GString::from(&e));
            }
        }
        dict
    }

    fn send_request(&mut self, req: &DaemonRequest) -> Result<DaemonResponse, String> {
        if !self.connect_daemon() {
            return Err("Daemon not connected".to_string());
        }

        let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
        line.push('\n');

        let writer = self.writer.as_mut().ok_or("Missing pipe writer")?;
        if let Err(e) = writer.write_all(line.as_bytes()).and_then(|_| writer.flush()) {
            self.disconnect_daemon();
            return Err(format!("Pipe write failed: {e}"));
        }

        let mut resp_line = String::new();
        let reader = self.reader.as_mut().ok_or("Missing pipe reader")?;
        match reader.read_line(&mut resp_line) {
            Ok(0) => {
                self.disconnect_daemon();
                Err("Daemon closed pipe".to_string())
            }
            Ok(_) => serde_json::from_str::<DaemonResponse>(&resp_line)
                .map_err(|e| format!("Invalid daemon JSON: {e}")),
            Err(e) => {
                self.disconnect_daemon();
                Err(format!("Pipe read failed: {e}"))
            }
        }
    }
}

fn locate_sibling_exe(exe_name: &str) -> Option<PathBuf> {
    if let Ok(cwd) = std::env::current_dir() {
        for rel in [
            format!("target/debug/{exe_name}"),
            format!("target/release/{exe_name}"),
            format!("../target/debug/{exe_name}"),
            format!("../target/release/{exe_name}"),
        ] {
            let p = cwd.join(rel);
            if p.exists() {
                return Some(p);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().take(5) {
            for rel in [
                exe_name.to_string(),
                format!("target/debug/{exe_name}"),
                format!("target/release/{exe_name}"),
            ] {
                let p = anc.join(rel);
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    None
}
