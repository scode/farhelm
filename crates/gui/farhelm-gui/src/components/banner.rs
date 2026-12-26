//! The band across the top of a surface, with optional buttons after its text. Alerts keep the old stylesheet's red
//! `.banner` and `.banner-reclaim` buttons. A successful background download uses the neutral look (R-M97AP).
//!
//! The old app had one such band, the terminal's detach banner with its Take control. Here it carries the terminal's
//! status line and the notice center's banners, and both draw it through this one builder so the two cannot drift
//! apart. It is a container, not a control: it takes no label, hover help or role of its own, because the text is its
//! content and the button it carries is a [`Button`] with all three.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::FluentBuilder as _,
};

use super::{Button, Tier};
use crate::theme::{self, metrics};

/// An alert by default. The fill decides the tier of all its buttons at render time, so the order in which a caller
/// adds buttons and picks a tone doesn't matter.
#[derive(IntoElement)]
pub struct Banner {
    content: AnyElement,
    leads: Vec<Button>,
    action: Option<Button>,
    separate_action: bool,
    flush_wrapped_actions: bool,
    neutral: bool,
}

impl Banner {
    /// A band showing `content` (the app's words, or a sentence holding host text).
    pub fn new(content: impl IntoElement) -> Self {
        Banner {
            content: content.into_any_element(),
            leads: Vec::new(),
            action: None,
            separate_action: false,
            flush_wrapped_actions: false,
            neutral: false,
        }
    }

    /// Use ordinary chrome and compact neutral buttons for a notice that needs no warning.
    pub fn neutral(mut self) -> Self {
        self.neutral = true;
        self
    }

    /// The band's last button follows the text and any lead actions, without being pushed to the far edge.
    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button.help_below());
        self
    }

    /// Lead actions keep their order before [`Banner::action`], e.g. Open launcher before Dismiss.
    pub fn lead_action(mut self, button: Button) -> Self {
        self.leads.push(button.help_below());
        self
    }

    /// Separate the last button from any lead actions, e.g. Hide notice from Discard.
    /// The divider wraps with the button. On a fresh line the divider aligns with
    /// the text and the button starts one gap farther in.
    pub(crate) fn separate_action(mut self) -> Self {
        self.separate_action = true;
        self
    }

    /// Align wrapped button slots with the left edge of the text, keeping the gap between inline items.
    pub(crate) fn flush_wrapped_actions(mut self) -> Self {
        self.flush_wrapped_actions = true;
        self
    }
}

impl RenderOnce for Banner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = theme::palette(cx);
        let (pad_y, pad_x) = metrics::BANNER_PAD;
        let flush = self.flush_wrapped_actions;
        let (fill, ink) = if self.neutral {
            (palette.bg_1, palette.fg_0)
        } else {
            (palette.danger_bg, palette.on_fill)
        };
        let separate = self.separate_action && !self.leads.is_empty();
        let action = |button: Button| {
            let button = if self.neutral {
                button.tier(Tier::Neutral).compact()
            } else {
                button.tier(Tier::OnBanner)
            };
            div()
                .when(!flush, |slot| slot.ml(metrics::BANNER_BUTTON_GAP))
                .child(button)
        };
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .when(flush, |band| band.gap_x(metrics::BANNER_BUTTON_GAP))
            .items_center()
            .py(pad_y)
            .px(pad_x)
            .bg(theme::color(fill))
            .text_color(theme::color(ink))
            .text_size(metrics::TEXT_MD)
            .child(div().min_w_0().child(self.content))
            .children(self.leads.into_iter().map(action))
            .when_some(self.action, |band, button| {
                band.child(action(button).when(separate, |slot| {
                    slot.border_l_1()
                        .border_color(theme::color(ink))
                        .pl(metrics::BANNER_BUTTON_GAP)
                }))
            })
    }
}
