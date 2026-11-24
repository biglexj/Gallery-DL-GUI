//! Contenido del modal «Ajustes»: apariencia, sistema, extensión, cookies y motor.

use crate::ui::{
    app::GalleryDlApp,
    components::controls::{chip_button, switch_control},
    icons::{IconType, app_icon},
    theme::{Palette, ThemeMode, ThemeName},
};
use gpui::{Context, FontWeight, div, prelude::*, px, rgb, rgba};

impl GalleryDlApp {
    pub(super) fn render_settings_modal_content(
        &self,
        is_mobile: bool,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cookie_text = self
            .cookie_status
            .clone()
            .unwrap_or_else(|| "Sesión para sitios restringidos.".into());
        let cookie_ok = cookie_text.starts_with("✅") || cookie_text.starts_with("Cargada");
        let cookie_color = if cookie_ok {
            rgb(palette.accent_foreground)
        } else {
            rgb(palette.secondary_foreground)
        };

        // 1. Apariencia y color: Tema (Aurora / Clásico) y Modo (Sistema / Claro / Oscuro)
        let appearance_row = div()
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette.foreground))
                                    .child("Tema de la aplicación"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child("Aurora (Ely turquesa) o tema Clásico original."),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(chip_button(
                                "settings-theme-aurora",
                                "Aurora",
                                self.settings.appearance.theme == ThemeName::Aurora,
                                aurora,
                                palette,
                                cx.listener(|view, _, _, cx| view.set_theme(ThemeName::Aurora, cx)),
                            ))
                            .child(chip_button(
                                "settings-theme-classic",
                                "Clásico",
                                self.settings.appearance.theme == ThemeName::Classic,
                                aurora,
                                palette,
                                cx.listener(|view, _, _, cx| {
                                    view.set_theme(ThemeName::Classic, cx)
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette.foreground))
                                    .child("Modo de color"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child("Sigue al sistema o fija modo claro u oscuro."),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .children([ThemeMode::System, ThemeMode::Light, ThemeMode::Dark].map(
                                |mode| {
                                    chip_button(
                                        format!("settings-mode-{}", mode.id()),
                                        mode.label(),
                                        self.settings.appearance.mode == mode,
                                        aurora,
                                        palette,
                                        cx.listener(move |view, _, _, cx| view.set_mode(mode, cx)),
                                    )
                                },
                            )),
                    ),
            );

        // 2. Iniciar con Windows & Minimizar al cerrar (2 columnas con min_w(0) para no cortar switches)
        let col_autostart = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.foreground))
                            .child("Iniciar con Windows"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.secondary_foreground))
                            .child("Abre la app al encender."),
                    ),
            )
            .child(switch_control(
                "switch-autostart",
                self.settings.auto_start,
                palette,
                cx.listener(|view, _, _, cx| {
                    view.toggle_auto_start(cx);
                }),
            ));

        let col_minimize = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.foreground))
                            .child("Minimizar al cerrar"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.secondary_foreground))
                            .child("Oculta en la bandeja al cerrar."),
                    ),
            )
            .child(switch_control(
                "switch-minimize",
                self.settings.minimize_to_tray,
                palette,
                cx.listener(|view, _, _, cx| {
                    view.toggle_minimize_to_tray(cx);
                }),
            ));

        let row_system = if is_mobile {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_3()
                .child(col_autostart)
                .child(col_minimize)
        } else {
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap_4()
                .child(col_autostart)
                .child(
                    div()
                        .w(px(1.))
                        .h(px(38.))
                        .flex_shrink_0()
                        .bg(rgb(palette.border_subtle)),
                )
                .child(col_minimize)
        };

        // 3. Extensión de navegador & Cookies de sesión
        let col_extension = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.foreground))
                            .child("Extensión de navegador"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.secondary_foreground))
                            .child(if self.extension_enabled {
                                "Conectada a Chrome/Edge."
                            } else {
                                "Sincroniza con un clic."
                            }),
                    ),
            )
            .child(switch_control(
                "switch-extension",
                self.extension_enabled,
                palette,
                cx.listener(|view, _, _, cx| {
                    view.extension_enabled = !view.extension_enabled;
                    if view.extension_enabled {
                        cx.open_url(
                            "https://github.com/biglexj/Gallery-DL-GUI/tree/main/extension#readme",
                        );
                    }
                    cx.notify();
                }),
            ));

        let col_cookies = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.foreground))
                            .child("Cookies de sesión"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cookie_color)
                            .truncate()
                            .child(cookie_text),
                    ),
            )
            .child(
                div()
                    .id("btn-load-cookie")
                    .cursor_pointer()
                    .flex_shrink_0()
                    .h(px(32.))
                    .px_3()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(palette.control_border))
                    .bg(rgba(0x00000000))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette.accent_foreground))
                    .hover(|s| s.bg(rgb(palette.surface_raised_hover)))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.replace_cookie_interactive(cx);
                    }))
                    .child("Cargar"),
            );

        let row_extension_cookies = if is_mobile {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_3()
                .child(col_extension)
                .child(col_cookies)
        } else {
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap_4()
                .child(col_extension)
                .child(
                    div()
                        .w(px(1.))
                        .h(px(38.))
                        .flex_shrink_0()
                        .bg(rgb(palette.border_subtle)),
                )
                .child(col_cookies)
        };

        // 4. Controlador del motor
        let engine_badge = self.engine_version.as_ref().map(|ver| {
            div()
                .rounded(px(6.))
                .bg(rgb(palette.primary_container))
                .px(px(6.))
                .py(px(2.))
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette.on_primary_container))
                .child(format!("v{ver}"))
        });

        let update_btn_bg = if self.is_updating_engine {
            rgb(palette.disabled_surface)
        } else {
            rgb(palette.accent)
        };
        let update_btn_fg = if self.is_updating_engine {
            rgb(palette.disabled_foreground)
        } else {
            rgb(palette.on_accent)
        };

        let row_engine = div()
            .w_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(palette.foreground))
                                            .child("Controlador del motor"),
                                    )
                                    .children(engine_badge),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child(
                                        "Motor extractor (gallery-dl) y componentes de descarga.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("btn-update-engine")
                            .cursor_pointer()
                            .flex_shrink_0()
                            .h(px(34.))
                            .px_4()
                            .rounded_full()
                            .bg(update_btn_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(update_btn_fg)
                            .when(!self.is_updating_engine, |el| {
                                el.hover(|s| s.bg(rgb(palette.accent_hover)))
                                    .active(|s| s.bg(rgb(palette.accent_pressed)))
                            })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.trigger_engine_update(cx);
                            }))
                            .child(app_icon(IconType::Refresh, 14.0, update_btn_fg))
                            .child(if self.is_updating_engine {
                                "Actualizando..."
                            } else {
                                "Actualizar motor"
                            }),
                    ),
            )
            .when_some(self.engine_status_message.as_ref(), |el, msg| {
                let is_err = msg.starts_with("⚠️");
                el.child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(if is_err {
                            palette.error
                        } else {
                            palette.accent_foreground
                        }))
                        .child(msg.clone()),
                )
            });

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .child(appearance_row)
            .child(div().w_full().h(px(1.)).bg(rgb(palette.border_subtle)))
            .child(row_system)
            .child(div().w_full().h(px(1.)).bg(rgb(palette.border_subtle)))
            .child(row_extension_cookies)
            .child(div().w_full().h(px(1.)).bg(rgb(palette.border_subtle)))
            .child(row_engine)
    }
}
