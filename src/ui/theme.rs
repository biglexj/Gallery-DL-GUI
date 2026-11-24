//! Roles de color de la aplicación nativa de Gallery-DL GUI.
//!
//! **Aurora** consume los tokens globales de Core (`biglex-app-base`, versión `1.0.0`).
//! La copia empaquetada con la compilación vive en
//! `assets/tokens/biglex-app-base.json` —su origen y su procedimiento de
//! actualización están en `assets/tokens/README.md`— y el test
//! `aurora_matches_vendored_tokens` comprueba que los valores de este módulo no se
//! desvían de esa copia.
//!
//! **Clásico** conserva literalmente los roles de color originales de
//! Gallery-DL GUI (preservados de la edición histórica `v-kmp`).

use serde::{Deserialize, Serialize};

/// Copia de los tokens empaquetada con la compilación.
#[cfg_attr(not(test), allow(dead_code))]
const VENDORED_TOKENS: &str = include_str!("../../assets/tokens/biglex-app-base.json");

/// Versión de la paleta declarada por la copia de tokens empaquetada.
#[cfg_attr(not(test), allow(dead_code))]
pub fn palette_version() -> &'static str {
    const KEY: &str = "\"version\": \"";
    let Some(start) = VENDORED_TOKENS.find(KEY) else {
        return "desconocida";
    };
    let start = start + KEY.len();
    let Some(end) = VENDORED_TOKENS[start..].find('"') else {
        return "desconocida";
    };
    &VENDORED_TOKENS[start..start + end]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum ThemeName {
    #[default]
    Aurora,
    Classic,
}

#[allow(dead_code)]
impl ThemeName {
    pub fn label(self) -> &'static str {
        match self {
            ThemeName::Aurora => "Aurora",
            ThemeName::Classic => "Clásico",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ThemeName::Aurora => "aurora",
            ThemeName::Classic => "classic",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "aurora" => Some(ThemeName::Aurora),
            "classic" | "clasico" | "clásico" => Some(ThemeName::Classic),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[allow(dead_code)]
impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "Sistema",
            ThemeMode::Light => "Claro",
            ThemeMode::Dark => "Oscuro",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::System,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "system" | "automatic" | "auto" => Some(ThemeMode::System),
            "light" | "claro" => Some(ThemeMode::Light),
            "dark" | "oscuro" => Some(ThemeMode::Dark),
            _ => None,
        }
    }
}

/// Preferencia de apariencia: el tema elegido y el modo de resolución.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Appearance {
    pub theme: ThemeName,
    pub mode: ThemeMode,
}

impl Default for Appearance {
    /// Aurora es el predeterminado para instalaciones nuevas; el modo automático
    /// sigue al sistema mientras el usuario no elija lo contrario.
    fn default() -> Self {
        Self {
            theme: ThemeName::Aurora,
            mode: ThemeMode::System,
        }
    }
}

impl Appearance {
    /// Modo efectivo: el elegido o el del sistema cuando la preferencia es automática.
    pub fn resolved_dark(&self, system_dark: bool) -> bool {
        match self.mode {
            ThemeMode::System => system_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        }
    }
}

/// Roles de color resueltos, en hexadecimal `0xRRGGBB` (y `0xRRGGBBAA` para fondos con opacidad o velos).
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Palette {
    pub background: u32,
    pub surface: u32,
    pub surface_raised: u32,
    pub surface_variant: u32,
    pub surface_muted: u32,
    pub foreground: u32,
    pub secondary_foreground: u32,
    pub outline: u32,
    pub border_subtle: u32,
    pub control_border: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub accent_foreground: u32,
    pub primary_container: u32,
    pub on_primary_container: u32,
    pub secondary: u32,
    pub on_secondary: u32,
    pub secondary_container: u32,
    pub on_secondary_container: u32,
    pub accent_hover: u32,
    pub accent_pressed: u32,
    pub surface_hover: u32,
    pub surface_raised_hover: u32,
    pub surface_pressed: u32,
    pub selection: u32,
    pub focus_ring: u32,
    pub disabled_surface: u32,
    pub disabled_foreground: u32,
    pub error: u32,
    pub on_error: u32,
    pub donate_bg: u32,
    pub donate_fg: u32,
    pub scrim: u32,
}

/// Paleta de Aurora tal como la define Core (`biglex-app-base.json` v1.0.0).
pub const fn aurora(dark: bool) -> Palette {
    if dark {
        Palette {
            background: 0x020908,
            surface: 0x071512,
            surface_raised: 0x0B1D18,
            surface_variant: 0x0B1D18,
            surface_muted: 0x0B1D1899,
            foreground: 0xFFFFFF,
            secondary_foreground: 0xFFFFFF,
            outline: 0x5A8377,
            border_subtle: 0x28453E,
            control_border: 0x5A8377,
            accent: 0x00C9B9,
            on_accent: 0x000000,
            accent_foreground: 0x00C9B9,
            primary_container: 0x12352D,
            on_primary_container: 0xFFFFFF,
            secondary: 0x00C9B9,
            on_secondary: 0x000000,
            secondary_container: 0x12352D,
            on_secondary_container: 0xFFFFFF,
            accent_hover: 0x40DFD1,
            accent_pressed: 0x00AB9D,
            surface_hover: 0x10211C,
            surface_raised_hover: 0x142923,
            surface_pressed: 0x091713,
            selection: 0x12352D,
            focus_ring: 0x00C9B9,
            disabled_surface: 0x142723,
            disabled_foreground: 0x93AAA3,
            error: 0xFF5252,
            on_error: 0x000000,
            donate_bg: 0x00C9B9,
            donate_fg: 0x000000,
            scrim: 0x0000008F,
        }
    } else {
        Palette {
            background: 0xFAFFFD,
            surface: 0xF6FBF9,
            surface_raised: 0xEAF6F1,
            surface_variant: 0xEAF6F1,
            surface_muted: 0xEAF6F1B3,
            foreground: 0x000000,
            secondary_foreground: 0x000000,
            outline: 0x69877E,
            border_subtle: 0xC3DAD3,
            control_border: 0x69877E,
            accent: 0x00C9B9,
            on_accent: 0x000000,
            accent_foreground: 0x00695F,
            primary_container: 0xD4EFE8,
            on_primary_container: 0x000000,
            secondary: 0x00695F,
            on_secondary: 0xFFFFFF,
            secondary_container: 0xD4EFE8,
            on_secondary_container: 0x000000,
            accent_hover: 0x40DFD1,
            accent_pressed: 0x00AB9D,
            surface_hover: 0xFBFEFC,
            surface_raised_hover: 0xF2FAF6,
            surface_pressed: 0xDEEEE7,
            selection: 0xD4EFE8,
            focus_ring: 0x00695F,
            disabled_surface: 0xE2EBE7,
            disabled_foreground: 0x51665E,
            error: 0xD32F2F,
            on_error: 0xFFFFFF,
            donate_bg: 0x00C9B9,
            donate_fg: 0x000000,
            scrim: 0x00000052,
        }
    }
}

/// Paleta clásica de Gallery-DL GUI, tomada literalmente de `GalleryDLTheme.kt`.
pub const fn classic(dark: bool) -> Palette {
    if dark {
        Palette {
            background: 0x141218,
            surface: 0x141218,
            surface_raised: 0x211F26,
            surface_variant: 0x49454F,
            surface_muted: 0x49454F66,
            foreground: 0xE6E1E5,
            secondary_foreground: 0xCAC4D0,
            outline: 0x938F99,
            border_subtle: 0x49454F,
            control_border: 0x938F99,
            accent: 0xD0BCFF,
            on_accent: 0x381E72,
            accent_foreground: 0xD0BCFF,
            primary_container: 0x4F378B,
            on_primary_container: 0xEADDFF,
            secondary: 0xCCC2DC,
            on_secondary: 0x332D41,
            secondary_container: 0x4A4458,
            on_secondary_container: 0xE8DEF8,
            accent_hover: 0xEADDFF,
            accent_pressed: 0x4F378B,
            surface_hover: 0x49454F,
            surface_raised_hover: 0x4A4458,
            surface_pressed: 0x332D41,
            selection: 0x4F378B,
            focus_ring: 0xD0BCFF,
            disabled_surface: 0x49454F,
            disabled_foreground: 0x938F99,
            error: 0xF2B8B5,
            on_error: 0x601410,
            donate_bg: 0x00796B,
            donate_fg: 0xFFFFFF,
            scrim: 0x0000008F,
        }
    } else {
        Palette {
            background: 0xFEF7FF,
            surface: 0xFEF7FF,
            surface_raised: 0xF3EDF7,
            surface_variant: 0xE7E0EC,
            surface_muted: 0xE7E0EC66,
            foreground: 0x1D1B20,
            secondary_foreground: 0x49454F,
            outline: 0x79747E,
            border_subtle: 0xE7E0EC,
            control_border: 0x79747E,
            accent: 0x6750A4,
            on_accent: 0xFFFFFF,
            accent_foreground: 0x6750A4,
            primary_container: 0xEADDFF,
            on_primary_container: 0x21005D,
            secondary: 0x625B71,
            on_secondary: 0xFFFFFF,
            secondary_container: 0xE8DEF8,
            on_secondary_container: 0x1D192B,
            accent_hover: 0x7F67BE,
            accent_pressed: 0x4F378B,
            surface_hover: 0xE7E0EC,
            surface_raised_hover: 0xE8DEF8,
            surface_pressed: 0xD0BCFF,
            selection: 0xEADDFF,
            focus_ring: 0x6750A4,
            disabled_surface: 0xE7E0EC,
            disabled_foreground: 0x79747E,
            error: 0xB3261E,
            on_error: 0xFFFFFF,
            donate_bg: 0x00796B,
            donate_fg: 0xFFFFFF,
            scrim: 0x00000052,
        }
    }
}

/// Paleta del tema elegido en el modo resuelto.
pub fn palette(theme: ThemeName, dark: bool) -> Palette {
    match theme {
        ThemeName::Aurora => aurora(dark),
        ThemeName::Classic => classic(dark),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(value: u32) -> String {
        format!("#{:06X}", value)
    }

    fn assert_token(tokens: &str, key: &str, value: u32) {
        let expected = format!("\"{key}\": \"{}\"", hex(value));
        assert!(
            tokens.contains(&expected),
            "Los tokens empaquetados no contienen {expected}"
        );
    }

    #[test]
    fn aurora_matches_vendored_tokens() {
        for dark in [false, true] {
            let palette = aurora(dark);
            let mode = if dark { "dark" } else { "light" };
            let tokens = VENDORED_TOKENS
                .split_once(&format!("\"{mode}\""))
                .expect("El modo de la copia de tokens debe existir.")
                .1;
            assert_token(tokens, "background", palette.background);
            assert_token(tokens, "surface", palette.surface);
            assert_token(tokens, "surfaceRaised", palette.surface_raised);
            assert_token(tokens, "foreground", palette.foreground);
            assert_token(tokens, "borderSubtle", palette.border_subtle);
            assert_token(tokens, "accent", palette.accent);
            assert_token(tokens, "onAccent", palette.on_accent);
            assert_token(tokens, "accentForeground", palette.accent_foreground);
            assert_token(tokens, "accentHover", palette.accent_hover);
            assert_token(tokens, "accentPressed", palette.accent_pressed);
            assert_token(tokens, "surfaceHover", palette.surface_hover);
            assert_token(tokens, "surfaceRaisedHover", palette.surface_raised_hover);
            assert_token(tokens, "surfacePressed", palette.surface_pressed);
            assert_token(tokens, "selection", palette.selection);
            assert_token(tokens, "controlBorder", palette.control_border);
            assert_token(tokens, "focusRing", palette.focus_ring);
            assert_token(tokens, "disabledSurface", palette.disabled_surface);
            assert_token(tokens, "disabledForeground", palette.disabled_foreground);
        }
    }

    #[test]
    fn aurora_text_is_not_dimmed() {
        assert_eq!(aurora(false).secondary_foreground, aurora(false).foreground);
        assert_eq!(aurora(true).secondary_foreground, aurora(true).foreground);
        assert_eq!(aurora(false).on_accent, 0x000000);
        assert_eq!(aurora(true).on_accent, 0x000000);
    }

    #[test]
    fn classic_matches_gallery_dl_theme_kt() {
        let light = classic(false);
        let dark = classic(true);
        assert_eq!(light.accent, 0x6750A4);
        assert_eq!(light.on_accent, 0xFFFFFF);
        assert_eq!(light.primary_container, 0xEADDFF);
        assert_eq!(light.on_primary_container, 0x21005D);
        assert_eq!(light.secondary, 0x625B71);
        assert_eq!(light.secondary_container, 0xE8DEF8);
        assert_eq!(light.on_secondary_container, 0x1D192B);
        assert_eq!(light.background, 0xFEF7FF);
        assert_eq!(light.surface, 0xFEF7FF);
        assert_eq!(light.foreground, 0x1D1B20);
        assert_eq!(light.surface_variant, 0xE7E0EC);
        assert_eq!(light.secondary_foreground, 0x49454F);
        assert_eq!(light.outline, 0x79747E);

        assert_eq!(dark.accent, 0xD0BCFF);
        assert_eq!(dark.on_accent, 0x381E72);
        assert_eq!(dark.primary_container, 0x4F378B);
        assert_eq!(dark.on_primary_container, 0xEADDFF);
        assert_eq!(dark.secondary, 0xCCC2DC);
        assert_eq!(dark.secondary_container, 0x4A4458);
        assert_eq!(dark.on_secondary_container, 0xE8DEF8);
        assert_eq!(dark.background, 0x141218);
        assert_eq!(dark.surface, 0x141218);
        assert_eq!(dark.foreground, 0xE6E1E5);
        assert_eq!(dark.surface_variant, 0x49454F);
        assert_eq!(dark.secondary_foreground, 0xCAC4D0);
        assert_eq!(dark.outline, 0x938F99);
    }

    #[test]
    fn mode_resolution_follows_the_preference() {
        let automatic = Appearance {
            theme: ThemeName::Aurora,
            mode: ThemeMode::System,
        };
        assert!(automatic.resolved_dark(true));
        assert!(!automatic.resolved_dark(false));

        let light = Appearance {
            theme: ThemeName::Aurora,
            mode: ThemeMode::Light,
        };
        assert!(!light.resolved_dark(true));

        let dark = Appearance {
            theme: ThemeName::Classic,
            mode: ThemeMode::Dark,
        };
        assert!(dark.resolved_dark(false));
    }

    #[test]
    fn new_installations_start_on_aurora() {
        let appearance = Appearance::default();
        assert_eq!(appearance.theme, ThemeName::Aurora);
        assert_eq!(appearance.mode, ThemeMode::System);
    }

    #[test]
    fn the_vendored_copy_declares_the_pinned_version() {
        assert_eq!(palette_version(), "1.0.0");
        assert!(VENDORED_TOKENS.contains("\"id\": \"biglex-app-base\""));
    }
}
