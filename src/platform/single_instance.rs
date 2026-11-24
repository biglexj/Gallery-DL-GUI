//! Garantía de instancia única (`SingleInstanceLock.kt`).
//! En producción usa `127.0.0.1:18275` y en desarrollo `127.0.0.1:18285`.

use crate::features::synapse::protocol::{SynapseAction, SynapseUriParser};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

const LOCK_PORT_PROD: u16 = 18275;
const LOCK_PORT_DEV: u16 = 18285;

pub fn is_dev_mode() -> bool {
    if std::env::var("GALLERYDL_DEV").ok().as_deref() == Some("true") {
        return true;
    }
    if std::env::var("CARGO").is_ok() || std::env::var("CARGO_MANIFEST_DIR").is_ok() {
        return true;
    }
    if let Ok(exe) = std::env::current_exe() {
        let s = exe.to_string_lossy().to_ascii_lowercase();
        if s.contains("\\target\\debug\\") || s.contains("/target/debug/") {
            return true;
        }
    }
    false
}

pub fn lock_port() -> u16 {
    if is_dev_mode() {
        LOCK_PORT_DEV
    } else {
        LOCK_PORT_PROD
    }
}

pub fn acquire_or_transfer(args: &[String]) -> Option<TcpListener> {
    let port = lock_port();
    let addr = format!("127.0.0.1:{port}");

    if is_dev_mode() {
        return TcpListener::bind(&addr).ok();
    }

    match TcpListener::bind(&addr) {
        Ok(listener) => Some(listener),
        Err(_) => {
            let payload = extract_payload(args);
            notify_existing_instance(&addr, &payload);
            None
        }
    }
}

fn extract_payload(args: &[String]) -> String {
    args.iter()
        .find(|arg| {
            let l = arg.to_ascii_lowercase();
            l.starts_with("http://")
                || l.starts_with("https://")
                || l.starts_with("gallerydl://")
                || l.starts_with("aurora-synapse://")
                || (arg.starts_with('{') && arg.ends_with('}'))
        })
        .cloned()
        .unwrap_or_else(|| "FOCUS".into())
}

fn notify_existing_instance(addr: &str, payload: &str) {
    if let Ok(mut stream) = TcpStream::connect(addr) {
        let _ = stream.set_write_timeout(Some(Duration::from_millis(2500)));
        let _ = writeln!(stream, "{}", payload.trim());
        let _ = stream.flush();
    }
}

pub fn listen_for_requests(listener: TcpListener, sender: Sender<SynapseAction>) {
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(2500)));
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() && !line.trim().is_empty() {
                let action =
                    SynapseUriParser::parse(Some(&line)).unwrap_or(SynapseAction::Focus);
                let _ = sender.send(action);
            }
        }
    });
}
