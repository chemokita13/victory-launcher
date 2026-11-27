mod hardware;
mod validator;

fn main() {
    println!("=== VIctory Launcher & Manager ===");
    let sys = hardware::probe_system();
    println!("CPU: {} ({} núcleos) | AVX2: {}", sys.cpu_name, sys.cpu_cores, sys.has_avx2);
    println!("RAM: {:.1} GB (Disponible: {:.1} GB) | Commit: {:.1} GB", sys.total_ram_gb, sys.avail_ram_gb, sys.commit_limit_gb);
    println!("GPU: {} | VRAM: {:.1} GB", sys.gpu_name, sys.gpu_vram_gb);
    println!("Recomendaciones:");
    for r in &sys.recommendations {
        println!("  - {}", r);
    }
}
