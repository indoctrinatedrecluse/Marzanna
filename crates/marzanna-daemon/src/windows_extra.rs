use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::Path;
use std::sync::RwLock;
use std::time::Instant;

use marzanna_protocol::{
    DiskEntry, HandleTypeCount, ModuleEntry, NetworkEntry, ProcessDetails, ProcessIconEntry,
    ProcessPriority, ServiceEntry, ServicesAndNetSnapshot, SocketEntry, StartupEntry, ThreadEntry,
    encode_base64,
};
use windows::Win32::Foundation::{CloseHandle, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, HANDLE, MAX_PATH};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW,
};
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST,
    GetAdaptersAddresses, GetExtendedTcpTable, GetExtendedUdpTable, GetIfTable2,
    IP_ADAPTER_ADDRESSES_LH, MIB_IF_ROW2, MIB_IF_TABLE2, MIB_TCP6TABLE_OWNER_PID,
    MIB_TCPTABLE_OWNER_PID, MIB_UDP6TABLE_OWNER_PID, MIB_UDPTABLE_OWNER_PID,
    TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6, SOCKADDR_IN};
use windows::Win32::Security::{
    GetTokenInformation, LookupAccountSidW, SID_NAME_USE, TOKEN_ELEVATION, TOKEN_MANDATORY_LABEL,
    TOKEN_QUERY, TOKEN_USER, TokenElevation, TokenIntegrityLevel, TokenUser,
};
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDriveStringsW, GetVolumeInformationW,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE,
    TH32CS_SNAPMODULE32, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_VALUE_TYPE, RegCloseKey,
    RegEnumValueW, RegOpenKeyExW,
};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW,
    OpenSCManagerW, OpenServiceW, QUERY_SERVICE_CONFIGW, QueryServiceConfigW,
    SC_ENUM_PROCESS_INFO, SC_MANAGER_ENUMERATE_SERVICE, SERVICE_AUTO_START, SERVICE_BOOT_START,
    SERVICE_CONTROL_STOP, SERVICE_DEMAND_START, SERVICE_DISABLED, SERVICE_QUERY_CONFIG,
    SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START, SERVICE_START_PENDING, SERVICE_STATE_ALL,
    SERVICE_STOP, SERVICE_STOP_PENDING, SERVICE_STOPPED, SERVICE_STATUS, SERVICE_SYSTEM_START,
    SERVICE_WIN32, StartServiceW,
};
use windows::Win32::System::Threading::{
    ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, GR_GDIOBJECTS, GR_USEROBJECTS,
    GetGuiResources, GetPriorityClass, GetProcessAffinityMask, HIGH_PRIORITY_CLASS,
    IDLE_PRIORITY_CLASS, IsWow64Process2, NORMAL_PRIORITY_CLASS, OpenProcess, OpenProcessToken,
    PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION,
    PROCESS_SET_QUOTA, PROCESS_TERMINATE, REALTIME_PRIORITY_CLASS, SetPriorityClass,
    SetProcessAffinityMask, TerminateProcess,
};
use windows::Win32::UI::Shell::{SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW, SHFILEINFOW};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use crate::nt_sys;

pub struct ProcessQuickMeta {
    pub exe_path: String,
    pub priority_label: String,
    pub affinity_mask: u64,
    pub elevated: Option<bool>,
    pub arch: String,
}

pub struct NetSampler {
    prev_octets: HashMap<u64, (u64, u64)>,
    last_tick: Instant,
}

impl NetSampler {
    pub fn new() -> Self {
        Self {
            prev_octets: HashMap::new(),
            last_tick: Instant::now(),
        }
    }

    pub fn collect(&mut self) -> (Vec<NetworkEntry>, u64, u64) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f64().max(0.1);
        self.last_tick = now;

        let ipv4_map = collect_adapter_ipv4_map();
        let mut entries = Vec::new();
        let mut total_rx_bps = 0u64;
        let mut total_tx_bps = 0u64;

        unsafe {
            let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
            if GetIfTable2(&mut table_ptr).is_err() || table_ptr.is_null() {
                return (entries, 0, 0);
            }

            let table = &*table_ptr;
            let rows = std::slice::from_raw_parts(table.Table.as_ptr(), table.NumEntries as usize);

            for row in rows {
                if !is_relevant_interface(row) {
                    continue;
                }

                let luid_val = row.InterfaceLuid.Value;
                let alias = utf16_fixed_to_string(&row.Alias);
                let desc = utf16_fixed_to_string(&row.Description);
                let in_oct = row.InOctets;
                let out_oct = row.OutOctets;

                let (rx_bps, tx_bps) = if let Some(&(prev_in, prev_out)) = self.prev_octets.get(&luid_val) {
                    let drx = in_oct.saturating_sub(prev_in) as f64 / dt;
                    let dtx = out_oct.saturating_sub(prev_out) as f64 / dt;
                    (drx.round() as u64, dtx.round() as u64)
                } else {
                    (0, 0)
                };
                self.prev_octets.insert(luid_val, (in_oct, out_oct));

                total_rx_bps = total_rx_bps.saturating_add(rx_bps);
                total_tx_bps = total_tx_bps.saturating_add(tx_bps);

                let oper_status = if row.OperStatus == IfOperStatusUp {
                    "Up"
                } else {
                    "Down"
                }
                .to_string();

                entries.push(NetworkEntry {
                    name: if alias.is_empty() { desc.clone() } else { alias },
                    description: desc,
                    link_speed_mbps: row.TransmitLinkSpeed / 1_000_000,
                    oper_status,
                    ipv4: ipv4_map.get(&row.InterfaceIndex).cloned().unwrap_or_default(),
                    rx_bytes_per_sec: rx_bps,
                    tx_bytes_per_sec: tx_bps,
                    total_rx_bytes: in_oct,
                    total_tx_bytes: out_oct,
                });
            }

            FreeMibTable(table_ptr as *const c_void);
        }

        entries.sort_by(|a, b| {
            (b.rx_bytes_per_sec + b.tx_bytes_per_sec)
                .cmp(&(a.rx_bytes_per_sec + a.tx_bytes_per_sec))
                .then_with(|| a.name.cmp(&b.name))
        });

        (entries, total_rx_bps, total_tx_bps)
    }
}

fn is_relevant_interface(row: &MIB_IF_ROW2) -> bool {
    // Skip software loopback (Type 24) and silent tunnel/filter interfaces
    if row.Type == 24 {
        return false;
    }
    let hw = row.InterfaceAndOperStatusFlags._bitfield & 0x01 != 0; // HardwareInterface bit
    hw || row.OperStatus == IfOperStatusUp
}

fn collect_adapter_ipv4_map() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    unsafe {
        let mut size = 16384u32;
        let mut buf = vec![0u8; size as usize];
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        let ret = GetAdaptersAddresses(
            AF_INET.0 as u32,
            flags,
            None,
            Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
            &mut size,
        );
        if ret != 0 {
            if ret == 111 /* ERROR_BUFFER_OVERFLOW */ && size > 0 {
                buf.resize(size as usize, 0);
                if GetAdaptersAddresses(
                    AF_INET.0 as u32,
                    flags,
                    None,
                    Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
                    &mut size,
                ) != 0
                {
                    return map;
                }
            } else {
                return map;
            }
        }

        let mut cur = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !cur.is_null() {
            let adapter = &*cur;
            let idx = adapter.Anonymous1.Anonymous.IfIndex;
            let mut uni = adapter.FirstUnicastAddress;
            while !uni.is_null() {
                let u = &*uni;
                if !u.Address.lpSockaddr.is_null()
                    && (*u.Address.lpSockaddr).sa_family == AF_INET
                {
                    let sin = &*(u.Address.lpSockaddr as *const SOCKADDR_IN);
                    let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.S_un.S_addr));
                    map.insert(idx, ip.to_string());
                    break;
                }
                uni = u.Next;
            }
            cur = adapter.Next;
        }
    }
    map
}

pub fn collect_disks_win32() -> Vec<DiskEntry> {
    let mut disks = Vec::new();
    unsafe {
        let mut buf = [0u16; 512];
        let len = GetLogicalDriveStringsW(Some(&mut buf));
        if len == 0 {
            return disks;
        }
        let slice = &buf[..(len as usize).min(buf.len())];
        for drive_u16 in slice.split(|&c| c == 0) {
            if drive_u16.is_empty() {
                continue;
            }
            let mut drive_null: Vec<u16> = drive_u16.to_vec();
            drive_null.push(0);
            let root = PCWSTR(drive_null.as_ptr());
            let dtype = GetDriveTypeW(root);
            // Skip unmounted/no-root/CDROM if empty, keep Fixed (3), Removable (2), Network (4), RamDisk (6)
            let drive_type_str = match dtype {
                2 => "Removable",
                3 => "Fixed Drive",
                4 => "Network Drive",
                5 => "Optical",
                6 => "RAM Disk",
                _ => continue,
            };

            let mut free_avail = 0u64;
            let mut total = 0u64;
            let mut total_free = 0u64;
            if GetDiskFreeSpaceExW(
                root,
                Some(&mut free_avail),
                Some(&mut total),
                Some(&mut total_free),
            )
            .is_err()
                || total == 0
            {
                continue;
            }

            let mut vol_name = [0u16; MAX_PATH as usize];
            let mut fs_name = [0u16; 64];
            let _ = GetVolumeInformationW(
                root,
                Some(&mut vol_name),
                None,
                None,
                None,
                Some(&mut fs_name),
            );

            let mount = String::from_utf16_lossy(drive_u16);
            let label = utf16_fixed_to_string(&vol_name);
            let fs = utf16_fixed_to_string(&fs_name);

            disks.push(DiskEntry {
                name: if label.is_empty() {
                    mount.clone()
                } else {
                    label
                },
                mount_point: mount,
                file_system: fs,
                drive_type: drive_type_str.to_string(),
                total_bytes: total,
                available_bytes: free_avail,
                is_removable: dtype == 2,
            });
        }
    }
    disks
}

pub fn query_process_quick_meta(pid: u32) -> ProcessQuickMeta {
    if pid <= 4 {
        return ProcessQuickMeta {
            exe_path: String::new(),
            priority_label: "System".to_string(),
            affinity_mask: 0,
            elevated: Some(true),
            arch: "x64".to_string(),
        };
    }

    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return ProcessQuickMeta {
                exe_path: String::new(),
                priority_label: "Protected".to_string(),
                affinity_mask: 0,
                elevated: None,
                arch: "?".to_string(),
            };
        };

        let exe_path = query_exe_from_handle(handle);
        let priority_label = priority_class_label(GetPriorityClass(handle)).to_string();

        let mut proc_mask: usize = 0;
        let mut sys_mask: usize = 0;
        let _ = GetProcessAffinityMask(handle, &mut proc_mask, &mut sys_mask);

        let arch = detect_process_arch(handle);
        let elevated = detect_token_elevation(handle).map(|(e, _)| e);

        let _ = CloseHandle(handle);

        ProcessQuickMeta {
            exe_path,
            priority_label,
            affinity_mask: proc_mask as u64,
            elevated,
            arch,
        }
    }
}

pub fn kill_process_win32(pid: u32) -> Result<String, String> {
    if pid <= 4 {
        return Err("Refusing to exorcise critical Windows kernel process".to_string());
    }
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, false, pid)
            .map_err(|e| format!("OpenProcess failed for PID {pid} (elevation may be required): {e}"))?;
        let res = TerminateProcess(handle, 1);
        let _ = CloseHandle(handle);
        res.map_err(|e| format!("TerminateProcess failed for PID {pid}: {e}"))?;
        Ok(format!("Exorcised PID {pid}"))
    }
}

pub fn kill_process_tree(pid: u32) -> Result<String, String> {
    if pid <= 4 {
        return Err("Refusing to exorcise critical Windows kernel process".to_string());
    }
    let procs = nt_sys::query_all_processes_nt();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for p in &procs {
        if let Some(ppid) = p.parent_pid {
            children.entry(ppid).or_default().push(p.pid);
        }
    }

    let mut order = Vec::new();
    let mut stack = vec![pid];
    let mut seen = HashSet::new();
    while let Some(cur) = stack.pop() {
        if !seen.insert(cur) {
            continue;
        }
        order.push(cur);
        if let Some(kids) = children.get(&cur) {
            for &k in kids {
                stack.push(k);
            }
        }
    }

    // Terminate children first, root last
    let mut killed = 0usize;
    for &target in order.iter().rev() {
        if kill_process_win32(target).is_ok() {
            killed += 1;
        }
    }
    if killed > 0 {
        Ok(format!("Exorcised bloodline of PID {pid} ({killed} processes banished)"))
    } else {
        Err(format!("Failed to exorcise process tree for PID {pid}"))
    }
}

pub fn set_process_priority(pid: u32, priority: ProcessPriority) -> Result<String, String> {
    let class = match priority {
        ProcessPriority::Idle => IDLE_PRIORITY_CLASS,
        ProcessPriority::BelowNormal => BELOW_NORMAL_PRIORITY_CLASS,
        ProcessPriority::Normal => NORMAL_PRIORITY_CLASS,
        ProcessPriority::AboveNormal => ABOVE_NORMAL_PRIORITY_CLASS,
        ProcessPriority::High => HIGH_PRIORITY_CLASS,
        ProcessPriority::Realtime => REALTIME_PRIORITY_CLASS,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, false, pid)
            .map_err(|e| format!("OpenProcess failed for PID {pid}: {e}"))?;
        let res = SetPriorityClass(handle, class);
        let _ = CloseHandle(handle);
        res.map_err(|e| format!("SetPriorityClass failed for PID {pid}: {e}"))?;
        Ok(format!("Set PID {pid} priority to {priority:?}"))
    }
}

pub fn set_process_affinity(pid: u32, mask: u64) -> Result<String, String> {
    if mask == 0 {
        return Err("Affinity mask cannot be zero (at least one core must remain bound)".to_string());
    }
    unsafe {
        let handle = OpenProcess(
            PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        )
        .map_err(|e| format!("OpenProcess failed for PID {pid}: {e}"))?;

        let mut cur_mask = 0usize;
        let mut sys_mask = 0usize;
        let _ = GetProcessAffinityMask(handle, &mut cur_mask, &mut sys_mask);
        let clamped_mask = (mask as usize) & (if sys_mask != 0 { sys_mask } else { usize::MAX });
        if clamped_mask == 0 {
            let _ = CloseHandle(handle);
            return Err("Requested cores are outside system affinity mask".to_string());
        }

        let res = SetProcessAffinityMask(handle, clamped_mask);
        let _ = CloseHandle(handle);
        res.map_err(|e| format!("SetProcessAffinityMask failed for PID {pid}: {e}"))?;
        Ok(format!("Bound PID {pid} to CPU affinity mask 0x{clamped_mask:X}"))
    }
}

pub fn trim_all_working_sets() -> Result<String, String> {
    let my_pid = std::process::id();
    let before_procs = nt_sys::query_all_processes_nt();
    let before_ws: u64 = before_procs.iter().map(|p| p.working_set_bytes).sum();

    let mut trimmed_count = 0u32;
    for p in &before_procs {
        if p.pid <= 4 || p.pid == my_pid {
            continue;
        }
        unsafe {
            if let Ok(handle) = OpenProcess(
                PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION,
                false,
                p.pid,
            ) {
                if EmptyWorkingSet(handle).is_ok() {
                    trimmed_count += 1;
                }
                let _ = CloseHandle(handle);
            }
        }
    }

    let after_procs = nt_sys::query_all_processes_nt();
    let after_ws: u64 = after_procs.iter().map(|p| p.working_set_bytes).sum();
    let freed_mib = before_ws.saturating_sub(after_ws) as f64 / 1_048_576.0;
    Ok(format!(
        "Rite of Purging trimmed {trimmed_count} spirits ({freed_mib:.1} MiB working set reclaimed)"
    ))
}

pub fn thaw_all_frozen() -> Result<String, String> {
    let procs = nt_sys::query_all_processes_nt();
    let mut thawed = 0u32;
    for p in procs {
        if p.pid > 4 && p.is_suspended && crate::telemetry::resume_process(p.pid).is_ok() {
            thawed += 1;
        }
    }
    Ok(format!("Thawed {thawed} frozen spirits back to the Hearth"))
}

pub fn collect_process_details(
    pid: u32,
    proc_names: &HashMap<u32, String>,
) -> Result<ProcessDetails, String> {
    let nt_procs = nt_sys::query_all_processes_nt();
    let raw = nt_procs
        .into_iter()
        .find(|p| p.pid == pid)
        .ok_or_else(|| format!("Process {pid} no longer exists"))?;

    let mut details = ProcessDetails {
        pid,
        name: raw.name.clone(),
        exe_path: nt_sys::query_process_exe_path(pid),
        command_line: nt_sys::query_process_command_line(pid),
        handle_count: raw.handle_count,
        thread_count: raw.thread_count,
        page_fault_count: raw.page_fault_count,
        peak_working_set_bytes: raw.peak_working_set_bytes,
        private_bytes: raw.private_bytes,
        io_read_ops: raw.read_ops,
        io_write_ops: raw.write_ops,
        io_other_ops: raw.other_ops,
        ..Default::default()
    };

    unsafe {
        if let Ok(handle) = OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        )
        .or_else(|_| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid))
        {
            if details.exe_path.is_empty() {
                details.exe_path = query_exe_from_handle(handle);
            }
            details.priority_label = priority_class_label(GetPriorityClass(handle)).to_string();
            let mut proc_mask = 0usize;
            let mut sys_mask = 0usize;
            if GetProcessAffinityMask(handle, &mut proc_mask, &mut sys_mask).is_ok() {
                details.affinity_mask = proc_mask as u64;
                details.system_affinity_mask = sys_mask as u64;
            }
            details.arch = detect_process_arch(handle);
            details.gdi_objects = GetGuiResources(handle, GR_GDIOBJECTS);
            details.user_objects = GetGuiResources(handle, GR_USEROBJECTS);

            if let Some((elev, integrity)) = detect_token_elevation(handle) {
                details.elevated = elev;
                details.integrity_level = integrity;
            }
            details.user_name = query_token_user(handle);
            let _ = CloseHandle(handle);
        } else {
            details.priority_label = "Protected".to_string();
            details.integrity_level = "System / Protected".to_string();
            details.arch = "?".to_string();
        }
    }

    if details.command_line.is_empty() && !details.exe_path.is_empty() {
        details.command_line = details.exe_path.clone();
    }

    details.modules = collect_process_modules(pid);
    details.threads = collect_process_threads(pid);
    details.handle_breakdown = nt_sys::query_process_handle_breakdown(pid)
        .into_iter()
        .map(|(type_index, type_name, count)| HandleTypeCount {
            type_index,
            type_name,
            count,
        })
        .collect();

    let mut all_sockets = list_open_sockets(proc_names);
    all_sockets.retain(|s| s.pid == pid);
    details.sockets = all_sockets;

    Ok(details)
}

fn collect_process_modules(pid: u32) -> Vec<ModuleEntry> {
    let mut modules = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) else {
            return modules;
        };
        let mut entry = MODULEENTRY32W {
            dwSize: size_of::<MODULEENTRY32W>() as u32,
            ..Default::default()
        };
        if Module32FirstW(snap, &mut entry).is_ok() {
            loop {
                modules.push(ModuleEntry {
                    name: utf16_fixed_to_string(&entry.szModule),
                    path: utf16_fixed_to_string(&entry.szExePath),
                    base_addr: format!("0x{:016X}", entry.modBaseAddr as usize),
                    size_bytes: entry.modBaseSize as u64,
                });
                if modules.len() >= 300 || Module32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    modules
}

fn collect_process_threads(pid: u32) -> Vec<ThreadEntry> {
    let mut threads = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else {
            return threads;
        };
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        if Thread32First(snap, &mut entry).is_ok() {
            loop {
                if entry.th32OwnerProcessID == pid {
                    threads.push(ThreadEntry {
                        tid: entry.th32ThreadID,
                        base_priority: entry.tpBasePri,
                    });
                    if threads.len() >= 256 {
                        break;
                    }
                }
                if Thread32Next(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    threads
}

pub struct IconCache {
    cache: RwLock<HashMap<String, Option<ProcessIconEntry>>>,
}

impl IconCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_icons(&self, paths: &[String]) -> Vec<ProcessIconEntry> {
        let mut out = Vec::new();
        for path in paths.iter().take(120) {
            if path.is_empty() {
                continue;
            }
            if let Some(cached) = self.cache.read().expect("icon cache lock").get(path).cloned() {
                if let Some(entry) = cached {
                    out.push(entry);
                }
                continue;
            }
            let extracted = extract_exe_icon(path);
            if let Some(ref entry) = extracted {
                out.push(entry.clone());
            }
            self.cache
                .write()
                .expect("icon cache lock")
                .insert(path.clone(), extracted);
        }
        out
    }
}

fn extract_exe_icon(path: &str) -> Option<ProcessIconEntry> {
    if !Path::new(path).exists() {
        return None;
    }
    unsafe {
        let hpath = HSTRING::from(path);
        let mut shfi = SHFILEINFOW::default();
        let res = SHGetFileInfoW(
            &hpath,
            Default::default(),
            Some(&mut shfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res == 0 || shfi.hIcon.is_invalid() {
            return None;
        }

        let mut icon_info = ICONINFO::default();
        if GetIconInfo(shfi.hIcon, &mut icon_info).is_err() {
            let _ = DestroyIcon(shfi.hIcon);
            return None;
        }

        let target_bmp = if !icon_info.hbmColor.is_invalid() {
            icon_info.hbmColor
        } else {
            icon_info.hbmMask
        };

        let mut bmp: BITMAP = zeroed();
        let got_obj = GetObjectW(
            target_bmp.into(),
            size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut BITMAP as *mut c_void),
        );

        let mut result = None;
        if got_obj > 0 && bmp.bmWidth > 0 && bmp.bmHeight > 0 {
            let w = bmp.bmWidth as u32;
            let h = bmp.bmHeight as u32;
            if w <= 128 && h <= 128 {
                let hdc = CreateCompatibleDC(None);
                let mut bi = BITMAPINFO::default();
                bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                bi.bmiHeader.biWidth = w as i32;
                bi.bmiHeader.biHeight = -(h as i32); // top-down DIB
                bi.bmiHeader.biPlanes = 1;
                bi.bmiHeader.biBitCount = 32;
                bi.bmiHeader.biCompression = BI_RGB.0;

                let mut pixels = vec![0u8; (w * h * 4) as usize];
                let lines = GetDIBits(
                    hdc,
                    target_bmp,
                    0,
                    h,
                    Some(pixels.as_mut_ptr() as *mut c_void),
                    &mut bi,
                    DIB_RGB_COLORS,
                );
                let _ = DeleteDC(hdc);

                if lines > 0 {
                    // Convert BGRA -> RGBA and check if alpha channel is all zero (legacy 24-bit icon)
                    let mut any_alpha = false;
                    for px in pixels.chunks_exact_mut(4) {
                        px.swap(0, 2);
                        if px[3] != 0 {
                            any_alpha = true;
                        }
                    }
                    if !any_alpha {
                        for px in pixels.chunks_exact_mut(4) {
                            if px[0] != 0 || px[1] != 0 || px[2] != 0 {
                                px[3] = 255;
                            }
                        }
                    }
                    result = Some(ProcessIconEntry {
                        path: path.to_string(),
                        width: w,
                        height: h,
                        rgba_base64: encode_base64(&pixels),
                    });
                }
            }
        }

        if !icon_info.hbmColor.is_invalid() {
            let _ = DeleteObject(icon_info.hbmColor.into());
        }
        if !icon_info.hbmMask.is_invalid() {
            let _ = DeleteObject(icon_info.hbmMask.into());
        }
        let _ = DestroyIcon(shfi.hIcon);
        result
    }
}

pub fn collect_services_and_net(proc_names: &HashMap<u32, String>) -> ServicesAndNetSnapshot {
    ServicesAndNetSnapshot {
        services: list_services(),
        startup_apps: list_startup_entries(),
        sockets: list_open_sockets(proc_names),
    }
}

pub fn control_service(name: &str, start: bool) -> Result<String, String> {
    unsafe {
        let scm = OpenSCManagerW(None, None, SC_MANAGER_ENUMERATE_SERVICE)
            .map_err(|e| format!("OpenSCManagerW failed: {e}"))?;
        let access = if start {
            SERVICE_START | SERVICE_QUERY_STATUS
        } else {
            SERVICE_STOP | SERVICE_QUERY_STATUS
        };
        let svc_name = HSTRING::from(name);
        let svc = match OpenServiceW(scm, &svc_name, access) {
            Ok(h) => h,
            Err(e) => {
                let _ = CloseServiceHandle(scm);
                return Err(format!(
                    "OpenServiceW failed for '{name}' (admin rights may be required): {e}"
                ));
            }
        };

        let result = if start {
            StartServiceW(svc, None)
                .map(|()| format!("Started service '{name}'"))
                .map_err(|e| format!("StartServiceW failed for '{name}': {e}"))
        } else {
            let mut status = SERVICE_STATUS::default();
            ControlService(svc, SERVICE_CONTROL_STOP, &mut status)
                .map(|()| format!("Stop requested for service '{name}'"))
                .map_err(|e| format!("ControlService(STOP) failed for '{name}': {e}"))
        };

        let _ = CloseServiceHandle(svc);
        let _ = CloseServiceHandle(scm);
        result
    }
}

fn list_services() -> Vec<ServiceEntry> {
    let mut entries = Vec::new();
    unsafe {
        let Ok(scm) = OpenSCManagerW(None, None, SC_MANAGER_ENUMERATE_SERVICE) else {
            return entries;
        };

        let mut bytes_needed = 0u32;
        let mut count = 0u32;
        let mut resume_handle = 0u32;

        let _ = EnumServicesStatusExW(
            scm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            None,
            &mut bytes_needed,
            &mut count,
            Some(&mut resume_handle),
            None,
        );

        if bytes_needed == 0 {
            let _ = CloseServiceHandle(scm);
            return entries;
        }

        let mut buf = vec![0u8; bytes_needed as usize];
        let res = EnumServicesStatusExW(
            scm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            Some(buf.as_mut_slice()),
            &mut bytes_needed,
            &mut count,
            Some(&mut resume_handle),
            None,
        );

        if res.is_ok() {
            let slice = std::slice::from_raw_parts(
                buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW,
                count as usize,
            );
            for item in slice {
                let name = pwstr_to_string(item.lpServiceName);
                let display_name = pwstr_to_string(item.lpDisplayName);
                let state = match item.ServiceStatusProcess.dwCurrentState {
                    SERVICE_RUNNING => "Running",
                    SERVICE_STOPPED => "Stopped",
                    SERVICE_START_PENDING => "Starting",
                    SERVICE_STOP_PENDING => "Stopping",
                    _ => "Other",
                }
                .to_string();
                let pid = if item.ServiceStatusProcess.dwProcessId > 0 {
                    Some(item.ServiceStatusProcess.dwProcessId)
                } else {
                    None
                };

                let (start_type, binary_path, account) = query_service_config(scm, &name);

                entries.push(ServiceEntry {
                    name,
                    display_name,
                    state,
                    start_type,
                    pid,
                    binary_path,
                    account,
                });
            }
        }
        let _ = CloseServiceHandle(scm);
    }

    entries.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    entries
}

unsafe fn query_service_config(
    scm: windows::Win32::System::Services::SC_HANDLE,
    name: &str,
) -> (String, String, String) {
    let svc_name = HSTRING::from(name);
    let Ok(svc) = (unsafe { OpenServiceW(scm, &svc_name, SERVICE_QUERY_CONFIG) }) else {
        return ("Unknown".to_string(), String::new(), String::new());
    };

    let mut needed = 0u32;
    let _ = unsafe { QueryServiceConfigW(svc, None, 0, &mut needed) };
    let mut out = ("Unknown".to_string(), String::new(), String::new());

    if needed > 0 && needed < 32768 {
        let mut buf = vec![0u8; needed as usize];
        if unsafe {
            QueryServiceConfigW(
                svc,
                Some(buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW),
                needed,
                &mut needed,
            )
        }
        .is_ok()
        {
            let cfg = unsafe { &*(buf.as_ptr() as *const QUERY_SERVICE_CONFIGW) };
            let st = match cfg.dwStartType {
                SERVICE_BOOT_START => "Boot",
                SERVICE_SYSTEM_START => "System",
                SERVICE_AUTO_START => "Automatic",
                SERVICE_DEMAND_START => "Manual",
                SERVICE_DISABLED => "Disabled",
                _ => "Other",
            }
            .to_string();
            let bin = unsafe { pwstr_to_string(cfg.lpBinaryPathName) };
            let acc = unsafe { pwstr_to_string(cfg.lpServiceStartName) };
            out = (st, bin, acc);
        }
    }
    let _ = unsafe { CloseServiceHandle(svc) };
    out
}

fn list_startup_entries() -> Vec<StartupEntry> {
    let mut out = Vec::new();
    let run_key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let run_once_key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce");
    let wow_run_key = w!("Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run");

    read_run_key(HKEY_CURRENT_USER, run_key, "Current User", "HKCU\\Run", &mut out);
    read_run_key(HKEY_LOCAL_MACHINE, run_key, "Local Machine", "HKLM\\Run", &mut out);
    read_run_key(HKEY_CURRENT_USER, run_once_key, "Current User", "HKCU\\RunOnce", &mut out);
    read_run_key(HKEY_LOCAL_MACHINE, run_once_key, "Local Machine", "HKLM\\RunOnce", &mut out);
    read_run_key(HKEY_LOCAL_MACHINE, wow_run_key, "Local Machine (x86)", "HKLM\\WOW6432\\Run", &mut out);

    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = Path::new(&appdata).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup");
        scan_startup_folder(&dir, "Current User", "User Startup Folder", &mut out);
    }
    if let Ok(progdata) = std::env::var("ProgramData") {
        let dir = Path::new(&progdata).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup");
        scan_startup_folder(&dir, "All Users", "Common Startup Folder", &mut out);
    }

    out
}

fn scan_startup_folder(dir: &Path, scope: &str, location: &str, out: &mut Vec<StartupEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        out.push(StartupEntry {
            name,
            command: path.to_string_lossy().to_string(),
            scope: scope.to_string(),
            location: location.to_string(),
        });
    }
}

fn read_run_key(
    root: HKEY,
    subkey: PCWSTR,
    scope: &str,
    location: &str,
    out: &mut Vec<StartupEntry>,
) {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(root, subkey, Some(0), KEY_READ, &mut hkey).is_err() {
            return;
        }

        let mut index = 0u32;
        loop {
            let mut name_buf = [0u16; 256];
            let mut name_len = name_buf.len() as u32;
            let mut data_buf = [0u8; 2048];
            let mut data_len = data_buf.len() as u32;
            let mut value_type = REG_VALUE_TYPE::default();

            let err = RegEnumValueW(
                hkey,
                index,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut value_type.0),
                Some(data_buf.as_mut_ptr()),
                Some(&mut data_len),
            );

            if err == ERROR_NO_MORE_ITEMS {
                break;
            }
            if err.is_ok() || err == ERROR_MORE_DATA {
                let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                let u16_slice = std::slice::from_raw_parts(
                    data_buf.as_ptr() as *const u16,
                    (data_len as usize) / 2,
                );
                let command = String::from_utf16_lossy(u16_slice)
                    .trim_end_matches('\0')
                    .to_string();
                if !name.is_empty() {
                    out.push(StartupEntry {
                        name,
                        command,
                        scope: scope.to_string(),
                        location: location.to_string(),
                    });
                }
            }
            index += 1;
        }

        let _ = RegCloseKey(hkey);
    }
}

fn list_open_sockets(proc_names: &HashMap<u32, String>) -> Vec<SocketEntry> {
    let mut sockets = Vec::new();
    collect_tcp4(&mut sockets, proc_names);
    collect_tcp6(&mut sockets, proc_names);
    collect_udp4(&mut sockets, proc_names);
    collect_udp6(&mut sockets, proc_names);
    sockets
}

fn collect_tcp4(out: &mut Vec<SocketEntry>, proc_names: &HashMap<u32, String>) {
    unsafe {
        let mut size = 0u32;
        let _ = GetExtendedTcpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
        if size == 0 {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        let ret = GetExtendedTcpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
        if ret != 0 {
            return;
        }
        let table = &*(buf.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            out.push(SocketEntry {
                protocol: "TCP4".to_string(),
                local_addr: format_ipv4_port(row.dwLocalAddr, row.dwLocalPort),
                remote_addr: format_ipv4_port(row.dwRemoteAddr, row.dwRemotePort),
                state: tcp_state_name(row.dwState).to_string(),
                pid: row.dwOwningPid,
                process_name: proc_names
                    .get(&row.dwOwningPid)
                    .cloned()
                    .unwrap_or_default(),
            });
        }
    }
}

fn collect_tcp6(out: &mut Vec<SocketEntry>, proc_names: &HashMap<u32, String>) {
    unsafe {
        let mut size = 0u32;
        let _ = GetExtendedTcpTable(
            None,
            &mut size,
            false,
            AF_INET6.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
        if size == 0 {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        let ret = GetExtendedTcpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET6.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
        if ret != 0 {
            return;
        }
        let table = &*(buf.as_ptr() as *const MIB_TCP6TABLE_OWNER_PID);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            out.push(SocketEntry {
                protocol: "TCP6".to_string(),
                local_addr: format_ipv6_port(&row.ucLocalAddr, row.dwLocalPort),
                remote_addr: format_ipv6_port(&row.ucRemoteAddr, row.dwRemotePort),
                state: tcp_state_name(row.dwState).to_string(),
                pid: row.dwOwningPid,
                process_name: proc_names
                    .get(&row.dwOwningPid)
                    .cloned()
                    .unwrap_or_default(),
            });
        }
    }
}

fn collect_udp4(out: &mut Vec<SocketEntry>, proc_names: &HashMap<u32, String>) {
    unsafe {
        let mut size = 0u32;
        let _ = GetExtendedUdpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );
        if size == 0 {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        let ret = GetExtendedUdpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );
        if ret != 0 {
            return;
        }
        let table = &*(buf.as_ptr() as *const MIB_UDPTABLE_OWNER_PID);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            out.push(SocketEntry {
                protocol: "UDP4".to_string(),
                local_addr: format_ipv4_port(row.dwLocalAddr, row.dwLocalPort),
                remote_addr: "*:*".to_string(),
                state: "BOUND".to_string(),
                pid: row.dwOwningPid,
                process_name: proc_names
                    .get(&row.dwOwningPid)
                    .cloned()
                    .unwrap_or_default(),
            });
        }
    }
}

fn collect_udp6(out: &mut Vec<SocketEntry>, proc_names: &HashMap<u32, String>) {
    unsafe {
        let mut size = 0u32;
        let _ = GetExtendedUdpTable(
            None,
            &mut size,
            false,
            AF_INET6.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );
        if size == 0 {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        let ret = GetExtendedUdpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET6.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );
        if ret != 0 {
            return;
        }
        let table = &*(buf.as_ptr() as *const MIB_UDP6TABLE_OWNER_PID);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            out.push(SocketEntry {
                protocol: "UDP6".to_string(),
                local_addr: format_ipv6_port(&row.ucLocalAddr, row.dwLocalPort),
                remote_addr: "*:*".to_string(),
                state: "BOUND".to_string(),
                pid: row.dwOwningPid,
                process_name: proc_names
                    .get(&row.dwOwningPid)
                    .cloned()
                    .unwrap_or_default(),
            });
        }
    }
}

unsafe fn query_exe_from_handle(handle: HANDLE) -> String {
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    if unsafe {
        windows::Win32::System::Threading::QueryFullProcessImageNameW(
            handle,
            windows::Win32::System::Threading::PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
    }
    .is_ok()
        && len > 0
    {
        String::from_utf16_lossy(&buf[..len as usize])
    } else {
        String::new()
    }
}

unsafe fn detect_process_arch(handle: HANDLE) -> String {
    let mut proc_machine = windows::Win32::System::SystemInformation::IMAGE_FILE_MACHINE(0);
    let mut native_machine = windows::Win32::System::SystemInformation::IMAGE_FILE_MACHINE(0);
    if unsafe { IsWow64Process2(handle, &mut proc_machine, Some(&mut native_machine)) }.is_ok() {
        if proc_machine.0 == 0 {
            match native_machine.0 {
                0x8664 => "x64".to_string(),
                0xAA64 => "ARM64".to_string(),
                _ => "Native".to_string(),
            }
        } else {
            match proc_machine.0 {
                0x014C => "x86 (WOW64)".to_string(),
                0x01C4 => "ARM32".to_string(),
                _ => format!("WOW64 (0x{:X})", proc_machine.0),
            }
        }
    } else {
        "x64".to_string()
    }
}

unsafe fn detect_token_elevation(handle: HANDLE) -> Option<(bool, String)> {
    let mut token = HANDLE::default();
    if unsafe { OpenProcessToken(handle, TOKEN_QUERY, &mut token) }.is_err() {
        return None;
    }

    let mut elev = TOKEN_ELEVATION::default();
    let mut ret = 0u32;
    let is_elevated = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elev as *mut TOKEN_ELEVATION as *mut c_void),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret,
        )
    }
    .is_ok()
        && elev.TokenIsElevated != 0;

    let mut integrity = "Medium".to_string();
    let mut il_needed = 0u32;
    let _ = unsafe { GetTokenInformation(token, TokenIntegrityLevel, None, 0, &mut il_needed) };
    if il_needed > 0 && il_needed < 512 {
        let mut buf = vec![0u8; il_needed as usize];
        if unsafe {
            GetTokenInformation(
                token,
                TokenIntegrityLevel,
                Some(buf.as_mut_ptr() as *mut c_void),
                il_needed,
                &mut il_needed,
            )
        }
        .is_ok()
        {
            let label = unsafe { &*(buf.as_ptr() as *const TOKEN_MANDATORY_LABEL) };
            let sub_auth_count = unsafe {
                *windows::Win32::Security::GetSidSubAuthorityCount(label.Label.Sid)
            };
            if sub_auth_count > 0 {
                let rid = unsafe {
                    *windows::Win32::Security::GetSidSubAuthority(
                        label.Label.Sid,
                        (sub_auth_count - 1) as u32,
                    )
                };
                integrity = match rid {
                    0x0000..=0x0FFF => "Untrusted",
                    0x1000..=0x1FFF => "Low",
                    0x2000..=0x2FFF => "Medium",
                    0x3000..=0x3FFF => "High (Elevated)",
                    _ => "System",
                }
                .to_string();
            }
        }
    }

    let _ = unsafe { CloseHandle(token) };
    Some((is_elevated, integrity))
}

unsafe fn query_token_user(handle: HANDLE) -> String {
    let mut token = HANDLE::default();
    if unsafe { OpenProcessToken(handle, TOKEN_QUERY, &mut token) }.is_err() {
        return String::new();
    }
    let mut needed = 0u32;
    let _ = unsafe { GetTokenInformation(token, TokenUser, None, 0, &mut needed) };
    let mut out = String::new();
    if needed > 0 && needed < 1024 {
        let mut buf = vec![0u8; needed as usize];
        if unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                Some(buf.as_mut_ptr() as *mut c_void),
                needed,
                &mut needed,
            )
        }
        .is_ok()
        {
            let tu = unsafe { &*(buf.as_ptr() as *const TOKEN_USER) };
            let mut name_buf = [0u16; 128];
            let mut dom_buf = [0u16; 128];
            let mut name_len = name_buf.len() as u32;
            let mut dom_len = dom_buf.len() as u32;
            let mut use_type = SID_NAME_USE::default();
            if unsafe {
                LookupAccountSidW(
                    None,
                    tu.User.Sid,
                    Some(PWSTR(name_buf.as_mut_ptr())),
                    &mut name_len,
                    Some(PWSTR(dom_buf.as_mut_ptr())),
                    &mut dom_len,
                    &mut use_type,
                )
            }
            .is_ok()
            {
                let dom = String::from_utf16_lossy(&dom_buf[..dom_len as usize]);
                let usr = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                out = if dom.is_empty() {
                    usr
                } else {
                    format!("{dom}\\{usr}")
                };
            }
        }
    }
    let _ = unsafe { CloseHandle(token) };
    out
}

fn priority_class_label(cls: u32) -> &'static str {
    if cls == IDLE_PRIORITY_CLASS.0 {
        "Idle"
    } else if cls == BELOW_NORMAL_PRIORITY_CLASS.0 {
        "Below Normal"
    } else if cls == NORMAL_PRIORITY_CLASS.0 {
        "Normal"
    } else if cls == ABOVE_NORMAL_PRIORITY_CLASS.0 {
        "Above Normal"
    } else if cls == HIGH_PRIORITY_CLASS.0 {
        "High"
    } else if cls == REALTIME_PRIORITY_CLASS.0 {
        "Realtime"
    } else {
        "Normal"
    }
}

fn format_ipv4_port(addr_network_order: u32, port_dword: u32) -> String {
    let ip = Ipv4Addr::from(u32::from_be(addr_network_order));
    let port = u16::from_be(port_dword as u16);
    format!("{ip}:{port}")
}

fn format_ipv6_port(bytes: &[u8; 16], port_dword: u32) -> String {
    let ip = Ipv6Addr::from(*bytes);
    let port = u16::from_be(port_dword as u16);
    format!("[{ip}]:{port}")
}

fn tcp_state_name(state: u32) -> &'static str {
    match state {
        1 => "CLOSED",
        2 => "LISTEN",
        3 => "SYN_SENT",
        4 => "SYN_RCVD",
        5 => "ESTABLISHED",
        6 => "FIN_WAIT1",
        7 => "FIN_WAIT2",
        8 => "CLOSE_WAIT",
        9 => "CLOSING",
        10 => "LAST_ACK",
        11 => "TIME_WAIT",
        12 => "DELETE_TCB",
        _ => "UNKNOWN",
    }
}

fn utf16_fixed_to_string(slice: &[u16]) -> String {
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    String::from_utf16_lossy(&slice[..end])
}

unsafe fn pwstr_to_string(ptr: PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { ptr.to_string().unwrap_or_default() }
}
