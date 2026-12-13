//! The transcript's clickable web addresses and file paths (R-Z6HX9: "web links and file paths are clickable").
//!
//! Nothing here recognizes a link or decides what a file is. Recognition is the terminal's own
//! ([`farhelm_grid_model::text_links`]: the printed-address and printed-path rules a terminal row is read by), and a
//! file path goes through the terminal's file links ([`FileLinks`]) with a [`LinkRange::Span`] in place of grid cells,
//! so its host check, disclosure, click, refusals, download and copy are the ones `CONTRACT/file-links.md` describes
//! for a terminal. This module only maps the pointer to a link and back, through each row's [`TextProbe`].
//!
//! - **Only unescaped host text links.** [`HostText::plain_stretches`] checks a whole Markdown line at once. Even
//!   across a style change a link never contains or touches an escape (R-07RYQ), and an address hidden behind a
//!   `<U+…>` stays plain text.
//! - **An ordinary web address opens on click.** The printed address is the target, so it needs no destination
//!   display (R-2VP7A). The click opens it through the platform opener, as a terminal's intercepted link click does.
//!   The Terminal settings' link-click choice is about which of Farhelm and a terminal program gets a
//!   click (R-VSRPH, R-MMYJW), and there is no program here to give it to. The transcript has no program hyperlinks, so
//!   no label can differ from its target and no mismatch warning arises.
//! - **A loopback address in a remote session offers a tunnel, on a Mac, as in a terminal** (R-EAST9, R-Z6HX9,
//!   R-99F5K). The session's tunnels, which its terminals share ([`Tunnels`]), are read as a terminal reads them
//!   ([`tunnels::follow_loopback_hover`]), and the hover shows the terminal's destination display ([`DisclosureView`])
//!   with the terminal's tunnel hint ([`Tunnels::destination`]). It names the host and port, offers ⌘-click to open
//!   through a tunnel and says a plain click opens the address on this Mac. The terminal's tunnel gesture
//!   ([`tunnels::is_open_gesture`], Cmd alone) goes through [`Tunnels::open`] with its first-tunnel warning.
//!   Both clicks require a successful tunnel read and, for a remote session, a fully visible hint at the press.
//!   A failed tunnel action shows in the terminal's notice ([`tunnels::notice_line`]), which the view stacks under
//!   this module's message line.
//! - **A file path is a terminal's file link.** Hovering one checks it on the session's host; only a downloadable
//!   file gets the underline and the pointing hand, and it or a file over the download limit gets the disclosure,
//!   drawn by the pointer through the same popover as a terminal's. A click is judged on that painted disclosure, and
//!   only a downloadable file's can vouch for one, so a click on a file over the limit does nothing. The status line
//!   and a refused click's explanation sit over the top of the transcript.
//! - **A click needs a primary press and release on the same link** within the terminal's jitter (R-Y6G4A), with
//!   no other press or release in between. A press on a link still starts a row selection (R-D132T). A drag from a
//!   link selects rows and opens nothing. A hidden transcript misses moves and releases, so a switch to a shell tab
//!   ends any press.

use std::cell::Cell;
use std::rc::Rc;

use farhelm_grid_model::{LinkDisclosure, LinkKind, text_links, tunnel_port, web_target};
use farhelm_helm_client::Transfers;
use farhelm_input_mapping::Platform;
use gpui::{
    AnyElement, AnyView, App, AppContext as _, Context, DispatchPhase, Entity, IntoElement,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, SharedString, Styled, Subscription, WeakEntity, Window, div, px,
};

use super::view::DirectAgentView;
use crate::actions::THIS_PLATFORM;
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText, TextProbe};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::terminal::attached::CLICK_JITTER;
use crate::terminal::disclosure::{self, DisclosureView, Drawn, Hidden};
use crate::terminal::files::{FileDisclosureView, FileLinks, LinkRange};
use crate::terminal::tunnels::{self, Tunnels};

/// The element id of a refused click's explanation, named as the other refusal lines' ids are (`rail_notices`'
/// `CLEAR_REFUSAL_ID`, say), and how the tests find it.
pub(super) const REFUSAL_ID: &str = "direct-agent-link-refusal";

/// Where a file disclosure's anchor sits against the pointer, as a terminal's does (`attached`'s
/// `DISCLOSURE_OFFSET_X` and its neighbours): 12 pixels right of it, from 4 above to 12 below.
const DISCLOSURE_OFFSET_X: f32 = 12.;
const DISCLOSURE_ABOVE: f32 = 4.;
const DISCLOSURE_BELOW: f32 = 12.;

/// What a click on one transcript link does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum LinkTarget {
    /// The exact text [`web_target`] accepted. The terminal and the helm count these UTF-8 bytes for the
    /// tunnel limit (R-NFHM0). Percent encoding can make a path longer, and resolving `..` can make it shorter.
    Web(String),
    /// A printed path, checked and acted on by the file links.
    File(LinkRange),
}

/// Append a complete host value and record its links in `found` in drawing order. A link has one hit region and
/// one underline even when it spans several Markdown styles. A path's [`LinkRange::Span`] is keyed by `row` and
/// its byte range in [`HostSentence::shown_text`], which includes any app words before the value.
///
/// A printed address that the strict rule refuses ([`web_target`]) is no link at all: it is drawn, but neither
/// underlined nor opened, as a terminal row's is.
pub(super) fn linked(
    sentence: HostSentence,
    value: &HostText,
    append: impl FnOnce(HostSentence, &HostText) -> HostSentence,
    row: usize,
    found: &mut Vec<LinkTarget>,
) -> HostSentence {
    let mut kinds = Vec::new();
    let stretches = value.plain_stretches(|text| {
        kinds = text_links(text);
        kinds.iter().map(|(_, range)| range.clone()).collect()
    });
    let offset = if stretches.is_empty() {
        0
    } else {
        sentence.shown_text().len()
    };
    let mut sentence = append(sentence, value);
    // Escape checks can drop ranges but keep their order. Scanning from the start for each match would make
    // finding all the links on one long, formatted line quadratic.
    let mut kinds = kinds.into_iter();
    for (range, text) in stretches {
        let kind = kinds
            .find(|(_, found)| *found == range)
            .map(|(kind, _)| kind);
        let target = match kind {
            Some(LinkKind::Text) => web_target(&text, true).map(|_| LinkTarget::Web(text)),
            Some(LinkKind::Path) => Some(LinkTarget::File(LinkRange::Span {
                row,
                range: offset + range.start..offset + range.end,
                path: text,
            })),
            Some(LinkKind::Osc { .. }) | None => None,
        };
        if let Some(target) = target {
            sentence = sentence.link(range);
            found.push(target);
        }
    }
    sentence
}

/// One transcript row's links as last drawn: where its sentence reports the pointer, and what each link does.
pub(super) struct RowLinks {
    pub(super) probe: TextProbe,
    pub(super) targets: Vec<LinkTarget>,
}

/// The link the pointer rests on.
#[derive(Clone, Debug, PartialEq)]
struct Hover {
    row: usize,
    /// The link's number within its row, in [`linked`] order.
    link: usize,
    target: LinkTarget,
    /// Where the pointer was when it reached the link, which a file disclosure stays anchored by.
    at: Point<Pixels>,
}

impl Hover {
    /// Whether `other` is the same link, wherever on it the pointer is.
    fn same_link(&self, other: &Hover) -> bool {
        self.row == other.row && self.link == other.link && self.target == other.target
    }
}

/// A primary press on a link, followed to its release (`attached`'s `LinkPress`, without the held-back panel, which
/// does not arise here).
struct Press {
    row: usize,
    link: usize,
    target: LinkTarget,
    at: Point<Pixels>,
    /// The web link's destination at mouse down. A later answer cannot authorize an earlier press.
    destination: tunnels::Destination,
    /// The disposition of the disclosure at mouse down, before the layer manager closes it.
    visibility: Result<(), Hidden>,
    /// The painted file disclosure that vouched for the press, by generation; a later disclosure cannot borrow it.
    disclosure: Option<u64>,
}

/// The destination display beside the pointer (`attached`'s `Disclosure`): a file path's whose check found a
/// downloadable file or one over the download limit, or a remote loopback address's carrying its host-and-port line. An
/// address with no such line gets none, as a printed address in a terminal does.
struct Disclosure {
    link: LinkTarget,
    /// The host-and-port line a remote loopback address's display carries; `None` for a file's.
    hint: Option<HostSentence>,
    at: Point<Pixels>,
    /// Which display this is, counting every one the transcript opened: its anchor's key.
    generation: u64,
    layer: Option<LayerId>,
    drawn: Drawn,
    /// A press came since it opened: it closed the display, which comes back after the press.
    pressed: bool,
    /// It was closed with no press (Escape): it stays closed while the pointer rests on the same link.
    dismissed: bool,
}

/// The transcript's link state: the file links it checks through, each row's links as last drawn, and the hover,
/// press, display and refusal they drive.
pub(super) struct TranscriptLinks {
    files: Entity<FileLinks>,
    /// Indexed by transcript row, replaced on every draw and emptied when a shell tab hides the transcript.
    rows: Vec<RowLinks>,
    hover: Option<Hover>,
    press: Option<Press>,
    /// The press's disclosure disposition, taken in the capture phase, before the layer manager can close the display.
    press_visibility: Option<Result<(), Hidden>>,
    disclosure: Option<Disclosure>,
    disclosure_anchor: Option<Anchor>,
    disclosures: u64,
    /// A refused click's explanation, until the next press.
    refusal: Option<SharedString>,
    /// The link a refusal was for: it gets no display and no new check until the pointer reaches another link.
    refused: Option<(usize, usize)>,
    /// The session's tunnels, shared with the session's terminals, which say whether a loopback address is a remote
    /// host's port.
    tunnels: Entity<Tunnels>,
    /// The platform the loopback hover and the file links are decided for: this machine's, or a test's.
    platform: Platform,
    /// The transcript area's top left in window coordinates, recorded at paint, which the disclosure's anchor is placed
    /// against.
    origin: Rc<Cell<Option<Point<Pixels>>>>,
    /// Where the pointer last moved over the transcript, which tells a display drawn over the pointer from the pointer
    /// leaving ([`TranscriptLinks::left`]).
    pointer: Option<Point<Pixels>>,
    _files: Subscription,
}

impl TranscriptLinks {
    /// The links of session `session`'s transcript, checking paths through `transfers` and reading whether its host is
    /// remote from `tunnels`, the session's.
    pub(super) fn new(
        session: String,
        transfers: Option<Transfers>,
        tunnels: Entity<Tunnels>,
        cx: &mut Context<DirectAgentView>,
    ) -> Self {
        let files = cx.new(|_| FileLinks::new(session, transfers));
        let watch = cx.observe(&files, |_, _, cx| cx.notify());
        TranscriptLinks {
            files,
            rows: Vec::new(),
            hover: None,
            press: None,
            press_visibility: None,
            disclosure: None,
            disclosure_anchor: None,
            disclosures: 0,
            refusal: None,
            refused: None,
            tunnels,
            platform: THIS_PLATFORM,
            origin: Rc::default(),
            pointer: None,
            _files: watch,
        }
    }

    /// Decide the loopback hover and the file links' opening modifier for `platform` instead of this machine's, so
    /// tests on any machine cover the Mac's hover (`AttachedTerminal::set_platform`'s counterpart).
    #[cfg(test)]
    pub(super) fn set_platform(&mut self, platform: Platform) {
        self.platform = platform;
    }

    /// The session's shared destination for a web link, or `Direct` for a path whose click uses the file check.
    /// A transcript has no program to own a click, so the terminal's link-click choice never withholds an offer
    /// here (R-XVKZJ).
    fn destination(&self, target: &LinkTarget, cx: &App) -> tunnels::Destination {
        match target {
            LinkTarget::Web(url) => self.tunnels.read(cx).destination(url, self.platform),
            LinkTarget::File(_) => tunnels::Destination::Direct,
        }
    }

    // ---- Drawing --------------------------------------------------------------------------------------------------

    /// Take this draw's rows, and drop a hover or a press whose link the new rows no longer hold at its place.
    pub(super) fn drawn(&mut self, rows: Vec<RowLinks>, cx: &mut Context<DirectAgentView>) {
        self.rows = rows;
        let holds = |row: usize, link: usize, target: &LinkTarget, rows: &[RowLinks]| {
            rows.get(row)
                .and_then(|row| row.targets.get(link))
                .is_some_and(|held| held == target)
        };
        if self
            .hover
            .as_ref()
            .is_some_and(|hover| !holds(hover.row, hover.link, &hover.target, &self.rows))
        {
            self.hover = None;
            cx.notify();
        }
        if self
            .press
            .as_ref()
            .is_some_and(|press| !holds(press.row, press.link, &press.target, &self.rows))
        {
            self.press = None;
        }
    }

    /// A hidden tab has no rows to press, even while GPUI still dispatches to the previous frame's listeners.
    pub(super) fn row_drawn(&self, row: usize) -> bool {
        row < self.rows.len()
    }

    /// Web links underline immediately, even while a loopback address awaits the helm's answer. Paths underline
    /// only once their check finds a downloadable file.
    pub(super) fn underlined(&self, row: usize, cx: &App) -> Option<usize> {
        let hover = self.hover.as_ref().filter(|hover| hover.row == row)?;
        self.acts(&hover.target, cx).then_some(hover.link)
    }

    /// The pointing hand follows the underline, including while a tunnel read is pending.
    pub(super) fn points_at(&self, row: usize, cx: &App) -> bool {
        self.underlined(row, cx).is_some()
    }

    /// Hover feedback identifies web links before click admission. A path needs a ready file at that very place.
    fn acts(&self, target: &LinkTarget, cx: &App) -> bool {
        match target {
            LinkTarget::Web(_) => true,
            LinkTarget::File(link) => self.file_ready(link, cx),
        }
    }

    /// The current hover's check found a downloadable file for `link`, and no refused click holds it back. This is
    /// what the underline, the pointing hand and a click need.
    fn file_ready(&self, link: &LinkRange, cx: &App) -> bool {
        let files = self.files.read(cx);
        self.refused.is_none() && files.tracking() == Some(link) && files.ready_for(link)
    }

    /// The current hover's check found a file to disclose for `link`: a downloadable one, or one over the download
    /// limit whose disclosure explains why the path does nothing. Only the display needs this; nothing acts on it.
    fn file_disclosed(&self, link: &LinkRange, cx: &App) -> bool {
        let files = self.files.read(cx);
        self.refused.is_none()
            && files.tracking() == Some(link)
            && files.disclosure_stat(link).is_some()
    }

    /// Ask the file links about the hovered path, after this frame, and the session's tunnels about a hovered loopback
    /// address ([`tunnels::follow_loopback_hover`]). Leaving a path drops its check.
    pub(super) fn follow_hover(&self, cx: &mut Context<DirectAgentView>) {
        let loopback = self.hover.as_ref().is_some_and(
            |hover| matches!(&hover.target, LinkTarget::Web(url) if tunnel_port(url).is_some()),
        );
        tunnels::follow_loopback_hover(&self.tunnels, loopback, self.platform, cx);
        let wanted = self
            .hover
            .as_ref()
            .filter(|_| self.refused.is_none())
            .and_then(|hover| match &hover.target {
                LinkTarget::File(link) => Some(link.clone()),
                LinkTarget::Web(_) => None,
            });
        if self.files.read(cx).tracking() != wanted.as_ref() {
            let (files, platform) = (self.files.clone(), self.platform);
            cx.defer(move |cx| files.update(cx, |files, cx| files.follow(wanted, platform, cx)));
        }
    }

    /// Keep the destination display in step with the hover, as `attached`'s `place_disclosure` does, and return its
    /// anchor to draw in the transcript area. A disclosed path ([`TranscriptLinks::file_disclosed`]) or a remote
    /// loopback address under the pointer gets a display, opened after this frame once its anchor is drawn; another
    /// link, none, or a display a press closed, once the press ended, gets a fresh one or none. One closed with no
    /// press (Escape) stays closed while the pointer rests on the same link.
    pub(super) fn place_disclosure(
        &mut self,
        pressing: bool,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) -> Option<AnyElement> {
        let pressing = pressing || self.press.is_some();
        let wanted = self.hover.as_ref().and_then(|hover| match &hover.target {
            LinkTarget::File(link) if self.file_disclosed(link, cx) => {
                Some((hover.target.clone(), hover.at, None))
            }
            LinkTarget::File(_) => None,
            LinkTarget::Web(_) => self
                .destination(&hover.target, cx)
                .hint()
                .map(|hint| (hover.target.clone(), hover.at, Some(hint))),
        });
        if let Some(shown) = &mut self.disclosure
            && !shown.pressed
            && !shown.dismissed
            && shown
                .layer
                .is_some_and(|layer| !layers::is_open(layer, window, cx))
        {
            shown.dismissed = true;
        }
        // The hint counts too, as in a terminal: a display drawn before the session's tunnels were read again (a tunnel
        // opened, the host renamed) opens again with the new words rather than keeping the old ones.
        let current = self.disclosure.as_ref().is_some_and(|shown| {
            wanted.as_ref().map(|(link, _, hint)| (link, hint.as_ref()))
                == Some((&shown.link, shown.hint.as_ref()))
                && (pressing
                    || shown.dismissed
                    || shown
                        .layer
                        .is_none_or(|layer| layers::is_open(layer, window, cx)))
        });
        if !current {
            let old = self.disclosure.take().and_then(|shown| shown.layer);
            if let Some((link, at, hint)) = wanted {
                self.disclosures += 1;
                self.disclosure = Some(Disclosure {
                    link,
                    hint,
                    at,
                    generation: self.disclosures,
                    layer: None,
                    drawn: Drawn::default(),
                    pressed: false,
                    dismissed: false,
                });
            }
            let opening = self.disclosure.as_ref().map(|shown| shown.generation);
            let mark = Mark::take(cx);
            let view = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                if let Some(old) = old {
                    layers::close(old, window, cx);
                }
                if let Some(generation) = opening {
                    let _ = view.update(cx, |view, cx| {
                        view.links.open_disclosure(generation, &mark, window, cx)
                    });
                }
            });
        }
        self.anchor_element(window, cx)
    }

    /// The zero-width element the current display is anchored to, by the pointer where it opened.
    fn anchor_element(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let shown = self.disclosure.as_ref()?;
        let origin = self.origin.get()?;
        let anchor = Anchor::for_element(
            gpui::ElementId::Name(
                format!("direct-agent-link-disclosure-{}", shown.generation).into(),
            ),
            window,
            cx,
        );
        self.disclosure_anchor = Some(anchor.clone());
        Some(
            div()
                .absolute()
                .left(shown.at.x - origin.x + px(DISCLOSURE_OFFSET_X))
                .top(shown.at.y - origin.y - px(DISCLOSURE_ABOVE))
                .w(px(0.))
                .h(px(DISCLOSURE_ABOVE + DISCLOSURE_BELOW))
                .child(anchor.track())
                .into_any_element(),
        )
    }

    /// Open display `generation` if it is still the pending one; one that cannot open (a dialog or menu holds the
    /// keyboard, or its anchor is gone) is dropped so the next frame asks again, as a terminal's is.
    fn open_disclosure(
        &mut self,
        generation: u64,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        let pending = self
            .disclosure
            .as_ref()
            .is_some_and(|shown| shown.generation == generation && shown.layer.is_none());
        if !pending {
            return;
        }
        match self.open_layer(mark, window, cx) {
            Some(layer) => {
                if let Some(shown) = &mut self.disclosure {
                    shown.layer = Some(layer);
                }
            }
            None => self.disclosure = None,
        }
    }

    /// The pending display's layer, opened now: the terminal's file disclosure view for a path, or its destination
    /// display with the host-and-port line for a remote loopback address, on a popover that takes no focus. `None`
    /// while a dialog or menu holds the keyboard.
    fn open_layer(
        &self,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) -> Option<LayerId> {
        if layers::focus_layer_open(window, cx) {
            return None;
        }
        let shown = self.disclosure.as_ref()?;
        let anchor = self.disclosure_anchor.clone()?;
        let drawn = shown.drawn.clone();
        let content: AnyView = match &shown.link {
            LinkTarget::File(link) => {
                let stat = self.files.read(cx).disclosure_stat(link)?.clone();
                let platform = self.platform;
                cx.new(|_| FileDisclosureView {
                    stat,
                    platform,
                    drawn,
                })
                .into()
            }
            LinkTarget::Web(url) => {
                let text = LinkDisclosure::printed(url)?;
                let hint = shown.hint.clone();
                cx.new(|_| DisclosureView::new(&text, hint, drawn)).into()
            }
        };
        layers::open_popover(
            Popover::floating(content, cx.focus_handle(), anchor),
            mark,
            window,
            cx,
        )
    }

    /// A canvas recording the transcript area's top left, for the anchor ([`TranscriptLinks::anchor_element`]).
    pub(super) fn origin_recorder(&self) -> impl IntoElement + use<> {
        let origin = self.origin.clone();
        gpui::canvas(
            move |bounds, _, _| origin.set(Some(bounds.origin)),
            |_, (), _, _| (),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// The line over the top of the transcript: a refused click's explanation, or else the file links' status line
    /// (`FileLinks::status_line`), as a terminal shows them.
    pub(super) fn message(&self, cx: &App) -> Option<AnyElement> {
        match &self.refusal {
            Some(text) => Some(disclosure::message_line(
                REFUSAL_ID,
                text.clone(),
                text.clone(),
                cx,
            )),
            None => self.files.read(cx).status_line(cx),
        }
    }

    // ---- The pointer ------------------------------------------------------------------------------------------------

    /// The link of row `row` under `position`, with what it does, from the row's last draw.
    fn link_at(&self, row: usize, position: Point<Pixels>) -> Option<(usize, LinkTarget)> {
        let links = self.rows.get(row)?;
        let link = links.probe.link_at(position)?;
        Some((link, links.targets.get(link)?.clone()))
    }

    /// Whether a click at `position` on row `row` lands on a link, which a drawer's head leaves to the link.
    pub(super) fn on_link(&self, row: usize, position: Point<Pixels>) -> bool {
        self.link_at(row, position).is_some()
    }

    /// The pointer moved over row `row`: follow the link under it, if any.
    pub(super) fn moved_over_row(
        &mut self,
        row: usize,
        position: Point<Pixels>,
        cx: &mut Context<DirectAgentView>,
    ) {
        let hover = self.link_at(row, position).map(|(link, target)| Hover {
            row,
            link,
            target,
            at: position,
        });
        self.hover_to(hover, cx);
    }

    /// The pointer moved anywhere over the transcript: a hover the pointer has left (onto a local row, the
    /// experimental notice, or past the end of a line) ends. Whatever row it is over then may start one of its own
    /// ([`TranscriptLinks::moved_over_row`]), in either order.
    pub(super) fn moved(&mut self, position: Point<Pixels>, cx: &mut Context<DirectAgentView>) {
        self.pointer = Some(position);
        let still = self.hover.as_ref().is_some_and(|hover| {
            self.link_at(hover.row, position)
                .is_some_and(|(link, target)| link == hover.link && target == hover.target)
        });
        if !still {
            self.hover_to(None, cx);
        }
    }

    /// The pointer left the transcript. A file display drawn over the pointer takes the hover from the transcript
    /// without the pointer moving; that keeps the hover (and the display) rather than closing the display, uncovering
    /// the pointer and opening it again without end. A click then lands on the display, never on the link under it.
    pub(super) fn left(&mut self, window: &Window, cx: &mut Context<DirectAgentView>) {
        let pointer = window.mouse_position();
        let covered = self.hover.is_some()
            && self.pointer == Some(pointer)
            && self
                .disclosure
                .as_ref()
                .and_then(|shown| shown.drawn.get())
                .is_some_and(|panel| panel.bounds.contains(&pointer));
        if !covered {
            self.hover_to(None, cx);
        }
    }

    /// Make `hover` the hover, keeping the old one (and where it started) when it is the same link. Reaching another
    /// link, or none, ends a refusal's hold.
    fn hover_to(&mut self, hover: Option<Hover>, cx: &mut Context<DirectAgentView>) {
        let same = match (&self.hover, &hover) {
            (Some(old), Some(new)) => old.same_link(new),
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        if self.refused.is_some()
            && self.refused != hover.as_ref().map(|hover| (hover.row, hover.link))
        {
            self.refused = None;
        }
        self.hover = hover;
        cx.notify();
    }

    /// Before anything handles a press in the transcript (the layer manager closes the display on a press outside
    /// it), record whether the display of the link under it was fully visible, and clear what a press clears: a
    /// refused click's explanation and a failed transfer's status line.
    pub(super) fn capture_press(
        &mut self,
        button: MouseButton,
        position: Point<Pixels>,
        window: &Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        self.press_visibility = (button == MouseButton::Left)
            .then_some(self.hover.as_ref())
            .flatten()
            .filter(|hover| {
                self.link_at(hover.row, position)
                    .is_some_and(|(link, _)| link == hover.link)
            })
            .map(|hover| self.click_visibility(&hover.target, window, cx));
        if self.refusal.take().is_some() {
            cx.notify();
        }
        self.files.update(cx, |files, cx| files.pressed(cx));
        if let Some(shown) = &mut self.disclosure {
            shown.pressed = true;
        }
    }

    /// A panel for the right address can still name the wrong host if the tunnel read beat the next paint.
    /// Only a matching, open, uncovered panel can vouch for a file or remote loopback click.
    fn click_visibility(
        &self,
        target: &LinkTarget,
        window: &Window,
        cx: &App,
    ) -> Result<(), Hidden> {
        let hint = self.destination(target, cx).hint();
        let shown = self
            .disclosure
            .as_ref()
            .filter(|shown| shown.link == *target);
        if matches!(target, LinkTarget::Web(_)) && hint.is_none() && shown.is_none() {
            return Ok(());
        }
        let shown = shown
            .filter(|shown| {
                shown.hint == hint
                    && shown
                        .layer
                        .is_some_and(|layer| layers::is_open(layer, window, cx))
            })
            .ok_or(Hidden::NotVisible)?;
        disclosure::visibility(&shown.drawn, window)
    }

    /// A primary press on row `row`: remember the link under it, if any, for its release.
    pub(super) fn pressed(&mut self, row: usize, position: Point<Pixels>, cx: &App) {
        let visibility = self.press_visibility.take();
        let Some((link, target)) = self.link_at(row, position) else {
            self.press = None;
            return;
        };
        let destination = self.destination(&target, cx);
        // Ordinary printed addresses can open without a preceding hover. Every required panel must have
        // passed the capture-phase check before this press closed it.
        let visibility = visibility.unwrap_or(match &target {
            LinkTarget::Web(_) if destination == tunnels::Destination::Direct => Ok(()),
            _ => Err(Hidden::NotVisible),
        });
        self.press = Some(Press {
            destination,
            visibility,
            disclosure: match &target {
                LinkTarget::File(file) => self
                    .disclosure
                    .as_ref()
                    .filter(|shown| {
                        shown.link == target
                            && shown.drawn.get().is_some()
                            && self.file_ready(file, cx)
                    })
                    .map(|shown| shown.generation),
                LinkTarget::Web(_) => None,
            },
            row,
            link,
            target,
            at: position,
        });
    }

    /// The pointer moved, anywhere in the window, during a press on a link: once it is farther than
    /// [`CLICK_JITTER`] from the press, the press is a drag and opens nothing at its release (R-Y6G4A), as a
    /// terminal's is. The rows hear only moves over themselves, so a drag off every row and back to the press point
    /// would otherwise end as a click.
    pub(super) fn press_moved(&mut self, position: Point<Pixels>) {
        let Some(press) = &self.press else {
            return;
        };
        let moved = position - press.at;
        if f32::from(moved.x).hypot(f32::from(moved.y)) > CLICK_JITTER {
            self.press = None;
        }
    }

    /// Follow a press anywhere in the window, even after a drag leaves the transcript's hitbox.
    /// Register on every frame since the whole gesture can arrive before the next paint.
    pub(super) fn press_follower(view: WeakEntity<DirectAgentView>) -> impl IntoElement {
        gpui::canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                // On macOS GPUI maps Control-left to right separately on down and up. Changing Control
                // mid-click can give us Left/Right followed by Right/Left. Neither the disclosure nor
                // the selection drag from the first press belongs to the second release. Capture runs
                // before the row starts a new gesture in the bubble phase.
                let down = view.clone();
                window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = down.update(cx, DirectAgentView::cancel_gesture);
                    }
                });
                let up = view.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && event.button != MouseButton::Left {
                        let _ = up.update(cx, DirectAgentView::cancel_gesture);
                    }
                });
                let view = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let _ = view.update(cx, |view, _| view.links.press_moved(event.position));
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    /// Whether a press on a link is pending, for tests.
    #[cfg(test)]
    pub(super) fn pressing(&self) -> bool {
        self.press.is_some()
    }

    /// Cancel any pending click. Return whether there was one, since dropping it can let a display
    /// closed by the press come back on the next draw. Leave `press_visibility` alone. Capture may
    /// already have recorded the display for the new press that interrupted this one.
    pub(super) fn dropped(&mut self) -> bool {
        self.press.take().is_some()
    }

    /// The primary button came up over row `row`. A release on the pressed link, near the press, is a click: a web
    /// address opens as printed, except that the tunnel gesture on a remote loopback address offered a tunnel opens it
    /// through one (either only once its display was in full view at the press), and a path goes to the file links'
    /// judgement ([`FileLinks::clicked`]); either refusal shows over the transcript.
    pub(super) fn released(
        &mut self,
        row: usize,
        position: Point<Pixels>,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        let Some(press) = self.press.take() else {
            return;
        };
        let moved = position - press.at;
        if f32::from(moved.x).hypot(f32::from(moved.y)) > CLICK_JITTER {
            return;
        }
        let still = self.link_at(row, position);
        if press.row != row || still != Some((press.link, press.target.clone())) {
            return;
        }
        let current = self.destination(&press.target, cx);
        match press.target {
            LinkTarget::Web(url) => {
                if let Err(reason) = press.destination.check(current, press.visibility) {
                    self.refusal = Some(reason.into());
                    self.refused = Some((press.row, press.link));
                    cx.notify();
                    return;
                }
                // Give the helm the same printed bytes that qualified for the tunnel offer (R-EAST9).
                if matches!(press.destination, tunnels::Destination::Remote(_))
                    && tunnels::is_open_gesture(modifiers, self.platform)
                {
                    let mark = Mark::take(cx);
                    self.tunnels
                        .update(cx, |tunnels, cx| tunnels.open(url, &mark, window, cx));
                    return;
                }
                // Every other click opens the parsed serialization, also shown in full when there's an offer.
                // This always parses because `linked` keeps only text the same strict check accepted.
                if let Some(target) = web_target(&url, true) {
                    cx.open_url(target.as_str());
                }
            }
            LinkTarget::File(link) => {
                let Some(shown) = self
                    .disclosure
                    .as_ref()
                    .filter(|shown| Some(shown.generation) == press.disclosure)
                else {
                    return;
                };
                let released = disclosure::visibility(&shown.drawn, window);
                let refusal = self.files.update(cx, |files, cx| {
                    files.clicked(&link, press.visibility, released, modifiers, cx)
                });
                if let Some(refusal) = refusal {
                    self.refusal = Some(refusal.into());
                    self.refused = Some((press.row, press.link));
                    cx.notify();
                }
            }
        }
    }

    /// Where to point at link `link` of row `row`, for tests.
    #[cfg(test)]
    pub(super) fn link_point(&self, row: usize, link: usize) -> Option<Point<Pixels>> {
        self.rows.get(row)?.probe.link_point(link)
    }

    /// The visibility check a press on the hovered link would get. An oversized display can take the
    /// pointer itself, in which case no press reaches the link to report the refusal.
    #[cfg(test)]
    pub(super) fn hover_visibility(&self, window: &Window, cx: &App) -> Result<(), Hidden> {
        let hover = self.hover.as_ref().expect("the pointer is over a link");
        self.click_visibility(&hover.target, window, cx)
    }

    /// Move the recorded panel below the window, leaving the link exposed so a test can press it and
    /// check the refusal. A real oversized display can cover the link itself. Panics if no display was drawn.
    #[cfg(test)]
    pub(super) fn push_display_off_screen(&self) {
        let drawn = &self.disclosure.as_ref().expect("a display is open").drawn;
        let mut panel = drawn.get().expect("the display was drawn");
        panel.bounds.origin.y = px(100_000.);
        drawn.set(Some(panel));
    }
}
