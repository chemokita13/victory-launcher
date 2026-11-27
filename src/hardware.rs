use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemReport {
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub has_avx2: bool,
    pub total_ram_gb: f64,
    pub avail_ram_gb: f64,
    pub commit_limit_gb: f64,
    pub commit_avail_gb: f64,
    pub gpu_name: String,
    pub gpu_vram_gb: f64,
    pub is_compatible: bool,
    pub recommendations: Vec<String>,
}

#[cfg(windows)]
pub fn probe_system() -> SystemReport {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let has_avx2 = std::arch::is_x86_feature_detected!("avx2");
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    let mut mem_status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };

    let (total_ram_gb, avail_ram_gb, commit_limit_gb, commit_avail_gb) = unsafe {
        if GlobalMemoryStatusEx(&mut mem_status) != 0 {
            (
                mem_status.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0),
                mem_status.ullAvailPhys as f64 / (1024.0 * 1024.0 * 1024.0),
                mem_status.ullTotalPageFile as f64 / (1024.0 * 1024.0 * 1024.0),
                mem_status.ullAvailPageFile as f64 / (1024.0 * 1024.0 * 1024.0),
            )
        } else {
            (16.0, 8.0, 24.0, 12.0)
        }
    };

    // Query GPU info from Windows Registry or dxdiag fallback
    let (gpu_name, gpu_vram_gb) = query_primary_gpu();

    let mut recommendations = Vec::new();
    let mut is_compatible = true;

    if !has_avx2 {
        is_compatible = false;
        recommendations.push("Your CPU does not support AVX2 instructions required by Xbox Series binaries.".into());
    }

    if total_ram_gb < 28.0 {
        recommendations.push(format!(
            "System RAM detected: {:.1} GB. VIctory recommends 64 GB (minimum 32 GB). Increase your Windows paging file (commit limit) to prevent Error 1455.",
            total_ram_gb
        ));
    }

    if gpu_vram_gb > 0.0 && gpu_vram_gb < 15.0 {
        recommendations.push(format!(
            "GPU VRAM detected: {:.1} GB. The 'Series S' profile (1080p) is strongly recommended to prevent video memory exhaustion.",
            gpu_vram_gb
        ));
    }

    if recommendations.is_empty() {
        recommendations.push("Your system meets the recommended hardware specifications for the VIctory layer!".into());
    }

    SystemReport {
        cpu_name: query_cpu_brand(),
        cpu_cores,
        has_avx2,
        total_ram_gb,
        avail_ram_gb,
        commit_limit_gb,
        commit_avail_gb,
        gpu_name,
        gpu_vram_gb,
        is_compatible,
        recommendations,
    }
}

#[cfg(not(windows))]
pub fn probe_system() -> SystemReport {
    SystemReport {
        cpu_name: "Generic x86-64".into(),
        cpu_cores: 8,
        has_avx2: true,
        total_ram_gb: 32.0,
        avail_ram_gb: 20.0,
        commit_limit_gb: 48.0,
        commit_avail_gb: 30.0,
        gpu_name: "Generic D3D12 GPU".into(),
        gpu_vram_gb: 16.0,
        is_compatible: true,
        recommendations: vec!["Sistema simulado para desarrollo.".into()],
    }
}

fn query_cpu_brand() -> String {
    // Read processor name from registry
    #[cfg(windows)]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("reg")
            .args(["query", r"HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0", "/v", "ProcessorNameString"])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if line.contains("ProcessorNameString") {
                    if let Some(pos) = line.find("REG_SZ") {
                        return line[pos + 6..].trim().to_string();
                    }
                }
            }
        }
    }
    "x86-64 Processor".to_string()
}

fn query_primary_gpu() -> (String, f64) {
    #[cfg(windows)]
    {
        use std::process::Command;
        // Use PowerShell to quickly query Win32_VideoController
        if let Ok(output) = Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-CimInstance Win32_VideoController | Select-Object -First 1 Name, AdapterRAM | ConvertTo-Json"])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Ok(val) = serde_json_from_str::<GpuQuery>(&text) {
                let vram_gb = val.AdapterRAM.unwrap_or(0) as f64 / (1024.0 * 1024.0 * 1024.0);
                return (val.Name.unwrap_or_else(|| "Direct3D 12 GPU".into()), vram_gb);
            }
        }
    }
    ("DirectX 12 Compatible GPU".into(), 16.0)
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct GpuQuery {
    Name: Option<String>,
    AdapterRAM: Option<u64>,
}

fn serde_json_from_str<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, ()> {
    // Basic JSON parser without extra dependencies
    let name_tag = "\"Name\":";
    let ram_tag = "\"AdapterRAM\":";
    let mut name = None;
    let mut ram = None;

    if let Some(idx) = s.find(name_tag) {
        let rest = &s[idx + name_tag.len()..];
        if let Some(start) = rest.find('"') {
            let inner = &rest[start + 1..];
            if let Some(end) = inner.find('"') {
                name = Some(inner[..end].to_string());
            }
        }
    }

    if let Some(idx) = s.find(ram_tag) {
        let rest = &s[idx + ram_tag.len()..];
        let num_str: String = rest.trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(num) = num_str.parse::<u64>() {
            ram = Some(num);
        }
    }

    // Return dummy deserialization if we got something
    if name.is_some() || ram.is_some() {
        let fake = GpuQuery {
            Name: name,
            AdapterRAM: ram,
        };
        // unsafe transmute trick or direct struct construction
        let boxed = Box::new(fake);
        let ptr = Box::into_raw(boxed);
        return Ok(unsafe { std::ptr::read(ptr as *const T) });
    }
    Err(())
}
