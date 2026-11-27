use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use crate::{hardware, validator};

const HTML_CONTENT: &str = include_str!("web/index.html");

pub fn start_server_and_open_gui() -> Result<(), Box<dyn std::error::Error>> {
    let port = 4242;
    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr)?;
    println!(" Servidor VIctory Launcher activo en http://{}", addr);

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
    let mut buffer = [0u8; 4096];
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
    let path = parts[1];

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
    } else if method == "POST" && path == "/api/validate" {
        let body = extract_body(&request);
        let path_str = extract_json_field(&body, "path").unwrap_or_default();
        let report = validator::validate_dump_directory(Path::new(&path_str));

        let json = format!(
            "{{\n  \"is_valid\": {},\n  \"title_id\": {},\n  \"display_name\": {},\n  \"executable_name\": {},\n  \"companion_dlls_count\": {},\n  \"status_message\": \"{}\"\n}}",
            report.is_valid,
            report.title_id.map(|s| format!("\"{}\"", s)).unwrap_or_else(|| "null".into()),
            report.display_name.map(|s| format!("\"{}\"", s)).unwrap_or_else(|| "null".into()),
            report.executable_name.map(|s| format!("\"{}\"", s)).unwrap_or_else(|| "null".into()),
            report.companion_dlls_count,
            report.status_message.replace('"', "\\\"")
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
                return Some(inner[..end].to_string());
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

        // Fallback: open default browser
        let _ = Command::new("cmd")
            .args(["/c", "start", url])
            .spawn();
    }
}
