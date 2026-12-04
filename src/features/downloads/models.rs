//! Modelos de dominio, estructuras de carpetas, historial de descargas y utilidades de formato.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_VERSION: &str = "2.0.1";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum DirectoryStructure {
    #[default]
    Flat,
    CollectionOnly,
    AuthorCollection,
    Default,
}

impl DirectoryStructure {
    pub const ALL: [DirectoryStructure; 4] = [
        DirectoryStructure::Flat,
        DirectoryStructure::CollectionOnly,
        DirectoryStructure::AuthorCollection,
        DirectoryStructure::Default,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DirectoryStructure::Flat => "Sin Subcarpetas",
            DirectoryStructure::CollectionOnly => "Solo Carpeta de Colección",
            DirectoryStructure::AuthorCollection => "Autor / Colección",
            DirectoryStructure::Default => "Estructura Completa",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            DirectoryStructure::Flat => "Flat",
            DirectoryStructure::CollectionOnly => "CollectionOnly",
            DirectoryStructure::AuthorCollection => "AuthorCollection",
            DirectoryStructure::Default => "Default",
        }
    }

    #[allow(dead_code)]
    pub fn from_name(name: &str) -> Self {
        match name.trim() {
            "CollectionOnly" | "Solo Carpeta de Colección" => DirectoryStructure::CollectionOnly,
            "AuthorCollection" | "Autor / Colección" => DirectoryStructure::AuthorCollection,
            "Default" | "Estructura Completa" => DirectoryStructure::Default,
            _ => DirectoryStructure::Flat,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadHistoryItem {
    pub id: String,
    pub url: String,
    pub destination: String,
    pub timestamp: i64,
    pub status: String,
    #[serde(default = "default_structure_name")]
    pub directory_structure: String,
    #[serde(default)]
    pub downloaded_files: Vec<String>,
    #[serde(default)]
    pub output_directory: Option<String>,
    #[serde(default)]
    pub collection_title: Option<String>,
}

fn default_structure_name() -> String {
    "Default".to_string()
}

#[derive(Clone, Debug)]
pub enum DownloadEvent {
    Preparing,
    Log(String),
    Success {
        message: String,
        downloaded_files: Vec<String>,
        output_directory: Option<String>,
        collection_title: Option<String>,
    },
    Failure {
        error: String,
        downloaded_files: Vec<String>,
        output_directory: Option<String>,
        collection_title: Option<String>,
    },
}

pub fn current_time_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Formatea un timestamp en milisegundos UTC como `dd/MM/yyyy HH:mm:ss` (hora local aproximada o UTC).
pub fn format_timestamp(timestamp_ms: i64) -> String {
    let total_secs = (timestamp_ms / 1000).max(0);
    // Ajuste de zona horaria local en Windows (por defecto UTC-5 en el entorno si no se consulta Win32,
    // pero usamos cálculo civil exacto de Howard Hinnant).
    let local_secs = total_secs - 5 * 3600;
    let days = local_secs.div_euclid(86_400);
    let secs_of_day = local_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{d:02}/{m:02}/{year:04} {hour:02}:{minute:02}:{second:02}")
}

pub fn extract_last_path_segment(url: &str) -> String {
    let without_query = url.split('?').next().unwrap_or(url);
    let clean = without_query.trim().trim_end_matches('/');
    let segment = clean.rsplit('/').next().unwrap_or(clean);
    if !segment.trim().is_empty() {
        segment.to_string()
    } else {
        url.to_string()
    }
}

pub fn resolve_history_output_path(item: &DownloadHistoryItem) -> String {
    if let Some(dir) = &item.output_directory {
        if !dir.trim().is_empty() {
            return dir.clone();
        }
    }

    if let Some(first_file) = item.downloaded_files.first() {
        let path = Path::new(first_file);
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if let Some(parent) = canonical.parent() {
            let parent_str = parent.to_string_lossy().to_string();
            if !parent_str.trim().is_empty() {
                return parent_str;
            }
        }
    }

    item.destination.clone()
}

pub fn resolve_history_title(item: &DownloadHistoryItem) -> String {
    if let Some(title) = &item.collection_title {
        let trimmed = title.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    let output_directory = resolve_history_output_path(item);
    let output_name = Path::new(&output_directory)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let destination_name = Path::new(&item.destination)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    if !output_name.trim().is_empty() && !output_name.eq_ignore_ascii_case(&destination_name) {
        return output_name;
    }

    let segment = extract_last_path_segment(&item.url);
    let formatted: Vec<String> = segment
        .replace(['-', '_'], " ")
        .split(' ')
        .filter(|w| !w.trim().is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => {
                    let upper: String = first.to_uppercase().collect();
                    let rest: String = chars.collect();
                    format!("{upper}{rest}")
                }
                None => String::new(),
            }
        })
        .collect();

    let joined = formatted.join(" ");
    if joined.trim().is_empty() {
        segment
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muestra_el_titulo_exacto_de_la_coleccion_por_encima_de_la_carpeta() {
        let item = DownloadHistoryItem {
            id: "hist_1".into(),
            url: "https://www.deviantart.com/autor/gallery/123/high-school-dxd-eyecatches-s2".into(),
            destination: "D:\\Imágenes\\Descargas".into(),
            timestamp: 0,
            status: "Fallido".into(),
            directory_structure: "Default".into(),
            downloaded_files: vec![],
            output_directory: Some(
                "D:\\Imágenes\\Descargas\\High School DXD EyeCatches S2".into(),
            ),
            collection_title: Some("High School DXD EyeCatches S2".into()),
        };

        assert_eq!("High School DXD EyeCatches S2", resolve_history_title(&item));
        assert_eq!(
            "D:\\Imágenes\\Descargas\\High School DXD EyeCatches S2",
            resolve_history_output_path(&item)
        );
    }

    #[test]
    fn no_usa_descargas_como_titulo_cuando_falta_metadata_antigua() {
        let item = DownloadHistoryItem {
            id: "hist_2".into(),
            url: "https://www.deviantart.com/autor/gallery/123/high-school-dxd-eyecatches-s2".into(),
            destination: "D:\\Imágenes\\Descargas".into(),
            timestamp: 0,
            status: "Fallido".into(),
            directory_structure: "Default".into(),
            downloaded_files: vec![],
            output_directory: Some("D:\\Imágenes\\Descargas".into()),
            collection_title: None,
        };

        assert_eq!("High School Dxd Eyecatches S2", resolve_history_title(&item));
    }
}
