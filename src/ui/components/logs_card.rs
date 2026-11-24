//! Consola de salida monoespaciada con coloración semántica de logs del motor.

use crate::ui::app::GalleryDlApp;
use gpui::{div, prelude::*, px, rgb};

impl GalleryDlApp {
    pub fn render_logs_card(&self) -> impl IntoElement {
        div()
            .id("logs-card")
            .w_full()
            .min_w(px(0.))
            .flex_1()
            .min_h(px(200.))
            .rounded_3xl()
            .bg(rgb(0x1E1E1E))
            .border_1()
            .border_color(rgb(0x333333))
            .p_4()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1()
            .when(self.logs.is_empty(), |card| {
                card.child(
                    div()
                        .text_sm()
                        .text_color(rgb(0x888888))
                        .child("Consola de salida..."),
                )
            })
            .when(!self.logs.is_empty(), |card| {
                card.children(self.logs.iter().map(|line| {
                    let lower = line.to_ascii_lowercase();
                    let color = if lower.contains("[warning]") {
                        0xFFB74D
                    } else if lower.contains("[info]") || line.starts_with("[System]") {
                        0x64B5F6
                    } else if lower.contains("[system error]") || lower.contains("[error]") {
                        0xFF5252
                    } else {
                        0xE0E0E0
                    };
                    div()
                        .font_family("Consolas")
                        .text_xs()
                        .text_color(rgb(color))
                        .child(line.clone())
                }))
            })
    }
}
