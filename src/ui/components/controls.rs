//! Controles reutilizables de interfaz (interruptores y chips de selección).

use crate::ui::theme::Palette;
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
