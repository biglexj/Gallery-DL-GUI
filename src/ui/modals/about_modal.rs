//! Contenido del modal «Acerca de Gallery-DL GUI» alineado a la referencia unificada.

use crate::{
    features::{downloads::models::APP_VERSION, updates::app_updater},
    ui::{
        app::GalleryDlApp,
        icons::{IconType, app_icon},
        theme::Palette,
    },
};
use gpui::{Context, FontWeight, Hsla, SharedString, div, prelude::*, px, rgb, rgba};

fn about_pill(
    label: impl Into<SharedString>,
    bg: Hsla,
    fg: Hsla,
    border: Option<Hsla>,
    bold: bool,
) -> impl IntoElement {
    div()
        .rounded_full()
        .bg(bg)
        .when_some(border, |d, c| d.border_1().border_color(c))
        .px(px(10.0))
        .py(px(2.0))
        .text_size(px(12.0))
        .font_weight(if bold {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(fg)
        .child(label.into())
}

#[allow(clippy::too_many_arguments)]
fn support_card(
    id: &'static str,
    icon: IconType,
    title: &'static str,
    subtitle: &'static str,
    bg_rgba: u32,
    border_rgba: u32,
    hover_rgba: u32,
    icon_bg_rgba: u32,
    accent_rgb: u32,
    url: &'static str,
    palette: &Palette,
) -> impl IntoElement {
    div()
        .id(id)
        .cursor_pointer()
        .flex_1()
        .min_w(px(0.0))
        .rounded(px(12.0))
        .bg(rgba(bg_rgba))
        .border_1()
        .border_color(rgba(border_rgba))
        .px(px(12.0))
        .py(px(12.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .hover(move |s| s.bg(rgba(hover_rgba)))
        .on_click(move |_, _, cx| cx.open_url(url))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .size(px(32.0))
                        .rounded_full()
                        .bg(rgba(icon_bg_rgba))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(app_icon(icon, 16.0, rgb(accent_rgb))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette.foreground))
                                .truncate()
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(rgb(palette.secondary_foreground))
                                .truncate()
                                .child(subtitle),
                        ),
                ),
        )
        .child(app_icon(
            IconType::ExternalLink,
            14.0,
            rgb(palette.secondary_foreground),
        ))
}

fn about_link(
    id: &'static str,
    icon: IconType,
    icon_size: f32,
    label: &'static str,
    url: &'static str,
    palette: &Palette,
) -> impl IntoElement {
    let hover_bg = rgb(palette.surface_raised_hover);
    let hover_border = rgb(palette.accent_foreground);
    div()
        .id(id)
        .cursor_pointer()
        .h(px(30.0))
        .px(px(12.0))
        .rounded(px(8.0))
        .bg(rgba(palette.surface_muted))
        .border_1()
        .border_color(rgb(palette.border_subtle))
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(palette.foreground))
        .hover(move |s| s.bg(hover_bg).border_color(hover_border))
        .on_click(move |_, _, cx| cx.open_url(url))
        .child(app_icon(
            icon,
            icon_size,
            rgb(palette.secondary_foreground),
        ))
        .child(label)
}

impl GalleryDlApp {
    pub(super) fn render_about_modal_content(
        &self,
        compact: bool,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (ver_bg, ver_fg) = if aurora {
            (rgb(palette.selection), rgb(palette.accent_foreground))
        } else {
            (
                rgb(palette.primary_container),
                rgb(palette.on_primary_container),
            )
        };

        let support_cards = if compact {
            div().w_full().flex().flex_col().gap(px(8.0))
        } else {
            div().w_full().flex().flex_row().gap(px(12.0))
        }
        .child(support_card(
            "btn-donate-card",
            IconType::Heart,
            "Donaciones Oficiales",
            "Yape, Plin y transferencias directas",
            0xEC489924,
            0xEC489952,
            0xEC489938,
            0xEC489930,
            0xEC4899,
            "https://www.biglexj.com/donaciones",
            palette,
        ))
        .child(support_card(
            "btn-bmac-card",
            IconType::Coffee,
            "Buy Me a Coffee",
            "Apoyo para café y servidores",
            0xF59E0B24,
            0xF59E0B52,
            0xF59E0B38,
            0xF59E0B30,
            0xF59E0B,
            "https://buymeacoffee.com/biglexj",
            palette,
        ));

        let update_avail = matches!(
            self.app_update_state,
            app_updater::State::Done(app_updater::Outcome::Available(_))
        );
        let checking = matches!(self.app_update_state, app_updater::State::Checking);
        let failed = matches!(self.app_update_state, app_updater::State::Failed(_));

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            // 1. Tarjeta superior de identidad con badges de versión, plataforma, licencia y autoría
            .child(
                div()
                    .w_full()
                    .rounded(px(16.0))
                    .bg(rgba(palette.surface_muted))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .p(px(16.0))
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        div()
                            .size(px(56.0))
                            .flex_shrink_0()
                            .rounded(px(12.0))
                            .bg(rgb(palette.surface))
                            .border_1()
                            .border_color(rgb(palette.border_subtle))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(gpui::img(self.logo.clone()).size(px(42.0))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(18.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette.foreground))
                                    .truncate()
                                    .child("Gallery-DL GUI Desktop"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child("Descargador de galerías de imágenes, álbumes y contenido multimedia en calidad original."),
                            )
                            .child(
                                div()
                                    .pt(px(4.0))
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(about_pill(
                                        format!("v{APP_VERSION}"),
                                        ver_bg.into(),
                                        ver_fg.into(),
                                        None,
                                        true,
                                    ))
                                    .child(about_pill(
                                        "Windows 64-bit",
                                        rgb(palette.surface).into(),
                                        rgb(palette.foreground).into(),
                                        Some(rgb(palette.border_subtle).into()),
                                        false,
                                    ))
                                    .child(about_pill(
                                        "Licencia GPL-2.0",
                                        rgb(palette.selection).into(),
                                        rgb(palette.accent_foreground).into(),
                                        None,
                                        false,
                                    ))
                                    .child(about_pill(
                                        "biglexj © 2026",
                                        rgb(palette.surface).into(),
                                        rgb(palette.secondary_foreground).into(),
                                        Some(rgb(palette.border_subtle).into()),
                                        false,
                                    )),
                            ),
                    ),
            )
            // 2. Tarjeta de Actualizaciones del Sistema
            .child(
                div()
                    .w_full()
                    .rounded(px(16.0))
                    .bg(rgba(palette.surface_muted))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .flex_wrap()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(220.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(app_icon(
                                                IconType::Clock,
                                                16.0,
                                                rgb(palette.accent_foreground),
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(14.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(palette.foreground))
                                                    .child("Actualizaciones"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(rgb(palette.secondary_foreground))
                                            .child(self.app_update_state.message(APP_VERSION)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("btn-check-app-update")
                                    .cursor_pointer()
                                    .flex_shrink_0()
                                    .h(px(34.0))
                                    .px(px(12.0))
                                    .rounded(px(8.0))
                                    .border_1()
                                    .border_color(rgb(if update_avail {
                                        palette.accent
                                    } else {
                                        palette.border_subtle
                                    }))
                                    .bg(rgb(if update_avail {
                                        palette.accent
                                    } else {
                                        palette.surface_raised
                                    }))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(8.0))
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if update_avail {
                                        palette.on_accent
                                    } else {
                                        palette.foreground
                                    }))
                                    .hover(|s| {
                                        s.bg(rgb(if update_avail {
                                            palette.accent_hover
                                        } else {
                                            palette.surface_raised_hover
                                        }))
                                    })
                                    .active(|s| s.bg(rgb(palette.accent_pressed)))
                                    .opacity(if checking { 0.6 } else { 1.0 })
                                    .on_click(cx.listener(move |view, _, _, cx| {
                                        if update_avail {
                                            cx.open_url("https://github.com/biglexj/Gallery-DL-GUI/releases/latest");
                                        } else {
                                            view.trigger_app_update_check(cx);
                                        }
                                    }))
                                    .child(app_icon(
                                        IconType::Refresh,
                                        14.0,
                                        rgb(if update_avail {
                                            palette.on_accent
                                        } else {
                                            palette.secondary_foreground
                                        }),
                                    ))
                                    .child(if checking {
                                        "Buscando…"
                                    } else if update_avail {
                                        "Actualizar"
                                    } else if failed {
                                        "Reintentar"
                                    } else {
                                        "Buscar actualizaciones"
                                    }),
                            ),
                    ),
            )
            // 3. Tarjeta de Apoyo Oficial & Canales de la Comunidad
            .child(
                div()
                    .w_full()
                    .rounded(px(16.0))
                    .bg(rgb(palette.surface))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(app_icon(
                                IconType::Heart,
                                15.0,
                                rgb(palette.accent_foreground),
                            ))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette.foreground))
                                    .child("Apoyo y comunidad"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(palette.secondary_foreground))
                            .child("Gracias por usar Gallery-DL GUI. Puedes apoyar su desarrollo."),
                    )
                    .child(support_cards)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(about_link(
                                "link-biglexj-app",
                                IconType::BiglexWeb,
                                13.0,
                                "biglexj.com",
                                "https://biglexj.com/desarrollo/gallery-dl-gui",
                                palette,
                            ))
                            .child(about_link(
                                "link-github-profile",
                                IconType::Github,
                                14.0,
                                "@biglexj",
                                "https://github.com/biglexj",
                                palette,
                            ))
                            .child(about_link(
                                "link-github-repo",
                                IconType::ExternalLink,
                                13.0,
                                "Repositorio",
                                "https://github.com/biglexj/Gallery-DL-GUI",
                                palette,
                            ))
                            .child(about_link(
                                "link-about-report",
                                IconType::Bug,
                                13.0,
                                "Reportar un problema",
                                "https://github.com/biglexj/Gallery-DL-GUI/issues",
                                palette,
                            )),
                    ),
            )
            // 4. Desplegable: Licencias y componentes de terceros
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("btn-toggle-licenses")
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.foreground))
                            .hover(|s| s.text_color(rgb(palette.accent_foreground)))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.licenses_expanded = !view.licenses_expanded;
                                cx.notify();
                            }))
                            .child(app_icon(
                                if self.licenses_expanded {
                                    IconType::ChevronDown
                                } else {
                                    IconType::ChevronRight
                                },
                                14.0,
                                rgb(palette.secondary_foreground),
                            ))
                            .child(app_icon(
                                IconType::Shield,
                                14.0,
                                rgb(palette.secondary_foreground),
                            ))
                            .child("Licencias y componentes de terceros"),
                    )
                    .when(self.licenses_expanded, |col| {
                        col.child(
                            div()
                                .w_full()
                                .rounded(px(12.0))
                                .bg(rgb(palette.surface))
                                .border_1()
                                .border_color(rgb(palette.border_subtle))
                                .p(px(12.0))
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .text_size(px(12.0))
                                .text_color(rgb(palette.secondary_foreground))
                                .child("• Gallery-DL GUI — GNU GPL v2.0 (biglexj © 2026)")
                                .child("• gallery-dl (motor extractor externo) — GNU GPL v2.0 (Mike Fährmann / mikf)")
                                .child("• Rust + GPUI — Interfaz de escritorio nativa acelerada por GPU"),
                        )
                    }),
            )
    }
}
