//! Parser de URIs y comandos del Aurora Synapse Protocol (`SynapseUriParser.kt`)
//! y registro del protocolo `gallerydl://` en HKCU (`WindowsProtocolRegistrar.kt`).

use serde_json::Value;
use std::collections::HashMap;
use std::process::Command;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SynapseAction {
    Download {
        url: String,
        destination: Option<String>,
        silent: bool,
        source: String,
    },
    Enqueue {
        url: String,
        source: String,
    },
    OpenFolder {
        path: Option<String>,
    },
    Focus,
}

pub struct SynapseUriParser;

impl SynapseUriParser {
    pub fn parse(raw_input: Option<&str>) -> Option<SynapseAction> {
        let input = raw_input?.trim();
        if input.is_empty() {
            return None;
        }

        if input.eq_ignore_ascii_case("FOCUS") {
            return Some(SynapseAction::Focus);
        }

        let lower = input.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return Some(SynapseAction::Download {
                url: input.to_string(),
                destination: None,
                silent: false,
                source: "DirectUrl".into(),
            });
        }

        if input.starts_with('{') && input.ends_with('}') {
            return Self::parse_json_payload(input);
        }

        if lower.starts_with("gallerydl://") || lower.starts_with("aurora-synapse://") {
            return Self::parse_uri(input);
        }

        None
    }

    fn parse_uri(uri_str: &str) -> Option<SynapseAction> {
        let (scheme, rest) = uri_str.split_once("://")?;
        let scheme_lower = scheme.to_ascii_lowercase();
        let (authority_and_path, raw_query) = match rest.split_once('?') {
            Some((ap, q)) => (ap, Some(q)),
            None => (rest, None),
        };

        let trimmed = authority_and_path.trim_matches('/');
        let (host, path) = match trimmed.split_once('/') {
            Some((h, p)) => (h.to_ascii_lowercase(), p.to_ascii_lowercase()),
            None => (trimmed.to_ascii_lowercase(), String::new()),
        };

        let action_name = if scheme_lower == "gallerydl" {
            if host.is_empty() { path } else { host }
        } else if scheme_lower == "aurora-synapse" && (host == "gallerydl" || host == "gallery-dl")
        {
            path
        } else {
            host
        };

        let query_params = Self::parse_query_params(raw_query);

        match action_name.as_str() {
            "download" => {
                let url = query_params.get("url")?.clone();
                let destination = query_params.get("dest").cloned();
                let silent = query_params
                    .get("silent")
                    .and_then(|s| s.parse::<bool>().ok())
                    .unwrap_or(false);
                let source = query_params
                    .get("source")
                    .cloned()
                    .unwrap_or_else(|| "UriScheme".into());
                Some(SynapseAction::Download {
                    url,
                    destination,
                    silent,
                    source,
                })
            }
            "enqueue" => {
                let url = query_params.get("url")?.clone();
                let source = query_params
                    .get("source")
                    .cloned()
                    .unwrap_or_else(|| "UriScheme".into());
                Some(SynapseAction::Enqueue { url, source })
            }
            "open_folder" | "openfolder" => {
                let path = query_params.get("path").cloned();
                Some(SynapseAction::OpenFolder { path })
            }
            "focus" => Some(SynapseAction::Focus),
            _ => None,
        }
    }

    fn parse_json_payload(json_str: &str) -> Option<SynapseAction> {
        let val: Value = serde_json::from_str(json_str).ok()?;
        let obj = val.as_object()?;

        let action = obj
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or("download")
            .to_ascii_lowercase();
        let url = obj.get("url").and_then(Value::as_str).map(String::from);
        let dest = obj
            .get("destination")
            .or_else(|| obj.get("dest"))
            .and_then(Value::as_str)
            .map(String::from);
        let source = obj
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or("JsonSynapse")
            .to_string();
        let silent = obj.get("silent").and_then(Value::as_bool).unwrap_or(false);

        match action.as_str() {
            "download" => url.map(|u| SynapseAction::Download {
                url: u,
                destination: dest,
                silent,
                source,
            }),
            "enqueue" => url.map(|u| SynapseAction::Enqueue { url: u, source }),
            "open_folder" | "openfolder" => Some(SynapseAction::OpenFolder { path: dest }),
            "focus" => Some(SynapseAction::Focus),
            _ => url.map(|u| SynapseAction::Download {
                url: u,
                destination: dest,
                silent,
                source,
            }),
        }
    }

    fn parse_query_params(raw_query: Option<&str>) -> HashMap<String, String> {
        let mut map = HashMap::new();
        let Some(query) = raw_query else {
            return map;
        };
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = match pair.split_once('=') {
                Some((k, v)) => (k, v),
                None => (pair, ""),
            };
            map.insert(
                url_decode(k).to_ascii_lowercase(),
                url_decode(v),
            );
        }
        map
    }
}

pub fn url_decode(input: &str) -> String {
    let mut bytes = Vec::with_capacity(input.len());
    let raw = input.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        match raw[i] {
            b'+' => {
                bytes.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < raw.len() => {
                if let (Some(h), Some(l)) = (
                    (raw[i + 1] as char).to_digit(16),
                    (raw[i + 2] as char).to_digit(16),
                ) {
                    bytes.push(((h << 4) | l) as u8);
                    i += 3;
                } else {
                    bytes.push(raw[i]);
                    i += 1;
                }
            }
            b => {
                bytes.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&bytes).to_string()
}

pub fn register_protocol_if_windows() {
    if !cfg!(target_os = "windows") {
        return;
    }
    let Ok(exe_file) = std::env::current_exe() else {
        return;
    };
    let exe_str = exe_file.to_string_lossy().to_string();
    let exe_clean = exe_str.strip_prefix(r"\\?\").unwrap_or(&exe_str).to_string();
    if exe_clean.to_ascii_lowercase().contains("\\target\\") {
        // Evitar sobrescribir la instalación estable cuando se ejecuta desde Cargo en desarrollo
        return;
    }

    std::thread::spawn(move || {
        let open_cmd = format!("\"{exe_clean}\" \"%1\"");
        let icon_val = format!("\"{exe_clean}\",0");
        let commands: [Vec<&str>; 4] = [
            vec![
                "add",
                r"HKCU\Software\Classes\gallerydl",
                "/ve",
                "/d",
                "URL:Gallery-DL Protocol",
                "/f",
            ],
            vec![
                "add",
                r"HKCU\Software\Classes\gallerydl",
                "/v",
                "URL Protocol",
                "/d",
                "",
                "/f",
            ],
            vec![
                "add",
                r"HKCU\Software\Classes\gallerydl\DefaultIcon",
                "/ve",
                "/d",
                &icon_val,
                "/f",
            ],
            vec![
                "add",
                r"HKCU\Software\Classes\gallerydl\shell\open\command",
                "/ve",
                "/d",
                &open_cmd,
                "/f",
            ],
        ];

        for args in commands {
            let mut cmd = Command::new("reg");
            cmd.args(&args);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            let _ = cmd.output();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_focus_action_keyword() {
        assert_eq!(
            SynapseUriParser::parse(Some("FOCUS")),
            Some(SynapseAction::Focus)
        );
    }

    #[test]
    fn parses_direct_http_and_https_urls() {
        assert_eq!(
            SynapseUriParser::parse(Some("http://example.com/art/123")),
            Some(SynapseAction::Download {
                url: "http://example.com/art/123".into(),
                destination: None,
                silent: false,
                source: "DirectUrl".into(),
            })
        );
        assert_eq!(
            SynapseUriParser::parse(Some("https://danbooru.donmai.us/posts/12345")),
            Some(SynapseAction::Download {
                url: "https://danbooru.donmai.us/posts/12345".into(),
                destination: None,
                silent: false,
                source: "DirectUrl".into(),
            })
        );
    }

    #[test]
    fn parses_gallerydl_protocol_uri_schemes() {
        let uri = "gallerydl://download?url=https%3A%2F%2Fwww.deviantart.com%2Fartist%2Fart%2F123&dest=D%3A%5CDownloads&silent=true";
        assert_eq!(
            SynapseUriParser::parse(Some(uri)),
            Some(SynapseAction::Download {
                url: "https://www.deviantart.com/artist/art/123".into(),
                destination: Some("D:\\Downloads".into()),
                silent: true,
                source: "UriScheme".into(),
            })
        );

        let enqueue_uri = "gallerydl://enqueue?url=https%3A%2F%2Fpixiv.net%2Fartworks%2F987654";
        assert_eq!(
            SynapseUriParser::parse(Some(enqueue_uri)),
            Some(SynapseAction::Enqueue {
                url: "https://pixiv.net/artworks/987654".into(),
                source: "UriScheme".into(),
            })
        );
    }

    #[test]
    fn parses_aurora_synapse_protocol_uri_schemes() {
        let uri = "aurora-synapse://gallerydl/download?url=https%3A%2F%2Fartstation.com%2Fartwork%2Fabc";
        assert_eq!(
            SynapseUriParser::parse(Some(uri)),
            Some(SynapseAction::Download {
                url: "https://artstation.com/artwork/abc".into(),
                destination: None,
                silent: false,
                source: "UriScheme".into(),
            })
        );
    }

    #[test]
    fn parses_json_payload_actions() {
        let json_download = r#"{"action":"download","url":"https://twitter.com/user/status/123","dest":"D:\\Art","silent":false}"#;
        assert_eq!(
            SynapseUriParser::parse(Some(json_download)),
            Some(SynapseAction::Download {
                url: "https://twitter.com/user/status/123".into(),
                destination: Some("D:\\Art".into()),
                silent: false,
                source: "JsonSynapse".into(),
            })
        );
    }

    #[test]
    fn returns_none_on_invalid_or_blank_inputs() {
        assert_eq!(SynapseUriParser::parse(Some("")), None);
        assert_eq!(SynapseUriParser::parse(Some("   ")), None);
        assert_eq!(SynapseUriParser::parse(None), None);
        assert_eq!(SynapseUriParser::parse(Some("random-invalid-string")), None);
    }
}
