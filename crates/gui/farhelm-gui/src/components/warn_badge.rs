//! The amber word pill that marks a choice the user should think twice about without it being dangerous: today, an
//! experimental agent integration wherever the launcher offers it (R-X7A0R, R-QXVGM).
//!
//! It draws only. It takes no focus, input or role, so the label, hover help and role rule of the component layer
//! does not reach it (the module docs of [`crate::components`]); like [`super::key_chip`], its owner says its word in
//! the owner's own accessible name, since a screen reader never hears a drawn word on its own. Its amber is a warning,
//! never the danger red, which the launcher keeps for permission danger (R-QXVGM).

use gpui::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};

use crate::theme::{self, Palette};

/// A non-shrinking amber pill holding `label`, shaped like the quick switcher's "opens New" tag so the two cues read
/// as one family. At rest it is the approval card badge's amber (ink and edge `warn` over `warn_badge_bg`). With
/// `on_fill`, for a chip or row drawn on the accent selection fill, amber cannot be read, so it takes the selected
/// template tag's inverse ink, edge and wash instead and stays distinct from the fill around it.
pub(crate) fn warn_badge(label: impl Into<SharedString>, on_fill: bool, palette: &Palette) -> Div {
    let (ink, edge, ground) = if on_fill {
        (
            palette.on_fill,
            theme::SELECTED_TEMPLATE_TAG_BORDER,
            theme::SELECTED_TEMPLATE_TAG_GROUND,
        )
    } else {
        (palette.warn, palette.warn, palette.warn_badge_bg)
    };
    div()
        .flex_none()
        .px(px(6.))
        .py(px(1.))
        .border_1()
        .border_color(theme::color(edge))
        .bg(theme::color(ground))
        .rounded_full()
        .text_size(px(11.))
        .line_height(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::color(ink))
        .child(label.into())
}
