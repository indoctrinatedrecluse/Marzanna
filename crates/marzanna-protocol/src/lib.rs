use serde::{Deserialize, Serialize};

/// Windows Named Pipe endpoint exposed by `marzanna-daemon`.
pub const PIPE_NAME: &str = r"\\.\pipe\marzanna";

/// Current Marzanna suite version (sourced from workspace Cargo.toml).
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// GitHub repository slug for the Herald of Renewal auto-updater.
pub const GITHUB_REPO: &str = "indoctrinatedrecluse/Marzanna";

/// Default ring-buffer capacity in samples (1 sample/sec => 30 minutes).
pub const DEFAULT_HISTORY_CAPACITY: usize = 1800;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProcessPriority {
    Idle,
    BelowNormal,
    Normal,
    AboveNormal,
    High,
    Realtime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum DaemonRequest {
    Ping,
    GetSnapshot,
    GetHistory { max_samples: usize },
    GetServicesAndNet,
    GetProcessDetails { pid: u32 },
    GetProcessIcons { paths: Vec<String> },
    KillProcess { pid: u32 },
    KillProcessTree { pid: u32 },
    SuspendProcess { pid: u32 },
    ResumeProcess { pid: u32 },
    SetProcessPriority { pid: u32, priority: ProcessPriority },
    SetProcessAffinity { pid: u32, mask: u64 },
    TrimWorkingSets,
    ThawAllFrozen,
    ControlService { name: String, start: bool },
    GetRules,
    UpsertRule(AutomationRule),
    DeleteRule { id: String },
    CheckForUpdates,
    ApplyUpdate { download_url: String, asset_name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum DaemonResponse {
    Pong {
        version: String,
        uptime_secs: u64,
    },
    Snapshot(TelemetrySnapshot),
    History(Vec<PerfSample>),
    ServicesAndNet(ServicesAndNetSnapshot),
    ProcessDetails(ProcessDetails),
    ProcessIcons(Vec<ProcessIconEntry>),
    Rules(Vec<AutomationRule>),
    UpdateCheck(UpdateInfo),
    ActionResult {
        ok: bool,
        message: String,
    },
    Error {
        message: String,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub download_url: String,
    pub asset_name: String,
    pub release_notes: String,
    pub published_at: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub timestamp_ms: u64,
    pub system_info: SystemInfoSummary,
    pub perf: PerfSample,
    pub processes: Vec<ProcessEntry>,
    pub disks: Vec<DiskEntry>,
    pub networks: Vec<NetworkEntry>,
    pub recent_rule_events: Vec<RuleEvent>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemInfoSummary {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub os_build: String,
    pub kernel_version: String,
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub cpu_base_mhz: u32,
    pub total_memory_bytes: u64,
    pub uptime_secs: u64,
    pub motherboard_vendor: String,
    pub motherboard_product: String,
    pub bios_version: String,
    pub firmware_type: String,
    pub power_source: String,
    pub thermal_c: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerfSample {
    pub timestamp_ms: u64,
    pub cpu_total_percent: f32,
    pub cpu_per_core: Vec<f32>,
    pub cpu_freq_mhz: u32,
    pub cpu_per_core_mhz: Vec<u32>,
    pub mem_used_bytes: u64,
    pub mem_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub commit_used_bytes: u64,
    pub commit_limit_bytes: u64,
    pub kernel_paged_bytes: u64,
    pub kernel_nonpaged_bytes: u64,
    pub total_handles: u32,
    pub total_threads: u32,
    pub total_processes: u32,
    pub disk_read_bytes_per_sec: u64,
    pub disk_write_bytes_per_sec: u64,
    pub disk_active_percent: f32,
    pub net_rx_bytes_per_sec: u64,
    pub net_tx_bytes_per_sec: u64,
    pub gpus: Vec<GpuSample>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GpuSample {
    pub name: String,
    pub vendor: String,
    pub pci: String,
    pub utilization_percent: Option<f32>,
    pub memory_used_bytes: Option<u64>,
    pub memory_total_bytes: Option<u64>,
    pub shared_used_bytes: Option<u64>,
    pub shared_total_bytes: Option<u64>,
    pub engine_3d_percent: Option<f32>,
    pub engine_copy_percent: Option<f32>,
    pub engine_video_percent: Option<f32>,
    pub temperature_c: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessEntry {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub exe_path: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub virtual_memory_bytes: u64,
    pub private_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub io_read_bytes_per_sec: u64,
    pub io_write_bytes_per_sec: u64,
    pub status: String,
    pub run_time_secs: u64,
    pub thread_count: u32,
    pub handle_count: u32,
    pub priority_label: String,
    pub affinity_mask: u64,
    pub session_id: u32,
    pub elevated: Option<bool>,
    pub arch: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessDetails {
    pub pid: u32,
    pub name: String,
    pub exe_path: String,
    pub command_line: String,
    pub user_name: String,
    pub integrity_level: String,
    pub elevated: bool,
    pub arch: String,
    pub affinity_mask: u64,
    pub system_affinity_mask: u64,
    pub priority_label: String,
    pub handle_count: u32,
    pub gdi_objects: u32,
    pub user_objects: u32,
    pub thread_count: u32,
    pub page_fault_count: u32,
    pub peak_working_set_bytes: u64,
    pub private_bytes: u64,
    pub io_read_ops: u64,
    pub io_write_ops: u64,
    pub io_other_ops: u64,
    pub modules: Vec<ModuleEntry>,
    pub threads: Vec<ThreadEntry>,
    pub handle_breakdown: Vec<HandleTypeCount>,
    pub sockets: Vec<SocketEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModuleEntry {
    pub name: String,
    pub path: String,
    pub base_addr: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadEntry {
    pub tid: u32,
    pub base_priority: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HandleTypeCount {
    pub type_index: u16,
    pub type_name: String,
    pub count: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessIconEntry {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub rgba_base64: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiskEntry {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub drive_type: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub is_removable: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkEntry {
    pub name: String,
    pub description: String,
    pub link_speed_mbps: u64,
    pub oper_status: String,
    pub ipv4: String,
    pub rx_bytes_per_sec: u64,
    pub tx_bytes_per_sec: u64,
    pub total_rx_bytes: u64,
    pub total_tx_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServicesAndNetSnapshot {
    pub services: Vec<ServiceEntry>,
    pub startup_apps: Vec<StartupEntry>,
    pub sockets: Vec<SocketEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServiceEntry {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub start_type: String,
    pub pid: Option<u32>,
    pub binary_path: String,
    pub account: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    pub scope: String,
    pub location: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SocketEntry {
    pub protocol: String,
    pub local_addr: String,
    pub remote_addr: String,
    pub state: String,
    pub pid: u32,
    pub process_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleCondition {
    CpuAbovePercent(f32),
    MemoryAboveMiB(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleAction {
    Alert,
    Freeze,
    Exorcise,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationRule {
    pub id: String,
    pub name: String,
    pub process_pattern: String,
    pub enabled: bool,
    pub condition: RuleCondition,
    pub action: RuleAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleEvent {
    pub timestamp_ms: u64,
    pub rule_name: String,
    pub pid: u32,
    pub process_name: String,
    pub action: RuleAction,
    pub detail: String,
}

const B64_ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_ALPHA[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHA[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64_ALPHA[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64_ALPHA[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let bytes = input.as_bytes();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity((bytes.len() / 4) * 3);
    for chunk in bytes.chunks_exact(4) {
        let v0 = b64_val(chunk[0])?;
        let v1 = b64_val(chunk[1])?;
        let v2 = if chunk[2] == b'=' { 0 } else { b64_val(chunk[2])? };
        let v3 = if chunk[3] == b'=' { 0 } else { b64_val(chunk[3])? };
        let n = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((n >> 16) & 0xFF) as u8);
        if chunk[2] != b'=' {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if chunk[3] != b'=' {
            out.push((n & 0xFF) as u8);
        }
    }
    Some(out)
}

fn b64_val(b: u8) -> Option<u32> {
    match b {
        b'A'..=b'Z' => Some((b - b'A') as u32),
        b'a'..=b'z' => Some((b - b'a' + 26) as u32),
        b'0'..=b'9' => Some((b - b'0' + 52) as u32),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// Parses a semver string like `"v0.2.1"` or `"0.1.0-beta"` into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(c), Some(n)) => n > c,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(is_newer_version("v0.1.0", "0.2.0"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
    }

    #[test]
    fn base64_roundtrip() {
        let data = b"Marzanna-Frost-2026!";
        let enc = encode_base64(data);
        assert_eq!(decode_base64(&enc).as_deref(), Some(&data[..]));
    }
}
