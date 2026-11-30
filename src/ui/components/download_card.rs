//! Tarjeta de configuración de descarga: URL, destino, estructura de carpetas y estado.

use crate::{
    features::downloads::models::DirectoryStructure,
    ui::{
        app::GalleryDlApp,
        icons::{IconType, app_icon},
        theme::Palette,
    },
};
use gpui::{Context, FontWeight, MouseButton, SharedString, deferred, div, prelude::*, px, rgb, rgba};

impl GalleryDlApp {
    pub fn render_download_card(
        &self,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let url_empty = self.url.trim().is_empty();
        let can_trigger_download = self.is_downloading || !url_empty;

        let (dl_btn_bg, dl_btn_fg) = if self.is_downloading {
            (rgb(palette.error), rgb(palette.on_error))
        } else if can_trigger_download {
            (rgb(palette.accent), rgb(palette.on_accent))
        } else {
            (
                rgb(palette.disabled_surface),
                rgb(palette.disabled_foreground),
            )
        };

        let status_bg = if aurora {
            rgb(palette.selection)
        } else {
            rgb(palette.secondary_container)
        };
        let status_fg = if aurora {
            rgb(palette.foreground)
        } else {
            rgb(palette.on_secondary_container)
        };

        div()
            .w_full()
            .min_w(px(0.))
            .rounded_3xl()
            .bg(rgb(palette.surface))
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .p_5()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .text_base()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(palette.foreground))
                    .child("Configuración de Descarga"),
            )
            // URL Input Field
            .child(
                div()
                    .id("url-input-box")
                    .w_full()
                    .min_w(px(0.))
                    .min_h(px(56.))
                    .rounded_2xl()
                    .border_1()
                    .border_color(rgb(if self.url_focused {
                        palette.focus_ring
                    } else {
                        palette.control_border
                    }))
                    .bg(rgb(palette.surface))
                    .px_4()
                    .py_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .track_focus(&self.url_focus)
                    .on_click(cx.listener(|view, _, window, cx| {
                        if !view.is_downloading {
                            view.url_focused = true;
                            view.url_focus.focus(window);
                            cx.notify();
                        }
                    }))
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
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(if self.url_focused {
                                        palette.accent_foreground
                                    } else {
                                        palette.secondary_foreground
                                    }))
                                    .child("Enlace / URL de la Galería"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(if self.url.is_empty() {
                                        palette.disabled_foreground
                                    } else {
                                        palette.foreground
                                    }))
                                    .truncate()
                                    .child(if self.url.is_empty() {
                                        SharedString::from(
                                            "Pega aquí el enlace de la imagen o galería...",
                                        )
                                    } else {
                                        SharedString::from(self.url.clone())
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_1()
                            .when(!self.url.is_empty() && !self.is_downloading, |row| {
                                row.child(
                                    div()
                                        .id("btn-clear-url")
                                        .cursor_pointer()
                                        .size(px(28.))
                                        .rounded_lg()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.url.clear();
                                            cx.notify();
                                        }))
                                        .child(app_icon(
                                            IconType::Clear,
                                            15.0,
                                            rgb(palette.secondary_foreground),
                                        )),
                                )
                            })
                            .when(!self.is_downloading, |row| {
                                row.child(
                                    div()
                                        .id("btn-paste-url")
                                        .cursor_pointer()
                                        .h(px(28.))
                                        .px_2()
                                        .rounded_lg()
                                        .border_1()
                                        .border_color(rgb(palette.border_subtle))
                                        .bg(rgba(palette.surface_muted))
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(palette.accent_foreground))
                                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.paste_url_from_clipboard(cx);
                                        }))
                                        .child(app_icon(
                                            IconType::Paste,
                                            13.0,
                                            rgb(palette.accent_foreground),
                                        ))
                                        .child("Pegar"),
                                )
                            }),
                    ),
            )
            // Destination Folder Row
            .child(
                div()
                    .w_full()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .h(px(56.))
                            .rounded_2xl()
                            .border_1()
                            .border_color(rgb(if self.is_downloading {
                                palette.disabled_surface
                            } else {
                                palette.control_border
                            }))
                            .px_4()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .overflow_hidden()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child("Carpeta de Guardado"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(palette.foreground))
                                    .truncate()
                                    .child(self.destination.clone()),
                            ),
                    )
                    .child(
                        div()
                            .id("btn-choose-dir")
                            .cursor_pointer()
                            .flex_shrink_0()
                            .h(px(56.))
                            .px_5()
                            .rounded_2xl()
                            .bg(rgb(if self.is_downloading {
                                palette.disabled_surface
                            } else {
                                palette.accent
                            }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(if self.is_downloading {
                                palette.disabled_foreground
                            } else {
                                palette.on_accent
                            }))
                            .when(!self.is_downloading, |el| {
                                el.hover(|s| s.bg(rgb(palette.accent_hover)))
                                    .active(|s| s.bg(rgb(palette.accent_pressed)))
                            })
                            .on_click(cx.listener(|view, _, _, cx| {
                                if !view.is_downloading {
                                    view.choose_destination_interactive(cx);
                                }
                            }))
                            .child(app_icon(
                                IconType::Folder,
                                17.0,
                                rgb(if self.is_downloading {
                                    palette.disabled_foreground
                                } else {
                                    palette.on_accent
                                }),
                            ))
                            .child("Buscar"),
                    ),
            )
            // Directory Structure Dropdown
            .child(
                div()
                    .w_full()
                    .min_w(px(0.))
                    .relative()
                    .child(
                        div()
                            .id("dropdown-structure-trigger")
                            .cursor_pointer()
                            .w_full()
                            .h(px(56.))
                            .rounded_2xl()
                            .border_1()
                            .border_color(rgb(if self.structure_dropdown_open {
                                palette.focus_ring
                            } else {
                                palette.control_border
                            }))
                            .px_4()
                            .flex()
                            .items_center()
                            .justify_between()
                            .hover(|s| s.bg(rgb(palette.surface_hover)))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(|view, _, _, cx| {
                                if !view.is_downloading {
                                    view.structure_dropdown_open = !view.structure_dropdown_open;
                                    cx.notify();
                                }
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .justify_center()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(palette.secondary_foreground))
                                            .child("Estructura de Directorio"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(palette.foreground))
                                            .truncate()
                                            .child(self.selected_structure.label()),
                                    ),
                            )
                            .child(app_icon(
                                if self.structure_dropdown_open {
                                    IconType::ChevronUp
                                } else {
                                    IconType::ChevronDown
                                },
                                18.0,
                                rgb(palette.secondary_foreground),
                            )),
                    )
                    .when(self.structure_dropdown_open, |col| {
                        col.child(
                            deferred(
                                div()
                                    .id("structure-dropdown-menu")
                                    .occlude()
                                    .absolute()
                                    .top(px(60.))
                                    .left_0()
                                    .right_0()
                                    .rounded_2xl()
                                    .bg(rgb(palette.surface_raised))
                                    .border_1()
                                    .border_color(rgb(palette.control_border))
                                    .shadow_lg()
                                    .p_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .children(DirectoryStructure::ALL.map(|option| {
                                        let selected = self.selected_structure == option;
                                        let item_bg = if selected {
                                            rgb(palette.selection)
                                        } else {
                                            rgba(0x00000000)
                                        };
                                        div()
                                            .id(SharedString::from(format!(
                                                "struct-opt-{}",
                                                option.name()
                                            )))
                                            .cursor_pointer()
                                            .w_full()
                                            .px_3()
                                            .py_2()
                                            .rounded_xl()
                                            .bg(item_bg)
                                            .text_sm()
                                            .font_weight(if selected {
                                                FontWeight::BOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            })
                                            .text_color(rgb(palette.foreground))
                                            .hover(|s| s.bg(rgb(palette.surface_raised_hover)))
                                            .on_click(cx.listener(move |view, _, _, cx| {
                                                view.select_directory_structure(option, cx);
                                            }))
                                            .child(option.label())
                                    })),
                            )
                            .with_priority(10),
                        )
                    }),
            )
            // Action Row (Descargar / Detener + Estado)
            .child(
                div()
                    .w_full()
                    .min_w(px(0.))
                    .pt_1()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .id("btn-start-download")
                            .cursor_pointer()
                            .flex_1()
                            .min_w(px(0.))
                            .h(px(50.))
                            .rounded_full()
                            .bg(dl_btn_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(dl_btn_fg)
                            .when(can_trigger_download && !self.is_downloading, |el| {
                                el.hover(|s| s.bg(rgb(palette.accent_hover)))
                                    .active(|s| s.bg(rgb(palette.accent_pressed)))
                            })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.start_or_stop_download(cx);
                            }))
                            .child(if self.is_downloading {
                                "Detener"
                            } else {
                                "Descargar"
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .h(px(50.))
                            .rounded_full()
                            .bg(status_bg)
                            .border_1()
                            .border_color(rgb(palette.border_subtle))
                            .px_4()
                            .flex()
                            .items_center()
                            .overflow_hidden()
                            .child(
                                div()
                                    .w_full()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(status_fg)
                                    .truncate()
                                    .child(format!("Estado: {}", self.status_text)),
                            ),
                    ),
            )
            .when(self.is_downloading, |card| {
                card.child(
                    div()
                        .w_full()
                        .h(px(4.))
                        .rounded_full()
                        .bg(rgb(palette.primary_container))
                        .child(
                            div()
                                .w_1_2()
                                .h_full()
                                .rounded_full()
                                .bg(rgb(palette.accent)),
                        ),
                )
            })
    }
}
