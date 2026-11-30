//! Consola de salida monoespaciada con coloración semántica de logs del motor.

use crate::ui::{app::GalleryDlApp, theme::Palette};
use gpui::{div, prelude::*, px, rgb};

impl GalleryDlApp {
    pub fn render_logs_card(&self, dark: bool, palette: &Palette) -> impl IntoElement {
        let (card_bg, card_border, placeholder_fg, default_fg, warning_fg, info_fg, error_fg) =
            if dark {
                (
                    0x1E1E1E,
                    0x333333,
                    0x888888,
                    0xE0E0E0,
                    0xFFB74D,
                    0x64B5F6,
                    0xFF5252,
                )
            } else {
                (
                    palette.surface_raised,
                    palette.border_subtle,
                    0x6E6A75,
                    palette.foreground,
                    0xB45309,
                    0x0369A1,
                    palette.error,
                )
            };

        div()
            .id("logs-card")
            .w_full()
            .min_w(px(0.))
            .flex_1()
            .min_h(px(0.))
            .rounded_3xl()
            .bg(rgb(card_bg))
            .border_1()
            .border_color(rgb(card_border))
            .p_4()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("logs-scroll")
                    .w_full()
                    .min_w(px(0.))
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .when(self.logs.is_empty(), |card| {
                        card.child(
                            div()
                                .text_sm()
                                .text_color(rgb(placeholder_fg))
                                .child("Consola de salida..."),
                        )
                    })
                    .when(!self.logs.is_empty(), |card| {
                        card.children(self.logs.iter().map(|line| {
                            let lower = line.to_ascii_lowercase();
                            let color = if lower.contains("[warning]") {
                                warning_fg
                            } else if lower.contains("[info]") || line.starts_with("[System]") {
                                info_fg
                            } else if lower.contains("[system error]") || lower.contains("[error]")
                            {
                                error_fg
                            } else {
                                default_fg
                            };
                            div()
                                .font_family("Consolas")
                                .text_xs()
                                .text_color(rgb(color))
                                .child(line.clone())
                        }))
                    }),
            )
    }
}
