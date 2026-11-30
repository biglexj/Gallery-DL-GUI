//! Capa de presentación GPUI de Gallery-DL GUI.

pub mod app;
pub mod components;
pub mod icons;
pub mod modals;
pub mod theme;

use gpui::{Div, ObjectFit, ParentElement, RenderImage, Styled, StyledImage, div, img, rgba};
use std::sync::Arc;

/// Renderiza el fondo desenfocado de la ventana con velo al 70 % de opacidad.
pub fn modal_backdrop_layer(imagen: Option<&Arc<RenderImage>>, palette: &theme::Palette) -> Div {
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .children(imagen.cloned().map(|imagen| {
            img(imagen)
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover)
        }))
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(rgba((palette.background << 8) | 0xB3)),
        )
}
