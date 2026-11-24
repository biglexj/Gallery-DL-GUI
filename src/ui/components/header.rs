//! Cabecera principal: logotipo, título, selector de modo y accesos a «Acerca de» y «Ajustes».

use crate::ui::{
    app::GalleryDlApp,
    icons::{IconType, app_icon},
    modals::DialogTab,
    theme::{Palette, ThemeMode},
};
use gpui::{Context, FontWeight, div, prelude::*, px, rgb, rgba};

fn mode_icon(mode: ThemeMode) -> IconType {
    match mode {
        ThemeMode::System => IconType::System,
        ThemeMode::Light => IconType::Sun,
        ThemeMode::Dark => IconType::Moon,
    }
}

impl GalleryDlApp {
    pub fn render_header(&self, palette: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let current_mode = self.settings.appearance.mode;

        div()
            .w_full()
            .pb_1()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(gpui::img(self.logo.clone()).size(px(56.)).flex_shrink_0())
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette.accent_foreground))
                                    .truncate()
                                    .child("Gallery-DL GUI"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .truncate()
                                    .child("Descargador de galerías de imágenes rápido y flexible"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    // 1. Icono de Modo de Tema (Sistema -> Claro -> Oscuro)
                    .child(
                        div()
                            .id("header-mode-btn")
                            .cursor_pointer()
                            .size(px(40.))
                            .rounded(px(10.))
                            .bg(rgba(palette.surface_muted))
                            .border_1()
                            .border_color(rgb(palette.border_subtle))
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(rgb(palette.surface_hover)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.cycle_mode(cx);
                            }))
                            .child(app_icon(
                                mode_icon(current_mode),
                                20.0,
                                rgb(palette.secondary_foreground),
                            )),
                    )
                    // 2. Icono de Acerca de (por separado)
                    .child(
                        div()
                            .id("header-about-btn")
                            .cursor_pointer()
                            .size(px(40.))
                            .rounded(px(10.))
                            .bg(rgba(palette.surface_muted))
                            .border_1()
                            .border_color(rgb(palette.border_subtle))
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(rgb(palette.surface_hover)))
                            .on_click(cx.listener(|view, _, window, cx| {
                                view.open_dialog(DialogTab::About, window, cx);
                            }))
                            .child(app_icon(
                                IconType::Info,
                                20.0,
                                rgb(palette.secondary_foreground),
                            )),
                    )
                    // 3. Botón Ajustes
                    .child(
                        div()
                            .id("header-settings-btn")
                            .cursor_pointer()
                            .h(px(40.))
                            .px_4()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(rgb(palette.control_border))
                            .bg(rgba(0x00000000))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.foreground))
                            .hover(|s| s.bg(rgb(palette.surface_hover)))
                            .on_click(cx.listener(|view, _, window, cx| {
                                view.open_dialog(DialogTab::Settings, window, cx);
                            }))
                            .child(app_icon(
                                IconType::Settings,
                                17.0,
                                rgb(palette.accent_foreground),
                            ))
                            .child("Ajustes"),
                    ),
            )
    }
}
