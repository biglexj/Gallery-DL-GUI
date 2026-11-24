//! Actualizador del motor `gallery-dl` desde Codeberg (`EngineUpdateService.kt`).

use crate::features::downloads::downloader::Downloader;
use serde::Deserialize;
use std::fs;
use std::process::Command;

const CODEBERG_API_URL: &str = "https://codeberg.org/api/v1/repos/mikf/gallery-dl/releases/latest";

#[derive(Deserialize, Debug)]
struct CodebergRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<CodebergAsset>,
}

#[derive(Deserialize, Debug)]
struct CodebergAsset {
    name: String,
    #[serde(default)]
    size: u64,
    browser_download_url: String,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum EngineUpdateCheckResult {
    UpdateAvailable {
        current_version: String,
        latest_version: String,
        download_url: String,
        asset_size: u64,
    },
    UpToDate {
        current_version: String,
    },
    Error {
        message: String,
    },
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let cur_parts: Vec<u32> = current
        .trim()
        .trim_start_matches('v')
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect();
    let lat_parts: Vec<u32> = latest
        .trim()
        .trim_start_matches('v')
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect();

    if cur_parts.is_empty() && !lat_parts.is_empty() {
        return true;
    }
    let max_len = cur_parts.len().max(lat_parts.len());
    for i in 0..max_len {
        let c = cur_parts.get(i).copied().unwrap_or(0);
        let l = lat_parts.get(i).copied().unwrap_or(0);
        if l > c {
            return true;
        }
        if l < c {
            return false;
        }
    }
    false
}

pub fn check_update() -> EngineUpdateCheckResult {
    let current_version =
        Downloader::get_active_engine_version().unwrap_or_else(|| "Desconocida".into());

    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSL",
        "--max-time",
        "15",
        "-H",
        "User-Agent: GalleryDL-GUI",
        "-H",
        "Accept: application/json",
        CODEBERG_API_URL,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = match cmd.output() {
        Ok(o) if o.status.success() => o,
        Ok(o) => {
            return EngineUpdateCheckResult::Error {
                message: format!(
                    "Error al consultar Codeberg (código {})",
                    o.status.code().unwrap_or(-1)
                ),
            };
        }
        Err(e) => {
            return EngineUpdateCheckResult::Error {
                message: format!("No se pudo consultar Codeberg: {e}"),
            };
        }
    };

    let body = String::from_utf8_lossy(&output.stdout);
    let release: CodebergRelease = match serde_json::from_str(&body) {
        Ok(r) => r,
        Err(e) => {
            return EngineUpdateCheckResult::Error {
                message: format!("Respuesta inválida de Codeberg: {e}"),
            };
        }
    };

    let latest_version = release.tag_name.trim().trim_start_matches('v').to_string();
    let exe_name = Downloader::get_executable_name();

    let matching_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(exe_name))
        .or_else(|| {
            release.assets.iter().find(|a| {
                a.name.to_ascii_lowercase().ends_with(".exe")
                    && !a.name.to_ascii_lowercase().contains("x86")
            })
        });

    let download_url = matching_asset
        .map(|a| a.browser_download_url.clone())
        .unwrap_or_else(|| {
            format!(
                "https://codeberg.org/mikf/gallery-dl/releases/download/{}/{exe_name}",
                release.tag_name
            )
        });
    let asset_size = matching_asset.map(|a| a.size).unwrap_or(0);

    if is_newer_version(&current_version, &latest_version) {
        EngineUpdateCheckResult::UpdateAvailable {
            current_version,
            latest_version,
            download_url,
            asset_size,
        }
    } else {
        EngineUpdateCheckResult::UpToDate { current_version }
    }
}

pub fn download_and_update(download_url: &str, expected_version: &str) -> Result<String, String> {
    let target_dir = Downloader::get_user_engine_directory();
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("No se pudo crear directorio del motor: {e}"))?;

    let target_file = Downloader::get_user_engine_executable();
    let temp_file = target_dir.join(format!("{}.part", Downloader::get_executable_name()));

    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSL",
        "--fail",
        "--max-time",
        "300",
        "-H",
        "User-Agent: GalleryDL-GUI",
        "-o",
        &temp_file.to_string_lossy(),
        download_url,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd
        .output()
        .map_err(|e| format!("No se pudo ejecutar descarga del motor: {e}"))?;
    if !output.status.success() {
        let _ = fs::remove_file(&temp_file);
        return Err(format!(
            "Fallo al descargar ejecutable desde {download_url}"
        ));
    }

    fs::rename(&temp_file, &target_file).map_err(|e| {
        let _ = fs::remove_file(&temp_file);
        format!("No se pudo reemplazar el binario del motor: {e}")
    })?;

    Ok(Downloader::get_active_engine_version().unwrap_or_else(|| expected_version.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_versiones_semanticas_correctamente_para_actualizaciones_de_motor() {
        assert!(is_newer_version("1.31.7", "1.32.19"));
        assert!(is_newer_version("v1.31.7", "v1.32.19"));
        assert!(is_newer_version("1.32.17", "1.32.19"));
        assert!(!is_newer_version("1.32.19", "1.32.19"));
        assert!(!is_newer_version("1.32.19", "1.31.7"));
        assert!(!is_newer_version("2.0.0", "1.32.19"));
        assert!(is_newer_version("Desconocida", "1.32.19"));
    }
}
