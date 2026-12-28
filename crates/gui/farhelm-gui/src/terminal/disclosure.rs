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
//! then ends with the tunnel hint, which says that a plain click opens the address on this Mac, and that Cmd-click opens
//! it through a tunnel or can't ([`super::tunnels`]). A hyperlink's panel keeps its warning and adds the hint after it.
//!
//! A click opens the hyperlink only while the panel is fully visible. It records its hitbox and the window's content
//! area every frame ([`Drawn`]). In both the terminal and a directly integrated agent's transcript, the user must also
//! have had a chance to see the panel like that before pressing (R-E8249, R-99F5K): a panel that was on screen only
//! clipped or covered has not been seen, and one that gets clipped or covered has to be seen again. A file link's
//! panel ([`super::files`]) goes through the same check.
//!
//! The layer manager draws the panel on top as a non-focusing popover, anchored to a zero-width element
//! by the pointer.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use farhelm_grid_model::{LinkDisclosure, WarningReason};
use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Div, FontWeight, HighlightStyle,
    HitboxBehavior, HitboxId, InteractiveElement, IntoElement, MouseDownEvent, ParentElement,
    Pixels, Point, Render, Stateful, StatefulInteractiveElement, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};

use super::files::ClickAction;
use crate::host_text::{self, HostSentence, HostText};
use crate::theme::{self, Palette, metrics};

/// Where a link panel's anchor sits against the pointer, in terminals and transcripts: its left edge 12 pixels right of
/// it, spanning from 4 pixels above to 12 below. The layer manager puts a popover 4 pixels past its anchor, so the
/// panel's top lands 16 pixels below the pointer, or its bottom 8 pixels above it when there is no room below: the old
/// `showLinkTarget`'s offsets.
pub(crate) const OFFSET_X: f32 = 12.;
pub(crate) const ABOVE: f32 = 4.;
pub(crate) const BELOW: f32 = 12.;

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
    /// Whether the user has yet to see this panel whole. GPUI can paint a frame to dispatch a key, such as the modifier
    /// of a Cmd-click, before showing it, so a panel that looks clear in the last frame drawn may still look covered,
    /// or be missing, on screen.
    ///
    /// Set on a new panel's first paint and again by a frame that clips or covers it; cleared only once a frame in
    /// which it was whole is shown ([`witnessed`]). A replacement gets its own [`Drawn`] and starts over.
    awaiting_presentation: bool,
}

/// What blocked the click, which decides what the refusal advises (R-7RPY1): only `NotVisible` is about the window's
/// size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hidden {
    /// The panel doesn't fit the window: it runs past the content area, even when a cover also overlaps it or it has yet
    /// to reach the screen, or its link is held back because the panel was too large to show.
    NotVisible,
    Covered,
    /// The panel fits and nothing covers it, but the user hasn't seen it like that yet: it is new, or it was clipped or
    /// covered until a frame that has yet to be shown. Kept apart from `Absent` for file links: such a click on one
    /// does nothing at all (R-M5XPE). A web link still explains its refusal (R-7RPY1), except where a transcript label
    /// reveals its address instead (R-Z6HX9).
    Unpresented,
    /// No current panel was open for the link: none has been drawn yet, it was put away (by Escape or an earlier press),
    /// it lacks the tunnel hint it needs now, or its link is held back for a reason other than the panel's size.
    Absent,
}

impl Hidden {
    /// Why a web or tunnel open was refused, and what to do about it: enlarge the window only when its size is what hid
    /// the panel, and otherwise hover again (R-7RPY1). "Move the pointer away" is needed because the refused link stays
    /// held back while the pointer rests on it.
    pub(crate) const fn link_words(self) -> &'static str {
        match self {
            Self::NotVisible => {
                "Can't open link: the full link preview isn't visible. Enlarge the window and hover again."
            }
            Self::Unpresented | Self::Absent => {
                "Can't open link: the link preview wasn't fully shown when you clicked. Move the pointer away and hover again."
            }
            Self::Covered => {
                "Can't open link: the link preview is covered by another panel. Move the pointer and hover again."
            }
        }
    }

    /// A closed preview needs a fresh hover (R-FAJVX). A click still waiting for the first clear frame stays
    /// silent. Open starts with a download even when the file type turns out not to open.
    pub(crate) const fn file_words(self, action: ClickAction) -> Option<&'static str> {
        Some(match (self, action) {
            (Self::Unpresented, _) => return None,
            (Self::Absent, ClickAction::Download | ClickAction::Open) => {
                "Can't download file: the file preview wasn't fully shown when you clicked. Move the pointer away and hover again."
            }
            (Self::NotVisible, ClickAction::Download | ClickAction::Open) => {
                "Can't download file: the full file preview isn't visible. Enlarge the window and hover again."
            }
            (Self::Covered, ClickAction::Download | ClickAction::Open) => {
                "Can't download file: the file preview is covered by another panel. Move the pointer and hover again."
            }
            (Self::Absent, ClickAction::Copy) => {
                "Can't copy file: the file preview wasn't fully shown when you clicked. Move the pointer away and hover again."
            }
            (Self::NotVisible, ClickAction::Copy) => {
                "Can't copy file: the full file preview isn't visible. Enlarge the window and hover again."
            }
            (Self::Covered, ClickAction::Copy) => {
                "Can't copy file: the file preview is covered by another panel. Move the pointer and hover again."
            }
        })
    }
}

/// The disclosure must fit inside the window's content area and remain uncovered in the last rendered frame, by a
/// surface that blocks the pointer or a display-only one painted over it (R-PKRA3). Checking the hitbox itself keeps
/// a retained record from an earlier frame from admitting a click. The panel must have reached the screen like that
/// too (R-TS3VJ, [`witnessed`]). A clipped or covered panel is reported as that first, presented or not, because a click
/// on a file link explains those and stays silent only about a panel the user was about to see, or one that left the
/// window before they could.
///
/// The owner saves this result at mouse down, before the press can close the panel or end an armed sequence, so a
/// presentation before mouse up cannot admit an early click.
pub(crate) fn visibility(drawn: &Drawn, window: &Window, cx: &App) -> Result<(), Hidden> {
    let panel = drawn.get().ok_or(Hidden::Absent)?;
    if !fits(panel.bounds, panel.area) {
        return Err(Hidden::NotVisible);
    }
    match crate::layers::pointer_covers(panel.hitbox, panel.bounds, window, cx) {
        Some(true) => Err(Hidden::Covered),
        _ if panel.awaiting_presentation => Err(Hidden::Unpresented),
        None => Err(Hidden::Absent),
        Some(false) => Ok(()),
    }
}

/// Whether a press on a file link is about the panel `drawn` records. Even a panel closed after presentation
/// counts, so the click can explain how to get it back (R-FAJVX). Before paint or while waiting for a clear frame,
/// the press is only a press on text, and its release does nothing (R-M5XPE).
///
/// This asks about the panel itself rather than taking the press's saved visibility, which says `Absent` once an
/// earlier press has closed the panel's layer. A mouse press draws no frame, so a quick second click can find such a
/// panel still waiting for the screen, and must stay as silent as the first.
pub(crate) fn file_press_counts(drawn: &Drawn, window: &Window, cx: &App) -> bool {
    drawn.get().is_some() && visibility(drawn, window, cx) != Err(Hidden::Unpresented)
}

/// Whether the panel opened by a pointer at `at` was too tall for the window to show beside it: it fitted neither below
/// nor above, so the layer manager's clamp pushed it back over its own anchor. A larger window helps only then (R-7RPY1).
/// Merely covering the resting pointer doesn't show that, because the pointer may have moved since it was at `at`. Reads
/// where the panel was last drawn, so the answer outlasts the panel; `false` for one never drawn.
pub(crate) fn too_tall_beside(drawn: &Drawn, at: Point<Pixels>) -> bool {
    drawn.get().is_some_and(|panel| {
        panel.bounds.top() < at.y + px(BELOW) && panel.bounds.bottom() > at.y - px(ABOVE)
    })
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
///
/// The card admits no click until the window has had a chance to present it whole, and again after any frame that
/// clipped or covered it ([`DrawnPanel::awaiting_presentation`]).
///
/// Whether the card fits is known as it paints. Whether a later surface covers it is not, since the check reads the
/// last frame GPUI finished ([`crate::layers::pointer_covers`]), so that part is asked at two later points: the shown
/// callback asks it before it ends the wait, and the next paint asks it to start the wait again. The callback alone
/// would miss a cover that goes away in a frame drawn before it runs.
///
/// NOTE: This relies on the card painting in every frame it is part of. No view that holds one is cached, so the frame
/// in which a cover goes away always paints the card again, and that paint asks for the callback that ends the wait.
pub(crate) fn witnessed(panel: impl IntoElement, drawn: Drawn) -> impl IntoElement {
    witnessed_inside(panel, px(0.), drawn)
}

/// [`witnessed`] for a card whose outer `edge` holds only its border and padding. Something may touch that edge
/// without hiding any words or commands. A menu needs this for its commands' own help, whose notch ends on the
/// menu's border.
pub(crate) fn witnessed_inside(
    panel: impl IntoElement,
    edge: Pixels,
    drawn: Drawn,
) -> impl IntoElement {
    let recorder = canvas(
        move |bounds, window, _| {
            window
                .insert_hitbox(bounds.inset(edge), HitboxBehavior::Normal)
                .id
        },
        move |bounds, hitbox, window, cx| {
            let bounds = bounds.inset(edge);
            let area = crate::desktop::linux_title_bar::content_area(window);
            // While this frame paints, the last finished one is the frame before it, so the previous paint's hitbox
            // finds the pointer-blocking surfaces that covered the panel there. The display-only surfaces are recorded
            // as a frame is prepared, so for those the same check already sees this frame, hence this frame's bounds.
            // Between them, a cover in any frame starts the wait again by the next paint, and until then the press
            // itself finds the cover (`visibility`).
            let awaiting_presentation = !fits(bounds, area)
                || drawn.get().is_none_or(|last| {
                    last.awaiting_presentation
                        || crate::layers::pointer_covers(last.hitbox, bounds, window, cx)
                            != Some(false)
                });
            drawn.set(Some(DrawnPanel {
                bounds,
                area,
                hitbox,
                awaiting_presentation,
            }));
            if awaiting_presentation {
                let drawn = drawn.clone();
                // A later paint can come before the callback, so judge the panel as last painted, which is the frame
                // on screen or about to be.
                crate::prompt::when_shown(window, move |window, cx| {
                    if let Some(panel) = drawn.get()
                        && fits(panel.bounds, panel.area)
                        && crate::layers::pointer_covers(panel.hitbox, panel.bounds, window, cx)
                            == Some(false)
                    {
                        drawn.set(Some(DrawnPanel {
                            awaiting_presentation: false,
                            ..panel
                        }));
                    }
                });
            }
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
    message_line_in(message_frame(cx), id, label, content)
}

/// [`message_line`]'s status element around an already styled `frame`, for a line whose text follows its surface's
/// own look ([`LineLook`]).
fn message_line_in(
    frame: Div,
    id: &'static str,
    label: gpui::SharedString,
    content: impl IntoElement,
) -> gpui::AnyElement {
    frame
        .id(id)
        .debug_selector(move || id.into())
        .role(crate::components::Role::Status)
        .aria_label(label)
        .child(content)
        .into_any_element()
}

/// A terminal or transcript owns the rest of a click sequence after its
/// top message or upload strip disappears. The messages themselves can't
/// do this since the next press may land on newly exposed text.
#[derive(Clone, Default)]
pub(crate) struct MessagePresses {
    /// Capture at the root sees fresh presses even while this tab is hidden.
    put_away: Rc<Cell<Option<crate::focus::Mark>>>,
}

impl MessagePresses {
    /// A top line dismisses on press, an upload button on activation.
    /// Only pointer dismissals have subsequent clicks to absorb.
    pub(crate) fn dismissed_by_pointer(&self, cx: &App) {
        self.put_away
            .set(Some(crate::focus::Mark::click_sequence(cx)));
    }

    /// `line`, a message, taking the presses that land on it: `put_away` clears it, and nothing underneath hears of the
    /// press or gets the hover. Focus stays where it is, and the wheel still scrolls the surface. The surface's own
    /// press handlers don't see such a press, so anything of theirs that it should do as well belongs in `put_away`.
    ///
    /// Only the first press of a double-click puts the message away. A click on a link can bring a message up under the
    /// pointer, and the second press of that double-click isn't about the message.
    pub(crate) fn taken_by(
        &self,
        line: AnyElement,
        put_away: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let presses = self.clone();
        div()
            .block_mouse_except_scroll()
            .on_any_mouse_down(move |event, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
                if event.click_count <= 1 {
                    presses.dismissed_by_pointer(cx);
                    put_away(event, window, cx);
                }
            })
            .child(line)
            .into_any_element()
    }

    /// Capture handlers that retire unrelated messages need the same
    /// decision before the guard can stop the press in bubble.
    pub(crate) fn absorbs(&self, event: &MouseDownEvent, cx: &App) -> bool {
        event.click_count > 1 && self.put_away.get() == Some(crate::focus::Mark::click_sequence(cx))
    }

    /// Draw above everything the message can uncover, including chat's
    /// new-lines button. Consult live state on every press since events
    /// can arrive on either side of a dismissal before the next paint.
    /// Window capture still sees the press. Stopping it in bubble keeps
    /// the surface from starting a gesture for the release to finish.
    pub(crate) fn guard(&self) -> Div {
        let presses = self.clone();
        div()
            .absolute()
            .inset_0()
            .on_any_mouse_down(move |event, window, cx| {
                if presses.absorbs(event, cx) {
                    cx.stop_propagation();
                    window.prevent_default();
                }
            })
    }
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

// ---- A refused click's explanation, at its line or raised ----------------------------------------------------------

/// The text style a surface's message line takes from the surface, set on the line itself rather than inherited, so
/// that its raised copy looks the same. The raised copy is drawn in the layer manager's tree, outside the surface, and
/// inherits nothing from it: without this a directly integrated agent's transcript, whose lines are set in the terminal
/// font at its line height, would see the explanation change font and height (and maybe wrap differently) as it is
/// raised. The default inherits, as a terminal's line does, whose surface sets neither.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LineLook {
    /// The font family the line is set in, or `None` to inherit.
    pub(crate) font_family: Option<&'static str>,
    /// The line height, or `None` to inherit.
    pub(crate) line_height: Option<Pixels>,
}

impl LineLook {
    /// `frame` with this look set on it.
    fn apply(self, frame: Div) -> Div {
        frame
            .when_some(self.font_family, |frame, family| frame.font_family(family))
            .when_some(self.line_height, |frame, height| frame.line_height(height))
    }
}

/// What [`RefusalLine`] needs to know about the surface `T` that owns one, given once as a constant by each owner.
pub(crate) struct RefusalOwner<T> {
    /// The status line's element id, which tests and assistive technology read the explanation by, raised or not.
    pub(crate) line: &'static str,
    /// The element id of the anchor the raised copy is placed by.
    pub(crate) anchor: &'static str,
    /// Where the owner keeps its [`RefusalLine`], for the steps that run after the frame.
    pub(crate) slot: fn(&mut T) -> &mut RefusalLine,
    /// Whether the owner still wants explanation `text` raised, asked again after the frame because a move, a new
    /// press or a retirement can come first.
    pub(crate) still_raised: fn(&T, &gpui::SharedString, &App) -> bool,
    /// A press on the ordinary line: clear the owner's explanation, as a press in the surface does.
    pub(crate) put_away: fn(&mut T, &mut Window, &mut Context<T>),
}

impl<T> Clone for RefusalOwner<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for RefusalOwner<T> {}

/// A refused link click's explanation, which a terminal and a directly integrated agent's transcript draw the same way:
/// on its ordinary line over the top of the surface, or raised above the approval cards (R-FV5SS) while the owner says
/// so. An approval card can cover the ordinary line, and a click refused because a card covered the link's display
/// would then hide its own reason.
///
/// The owner decides when to raise; this owns the handoff between the two rungs. While raised, the ordinary line stays
/// as an invisible placeholder of the same height, so the tunnel notice stacked under it keeps its place and the raised
/// copy has an anchor, and exactly one of the two is the announced status in every frame, the frame that takes the
/// raised copy down included. The raised copy is display only (R-FQ0R9): a press on it reaches the card under it. The
/// ordinary line takes the press and goes ([`MessagePresses`]), but not while a copy is raised or about to be.
///
/// The owner must also keep two rules this cannot see: raise only while the link's display is held back, so the raised
/// line never paints over a reopened display the cover check cannot see it on (R-2B4KQ), and take the raised copy down
/// at once on a new press in the surface ([`RefusalLine::hide`]).
#[derive(Default)]
pub(crate) struct RefusalLine {
    /// The raised copy, while the layer manager shows it.
    pill: Option<crate::layers::PillId>,
    /// The presses on the ordinary line, on the file links' status line in its place, and on the upload strip's Dismiss.
    pub(crate) presses: MessagePresses,
}

impl RefusalLine {
    /// Forget a raised copy the layer manager no longer shows, which it drops with no word to the owner when the
    /// anchor leaves the frame (the surface was hidden, or the owner drew no line). Returns whether that happened, so
    /// the owner can stop raising: the hover it raised for is stale once the surface comes back.
    pub(crate) fn lost(&mut self, window: &Window, cx: &App) -> bool {
        let lost = self
            .pill
            .is_some_and(|id| !crate::layers::pill_shown(id, window, cx));
        if lost {
            self.pill = None;
        }
        lost
    }

    /// Take the raised copy down now: a new press in the surface clears the explanation.
    pub(crate) fn hide(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(id) = self.pill.take() {
            crate::layers::hide_pill(id, window, cx);
        }
    }

    /// The element to draw where the explanation `text` belongs, or `None` when there is no explanation. Call
    /// [`RefusalLine::lost`] first in the same frame.
    ///
    /// With `raise`, the raised copy is shown after this frame, once the placeholder's anchor is drawn, and only if
    /// the owner's [`RefusalOwner::still_raised`] still holds for that text then. Without it, a raised copy is taken
    /// down after this frame. The line, its placeholder and the raised copy all take `look`; a raised copy keeps the
    /// look it went up with, as it keeps its text.
    pub(crate) fn draw<T: 'static>(
        &mut self,
        owner: RefusalOwner<T>,
        text: Option<gpui::SharedString>,
        look: LineLook,
        raise: bool,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Option<AnyElement> {
        let RefusalOwner {
            line: line_id,
            anchor: anchor_id,
            slot,
            still_raised,
            put_away,
        } = owner;
        if let Some(id) = self.pill.filter(|_| !raise) {
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                crate::layers::hide_pill(id, window, cx);
                let _ = owner.update(cx, |owner, cx| {
                    let line = slot(owner);
                    if line.pill == Some(id) {
                        line.pill = None;
                        cx.notify();
                    }
                });
            });
        }
        let text = text?;
        if !raise && self.pill.is_none() {
            let line = message_line_in(look.apply(message_frame(cx)), line_id, text.clone(), text);
            return Some(self.presses.taken_by(
                line,
                cx.listener(move |owner, _: &MouseDownEvent, window, cx| {
                    put_away(owner, window, cx)
                }),
            ));
        }
        let anchor = crate::layers::Anchor::for_element(anchor_id, window, cx);
        let tracker = anchor.track();
        if raise && self.pill.is_none() {
            let owner = cx.weak_entity();
            let expected = text.clone();
            window.defer(cx, move |window, cx| {
                let _ = owner.update(cx, |owner, cx| {
                    if !still_raised(owner, &expected, cx) || slot(owner).pill.is_some() {
                        return;
                    }
                    let view = cx.new(|_| RefusalPill {
                        id: line_id,
                        text: expected,
                        look,
                    });
                    let shown =
                        crate::layers::show_terminal_refusal(view.into(), anchor, window, cx);
                    slot(owner).pill = shown;
                    if shown.is_some() {
                        cx.notify();
                    }
                });
            });
        }
        // The placeholder only measures the text and tracks its bounds; the announced status is the raised copy. The line
        // drawn for the one frame before the copy is up takes no pointer either: over a refused link on the top rows it
        // would end the hover that the raise depends on, and the copy would never go up.
        let line = if self.pill.is_some() {
            look.apply(message_frame(cx))
                .invisible()
                .child(text)
                .into_any_element()
        } else {
            message_line_in(look.apply(message_frame(cx)), line_id, text.clone(), text)
        };
        Some(
            div()
                .relative()
                .child(line)
                .child(tracker)
                .into_any_element(),
        )
    }
}

/// The raised copy's view: the fixed text of one refusal. The owner's next press takes this instance down before
/// another refusal can replace it.
struct RefusalPill {
    id: &'static str,
    text: gpui::SharedString,
    /// The owner's line look, so the copy matches the line it stands in for.
    look: LineLook,
}

impl Render for RefusalPill {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(message_line_in(
            self.look.apply(message_frame(cx)),
            self.id,
            self.text.clone(),
            self.text.clone(),
        ))
    }
}

/// One judgment of a hyperlink. The owner replaces the panel when the hovered link changes (R-7ED6A).
pub(crate) struct DisclosureView {
    host: HostText,
    /// The whole destination, never shortened: the panel wraps it instead.
    target: HostText,
    /// The bytes of the target to draw marked ([`LinkDisclosure::difference`]): set only on a warning about an address
    /// that names another place.
    mark: Option<Range<usize>>,
    /// The loud form, when the grid model found a reason to doubt the link.
    warning: Option<Warning>,
    /// What the session's tunnels say about a remote host's loopback link ([`super::tunnels::Destination::hint`]), drawn
    /// last, after the warning if there is one, which it never replaces (R-EAST9: the hover "preserves any OSC hyperlink
    /// mismatch warning").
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
        witnessed(self.content(window, cx), self.drawn.clone()).into_any_element()
    }

    /// The transcript menu puts its commands below the same destination and warnings. It must
    /// witness the whole menu, since showing the address alone cannot authorize a hidden command.
    pub(crate) fn content(&self, window: &Window, cx: &App) -> AnyElement {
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
        panel.into_any_element()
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
