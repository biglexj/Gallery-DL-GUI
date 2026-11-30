//! Diálogos modales independientes («Ajustes» y «Acerca de Gallery-DL GUI»).

pub mod about_modal;
pub mod settings_modal;

use crate::{
    features::downloads::models::APP_VERSION,
    ui::{
        app::GalleryDlApp,
        icons::{IconType, app_icon},
        modal_backdrop_layer,
        theme::Palette,
    },
};
use gpui::{Context, FontWeight, div, prelude::*, px, rgb, rgba};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DialogTab {
    #[default]
    Settings,
    About,
}

impl GalleryDlApp {
    pub fn render_settings_dialog(
        &self,
        is_mobile: bool,
        viewport: gpui::Size<gpui::Pixels>,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_about = self.dialog_tab == DialogTab::About;
        let body = match self.dialog_tab {
            DialogTab::Settings => self
                .render_settings_modal_content(is_mobile, aurora, palette, cx)
                .into_any_element(),
            DialogTab::About => self
                .render_about_modal_content(is_mobile, aurora, palette, cx)
                .into_any_element(),
        };

        let target_w = match self.dialog_tab {
            DialogTab::Settings => if is_mobile { 460. } else { 620. },
            DialogTab::About => 660.,
        };
        let modal_width = px(target_w).min((viewport.width - px(48.)).max(px(1.)));
        let modal_max_h = (viewport.height - px(40.)).max(px(120.));
        let modal_title = match self.dialog_tab {
            DialogTab::Settings => "Ajustes",
            DialogTab::About => "Acerca de Gallery-DL GUI",
        };

        div()
            .id("settings-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .child(modal_backdrop_layer(self.modal_backdrop.as_ref(), palette))
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .on_click(cx.listener(|view, _, window, cx| {
                cx.stop_propagation();
                view.close_dialog(window, cx);
            }))
            .child(
                div()
                    .id("settings-dialog-card")
                    .w(modal_width)
                    .max_h(modal_max_h)
                    .rounded_3xl()
                    .bg(rgb(palette.surface_raised))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .overflow_hidden()
                    .occlude()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    // Franja de acento en «Acerca de»
                    .when(is_about, |card| {
                        card.child(div().w_full().h(px(3.)).rounded_full().bg(rgb(palette.accent)))
                    })
                    // Cabecera limpia: icono + título + subtítulo a la izquierda, versión o botón ✕ a la derecha
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .when(is_about, |row| {
                                        row.child(app_icon(
                                            IconType::Info,
                                            18.0,
                                            rgb(palette.accent_foreground),
                                        ))
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_lg()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(palette.foreground))
                                                    .child(modal_title),
                                            )
                                            .when(is_about, |col| {
                                                col.child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(palette.secondary_foreground))
                                                        .child("Información del producto, licencia y canales oficiales"),
                                                )
                                            }),
                                    ),
                            )
                            .child(if is_about {
                                div()
                                    .id("btn-close-about-x")
                                    .cursor_pointer()
                                    .size(px(30.))
                                    .rounded_lg()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(rgb(palette.surface_raised_hover)))
                                    .on_click(cx.listener(|view, _, window, cx| {
                                        view.close_dialog(window, cx);
                                    }))
                                    .child(app_icon(
                                        IconType::Clear,
                                        16.0,
                                        rgb(palette.secondary_foreground),
                                    ))
                                    .into_any_element()
                            } else {
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette.accent_foreground))
                                    .child(format!("v{APP_VERSION}"))
                                    .into_any_element()
                            }),
                    )
                    .child(div().w_full().h(px(1.)).bg(rgb(palette.border_subtle)))
                    .child(
                        div()
                            .id("modal-body-scroll")
                            .w_full()
                            .min_w(px(0.))
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scroll()
                            .child(body),
                    )
                    // Footer (solo en Ajustes; en Acerca de se cierra con ✕, Esc o clic fuera)
                    .when(!is_about, |card| {
                        card.child(
                            div().w_full().pt_1().flex().justify_end().child(
                                div()
                                    .id("btn-close-settings")
                                    .cursor_pointer()
                                    .h(px(38.))
                                    .px_6()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(palette.control_border))
                                    .bg(rgba(palette.surface_muted))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.foreground))
                                    .hover(|s| {
                                        s.bg(rgb(palette.surface_raised_hover))
                                            .border_color(rgb(palette.accent_foreground))
                                            .text_color(rgb(palette.accent_foreground))
                                    })
                                    .on_click(cx.listener(|view, _, window, cx| {
                                        view.close_dialog(window, cx);
                                    }))
                                    .child("Cerrar"),
                            ),
                        )
                    }),
            )
    }
}
