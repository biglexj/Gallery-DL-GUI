//! Controles reutilizables de interfaz (interruptores, chips de selección y toast).

use crate::ui::{
    icons::{IconType, app_icon},
    theme::Palette,
};
use gpui::{
    App, ClickEvent, FontWeight, SharedString, Window, div, prelude::*, px, rgb, rgba,
};

pub fn switch_control(
    id: &'static str,
    checked: bool,
    palette: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let track_bg = if checked {
        rgb(palette.accent)
    } else {
        rgba(palette.surface_muted)
    };
    let track_border = if checked {
        rgba(0x00000000)
    } else {
        rgb(palette.control_border)
    };
    let knob_bg = if checked {
        rgb(palette.on_accent)
    } else {
        rgb(palette.control_border)
    };

    div()
        .id(id)
        .cursor_pointer()
        .w(px(44.))
        .h(px(24.))
        .rounded_full()
        .border_1()
        .border_color(track_border)
        .bg(track_bg)
        .px(px(3.))
        .flex()
        .items_center()
        .flex_shrink_0()
        .when(checked, |el| el.justify_end())
        .when(!checked, |el| el.justify_start())
        .on_click(on_click)
        .child(
            div()
                .size(if checked { px(16.) } else { px(14.) })
                .rounded_full()
                .bg(knob_bg),
        )
}

pub fn chip_button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    aurora: bool,
    palette: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = if selected {
        if aurora {
            (
                rgb(palette.selection),
                rgb(palette.foreground),
                rgb(palette.accent_foreground),
            )
        } else {
            (
                rgb(palette.primary_container),
                rgb(palette.on_primary_container),
                rgb(palette.accent),
            )
        }
    } else {
        (
            rgba(0x00000000),
            rgb(palette.secondary_foreground),
            rgb(palette.control_border),
        )
    };

    div()
        .id(id.into())
        .cursor_pointer()
        .px_3()
        .py(px(5.))
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_xs()
        .font_weight(if selected {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(fg)
        .hover(|s| s.bg(rgb(palette.surface_raised_hover)))
        .on_click(on_click)
        .child(label.into())
}

pub fn render_update_toast(msg: &str, palette: &Palette) -> impl IntoElement {
    div()
        .absolute()
        .top(px(14.))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .px_4()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(rgb(palette.border_subtle))
                .bg(rgb(palette.surface_raised))
                .flex()
                .items_center()
                .gap_2()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette.foreground))
                .child(app_icon(
                    IconType::Sparkles,
                    14.0,
                    rgb(palette.accent_foreground),
                ))
                .child(msg.to_string()),
        )
}
