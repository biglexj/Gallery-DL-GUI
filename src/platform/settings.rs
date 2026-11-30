//! Preferencias persistentes, historial de descargas (`download-history.json`),
//! cookies (`synced_cookies.txt`) y diálogos nativos de Windows.

use crate::features::downloads::models::{DirectoryStructure, DownloadHistoryItem};
use crate::ui::theme::Appearance;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default = "default_window_width")]
    pub window_width: u32,
    #[serde(default = "default_window_height")]
    pub window_height: u32,
    #[serde(default)]
    pub window_position_x: Option<i32>,
    #[serde(default)]
    pub window_position_y: Option<i32>,
    #[serde(default)]
    pub window_is_maximized: bool,
    #[serde(default = "default_destination")]
    pub last_destination: String,
    #[serde(default)]
    pub default_directory_structure: DirectoryStructure,
    #[serde(default)]
    pub default_browser_cookies: Option<String>,
}

fn default_true() -> bool {
    true
}
fn default_window_width() -> u32 {
    960
}
fn default_window_height() -> u32 {
    720
}

pub fn default_destination() -> String {
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let downloads = PathBuf::from(&home).join("Downloads");
        if downloads.is_dir() {
            return downloads.to_string_lossy().to_string();
        }
        return home;
    }
    ".".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            appearance: Appearance::default(),
            auto_start: false,
            minimize_to_tray: true,
            window_width: default_window_width(),
            window_height: default_window_height(),
            window_position_x: None,
            window_position_y: None,
            window_is_maximized: false,
            last_destination: default_destination(),
            default_directory_structure: DirectoryStructure::Flat,
            default_browser_cookies: None,
        }
    }
}

pub fn config_root_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return PathBuf::from(appdata).join("Gallery-DL-GUI");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("Gallery-DL-GUI");
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        return PathBuf::from(home).join(".config").join("Gallery-DL-GUI");
    }
    PathBuf::from("Gallery-DL-GUI")
}

pub fn settings_file_path() -> PathBuf {
    config_root_dir().join("settings.json")
}

pub fn default_history_file_path() -> PathBuf {
    config_root_dir().join("download-history.json")
}

/// Directorio preferido de cookies según `docs/runtime-contracts.md`.
pub fn preferred_cookies_dir() -> PathBuf {
    let d_docs = PathBuf::from(r"D:\Documentos\cookies");
    if d_docs.exists() || Path::new(r"D:\Documentos").exists() {
        return d_docs;
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        return PathBuf::from(home).join("Documents").join("cookies");
    }
    d_docs
}

pub fn default_synced_cookies_path() -> PathBuf {
    preferred_cookies_dir().join("synced_cookies.txt")
}

pub fn detect_cookie_status(custom_path: Option<&str>) -> Option<String> {
    let candidate = custom_path
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(default_synced_cookies_path);
    if candidate.is_file() {
        if let Ok(meta) = fs::metadata(&candidate) {
            let bytes = meta.len();
            let size_str = if bytes < 1024 {
                format!("{bytes} B")
            } else {
                format!("{} KB", bytes / 1024)
            };
            return Some(format!("Cargada ({size_str})"));
        }
    }
    None
}

impl AppSettings {
    pub fn load() -> Self {
        Self::load_from(&settings_file_path())
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str::<Self>(&content).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&settings_file_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear carpeta de ajustes: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("No se pudo serializar ajustes: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| format!("No se pudo escribir ajustes: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("No se pudo confirmar ajustes: {e}"))
    }

    pub fn apply_auto_start(&self, enable: bool) {
        if !cfg!(target_os = "windows") {
            return;
        }
        let Ok(exe_path) = std::env::current_exe() else {
            return;
        };
        let exe_str = exe_path.to_string_lossy().to_string();
        std::thread::spawn(move || {
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            let value_name = "GalleryDL-GUI";
            let mut cmd = Command::new("reg");
            if enable {
                let value = format!("\"{exe_str}\" --autostart");
                cmd.args([
                    "add", key, "/v", value_name, "/t", "REG_SZ", "/d", &value, "/f",
                ]);
            } else {
                cmd.args(["delete", key, "/v", value_name, "/f"]);
            }
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            let _ = cmd.output();
        });
    }
}

pub fn load_history() -> Vec<DownloadHistoryItem> {
    load_history_from(&default_history_file_path())
}

pub fn load_history_from(path: &Path) -> Vec<DownloadHistoryItem> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    if content.trim().is_empty() {
        return Vec::new();
    }
    serde_json::from_str::<Vec<DownloadHistoryItem>>(&content).unwrap_or_default()
}

pub fn save_history(history: &[DownloadHistoryItem]) -> Result<(), String> {
    save_history_to(&default_history_file_path(), history)
}

pub fn save_history_to(path: &Path, history: &[DownloadHistoryItem]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear directorio de historial: {e}"))?;
    }
    let json = serde_json::to_string(history)
        .map_err(|e| format!("No se pudo serializar historial: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("No se pudo escribir historial temporal: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("No se pudo guardar historial: {e}"))
}

/// Abre una carpeta o su padre inmediato en el explorador del sistema.
pub fn open_folder_in_explorer(path_str: &str) {
    let path = Path::new(path_str);
    let target = if path.exists() {
        Some(path.to_path_buf())
    } else {
        path.parent()
            .filter(|p| p.exists())
            .map(|p| p.to_path_buf())
    };
    if let Some(folder) = target {
        #[cfg(target_os = "windows")]
        {
            let _ = Command::new("explorer.exe").arg(folder).spawn();
        }
    }
}

/// Selector nativo de carpetas en Windows (`IFileOpenDialog` con `FOS_PICKFOLDERS`).
#[cfg(target_os = "windows")]
pub fn choose_directory(title: &str) -> Option<PathBuf> {
    use windows::Win32::{
        Foundation::ERROR_CANCELLED,
        System::Com::*,
        UI::Shell::*,
    };
    use windows::core::{ HRESULT, PCWSTR };

    unsafe {
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| -> windows::core::Result<PathBuf> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetOptions(
                FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR,
            )?;
            let wide_title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
            dialog.SetTitle(PCWSTR(wide_title.as_ptr()))?;
            dialog.Show(None)?;
            let folder = dialog.GetResult()?;
            let display_name = folder.GetDisplayName(SIGDN_FILESYSPATH)?;
            let text = display_name.to_string();
            CoTaskMemFree(Some(display_name.0.cast()));
            Ok(PathBuf::from(text?))
        })();
        if initialized {
            CoUninitialize();
        }
        match result {
            Ok(path) => Some(path),
            Err(err) if err.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => None,
            Err(_) => None,
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn choose_directory(_title: &str) -> Option<PathBuf> {
    None
}

/// Selector nativo de archivo de cookies (`GetOpenFileNameW`).
#[cfg(target_os = "windows")]
pub fn choose_cookie_file() -> Option<PathBuf> {
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };
    use windows::core::{PCWSTR, PWSTR};

    let mut buffer = vec![0u16; 1024];
    let title_wide: Vec<u16> = "Seleccionar archivo de cookies (cookies.txt)"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let filter_wide: Vec<u16> = "Archivos de cookies (*.txt)\0*.txt\0Todos los archivos (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();

    let mut options = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFile: PWSTR(buffer.as_mut_ptr()),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: PCWSTR(title_wide.as_ptr()),
        lpstrFilter: PCWSTR(filter_wide.as_ptr()),
        nFilterIndex: 1,
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    let accepted = unsafe { GetOpenFileNameW(&mut options) }.as_bool();
    if !accepted {
        return None;
    }

    let raw: Vec<u16> = buffer.into_iter().take_while(|&c| c != 0).collect();
    if raw.is_empty() {
        None
    } else {
        Some(PathBuf::from(String::from_utf16_lossy(&raw)))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn choose_cookie_file() -> Option<PathBuf> {
    None
}

/// Copia un archivo de cookies seleccionado a `synced_cookies.txt` y devuelve el mensaje de estado.
pub fn replace_cookie_from_file(source: &Path, settings: &mut AppSettings) -> Option<String> {
    if !source.is_file() {
        return None;
    }
    let cookies_dir = preferred_cookies_dir();
    let _ = fs::create_dir_all(&cookies_dir);
    let target = cookies_dir.join("synced_cookies.txt");
    fs::copy(source, &target).ok()?;
    let abs = target.to_string_lossy().to_string();
    settings.default_browser_cookies = Some(abs);
    let _ = settings.save();
    let bytes = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
    let size_str = if bytes < 1024 {
        format!("{bytes} B")
    } else {
        format!("{} KB", bytes / 1024)
    };
    Some(format!("✅ Reemplazada ({size_str})"))
}

const PROPORCION_VENTANA: f32 = 4.0 / 3.0;

fn tamano_inicial(
    ref_h: f32,
    area_w: f32,
    area_h: f32,
    min_w: f32,
    min_h: f32,
) -> (f32, f32) {
    let min_h_proporcional = min_h.max(min_w / PROPORCION_VENTANA);
    let max_h_proporcional = area_h.min(area_w / PROPORCION_VENTANA);
    let h = ref_h.max(min_h_proporcional).min(max_h_proporcional);
    (
        (h * PROPORCION_VENTANA).round().max(min_w).min(area_w),
        h.round().max(min_h).min(area_h),
    )
}

pub fn resolve_window_bounds(
    settings: &AppSettings,
    cx: &gpui::App,
) -> (gpui::WindowBounds, bool) {
    let min_w = 480.0_f32;
    let min_h = 520.0_f32;

    let default_size = cx
        .primary_display()
        .map(|d| {
            let db = d.bounds();
            let screen_w = f32::from(db.size.width);
            let screen_h = f32::from(db.size.height);
            let avail_h = (screen_h - 48.0).max(screen_h * 0.88);
            let ref_h = screen_w.min(screen_h) * (2.0 / 3.0);
            let (w, h) = tamano_inicial(ref_h, screen_w, avail_h, min_w, min_h);
            gpui::size(gpui::px(w), gpui::px(h))
        })
        .unwrap_or_else(|| {
            gpui::size(
                gpui::px(default_window_width() as f32),
                gpui::px(default_window_height() as f32),
            )
        });

    let mut using_saved = false;
    let restored = if let (Some(x), Some(y)) = (settings.window_position_x, settings.window_position_y)
    {
        let x = x as f32;
        let y = y as f32;
        let w = (settings.window_width as f32).max(min_w);
        let h = (settings.window_height as f32).max(min_h);
        let fitted = cx.displays().into_iter().find_map(|d| {
            let db = d.bounds();
            let dx = f32::from(db.origin.x);
            let dy = f32::from(db.origin.y);
            let dw = f32::from(db.size.width);
            let dh = f32::from(db.size.height);
            let ix0 = x.max(dx);
            let iy0 = y.max(dy);
            let ix1 = (x + w).min(dx + dw);
            let iy1 = (y + h).min(dy + dh);
            if y >= dy && (ix1 - ix0) >= 120.0 && (iy1 - iy0) >= 80.0 {
                using_saved = true;
                Some(gpui::Bounds {
                    origin: gpui::Point::new(gpui::px(x), gpui::px(y)),
                    size: gpui::size(gpui::px(w.min(dw).max(min_w)), gpui::px(h.min(dh).max(min_h))),
                })
            } else {
                None
            }
        });
        fitted.unwrap_or_else(|| gpui::Bounds::centered(None, default_size, cx))
    } else {
        gpui::Bounds::centered(None, default_size, cx)
    };

    let window_bounds = if settings.window_is_maximized {
        gpui::WindowBounds::Maximized(restored)
    } else {
        gpui::WindowBounds::Windowed(restored)
    };

    (window_bounds, !using_saved)
}

#[cfg(windows)]
pub fn ajustar_marco_inicial(window: &gpui::Window, cx: &gpui::App, min_w: f32, min_h: f32) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }

    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
        fn GetMonitorInfoW(hmonitor: isize, lpmi: *mut MonitorInfo) -> i32;
        fn GetWindowRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
        fn GetClientRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
        fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: isize,
            dw_attribute: u32,
            pv_attribute: *mut c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    if window.is_maximized() {
        return;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get();

    let (win_x, win_y, win_w, win_h) = unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if hmon == 0 {
            return;
        }
        let mut mi = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            rc_monitor: Rect::default(),
            rc_work: Rect::default(),
            dw_flags: 0,
        };
        if GetMonitorInfoW(hmon, &mut mi) == 0 {
            return;
        }

        let mon_w = (mi.rc_monitor.right - mi.rc_monitor.left).max(1) as f32;
        let mon_h = (mi.rc_monitor.bottom - mi.rc_monitor.top).max(1) as f32;
        let work_w = (mi.rc_work.right - mi.rc_work.left).max(1) as f32;
        let work_h = (mi.rc_work.bottom - mi.rc_work.top).max(1) as f32;

        let scale = window.scale_factor().max(0.5);
        let min_w_phys = min_w * scale;
        let min_h_phys = min_h * scale;

        let ref_h = mon_w.min(mon_h) * (2.0 / 3.0);

        let mut frame = Rect::default();
        let mut client = Rect::default();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut frame as *mut Rect).cast::<c_void>(),
            std::mem::size_of::<Rect>() as u32,
        ) != 0
            || GetClientRect(hwnd, &mut client) == 0
        {
            return;
        }
        let mut win_rect = Rect::default();
        if GetWindowRect(hwnd, &mut win_rect) == 0 {
            return;
        }

        let extra_frame_w = ((frame.right - frame.left) - (client.right - client.left)).max(0) as f32;
        let extra_frame_h = ((frame.bottom - frame.top) - (client.bottom - client.top)).max(0) as f32;
        let (target_w, target_h) = tamano_inicial(
            ref_h,
            work_w,
            work_h,
            min_w_phys + extra_frame_w,
            min_h_phys + extra_frame_h,
        );

        let dwm_extra_w = (win_rect.right - win_rect.left) - (frame.right - frame.left);
        let dwm_extra_h = (win_rect.bottom - win_rect.top) - (frame.bottom - frame.top);
        let frame_left_offset = frame.left - win_rect.left;
        let frame_top_offset = frame.top - win_rect.top;

        let target_vis_x = mi.rc_work.left + ((work_w - target_w) * 0.5).round() as i32;
        let target_vis_y = mi.rc_work.top + ((work_h - target_h) * 0.5).round() as i32;

        let win_x = target_vis_x - frame_left_offset;
        let win_y = target_vis_y - frame_top_offset;
        let win_w = target_w.round() as i32 + dwm_extra_w;
        let win_h = target_h.round() as i32 + dwm_extra_h;

        (win_x, win_y, win_w, win_h)
    };

    // Windows entrega los mensajes de movimiento y tamaño de forma síncrona.
    cx.foreground_executor()
        .spawn(async move {
            let result = unsafe {
                SetWindowPos(
                    hwnd,
                    0,
                    win_x,
                    win_y,
                    win_w,
                    win_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
            if result == 0 {
                eprintln!("No se pudo ajustar el marco inicial.");
            }
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::downloads::models::current_time_millis;
    use crate::ui::theme::{ThemeMode, ThemeName};

    #[test]
    fn initial_window_uses_four_by_three_within_the_work_area() {
        assert_eq!(
            tamano_inicial(1440.0, 3756.0, 2160.0, 840.0, 964.0),
            (1920.0, 1440.0),
        );
        assert_eq!(
            tamano_inicial(720.0, 860.0, 1040.0, 480.0, 520.0),
            (860.0, 645.0),
        );
        assert_eq!(
            tamano_inicial(480.0, 600.0, 440.0, 480.0, 520.0),
            (587.0, 440.0),
        );
    }

    #[test]
    fn settings_and_history_roundtrip() {
        let stamp = current_time_millis();
        let settings_path = std::env::temp_dir().join(format!("gdl-settings-{stamp}.json"));
        let history_path = std::env::temp_dir().join(format!("gdl-history-{stamp}.json"));

        let mut settings = AppSettings::default();
        settings.appearance = Appearance {
            theme: ThemeName::Classic,
            mode: ThemeMode::Dark,
        };
        settings.minimize_to_tray = false;
        settings.default_directory_structure = DirectoryStructure::CollectionOnly;
        settings.save_to(&settings_path).unwrap();

        let loaded = AppSettings::load_from(&settings_path);
        assert_eq!(loaded, settings);

        let items = vec![DownloadHistoryItem {
            id: "hist_100".into(),
            url: "https://example.com/gallery/1".into(),
            destination: "D:\\Descargas".into(),
            timestamp: 1700000000000,
            status: "Exitoso".into(),
            directory_structure: "CollectionOnly".into(),
            downloaded_files: vec!["D:\\Descargas\\img1.png".into()],
            output_directory: Some("D:\\Descargas".into()),
            collection_title: Some("Gallery 1".into()),
        }];
        save_history_to(&history_path, &items).unwrap();
        let loaded_hist = load_history_from(&history_path);
        assert_eq!(loaded_hist, items);

        let _ = fs::remove_file(&settings_path);
        let _ = fs::remove_file(&history_path);
    }
}
