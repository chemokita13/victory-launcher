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

    // Query GPU info with true 64-bit VRAM and virtual display filter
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
        recommendations: vec!["Simulated environment for development.".into()],
    }
}

fn query_cpu_brand() -> String {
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
        use windows::Win32::Graphics::Dxgi::{
            CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
        };

        unsafe {
            if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
                let mut best_name = String::new();
                let mut best_vram_bytes: usize = 0;
                let mut adapter_index = 0;

                while let Ok(adapter) = factory.EnumAdapters1(adapter_index) {
                    adapter_index += 1;
                    if let Ok(desc) = adapter.GetDesc1() {
                        // Skip software renderers (Microsoft Basic Render Driver, etc.)
                        if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
                            continue;
                        }

                        let raw_name = String::from_utf16_lossy(&desc.Description);
                        let name = raw_name.trim_matches('\0').trim().to_string();

                        // Filter out virtual/remote display adapters (Parsec, Virtual, RDP)
                        let lower = name.to_lowercase();
                        if lower.contains("parsec")
                            || lower.contains("virtual")
                            || lower.contains("remote")
                            || lower.contains("basic")
                            || lower.contains("miracast")
                        {
                            continue;
                        }

                        let vram = desc.DedicatedVideoMemory;
                        if vram > best_vram_bytes {
                            best_vram_bytes = vram;
                            best_name = name;
                        }
                    }
                }

                if !best_name.is_empty() && best_vram_bytes > 0 {
                    let vram_gb = best_vram_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                    return (best_name, vram_gb);
                }
            }
        }
    }
    ("DirectX 12 Compatible GPU".into(), 16.0)
}


