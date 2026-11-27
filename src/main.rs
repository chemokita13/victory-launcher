mod hardware;
mod validator;
mod config;

fn main() {
    println!("=== VIctory Launcher & Manager ===");
    let sys = hardware::probe_system();
    println!("CPU: {} ({} núcleos) | AVX2: {}", sys.cpu_name, sys.cpu_cores, sys.has_avx2);
    println!("RAM: {:.1} GB (Disponible: {:.1} GB) | Commit: {:.1} GB", sys.total_ram_gb, sys.avail_ram_gb, sys.commit_limit_gb);
    println!("GPU: {} | VRAM: {:.1} GB", sys.gpu_name, sys.gpu_vram_gb);
    
    let settings = config::LauncherSettings::default();
    println!("Preset por defecto: {:?}", settings.profile);
    println!("Variables generadas: {} variables", settings.generate_env_vars().len());
}
