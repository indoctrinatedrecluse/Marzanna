use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use marzanna_protocol::{
    DEFAULT_HISTORY_CAPACITY, PerfSample, ProcessEntry, TelemetrySnapshot,
};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, NTSTATUS};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SUSPEND_RESUME};
use windows::core::{s, w};

use crate::nt_sys::{self, NtCpuSampler};
use crate::pdh_dxgi::{self, PdhCollector};
use crate::rules::RulesEngine;
use crate::windows_extra::{self, IconCache, NetSampler, ProcessQuickMeta};

pub struct TelemetryState {
    pub started_at: Instant,
    pub rules: RulesEngine,
    pub icons: IconCache,
    pub meta_dirty: AtomicBool,
    latest: RwLock<TelemetrySnapshot>,
    history: RwLock<VecDeque<PerfSample>>,
}

impl TelemetryState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            started_at: Instant::now(),
            rules: RulesEngine::new(),
            icons: IconCache::new(),
            meta_dirty: AtomicBool::new(false),
            latest: RwLock::new(TelemetrySnapshot::default()),
            history: RwLock::new(VecDeque::with_capacity(DEFAULT_HISTORY_CAPACITY)),
        })
    }

    pub fn invalidate_process_meta(&self) {
        self.meta_dirty.store(true, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        self.latest.read().expect("telemetry lock poisoned").clone()
    }

    pub fn process_name_map(&self) -> HashMap<u32, String> {
        let guard = self.latest.read().expect("telemetry lock poisoned");
        guard
            .processes
            .iter()
            .map(|p| (p.pid, p.name.clone()))
            .collect()
    }

    pub fn history(&self, max_samples: usize) -> Vec<PerfSample> {
        let guard = self.history.read().expect("history lock poisoned");
        let len = guard.len();
        let skip = len.saturating_sub(max_samples);
        guard.iter().skip(skip).cloned().collect()
    }

    fn update(&self, snapshot: TelemetrySnapshot) {
        {
            let mut hist = self.history.write().expect("history lock poisoned");
            if hist.len() >= DEFAULT_HISTORY_CAPACITY {
                hist.pop_front();
            }
            hist.push_back(snapshot.perf.clone());
        }
        let mut latest = self.latest.write().expect("telemetry lock poisoned");
        *latest = snapshot;
    }
}

pub fn spawn_collector(state: Arc<TelemetryState>) {
    std::thread::Builder::new()
        .name("marzanna-telemetry".to_string())
        .spawn(move || {
            let specs = nt_sys::query_static_system_specs();
            let mut cpu_sampler = NtCpuSampler::new(specs.logical_cores, specs.cpu_base_mhz);
            let mut pdh = PdhCollector::new();
            let mut net_sampler = NetSampler::new();

            let mut prev_procs: HashMap<u32, (i64, u64, u64, u64)> = HashMap::new();
            let mut meta_cache: HashMap<(u32, i64), ProcessQuickMeta> = HashMap::new();
            let mut last_tick = Instant::now();
            let mut tick_count: u64 = 0;

            // Warm up CPU + PDH + network baselines
            let _ = nt_sys::query_all_processes_nt().into_iter().for_each(|p| {
                prev_procs.insert(
                    p.pid,
                    (p.create_time, p.cpu_time_100ns, p.read_bytes, p.write_bytes),
                );
            });
            std::thread::sleep(Duration::from_millis(300));

            loop {
                let tick_start = Instant::now();
                let dt = tick_start.duration_since(last_tick).as_secs_f64().max(0.1);
                last_tick = tick_start;
                tick_count += 1;

                if state.meta_dirty.swap(false, Ordering::Relaxed) || (tick_count % 8) == 0 {
                    meta_cache.clear();
                }

                let timestamp_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);

                let pdh_sample = pdh.as_mut().map(|p| p.collect());
                let turbo_pct = pdh_sample.as_ref().and_then(|s| s.cpu_perf_pct);
                let (cpu_total_percent, cpu_per_core, cpu_freq_mhz, cpu_per_core_mhz) =
                    cpu_sampler.sample_cpu(turbo_pct);

                let (networks, net_rx_bytes_per_sec, net_tx_bytes_per_sec) = net_sampler.collect();
                let disks = windows_extra::collect_disks_win32();

                let gpus = if let Some(ref p) = pdh_sample {
                    pdh_dxgi::query_dxgi_gpus(&p.gpu_engines_by_luid, &p.gpu_mem_by_luid)
                } else {
                    pdh_dxgi::query_dxgi_gpus(&HashMap::new(), &HashMap::new())
                };

                let now_ft = current_filetime_i64();
                let raw_procs = nt_sys::query_all_processes_nt();
                let mut next_prev = HashMap::with_capacity(raw_procs.len());
                let mut alive_keys = HashMap::with_capacity(raw_procs.len());

                let logical_cores_f = specs.logical_cores.max(1) as f64;
                let mut processes = Vec::with_capacity(raw_procs.len());

                for rp in raw_procs {
                    if rp.pid == 0 {
                        // System Idle Process shouldn't skew process hogs list
                        continue;
                    }

                    let (cpu_percent, io_r_bps, io_w_bps) =
                        if let Some(&(p_ct, p_cpu, p_rd, p_wr)) = prev_procs.get(&rp.pid)
                            && p_ct == rp.create_time
                        {
                            let d_cpu_100ns = rp.cpu_time_100ns.saturating_sub(p_cpu) as f64;
                            let pct = (d_cpu_100ns / (dt * 10_000_000.0 * logical_cores_f)) * 100.0;
                            let dr = (rp.read_bytes.saturating_sub(p_rd) as f64 / dt).round() as u64;
                            let dw =
                                (rp.write_bytes.saturating_sub(p_wr) as f64 / dt).round() as u64;
                            (pct.clamp(0.0, 100.0) as f32, dr, dw)
                        } else {
                            (0.0, 0, 0)
                        };

                    next_prev.insert(
                        rp.pid,
                        (
                            rp.create_time,
                            rp.cpu_time_100ns,
                            rp.read_bytes,
                            rp.write_bytes,
                        ),
                    );

                    let key = (rp.pid, rp.create_time);
                    alive_keys.insert(key, ());
                    let meta = meta_cache
                        .entry(key)
                        .or_insert_with(|| windows_extra::query_process_quick_meta(rp.pid));

                    let run_time_secs = if rp.create_time > 0 && now_ft > rp.create_time {
                        ((now_ft - rp.create_time) / 10_000_000) as u64
                    } else {
                        0
                    };

                    processes.push(ProcessEntry {
                        pid: rp.pid,
                        parent_pid: rp.parent_pid,
                        name: rp.name,
                        exe_path: meta.exe_path.clone(),
                        cpu_percent,
                        memory_bytes: rp.working_set_bytes,
                        virtual_memory_bytes: rp.virtual_bytes,
                        private_bytes: rp.private_bytes,
                        disk_read_bytes: rp.read_bytes,
                        disk_write_bytes: rp.write_bytes,
                        io_read_bytes_per_sec: io_r_bps,
                        io_write_bytes_per_sec: io_w_bps,
                        status: if rp.is_suspended {
                            "Frozen".to_string()
                        } else {
                            "Running".to_string()
                        },
                        run_time_secs,
                        thread_count: rp.thread_count,
                        handle_count: rp.handle_count,
                        priority_label: meta.priority_label.clone(),
                        affinity_mask: meta.affinity_mask,
                        session_id: rp.session_id,
                        elevated: meta.elevated,
                        arch: meta.arch.clone(),
                    });
                }

                prev_procs = next_prev;
                meta_cache.retain(|k, _| alive_keys.contains_key(k));

                processes.sort_by(|a, b| {
                    b.cpu_percent
                        .partial_cmp(&a.cpu_percent)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then_with(|| b.memory_bytes.cmp(&a.memory_bytes))
                });

                let (disk_read_bytes_per_sec, disk_write_bytes_per_sec, disk_active_percent, thermal_c) =
                    if let Some(ref p) = pdh_sample {
                        (
                            p.disk_read_bps,
                            p.disk_write_bps,
                            p.disk_active_pct,
                            p.thermal_c,
                        )
                    } else {
                        (0, 0, 0.0, None)
                    };

                let mut perf = PerfSample {
                    timestamp_ms,
                    cpu_total_percent,
                    cpu_per_core,
                    cpu_freq_mhz,
                    cpu_per_core_mhz,
                    disk_read_bytes_per_sec,
                    disk_write_bytes_per_sec,
                    disk_active_percent,
                    net_rx_bytes_per_sec,
                    net_tx_bytes_per_sec,
                    gpus,
                    ..Default::default()
                };
                nt_sys::fill_memory_and_kernel_perf(&mut perf);

                let system_info = nt_sys::build_system_info(&specs, thermal_c);

                state.rules.evaluate(timestamp_ms, &processes);
                let recent_rule_events = state.rules.recent_events();

                state.update(TelemetrySnapshot {
                    timestamp_ms,
                    system_info,
                    perf,
                    processes,
                    disks,
                    networks,
                    recent_rule_events,
                });

                let elapsed = tick_start.elapsed();
                if let Some(remaining) = Duration::from_secs(1).checked_sub(elapsed) {
                    std::thread::sleep(remaining);
                }
            }
        })
        .expect("failed to spawn telemetry thread");
}

pub fn kill_process(pid: u32) -> Result<String, String> {
    windows_extra::kill_process_win32(pid)
}

pub fn suspend_process(pid: u32) -> Result<String, String> {
    nt_suspend_or_resume(pid, true)
}

pub fn resume_process(pid: u32) -> Result<String, String> {
    nt_suspend_or_resume(pid, false)
}

fn nt_suspend_or_resume(pid: u32, suspend: bool) -> Result<String, String> {
    if pid <= 4 {
        return Err("Refusing to suspend/resume critical Windows kernel process".to_string());
    }
    type NtProcFn = unsafe extern "system" fn(HANDLE) -> NTSTATUS;

    unsafe {
        let ntdll = GetModuleHandleW(w!("ntdll.dll"))
            .map_err(|e| format!("Failed to locate ntdll.dll: {e}"))?;
        let proc_name = if suspend {
            s!("NtSuspendProcess")
        } else {
            s!("NtResumeProcess")
        };
        let proc_addr = GetProcAddress(ntdll, proc_name)
            .ok_or_else(|| "Unable to resolve NtSuspend/ResumeProcess".to_string())?;
        let func: NtProcFn = std::mem::transmute(proc_addr);

        let handle = OpenProcess(PROCESS_SUSPEND_RESUME, false, pid)
            .map_err(|e| format!("OpenProcess failed for PID {pid}: {e}"))?;
        let status = func(handle);
        let _ = CloseHandle(handle);

        if status.is_ok() {
            let verb = if suspend { "Frozen" } else { "Thawed" };
            Ok(format!("{verb} process PID {pid}"))
        } else {
            Err(format!(
                "NTSTATUS 0x{:08X} while changing state of PID {pid}",
                status.0
            ))
        }
    }
}

fn current_filetime_i64() -> i64 {
    unsafe {
        let ft: FILETIME = GetSystemTimeAsFileTime();
        ((ft.dwHighDateTime as i64) << 32) | (ft.dwLowDateTime as i64)
    }
}
