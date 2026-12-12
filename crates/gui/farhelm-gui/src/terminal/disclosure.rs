//! A program's hyperlink's destination display: the panel next to the pointer that names where a terminal link
//! really goes before a click opens it (R-EFMN6; the old app's `.terminal-link-target`,
//! `showLinkTarget` in terminal-links.js at the reference commit).
//!
//! A hyperlink a program emits (OSC 8) can underline text that differs from where it goes, so hovering it shows the
//! exact target first, in full and wrapped, with its host emphasized. When the underlined text gives a reason to doubt
//! the link (it mentions a web address that names a different place, spells one with look-alike characters or login
//! details, couldn't be read whole, or hides part of itself), the panel becomes a loud warning: one line per reason,
//! then the address or text that prompted it, then the real target. For an address that names another place, the part
//! of the target that differs from it is marked as an inverted chip ([`mark_style`]), so the eye goes to the place the
//! text lied about. The grid model decides what to show and what to mark ([`farhelm_grid_model::LinkDisclosure`]);
//! this draws it, every piece of program text through the host-text element so invisible and direction-changing
//! characters are visible.
//!
//! A printed web address gets the panel too when, on a Mac, it points at a remote session's own loopback: the panel
//! then ends with the tunnel hint, which says that a plain click opens the address on this Mac and Cmd-click through a
//! tunnel ([`super::tunnels`]). A hyperlink's panel keeps its warning and adds the hint after it.
//!
//! A click opens the hyperlink only while the panel is fully visible. It records its hitbox and the window's
//! content area every frame ([`Drawn`]). In both the terminal and a directly integrated agent's transcript,
//! the user must also have had a chance to see the tunnel hint before pressing either way (R-SZ05K, R-99F5K).
//! The layer manager draws the panel on top as a non-focusing popover, anchored to a zero-width element
//! by the pointer.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use farhelm_grid_model::{LinkDisclosure, WarningReason};
use gpui::{
    AnyElement, App, Bounds, Context, Div, FontWeight, HighlightStyle, HitboxBehavior, HitboxId,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Stateful,
    StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder as _, px,
};

use super::files::ClickAction;
use crate::host_text::{self, HostSentence, HostText};
use crate::theme::{self, Palette, metrics};

/// The line a warning shows for one reason. The wording is fixed by R-GVP2M; each says what
/// is wrong with the text in terms a user can check against it, not how the check works.
const fn reason_line(reason: WarningReason) -> &'static str {
    match reason {
        WarningReason::Mismatch => {
            "The link text mentions an address that differs from where it goes"
        }
        WarningReason::Disguised => {
            "The address in the link text uses look-alike or invisible characters"
        }
        WarningReason::Credentials => {
            "The address in the link text puts login details before the real site"
        }
        WarningReason::Incomplete => "The whole link text couldn't be checked",
        WarningReason::Hidden => "Part of the link text is hard to see",
    }
}

/// How the differing part of a warning's target is drawn: an inverted chip, the warning's own two colors swapped, so
/// the mark reads as part of the warning rather than as a new signal (`on_fill` ground, `danger_bg` text). Both
/// palettes use the same two tokens, at about 6.07:1, which `theme.rs`'s tests hold above 4.5:1.
pub(super) fn mark_style(palette: &Palette) -> HighlightStyle {
    HighlightStyle {
        color: Some(theme::color(palette.danger_bg)),
        background_color: Some(theme::color(palette.on_fill)),
        ..HighlightStyle::default()
    }
}

/// Each new disclosure gets its own record. In particular, replacing the hint for the same URL must leave
/// the old hint's presentation callback holding only the old record.
pub(crate) type Drawn = Rc<Cell<Option<DrawnPanel>>>;

/// The panel's geometry and its place in the frame's hitbox order. The hitbox lets the layer manager check that
/// the panel still belongs to the rendered frame before it relies on any overlap result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DrawnPanel {
    /// Where the panel was painted. Owners outside the terminal read it too: a directly integrated agent's transcript
    /// tells a display drawn over the pointer from the pointer leaving by it.
    pub(crate) bounds: Bounds<Pixels>,
    pub(super) area: Bounds<Pixels>,
    hitbox: HitboxId,
    /// GPUI can paint the tunnel hint to dispatch a modifier change before the user sees it.
    /// Set on each new hint's first paint and kept across repaints until [`crate::prompt::when_shown`]
    /// acknowledges that disclosure. A replacement gets its own [`Drawn`] and starts over.
    awaiting_presentation: bool,
}

/// What blocked the click. An absent or clipped panel has the old "not visible" explanation, even when a cover
/// also overlaps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hidden {
    NotVisible,
    Covered,
}

impl Hidden {
    /// The old app's `admitDisclosure` wording for a web or tunnel open.
    pub(crate) const fn link_words(self) -> &'static str {
        match self {
            Self::NotVisible => {
                "cannot open: full link details are not visible; enlarge the window and hover again"
            }
            Self::Covered => {
                "cannot open: full link details are covered by another Farhelm surface; move the pointer and hover again"
            }
        }
    }

    /// The same refusal for a file link, naming what the click asked for: the old app's download wording for a save
    /// (an opening click saves first), and the same sentence saying "copy" for a copy of the contents.
    pub(crate) const fn file_words(self, action: ClickAction) -> &'static str {
        match (self, action) {
            (Self::NotVisible, ClickAction::Download | ClickAction::Open) => {
                "cannot download: full file details are not visible; enlarge the window and hover again"
            }
            (Self::Covered, ClickAction::Download | ClickAction::Open) => {
                "cannot download: full file details are covered by another Farhelm surface; move the pointer and hover again"
            }
            (Self::NotVisible, ClickAction::Copy) => {
                "cannot copy: full file details are not visible; enlarge the window and hover again"
            }
            (Self::Covered, ClickAction::Copy) => {
                "cannot copy: full file details are covered by another Farhelm surface; move the pointer and hover again"
            }
        }
    }
}

/// The disclosure must fit inside the window's content area and remain uncovered in the last rendered frame.
/// Checking the hitbox itself keeps a retained record from an earlier frame from admitting a click. A tunnel
/// hint needs its first presentation too. The owner saves this result at mouse down, before the press can
/// close the panel, so a presentation before mouse up cannot admit an early click.
pub(crate) fn visibility(drawn: &Drawn, window: &Window) -> Result<(), Hidden> {
    let panel = drawn.get().ok_or(Hidden::NotVisible)?;
    if !fits(panel.bounds, panel.area) {
        return Err(Hidden::NotVisible);
    }
    match crate::layers::pointer_covers(panel.hitbox, window) {
        Some(false) if !panel.awaiting_presentation => Ok(()),
        Some(true) => Err(Hidden::Covered),
        Some(false) | None => Err(Hidden::NotVisible),
    }
}

/// The content area omits Linux's client-side frame and title bar. Touching its edges is fine.
fn fits(bounds: Bounds<Pixels>, area: Bounds<Pixels>) -> bool {
    bounds.size.width > px(0.)
        && bounds.size.height > px(0.)
        && bounds.left() >= area.left()
        && bounds.top() >= area.top()
        && bounds.right() <= area.right()
        && bounds.bottom() <= area.bottom()
}

/// The floating surface every destination display is drawn on, under element id `id` (the old app's
/// `.terminal-link-target`): the interface face at 12 pixels on the floating ground, at most the width of the window's
/// content area ([`crate::desktop::linux_title_bar::content_area`], the old page) less 8 pixels, since the layer
/// manager keeps every popover inside that area. A web link's warning and a file link's stripe are drawn over it by
/// their own views.
pub(super) fn surface(id: &'static str, window: &Window, cx: &App) -> Stateful<Div> {
    let palette = theme::palette(cx);
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(gpui::Role::Tooltip)
        .relative()
        .max_w(
            crate::desktop::linux_title_bar::content_area(window)
                .size
                .width
                - px(8.),
        )
        .rounded(metrics::RADIUS_MD)
        .shadow(crate::layers::menu_shadow(palette))
        .px(px(6.))
        .py(px(4.))
        .bg(theme::color(palette.bg_2))
        .text_color(theme::color(palette.fg_1))
        .text_size(metrics::TEXT_SM)
}

/// Witness the whole card, borders included. An absolute child of the card itself would start inside the border.
/// The parent layer prepaints its blocker first, so the transparent probe only sees later blockers.
/// Only a card with a tunnel hint needs the presentation callback. File panels and ordinary program
/// hyperlinks still use the painted frame alone.
pub(super) fn witnessed(
    panel: impl IntoElement,
    drawn: Drawn,
    tunnel_hint: bool,
) -> impl IntoElement {
    let recorder = canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal).id,
        move |bounds, hitbox, window, _| {
            // Ask once on the hint's first paint. Further paints can update the hitbox before the callback
            // runs, so acknowledge the hint without restoring the geometry from that first frame.
            let previous = drawn.get();
            if tunnel_hint && previous.is_none() {
                let drawn = drawn.clone();
                crate::prompt::when_shown(window, move |_| {
                    if let Some(mut panel) = drawn.get() {
                        panel.awaiting_presentation = false;
                        drawn.set(Some(panel));
                    }
                });
            }
            drawn.set(Some(DrawnPanel {
                bounds,
                area: crate::desktop::linux_title_bar::content_area(window),
                hitbox,
                awaiting_presentation: previous
                    .map_or(tunnel_hint, |panel| panel.awaiting_presentation),
            }))
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div().relative().child(panel).child(recorder)
}

/// The look the terminal's one message line has, whatever it says (the old `.terminal-file-message`): a status line
/// over the top of the grid's area, clear of the newest output at the bottom, at most three lines tall, under element
/// id `id` and named `label`. The owner's refused-click line and the download status line both draw through it, which
/// is why it lives here, with what web links and file links share, rather than with either.
pub(crate) fn message_line(
    id: &'static str,
    label: gpui::SharedString,
    content: impl IntoElement,
    cx: &App,
) -> gpui::AnyElement {
    message_frame(cx)
        .id(id)
        .debug_selector(move || id.into())
        .role(crate::components::Role::Status)
        .aria_label(label)
        .child(content)
        .into_any_element()
}

/// Shared by the visible status and the layout placeholder for a status drawn by the layer manager. The placeholder
/// omits the status role and label so assistive technology sees only the live line.
pub(super) fn message_frame(cx: &App) -> Div {
    let palette = theme::palette(cx);
    div()
        .px(px(6.))
        .py(px(4.))
        .max_h(px(54.))
        .overflow_hidden()
        .bg(theme::color(palette.bg_2))
        .text_color(theme::color(palette.fg_1))
        .text_size(metrics::TEXT_SM)
}

/// The panel's view: one disclosure, as the grid model judged it when the hover started (R-7ED6A: the warning is
/// judged then and need not follow later redraws while the pointer rests).
pub(crate) struct DisclosureView {
    host: HostText,
    /// The whole destination, never shortened: the panel wraps it instead.
    target: HostText,
    /// The bytes of the target to draw marked ([`LinkDisclosure::difference`]): set only on a warning about an address
    /// that names another place.
    mark: Option<Range<usize>>,
    /// The loud form, when the grid model found a reason to doubt the link.
    warning: Option<Warning>,
    /// The tunnel offer for a remote host's loopback link, drawn last, after the warning if there is one, which it
    /// never replaces (R-EAST9: the hover "preserves any OSC hyperlink mismatch warning").
    hint: Option<HostSentence>,
    drawn: Drawn,
}

/// What a warning panel shows above the destination.
struct Warning {
    /// One line per reason, in the grid model's order.
    reasons: Vec<&'static str>,
    /// The program text the user can check the reasons against, under its heading: the first address that doesn't
    /// match ("Text mentions:"), or else the visible label ("Link text:", marked partial when it couldn't be read
    /// whole). `None` for a label too long to read, which has no text to show.
    text: Option<(&'static str, HostText)>,
    /// How many other addresses in the text name another place too, said under the one shown.
    more: usize,
}

impl DisclosureView {
    pub(crate) fn new(
        disclosure: &LinkDisclosure,
        hint: Option<HostSentence>,
        drawn: Drawn,
    ) -> Self {
        let warning = disclosure.warning.as_ref().map(|warning| {
            let text = match &warning.address {
                Some(address) => Some(("Text mentions:", address.as_str())),
                None if warning.label.is_empty() => None,
                None if warning.reasons.contains(&WarningReason::Incomplete) => {
                    Some(("Link text (partial):", warning.label.as_str()))
                }
                None => Some(("Link text:", warning.label.as_str())),
            };
            Warning {
                reasons: warning
                    .reasons
                    .iter()
                    .map(|&reason| reason_line(reason))
                    .collect(),
                text: text.map(|(heading, text)| (heading, HostText::from_host(text))),
                more: warning.more,
            }
        });
        DisclosureView {
            host: HostText::from_host(disclosure.host.as_str()),
            target: HostText::from_host(disclosure.target.as_str()),
            mark: disclosure.difference(),
            warning,
            hint,
            drawn,
        }
    }
}

impl Render for DisclosureView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.panel(window, cx)
    }
}

impl DisclosureView {
    /// The panel itself, apart from the view so the goldens can draw several without an entity each.
    fn panel(&self, window: &Window, cx: &App) -> AnyElement {
        let palette = theme::palette(cx);
        let mismatch = self.warning.is_some();
        // The old panel's look (`.terminal-link-target` in app.css, see [`surface`]); the loud form danger-filled at
        // 14 pixels with a 2-pixel edge.
        let panel = surface("terminal-link-disclosure", window, cx).when(mismatch, |panel| {
            panel
                .px(px(10.))
                .py(px(8.))
                .bg(theme::color(palette.danger_bg))
                .text_color(theme::color(palette.on_fill))
                .border_2()
                .border_color(theme::color(palette.danger_strong))
                .text_size(px(14.))
        });
        let strong = if mismatch {
            palette.on_fill
        } else {
            palette.fg_bright
        };
        // The reasons, each on its own line, bold.
        let reasons = self.warning.as_ref().map(|warning| {
            div()
                .debug_selector(|| "terminal-link-disclosure-warning".into())
                .mb(px(4.))
                .font_weight(FontWeight::BOLD)
                .children(warning.reasons.iter().map(|&reason| {
                    div()
                        .debug_selector(|| "terminal-link-disclosure-reason".into())
                        .child(reason)
                }))
        });
        // The program's text on its own line under its heading, as a block: in a wrapping flex row it kept its whole
        // width, so a long one ran past the panel and the window's edge instead of wrapping inside the panel.
        let claimed = self
            .warning
            .as_ref()
            .and_then(|warning| warning.text.as_ref())
            .map(|(heading, text)| {
                div().child(*heading).child(
                    host_text::element(text)
                        .debug_selector(|| "terminal-link-disclosure-claimed".into()),
                )
            });
        let more = self.warning.as_ref().map_or(0, |warning| warning.more);
        // One text element however long the target is, so it wraps inside the panel like any text and its direction
        // stays its own. The mark's range is the grid model's byte range into the raw target; it reaches the
        // presentation only where the two are the same string, which a URL serialization (ASCII, with nothing to
        // escape) always is. Were they ever to differ, a mark at the raw value's offsets could land on the wrong
        // characters, so it is dropped instead.
        let target = match &self.mark {
            Some(mark) => host_text::marked(
                &self.target,
                |shown| {
                    if shown != self.target.raw() {
                        return Vec::new();
                    }
                    shown
                        .char_indices()
                        .enumerate()
                        .filter(|(_, (byte, _))| mark.contains(byte))
                        .map(|(index, _)| index)
                        .collect()
                },
                mark_style(palette),
            ),
            None => host_text::element(&self.target),
        };
        let panel = panel
            .children(reasons)
            .children(claimed)
            .when(more > 0, |panel| {
                panel.child(
                    div()
                        .debug_selector(|| "terminal-link-disclosure-more".into())
                        .child(format!("and {more} more")),
                )
            })
            .when(mismatch, |panel| panel.child("Actually goes to:"))
            .child(
                host_text::element(&self.host)
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::color(strong)),
            )
            .child(target.debug_selector(|| "terminal-link-disclosure-target".into()))
            .children(self.hint.clone().map(|hint| {
                div()
                    .debug_selector(|| super::tunnels::HINT_ID.into())
                    .mt(px(4.))
                    .child(hint)
            }));
        witnessed(panel, self.drawn.clone(), self.hint.is_some()).into_any_element()
    }
}

/// A web link's displays, stacked, for the goldens' scene: the ordinary display; a warning about an address that names
/// another place, whose long destination wraps with the differing part marked and which counts one more such address;
/// and a warning about a disguised address, shown escaped and unmarked. Drawn on their own rather than over a terminal,
/// since a display's look does not depend on what it hovers over. Test builds only.
#[cfg(test)]
pub(crate) fn golden_displays(window: &Window, cx: &App) -> AnyElement {
    use farhelm_grid_model::LinkWarning;
    let query = "?continue=https%3A%2F%2Fmail.example.com%2Fmail%2Fu%2F0%2F&service=mail&flowName=WebSignIn\
        &flowEntry=ServiceLogin&hl=en&session=7f3e9c2a41d8";
    let claimed = format!("https://accounts.example.com/signin/v2/identifier{query}");
    let disclosures = [
        LinkDisclosure {
            host: "example.com".into(),
            target: "https://example.com/docs/getting-started".into(),
            warning: None,
        },
        LinkDisclosure {
            host: "accounts.example.com.session-check.test".into(),
            target: format!(
                "https://accounts.example.com.session-check.test/signin/v2/identifier{query}"
            ),
            warning: Some(LinkWarning {
                reasons: vec![WarningReason::Mismatch],
                label: format!("Sign in again at {claimed} or https://example.com/help"),
                address: Some(claimed.clone()),
                address_parsed: Some(claimed),
                more: 1,
            }),
        },
        LinkDisclosure {
            host: "example.com".into(),
            target: "https://example.com/page".into(),
            warning: Some(LinkWarning {
                reasons: vec![WarningReason::Disguised],
                label: "https://git\u{202e}hub.com/".into(),
                address: Some("https://git\u{202e}hub.com/".into()),
                // As the grid model reports it: a host with U+202E fails IDNA, so the address has no parse.
                address_parsed: None,
                more: 0,
            }),
        },
    ];
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .children(disclosures.iter().map(|disclosure| {
            DisclosureView::new(disclosure, None, Drawn::default()).panel(window, cx)
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests;
