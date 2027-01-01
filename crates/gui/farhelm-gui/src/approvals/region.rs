//! The approval region: where waiting agent requests show, one expanded card at the top of the main area with the
//! others as headers below it, over every dialog but the raised tunnel warning (rung 5 of the layer manager's z-order
//! ladder, `layers.rs`'s module docs).
//!
//! CONTRACT/agent-cli-approvals.md: the oldest waiting request opens first as one expanded card, centered at the top
//! of the main area below the session's tabs, at most 660 pixels wide; the other waiting requests are listed below it
//! as headers that open their card; the card's header and answer bar stay visible within the region's cap; cards stay
//! usable over open dialogs. Arriving requests take no focus (R-GF2M4). The region supplies the open card's Copy ID
//! to the focus coordinator, which owns the move between cards (R-613A0) and the return when a card goes away or
//! the user presses Escape (R-EN4P4, R-P1QYF).
//!
//! Ported from the old app's `ApprovalCards` region (`approvals.rs`) and `approval-layout.js`, with the
//! `.approval-cards`, `.approval-waiting*` and `.approval-late` rules of `app.css` at the reference commit.
//!
//! The region is the layer manager's approval slot ([`layers::install_approval_region`]), installed once per window at
//! window start ([`install`]) and never shown or hidden: it draws from the store on every frame, and nothing with a
//! size or a listener while no request waits and no late-answer notice shows. Its own state is only what the user did
//! there: which request they chose to read, what belongs to the card that is open ([`OpenCard`]), the answer bar's
//! pause ([`Arming`]), which it starts again whenever what it shows changes or the bar is drawn somewhere else
//! ([`BarWatch`]), why the card's last action opened nothing, and which Add host dialog a card opened last
//! ([`OpenedAddHost`]).
//!
//! Placement follows the old layout script, from two elements other views draw ([`Anchors`]): the main pane, and the
//! open session's terminal area, below its tabs and top lines. The region is as wide as the card and centered in the
//! pane; it starts 12 pixels below the terminal area's top (the pane's top with no session open) and takes at most
//! three quarters of the pane and the space left below it ([`place`]). Inside that cap the card's body gives way first,
//! its boxes shrinking toward two lines and then its fact list scrolling, so the header, From line and footer (overflow
//! cue, Stop tab summary and answer bar) stay. If even those, with the late notice and the waiting list, do not fit,
//! the region takes the whole window, and below that it scrolls as a whole. What those fixed
//! parts need depends on wrapping, so it is measured as they are drawn ([`Pinned`]), and a change draws the region once
//! more.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use farhelm_proto::approvals::{ApprovalAction, ApprovalAnswer, PendingApproval, StopFacts};
use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, FocusHandle, FontWeight, Global,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, prelude::FluentBuilder as _,
    px,
};

use super::answers::{self, Arming, LifecycleReading};
use super::card::{self, CardMeasure, CardState, MAX_WIDTH};
use super::host_add::AgentRequest;
use super::model::{self, Card, TunnelOffer};
use super::tunnel;
use crate::components::{Button, HoverHelp, Role, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText, Line};
use crate::hosts::add::{ANOTHER_REQUEST_OPEN, NotOpened};
use crate::layers::{self, Anchor};
use crate::notices::{self, Notice};
use crate::operations::OpKey;
use crate::prompt::ActionFrame;
use crate::theme::{self, metrics};
use crate::{local_state, session};

// ---- Geometry --------------------------------------------------------------------------------------------------------

/// The space kept between the region and the pane's sides, the terminal area's top and the pane's bottom (the old
/// script's 12, and its 24 for both sides).
const MARGIN: f32 = 12.;

/// The share of the pane's height the region may take (the old script's `0.75`).
const CAP_SHARE: f32 = 0.75;

/// The gap between the region's occupants (`.approval-cards`' `gap: 8px`).
const GAP: f32 = 8.;

/// About three one-line headers. Wrapped headers scroll within the same budget (R-ZGZWJ).
const WAITING_MAX: f32 = 108.;

/// The gap between waiting headers (`.approval-waiting-list`'s `gap: 6px`).
const WAITING_GAP: f32 = 6.;

/// The anchors the region is placed from: the main pane and the open session's terminal area. The views that draw
/// those elements hand their anchors over ([`set_pane`], [`track_terminal_area`]) every frame, so the region reads this
/// frame's bounds as it lays itself out, after them.
///
/// NOTE: One set for the app, as there is one main window (multi-window support is a watch-list item); the session
/// pane documents the same assumption.
#[derive(Default)]
pub struct Anchors {
    pane: Option<Anchor>,
    terminal_area: Option<Anchor>,
}

impl Global for Anchors {}

/// The main pane's anchor, which the main view draws and hands over each frame it draws the pane, so the region knows
/// the pane.
pub fn set_pane(anchor: Anchor, cx: &mut App) {
    cx.default_global::<Anchors>().pane = Some(anchor);
}

/// The tracker the session pane draws inside the open session's terminal area (which must be `relative()`), so the
/// region starts below the session's tabs and top lines, as the old script measured `.terminal-panes`' top.
pub fn track_terminal_area(window: &mut Window, cx: &mut App) -> AnyElement {
    let anchor = Anchor::for_element("approval-region-terminal-area", window, cx);
    let tracker = anchor.track().into_any_element();
    cx.default_global::<Anchors>().terminal_area = Some(anchor);
    tracker
}

/// Where the region goes this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The region's left edge, in window coordinates.
    pub left: Pixels,
    /// The region's width, which is the card's.
    pub width: Pixels,
    /// The region's top, in window coordinates.
    pub top: Pixels,
    /// The most height the region may take.
    pub cap: Pixels,
    /// Even the whole window is shorter than the fixed parts: the region scrolls as a whole.
    pub scrolls: bool,
}

/// The old layout script's placement, for a pane at `pane`, a terminal area whose top is `area_top` (`None` with no
/// session open), a window `viewport` pixels high, and fixed parts needing `pinned` pixels.
pub fn place(
    pane: Bounds<Pixels>,
    area_top: Option<Pixels>,
    viewport: Pixels,
    pinned: Pixels,
) -> Place {
    let width = MAX_WIDTH.min((pane.size.width - px(2. * MARGIN)).max(px(0.)));
    let left = pane.origin.x + (pane.size.width - width) / 2.;
    let top = area_top.unwrap_or(pane.origin.y) + px(MARGIN);
    let cap = (pane.size.height * CAP_SHARE)
        .min(pane.origin.y + pane.size.height - top - px(MARGIN))
        .max(px(0.));
    // Whole pixels, as the old script rounded its minimum up: a fraction must not clip the last answer row.
    let pinned = pinned.ceil();
    if cap >= pinned {
        return Place {
            left,
            width,
            top,
            cap,
            scrolls: false,
        };
    }
    Place {
        left,
        width,
        top: px(0.),
        cap: viewport,
        scrolls: viewport < pinned,
    }
}

/// The heights the region's fixed parts took as they were last drawn: the late notice, the waiting list, and the
/// card's own fixed parts ([`CardMeasure`]). Everything the region holds but the card's body, which gives way first.
#[derive(Clone, Default)]
struct Pinned {
    notice: Rc<Cell<Pixels>>,
    list: Rc<Cell<Pixels>>,
    card: CardMeasure,
}

impl Pinned {
    /// What the fixed parts need together, with the gaps between the occupants drawn now.
    fn total(&self, occupants: usize) -> Pixels {
        self.notice.get()
            + self.list.get()
            + self.card.pinned()
            + px(GAP) * occupants.saturating_sub(1) as f32
    }
}

/// A tracker that records its element's height in `cell` as it is drawn, and draws the window again when the height
/// changed, so the region's placement catches up with what wrapping made of its fixed parts. The element must be
/// `relative()`.
///
/// The redraw is deferred to after this frame: the tracker runs while the frame is prepared, where a refresh is
/// dropped. It settles in one more frame, since the region's width does not depend on the measurements and the fixed
/// parts' heights do not depend on the cap.
pub(super) fn height_tracker(cell: Rc<Cell<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            if cell.replace(bounds.size.height) != bounds.size.height {
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Where an answer bar was drawn, and for which request.
struct BarPlace {
    /// The request.
    id: String,
    /// The bar in the window, less the region's scroll offset while the region scrolls as a whole.
    bounds: Bounds<Pixels>,
    /// How far the region can scroll while it scrolls as a whole, `None` while it doesn't. When this shrinks (a taller
    /// window, say), GPUI moves an offset past the new end back to it. That moves the buttons without changing `bounds`,
    /// so a changed range counts as a move of its own. It may cost a pause when nothing moved, which only delays an
    /// answer.
    scroll_range: Option<Pixels>,
}

impl BarPlace {
    /// Whether the bar has not moved from `self` to `now`, other than by the user's scrolling.
    fn same_as(&self, now: &Self) -> bool {
        let same_range = match (self.scroll_range, now.scroll_range) {
            (Some(was), Some(is)) => (was - is).abs() <= SAME_PLACE,
            (None, None) => true,
            _ => false,
        };
        self.id == now.id && same_range && same_bounds(self.bounds, now.bounds)
    }
}

/// What the tracker on a card's answer bar ([`bar_tracker`]) needs to start the pause again when the bar moves.
///
/// It compares where the bar is drawn instead of listing what can move it (a line above the terminal, a refusal on the
/// card, a heading that wraps, a resized window), because a list would miss the next one.
#[derive(Clone)]
pub struct BarWatch {
    /// The pause to start again.
    arming: Entity<Arming>,
    /// The bar's last place that counted as a move, or its first. The region keeps it across frames, and also while it
    /// draws nothing, so that a card coming back elsewhere counts as moved.
    last: Rc<RefCell<Option<BarPlace>>>,
    /// The region's scroll state while the region scrolls as a whole. Its offset is taken out of the bar's place: a user
    /// who scrolls to an answer moved the buttons themself and must not have to wait for them. Its range tells their
    /// scrolling from a change GPUI makes ([`BarPlace::scroll_range`]).
    region_scroll: Option<gpui::ScrollHandle>,
}

/// How far an edge of the bar, or the region's scroll range, may be from where it was and still count as the same, for
/// what floating point loses when the scroll offset is taken out; no one sees half a pixel. Since [`BarWatch::last`]
/// keeps the place the last move ended at, many smaller steps still add up to a move.
const SAME_PLACE: Pixels = px(0.5);

/// A tracker that starts the answers' pause again when the answer bar of the request `id` is drawn at another place or
/// size than before (R-4VRJV). The first drawing of a request's bar only records it: the change that opened the card
/// has started a pause already. Track only the buttons in their `relative()` bar. The overflow cue keeps its height,
/// but the Stop tab summary can wrap. What matters for the pause is whether that moved a button.
///
/// The pause starts after this frame, for the reason [`height_tracker`] gives. No press can come in between.
pub(super) fn bar_tracker(watch: BarWatch, id: String) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            // GPUI rounds the offset to a whole device pixel before it places anything by it. Taking out the exact one
            // instead would make a bar that stood still seem to move, by up to a pixel, as the user scrolls.
            let scrolled = watch
                .region_scroll
                .as_ref()
                .map_or_else(gpui::Point::default, |scroll| {
                    window.pixel_snap_point(scroll.offset())
                });
            let place = BarPlace {
                id: id.clone(),
                bounds: Bounds::new(bounds.origin - scrolled, bounds.size),
                // Of this frame already: GPUI sets it before it lays out what the region holds.
                scroll_range: watch
                    .region_scroll
                    .as_ref()
                    .map(|scroll| scroll.max_offset().y),
            };
            let mut last = watch.last.borrow_mut();
            if last.as_ref().is_some_and(|was| was.same_as(&place)) {
                return;
            }
            let moved = last.replace(place).is_some_and(|was| was.id == id);
            if moved {
                let arming = watch.arming.clone();
                window.defer(cx, move |_, cx| {
                    arming.update(cx, |arming, cx| arming.moved(&id, cx));
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Whether every edge of `a` is within [`SAME_PLACE`] of `b`'s.
fn same_bounds(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    [
        a.left() - b.left(),
        a.top() - b.top(),
        a.right() - b.right(),
        a.bottom() - b.bottom(),
    ]
    .into_iter()
    .all(|by| by.abs() <= SAME_PLACE)
}

// ---- The region ------------------------------------------------------------------------------------------------------

/// Install the approval region in `window`, once, at window start: the main view does, as it attaches the layer stack.
pub fn install(window: &mut Window, cx: &mut App) {
    install_offering(tunnel::offer(crate::actions::THIS_PLATFORM), window, cx);
}

/// [`install`] with the platform's tunnel offer given, so that a test can press Tunnel and open on Linux too.
pub(super) fn install_offering(tunnel: TunnelOffer, window: &mut Window, cx: &mut App) {
    let region = cx.new(|cx| Region::new(tunnel, cx));
    layers::install_approval_region(region.into(), window, cx);
}

/// Why a press on a card came to nothing, in the app's words, for the card's refusal line.
struct Refused {
    /// The request whose card was pressed.
    id: String,
    /// The words, drawn on the card's refusal line like the helm's.
    words: HostText,
    /// How long the words stay true. Once they are not, the entry is dropped ([`Region::drop_settled_refusal`]).
    holds: Holds,
}

/// How long a card's own refusal line stays true without another press.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holds {
    /// Until the next press on a card, which answers afresh.
    UntilPressed,
    /// While a tunnel warning is open: the words say that another tunnel action is in progress.
    WhileWarningOpen,
    /// While a focus-taking layer blocks Add host. A popover that never takes focus doesn't block it.
    WhileFocusLayerOpen,
    /// Until the last host change ends, whether it succeeds or fails.
    WhileHostChangeInFlight,
    /// While the open Add host dialog answers another waiting request ([`Region::dialog_answers_a_waiting_request`]).
    /// The words send the user to that dialog, and would send them to a finished request once they did as told.
    WhileOtherRequestOpen,
}

/// The Add host dialog a card opened last, so that a later press on a card can tell whose request the open dialog is
/// ([`Region::add_host_not_opened`]). Kept after the dialog closed: its layer then no longer counts as open, and layer
/// ids are never reused, so nothing has to clear it.
struct OpenedAddHost {
    /// The request the dialog answers.
    id: String,
    layer: layers::LayerId,
}

/// What belongs to the card that is open and to no other. Opening another request's card starts all of it afresh, so
/// it is kept together and replaced as a whole ([`Region::opened`]).
struct OpenCard {
    /// The request the card is for.
    id: String,
    /// A key can arrive after the answers rearm but before that frame reaches the screen.
    /// Keep the offer (pause revision and availability) with the request the buttons answer.
    answers: ActionFrame<PendingApproval, (u64, bool)>,
    /// The body's scroll state: a different card starts at its top, or at its refusal if its last answer was refused.
    body_scroll: gpui::ScrollHandle,
    /// One Copy ID handle per card. Sharing one would pass focus to the next card even after a mouse answer (R-613A0).
    copy_id: FocusHandle,
    /// Focus has just moved to Copy ID, which no frame had drawn yet, so it still has to be brought into view.
    reveal_copy_id: bool,
    /// The refusal the card shows was scrolled to already ([`Region::card`]).
    refusal_revealed: bool,
    /// Reveal newly at-risk text once. The user can then scroll back to the launch details.
    draft_warning_shown: bool,
}

impl OpenCard {
    fn new(id: &str, cx: &App) -> Self {
        OpenCard {
            id: id.to_owned(),
            answers: ActionFrame::default(),
            body_scroll: gpui::ScrollHandle::new(),
            copy_id: cx.focus_handle().tab_stop(true),
            reveal_copy_id: false,
            refusal_revealed: false,
            draft_warning_shown: false,
        }
    }
}

/// The region's view: what the user did there; everything else is read from the store as it draws.
pub struct Region {
    /// The request the user chose to read, kept by id while it waits ([`model::selected`]).
    chosen: Option<String>,
    /// The answer bar's pause, shared with the Add host dialog an agent's host add opens.
    arming: Entity<Arming>,
    /// Whether link cards offer Tunnel and open here.
    tunnel: TunnelOffer,
    /// Why the card's last action came to nothing (Add host: another dialog is open, or another host change is in
    /// progress; Tunnel and open: a tunnel warning is already up), shown on that request's card until the next press,
    /// or only as long as the words stay true ([`Holds`]).
    refused: Option<Refused>,
    /// The Add host dialog a card opened last, `None` before the first.
    add_host: Option<OpenedAddHost>,
    /// What a dialog opened from a card names as where focus returns when nothing held focus at the press; a click on
    /// the card's button doesn't focus it (R-EN4P4). Never drawn, so closing falls back to what held focus when the
    /// dialog opened, or to the focus coordinator's recovery.
    home: FocusHandle,
    /// The waiting list's scroll state, so Tab onto a header below its fold scrolls it into view.
    list_scroll: gpui::ScrollHandle,
    /// The whole region's scroll state in a window too short even for the fixed parts, where the region scrolls as a
    /// whole and Tab onto an answer below the fold scrolls it into view.
    region_scroll: gpui::ScrollHandle,
    /// What the fixed parts took as they were last drawn.
    pinned: Pinned,
    /// Where the expanded card's answer bar was last drawn ([`BarWatch::last`]).
    bar: Rc<RefCell<Option<BarPlace>>>,
    /// The region's scroll offset survives a card switch. Remember what the user saw on each Stop card
    /// until it leaves the queue, so returning to changed terms reveals them even at that old offset.
    /// These readings govern scrolling only. The card and the answer always use the live request.
    last_stop_tabs: HashMap<String, (Option<u32>, bool)>,
    /// What belongs to the expanded card, cleared when the region draws none ([`Self::opened`]).
    open: Option<OpenCard>,
    /// Restarts the pause whenever what the region shows changes, and redraws.
    _store: session::ObservingCurrent,
    /// Redraws when the late-answer notice comes or goes, and when the pause ends.
    _observed: Vec<gpui::Subscription>,
}

impl Region {
    fn new(tunnel: TunnelOffer, cx: &mut Context<Self>) -> Self {
        let arming = cx.new(|_| Arming::default());
        let mut observed = vec![cx.observe(&arming, |_, _, cx| cx.notify())];
        observed.push(
            cx.observe_global::<crate::drafts::PromptDrafts>(|region, cx| {
                region.arming.update(cx, Arming::observe_drafts);
            }),
        );
        if let Some(notices) = notices::entity(cx) {
            observed.push(cx.observe(&notices, |_, _, cx| cx.notify()));
        }
        let store = session::observe_current(cx, |region: &mut Self, cx| region.observe(cx));
        Region {
            chosen: None,
            arming,
            tunnel,
            refused: None,
            add_host: None,
            home: cx.focus_handle(),
            list_scroll: gpui::ScrollHandle::new(),
            region_scroll: gpui::ScrollHandle::new(),
            pinned: Pinned::default(),
            bar: Rc::default(),
            last_stop_tabs: HashMap::new(),
            open: None,
            _store: store,
            _observed: observed,
        }
    }

    /// The waiting requests, oldest first, as the helm pushed them.
    fn waiting(cx: &App) -> Vec<PendingApproval> {
        session::current_store(cx)
            .map(|store| {
                store
                    .read(cx)
                    .collections()
                    .ordered::<PendingApproval>()
                    .into_iter()
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Host and agent registry updates can change a displayed name without changing the request (R-4VRJV).
    fn observe(&mut self, cx: &mut Context<Self>) {
        let waiting = Self::waiting(cx);
        self.last_stop_tabs.retain(|id, _| super::waiting(id, cx));
        if self
            .chosen
            .as_ref()
            .is_some_and(|chosen| !waiting.iter().any(|approval| approval.id == *chosen))
        {
            self.chosen = None;
        }
        if self
            .refused
            .as_ref()
            .is_some_and(|refused| !waiting.iter().any(|approval| approval.id == refused.id))
        {
            self.refused = None;
        }
        let selected = model::selected(&waiting, self.chosen.as_deref());
        let expanded = selected.map(|approval| approval.id.clone());
        let lifecycle = selected.and_then(|approval| match &approval.action {
            ApprovalAction::Replace { target, .. } => Some(LifecycleReading::Replace {
                key: target.id.clone(),
                warned: crate::drafts::replacement_loss(&target.id, cx),
            }),
            _ => stop_reading(approval).cloned().map(LifecycleReading::Stop),
        });
        let custom_agent_name = selected.and_then(|approval| {
            let store = session::current_store(cx)?;
            model::custom_agent_name(&approval.action, store.read(cx).collections())
        });
        let requesting_host = selected.and_then(|approval| {
            let store = session::current_store(cx)?;
            // The element ID participates in sentence equality. Keep it stable across store pushes.
            Some(model::requesting_host(
                SharedString::from(format!("approval-{}-origin", approval.id)),
                approval.host_id,
                &approval.host_name,
                store.read(cx).collections(),
            ))
        });
        let ids = waiting.into_iter().map(|approval| approval.id).collect();
        self.arming.update(cx, |arming, cx| {
            arming.observe_card(
                ids,
                expanded,
                lifecycle,
                custom_agent_name,
                requesting_host,
                cx,
            )
        });
        cx.notify();
    }

    /// Open the chosen request and pause the answers as for any change of the expanded request.
    ///
    /// The header goes away when chosen. Ordinary recovery can't tell a click on an already focused header
    /// (R-613A0) from a click elsewhere that made the focused control disappear. Check focus at the press,
    /// which itself leaves focus alone (R-EN4P4).
    fn choose(
        &mut self,
        id: String,
        header_focused: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.chosen = Some(id.clone());
        self.refused = None;
        self.observe(cx);
        // `observe` forgets the choice again when the request has just ended. No card of its own opens then.
        if !header_focused || self.chosen.as_ref() != Some(&id) {
            return;
        }
        // Opened here and not only when the card is drawn: until then this would be the previous card's Copy ID.
        let open = self.opened(&id, cx);
        focus::focus_chosen_approval(&open.copy_id, window, cx);
        open.reveal_copy_id = open.copy_id.is_focused(window);
    }

    /// Drop a refusal line once its cause goes away ([`Holds`]). "Another tunnel action is already in
    /// progress" goes away with the tunnel warning: left up, it would be false after Cancel, and after Allow it would
    /// hide why the helm refused the answer. The line about another request's dialog goes once that
    /// request no longer waits or its dialog closed.
    ///
    /// Leaving the entry undrawn would bring it back on the next dialog or host change. Reading the operation
    /// store here during drawing lets GPUI redraw the region even when a failed probe sends no store update.
    fn drop_settled_refusal(&mut self, window: &Window, cx: &App) {
        let settled = match self.refused.as_ref().map(|refused| refused.holds) {
            None | Some(Holds::UntilPressed) => false,
            Some(Holds::WhileWarningOpen) => !layers::above_approval_region_open(window, cx),
            Some(Holds::WhileFocusLayerOpen) => !layers::focus_layer_open(window, cx),
            Some(Holds::WhileHostChangeInFlight) => !crate::hosts::host_change_in_flight(cx),
            Some(Holds::WhileOtherRequestOpen) => {
                !self.dialog_answers_a_waiting_request(window, cx)
            }
        };
        if settled {
            self.refused = None;
        }
    }

    /// Whether a card's Add host dialog is open whose request still waits, so that closing the dialog denies the
    /// request (R-DJJX6). A dialog whose Allow was accepted can outlive its request, and closing it denies nothing.
    fn dialog_answers_a_waiting_request(&self, window: &Window, cx: &App) -> bool {
        self.add_host.as_ref().is_some_and(|opened| {
            layers::is_open(opened.layer, window, cx) && super::waiting(&opened.id, cx)
        })
    }

    /// The expanded card for `approval`, one of `waiting` requests, in a region at `place`.
    fn card(
        &mut self,
        approval: &PendingApproval,
        waiting: usize,
        place: Place,
        occupants: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(store) = session::current_store(cx) else {
            return div().into_any_element();
        };
        let mut model = Card::of(approval, self.tunnel, store.read(cx).collections());
        let warned = self.arming.read(cx).warns_about_draft();
        if warned {
            model.facts.insert(
                0,
                model::Fact::Words("unsent text", crate::drafts::DRAFT_LOSS_WARNING),
            );
        }
        let key = OpKey::approval(&approval.id);
        let operations = session::current_operations(cx);
        let answering = operations
            .as_ref()
            .is_some_and(|operations| operations.read(cx).in_flight(&key).is_some());
        // The card's own refusal first, then the helm's refusal of the last answer, which stays on the request's key.
        // The card's own is about the last press on it. Two answers go out without such a press. A tunnel warning's Allow
        // closes the warning, and the line about it goes at the same time ([`Self::drop_settled_refusal`]), so a refusal
        // of that answer shows. The Add host dialog answers its request too, and shows a refusal of that itself; the card
        // may still show an older line of its own then.
        let refusal = self
            .refused
            .as_ref()
            .filter(|refused| refused.id == approval.id)
            .map(|refused| refused.words.clone())
            .or_else(|| {
                operations.and_then(|operations| {
                    operations
                        .read(cx)
                        .failure(&key)
                        .map(|failure| failure.message.clone())
                })
            });
        let arming = self.arming.read(cx);
        let busy = answering || !arming.armed();
        let revision = arming.revision();
        // The pause also tracks session status. Only a changed tab reading should disturb scrolling.
        let reading = match &approval.action {
            ApprovalAction::Stop { facts, .. } => {
                let tabs = facts
                    .as_ref()
                    .map_or((None, false), |f| (f.open_tabs, f.stale));
                let last = self
                    .last_stop_tabs
                    .entry(approval.id.clone())
                    .or_insert(tabs);
                (*last != tabs).then_some(tabs)
            }
            _ => None,
        };
        let opened = self.opened(&approval.id, cx);
        let pressed = opened
            .answers
            .capture(approval.clone(), (revision, busy), window);
        let (body_scroll, copy_id) = (opened.body_scroll.clone(), opened.copy_id.clone());
        let reveal_warning = warned && !opened.draft_warning_shown;
        opened.draft_warning_shown = warned;
        // A refusal can appear below the visible part of a long card, where the user would see the buttons come back and
        // no reason. So the first frame that draws it scrolls to it, and only that one: the user may scroll away then. A
        // frame without a refusal ends that, and so does the next press ([`Self::answer`]).
        let refusal_was_revealed =
            std::mem::replace(&mut opened.refusal_revealed, refusal.is_some());
        let reveal_refusal = refusal.is_some() && !refusal_was_revealed;
        if reveal_warning {
            body_scroll.set_offset(Default::default());
            if place.scrolls {
                // The heading alone can fill a tiny window. Line up the first fact with
                // the top of the region once layout has measured the new body.
                let body = body_scroll.clone();
                let scroll = self.region_scroll.clone();
                window.defer(cx, move |window, _| {
                    let mut offset = scroll.offset();
                    offset.y += scroll.bounds().top() - body.bounds().top();
                    scroll.set_offset(offset);
                    window.refresh();
                });
            }
        }
        let stop_summary_bounds = if let Some(tabs) = reading {
            self.reveal_stop_summary(approval.id.clone(), tabs, place, occupants, window, cx)
        } else {
            None
        };
        // In the unpinned layout the outer region alone owns the offset.
        if place.scrolls {
            body_scroll.set_offset(Default::default());
        }
        let state = CardState {
            width: place.width,
            waiting,
            busy,
            refusal,
            reveal_refusal,
            stop_summary_bounds,
            measure: Some(self.pinned.card.clone()),
            bar_watch: Some(BarWatch {
                arming: self.arming.clone(),
                last: self.bar.clone(),
                region_scroll: place.scrolls.then(|| self.region_scroll.clone()),
            }),
            body_scroll: Some(body_scroll),
            region_scroll: place.scrolls.then(|| self.region_scroll.clone()),
            copy_id: Some(copy_id),
        };
        let region = cx.weak_entity();
        let on_answer: card::OnAnswer = Rc::new(move |answer, window, cx| {
            let Some(approval) = pressed.shown_before_press(cx) else {
                return;
            };
            let _ = region.update(cx, |region, cx| {
                // An old handler stays stale even after a newer pause expires. The live state
                // can veto the press, but only its own frame supplies the facts (R-TS3VJ).
                if !busy
                    && revision == region.arming.read(cx).revision()
                    && let Some(current) =
                        region.open.as_ref().and_then(|open| open.answers.current())
                    && current
                        .shown()
                        .is_some_and(|shown| std::ptr::eq(shown, approval))
                {
                    region.answer(approval, answer, window, cx);
                }
            });
        });
        card::card(&model, &state, on_answer, cx)
    }

    /// What belongs to the card of request `id`: kept while that card stays expanded, new for another.
    fn opened(&mut self, id: &str, cx: &App) -> &mut OpenCard {
        if self.open.as_ref().is_some_and(|open| open.id != id) {
            self.open = None;
        }
        self.open.get_or_insert_with(|| OpenCard::new(id, cx))
    }

    /// Bring a changed Stop summary into view once, leaving focus where it was. The strip is nested in the card,
    /// so it needs its own drawn bounds even though the whole region scrolls.
    fn reveal_stop_summary(
        &mut self,
        id: String,
        tabs: (Option<u32>, bool),
        place: Place,
        occupants: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<card::SummaryBounds> {
        // A focused waiting header also needs to land on Copy ID (R-613A0). Let the warning
        // draw before that scroll, otherwise both deferred offsets run before the same frame.
        let open = self.open.as_mut()?;
        let focus_after = std::mem::take(&mut open.reveal_copy_id);
        let had_focus = open.copy_id.is_focused(window);
        let bounds = place.scrolls.then(|| Rc::new(Cell::new(None)));
        let drawn = bounds.clone();
        let region = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            let _ = region.update(cx, |region, _| {
                let Some(open) = region.open.as_mut().filter(|open| open.id == id) else {
                    return;
                };
                let recovered = !had_focus && open.copy_id.is_focused(window);
                open.reveal_copy_id |= focus_after;
                if let Some(drawn) = drawn {
                    // When another request disappears, keyboard recovery can scroll to this
                    // card's Copy ID after paint. The strip's bounds then belong to the old
                    // offset. Use the recovery redraw to stage both reveals with fresh bounds.
                    // An ordinary update while Copy ID already holds focus needs only the strip.
                    if recovered {
                        open.reveal_copy_id = true;
                        return;
                    }
                    let scroll = &region.region_scroll;
                    if let Some(strip) = drawn.get()
                        && focus::scroll_into_view(scroll, scroll.bounds(), strip) != px(0.)
                    {
                        window.refresh();
                    }
                } else if window.viewport_size().height < region.pinned.total(occupants).ceil() {
                    // Placement used the previous heights. This frame's prepaint found that the new footer won't
                    // fit. Leave the reveal for the redraw already requested by height_tracker. Once the footer
                    // fits, forget the change so a later resize alone can't pull the reader back to the summary.
                    // Recovery can happen on this first draw even when the previous card fit.
                    open.reveal_copy_id |= recovered;
                    return;
                }
                // Commit the reading only after placement settles. Switching away before this point
                // must not consume a reveal that hasn't happened.
                region.last_stop_tabs.insert(id, tabs);
                if focus_after {
                    window.refresh();
                }
            });
        });
        bounds
    }

    /// Bring the opened card's Copy ID into view once this frame is drawn, if focus moved there before any frame had
    /// drawn it. The coordinator scrolls only to a control that has a position (R-RQADB), and in a window so
    /// short that the region scrolls as a whole, the header the user pressed may lie well below the top of the card.
    fn reveal_copy_id(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        if std::mem::take(&mut open.reveal_copy_id) {
            let copy_id = open.copy_id.clone();
            window.defer(cx, move |window, cx| {
                focus::reveal_control(&copy_id, window, cx)
            });
        }
    }

    /// An answer button was pressed on `approval`'s card. A host add's Allow opens the Add host dialog instead
    /// ([`super::host_add`]), and Tunnel and open asks the tunnel warning first when it must ([`tunnel`]); every other
    /// answer is sent as it is. Each checks the answer bar's pause when the press arrives.
    fn answer(
        &mut self,
        approval: &PendingApproval,
        answer: ApprovalAnswer,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A parked session can get a message back before the draft observer
        // runs. A press on the old offer must wait out the new warning too.
        self.arming.update(cx, Arming::observe_drafts);
        if !self.arming.read(cx).armed() {
            return;
        }
        self.refused = None;
        // A press can be refused at once and in the same words, with no frame between that draws the card without them.
        if let Some(open) = self.open.as_mut() {
            open.refusal_revealed = false;
        }
        let mark = Mark::take(cx);
        let id = approval.id.clone();
        match (&approval.action, answer) {
            (ApprovalAction::HostAdd { .. }, ApprovalAnswer::Allow) => {
                let Some(request) = AgentRequest::of(approval, self.arming.clone()) else {
                    return;
                };
                let opener = window.focused(cx).unwrap_or_else(|| self.home.clone());
                let refused =
                    match crate::hosts::add::open_for_agent(request, &opener, &mark, window, cx) {
                        Ok(layer) => {
                            self.add_host = Some(OpenedAddHost {
                                id: id.clone(),
                                layer,
                            });
                            None
                        }
                        Err(why) => self.add_host_not_opened(why, &id, window, cx),
                    };
                self.refused = refused.map(|(words, holds)| Refused {
                    id,
                    words: HostText::from_host(words),
                    holds,
                });
            }
            (_, ApprovalAnswer::TunnelAndOpen) => {
                // A refused consent save is the warning's to show, inside itself (`tunnel::tunnel_and_open`); the
                // card's line says only what the press itself came to.
                let pressed = tunnel::tunnel_and_open(approval, &self.arming, &mark, window, cx);
                match pressed {
                    Ok(pressed) => {
                        self.refused = pressed.reason().map(|words| Refused {
                            id,
                            words: HostText::from_host(words),
                            holds: match pressed {
                                tunnel::Pressed::AnotherTunnelAction => Holds::WhileWarningOpen,
                                _ => Holds::UntilPressed,
                            },
                        });
                    }
                    Err(not_started) => {
                        tracing::debug!(?not_started, "Tunnel and open not started")
                    }
                }
            }
            (_, answer) => {
                if let Err(not_started) = answers::send(
                    &approval.id,
                    answer,
                    stop_reading(approval),
                    &self.arming,
                    cx,
                ) {
                    tracing::debug!(?not_started, "approval answer not sent");
                }
            }
        }
        cx.notify();
    }

    /// What request `id`'s card says when its Add host dialog did not open because of `why`, and how long that holds.
    /// `None` is for nothing.
    ///
    /// [`NotOpened::reason`] tells the user to close the dialog in the way. When that dialog answers a request,
    /// closing it answers Deny (R-DJJX6), so following that advice would end a request the user never meant to refuse.
    /// So with this request's own dialog open, the press says nothing (R-G4PW5): the user has what they asked for. A
    /// double click on the button is enough to get here, since the card stays usable above the dialog. With another
    /// request's dialog open, the card says to finish that one. A dialog whose request no longer waits, after an
    /// accepted Allow, denies nothing on closing, so the ordinary words are right there.
    fn add_host_not_opened(
        &self,
        why: NotOpened,
        id: &str,
        window: &Window,
        cx: &App,
    ) -> Option<(&'static str, Holds)> {
        match why {
            NotOpened::Nothing => return None,
            NotOpened::HostChangeInFlight => {
                return Some((why.reason()?, Holds::WhileHostChangeInFlight));
            }
            NotOpened::AnotherDialog => {}
        }
        // The request's own dialog counts whether or not the request still waits: the helm can have taken its Allow
        // while the dialog's probe runs, and the user is still looking at what they asked for.
        let own = self
            .add_host
            .as_ref()
            .is_some_and(|opened| opened.id == id && layers::is_open(opened.layer, window, cx));
        if own {
            None
        } else if self.dialog_answers_a_waiting_request(window, cx) {
            Some((ANOTHER_REQUEST_OPEN, Holds::WhileOtherRequestOpen))
        } else {
            Some((why.reason()?, Holds::WhileFocusLayerOpen))
        }
    }

    /// The list scrolls independently so wrapped headers don't push the answer bar off screen.
    fn waiting_list(
        &mut self,
        others: &[&PendingApproval],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let region = cx.weak_entity();
        let Some(store) = session::current_store(cx) else {
            return div().into_any_element();
        };
        let list = div()
            .id("approval-waiting-list")
            .role(Role::Group)
            .aria_label("Other waiting requests")
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(WAITING_GAP))
            .max_h(px(WAITING_MAX))
            .overflow_y_scroll()
            .children(others.iter().map(|approval| {
                let region = region.clone();
                let id = approval.id.clone();
                let handle =
                    focus::control_handle(format!("approval-{id}-waiting-focus"), window, cx);
                waiting_header(approval, store.read(cx).collections(), cx)
                    .focus(&handle)
                    .on_click(move |_, window, cx| {
                        let id = id.clone();
                        let focused = handle.is_focused(window);
                        let _ =
                            region.update(cx, |region, cx| region.choose(id, focused, window, cx));
                    })
            }))
            .child(height_tracker(self.pinned.list.clone()));
        // Tab can reveal only the start of a header taller than the list. Its keys must
        // reach the host name at the bottom even when the whole region also scrolls.
        let list = crate::components::scroll_from_controls(list, &self.list_scroll);
        // The help edge sits on a wrapper that does not scroll. GPUI moves a scrolling element's children by its
        // scroll offset, so an edge drawn inside the list would follow its content upward, and a header's help
        // would fall back to covering the header above it once the list scrolled.
        div()
            .relative()
            .flex_none()
            .child(layers::beside_edge(
                "approval-waiting-help-edge",
                window,
                cx,
            ))
            .child(focus::scroll_region(list, &self.list_scroll))
            .into_any_element()
    }
}

impl Render for Region {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drop_settled_refusal(window, cx);
        let waiting = Self::waiting(cx);
        let late = notices::posted(cx)
            .into_iter()
            .find(|notice| matches!(notice, Notice::LateAnswer { .. }));
        let pane = cx
            .try_global::<Anchors>()
            .and_then(|anchors| anchors.pane.as_ref())
            .and_then(Anchor::drawn_bounds);
        // Drawn only over a live UI session: a late-answer notice outlives a disconnect, and the pane's anchor still
        // answers with its last bounds on the first inert frame ([`Anchor::drawn_bounds`]'s note).
        let live = session::current_store(cx).is_some();
        let (Some(pane), false, true) = (pane, waiting.is_empty() && late.is_none(), live) else {
            // Nothing with a size or a listener: an empty region must cover nothing (the slot's contract). The
            // measurements of parts no longer drawn are forgotten, so they do not hold the next card's placement.
            self.pinned = Pinned::default();
            self.open = None;
            layers::set_approval_landing(None, window, cx);
            return div().into_any_element();
        };
        // The terminal area's top only while a session is open, by the store's word, never by falling back on a stale
        // anchor ([`Anchor::drawn_bounds`]'s note).
        let area_top = session_open(cx)
            .then(|| {
                cx.try_global::<Anchors>()
                    .and_then(|anchors| anchors.terminal_area.as_ref())
                    .and_then(Anchor::drawn_bounds)
                    .map(|area| area.origin.y)
            })
            .flatten();
        let expanded = model::selected(&waiting, self.chosen.as_deref()).cloned();
        let others: Vec<&PendingApproval> = waiting
            .iter()
            .filter(|approval| Some(&approval.id) != expanded.as_ref().map(|expanded| &expanded.id))
            .collect();
        if late.is_none() {
            self.pinned.notice.set(px(0.));
        }
        if others.is_empty() {
            self.pinned.list.set(px(0.));
        }
        if expanded.is_none() {
            // A late-answer notice can outlive the last card. Its Dismiss button isn't a waiting request.
            self.open = None;
            self.pinned.card = CardMeasure::default();
        }
        let occupants = usize::from(late.is_some())
            + usize::from(expanded.is_some())
            + usize::from(!others.is_empty());
        let place = place(
            pane,
            area_top,
            window.viewport_size().height,
            self.pinned.total(occupants),
        );
        if !place.scrolls {
            // GPUI leaves the offset of a region that doesn't scroll alone. Kept, it would come back when the region has
            // to scroll again, with the top of the card out of view and Copy ID, which may just have taken focus, in it.
            self.region_scroll.set_offset(gpui::Point::default());
        }
        let notice = late.map(|notice| late_notice(notice, self.pinned.notice.clone(), cx));
        let card = expanded
            .map(|approval| self.card(&approval, waiting.len(), place, occupants, window, cx));
        layers::set_approval_landing(self.open.as_ref().map(|open| &open.copy_id), window, cx);
        self.reveal_copy_id(window, cx);
        let list = (!others.is_empty()).then(|| self.waiting_list(&others, window, cx));
        let region = div()
            .id("approval-region")
            .debug_selector(|| "approval-region".into())
            .role(Role::Region)
            .aria_label("Requests waiting for your approval")
            // Paging keeps focus where it was. Catch Enter and Space before a button
            // can copy an ID or answer a request from outside the viewport (R-G9KB0).
            .capture_key_down(|event, window, cx| {
                if crate::components::activates_a_button(event)
                    && let Some(focused) = window.focused(cx)
                    && focus::fully_clipped(&focused, window, cx)
                {
                    cx.stop_propagation();
                    focus::reveal_control(&focused, window, cx);
                }
            })
            .occlude()
            .child(layers::window_gesture_exclusion())
            .absolute()
            .left(place.left)
            .top(place.top)
            .w(place.width)
            .max_h(place.cap)
            .flex()
            .flex_col()
            .gap(px(GAP))
            // In a window shorter than even the fixed parts, the region scrolls as a whole, every part at its own
            // height (the old `[data-tiny-pane]` rules); otherwise the card's body gives way inside the cap.
            .when(place.scrolls, |region| region.overflow_y_scroll())
            .when(!place.scrolls, |region| region.overflow_hidden())
            .children(notice)
            .children(card.map(|card| {
                div()
                    .id("approval-card-slot")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .when(place.scrolls, |slot| slot.flex_none())
                    .when(!place.scrolls, |slot| slot.flex_shrink_1())
                    // Copy ID sits outside the body. Let the keys reach the notes beyond its last
                    // control from there too. In a tiny window the outer region scrolls the card (R-W4PPP).
                    .when_some(
                        self.open.as_ref().filter(|_| !place.scrolls),
                        |slot, open| {
                            crate::components::scroll_from_controls(slot, &open.body_scroll)
                        },
                    )
                    .child(card)
            }))
            .children(list);
        if place.scrolls {
            let region = crate::components::scroll_from_controls(region, &self.region_scroll);
            focus::scroll_region(region, &self.region_scroll).into_any_element()
        } else {
            region.into_any_element()
        }
    }
}

// ---- Parts -----------------------------------------------------------------------------------------------------------

/// Use the same projection for the pause and the answer. Only a Stop card can claim it showed a tab count.
fn stop_reading(approval: &PendingApproval) -> Option<&StopFacts> {
    match &approval.action {
        ApprovalAction::Stop { facts, .. } => facts.as_ref(),
        _ => None,
    }
}

/// Distinguish requests before opening them. Each field supplies both the drawing and its part of the
/// button's name. An abbreviated identity already names the complete reference (R-9KBGZ).
/// Choosing a header removes it, so a press must leave focus alone (R-EN4P4).
fn waiting_header(
    approval: &PendingApproval,
    collections: &farhelm_helm_client::Collections,
    cx: &App,
) -> Button {
    let id = |part: &str| SharedString::from(format!("approval-{}-waiting-{part}", approval.id));
    let summary = model::sentence_case(&model::summary(&approval.action));
    let from = model::Requester::of(
        approval.host_id,
        &approval.host_name,
        &approval.session,
        collections,
    );
    let target = model::waiting_target(&approval.action).map(|fact| {
        let field = HostSentence::new(id("target")).text(format!("{}: ", fact.label()));
        match fact {
            model::Fact::Value("title" | "session", title) => {
                field.text("“").host(&title).text("”")
            }
            model::Fact::Value(_, value) => field.host(&value),
            model::Fact::Identity("session ID", reference) => {
                field.mono(&HostText::identity_abbreviated(reference))
            }
            model::Fact::Identity(_, value) => field.host(&HostText::identity(value)),
            _ => unreachable!("waiting targets are values or identities"),
        }
    });
    let session = HostSentence::new(id("session"));
    let session = match from.title.filter(|title| !title.raw().is_empty()) {
        Some(title) => session.text("From session: “").host(&title).text("”"),
        None => session
            .text("From session ID: ")
            .mono(&HostText::identity_abbreviated(from.id)),
    };
    let host = HostSentence::new(id("host"))
        .text("From host: ")
        .line(&Line::Sentence(from.host));
    let mut name = HostSentence::new(id("name")).text(summary.clone());
    for field in target.iter().chain([&session, &host]) {
        name = name.text(", ").line(&Line::Sentence(field.clone()));
    }
    Button::new(
        SharedString::from(format!("approval-{}-waiting", approval.id)),
        name.accessible_name(),
        HoverHelp::tooltip("Switch to this approval dialog").beside_list(false),
        Role::Button,
    )
    .tier(Tier::Waiting)
    .keeps_focus_on_press()
    .content(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(12.))
            .gap_y(px(4.))
            .min_w_0()
            .child(
                // Wraps in a narrow pane, where it would otherwise run out of the header and lose its end, which is
                // where it says that a first message is sent.
                div()
                    .min_w_0()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(summary),
            )
            // Titles and paths can dwarf the whole list. Let the host wrap instead of dropping
            // the end of a resource name, where two instances of the same recipe differ.
            .children(
                target
                    .into_iter()
                    .chain([session])
                    .map(|field| div().min_w_0().truncate().child(field.named_by_parent())),
            )
            .child(
                div()
                    .min_w_0()
                    .text_color(theme::color(theme::palette(cx).fg_dim))
                    .child(host.named_by_parent()),
            ),
    )
}

/// The late-answer notice (`.approval-late`), above the card: its words and Dismiss, which withdraws it. Its height is
/// recorded in `height` for the region's placement.
fn late_notice(notice: Notice, height: Rc<Cell<Pixels>>, cx: &App) -> AnyElement {
    let palette = theme::palette(cx);
    div()
        .id("approval-late")
        .role(Role::Status)
        .aria_label(notice.text())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .py(px(8.))
        .px(px(12.))
        .bg(theme::color(palette.bg_2))
        .border_1()
        .border_color(theme::color(palette.border))
        .rounded(metrics::RADIUS_MD)
        .shadow(layers::menu_shadow(palette))
        .child(div().flex_1().min_w_0().child(notice.text()))
        .child(
            Button::new(
                "approval-late-dismiss",
                "Dismiss",
                HoverHelp::tooltip("Dismiss this notice").below(),
                Role::Button,
            )
            .tier(Tier::Neutral)
            // It goes with the notice, as an answer button does with its card (R-EN4P4).
            .keeps_focus_on_press()
            .on_click(move |_, _, cx| notices::withdraw(notice.clone(), cx)),
        )
        .child(height_tracker(height))
        .into_any_element()
}

/// Whether a session is open: one is selected and the store still has it. The terminal area's anchor is read only
/// then ([`Anchor::drawn_bounds`]'s note).
fn session_open(cx: &App) -> bool {
    local_state::selected(cx).is_some_and(|key| {
        session::current_store(cx).is_some_and(|store| {
            store
                .read(cx)
                .collections()
                .get::<SessionRow>(&key)
                .is_some()
        })
    })
}
