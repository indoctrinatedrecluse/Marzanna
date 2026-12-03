use std::collections::HashMap;

use marzanna_protocol::GpuSample;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
    DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter1,
    IDXGIAdapter3, IDXGIFactory1,
};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhGetFormattedCounterValue, PdhOpenQueryW,
};
use windows::core::{Interface, PCWSTR, w};

pub struct PdhSample {
    pub cpu_perf_pct: Option<f32>,
    pub disk_read_bps: u64,
    pub disk_write_bps: u64,
    pub disk_active_pct: f32,
    pub thermal_c: Option<f32>,
    pub gpu_engines_by_luid: HashMap<String, GpuEngineLoads>,
    pub gpu_mem_by_luid: HashMap<String, (u64, u64)>,
}

#[derive(Default, Clone, Copy)]
pub struct GpuEngineLoads {
    pub eng_3d: f32,
    pub eng_copy: f32,
    pub eng_video: f32,
    pub max_any: f32,
}

pub struct PdhCollector {
    query: PDH_HQUERY,
    cpu_perf_counter: PDH_HCOUNTER,
    disk_read_counter: PDH_HCOUNTER,
    disk_write_counter: PDH_HCOUNTER,
    disk_time_counter: PDH_HCOUNTER,
    gpu_engine_counter: PDH_HCOUNTER,
    gpu_ded_mem_counter: PDH_HCOUNTER,
    gpu_shr_mem_counter: PDH_HCOUNTER,
    thermal_counter: PDH_HCOUNTER,
    has_baseline: bool,
}

impl PdhCollector {
    pub fn new() -> Option<Self> {
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }

            let cpu_perf_counter = add_counter(
                query,
                w!(r"\Processor Information(_Total)\% Processor Performance"),
            );
            let disk_read_counter =
                add_counter(query, w!(r"\PhysicalDisk(_Total)\Disk Read Bytes/sec"));
            let disk_write_counter =
                add_counter(query, w!(r"\PhysicalDisk(_Total)\Disk Write Bytes/sec"));
            let disk_time_counter =
                add_counter(query, w!(r"\PhysicalDisk(_Total)\% Disk Time"));
            let gpu_engine_counter =
                add_counter(query, w!(r"\GPU Engine(*)\Utilization Percentage"));
            let gpu_ded_mem_counter =
                add_counter(query, w!(r"\GPU Adapter Memory(*)\Dedicated Usage"));
            let gpu_shr_mem_counter =
                add_counter(query, w!(r"\GPU Adapter Memory(*)\Shared Usage"));
            let thermal_counter =
                add_counter(query, w!(r"\Thermal Zone Information(*)\Temperature"));

            let _ = PdhCollectQueryData(query);
            Some(Self {
                query,
                cpu_perf_counter,
                disk_read_counter,
                disk_write_counter,
                disk_time_counter,
                gpu_engine_counter,
                gpu_ded_mem_counter,
                gpu_shr_mem_counter,
                thermal_counter,
                has_baseline: true,
            })
        }
    }

    pub fn collect(&mut self) -> PdhSample {
        let mut out = PdhSample {
            cpu_perf_pct: None,
            disk_read_bps: 0,
            disk_write_bps: 0,
            disk_active_pct: 0.0,
            thermal_c: None,
            gpu_engines_by_luid: HashMap::new(),
            gpu_mem_by_luid: HashMap::new(),
        };

        unsafe {
            if PdhCollectQueryData(self.query) != 0 || !self.has_baseline {
                self.has_baseline = true;
                return out;
            }

            out.cpu_perf_pct = read_double(self.cpu_perf_counter).map(|v| v as f32);
            out.disk_read_bps = read_double(self.disk_read_counter)
                .map(|v| v.max(0.0) as u64)
                .unwrap_or(0);
            out.disk_write_bps = read_double(self.disk_write_counter)
                .map(|v| v.max(0.0) as u64)
                .unwrap_or(0);
            out.disk_active_pct = read_double(self.disk_time_counter)
                .map(|v| (v as f32).clamp(0.0, 100.0))
                .unwrap_or(0.0);

            if !self.thermal_counter.is_invalid() {
                let temps = read_double_array(self.thermal_counter);
                let max_c = temps
                    .into_iter()
                    .filter_map(|(_, val)| {
                        // Windows ACPI thermal zone reports Kelvin (or 0.1K in some drivers)
                        let c = if val > 1000.0 {
                            (val / 10.0) - 273.15
                        } else {
                            val - 273.15
                        };
                        if (-20.0..=150.0).contains(&c) {
                            Some(c as f32)
                        } else {
                            None
                        }
                    })
                    .fold(None, |acc: Option<f32>, x| {
                        Some(acc.map_or(x, |m| m.max(x)))
                    });
                out.thermal_c = max_c;
            }

            if !self.gpu_engine_counter.is_invalid() {
                let items = read_double_array(self.gpu_engine_counter);
                // Sum per (luid, engtype) across PIDs, then take max engine load per LUID
                let mut by_luid_type: HashMap<(String, String), f32> = HashMap::new();
                for (name, val) in items {
                    if val <= 0.001 {
                        continue;
                    }
                    if let Some((luid, eng_type)) = parse_gpu_engine_instance(&name) {
                        *by_luid_type.entry((luid, eng_type)).or_insert(0.0) += val as f32;
                    }
                }
                for ((luid, eng_type), total) in by_luid_type {
                    let clamped = total.clamp(0.0, 100.0);
                    let entry = out.gpu_engines_by_luid.entry(luid).or_default();
                    entry.max_any = entry.max_any.max(clamped);
                    if eng_type.eq_ignore_ascii_case("3D") {
                        entry.eng_3d = entry.eng_3d.max(clamped);
                    } else if eng_type.eq_ignore_ascii_case("Copy") {
                        entry.eng_copy = entry.eng_copy.max(clamped);
                    } else if eng_type.to_ascii_lowercase().contains("video") {
                        entry.eng_video = entry.eng_video.max(clamped);
                    }
                }
            }
            if !self.gpu_ded_mem_counter.is_invalid() {
                for (name, val) in read_double_array(self.gpu_ded_mem_counter) {
                    if let Some(luid) = parse_luid_from_instance(&name) {
                        out.gpu_mem_by_luid.entry(luid).or_insert((0, 0)).0 += val.max(0.0) as u64;
                    }
                }
            }
            if !self.gpu_shr_mem_counter.is_invalid() {
                for (name, val) in read_double_array(self.gpu_shr_mem_counter) {
                    if let Some(luid) = parse_luid_from_instance(&name) {
                        out.gpu_mem_by_luid.entry(luid).or_insert((0, 0)).1 += val.max(0.0) as u64;
                    }
                }
            }
        }

        out
    }
}

impl Drop for PdhCollector {
    fn drop(&mut self) {
        if !self.query.is_invalid() {
            unsafe {
                let _ = PdhCloseQuery(self.query);
            }
        }
    }
}

pub fn query_dxgi_gpus(
    engines: &HashMap<String, GpuEngineLoads>,
    mem_by_luid: &HashMap<String, (u64, u64)>,
) -> Vec<GpuSample> {
    let mut gpus = Vec::new();
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else {
            return gpus;
        };

        let mut idx = 0u32;
        while let Ok(adapter) = factory.EnumAdapters1(idx) {
            idx += 1;
            let Ok(desc) = adapter.GetDesc1() else {
                continue;
            };
            if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                continue;
            }

            let name = String::from_utf16_lossy(
                &desc.Description[..desc
                    .Description
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(desc.Description.len())],
            )
            .trim()
            .to_string();

            let vendor = match desc.VendorId {
                0x10DE => "NVIDIA",
                0x1002 => "AMD",
                0x8086 => "Intel",
                0x1414 => "Microsoft",
                _ => "Unknown",
            }
            .to_string();

            let luid_key = format!(
                "0x{:08x}_0x{:08x}",
                desc.AdapterLuid.HighPart as u32, desc.AdapterLuid.LowPart
            );
            let pci_str = format!(
                "LUID {:08X}:{:08X}",
                desc.AdapterLuid.HighPart as u32, desc.AdapterLuid.LowPart
            );

            let (dxgi_local, dxgi_shared) = query_adapter_vram(&adapter);
            let (pdh_local, pdh_shared) = mem_by_luid.get(&luid_key).copied().unwrap_or((0, 0));
            let mem_used = Some(pdh_local.max(dxgi_local.unwrap_or(0)));
            let shared_used = Some(pdh_shared.max(dxgi_shared.unwrap_or(0)));
            let load = engines.get(&luid_key).copied().unwrap_or_default();

            gpus.push(GpuSample {
                name,
                vendor,
                pci: pci_str,
                utilization_percent: Some(load.max_any),
                memory_used_bytes: mem_used,
                memory_total_bytes: Some(desc.DedicatedVideoMemory as u64),
                shared_used_bytes: shared_used,
                shared_total_bytes: Some(desc.SharedSystemMemory as u64),
                engine_3d_percent: Some(load.eng_3d),
                engine_copy_percent: Some(load.eng_copy),
                engine_video_percent: Some(load.eng_video),
                temperature_c: None,
            });
        }
    }
    gpus
}

unsafe fn query_adapter_vram(adapter: &IDXGIAdapter1) -> (Option<u64>, Option<u64>) {
    let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() else {
        return (None, None);
    };
    let mut local_info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
    let local_used = unsafe {
        if adapter3
            .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut local_info)
            .is_ok()
        {
            Some(local_info.CurrentUsage)
        } else {
            None
        }
    };
    let mut non_local_info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
    let shared_used = unsafe {
        if adapter3
            .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &mut non_local_info)
            .is_ok()
        {
            Some(non_local_info.CurrentUsage)
        } else {
            None
        }
    };
    (local_used, shared_used)
}

fn parse_luid_from_instance(instance: &str) -> Option<String> {
    let lower = instance.to_ascii_lowercase();
    let luid_pos = lower.find("luid_")?;
    let after_luid = &lower[luid_pos + 5..];
    let phys_pos = after_luid.find("_phys_")?;
    Some(after_luid[..phys_pos].to_string())
}

fn parse_gpu_engine_instance(instance: &str) -> Option<(String, String)> {
    // Format: pid_1234_luid_0x00000000_0x00012345_phys_0_eng_0_engtype_3D
    let lower = instance.to_ascii_lowercase();
    let luid_pos = lower.find("luid_")?;
    let after_luid = &lower[luid_pos + 5..];
    let phys_pos = after_luid.find("_phys_")?;
    let luid = after_luid[..phys_pos].to_string();

    let engtype_pos = lower.find("engtype_")?;
    let eng_type = instance[engtype_pos + 8..].to_string();
    Some((luid, eng_type))
}

unsafe fn add_counter(query: PDH_HQUERY, path: PCWSTR) -> PDH_HCOUNTER {
    let mut counter = PDH_HCOUNTER::default();
    let status = unsafe { PdhAddEnglishCounterW(query, path, 0, &mut counter) };
    if status == 0 {
        counter
    } else {
        PDH_HCOUNTER::default()
    }
}

unsafe fn read_double(counter: PDH_HCOUNTER) -> Option<f64> {
    if counter.is_invalid() {
        return None;
    }
    let mut val = PDH_FMT_COUNTERVALUE::default();
    let status = unsafe { PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut val) };
    if status == 0 {
        Some(unsafe { val.Anonymous.doubleValue })
    } else {
        None
    }
}

unsafe fn read_double_array(counter: PDH_HCOUNTER) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    if counter.is_invalid() {
        return out;
    }
    let mut buf_size = 0u32;
    let mut item_count = 0u32;
    let _ = unsafe {
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut buf_size, &mut item_count, None)
    };
    if buf_size == 0 {
        return out;
    }

    let mut buf = vec![0u8; buf_size as usize];
    let status = unsafe {
        PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_DOUBLE,
            &mut buf_size,
            &mut item_count,
            Some(buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W),
        )
    };
    if status != 0 {
        return out;
    }

    let items = unsafe {
        std::slice::from_raw_parts(
            buf.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W,
            item_count as usize,
        )
    };
    for item in items {
        if item.szName.is_null() {
            continue;
        }
        let name = unsafe { item.szName.to_string().unwrap_or_default() };
        let val = unsafe { item.FmtValue.Anonymous.doubleValue };
        out.push((name, val));
    }
    out
}
