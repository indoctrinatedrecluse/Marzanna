use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};

use marzanna_protocol::{PerfSample, SystemInfoSummary};
use windows::Win32::Foundation::{CloseHandle, HANDLE, NTSTATUS, UNICODE_STRING};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Power::{CallNtPowerInformation, GetSystemPowerStatus, ProcessorInformation, SYSTEM_POWER_STATUS};
use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey,
    RegGetValueW, RegOpenKeyExW,
};
use windows::Win32::System::SystemInformation::{
    ComputerNameDnsHostname, FirmwareTypeBios, FirmwareTypeUefi, GetComputerNameExW,
    GetFirmwareType, GetLogicalProcessorInformationEx, GetSystemInfo, GetTickCount64,
    GlobalMemoryStatusEx, MEMORYSTATUSEX, RelationProcessorCore, SYSTEM_INFO,
    SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_DUP_HANDLE, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_VM_READ, QueryFullProcessImageNameW,
};
use windows::core::{PCWSTR, PWSTR, s, w};

type NtQuerySystemInformationFn = unsafe extern "system" fn(
    system_information_class: u32,
    system_information: *mut c_void,
    system_information_length: u32,
    return_length: *mut u32,
) -> NTSTATUS;

type NtQueryInformationProcessFn = unsafe extern "system" fn(
    process_handle: HANDLE,
    process_information_class: u32,
    process_information: *mut c_void,
    process_information_length: u32,
    return_length: *mut u32,
) -> NTSTATUS;

type NtQueryObjectFn = unsafe extern "system" fn(
    handle: HANDLE,
    object_information_class: u32,
    object_information: *mut c_void,
    object_information_length: u32,
    return_length: *mut u32,
) -> NTSTATUS;

type NtDuplicateObjectFn = unsafe extern "system" fn(
    source_process_handle: HANDLE,
    source_handle: HANDLE,
    target_process_handle: HANDLE,
    target_handle: *mut HANDLE,
    desired_access: u32,
    handle_attributes: u32,
    options: u32,
) -> NTSTATUS;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SystemProcessorPerformanceInformation {
    idle_time: i64,
    kernel_time: i64,
    user_time: i64,
    dpc_time: i64,
    interrupt_time: i64,
    interrupt_count: u32,
    _pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPowerInformation {
    number: u32,
    max_mhz: u32,
    current_mhz: u32,
    mhz_limit: u32,
    max_idle_state: u32,
    current_idle_state: u32,
}

#[repr(C)]
struct SystemProcessInformation {
    next_entry_offset: u32,
    number_of_threads: u32,
    working_set_private_size: i64,
    hard_fault_count: u32,
    number_of_threads_high_watermark: u32,
    cycle_time: u64,
    create_time: i64,
    user_time: i64,
    kernel_time: i64,
    image_name: UNICODE_STRING,
    base_priority: i32,
    unique_process_id: usize,
    inherited_from_unique_process_id: usize,
    handle_count: u32,
    session_id: u32,
    unique_process_key: usize,
    peak_virtual_size: usize,
    virtual_size: usize,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_page_count: usize,
    read_operation_count: i64,
    write_operation_count: i64,
    other_operation_count: i64,
    read_transfer_count: i64,
    write_transfer_count: i64,
    other_transfer_count: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SystemThreadInformation {
    kernel_time: i64,
    user_time: i64,
    create_time: i64,
    wait_time: u32,
    _pad0: u32,
    start_address: usize,
    client_id_process: usize,
    client_id_thread: usize,
    priority: i32,
    base_priority: i32,
    context_switches: u32,
    thread_state: u32,
    wait_reason: u32,
    _pad1: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SystemHandleTableEntryInfoEx {
    object: usize,
    unique_process_id: usize,
    handle_value: usize,
    granted_access: u32,
    creator_back_trace_index: u16,
    object_type_index: u16,
    handle_attributes: u32,
    reserved: u32,
}

#[repr(C)]
struct SystemHandleInformationEx {
    number_of_handles: usize,
    reserved: usize,
    handles: [SystemHandleTableEntryInfoEx; 1],
}

#[repr(C)]
struct ObjectTypeInformationHeader {
    type_name: UNICODE_STRING,
}

pub struct RawProcessSample {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub create_time: i64,
    pub cpu_time_100ns: u64,
    pub working_set_bytes: u64,
    pub virtual_bytes: u64,
    pub private_bytes: u64,
    pub peak_working_set_bytes: u64,
    pub page_fault_count: u32,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub read_ops: u64,
    pub write_ops: u64,
    pub other_ops: u64,
    pub thread_count: u32,
    pub handle_count: u32,
    pub session_id: u32,
    pub is_suspended: bool,
}

pub struct StaticSystemSpecs {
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
    pub motherboard_vendor: String,
    pub motherboard_product: String,
    pub bios_version: String,
    pub firmware_type: String,
}

pub struct NtCpuSampler {
    prev_cores: Vec<SystemProcessorPerformanceInformation>,
    logical_cores: usize,
    base_mhz: u32,
    nt_query_sys: NtQuerySystemInformationFn,
}

impl NtCpuSampler {
    pub fn new(logical_cores: usize, base_mhz: u32) -> Self {
        let nt_query_sys = resolve_nt_query_system_information();
        let prev_cores = query_per_core_perf(nt_query_sys, logical_cores);
        Self {
            prev_cores,
            logical_cores,
            base_mhz,
            nt_query_sys,
        }
    }

    pub fn sample_cpu(&mut self, turbo_perf_pct: Option<f32>) -> (f32, Vec<f32>, u32, Vec<u32>) {
        let curr = query_per_core_perf(self.nt_query_sys, self.logical_cores);
        let mut per_core = Vec::with_capacity(curr.len());
        let mut sum = 0.0f32;

        for (i, c) in curr.iter().enumerate() {
            let pct = if let Some(p) = self.prev_cores.get(i) {
                let d_idle = (c.idle_time - p.idle_time).max(0) as f64;
                let d_kernel = (c.kernel_time - p.kernel_time).max(0) as f64;
                let d_user = (c.user_time - p.user_time).max(0) as f64;
                let total = d_kernel + d_user;
                if total > 0.0 {
                    // KernelTime includes IdleTime on Windows NT.
                    let busy = (total - d_idle).max(0.0);
                    ((busy / total) * 100.0).clamp(0.0, 100.0) as f32
                } else {
                    0.0
                }
            } else {
                0.0
            };
            sum += pct;
            per_core.push(pct);
        }

        self.prev_cores = curr;
        let total_pct = if per_core.is_empty() {
            0.0
        } else {
            sum / per_core.len() as f32
        };

        let per_core_mhz = query_per_core_mhz(self.logical_cores, self.base_mhz, turbo_perf_pct);
        let avg_mhz = if per_core_mhz.is_empty() {
            self.base_mhz
        } else {
            (per_core_mhz.iter().map(|&m| m as u64).sum::<u64>() / per_core_mhz.len() as u64) as u32
        };

        (total_pct, per_core, avg_mhz, per_core_mhz)
    }
}

pub fn query_static_system_specs() -> StaticSystemSpecs {
    let mut sys_info = SYSTEM_INFO::default();
    unsafe { GetSystemInfo(&mut sys_info) };
    let logical_cores = (sys_info.dwNumberOfProcessors as usize).max(1);
    let physical_cores = count_physical_cores().unwrap_or(logical_cores);

    let hostname = query_hostname();
    let cpu_brand = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"),
        w!("ProcessorNameString"),
    )
    .unwrap_or_else(|| "Windows Processor".to_string())
    .trim()
    .to_string();

    let cpu_base_mhz = reg_read_dword(
        HKEY_LOCAL_MACHINE,
        w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"),
        w!("~MHz"),
    )
    .unwrap_or(0);

    let product_name = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
        w!("ProductName"),
    )
    .unwrap_or_else(|| "Windows".to_string());
    let display_ver = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
        w!("DisplayVersion"),
    )
    .unwrap_or_default();
    let build_num = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
        w!("CurrentBuildNumber"),
    )
    .unwrap_or_default();
    let ubr = reg_read_dword(
        HKEY_LOCAL_MACHINE,
        w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
        w!("UBR"),
    )
    .unwrap_or(0);

    // Windows 11 still reports "Windows 10 ..." in ProductName registry for compat; detect >= 22000.
    let build_u32: u32 = build_num.parse().unwrap_or(0);
    let os_name = if build_u32 >= 22000 && product_name.contains("Windows 10") {
        product_name.replace("Windows 10", "Windows 11")
    } else {
        product_name
    };
    let os_build = if !build_num.is_empty() {
        format!("{build_num}.{ubr}")
    } else {
        String::new()
    };

    let motherboard_vendor = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
        w!("BaseBoardManufacturer"),
    )
    .or_else(|| {
        reg_read_string(
            HKEY_LOCAL_MACHINE,
            w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
            w!("SystemManufacturer"),
        )
    })
    .unwrap_or_else(|| "Unknown".to_string());

    let motherboard_product = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
        w!("BaseBoardProduct"),
    )
    .or_else(|| {
        reg_read_string(
            HKEY_LOCAL_MACHINE,
            w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
            w!("SystemProductName"),
        )
    })
    .unwrap_or_else(|| "Unknown".to_string());

    let bios_vendor = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
        w!("BIOSVendor"),
    )
    .unwrap_or_default();
    let bios_ver = reg_read_string(
        HKEY_LOCAL_MACHINE,
        w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
        w!("BIOSVersion"),
    )
    .unwrap_or_default();
    let bios_version = format!("{bios_vendor} {bios_ver}").trim().to_string();

    let mut mem_status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let _ = unsafe { GlobalMemoryStatusEx(&mut mem_status) };

    let mut fw_type = Default::default();
    let firmware_type = unsafe {
        if GetFirmwareType(&mut fw_type).is_ok() {
            if fw_type == FirmwareTypeUefi {
                "UEFI".to_string()
            } else if fw_type == FirmwareTypeBios {
                "Legacy BIOS".to_string()
            } else {
                "Unknown".to_string()
            }
        } else {
            "UEFI".to_string()
        }
    };

    StaticSystemSpecs {
        hostname,
        os_name,
        os_version: display_ver,
        os_build: os_build.clone(),
        kernel_version: format!("NT 10.0.{os_build}"),
        cpu_brand,
        physical_cores,
        logical_cores,
        cpu_base_mhz,
        total_memory_bytes: mem_status.ullTotalPhys,
        motherboard_vendor,
        motherboard_product,
        bios_version,
        firmware_type,
    }
}

pub fn build_system_info(specs: &StaticSystemSpecs, thermal_c: Option<f32>) -> SystemInfoSummary {
    let uptime_secs = unsafe { GetTickCount64() / 1000 };
    SystemInfoSummary {
        hostname: specs.hostname.clone(),
        os_name: specs.os_name.clone(),
        os_version: specs.os_version.clone(),
        os_build: specs.os_build.clone(),
        kernel_version: specs.kernel_version.clone(),
        cpu_brand: specs.cpu_brand.clone(),
        physical_cores: specs.physical_cores,
        logical_cores: specs.logical_cores,
        cpu_base_mhz: specs.cpu_base_mhz,
        total_memory_bytes: specs.total_memory_bytes,
        uptime_secs,
        motherboard_vendor: specs.motherboard_vendor.clone(),
        motherboard_product: specs.motherboard_product.clone(),
        bios_version: specs.bios_version.clone(),
        firmware_type: specs.firmware_type.clone(),
        power_source: query_power_status(),
        thermal_c,
    }
}

pub fn fill_memory_and_kernel_perf(perf: &mut PerfSample) {
    unsafe {
        let mut mem = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            perf.mem_total_bytes = mem.ullTotalPhys;
            perf.mem_used_bytes = mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys);
            let pagefile_total = mem.ullTotalPageFile.saturating_sub(mem.ullTotalPhys);
            let commit_used = mem.ullTotalPageFile.saturating_sub(mem.ullAvailPageFile);
            let pagefile_used = commit_used.saturating_sub(perf.mem_used_bytes);
            perf.swap_total_bytes = pagefile_total;
            perf.swap_used_bytes = pagefile_used;
        }

        let mut pi = PERFORMANCE_INFORMATION {
            cb: size_of::<PERFORMANCE_INFORMATION>() as u32,
            ..Default::default()
        };
        if GetPerformanceInfo(&mut pi, pi.cb).is_ok() {
            let page_sz = pi.PageSize as u64;
            perf.commit_used_bytes = (pi.CommitTotal as u64) * page_sz;
            perf.commit_limit_bytes = (pi.CommitLimit as u64) * page_sz;
            perf.kernel_paged_bytes = (pi.KernelPaged as u64) * page_sz;
            perf.kernel_nonpaged_bytes = (pi.KernelNonpaged as u64) * page_sz;
            perf.total_handles = pi.HandleCount;
            perf.total_threads = pi.ThreadCount;
            perf.total_processes = pi.ProcessCount;
        }
    }
}

pub fn query_all_processes_nt() -> Vec<RawProcessSample> {
    let nt_query_sys = resolve_nt_query_system_information();
    let mut cap = 1024 * 512u32; // 512 KiB initial buffer
    let mut buf: Vec<u8> = vec![0; cap as usize];

    loop {
        let mut ret_len = 0u32;
        let status = unsafe {
            nt_query_sys(
                5, // SystemProcessInformation
                buf.as_mut_ptr() as *mut c_void,
                cap,
                &mut ret_len,
            )
        };
        if status.0 == 0xC0000004u32 as i32 {
            // STATUS_INFO_LENGTH_MISMATCH
            cap = ret_len.max(cap * 2) + 65536;
            buf.resize(cap as usize, 0);
            continue;
        }
        if !status.is_ok() {
            return Vec::new();
        }
        break;
    }

    let mut out = Vec::with_capacity(320);
    let mut offset = 0usize;
    unsafe {
        while offset + size_of::<SystemProcessInformation>() <= buf.len() {
            let ptr = buf.as_ptr().add(offset) as *const SystemProcessInformation;
            let info = &*ptr;
            let pid = info.unique_process_id as u32;

            let name = if pid == 0 {
                "System Idle Process".to_string()
            } else if info.image_name.Buffer.is_null() || info.image_name.Length == 0 {
                format!("PID {pid}")
            } else {
                let len_u16 = (info.image_name.Length / 2) as usize;
                let slice = std::slice::from_raw_parts(info.image_name.Buffer.as_ptr(), len_u16);
                String::from_utf16_lossy(slice)
            };

            // Inspect threads immediately following SystemProcessInformation to detect NT suspended state.
            let mut is_suspended = false;
            if pid > 4 && info.number_of_threads > 0 {
                let threads_ptr = (ptr as *const u8).add(size_of::<SystemProcessInformation>())
                    as *const SystemThreadInformation;
                let threads_end = offset
                    + size_of::<SystemProcessInformation>()
                    + (info.number_of_threads as usize) * size_of::<SystemThreadInformation>();
                if threads_end <= buf.len() {
                    let threads =
                        std::slice::from_raw_parts(threads_ptr, info.number_of_threads as usize);
                    // ThreadState == 5 (Waiting), WaitReason == 5 (Suspended)
                    is_suspended = threads
                        .iter()
                        .all(|t| t.thread_state == 5 && t.wait_reason == 5);
                }
            }

            let ppid = info.inherited_from_unique_process_id as u32;
            out.push(RawProcessSample {
                pid,
                parent_pid: if ppid > 0 && ppid != pid { Some(ppid) } else { None },
                name,
                create_time: info.create_time,
                cpu_time_100ns: (info.kernel_time.max(0) as u64)
                    .saturating_add(info.user_time.max(0) as u64),
                working_set_bytes: info.working_set_size as u64,
                virtual_bytes: info.virtual_size as u64,
                private_bytes: info.private_page_count as u64,
                peak_working_set_bytes: info.peak_working_set_size as u64,
                page_fault_count: info.page_fault_count,
                read_bytes: info.read_transfer_count.max(0) as u64,
                write_bytes: info.write_transfer_count.max(0) as u64,
                read_ops: info.read_operation_count.max(0) as u64,
                write_ops: info.write_operation_count.max(0) as u64,
                other_ops: info.other_operation_count.max(0) as u64,
                thread_count: info.number_of_threads,
                handle_count: info.handle_count,
                session_id: info.session_id,
                is_suspended,
            });

            if info.next_entry_offset == 0 {
                break;
            }
            offset += info.next_entry_offset as usize;
        }
    }
    out
}

pub fn query_process_command_line(pid: u32) -> String {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let ntdll = match GetModuleHandleW(w!("ntdll.dll")) {
            Ok(m) => m,
            Err(_) => {
                let _ = CloseHandle(handle);
                return String::new();
            }
        };
        let Some(addr) = GetProcAddress(ntdll, s!("NtQueryInformationProcess")) else {
            let _ = CloseHandle(handle);
            return String::new();
        };
        let nt_query_proc: NtQueryInformationProcessFn = std::mem::transmute(addr);

        let mut needed = 0u32;
        // ProcessCommandLineInformation = 60
        let _ = nt_query_proc(handle, 60, std::ptr::null_mut(), 0, &mut needed);
        let mut cmd = String::new();
        if needed > size_of::<UNICODE_STRING>() as u32 && needed < 128 * 1024 {
            let mut buf = vec![0u64; (needed as usize).div_ceil(8)];
            let st = nt_query_proc(
                handle,
                60,
                buf.as_mut_ptr() as *mut c_void,
                needed,
                &mut needed,
            );
            if st.is_ok() {
                let us = &*(buf.as_ptr() as *const UNICODE_STRING);
                if !us.Buffer.is_null() && us.Length > 0 {
                    let slice =
                        std::slice::from_raw_parts(us.Buffer.as_ptr(), (us.Length / 2) as usize);
                    cmd = String::from_utf16_lossy(slice);
                }
            }
        }
        let _ = CloseHandle(handle);
        cmd
    }
}

pub fn query_process_exe_path(pid: u32) -> String {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let res = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        if res.is_ok() && len > 0 {
            String::from_utf16_lossy(&buf[..len as usize])
        } else {
            String::new()
        }
    }
}

/// Returns a breakdown of open kernel handles by object type for a given PID.
pub fn query_process_handle_breakdown(pid: u32) -> Vec<(u16, String, u32)> {
    let nt_query_sys = resolve_nt_query_system_information();
    let mut cap = 1024 * 1024 * 2u32; // 2 MiB initial
    let mut buf = vec![0u64; (cap as usize).div_ceil(8)];

    for _ in 0..4 {
        let mut ret_len = 0u32;
        let st = unsafe {
            nt_query_sys(
                64, // SystemExtendedHandleInformation
                buf.as_mut_ptr() as *mut c_void,
                cap,
                &mut ret_len,
            )
        };
        if st.0 == 0xC0000004u32 as i32 {
            cap = ret_len.max(cap * 2) + 262144;
            if cap > 64 * 1024 * 1024 {
                return Vec::new();
            }
            buf.resize((cap as usize).div_ceil(8), 0);
            continue;
        }
        if !st.is_ok() {
            return Vec::new();
        }
        break;
    }

    let buf_bytes_len = buf.len() * 8;
    let mut counts: HashMap<u16, (u32, usize)> = HashMap::new();
    unsafe {
        if buf_bytes_len < size_of::<SystemHandleInformationEx>() {
            return Vec::new();
        }
        let header = &*(buf.as_ptr() as *const SystemHandleInformationEx);
        let max_entries = (buf_bytes_len - 16) / size_of::<SystemHandleTableEntryInfoEx>();
        let n = header.number_of_handles.min(max_entries);
        let entries = std::slice::from_raw_parts(header.handles.as_ptr(), n);

        for e in entries {
            if e.unique_process_id as u32 == pid {
                let entry = counts.entry(e.object_type_index).or_insert((0, e.handle_value));
                entry.0 += 1;
            }
        }
    }

    // Resolve type names best-effort via DuplicateHandle + NtQueryObject(ObjectTypeInformation = 2)
    let mut type_names: HashMap<u16, String> = HashMap::new();
    unsafe {
        if let Ok(proc_handle) = OpenProcess(PROCESS_DUP_HANDLE | PROCESS_VM_READ, false, pid)
            .or_else(|_| OpenProcess(PROCESS_DUP_HANDLE, false, pid))
        {
            let cur_proc = windows::Win32::System::Threading::GetCurrentProcess();
            if let Ok(ntdll) = GetModuleHandleW(w!("ntdll.dll"))
                && let (Some(dup_addr), Some(qobj_addr)) = (
                    GetProcAddress(ntdll, s!("NtDuplicateObject")),
                    GetProcAddress(ntdll, s!("NtQueryObject")),
                )
            {
                let nt_dup: NtDuplicateObjectFn = std::mem::transmute(dup_addr);
                let nt_qobj: NtQueryObjectFn = std::mem::transmute(qobj_addr);

                for (&type_idx, &(_, sample_hv)) in &counts {
                    let mut dup_h = HANDLE::default();
                    let st = nt_dup(
                        proc_handle,
                        HANDLE(sample_hv as *mut c_void),
                        cur_proc,
                        &mut dup_h,
                        0,
                        0,
                        0,
                    );
                    if st.is_ok() && !dup_h.is_invalid() {
                        let mut tbuf = [0u64; 64];
                        let mut tlen = 0u32;
                        if nt_qobj(
                            dup_h,
                            2, // ObjectTypeInformation
                            tbuf.as_mut_ptr() as *mut c_void,
                            (tbuf.len() * 8) as u32,
                            &mut tlen,
                        )
                        .is_ok()
                        {
                            let th = &*(tbuf.as_ptr() as *const ObjectTypeInformationHeader);
                            if !th.type_name.Buffer.is_null() && th.type_name.Length > 0 {
                                let sl = std::slice::from_raw_parts(
                                    th.type_name.Buffer.as_ptr(),
                                    (th.type_name.Length / 2) as usize,
                                );
                                type_names.insert(type_idx, String::from_utf16_lossy(sl));
                            }
                        }
                        let _ = CloseHandle(dup_h);
                    }
                }
            }
            let _ = CloseHandle(proc_handle);
        }
    }

    let mut result: Vec<(u16, String, u32)> = counts
        .into_iter()
        .map(|(idx, (cnt, _))| {
            let name = type_names
                .remove(&idx)
                .unwrap_or_else(|| format!("ObjectType#{idx}"));
            (idx, name, cnt)
        })
        .collect();
    result.sort_by(|a, b| b.2.cmp(&a.2));
    result
}

fn resolve_nt_query_system_information() -> NtQuerySystemInformationFn {
    unsafe {
        let ntdll = GetModuleHandleW(w!("ntdll.dll")).expect("ntdll.dll missing");
        let addr = GetProcAddress(ntdll, s!("NtQuerySystemInformation"))
            .expect("NtQuerySystemInformation missing");
        std::mem::transmute(addr)
    }
}

fn query_per_core_perf(
    nt_query_sys: NtQuerySystemInformationFn,
    logical_cores: usize,
) -> Vec<SystemProcessorPerformanceInformation> {
    let mut buf = vec![SystemProcessorPerformanceInformation::default(); logical_cores.max(1)];
    let mut ret_len = 0u32;
    let st = unsafe {
        nt_query_sys(
            8, // SystemProcessorPerformanceInformation
            buf.as_mut_ptr() as *mut c_void,
            (buf.len() * size_of::<SystemProcessorPerformanceInformation>()) as u32,
            &mut ret_len,
        )
    };
    if st.is_ok() {
        let count = (ret_len as usize) / size_of::<SystemProcessorPerformanceInformation>();
        buf.truncate(count);
        buf
    } else {
        Vec::new()
    }
}

fn query_per_core_mhz(
    logical_cores: usize,
    base_mhz: u32,
    turbo_perf_pct: Option<f32>,
) -> Vec<u32> {
    let mut info = vec![ProcessorPowerInformation::default(); logical_cores.max(1)];
    let status = unsafe {
        CallNtPowerInformation(
            ProcessorInformation,
            None,
            0,
            Some(info.as_mut_ptr() as *mut c_void),
            (info.len() * size_of::<ProcessorPowerInformation>()) as u32,
        )
    };
    if status.0 == 0 {
        info.iter()
            .map(|p| {
                let raw = if p.current_mhz > 0 { p.current_mhz } else { p.max_mhz };
                if let Some(pct) = turbo_perf_pct
                    && p.max_mhz > 0
                    && pct > 5.0
                {
                    ((p.max_mhz as f32) * (pct / 100.0)).round() as u32
                } else {
                    raw.max(base_mhz)
                }
            })
            .collect()
    } else {
        vec![base_mhz; logical_cores]
    }
}

fn count_physical_cores() -> Option<usize> {
    unsafe {
        let mut len = 0u32;
        let _ = GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut len);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        if GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            Some(buf.as_mut_ptr() as *mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX),
            &mut len,
        )
        .is_err()
        {
            return None;
        }

        let mut count = 0usize;
        let mut offset = 0usize;
        while offset < len as usize {
            let ptr = buf.as_ptr().add(offset) as *const SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX;
            let entry = &*ptr;
            if entry.Relationship == RelationProcessorCore {
                count += 1;
            }
            if entry.Size == 0 {
                break;
            }
            offset += entry.Size as usize;
        }
        Some(count.max(1))
    }
}

fn query_hostname() -> String {
    unsafe {
        let mut buf = [0u16; 256];
        let mut size = buf.len() as u32;
        if GetComputerNameExW(
            ComputerNameDnsHostname,
            Some(PWSTR(buf.as_mut_ptr())),
            &mut size,
        )
        .is_ok()
            && size > 0
        {
            return String::from_utf16_lossy(&buf[..size as usize]);
        }
    }
    "WindowsHost".to_string()
}

fn query_power_status() -> String {
    unsafe {
        let mut sps: SYSTEM_POWER_STATUS = zeroed();
        if GetSystemPowerStatus(&mut sps).is_ok() {
            let ac = match sps.ACLineStatus {
                1 => "AC Online",
                0 => "On Battery",
                _ => "Power Unknown",
            };
            if sps.BatteryFlag == 128 {
                return format!("{ac} (Desktop / No Battery)");
            }
            if sps.BatteryLifePercent <= 100 {
                return format!("{ac} • Battery {}%", sps.BatteryLifePercent);
            }
            return ac.to_string();
        }
    }
    "AC Online".to_string()
}

fn reg_read_string(root: HKEY, subkey: PCWSTR, value: PCWSTR) -> Option<String> {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(root, subkey, Some(0), KEY_READ, &mut hkey).is_err() {
            return None;
        }
        let mut size = 0u32;
        let _ = RegGetValueW(hkey, None, value, RRF_RT_REG_SZ, None, None, Some(&mut size));
        let mut out = None;
        if size > 0 && size < 4096 {
            let mut buf = vec![0u16; (size as usize).div_ceil(2)];
            if RegGetValueW(
                hkey,
                None,
                value,
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut c_void),
                Some(&mut size),
            )
            .is_ok()
            {
                let len = (size as usize / 2).min(buf.len());
                let s = String::from_utf16_lossy(&buf[..len])
                    .trim_end_matches('\0')
                    .to_string();
                if !s.is_empty() {
                    out = Some(s);
                }
            }
        }
        let _ = RegCloseKey(hkey);
        out
    }
}

fn reg_read_dword(root: HKEY, subkey: PCWSTR, value: PCWSTR) -> Option<u32> {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(root, subkey, Some(0), KEY_READ, &mut hkey).is_err() {
            return None;
        }
        let mut val = 0u32;
        let mut size = size_of::<u32>() as u32;
        let res = RegGetValueW(
            hkey,
            None,
            value,
            RRF_RT_REG_DWORD,
            None,
            Some(&mut val as *mut u32 as *mut c_void),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if res.is_ok() { Some(val) } else { None }
    }
}
