//! Iconos de Gallery-DL GUI basados en Material Icons (Material Design, relleno, 24×24).
//!
//! Los SVG son máscaras monocromas: GPUI los tiñe con `text_color`, por lo que se adaptan
//! automáticamente a los modos claro y oscuro y a los temas Aurora y Clásico.
//! GitHub no existe en Material Icons; se usa la marca oficial (Simple Icons) con el mismo
//! lienzo de 24×24 para mantener la coherencia visual.

use gpui::{AssetSource, Hsla, IntoElement, Result, SharedString, Styled, px, svg};
use std::borrow::Cow;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum IconType {
    System,
    Sun,
    Moon,
    Settings,
    Info,
    Folder,
    Globe,
    BiglexWeb,
    Trash,
    Refresh,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    Paste,
    Clear,
    Heart,
    Coffee,
    ExternalLink,
    Sparkles,
    Clock,
    Github,
    Bug,
    Shield,
}

const ALL_ICONS: [IconType; 23] = [
    IconType::System,
    IconType::Sun,
    IconType::Moon,
    IconType::Settings,
    IconType::Info,
    IconType::Folder,
    IconType::Globe,
    IconType::BiglexWeb,
    IconType::Trash,
    IconType::Refresh,
    IconType::ChevronDown,
    IconType::ChevronUp,
    IconType::ChevronRight,
    IconType::Paste,
    IconType::Clear,
    IconType::Heart,
    IconType::Coffee,
    IconType::ExternalLink,
    IconType::Sparkles,
    IconType::Clock,
    IconType::Github,
    IconType::Bug,
    IconType::Shield,
];

impl IconType {
    pub fn asset_path(self) -> &'static str {
        match self {
            IconType::System => "icons/system.svg",
            IconType::Sun => "icons/sun.svg",
            IconType::Moon => "icons/moon.svg",
            IconType::Settings => "icons/settings.svg",
            IconType::Info => "icons/info.svg",
            IconType::Folder => "icons/folder.svg",
            IconType::Globe => "icons/globe.svg",
            IconType::BiglexWeb => "icons/biglexj-symbol.svg",
            IconType::Trash => "icons/trash.svg",
            IconType::Refresh => "icons/refresh.svg",
            IconType::ChevronDown => "icons/chevron-down.svg",
            IconType::ChevronUp => "icons/chevron-up.svg",
            IconType::ChevronRight => "icons/chevron-right.svg",
            IconType::Paste => "icons/paste.svg",
            IconType::Clear => "icons/clear.svg",
            IconType::Heart => "icons/heart.svg",
            IconType::Coffee => "icons/coffee.svg",
            IconType::ExternalLink => "icons/external-link.svg",
            IconType::Sparkles => "icons/sparkles.svg",
            IconType::Clock => "icons/clock.svg",
            IconType::Github => "icons/github.svg",
            IconType::Bug => "icons/bug.svg",
            IconType::Shield => "icons/shield.svg",
        }
    }

    fn svg_bytes(self) -> &'static [u8] {
        match self {
            // desktop_windows
            IconType::System => material_svg!(
                "M21 2H3c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h7v2H8v2h8v-2h-2v-2h7c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm0 14H3V4h18v12z"
            ),
            // light_mode
            IconType::Sun => material_svg!(
                "M6.76 4.84l-1.8-1.79-1.41 1.41 1.79 1.79 1.42-1.41zM4 10.5H1v2h3v-2zm9-9.95h-2V3.5h2V.55zm7.45 3.91l-1.41-1.41-1.79 1.79 1.41 1.41 1.79-1.79zm-3.21 13.7l1.79 1.8 1.41-1.41-1.8-1.79-1.4 1.4zM20 10.5v2h3v-2h-3zm-8-5c-3.31 0-6 2.69-6 6s2.69 6 6 6 6-2.69 6-6-2.69-6-6-6zm-1 16.95h2V19.5h-2v2.95zm-7.45-3.91l1.41 1.41 1.79-1.8-1.41-1.41-1.79 1.8z"
            ),
            // dark_mode
            IconType::Moon => material_svg!(
                "M12 3c-4.97 0-9 4.03-9 9s4.03 9 9 9 9-4.03 9-9c0-.46-.04-.92-.1-1.36-.98 1.37-2.58 2.26-4.4 2.26-2.98 0-5.4-2.42-5.4-5.4 0-1.81.89-3.42 2.26-4.4-.44-.06-.9-.1-1.36-.1z"
            ),
            // settings
            IconType::Settings => material_svg!(
                "M19.14 12.94c.04-.3.06-.61.06-.94 0-.32-.02-.64-.07-.94l2.03-1.58c.18-.14.23-.41.12-.61l-1.92-3.32c-.12-.22-.37-.29-.59-.22l-2.39.96c-.5-.38-1.03-.7-1.62-.94l-.36-2.54c-.04-.24-.24-.41-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.57-1.62.94l-2.39-.96c-.22-.08-.47 0-.59.22L2.74 8.87c-.12.21-.08.47.12.61l2.03 1.58c-.05.3-.09.63-.09.94s.02.64.07.94l-2.03 1.58c-.18.14-.23.41-.12.61l1.92 3.32c.12.22.37.29.59.22l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96c.22.08.47 0 .59-.22l1.92-3.32c.12-.22.07-.47-.12-.61l-2.01-1.58zM12 15.6c-1.98 0-3.6-1.62-3.6-3.6s1.62-3.6 3.6-3.6 3.6 1.62 3.6 3.6-1.62 3.6-3.6 3.6z"
            ),
            // info
            IconType::Info => material_svg!(
                "M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-6h2v6zm0-8h-2V7h2v2z"
            ),
            // watch_later (reloj relleno)
            IconType::Clock => material_svg!(
                "M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm3.55 13.8L11 13.07V7h1.5v5.25l3.82 2.29-.77 1.26z"
            ),
            // folder
            IconType::Folder => material_svg!(
                "M10 4H4c-1.1 0-1.99.9-1.99 2L2 18c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z"
            ),
            IconType::Bug => {
                br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8"><path d="M9 3l1 3m5-3-1 3M6 13H2m20 0h-4M6 9 3 7m15 2 3-2M6 17l-3 3m15-3 3 3M12 8v12m-6-9a6 6 0 0 1 12 0v4a6 6 0 0 1-12 0Z"/></svg>"#
            }
            IconType::Shield => {
                br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8"><path d="M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Zm-4-10 3 3 5-6"/></svg>"#
            }
            IconType::BiglexWeb => {
                include_bytes!("../../assets/branding/icons/biglexj-symbol-white.svg")
            }
            // language
            IconType::Globe => material_svg!(
                "M11.99 2C6.47 2 2 6.48 2 12s4.47 10 9.99 10C17.52 22 22 17.52 22 12S17.52 2 11.99 2zm6.93 6h-2.95c-.32-1.25-.78-2.45-1.38-3.56 1.84.63 3.37 1.91 4.33 3.56zM12 4.04c.83 1.2 1.48 2.53 1.91 3.96h-3.82c.43-1.43 1.08-2.76 1.91-3.96zM4.26 14C4.1 13.36 4 12.69 4 12s.1-1.36.26-2h3.38c-.08.66-.14 1.32-.14 2 0 .68.06 1.34.14 2H4.26zm.82 2h2.95c.32 1.25.78 2.45 1.38 3.56-1.84-.63-3.37-1.9-4.33-3.56zm2.95-8H5.08c.96-1.66 2.49-2.93 4.33-3.56C8.81 5.55 8.35 6.75 8.03 8zM12 19.96c-.83-1.2-1.48-2.53-1.91-3.96h3.82c-.43 1.43-1.08 2.76-1.91 3.96zM14.34 14H9.66c-.09-.66-.16-1.32-.16-2 0-.68.07-1.35.16-2h4.68c.09.65.16 1.32.16 2 0 .68-.07 1.34-.16 2zm.25 5.56c.6-1.11 1.06-2.31 1.38-3.56h2.95c-.96 1.65-2.49 2.93-4.33 3.56zM16.36 14c.08-.66.14-1.32.14-2 0-.68-.06-1.34-.14-2h3.38c.16.64.26 1.31.26 2s-.1 1.36-.26 2h-3.38z"
            ),
            // delete
            IconType::Trash => material_svg!(
                "M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"
            ),
            // refresh
            IconType::Refresh => material_svg!(
                "M17.65 6.35C16.2 4.9 14.21 4 12 4c-4.42 0-7.99 3.58-7.99 8s3.57 8 7.99 8c3.73 0 6.84-2.55 7.73-6h-2.08c-.82 2.33-3.04 4-5.65 4-3.31 0-6-2.69-6-6s2.69-6 6-6c1.66 0 3.14.69 4.22 1.78L13 11h7V4l-2.35 2.35z"
            ),
            // expand_more
            IconType::ChevronDown => material_svg!("M16.59 8.59L12 13.17 7.41 8.59 6 10l6 6 6-6z"),
            // expand_less
            IconType::ChevronUp => material_svg!("M12 8l-6 6 1.41 1.41L12 10.83l4.59 4.58L18 14z"),
            // chevron_right
            IconType::ChevronRight => {
                material_svg!("M10 6L8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z")
            }
            // content_paste
            IconType::Paste => material_svg!(
                "M19 2h-4.18C14.4.84 13.3 0 12 0c-1.3 0-2.4.84-2.82 2H5c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm-7 0c.55 0 1 .45 1 1s-.45 1-1 1-1-.45-1-1 .45-1 1-1zm7 18H5V4h2v3h10V4h2v16z"
            ),
            // close
            IconType::Clear => material_svg!(
                "M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
            ),
            // favorite
            IconType::Heart => material_svg!(
                "M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"
            ),
            // coffee
            IconType::Coffee => material_svg!(
                "M18.5 3H6c-1.1 0-2 .9-2 2v5.71c0 3.83 2.95 7.18 6.78 7.29 3.96.12 7.22-3.06 7.22-7v-1h.5c1.93 0 3.5-1.57 3.5-3.5S20.43 3 18.5 3zM16 5v3H6V5h10zm2.5 3H18V5h.5c.83 0 1.5.67 1.5 1.5S19.33 8 18.5 8zM4 19h16v2H4z"
            ),
            // open_in_new
            IconType::ExternalLink => material_svg!(
                "M19 19H5V5h7V3H5c-1.11 0-2 .9-2 2v14c0 1.1.89 2 2 2h14c1.1 0 2-.9 2-2v-7h-2v7zM14 3v2h3.59l-9.83 9.83 1.41 1.41L19 6.41V10h2V3h-7z"
            ),
            // auto_awesome
            IconType::Sparkles => material_svg!(
                "M19 9l1.25-2.75L23 5l-2.75-1.25L19 1l-1.25 2.75L15 5l2.75 1.25L19 9zm-7.5.5L9 4 6.5 9.5 1 12l5.5 2.5L9 20l2.5-5.5L17 12l-5.5-2.5zM19 15l-1.25 2.75L15 19l2.75 1.25L19 23l1.25-2.75L23 19l-2.75-1.25L19 15z"
            ),
            // GitHub (marca oficial, Simple Icons)
            IconType::Github => material_svg!(
                "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"
            ),
        }
    }
}

/// Construye un SVG Material (relleno, 24×24) a partir del `path` de un icono.
macro_rules! material_svg {
    ($path:expr) => {
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#000000"><path d=""##,
            $path,
            r##""/></svg>"##
        )
        .as_bytes()
    };
}
use material_svg;

pub struct GalleryAssets;

impl AssetSource for GalleryAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(ALL_ICONS
            .iter()
            .find(|icon| icon.asset_path() == path)
            .map(|icon| Cow::Borrowed(icon.svg_bytes())))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if path == "icons" || path.is_empty() {
            Ok(ALL_ICONS
                .iter()
                .map(|icon| SharedString::from(icon.asset_path()))
                .collect())
        } else {
            Ok(vec![])
        }
    }
}

pub fn app_icon(icon: IconType, size_px: f32, color: impl Into<Hsla>) -> impl IntoElement {
    svg()
        .path(icon.asset_path())
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color.into())
}
