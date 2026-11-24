//! Localización y ejecución del motor `gallery-dl` conforme a `docs/runtime-contracts.md`.

use crate::features::downloads::models::{DirectoryStructure, DownloadEvent};
use crate::platform::settings::{config_root_dir, default_synced_cookies_path};
use serde_json::json;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc::Sender,
};
use std::thread;

pub const DOWNLOADED_FILE_MARKER: &str = "__GALLERY_DL_FILE__";
pub const OUTPUT_DIRECTORY_MARKER: &str = "__GALLERY_DL_DIRECTORY__";
pub const COLLECTION_TITLE_MARKER: &str = "__GALLERY_DL_COLLECTION__";

pub struct Downloader;

impl Downloader {
    pub fn get_executable_name() -> &'static str {
        if cfg!(target_os = "windows") {
            "gallery-dl.exe"
        } else {
            "gallery-dl"
        }
    }

    pub fn get_user_engine_directory() -> PathBuf {
        if let Ok(custom) = std::env::var("GALLERYDL_USER_ENGINE_DIR") {
            if !custom.trim().is_empty() {
                return PathBuf::from(custom);
            }
        }
        config_root_dir().join("bin")
    }

    pub fn get_user_engine_executable() -> PathBuf {
        Self::get_user_engine_directory().join(Self::get_executable_name())
    }

    pub fn resolve_executable_path_with_overrides(
        user_engine_dir: Option<&Path>,
        resources_dir: Option<&Path>,
    ) -> String {
        let exe_name = Self::get_executable_name();
        let mut candidates: Vec<PathBuf> = Vec::new();

        // 1. Binario actualizado por el usuario en AppData (máxima prioridad)
        if let Some(dir) = user_engine_dir {
            candidates.push(dir.join(exe_name));
        } else {
            candidates.push(Self::get_user_engine_executable());
        }

        // 2. Recursos empaquetados en tiempo de ejecución
        if let Some(res) = resources_dir {
            candidates.push(res.join("bin").join(exe_name));
        } else if let Ok(res_env) = std::env::var("GALLERYDL_RESOURCES_DIR") {
            if !res_env.trim().is_empty() {
                candidates.push(PathBuf::from(res_env).join("bin").join(exe_name));
            }
        }
        if let Ok(current_exe) = std::env::current_exe() {
            if let Some(exe_dir) = current_exe.parent() {
                candidates.push(exe_dir.join("bin").join(exe_name));
                candidates.push(exe_dir.join("app").join("resources").join("bin").join(exe_name));
            }
        }

        // 3. Rutas de desarrollo y ejecución desde el repositorio
        candidates.push(PathBuf::from("bin").join(exe_name));
        candidates.push(PathBuf::from("../bin").join(exe_name));
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join("bin").join(exe_name));
            candidates.push(cwd.join("../bin").join(exe_name));
        }

        for candidate in candidates {
            if candidate.is_file() {
                if let Ok(abs) = candidate.canonicalize() {
                    let s = abs.to_string_lossy().to_string();
                    return s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
                }
                return candidate.to_string_lossy().to_string();
            }
        }

        exe_name.to_string()
    }

    pub fn get_executable_path() -> String {
        Self::resolve_executable_path_with_overrides(None, None)
    }

    pub fn get_active_engine_version() -> Option<String> {
        let exe_path = Self::get_executable_path();
        let mut cmd = Command::new(&exe_path);
        cmd.arg("--version")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let output = cmd.output().ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines().next().map(|l| l.trim().to_string()).filter(|s| !s.is_empty())
    }
}

pub fn extract_extractor_key(url: &str) -> String {
    let clean = url
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_start_matches("www.");
    let host = clean.split('/').next().unwrap_or("");
    let parts: Vec<&str> = host.split('.').collect();
    let domain = if parts.len() >= 2 {
        let main_part = parts[parts.len() - 2];
        if matches!(main_part, "co" | "com" | "net" | "org") && parts.len() >= 3 {
            parts[parts.len() - 3]
        } else {
            main_part
        }
    } else {
        host
    };

    match domain.to_ascii_lowercase().as_str() {
        "x" => "twitter".to_string(),
        other => other.to_string(),
    }
}

pub fn build_gallery_dl_config(
    destination: &str,
    extractor_key: &str,
    directory_structure: DirectoryStructure,
) -> String {
    let directory_segments: Option<Vec<&str>> = match directory_structure {
        DirectoryStructure::Flat => Some(vec![]),
        DirectoryStructure::CollectionOnly => {
            Some(vec!["{album|gallery_title|folder[title]|category}"])
        }
        DirectoryStructure::AuthorCollection => Some(vec![
            "{user|author[username]|username|folder[owner]}",
            "{album|gallery_title|folder[title]|category}",
        ]),
        DirectoryStructure::Default => None,
    };

    let default_filename_pattern = "{title|filename|id}{num:?_//}_{id|index}.{extension}";
    let mut extractor_obj = serde_json::Map::new();
    extractor_obj.insert(
        "base-directory".to_string(),
        json!(destination.replace('\\', "/")),
    );
    if let Some(ref segs) = directory_segments {
        extractor_obj.insert("directory".to_string(), json!(segs));
    }
    extractor_obj.insert("filename".to_string(), json!(default_filename_pattern));

    if !extractor_key.trim().is_empty() {
        let synced_cookies = default_synced_cookies_path();
        let cookies_path = if synced_cookies.is_file() {
            Some(synced_cookies.to_string_lossy().replace('\\', "/"))
        } else {
            None
        };

        let mut specific = serde_json::Map::new();
        if let Some(ref segs) = directory_segments {
            specific.insert("directory".to_string(), json!(segs));
        }
        specific.insert("filename".to_string(), json!(default_filename_pattern));
        if let Some(cp) = cookies_path {
            specific.insert("cookies".to_string(), json!(cp));
        }
        if extractor_key == "deviantart" {
            specific.insert("original".to_string(), json!(false));
        }
        extractor_obj.insert(extractor_key.to_string(), serde_json::Value::Object(specific));
    }

    json!({ "extractor": extractor_obj }).to_string()
}

pub fn build_deviantart_override_options() -> Vec<String> {
    vec![
        "--option".into(),
        "extractor.deviantart.original=false".into(),
        "--option".into(),
        "original=false".into(),
    ]
}

pub fn normalize_gallery_dl_output_path(value: &str) -> String {
    let trimmed = value.trim();
    let without_hash = trimmed
        .strip_prefix("# ")
        .or_else(|| trimmed.strip_prefix('#'))
        .unwrap_or(trimmed)
        .trim();
    without_hash
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(without_hash)
        .to_string()
}

fn clean_canonical(path: &Path) -> String {
    match path.canonicalize() {
        Ok(c) => {
            let s = c.to_string_lossy().to_string();
            s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
        }
        Err(_) => path.to_string_lossy().to_string(),
    }
}

pub fn resolve_downloaded_files(candidates: &[String], destination: &str) -> Vec<String> {
    let mut resolved_list = Vec::new();
    for candidate in candidates {
        let normalized = normalize_gallery_dl_output_path(candidate);
        let raw_path = Path::new(&normalized);
        let full = if raw_path.is_absolute() {
            raw_path.to_path_buf()
        } else {
            Path::new(destination).join(&normalized)
        };
        if full.is_file() {
            let canonical = clean_canonical(&full);
            if !resolved_list.contains(&canonical) {
                resolved_list.push(canonical);
            }
        }
    }
    resolved_list
}

pub fn resolve_output_directory(
    downloaded_files: &[String],
    candidates: &[String],
    destination: &str,
    directory_candidates: &[String],
) -> Option<String> {
    if let Some(first_file) = downloaded_files.first() {
        let p = Path::new(first_file);
        if let Some(parent) = p.parent() {
            if parent.is_dir() {
                return Some(clean_canonical(parent));
            }
        }
    }

    for dir_cand in directory_candidates {
        let normalized = normalize_gallery_dl_output_path(dir_cand);
        let raw = Path::new(&normalized);
        let resolved = if raw.is_absolute() {
            raw.to_path_buf()
        } else {
            Path::new(destination).join(&normalized)
        };
        if resolved.is_dir() {
            return Some(clean_canonical(&resolved));
        }
    }

    for cand in candidates {
        let normalized = normalize_gallery_dl_output_path(cand);
        let raw = Path::new(&normalized);
        let resolved = if raw.is_absolute() {
            raw.to_path_buf()
        } else {
            Path::new(destination).join(&normalized)
        };
        if let Some(parent) = resolved.parent() {
            if parent.is_dir() {
                return Some(clean_canonical(parent));
            }
        }
    }

    None
}

fn build_failure_message(exit_code: i32, diagnostics: &[String]) -> String {
    let detail = diagnostics
        .iter()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(|line| {
            let stripped = line.strip_prefix("[System Error] ").unwrap_or(line);
            stripped.chars().take(260).collect::<String>()
        });

    match detail {
        Some(d) => format!("Gallery-DL terminó con código {exit_code}: {d}"),
        None => format!("Gallery-DL terminó con código de error: {exit_code}"),
    }
}

#[derive(Clone)]
pub struct DownloadCancelToken {
    cancelled: Arc<AtomicBool>,
    pid: Arc<Mutex<Option<u32>>>,
}

impl DownloadCancelToken {
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            pid: Arc::new(Mutex::new(None)),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Ok(mut guard) = self.pid.lock() {
            if let Some(pid) = guard.take() {
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    const CREATE_NO_WINDOW: u32 = 0x08000000;
                    let _ = Command::new("taskkill")
                        .args(["/F", "/T", "/PID", &pid.to_string()])
                        .creation_flags(CREATE_NO_WINDOW)
                        .output();
                }
            }
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

pub fn spawn_download(
    url: String,
    destination: String,
    directory_structure: DirectoryStructure,
    sender: Sender<DownloadEvent>,
) -> DownloadCancelToken {
    let token = DownloadCancelToken::new();
    let token_bg = token.clone();

    thread::spawn(move || {
        let _ = sender.send(DownloadEvent::Preparing);

        let executable = Downloader::get_executable_path();
        let extractor_key = extract_extractor_key(&url);
        let config_json = build_gallery_dl_config(&destination, &extractor_key, directory_structure);

        let temp_config = std::env::temp_dir().join(format!(
            "gallery-dl-gui-{}.json",
            crate::features::downloads::models::current_time_millis()
        ));
        if let Err(err) = fs::write(&temp_config, &config_json) {
            let _ = sender.send(DownloadEvent::Failure {
                error: format!("No se pudo preparar la configuración temporal: {err}"),
                downloaded_files: vec![],
                output_directory: None,
                collection_title: None,
            });
            return;
        }

        let mut args: Vec<String> = vec![
            "--config-ignore".into(),
            "--config".into(),
            temp_config.to_string_lossy().to_string(),
            "--no-input".into(),
            "--no-colors".into(),
            "--Print".into(),
            format!("{DOWNLOADED_FILE_MARKER}{{_path}}"),
            "--Print".into(),
            format!("{OUTPUT_DIRECTORY_MARKER}{{_directory}}"),
            "--Print".into(),
            format!(
                "{COLLECTION_TITLE_MARKER}{{folder[title]|collection[title]|album|gallery_title|title}}"
            ),
        ];

        if extractor_key == "deviantart" {
            args.extend(build_deviantart_override_options());
        }
        args.push(url.clone());

        let mut cmd = Command::new(&executable);
        cmd.args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let exe_path = Path::new(&executable);
        if exe_path.is_file() {
            if let Some(parent) = exe_path.parent() {
                cmd.current_dir(parent);
            }
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(err) => {
                let _ = fs::remove_file(&temp_config);
                let _ = sender.send(DownloadEvent::Failure {
                    error: format!("Fallo al iniciar Gallery-DL: {err}"),
                    downloaded_files: vec![],
                    output_directory: None,
                    collection_title: None,
                });
                return;
            }
        };

        if let Ok(mut guard) = token_bg.pid.lock() {
            *guard = Some(child.id());
        }

        let file_candidates: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let dir_candidates: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let collection_titles: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let diagnostics: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let fc_out = Arc::clone(&file_candidates);
        let dc_out = Arc::clone(&dir_candidates);
        let ct_out = Arc::clone(&collection_titles);
        let tx_out = sender.clone();

        let out_handle = thread::spawn(move || {
            if let Some(out) = stdout {
                let reader = BufReader::new(out);
                for line in reader.lines().map_while(Result::ok) {
                    let clean = line.trim();
                    if let Some(rest) = clean.strip_prefix(DOWNLOADED_FILE_MARKER) {
                        let p = rest.trim().to_string();
                        if !p.is_empty() {
                            if let Ok(mut list) = fc_out.lock() {
                                if !list.contains(&p) {
                                    list.push(p);
                                }
                            }
                        }
                    } else if let Some(rest) = clean.strip_prefix(OUTPUT_DIRECTORY_MARKER) {
                        let p = rest.trim().to_string();
                        if !p.is_empty() {
                            if let Ok(mut list) = dc_out.lock() {
                                if !list.contains(&p) {
                                    list.push(p);
                                }
                            }
                        }
                    } else if let Some(rest) = clean.strip_prefix(COLLECTION_TITLE_MARKER) {
                        let t = rest.trim().to_string();
                        if !t.is_empty()
                            && !t.eq_ignore_ascii_case("none")
                            && !t.eq_ignore_ascii_case("null")
                        {
                            if let Ok(mut list) = ct_out.lock() {
                                if !list.contains(&t) {
                                    list.push(t);
                                }
                            }
                        }
                    } else {
                        let _ = tx_out.send(DownloadEvent::Log(line.clone()));
                        let normalized = normalize_gallery_dl_output_path(clean);
                        let lower = normalized.to_ascii_lowercase();
                        if lower.ends_with(".png")
                            || lower.ends_with(".jpg")
                            || lower.ends_with(".jpeg")
                            || lower.ends_with(".webp")
                            || lower.ends_with(".gif")
                            || lower.ends_with(".mp4")
                        {
                            if let Ok(mut list) = fc_out.lock() {
                                if !list.contains(&normalized) {
                                    list.push(normalized);
                                }
                            }
                        }
                    }
                }
            }
        });

        let diag_err = Arc::clone(&diagnostics);
        let tx_err = sender.clone();
        let err_handle = thread::spawn(move || {
            if let Some(err) = stderr {
                let reader = BufReader::new(err);
                for line in reader.lines().map_while(Result::ok) {
                    let trimmed = line.trim_start();
                    let lower = trimmed.to_ascii_lowercase();
                    let log_line = if lower.contains("[warning]")
                        || lower.contains("[info]")
                        || lower.contains("[error]")
                    {
                        line
                    } else {
                        format!("[System Error] {line}")
                    };
                    if let Ok(mut list) = diag_err.lock() {
                        list.push(log_line.clone());
                    }
                    let _ = tx_err.send(DownloadEvent::Log(log_line));
                }
            }
        });

        let status = child.wait();
        let _ = out_handle.join();
        let _ = err_handle.join();
        let _ = fs::remove_file(&temp_config);

        if token_bg.is_cancelled() {
            return;
        }

        let fc_snap = file_candidates.lock().map(|g| g.clone()).unwrap_or_default();
        let dc_snap = dir_candidates.lock().map(|g| g.clone()).unwrap_or_default();
        let collection_title = collection_titles
            .lock()
            .ok()
            .and_then(|g| g.first().cloned());
        let downloaded_files = resolve_downloaded_files(&fc_snap, &destination);
        let output_directory =
            resolve_output_directory(&downloaded_files, &fc_snap, &destination, &dc_snap);

        match status {
            Ok(s) if s.success() => {
                let _ = sender.send(DownloadEvent::Success {
                    message: "Descarga finalizada exitosamente.".into(),
                    downloaded_files,
                    output_directory,
                    collection_title,
                });
            }
            Ok(s) => {
                let code = s.code().unwrap_or(-1);
                let diag_snap = diagnostics.lock().map(|g| g.clone()).unwrap_or_default();
                let _ = sender.send(DownloadEvent::Failure {
                    error: build_failure_message(code, &diag_snap),
                    downloaded_files,
                    output_directory,
                    collection_title,
                });
            }
            Err(err) => {
                let _ = sender.send(DownloadEvent::Failure {
                    error: format!("Fallo durante la ejecución de Gallery-DL: {err}"),
                    downloaded_files,
                    output_directory,
                    collection_title,
                });
            }
        }
    });

    token
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_configuracion_conserva_el_acceso_publico_de_deviantart() {
        let config = build_gallery_dl_config(
            "D:\\Imágenes\\Descargas",
            "deviantart",
            DirectoryStructure::CollectionOnly,
        );

        assert!(!config.contains("\"public\""));
        assert!(!config.contains("\"mature\""));
        assert!(config.contains("\"original\":false"));
        assert!(config.contains("{album|gallery_title|folder[title]|category}"));
    }

    #[test]
    fn el_comando_de_deviantart_no_activa_opciones_de_sesion() {
        let options = build_deviantart_override_options();

        assert!(options.contains(&"extractor.deviantart.original=false".to_string()));
        assert!(!options.iter().any(|o| o.contains("mature")));
        assert!(!options.iter().any(|o| o.contains("jwt")));
    }

    #[test]
    fn resuelve_la_ruta_final_despues_de_que_gallery_dl_crea_el_archivo() {
        let destination =
            std::env::temp_dir().join(format!("gdl-dest-{}", crate::features::downloads::models::current_time_millis()));
        let collection = destination.join("Mi colección");
        fs::create_dir_all(&collection).unwrap();
        let downloaded_file = collection.join("imagen.png");
        fs::write(&downloaded_file, [1u8, 2, 3]).unwrap();

        let resolved = resolve_downloaded_files(
            &[downloaded_file.to_string_lossy().to_string()],
            &destination.to_string_lossy(),
        );
        assert_eq!(vec![clean_canonical(&downloaded_file)], resolved);

        let _ = fs::remove_file(&downloaded_file);
        let _ = fs::remove_dir_all(&destination);
    }

    #[test]
    fn conserva_la_carpeta_creada_aunque_el_archivo_haya_fallado() {
        let destination = std::env::temp_dir().join(format!(
            "gdl-dest-fail-{}",
            crate::features::downloads::models::current_time_millis()
        ));
        let collection = destination.join("Mi colección");
        fs::create_dir_all(&collection).unwrap();
        let failed_file = collection.join("imagen-no-descargada.png");

        let output_dir = resolve_output_directory(
            &[],
            &[failed_file.to_string_lossy().to_string()],
            &destination.to_string_lossy(),
            &[],
        );
        assert_eq!(Some(clean_canonical(&collection)), output_dir);

        let _ = fs::remove_dir_all(&destination);
    }

    #[test]
    fn interpreta_correctamente_las_rutas_omitidas_que_gallery_dl_prefija_con_numeral() {
        let destination = std::env::temp_dir().join(format!(
            "gdl-dest-hash-{}",
            crate::features::downloads::models::current_time_millis()
        ));
        let collection = destination.join("High School DXD EyeCatches S2");
        fs::create_dir_all(&collection).unwrap();
        let downloaded_file = collection.join("imagen.png");
        fs::write(&downloaded_file, [1u8]).unwrap();

        let resolved = resolve_downloaded_files(
            &[format!("# {}", downloaded_file.to_string_lossy())],
            &destination.to_string_lossy(),
        );
        assert_eq!(vec![clean_canonical(&downloaded_file)], resolved);

        let _ = fs::remove_file(&downloaded_file);
        let _ = fs::remove_dir_all(&destination);
    }

    #[test]
    fn prioriza_el_motor_actualizado_del_usuario_sobre_los_recursos_empaquetados() {
        let stamp = crate::features::downloads::models::current_time_millis();
        let user_dir = std::env::temp_dir().join(format!("gdl-user-engine-{stamp}"));
        let res_dir = std::env::temp_dir().join(format!("gdl-res-engine-{stamp}"));
        fs::create_dir_all(&user_dir).unwrap();
        fs::create_dir_all(res_dir.join("bin")).unwrap();

        let user_exe = user_dir.join(Downloader::get_executable_name());
        let res_exe = res_dir.join("bin").join(Downloader::get_executable_name());
        fs::write(&user_exe, [1u8]).unwrap();
        fs::write(&res_exe, [2u8]).unwrap();

        let resolved =
            Downloader::resolve_executable_path_with_overrides(Some(&user_dir), Some(&res_dir));
        assert_eq!(clean_canonical(&user_exe), resolved);

        let _ = fs::remove_file(&user_exe);
        let empty_resolved =
            Downloader::resolve_executable_path_with_overrides(Some(&user_dir), Some(&res_dir));
        assert_eq!(clean_canonical(&res_exe), empty_resolved);

        let _ = fs::remove_dir_all(&user_dir);
        let _ = fs::remove_dir_all(&res_dir);
    }
}
