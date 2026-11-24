//! Contenido del modal «Acerca de Gallery-DL GUI» alineado a la referencia Prisma Upscaler.

use crate::{
    features::{downloads::models::APP_VERSION, updates::app_updater},
    ui::{
        app::GalleryDlApp,
        icons::{IconType, app_icon},
        theme::Palette,
    },
};
use gpui::{Context, FontWeight, div, prelude::*, px, rgb, rgba};

impl GalleryDlApp {
    pub(super) fn render_about_modal_content(
        &self,
        is_mobile: bool,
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

        let support_cards = if is_mobile {
            div().w_full().flex().flex_col().gap_2()
        } else {
            div().w_full().flex().flex_row().gap_3()
        }
        .child(
            div()
                .id("btn-donate-card")
                .cursor_pointer()
                .flex_1()
                .min_w(px(0.))
                .rounded_xl()
                .bg(rgba(0xEC489924))
                .border_1()
                .border_color(rgba(0xEC489952))
                .px_3()
                .py_3()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .hover(|s| s.bg(rgba(0xEC489938)))
                .on_click(|_, _, cx| cx.open_url("https://www.biglexj.com/donaciones"))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .size(px(32.))
                                .rounded_full()
                                .bg(rgba(0xEC489930))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(app_icon(IconType::Heart, 16.0, rgb(0xEC4899))),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(palette.foreground))
                                        .truncate()
                                        .child("Donaciones Oficiales"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette.secondary_foreground))
                                        .truncate()
                                        .child("Yape, Plin y transferencias directas"),
                                ),
                        ),
                )
                .child(app_icon(
                    IconType::ExternalLink,
                    14.0,
                    rgb(palette.secondary_foreground),
                )),
        )
        .child(
            div()
                .id("btn-bmac-card")
                .cursor_pointer()
                .flex_1()
                .min_w(px(0.))
                .rounded_xl()
                .bg(rgba(0xF59E0B24))
                .border_1()
                .border_color(rgba(0xF59E0B52))
                .px_3()
                .py_3()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .hover(|s| s.bg(rgba(0xF59E0B38)))
                .on_click(|_, _, cx| cx.open_url("https://buymeacoffee.com/biglexj"))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .size(px(32.))
                                .rounded_full()
                                .bg(rgba(0xF59E0B30))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(app_icon(IconType::Coffee, 16.0, rgb(0xF59E0B))),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(palette.foreground))
                                        .truncate()
                                        .child("Buy Me a Coffee"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette.secondary_foreground))
                                        .truncate()
                                        .child("Apoyo para café y servidores"),
                                ),
                        ),
                )
                .child(app_icon(
                    IconType::ExternalLink,
                    14.0,
                    rgb(palette.secondary_foreground),
                )),
        );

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
            .gap_3()
            // 1. Tarjeta superior de identidad con badges de versión, plataforma, licencia y autoría
            .child(
                div()
                    .w_full()
                    .rounded_2xl()
                    .bg(rgba(palette.surface_muted))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .p_4()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .size(px(56.))
                            .flex_shrink_0()
                            .rounded_xl()
                            .bg(rgb(palette.surface))
                            .border_1()
                            .border_color(rgb(palette.border_subtle))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(gpui::img(self.logo.clone()).size(px(42.))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette.foreground))
                                    .child("Gallery-DL GUI Desktop"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child("Descargador de galerías de imágenes, álbumes y contenido multimedia en calidad original."),
                            )
                            .child(
                                div()
                                    .pt_1()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .rounded_full()
                                            .bg(ver_bg)
                                            .px(px(10.))
                                            .py(px(2.))
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(ver_fg)
                                            .child(format!("v{APP_VERSION}")),
                                    )
                                    .child(
                                        div()
                                            .rounded_full()
                                            .bg(rgb(palette.surface))
                                            .border_1()
                                            .border_color(rgb(palette.border_subtle))
                                            .px(px(10.))
                                            .py(px(2.))
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(palette.foreground))
                                            .child("Windows 64-bit"),
                                    )
                                    .child(
                                        div()
                                            .rounded_full()
                                            .bg(rgb(palette.selection))
                                            .px(px(10.))
                                            .py(px(2.))
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(palette.accent_foreground))
                                            .child("Licencia GPL-2.0"),
                                    )
                                    .child(
                                        div()
                                            .rounded_full()
                                            .bg(rgb(palette.surface))
                                            .border_1()
                                            .border_color(rgb(palette.border_subtle))
                                            .px(px(10.))
                                            .py(px(2.))
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(palette.secondary_foreground))
                                            .child("biglexj © 2026"),
                                    ),
                            ),
                    ),
            )
            // 2. Tarjeta de Actualizaciones del Sistema
            .child(
                div()
                    .w_full()
                    .rounded_2xl()
                    .bg(rgba(palette.surface_muted))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .flex_wrap()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(220.))
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(app_icon(
                                        IconType::Sparkles,
                                        18.0,
                                        rgb(palette.accent_foreground),
                                    ))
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
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(palette.foreground))
                                                    .child("Actualizaciones"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(palette.secondary_foreground))
                                                    .child(self.app_update_state.message(APP_VERSION)),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("btn-check-app-update")
                                    .cursor_pointer()
                                    .flex_shrink_0()
                                    .h(px(34.))
                                    .px_3()
                                    .rounded_lg()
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
                                    .gap_2()
                                    .text_xs()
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
                    .rounded_2xl()
                    .bg(rgb(palette.surface))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(app_icon(
                                IconType::Heart,
                                15.0,
                                rgb(palette.accent_foreground),
                            ))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette.foreground))
                                    .child("Apoyo y comunidad"),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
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
                            .gap_2()
                            .child(
                                div()
                                    .id("link-biglexj-app")
                                    .cursor_pointer()
                                    .h(px(30.))
                                    .px_3()
                                    .rounded_lg()
                                    .bg(rgba(palette.surface_muted))
                                    .border_1()
                                    .border_color(rgb(palette.border_subtle))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette.foreground))
                                    .hover(|s| {
                                        s.bg(rgb(palette.surface_raised_hover))
                                            .border_color(rgb(palette.accent_foreground))
                                    })
                                    .on_click(|_, _, cx| {
                                        cx.open_url("https://biglexj.com/desarrollo/gallery-dl-gui")
                                    })
                                    .child(app_icon(
                                        IconType::BiglexWeb,
                                        13.0,
                                        rgb(palette.secondary_foreground),
                                    ))
                                    .child("biglexj.com"),
                            )
                            .child(
                                div()
                                    .id("link-github-profile")
                                    .cursor_pointer()
                                    .h(px(30.))
                                    .px_3()
                                    .rounded_lg()
                                    .bg(rgba(palette.surface_muted))
                                    .border_1()
                                    .border_color(rgb(palette.border_subtle))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette.foreground))
                                    .hover(|s| {
                                        s.bg(rgb(palette.surface_raised_hover))
                                            .border_color(rgb(palette.accent_foreground))
                                    })
                                    .on_click(|_, _, cx| cx.open_url("https://github.com/biglexj"))
                                    .child(app_icon(
                                        IconType::Github,
                                        14.0,
                                        rgb(palette.secondary_foreground),
                                    ))
                                    .child("@biglexj"),
                            )
                            .child(
                                div()
                                    .id("link-github-repo")
                                    .cursor_pointer()
                                    .h(px(30.))
                                    .px_3()
                                    .rounded_lg()
                                    .bg(rgba(palette.surface_muted))
                                    .border_1()
                                    .border_color(rgb(palette.border_subtle))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette.foreground))
                                    .hover(|s| {
                                        s.bg(rgb(palette.surface_raised_hover))
                                            .border_color(rgb(palette.accent_foreground))
                                    })
                                    .on_click(|_, _, cx| {
                                        cx.open_url("https://github.com/biglexj/Gallery-DL-GUI")
                                    })
                                    .child(app_icon(
                                        IconType::ExternalLink,
                                        13.0,
                                        rgb(palette.secondary_foreground),
                                    ))
                                    .child("Repositorio"),
                            )
                            .child(
                                div()
                                    .id("link-about-report")
                                    .cursor_pointer()
                                    .h(px(30.))
                                    .px_3()
                                    .rounded_lg()
                                    .bg(rgba(palette.surface_muted))
                                    .border_1()
                                    .border_color(rgb(palette.border_subtle))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette.foreground))
                                    .hover(|s| {
                                        s.bg(rgb(palette.surface_raised_hover))
                                            .border_color(rgb(palette.accent_foreground))
                                    })
                                    .on_click(|_, _, cx| {
                                        cx.open_url("https://github.com/biglexj/Gallery-DL-GUI/issues")
                                    })
                                    .child(app_icon(
                                        IconType::Bug,
                                        13.,
                                        rgb(palette.secondary_foreground),
                                    ))
                                    .child("Reportar un problema"),
                            ),
                    ),
            )
            // 4. Desplegable: Licencias y componentes de terceros
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .id("btn-toggle-licenses")
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_xs()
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
                                14.,
                                rgb(palette.secondary_foreground),
                            ))
                            .child("Licencias y componentes de terceros"),
                    )
                    .when(self.licenses_expanded, |col| {
                        col.child(
                            div()
                                .w_full()
                                .rounded_xl()
                                .bg(rgb(palette.surface))
                                .border_1()
                                .border_color(rgb(palette.border_subtle))
                                .p_3()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .text_xs()
                                .text_color(rgb(palette.secondary_foreground))
                                .child("• Gallery-DL GUI — GNU GPL v2.0 (biglexj © 2026)")
                                .child("• gallery-dl (motor extractor externo) — GNU GPL v2.0 (Mike Fährmann / mikf)")
                                .child("• Rust + GPUI — Interfaz de escritorio nativa acelerada por GPU"),
                        )
                    }),
            )
    }
}
