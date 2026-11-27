use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use crate::{config, hardware, launcher, validator};

const HTML_CONTENT: &str = include_str!("web/index.html");

pub fn start_server_and_open_gui() -> Result<(), Box<dyn std::error::Error>> {
    let port = 4242;
    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr)?;
    println!(" VIctory Launcher server active at http://{}", addr);

    let victory_status = match launcher::find_victory_executable() {
        Some(p) => format!("Found at {}", p.display()),
        None => "NOT FOUND (Place victory.exe in the launcher folder)".to_string(),
    };
    println!(" Core engine (victory.exe): {}", victory_status);

    // Launch standalone desktop window in separate thread
    let url = format!("http://{}", addr);
    thread::spawn(move || {
        thread::sleep(std::time::Duration::from_millis(300));
        open_desktop_window(&url);
    });

    let running = Arc::new(AtomicBool::new(true));

    for stream in listener.incoming() {
        if !running.load(Ordering::SeqCst) {
            break;
        }
        if let Ok(stream) = stream {
            let running_clone = running.clone();
            thread::spawn(move || {
                handle_client(stream, running_clone);
            });
        }
    }

    Ok(())
}

fn handle_client(mut stream: TcpStream, _running: Arc<AtomicBool>) {
    let mut buffer = [0u8; 8192];
    let bytes_read = match stream.read(&mut buffer) {
        Ok(n) => n,
        Err(_) => return,
    };

    let request = String::from_utf8_lossy(&buffer[..bytes_read]);
    let first_line = request.lines().next().unwrap_or("");
    let parts: Vec<&str> = first_line.split_whitespace().collect();

    if parts.len() < 2 {
        return;
    }

    let method = parts[0];
    let full_path = parts[1];
    let (path, query) = match full_path.split_once('?') {
        Some((p, q)) => (p, q),
        None => (full_path, ""),
    };

    if method == "GET" && (path == "/" || path == "/index.html") {
        send_response(&mut stream, 200, "text/html; charset=utf-8", HTML_CONTENT.as_bytes());
    } else if method == "GET" && path == "/api/system" {
        let sys = hardware::probe_system();
        let json = format!(
            "{{\n  \"cpu_name\": \"{}\",\n  \"cpu_cores\": {},\n  \"has_avx2\": {},\n  \"total_ram_gb\": {:.2},\n  \"avail_ram_gb\": {:.2},\n  \"commit_limit_gb\": {:.2},\n  \"gpu_name\": \"{}\",\n  \"gpu_vram_gb\": {:.2},\n  \"is_compatible\": {},\n  \"recommendations\": [{}]\n}}",
            sys.cpu_name.replace('"', "\\\""),
            sys.cpu_cores,
            sys.has_avx2,
            sys.total_ram_gb,
            sys.avail_ram_gb,
            sys.commit_limit_gb,
            sys.gpu_name.replace('"', "\\\""),
            sys.gpu_vram_gb,
            sys.is_compatible,
            sys.recommendations.iter().map(|r| format!("\"{}\"", r.replace('"', "\\\""))).collect::<Vec<_>>().join(", ")
        );
        send_response(&mut stream, 200, "application/json", json.as_bytes());
    } else if method == "GET" && path == "/api/engine" {
        let engine = launcher::find_victory_executable();
        let json = format!(
            "{{\n  \"found\": {},\n  \"path\": {}\n}}",
            engine.is_some(),
            engine.map(|p| format!("\"{}\"", p.display().to_string().replace('\\', "\\\\"))).unwrap_or_else(|| "null".into())
        );
        send_response(&mut stream, 200, "application/json", json.as_bytes());
    } else if method == "POST" && path == "/api/validate" {
        let body = extract_body(&request);
        let path_str = extract_json_field(&body, "path").unwrap_or_default();
        let report = validator::validate_dump_directory(Path::new(&path_str));

        let json = format!(
            "{{\n  \"is_valid\": {},\n  \"title_id\": {},\n  \"display_name\": {},\n  \"executable_name\": {},\n  \"executable_path\": {},\n  \"companion_dlls_count\": {},\n  \"status_message\": \"{}\"\n}}",
            report.is_valid,
            report.title_id.map(|s| format!("\"{}\"", s)).unwrap_or_else(|| "null".into()),
            report.display_name.map(|s| format!("\"{}\"", s)).unwrap_or_else(|| "null".into()),
            report.executable_name.map(|s| format!("\"{}\"", s)).unwrap_or_else(|| "null".into()),
            report.executable_path.map(|s| format!("\"{}\"", s.replace('\\', "\\\\"))).unwrap_or_else(|| "null".into()),
            report.companion_dlls_count,
            report.status_message.replace('"', "\\\"")
        );
        send_response(&mut stream, 200, "application/json", json.as_bytes());
    } else if method == "POST" && path == "/api/launch" {
        let body = extract_body(&request);
        let game_dir = extract_json_field(&body, "game_dir").unwrap_or_default();
        let executable_path = extract_json_field(&body, "executable_path").unwrap_or_default();
        let profile = extract_json_field(&body, "profile").unwrap_or_else(|| "SeriesS".into());

        let mut settings = config::LauncherSettings::default();
        settings.game_dir = game_dir.clone();
        if profile.contains("SeriesX") {
            settings.profile = config::GraphicProfile::SeriesXBalanced;
        } else if profile.contains("RayTracing") {
            settings.profile = config::GraphicProfile::RayTracingUltra;
            settings.enable_ray_tracing = true;
        } else {
            settings.profile = config::GraphicProfile::SeriesS;
        }

        let env_vars = settings.generate_env_vars();
        match launcher::launch_game(&game_dir, &executable_path, &profile, env_vars) {
            Ok(msg) => {
                let json = format!("{{\"success\": true, \"message\": \"{}\"}}", msg);
                send_response(&mut stream, 200, "application/json", json.as_bytes());
            }
            Err(err) => {
                let json = format!("{{\"success\": false, \"message\": \"{}\"}}", err.replace('\n', "\\n").replace('"', "\\\""));
                send_response(&mut stream, 200, "application/json", json.as_bytes());
            }
        }
    } else if method == "POST" && path == "/api/stop" {
        match launcher::stop_game() {
            Ok(_) => send_response(&mut stream, 200, "application/json", b"{\"success\": true}"),
            Err(e) => {
                let json = format!("{{\"success\": false, \"message\": \"{}\"}}", e);
                send_response(&mut stream, 200, "application/json", json.as_bytes());
            }
        }
    } else if method == "GET" && path == "/api/logs" {
        let after_idx = extract_query_param(query, "after")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let (logs, total, is_running) = launcher::get_logs(after_idx);

        let lines_json = logs.iter()
            .map(|l| format!("\"{}\"", l.replace('\\', "\\\\").replace('"', "\\\"").replace('\r', "").replace('\n', " ")))
            .collect::<Vec<_>>()
            .join(", ");

        let json = format!(
            "{{\n  \"logs\": [{}],\n  \"next_index\": {},\n  \"is_running\": {}\n}}",
            lines_json, total, is_running
        );
        send_response(&mut stream, 200, "application/json", json.as_bytes());
    } else {
        send_response(&mut stream, 404, "text/plain", b"Not Found");
    }
}

fn send_response(stream: &mut TcpStream, status_code: u16, content_type: &str, body: &[u8]) {
    let status_text = match status_code {
        200 => "OK",
        404 => "Not Found",
        _ => "Error",
    };

    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        status_code, status_text, content_type, body.len()
    );

    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn extract_body(request: &str) -> String {
    if let Some(pos) = request.find("\r\n\r\n") {
        request[pos + 4..].to_string()
    } else {
        String::new()
    }
}

fn extract_json_field(json: &str, field: &str) -> Option<String> {
    let pattern = format!("\"{}\":", field);
    if let Some(pos) = json.find(&pattern) {
        let rest = &json[pos + pattern.len()..];
        if let Some(start) = rest.find('"') {
            let inner = &rest[start + 1..];
            if let Some(end) = inner.find('"') {
                return Some(inner[..end].replace("\\\\", "\\").to_string());
            }
        }
    }
    None
}

fn extract_query_param(query: &str, param: &str) -> Option<String> {
    for part in query.split('&') {
        if let Some((k, v)) = part.split_once('=') {
            if k == param {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn open_desktop_window(url: &str) {
    #[cfg(windows)]
    {
        use std::process::Command;
        let edge_candidates = [
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        ];

        for candidate in edge_candidates {
            if Path::new(candidate).exists() {
                let _ = Command::new(candidate)
                    .args([
                        &format!("--app={}", url),
                        "--window-size=1240,840",
                        "--title=VIctory Launcher",
                    ])
                    .spawn();
                return;
            }
        }

        let _ = Command::new("cmd")
            .args(["/c", "start", url])
            .spawn();
    }
}
