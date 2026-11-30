//! Tarjeta de historial de descargas y filas con miniatura local.

use crate::{
    features::downloads::models::{
        DownloadHistoryItem, format_timestamp, resolve_history_output_path, resolve_history_title,
    },
    platform::settings::open_folder_in_explorer,
    ui::{
        app::GalleryDlApp,
        icons::{IconType, app_icon},
        theme::Palette,
    },
};
use gpui::{Context, FontWeight, div, prelude::*, px, rgb, rgba};
use std::path::PathBuf;

impl GalleryDlApp {
    pub fn render_history_card(
        &self,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut history_rows = Vec::with_capacity(self.history.len());
        for (idx, item) in self.history.iter().enumerate() {
            history_rows.push(self.render_history_row(idx, item, aurora, palette, cx));
        }

        div()
            .id("history-card")
            .size_full()
            .min_w(px(0.))
            .min_h(px(0.))
            .rounded_3xl()
            .bg(rgb(palette.surface))
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .p_5()
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .w_full()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette.foreground))
                            .child("Historial de Descargas"),
                    )
                    .when(!self.history.is_empty(), |row| {
                        row.child(
                            div()
                                .id("btn-clear-history")
                                .cursor_pointer()
                                .px_3()
                                .py_1()
                                .rounded_lg()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette.error))
                                .hover(|s| s.bg(rgb(palette.surface_hover)))
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.clear_history(cx);
                                }))
                                .child("Limpiar todo"),
                        )
                    }),
            )
            .when(self.history.is_empty(), |card| {
                card.child(
                    div()
                        .flex_1()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .text_color(rgb(palette.disabled_foreground))
                        .child("El historial está vacío."),
                )
            })
            .when(!self.history.is_empty(), |card| {
                card.child(
                    div()
                        .id("history-list-scroll")
                        .flex_1()
                        .w_full()
                        .min_w(px(0.))
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(history_rows),
                )
            })
    }

    fn render_history_row(
        &self,
        idx: usize,
        item: &DownloadHistoryItem,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let title = resolve_history_title(item);
        let output_path = resolve_history_output_path(item);
        let formatted_date = format_timestamp(item.timestamp);
        let item_id = item.id.clone();
        let item_url = item.url.clone();
        let folder_for_thumb = output_path.clone();
        let folder_for_btn = output_path.clone();

        let thumb_path = item
            .downloaded_files
            .first()
            .map(PathBuf::from)
            .filter(|p| p.is_file());

        let web_bg = if aurora {
            rgb(palette.selection)
        } else {
            rgb(palette.secondary_container)
        };
        let web_fg = if aurora {
            rgb(palette.foreground)
        } else {
            rgb(palette.on_secondary_container)
        };

        div()
            .id(("hist-row", idx))
            .w_full()
            .min_w(px(0.))
            .overflow_hidden()
            .rounded_2xl()
            .bg(rgba(palette.surface_muted))
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .p_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            // 1. Miniatura local o placeholder clicable (tamaño fijo, no se encoge)
            .child(
                div()
                    .id(("hist-thumb", idx))
                    .cursor_pointer()
                    .size(px(52.))
                    .flex_shrink_0()
                    .rounded_xl()
                    .bg(rgb(palette.surface_variant))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(move |_, _, _| {
                        open_folder_in_explorer(&folder_for_thumb);
                    })
                    .child(if let Some(img_path) = thumb_path {
                        gpui::img(img_path).size_full().into_any_element()
                    } else {
                        div()
                            .text_base()
                            .child(if item.status == "Exitoso" {
                                "🖼️"
                            } else {
                                "⚠️"
                            })
                            .into_any_element()
                    }),
            )
            // 2. Columna central con min_w(0) y truncate para no empujar nunca los botones
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .w_full()
                            .min_w(px(0.))
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette.foreground))
                            .truncate()
                            .child(title),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_w(px(0.))
                            .text_xs()
                            .text_color(rgb(palette.secondary_foreground))
                            .truncate()
                            .child(output_path),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_w(px(0.))
                            .text_xs()
                            .text_color(rgb(palette.secondary_foreground))
                            .truncate()
                            .child(formatted_date),
                    ),
            )
            // 3. Botones de acción (Web, Abrir, Eliminar) siempre visibles a la derecha
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .id(("hist-web", idx))
                            .cursor_pointer()
                            .h(px(30.))
                            .px(px(9.))
                            .rounded_full()
                            .bg(web_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(web_fg)
                            .hover(|s| s.bg(rgb(palette.surface_hover)))
                            .on_click(move |_, _, cx| {
                                cx.open_url(&item_url);
                            })
                            .child(app_icon(IconType::Globe, 13.0, web_fg))
                            .child("Web"),
                    )
                    .child(
                        div()
                            .id(("hist-open", idx))
                            .cursor_pointer()
                            .h(px(30.))
                            .px(px(10.))
                            .rounded_full()
                            .bg(rgb(palette.accent))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette.on_accent))
                            .hover(|s| s.bg(rgb(palette.accent_hover)))
                            .active(|s| s.bg(rgb(palette.accent_pressed)))
                            .on_click(move |_, _, _| {
                                open_folder_in_explorer(&folder_for_btn);
                            })
                            .child(app_icon(IconType::Folder, 13.0, rgb(palette.on_accent)))
                            .child("Abrir"),
                    )
                    .child(
                        div()
                            .id(("hist-del", idx))
                            .cursor_pointer()
                            .size(px(30.))
                            .rounded_lg()
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(rgb(palette.surface_hover)))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.remove_history_item(&item_id, cx);
                            }))
                            .child(app_icon(
                                IconType::Trash,
                                15.0,
                                rgb(palette.secondary_foreground),
                            )),
                    ),
            )
    }
}
