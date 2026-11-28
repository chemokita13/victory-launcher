mod hardware;
mod validator;
mod config;
mod launcher;
mod server;

fn main() {
    println!("========================================================");
    println!("           ⚡ VIctory Launcher & Manager ⚡             ");
    println!("========================================================");
    
    // Quick hardware probe for CLI logs
    let sys = hardware::probe_system();
    println!("  CPU: {} ({} cores) | AVX2: {}", sys.cpu_name, sys.cpu_cores, sys.has_avx2);
    println!("  RAM: {:.1} GB (Available: {:.1} GB) | Commit: {:.1} GB", sys.total_ram_gb, sys.avail_ram_gb, sys.commit_limit_gb);
    println!("  GPU: {} | VRAM: {:.1} GB", sys.gpu_name, sys.gpu_vram_gb);
    println!("--------------------------------------------------------");

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--probe" || a == "-p") {
        return;
    }

    println!("Launching desktop GUI manager...");

    if let Err(e) = server::start_server_and_open_gui() {
        eprintln!("Error starting GUI server: {}", e);
    }
}
