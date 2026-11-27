mod hardware;
mod validator;
mod config;
mod server;

fn main() {
    println!("========================================================");
    println!("           ⚡ VIctory Launcher & Manager ⚡             ");
    println!("========================================================");
    
    // Quick hardware probe for CLI logs
    let sys = hardware::probe_system();
    println!("  CPU: {} ({} núcleos) | AVX2: {}", sys.cpu_name, sys.cpu_cores, sys.has_avx2);
    println!("  RAM: {:.1} GB (Disponible: {:.1} GB) | Commit: {:.1} GB", sys.total_ram_gb, sys.avail_ram_gb, sys.commit_limit_gb);
    println!("  GPU: {} | VRAM: {:.1} GB", sys.gpu_name, sys.gpu_vram_gb);
    println!("--------------------------------------------------------");
    println!("Iniciando interfaz gráfica de escritorio...");

    if let Err(e) = server::start_server_and_open_gui() {
        eprintln!("Error al iniciar el servidor GUI: {}", e);
    }
}
