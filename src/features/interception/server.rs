//! Servidor HTTP local de intercepción para la extensión de navegador y Aurora Synapse (`InterceptionServer.kt`).
//! Escucha en `18274` (producción) o `18284` (desarrollo).

use crate::features::downloads::models::{APP_VERSION, DownloadHistoryItem, current_time_millis};
use crate::platform::settings::{
    default_destination, load_history, preferred_cookies_dir, save_history,
};
use crate::platform::single_instance::is_dev_mode;
use crate::features::synapse::protocol::{SynapseAction, SynapseUriParser};
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::Sender;
use std::thread;

const SERVER_PORT_PROD: u16 = 18274;
const SERVER_PORT_DEV: u16 = 18284;

#[derive(Clone, Debug)]
pub enum InterceptionEvent {
    UrlReceived(String),
    CookiesSynced(String),
    HistoryAdded(DownloadHistoryItem),
    FocusRequested,
}

pub fn server_port() -> u16 {
    if is_dev_mode() {
        SERVER_PORT_DEV
    } else {
        SERVER_PORT_PROD
    }
}

pub fn start_interception_server(sender: Sender<InterceptionEvent>, last_dest: String) {
    thread::spawn(move || {
        let port = server_port();
        let listener = TcpListener::bind(format!("0.0.0.0:{port}"))
            .or_else(|_| TcpListener::bind(format!("127.0.0.1:{port}")));
        let Ok(listener) = listener else {
            return;
        };

        for stream in listener.incoming().flatten() {
            let tx = sender.clone();
            let dest = last_dest.clone();
            thread::spawn(move || {
                handle_connection(stream, tx, &dest);
            });
        }
    });
}

fn handle_connection(mut stream: TcpStream, sender: Sender<InterceptionEvent>, last_dest: &str) {
    let Ok(cloned) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(cloned);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() || request_line.trim().is_empty() {
        return;
    }
    let parts: Vec<&str> = request_line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0].to_ascii_uppercase();
    let full_target = parts[1];
    let (path, raw_query) = match full_target.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (full_target, None),
    };

    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if method == "OPTIONS" {
        let _ = write_http_response(&mut stream, 204, "");
        return;
    }

    let mut body_bytes = vec![0u8; content_length.min(10 * 1024 * 1024)];
    if content_length > 0 {
        let _ = reader.read_exact(&mut body_bytes);
    }
    let body = String::from_utf8_lossy(&body_bytes).to_string();

    match path {
        "/status" => {
            let json = format!(
                "{{\"status\":\"online\",\"version\":\"{APP_VERSION}\",\"protocol\":\"aurora-synapse\",\"app\":\"GalleryDL-GUI\"}}"
            );
            let _ = write_http_response(&mut stream, 200, &json);
        }
        "/synapse" => {
            let action = match method.as_str() {
                "POST" => SynapseUriParser::parse(Some(&body)),
                "GET" => {
                    let q = raw_query.unwrap_or("");
                    SynapseUriParser::parse(Some(&format!("gallerydl://download?{q}")))
                }
                _ => None,
            };
            match action {
                Some(SynapseAction::Download { url, .. }) => {
                    let _ = sender.send(InterceptionEvent::UrlReceived(url.clone()));
                    let _ = write_http_response(
                        &mut stream,
                        200,
                        &format!("{{\"status\":\"ok\",\"action\":\"download\",\"url\":\"{url}\"}}"),
                    );
                }
                Some(SynapseAction::Enqueue { url, .. }) => {
                    let _ = sender.send(InterceptionEvent::UrlReceived(url.clone()));
                    let _ = write_http_response(
                        &mut stream,
                        200,
                        &format!("{{\"status\":\"ok\",\"action\":\"enqueue\",\"url\":\"{url}\"}}"),
                    );
                }
                Some(SynapseAction::Focus) => {
                    let _ = sender.send(InterceptionEvent::FocusRequested);
                    let _ = write_http_response(
                        &mut stream,
                        200,
                        "{\"status\":\"ok\",\"action\":\"focus\"}",
                    );
                }
                Some(SynapseAction::OpenFolder { .. }) => {
                    let _ = sender.send(InterceptionEvent::FocusRequested);
                    let _ = write_http_response(
                        &mut stream,
                        200,
                        "{\"status\":\"ok\",\"action\":\"open_folder\"}",
                    );
                }
                None => {
                    let _ = write_http_response(
                        &mut stream,
                        400,
                        "{\"error\":\"Invalid Synapse action or missing url parameter\"}",
                    );
                }
            }
        }
        "/download" | "/enqueue" => {
            if method != "POST" {
                let _ = write_http_response(&mut stream, 405, "");
                return;
            }
            let url = serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|v| v.get("url").and_then(Value::as_str).map(String::from));
            if let Some(url) = url {
                let _ = sender.send(InterceptionEvent::UrlReceived(url.clone()));
                let _ = write_http_response(
                    &mut stream,
                    200,
                    &format!("{{\"status\":\"queued\",\"url\":\"{url}\"}}"),
                );
            } else {
                let _ = write_http_response(
                    &mut stream,
                    400,
                    "{\"error\":\"Missing url parameter\"}",
                );
            }
        }
        "/cookies" => {
            if method != "POST" {
                let _ = write_http_response(&mut stream, 405, "");
                return;
            }
            let netscape = convert_json_cookies_to_netscape(&body);
            if !netscape.trim().is_empty() {
                let dir = preferred_cookies_dir();
                let _ = fs::create_dir_all(&dir);
                let file = dir.join("synced_cookies.txt");
                if fs::write(&file, &netscape).is_ok() {
                    let abs = file.to_string_lossy().to_string();
                    let _ = sender.send(InterceptionEvent::CookiesSynced(abs.clone()));
                    let escaped = abs.replace('\\', "\\\\");
                    let _ = write_http_response(
                        &mut stream,
                        200,
                        &format!("{{\"status\":\"synced\",\"path\":\"{escaped}\"}}"),
                    );
                    return;
                }
            }
            let _ = write_http_response(&mut stream, 400, "{\"error\":\"No cookies parsed\"}");
        }
        "/images" => {
            if method != "POST" {
                let _ = write_http_response(&mut stream, 405, "");
                return;
            }
            let parsed = serde_json::from_str::<Value>(&body).ok();
            let urls: Vec<String> = parsed
                .as_ref()
                .and_then(|v| v.get("urls"))
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .filter(|s| s.starts_with("http"))
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            let page_title = parsed
                .as_ref()
                .and_then(|v| v.get("pageTitle"))
                .and_then(Value::as_str)
                .unwrap_or("Unnamed")
                .to_string();
            let page_url = parsed
                .as_ref()
                .and_then(|v| v.get("pageUrl"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();

            if urls.is_empty() {
                let _ = write_http_response(&mut stream, 400, "{\"error\":\"No URLs provided\"}");
                return;
            }

            let count = urls.len();
            let base = if last_dest.trim().is_empty() {
                default_destination()
            } else {
                last_dest.to_string()
            };
            let tx_img = sender.clone();
            thread::spawn(move || {
                if let Some(item) = download_images_directly(&urls, &page_title, &page_url, &base) {
                    let _ = tx_img.send(InterceptionEvent::HistoryAdded(item));
                }
            });

            let _ = write_http_response(
                &mut stream,
                200,
                &format!("{{\"status\":\"queued\",\"queued\":{count}}}"),
            );
        }
        _ => {
            let _ = write_http_response(&mut stream, 404, "{\"error\":\"Not found\"}");
        }
    }
}

fn write_http_response(stream: &mut TcpStream, status: u16, body: &str) -> std::io::Result<()> {
    let status_text = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    };
    let bytes = body.as_bytes();
    write!(
        stream,
        "HTTP/1.1 {status} {status_text}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: POST, GET, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type, Accept, Authorization, *\r\n\
         Access-Control-Max-Age: 86400\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        bytes.len()
    )?;
    if !bytes.is_empty() {
        stream.write_all(bytes)?;
    }
    stream.flush()
}

pub fn convert_json_cookies_to_netscape(json_str: &str) -> String {
    let Ok(val) = serde_json::from_str::<Value>(json_str) else {
        return String::new();
    };
    let cookies_arr = if let Some(arr) = val.as_array() {
        Some(arr)
    } else {
        val.get("cookies").and_then(Value::as_array)
    };
    let Some(arr) = cookies_arr else {
        return String::new();
    };

    let mut sb = String::from(
        "# Netscape HTTP Cookie File\n# This file was generated by Gallery-DL GUI Connector\n\n",
    );
    let mut count = 0usize;
    let default_exp = (current_time_millis() / 1000) + 31_536_000;

    for item in arr {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let Some(name) = obj.get("name").and_then(Value::as_str) else {
            continue;
        };
        let Some(value) = obj.get("value").and_then(Value::as_str) else {
            continue;
        };
        let Some(domain) = obj.get("domain").and_then(Value::as_str) else {
            continue;
        };
        let path = obj.get("path").and_then(Value::as_str).unwrap_or("/");
        let secure = obj.get("secure").and_then(Value::as_bool).unwrap_or(true);
        let expiration = obj
            .get("expirationDate")
            .and_then(Value::as_f64)
            .map(|f| f as i64)
            .unwrap_or(default_exp);

        let domain_only = if domain.starts_with('.') {
            domain.to_string()
        } else {
            format!(".{domain}")
        };
        let secure_str = if secure { "TRUE" } else { "FALSE" };
        sb.push_str(&format!(
            "{domain_only}\tTRUE\t{path}\t{secure_str}\t{expiration}\t{name}\t{value}\n"
        ));
        count += 1;
    }

    if count == 0 {
        String::new()
    } else {
        sb
    }
}

fn sanitize_page_title(page_title: &str) -> String {
    let replaced: String = page_title
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            other => other,
        })
        .collect();
    let trimmed: String = replaced.trim().chars().take(120).collect();
    if trimmed.is_empty() {
        "Gallery_Images".into()
    } else {
        trimmed
    }
}

fn download_images_directly(
    urls: &[String],
    page_title: &str,
    page_url: &str,
    base_dir: &str,
) -> Option<DownloadHistoryItem> {
    let safe_title = sanitize_page_title(page_title);
    let dest_dir = PathBuf::from(base_dir).join(&safe_title);
    let _ = fs::create_dir_all(&dest_dir);

    let mut downloaded_files = Vec::new();
    for (index, raw_url) in urls.iter().enumerate() {
        let url = raw_url.trim();
        if url.is_empty() {
            continue;
        }
        let ext = url
            .split('?')
            .next()
            .unwrap_or(url)
            .rsplit('.')
            .next()
            .map(|e| e.to_ascii_lowercase())
            .filter(|e| (2..=5).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphabetic()))
            .unwrap_or_else(|| "jpg".into());

        let file_name = format!("image_{:04}.{ext}", index + 1);
        let out_file = dest_dir.join(&file_name);

        if out_file.is_file() && fs::metadata(&out_file).map(|m| m.len() > 0).unwrap_or(false) {
            downloaded_files.push(out_file.to_string_lossy().to_string());
            continue;
        }

        let mut cmd = Command::new("curl.exe");
        cmd.args([
            "-sSL",
            "--fail",
            "--max-time",
            "60",
            "-H",
            "User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            "-H",
            "Referer: https://www.deviantart.com/",
            "-o",
            &out_file.to_string_lossy(),
            url,
        ]);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        if cmd.output().map(|o| o.status.success()).unwrap_or(false) {
            downloaded_files.push(out_file.to_string_lossy().to_string());
        }
    }

    if downloaded_files.is_empty() {
        return None;
    }

    let now = current_time_millis();
    let item = DownloadHistoryItem {
        id: format!("hist_{now}"),
        url: if page_url.trim().is_empty() {
            urls.first().cloned().unwrap_or_default()
        } else {
            page_url.to_string()
        },
        destination: base_dir.to_string(),
        timestamp: now,
        status: "Exitoso".into(),
        directory_structure: "Solo Carpeta de Colección".into(),
        downloaded_files,
        output_directory: Some(dest_dir.to_string_lossy().to_string()),
        collection_title: Some(safe_title),
    };

    let mut existing = load_history();
    existing.insert(0, item.clone());
    let _ = save_history(&existing);

    Some(item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convierte_cookies_json_a_formato_netscape() {
        let json = r#"[{"name":"session","value":"abc123","domain":"deviantart.com","path":"/","secure":true,"expirationDate":1800000000}]"#;
        let netscape = convert_json_cookies_to_netscape(json);
        assert!(netscape.contains("# Netscape HTTP Cookie File"));
        assert!(netscape.contains(".deviantart.com\tTRUE\t/\tTRUE\t1800000000\tsession\tabc123"));
    }

    #[test]
    fn sanea_titulos_de_pagina_para_subcarpetas() {
        assert_eq!(sanitize_page_title("Art: <Test>? | 1/2"), "Art_ _Test__ _ 1_2");
        assert_eq!(sanitize_page_title("   "), "Gallery_Images");
    }
}
