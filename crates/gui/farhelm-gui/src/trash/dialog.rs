//! The Trash dialog: archived checkouts grouped by host, newest first, each with its own Delete.
//!
//! `CONTRACT/checkouts-trash.md` (the Trash dialog and deleting from the trash). Ported from the dialog half of the old
//! app's `list/trash.rs` and its `.checkout-trash-*` and `.trash-*` rules in `app.css`, at reference commit `24bc0580`.
//! Here's the TLDR of its rules:
//!
//! - **What it shows.** Every registered host in the registry's order, with a section for each host that has
//!   something to say. Each checkout shows its repository, archive time and size or "Size unknown", newest first.
//!   The card also shows where to copy work out of before cleanup, what the host could not check and the cleanup
//!   outcomes kept for it. An unreachable host stays visible, dimmed, and offers nothing. Incomplete totals say
//!   "Size unknown" until at least one checkout has a measurement, then "measured · partial". Every value a host
//!   supplied is drawn as host text.
//! - **Delete and Retry ask about one checkout in its host's card.** Focus starts on Cancel. Confirming leaves
//!   Trash open. Opening requires a settled listing ([`HostSnapshot::entry_target`]). Confirming rechecks the
//!   last listing, connection and operation guards even if another read has started. A capable host's accepted row
//!   stays, marked removing, until a later listing confirms it gone.
//! - **Rows moving under the pointer pause the deletes.** A click aimed at one row must not
//!   ask about the row a re-read moved under the pointer. Whenever what decides where rows are drawn changes
//!   ([`layout`]), every entry's Delete is unavailable for [`SETTLE`] (the old app's `SETTLE_MS`, matching the approval
//!   cards' answer pause). The end of the pause is not enough on its own: a Delete acts only once a frame showing it
//!   available has been presented ([`entry`]).
//! - **A re-read is not a move** (R-3N7MJ). A host freeing space is read again every few seconds, and pausing for that
//!   would leave the deletes hardly usable while a large folder goes. So everything a re-read changes is either in the
//!   fingerprint or drawn where it cannot move a row: a checkout's size has a slot of fixed width that is there also
//!   while the size is unknown, and a host's totals have a line of their own across its card.
//! - **Each host's "Delete all on" and the footer's Delete all ask once, in place.** Equal totals can hide different
//!   checkouts. Only live batches matching those presented before the press can open the inline question in the
//!   prompt ([`prompt::ask_inline_returning_to`]), frozen as they open: each host's IDs and connection
//!   ([`listing::Batch`]), and the counts, size and host names they name. The question is drawn in the prompt's plain
//!   look inside the old band, a red-tinted strip under a red rule, for as long as it is open ([`Inline::is_open`],
//!   read while drawing). A host's band is inside its card, under its header; the global one in the frame's bounded
//!   region above the footer's actions ([`DialogFrame::notices`]). Page Up, Page Down, Home and End scroll that
//!   region from an answer inside it or from the message itself if a refusal replaces the question.
//!   This keeps a warning taller than the region readable by keyboard (R-SD38R: "a
//!   bounded keyboard-scrollable region above the footer"). Focus starts on Delete permanently (R-YNKQ8: bulk
//!   trash deletion starts on its confirming answer), scrolled into view by the focus coordinator; Cancel or Escape on
//!   the question returns focus to where it was before the question opened (R-DK175, R-SD38R), read from before the
//!   press for a click that focused nothing ([`TrashDialog::prior_focus`]). If that is a Trash button, asking or not, it is
//!   drawn busy rather than disabled while it is unavailable, so it takes focus back at once
//!   ([`TrashDialog::return_focus`]). Delete all waits until every reachable host's listing is settled and skips
//!   unreachable hosts ([`Snapshot::global_batches`]). Confirming closes the dialog at once and sends one request per
//!   host with its frozen IDs ([`TrashButton::delete_batches`]). A confirmation the guards refuse when pressed (another
//!   trash delete of this window's running, a host reconnected or busy, the registry unreadable) sends nothing, leaves
//!   the dialog open and says why above the footer's actions ([`super::Refused`]), until another question
//!   opens (R-0GZCQ: a failed operation surfaces its error). The settle pause does not hold these
//!   buttons: a question stands between them and a delete.
//! - **An open question holds the rest of the dialog,** as the old band did: the entries' own Deletes are unavailable,
//!   and Close, the header's close and Escape dismiss the question first, returning focus to where it was before the
//!   question opened, rather than closing the dialog ([`TrashDialog::dismissed`]). The other Delete all buttons stay
//!   available, as in the old dialog: one asks its own question in place of the open one. A host's question opening or
//!   closing moves the rows under it, so either restarts the settle pause.
//! - **Focus.** It starts on the footer's Close, and Tab goes header close, the archive list's controls (or, while none
//!   of them can take focus, the list's own stop, "Trashed checkouts"), the global question or refusal if present,
//!   then the footer's Close and Delete all
//!   (R-D9SQ8). While it has focus, the list's stop keeps it when a read ends and the controls come back. A button that
//!   becomes unavailable while it has focus keeps it, a pressed Delete included, until its row goes
//!   ([`Drawing::offered`]). Close, the header's close and Escape are never unavailable, and closing never cancels a
//!   delete the helm took.
//!
//! NOTE: Deviations from the old dialog, recorded in the parity file: the old dialog stacked its footer's actions as
//! full-width rows at phone widths, which the app's 720 by 560 minimum window never reaches, so that is not ported; the
//! band's words are the prompt's plain 13-pixel text, which sets its own size, where the old band had the dialog's 12;
//! and closing a question returns focus to where it was before the question opened (R-DK175), which the old dialog did
//! not do (the parity file says what it did for the global and the host questions).

#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::time::Duration;

use farhelm_proto::{ArchivedCheckout, CheckoutTrashListing};
use gpui::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, WeakFocusHandle,
    Window, div, prelude::FluentBuilder as _, px, svg,
};

use super::listing::{self, Batch, HostSnapshot, Notice, Snapshot, Target};
use super::{Refused, Selection, TrashButton};
use crate::assets::Icon;
use crate::components::{Button, DialogFrame, HoverHelp, Role, Tier, copy_button};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText, Line};
use crate::layers::{self, DismissHook, Dismissal, LayerId};
use crate::local_time::{self, Zone};
use crate::prompt::{self, ActionFrame, Answer, Inline, Question, ShownAction};
use crate::theme::{self, Palette, metrics};
use crate::ticker;

/// How long every entry's Delete stays unavailable after the rows move: the old app's 700 milliseconds.
pub(crate) const SETTLE: Duration = Duration::from_millis(700);

/// `.checkout-trash-dialog`'s width.
const WIDTH: f32 = 680.;
/// `.checkout-trash-dialog p`: the dialog's 12-pixel text at a line height of 1.6.
const LINE: f32 = 19.2;
/// `.checkout-trash-host`'s margin between host cards.
const HOST_GAP: f32 = 14.;
/// The padding of a host's header, an entry, an issue and the folder line: `10px 12px`.
const PAD: (f32, f32) = (10., 12.);
/// The entry meta line's and the folder line's text, and the branch glyph's box.
const SMALL: f32 = 11.;
/// The width kept for a checkout's size beside its button. It holds "Size unknown"
/// in the dialog's 12-pixel text. A longer size runs over the slot's left edge rather
/// than taking room from the name, which could then wrap and move the rows below ([`layout`]).
const SIZE_WIDTH: f32 = 80.;
/// `.checkout-trash-host.unreachable`'s opacity.
const UNREACHABLE: f32 = 0.65;

/// The dialog's view: what it reads everything from, and the rows' settle pause.
pub(crate) struct TrashDialog {
    /// The button that opened it, which holds every read and starts the deletes.
    button: WeakEntity<TrashButton>,
    /// The footer's Close, where focus starts.
    close: FocusHandle,
    /// The footer's Delete all.
    delete_all: FocusHandle,
    /// Each host's "Delete all on" button, by registry id, kept while the host's card is drawn.
    host_deletes: HashMap<i64, FocusHandle>,
    /// Each entry's action button, by registry id and checkout id, kept through label changes while the entry is drawn.
    /// Held here rather than by the button itself so drawing can tell which entry [`TrashDialog::return_focus`] names.
    entry_deletes: HashMap<(i64, String), FocusHandle>,
    /// The question asked last while it is open. Dropped as the dialog draws once the question has closed or its subject
    /// is gone: nothing it named is listed any more ([`Snapshot::all_gone`]) or, for a host's, the host's card has left.
    /// A newer question replaces it.
    asked: Option<Asked>,
    /// The control the latest question returns focus to. If it is an entry's Delete or a host's "Delete all on", it is
    /// drawn busy rather than disabled while unavailable, because a disabled button cannot take focus: the move would
    /// wait for the button to become available, and then pull focus from wherever the user is
    /// (R-SD38R, R-DK175, R-1AA63). Once the button has focus, it stays busy for that reason alone
    /// ([`Drawing::offered`]); this is for the time before.
    ///
    /// It outlives the question, since closing one starts the settle pause that keeps every entry's Delete
    /// unavailable. [`TrashDialog::release_return_focus`] lets it go, so that at any other time a list with no
    /// available action and no focus in it has no tab stop left and gets its own (R-A06TZ).
    return_focus: Option<WeakFocusHandle>,
    /// Why the last confirmation sent nothing ([`TrashButton::delete_batches`]), shown in the frame's notices region
    /// above the footer's actions, which the frame keeps in view whatever the body's scroll. The old band said nothing
    /// in this case; R-0GZCQ does not allow a silent refusal. Opening another question clears it.
    refused: Option<Refused>,
    /// Set right after the layer opens.
    pub(super) layer: Option<LayerId>,
    /// The fingerprint of the layout last drawn ([`layout`]).
    drawn: Option<u64>,
    /// Whether the rows have stayed put for [`SETTLE`] since they last moved.
    settled: bool,
    /// The end of the current pause; replacing it cancels the older one, so an old pause never settles a newer layout.
    settle: Option<ticker::Deadline>,
    /// How long the pause lasts: [`SETTLE`], or nothing for the screenshot goldens, whose clock never moves.
    pause: Duration,
    /// Redraws the dialog whenever the button's reads change.
    _button: Subscription,
}

/// The dialog's open question and what closing it needs.
struct Asked {
    /// The host it is about: `Some` for a row or its host's "Delete all on", `None` for the footer's Delete all.
    host: Option<i64>,
    /// What it asks to delete, frozen as it opened: the dialog's copy of what a confirmation sends.
    selection: Selection,
    question: Inline<Selection>,
    /// Where focus was before the question opened ([`TrashDialog::prior_focus`]), which its answers return focus to
    /// (the prompt keeps its own copy) and so does [`TrashDialog::dismissed`]. Weak, as the prompt's is: a control
    /// gone since returns nothing, and a replacing question carries this forward only while it is still there.
    prior: Option<WeakFocusHandle>,
}

impl TrashDialog {
    /// A dialog reading from `button`.
    pub(super) fn new(button: Entity<TrashButton>, cx: &mut Context<Self>) -> Self {
        TrashDialog {
            _button: cx.observe(&button, |_, _, cx| cx.notify()),
            button: button.downgrade(),
            close: cx.focus_handle().tab_stop(true),
            delete_all: cx.focus_handle().tab_stop(true),
            host_deletes: HashMap::new(),
            entry_deletes: HashMap::new(),
            asked: None,
            return_focus: None,
            refused: None,
            layer: None,
            drawn: None,
            settled: true,
            settle: None,
            pause: SETTLE,
        }
    }

    /// Where focus starts: the footer's Close.
    pub(super) fn start(&self) -> FocusHandle {
        self.close.clone()
    }

    /// Ask to delete everything on `host` (its "Delete all on"), or on every reachable host (`None`, Delete all), as the
    /// state is now: nothing opens while the registry is unread, a trash delete of this window's runs, or the guards
    /// leave nothing to delete. Only screenshot goldens can ask without a presented button.
    #[cfg(test)]
    pub(crate) fn ask(
        &mut self,
        host: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(batches) = self.live_batches(host, cx) else {
            return false;
        };
        self.ask_selection(host, confirmation(&batches), window, cx);
        true
    }

    /// Recheck eligibility at the press, including reads that began since the last draw.
    fn live_batches(&self, host: Option<i64>, cx: &App) -> Option<Vec<Batch>> {
        let snapshot = self.button.upgrade()?.read(cx).snapshot(cx);
        if !snapshot.hosts_known || snapshot.delete_in_flight {
            return None;
        }
        match host {
            Some(id) => snapshot
                .hosts
                .iter()
                .find(|shown| shown.id == id)
                .and_then(HostSnapshot::batch)
                .map(|batch| vec![batch]),
            None => snapshot.global_batches(),
        }
    }

    /// Only a press on a settled, presented row can open its question. A reconnect between
    /// drawing and pressing must not give the old button a new connection's checkout.
    fn ask_entry(
        &mut self,
        host: i64,
        incarnation: u64,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.settled || self.open_question(cx).is_some() {
            return;
        }
        let Some(button) = self.button.upgrade() else {
            return;
        };
        let snapshot = button.read(cx).snapshot(cx);
        if !snapshot.hosts_known || snapshot.delete_in_flight {
            return;
        }
        let Some(shown) = snapshot
            .hosts
            .iter()
            .find(|h| h.id == host && h.incarnation == incarnation)
        else {
            return;
        };
        let Some(target) = shown.entry_target(id) else {
            return;
        };
        let Some(question) = entry_question(shown, target) else {
            return;
        };
        self.ask_selection(Some(host), question, window, cx);
    }

    /// A row and its host's Delete all share the same band and focus history. Keep a copy
    /// of the question's IDs so a refresh can dismiss it when its last checkout disappears.
    fn ask_selection(
        &mut self,
        host: Option<i64>,
        question: Question<Selection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selection = question.frozen().clone();
        let prior = self.prior_focus(window, cx);
        let mark = Mark::take(cx);
        let dialog = cx.weak_entity();
        let button = self.button.clone();
        let inline = prompt::ask_inline_returning_to(
            question,
            prior.clone(),
            &mark,
            move |selection: Selection, window, cx| {
                let bulk = matches!(selection, Selection::Bulk(_));
                // R-3Q9K1: "Confirming a bulk trash delete closes the dialog and sends one request per host". A
                // confirmation the guards refuse sends nothing and leaves the dialog open on what changed, saying why.
                match button.update(cx, |button, cx| button.delete_batches(selection, cx)) {
                    Ok(Ok(())) if !bulk => {}
                    Ok(Ok(())) => {
                        let layer = dialog.upgrade().and_then(|dialog| dialog.read(cx).layer);
                        if let Some(layer) = layer {
                            layers::close(layer, window, cx);
                        }
                    }
                    Ok(Err(reason)) => {
                        let _ = dialog.update(cx, |dialog, cx| {
                            dialog.refused = Some(reason);
                            cx.notify();
                        });
                    }
                    // The button went with its window: nothing is left to send from or to tell.
                    Err(_) => {}
                }
            },
            window,
            cx,
        );
        let prior = prior.as_ref().map(FocusHandle::downgrade);
        self.return_focus = prior.clone();
        self.asked = Some(Asked {
            host,
            selection,
            question: inline,
            prior,
        });
        self.refused = None;
        cx.notify();
    }

    /// Where focus was before the question being asked now opened, in R-DK175's sense, for its answers and a
    /// dismissal to return to.
    ///
    /// A click that focused no control is judged from before its press. On macOS a click on a button focuses nothing,
    /// and this dialog's empty space takes focus on a press (it is not one of the dialogs R-K8WN2 lists), so by the time
    /// the button's handler runs focus is on the dialog itself; the control in use is the one that held focus as the
    /// press began, as the Templates dialog's leave question reads it. A press that focused its button (the Linux click
    /// rule) and keyboard activation leave focus where it should be judged.
    ///
    /// A question asked in place of an open one, from inside it (a macOS click on another Delete all while the open
    /// question's answer holds focus), would otherwise name a control of the question it replaces, which goes with it:
    /// the replaced question's own return target carries forward instead. Focus the user took out of the open question
    /// first (Tab to the new button, or a Linux click on it) is a control of the dialog's, and it is the new target.
    fn prior_focus(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        let focused = window.focused(cx);
        let pressed = if layers::top_container(window, cx)
            .is_some_and(|container| focused.as_ref() == Some(&container))
        {
            focus::focus_as_the_press_began(cx).or(focused)
        } else {
            focused
        };
        match self.open_question(cx) {
            Some(open)
                if pressed
                    .as_ref()
                    .is_some_and(|held| open.question.owns(held, cx)) =>
            {
                open.prior.as_ref().and_then(WeakFocusHandle::upgrade)
            }
            _ => pressed,
        }
    }

    /// The question asked last, while it is open.
    fn open_question(&self, cx: &App) -> Option<&Asked> {
        self.asked
            .as_ref()
            .filter(|asked| asked.question.is_open(cx))
    }

    /// The user closed the dialog (Close, the header's close or Escape outside the question). An open question goes
    /// first, as the old dialog dismissed its band before closing: the question is dropped unanswered, focus goes back
    /// to where it was before the question opened (R-DK175, R-SD38R), and the dialog stays. Without one the dialog
    /// closes.
    ///
    /// The move takes a fresh mark: the dismissal is the user's latest input. A return target gone since the question
    /// opened moves nothing here, and focus left on the dropped question's answer goes to the closest control left in
    /// the dialog, as for any control that goes away inside one (R-KR9GC).
    fn dismissed(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Dismissal {
        let Some(prior) = self.open_question(cx).map(|open| open.prior.clone()) else {
            return Dismissal::Close;
        };
        self.asked = None;
        if let Some(prior) = prior.as_ref().and_then(WeakFocusHandle::upgrade) {
            let mark = Mark::take(cx);
            focus::focus_in_layer(&prior, &mark, window, cx);
        }
        cx.notify();
        Dismissal::Stay
    }

    /// The hook the layer manager asks when the user dismisses the dialog ([`TrashDialog::dismissed`]).
    pub(super) fn dismiss_hook(dialog: WeakEntity<TrashDialog>) -> DismissHook {
        Rc::new(move |window, cx| {
            dialog
                .update(cx, |dialog, cx| dialog.dismissed(window, cx))
                .unwrap_or(Dismissal::Close)
        })
    }

    /// Let go of [`TrashDialog::return_focus`] once the question has closed and the settle pause after it has ended: by
    /// then focus has returned, and the button keeps it by having it ([`Drawing::offered`]).
    fn release_return_focus(&mut self) {
        if self.asked.is_none() && self.settled {
            self.return_focus = None;
        }
    }

    /// Draw every entry's Delete as if the rows had always been settled: the screenshot goldens' clock never moves, so
    /// a pause would never end in their pictures.
    #[cfg(test)]
    pub(crate) fn without_pause(&mut self) {
        self.pause = Duration::ZERO;
    }

    /// Start the settle pause when `snapshot`'s layout differs from the one last drawn. Called while drawing, so the
    /// frame that first shows moved rows already draws their Deletes unavailable.
    fn fence(&mut self, snapshot: &Snapshot, cx: &mut Context<Self>) {
        let question = self.asked.as_ref().map(|asked| asked.host);
        let layout = layout(snapshot, question);
        if self.drawn == Some(layout) {
            return;
        }
        self.drawn = Some(layout);
        if self.pause.is_zero() {
            return;
        }
        self.settled = false;
        let dialog = cx.weak_entity();
        self.settle = Some(ticker::after(self.pause, cx, move |cx| {
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.settled = true;
                cx.notify();
            });
        }));
    }
}

/// A fingerprint of everything that decides where entries' Deletes are drawn: the open question (`question`, the host
/// it is about, `None` inside for Delete all's), the registry's state and error, a delete in flight, which hosts have a
/// card, and the words of everything drawn in a card.
///
/// Whatever can move a row before a question opens has to be in here (R-3N7MJ); something new drawn above or
/// between the rows has to be added. That includes words that only change, since a longer text can take one more line.
/// Two things are left out on purpose. A host's read being out ([`HostSnapshot::pending`]) is not itself a move, and a
/// host freeing space is read every few seconds. Sizes and totals change with almost every such read, so they are drawn
/// where they can't move a row instead ([`SIZE_WIDTH`], and the totals' own line in [`host_section`]).
///
/// The open question alone is enough, with no count of questions asked: a question replaced by one for another host
/// changes it, and one replaced by a question for the same host needs no new pause (the entries are held throughout).
fn layout(snapshot: &Snapshot, question: Option<Option<i64>>) -> u64 {
    let mut hasher = DefaultHasher::new();
    // A host's question opening moves the rows under it, and its closing moves them back.
    question.hash(&mut hasher);
    (
        snapshot.hosts_known,
        &snapshot.hosts_error,
        snapshot.delete_in_flight,
    )
        .hash(&mut hasher);
    let unread = CheckoutTrashListing::default();
    // A host without a card draws nothing. An empty host's card comes and goes with its reads, which does move rows.
    for host in snapshot
        .hosts
        .iter()
        .filter(|host| shows_host_section(host))
    {
        let read_error = host
            .listing
            .as_ref()
            .and_then(|answer| answer.as_ref().err());
        (
            host.id,
            &host.name,
            host.connected,
            read_error,
            &host.notice_error,
        )
            .hash(&mut hasher);
        // Each list goes in with its length, so nothing moves from one list to the next unnoticed. No answer yet and an
        // empty one draw the same, so they hash the same.
        let listing = host.listed().unwrap_or(&unread);
        (listing::selection_size(listing) > listing::MAX_SELECTION).hash(&mut hasher);
        listing.checkouts.len().hash(&mut hasher);
        for checkout in &listing.checkouts {
            // The wider Retrying… label can rewrap the name. One host can finish while
            // another keeps delete_in_flight true.
            (
                &checkout.id,
                &checkout.name,
                &checkout.repository,
                checkout.archived_at,
                checkout.removing,
                host.in_flight_ids.contains(&checkout.id),
                checkout
                    .stuck
                    .as_ref()
                    .map(|stuck| (&stuck.reason, stuck.at, &checkout.path)),
            )
                .hash(&mut hasher);
        }
        listing.issues.len().hash(&mut hasher);
        for issue in &listing.issues {
            (&issue.path, &issue.message).hash(&mut hasher);
        }
        listing::folders(listing).hash(&mut hasher);
        host.notices.len().hash(&mut hasher);
        for notice in &host.notices {
            (&notice.path, &notice.message, notice.unconfirmed).hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// Which deletes the dialog as a whole allows in this frame. A host's own guards come on top.
#[derive(Clone, Copy)]
struct Allowed {
    /// The entries' own Deletes: they wait for the settle pause and for any open question.
    entries: bool,
    /// The Delete all buttons. They ask first, so neither the settle pause nor an open question holds them.
    asks: bool,
}

impl Allowed {
    /// Whether the Delete or Retry of `host`'s checkout `id` may act.
    fn entry(self, host: &HostSnapshot, id: &str) -> bool {
        self.entries && host.entry_target(id).is_some()
    }
}

/// What the dialog's controls need to act, cloned into each handler.
#[derive(Clone)]
struct Handles {
    dialog: WeakEntity<TrashDialog>,
}

impl Handles {
    /// Close the dialog through the layer manager, as Escape does: both Close controls.
    fn dismiss(&self) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let dialog = self.dialog.clone();
        move |_, window, cx| {
            let layer = dialog.upgrade().and_then(|dialog| dialog.read(cx).layer);
            if let Some(layer) = layer {
                layers::dismiss(layer, window, cx);
            }
        }
    }

    /// Ask for one host or, for the footer, all hosts. Freeze the batches presented before the press
    /// only if they still match, since a refresh can arrive before the next draw.
    fn ask(
        &self,
        host: Option<i64>,
        id: ElementId,
        batches: Option<Vec<Batch>>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let batches = window
            .use_keyed_state((id, "trash-bulk"), cx, |_, _| ActionFrame::default())
            .update(cx, |frame, _| frame.capture(batches, (), window));
        let dialog = self.dialog.clone();
        move |_, window, cx| {
            let _ = dialog.update(cx, |dialog, cx| {
                if let Some(Some(shown)) = batches.shown_before_press(cx)
                    && dialog.live_batches(host, cx).as_ref() == Some(shown)
                {
                    dialog.ask_selection(host, confirmation(shown), window, cx);
                }
            });
        }
    }

    /// Keep the presented host connection and checkout ID together through mouse and keyboard dispatch.
    fn delete(
        &self,
        target: ShownAction<(i64, u64, String)>,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let dialog = self.dialog.clone();
        move |_, window, cx| {
            if let Some((host, incarnation, id)) = target.shown() {
                let _ = dialog.update(cx, |dialog, cx| {
                    dialog.ask_entry(*host, *incarnation, id, window, cx)
                });
            }
        }
    }
}

/// What every host's card and entry reads while one frame of the dialog is drawn.
struct Drawing<'a> {
    snapshot: &'a Snapshot,
    allowed: Allowed,
    /// The control [`TrashDialog::return_focus`] names, while it is still there.
    return_target: Option<FocusHandle>,
    handles: Handles,
    /// The viewer's time zone, which archive and failure times are shown in.
    zone: Zone,
    palette: &'a Palette,
}

impl Drawing<'_> {
    /// Give `button` its `focus` and its availability. An unavailable button is disabled, so a list with nothing
    /// available keeps its own tab stop (R-A06TZ), with two exceptions: the button that has focus, and the one a
    /// question returns focus to ([`TrashDialog::return_focus`]). Those are busy, which ignores presses just the same
    /// but can hold and take focus. Disabling the focused one would move focus elsewhere by itself, though its control
    /// is still there: at every recheck of a host freeing space, or as its own Delete is pressed (R-1AA63).
    fn offered(
        &self,
        button: Button,
        focus: &FocusHandle,
        available: bool,
        window: &Window,
    ) -> Button {
        let button = button.focus(focus);
        if focus.is_focused(window) || self.return_target.as_ref() == Some(focus) {
            button.busy(!available)
        } else {
            button.disabled(!available)
        }
    }
}

impl Render for TrashDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let snapshot = match self.button.upgrade() {
            Some(button) => button.read(cx).snapshot(cx),
            None => Snapshot::default(),
        };
        let shown: Vec<_> = snapshot
            .hosts
            .iter()
            .filter(|host| shows_host_section(host))
            .collect();
        let is_shown = |id| shown.iter().any(|host| host.id == id);
        let subject_gone = self.asked.as_ref().is_some_and(|asked| {
            asked.host.is_some_and(|id| !is_shown(id))
                || snapshot.all_gone(asked.selection.targets())
        });
        // A card can stay visible after the question's last target is gone, for a notice or for a checkout the question
        // never named (one that was already being removed, say). The question still has to release other Deletes and
        // stop consuming Close.
        if subject_gone {
            self.asked = None;
            // The user closed nothing here, so nothing returns. Focus moves off the vanished question by itself, and a
            // Delete still able to take focus could get it, with an Enter meant for the question (R-1AA63).
            self.return_focus = None;
        }
        self.host_deletes.retain(|id, _| is_shown(*id));
        // A question answered since the last frame goes, and with it its band and the hold on the rest of the dialog.
        if self.open_question(cx).is_none() {
            self.asked = None;
        }
        self.fence(&snapshot, cx);
        let palette = theme::palette(cx);
        let zone = local_time::zone(cx);
        let handles = Handles {
            dialog: cx.weak_entity(),
        };
        let asks = snapshot.hosts_known && !snapshot.delete_in_flight;
        let allowed = Allowed {
            // While a question is open the entries' own Deletes wait, as the old band held them.
            entries: asks && self.settled && self.asked.is_none(),
            asks,
        };
        self.release_return_focus();
        let drawing = Drawing {
            snapshot: &snapshot,
            allowed,
            return_target: self
                .return_focus
                .as_ref()
                .and_then(WeakFocusHandle::upgrade),
            handles: handles.clone(),
            zone,
            palette,
        };
        let (count, _) = snapshot.count();
        let (bytes, partial) = snapshot.total();

        let mut body = div()
            .relative()
            .flex()
            .flex_col()
            .line_height(px(LINE))
            .child(layers::beside_edge("trash-help-edge", window, cx))
            .child(div().child(
                "Managed checkouts move here when their last session is deleted. You can copy files out of a folder on \
                 its host until you delete it. Once deletion starts, files may be removed immediately; if deletion \
                 fails, the folder stays listed here so you can see why and retry.",
            ));
        if let Some(error) = &snapshot.hosts_error {
            body = body.child(block(palette).mt(px(12.)).child(
                HostSentence::new("trash-hosts-error")
                    .text("Couldn't check which hosts are reachable. Deletion is disabled until hosts can be checked: ")
                    .host(error),
            ));
        }
        let empty = snapshot.hosts_known
            && count == 0
            && snapshot
                .hosts
                .iter()
                .filter(|host| host.connected)
                .all(|host| {
                    !host.pending
                        && host
                            .listed()
                            .is_some_and(|listing| listing.issues.is_empty())
                });
        if empty {
            // `.checkout-trash-empty` is a paragraph, 12 pixels below the intro.
            body = body.child(div().mt(px(12.)).child(line(
                "trash-empty",
                "The trash is empty on reachable hosts.",
            )));
        }
        let global = match &self.asked {
            Some(Asked {
                host: None,
                question,
                ..
            }) => Some(question.clone()),
            _ => None,
        };
        // Moved over as each entry is drawn, so the ones no longer listed drop out without a search per entry.
        let mut earlier = std::mem::take(&mut self.entry_deletes);
        for host in shown {
            let delete = self
                .host_deletes
                .entry(host.id)
                .or_insert_with(|| cx.focus_handle().tab_stop(true))
                .clone();
            let entries = host
                .listed()
                .into_iter()
                .flat_map(|listing| &listing.checkouts)
                .map(|checkout| {
                    let key = (host.id, checkout.id.clone());
                    let focus = earlier
                        .remove(&key)
                        .unwrap_or_else(|| cx.focus_handle().tab_stop(true));
                    self.entry_deletes.entry(key).or_insert(focus).clone()
                })
                .collect();
            let asked = self
                .asked
                .as_ref()
                .filter(|asked| asked.host == Some(host.id));
            let controls = HostControls {
                delete,
                entries,
                asked,
            };
            body = body.child(host_section(host, controls, &drawing, window, cx));
        }

        let ink = theme::color(palette.fg_0);
        let heading = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .text_size(metrics::TEXT_TITLE)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .child(super::can(snapshot.summary().0, false, 0., 0., ink))
            .child("Trash");
        let close = Button::new(
            "trash-close",
            "Close",
            HoverHelp::tooltip(
                "Close Trash. Any deletions already started will finish in the background.",
            ),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&self.close)
        .on_click(handles.dismiss());
        let batches = asks.then(|| snapshot.global_batches()).flatten();
        let delete_all = Button::new(
            "trash-delete-all",
            "Delete all",
            HoverHelp::tooltip(
                "Permanently delete every trashed checkout on all reachable hosts (asks to confirm). Skips checkouts \
                 already being removed.",
            ),
            Role::Button,
        )
        .tier(Tier::Danger)
        .focus(&self.delete_all)
        // Busy rather than disabled: a closed question returns focus to where it was before it opened, which may be
        // this button (keyboard activation, or a click that focused it), and it must still be able to take focus when a
        // re-read made it unavailable meanwhile. It sits in the footer, so the list's own stop is unaffected.
        .busy(batches.is_none())
        .on_click(handles.ask(None, "trash-delete-all".into(), batches, window, cx));
        let mut frame = DialogFrame::new(
            "checkout-trash-dialog",
            "Trash",
            body,
            vec![close, delete_all],
        );
        if let Some(global) = global {
            // The old `.checkout-trash-global-confirmation`: directly above the footer's actions, bounded, and
            // scrolling on its own, which is what the frame's notices region is. The old region was a `ScrollRegion`
            // under this name, so the keyboard could scroll it too, from its focused answer as the browser scrolled the
            // focused element's container. The old region also became a stop of its own while both answers were
            // disabled; here the prompt's Cancel is always available, so the frame's stop for that case never shows.
            frame = frame
                .notices(
                    band(palette)
                        .debug_selector(|| "trash-global-confirmation".into())
                        .child(global),
                )
                .notices_stop("Global checkout deletion confirmation");
        } else if let Some(reason) = self.refused {
            // In the dialog's error ink, as its other line of the app's own failure words (the bell's) is.
            frame = frame.notices(
                div()
                    .text_color(theme::color(palette.danger_strong))
                    .child(line("trash-refusal", reason.words())),
            );
        }
        frame
            .heading(heading)
            .summary(format!(
                "{count} {} · {} on reachable hosts",
                listing::checkouts(count),
                listing::space(bytes, partial)
            ))
            .width(px(WIDTH))
            // The old list was a stop of its own under this name, so the archives stay keyboard-scrollable while every
            // action in them is unavailable (R-A06TZ: a region holding nothing focusable gets its own tab
            // stop).
            .scroll_stop("Trashed checkouts")
            .close(
                "Close trash",
                HoverHelp::tooltip(
                    "Close Trash. Any deletions already started will finish in the background.",
                ),
                false,
                handles.dismiss(),
            )
    }
}

/// Whether the host has answered that its trash holds nothing. A pending or unsuccessful read is no such answer.
fn has_settled_empty_listing(host: &HostSnapshot) -> bool {
    !host.pending
        && host
            .listed()
            .is_some_and(|listing| listing.checkouts.is_empty() && listing.issues.is_empty())
}

/// A settled, connected host with an empty listing and no kept notices has no card or confirmation opener, unless a
/// delete of this window's still runs on it.
fn shows_host_section(host: &HostSnapshot) -> bool {
    host.deleting
        || !host.connected
        || !has_settled_empty_listing(host)
        || !host.notices.is_empty()
        || host.notice_error.is_some()
}

/// One visible host's card (`.checkout-trash-host`).
///
/// Something added here above or between the entries goes into [`layout`] too, or somewhere it can't move them.
fn host_section(
    host: &HostSnapshot,
    controls: HostControls<'_>,
    drawing: &Drawing,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let palette = drawing.palette;
    let listing = host.listed();
    let id = host.id;
    let totals = listing.map(listing::totals);
    let count = totals.map_or_else(|| "Count unknown".to_owned(), |totals| totals.count_label());
    let size = if host.connected && drawing.snapshot.hosts_known && host.pending {
        "Measuring…".to_owned()
    } else {
        totals.map_or_else(
            || "Size unknown".to_owned(),
            |totals| listing::space(totals.bytes, totals.partial),
        )
    };
    let named = div()
        .flex_1()
        .min_w_0()
        .font_weight(FontWeight::BOLD)
        .child(HostSentence::new(format!("trash-host-name-{id}")).host(&host.name));
    // A line of its own across the card, wide enough for the longest totals, so the header's height is the same whether
    // they read "Measuring…" or a partial size: re-reads change them all the time, and `layout` leaves them out.
    let totals = div()
        .id(SharedString::from(format!("trash-host-totals-{id}")))
        .role(Role::Label)
        .aria_label(SharedString::from(format!("{count} · {size}")))
        .text_color(theme::color(palette.fg_1))
        .child(format!("{count} · {size}"));
    let delete_label = HostSentence::new(format!("trash-host-delete-label-{id}"))
        .text("Delete all on ")
        .host(&host.name);
    let batch = drawing.allowed.asks.then(|| host.batch()).flatten();
    let batches = batch.map(|b| vec![b]);
    let available = batches.is_some();
    let key = format!("trash-host-delete-{id}");
    let delete = Button::new(
        key.clone(),
        "Delete all on",
        HoverHelp::tooltip(
            "Permanently delete every trashed checkout on this host (asks to confirm). Skips checkouts already being \
             removed.",
        )
        .beside_list(false),
        Role::Button,
    )
    .tier(Tier::DangerOutline)
    .accessible_name(delete_label.accessible_name())
    .content(delete_label.named_by_parent())
    .on_click(drawing.handles.ask(Some(id), key.into(), batches, window, cx));
    let delete = drawing.offered(delete, &controls.delete, available, window);
    // `.checkout-trash-host-header`: the name and the host's own Delete all, spread apart and wrapping; the totals.
    let header = div()
        .flex()
        .flex_col()
        .py(px(PAD.0))
        .px(px(PAD.1))
        .bg(theme::color(palette.bg_1))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(named)
                .child(div().flex_none().child(delete)),
        )
        .child(totals);
    // Focus reveals only Cancel. With a long list, putting the question above the rows
    // would scroll its warning off the top. Keep it just below the row that opened it.
    // A failed read can leave the card without rows, in which case use the header.
    let after_row = controls.asked.and_then(|asked| match &asked.selection {
        Selection::Entry(target) => listing?
            .checkouts
            .iter()
            .position(|row| Some(&row.id) == target.ids.first()),
        Selection::Bulk(_) => None,
    });
    let mut question = controls.asked.map(|asked| {
        band(palette)
            .debug_selector(move || format!("trash-host-confirmation-{id}"))
            .child(asked.question.clone())
    });
    let mut card = div()
        .id(SharedString::from(format!("trash-host-{id}")))
        .debug_selector(move || format!("trash-host-{id}"))
        .flex()
        .flex_col()
        // `margin-block: 14px` collapsed between cards in the old page; flex margins do not collapse, so only the top.
        .mt(px(HOST_GAP))
        .border_1()
        .border_color(theme::color(palette.border))
        .rounded(metrics::RADIUS_MD)
        .overflow_hidden()
        .when(!host.connected, |card| card.opacity(UNREACHABLE))
        .child(header);
    if after_row.is_none() {
        card = card.children(question.take());
    }
    if !host.connected {
        card = card.child(paragraph(
            format!("trash-unreachable-{id}"),
            "This host isn't reachable, so its trashed checkouts can't be checked or deleted.",
        ));
    }
    if let Some(Err(error)) = &host.listing {
        card = card.child(
            block(palette).child(HostSentence::new(format!("trash-read-error-{id}")).host(error)),
        );
    }
    if let Some(error) = &host.notice_error {
        card = card.child(
            div()
                .px(px(PAD.1))
                .my(px(12.))
                .text_color(theme::color(palette.danger_strong))
                .child(
                    HostSentence::new(format!("trash-notice-error-{id}"))
                        .text("Couldn't update Notifications: ")
                        .host(error),
                ),
        );
    }
    if let Some(listing) = listing {
        if listing::selection_size(listing) > listing::MAX_SELECTION {
            card = card.child(paragraph(
                format!("trash-over-limit-{id}"),
                "This host has more than 10,000 items in Trash, so bulk deletion isn't available here.",
            ));
        }
        for (index, (checkout, focus)) in
            listing.checkouts.iter().zip(&controls.entries).enumerate()
        {
            card = card.child(entry(host, checkout, focus, drawing, window, cx));
            if after_row == Some(index) {
                card = card.children(question.take());
            }
        }
        for (at, issue) in listing.issues.iter().enumerate() {
            card = card.child(issue_block(
                format!("trash-issue-{id}-{at}"),
                (!issue.path.is_empty()).then(|| HostText::from_host(issue.path.as_str())),
                None,
                &HostText::from_host(issue.message.as_str()),
                palette,
            ));
        }
        for (at, folder) in listing::folders(listing).iter().enumerate() {
            card = card.child(
                div()
                    .py(px(PAD.0))
                    .px(px(PAD.1))
                    .bg(theme::color(palette.bg_1))
                    .border_t_1()
                    .border_color(theme::color(palette.border))
                    .text_size(px(SMALL))
                    .text_color(theme::color(palette.fg_1))
                    .child(
                        HostSentence::new(format!("trash-folder-{id}-{at}"))
                            .text("On disk: ")
                            .mono(&HostText::from_host(folder.as_str())),
                    ),
            );
        }
    }
    for (at, notice) in host.notices.iter().enumerate() {
        card = card.child(notice_block(
            format!("trash-notice-{id}-{at}"),
            notice,
            palette,
        ));
    }
    card.into_any_element()
}

/// The dialog's own state for one host's card.
struct HostControls<'a> {
    /// The focus of its "Delete all on".
    delete: FocusHandle,
    /// The focus of each listed checkout's button, in the listing's order.
    entries: Vec<FocusHandle>,
    /// The host's question while it is open.
    asked: Option<&'a Asked>,
}

/// The band an open question is drawn in (`.checkout-trash-confirm`): 10 by 12 pixels of padding on the red-tinted
/// strip under a red rule.
fn band(palette: &Palette) -> gpui::Div {
    div()
        .py(px(PAD.0))
        .px(px(PAD.1))
        .bg(theme::color(palette.danger_bg_dim))
        .border_t_1()
        .border_color(theme::color(palette.danger))
}

/// Freeze the question and both answers with the targets. The band has no separate heading, so its
/// first line becomes the title. Mixed batches name unchecked entries below it. Delete permanently
/// takes initial focus for both per-host and global cleanup (R-YNKQ8).
fn confirmation(batches: &[Batch]) -> Question<Selection> {
    let targets = batches.iter().map(|batch| batch.target.clone()).collect();
    let listing::ConfirmationText { lines, help } = listing::confirmation_text(batches);
    let mut lines = lines.into_iter();
    // A batch always lists something, so there is a first line; the fallback names the band as the old one did.
    let title: Line = match lines.next() {
        Some(first) => first.into(),
        None => "Confirm permanent checkout deletion".into(),
    };
    let mut question = Question::new(
        title,
        Answer::new(
            "Delete permanently",
            // The short tooltip can cut off the verification caveat or the warning about lost work.
            HoverHelp::paragraphs(help),
            Tier::Danger,
        ),
        Selection::Bulk(targets),
    );
    for line in lines {
        question = question.line(line);
    }
    question.cancel_answer(cancel())
}

/// The harmless answer of every trash question.
fn cancel() -> Answer {
    Answer::new(
        "Cancel",
        HoverHelp::tooltip("Cancel without deleting anything"),
        Tier::Neutral,
    )
}

/// The question before deleting the one listed checkout `target` names on `host`, for a row's Delete or Retry and for
/// the notices panel's Retry now, which do the same irreversible thing and so ask alike (R-HVZFM, R-KJ5VF). Focus starts
/// on Cancel (R-4PAGG). `None` when the listing no longer has the checkout.
pub(super) fn entry_question(host: &HostSnapshot, target: Target) -> Option<Question<Selection>> {
    let [id] = target.ids.as_slice() else {
        return None;
    };
    let checkout = host
        .listed()?
        .checkouts
        .iter()
        .find(|entry| &entry.id == id)?;
    let title = HostSentence::new("trash-confirm-entry")
        .text("Permanently delete ")
        .host(&HostText::from_host(checkout.name.as_str()))
        .text(" on ")
        .host(&host.name)
        .text("?");
    Some(
        Question::new(
            title,
            Answer::new(
                "Delete permanently",
                HoverHelp::tooltip("Permanently delete this checkout"),
                Tier::Danger,
            ),
            Selection::Entry(target),
        )
        .line(
            HostSentence::new("trash-confirm-warning")
                .text("Uncommitted or unpushed work in this checkout will be permanently lost."),
        )
        .cancel_answer(cancel())
        .starts_on_cancel(),
    )
}

/// One archived checkout (`.checkout-trash-entry`) with its name, size or "Size unknown" and action on the
/// first line. Keep the failure visible while Retry awaits the host's answer. Below the action
/// are the repository and archive time, then whether removal runs or why it failed
/// and where the folder is on the host. Both times are to the minute in the viewer's local time.
///
/// A press counts only once the button has been presented available (R-G9KB0).
/// The settle pause or a re-read can end while the button has focus, and GPUI draws the newly available button in order
/// to dispatch the very key that would press it, before anyone has seen it change. The offer passed to
/// [`ActionFrame::capture`] is the availability, so each time the button becomes available it has to be presented
/// again.
fn entry(
    host: &HostSnapshot,
    checkout: &ArchivedCheckout,
    focus: &FocusHandle,
    drawing: &Drawing,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Drawing { zone, palette, .. } = *drawing;
    let key = format!("{}-{}", host.id, checkout.id);
    let name = HostText::from_host(checkout.name.as_str());
    let named = |words: &str, after: &str| {
        HostSentence::new(SharedString::from(format!("trash-entry-label-{key}")))
            .text(words.to_owned())
            .host(&name)
            .text(after.to_owned())
            .accessible_name()
    };
    let (label, accessible, help) = if checkout.removing {
        (
            "Removing…",
            named("Removing ", ""),
            "Removing: the host is freeing this folder's space",
        )
    } else if checkout.stuck.is_some() && host.in_flight_ids.contains(&checkout.id) {
        (
            "Retrying…",
            named("Retrying cleanup of ", ""),
            listing::RETRYING_HELP,
        )
    } else if checkout.stuck.is_some() {
        (
            "Retry",
            named("Retry cleanup of ", ""),
            "Try deleting this folder again (asks to confirm)",
        )
    } else {
        (
            "Delete",
            named("Delete ", " permanently"),
            "Permanently delete this folder (asks to confirm). Uncommitted or unpushed work in it will \
             be lost.",
        )
    };
    let id = SharedString::from(format!("trash-entry-delete-{key}"));
    let available = drawing.allowed.entry(host, &checkout.id);
    let frame =
        window.use_keyed_state((ElementId::from(id.clone()), "trash-delete"), cx, |_, _| {
            ActionFrame::default()
        });
    let target = frame.update(cx, |frame, _| {
        frame.capture(
            (host.id, host.incarnation, checkout.id.clone()),
            available,
            window,
        )
    });
    let action = Button::new(
        id,
        label,
        HoverHelp::tooltip(help).beside_list(false),
        Role::Button,
    )
    .tier(Tier::DangerOutline)
    .accessible_name(accessible)
    .on_click(drawing.handles.delete(target));
    let action = drawing.offered(action, focus, available, window);
    let heading = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_weight(FontWeight::BOLD)
                .child(HostSentence::new(format!("trash-entry-name-{key}")).mono(&name)),
        )
        // Always there, and the last known size stays while the host is read again: no size may move a row (`layout`).
        .child(
            div()
                .flex()
                .flex_none()
                .justify_end()
                .w(px(SIZE_WIDTH))
                .whitespace_nowrap()
                .when(checkout.bytes.is_none(), |slot| {
                    slot.text_color(theme::color(palette.fg_1))
                })
                .child(line(
                    format!("trash-entry-size-{key}"),
                    listing::space(checkout.bytes, checkout.bytes.is_none()),
                )),
        )
        .child(div().flex_none().child(action));
    let archived = match checkout.archived_at {
        Some(seconds) => HostSentence::new(format!("trash-entry-archived-{key}"))
            .text("Trashed ")
            .mono(&HostText::from_host(local_time::minute(seconds, zone))),
        None => {
            HostSentence::new(format!("trash-entry-archived-{key}")).text("Trashed time unknown")
        }
    };
    let meta = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .mt(px(4.))
        .text_size(px(SMALL))
        .text_color(theme::color(palette.fg_1))
        .child(branch(theme::color(palette.fg_1)))
        .child(
            HostSentence::new(format!("trash-entry-repository-{key}"))
                .host(&HostText::from_host(checkout.repository.as_str())),
        )
        .child(div().ml_auto().child(archived));
    // Bound each repeated row before layout probes shape the path (R-44AXK).
    // The frame and host card each have a one-pixel border on both sides.
    let entry_width = px(WIDTH - 4.) - metrics::DIALOG_PAD.1 * 2.;
    let mut drawn = div()
        .id(SharedString::from(format!("trash-entry-{key}")))
        .w(entry_width)
        .max_w_full()
        .flex_none()
        .flex()
        .flex_col()
        .py(px(PAD.0))
        .px(px(PAD.1))
        .border_t_1()
        .border_color(theme::color(palette.border))
        .child(heading)
        .child(meta);
    if checkout.removing {
        drawn = drawn.child(
            div()
                .mt(px(4.))
                .text_size(px(SMALL))
                .text_color(theme::color(palette.fg_1))
                .child(line(
                    format!("trash-entry-removing-{key}"),
                    "Deleting… Some files may already be gone.",
                )),
        );
    } else if let Some(stuck) = &checkout.stuck {
        drawn = drawn.child(
            block(palette)
                .child(
                    HostSentence::new(format!("trash-entry-stuck-{key}"))
                        .text("Could not free space · ")
                        .mono(&HostText::from_host(local_time::minute(stuck.at, zone))),
                )
                .child(
                    HostSentence::new(format!("trash-entry-stuck-reason-{key}"))
                        .host(&HostText::from_host(stuck.reason.as_str())),
                )
                .child(
                    folder_path(
                        format!("trash-entry-{key}"),
                        &HostText::from_host(checkout.path.as_str()),
                        |help| help.beside_list(false),
                    )
                    .mt(px(6.)),
                ),
        );
    }
    drawn.into_any_element()
}

/// Trash and the bell show the same folder, which can have a hidden name during removal.
/// Escape the path for display and copy the original spelling from the same frame.
pub(crate) fn folder_path(
    id: String,
    path: &HostText,
    place: impl FnOnce(HoverHelp) -> HoverHelp,
) -> gpui::Div {
    let copy = copy_button(
        format!("{id}-copy-path"),
        "Copy path",
        place(HoverHelp::tooltip("Copy the folder’s path on this host")),
        path.raw().to_owned(),
    )
    .compact();
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .flex_wrap()
        .child(
            // Both lists give the entry a fixed width. Even in the narrower
            // bell, the remaining 30% leaves 100 px for the gap and Copy path.
            div()
                .w(gpui::relative(0.7))
                .flex_none()
                .child(HostSentence::new(format!("{id}-path")).mono(path)),
        )
        .child(div().flex_none().child(copy))
}

/// A kept cleanup outcome, as an issue block: an answer that was not a cleanup report says first that some files may
/// already be gone.
fn notice_block(id: String, notice: &Notice, palette: &Palette) -> AnyElement {
    let lead = notice.unconfirmed.then_some(
        "Couldn't confirm whether deletion finished — some folders may already be gone. Rechecking Trash: ",
    );
    issue_block(id, notice.path.clone(), lead, &notice.message, palette)
}

/// An issue (`.checkout-trash-issue`): the folder it is about in the monospace face when there is one, then the
/// words, after `lead` when the app has something to say first.
fn issue_block(
    id: String,
    path: Option<HostText>,
    lead: Option<&'static str>,
    message: &HostText,
    palette: &Palette,
) -> AnyElement {
    let mut words = HostSentence::new(format!("{id}-message"));
    if let Some(lead) = lead {
        words = words.text(lead);
    }
    let path = path.map(|path| HostSentence::new(format!("{id}-path")).mono(&path));
    block(palette)
        .id(SharedString::from(id.clone()))
        .debug_selector(move || id.clone())
        .children(path)
        .child(words.host(message))
        .into_any_element()
}

/// The shared look of an issue (`.checkout-trash-issue`): the card's padding on the well, under a rule.
fn block(palette: &Palette) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .py(px(PAD.0))
        .px(px(PAD.1))
        .bg(theme::color(palette.bg_1))
        .border_t_1()
        .border_color(theme::color(palette.border))
}

/// A paragraph inside a host's card (`.checkout-trash-host > p`): inset to the card's padding.
fn paragraph(id: String, words: &'static str) -> impl IntoElement {
    div().px(px(PAD.1)).my(px(12.)).child(line(id, words))
}

/// A line of the app's own words that tests and assistive technology find by `id`.
fn line(id: impl Into<SharedString>, words: impl Into<SharedString>) -> impl IntoElement {
    let (id, words) = (id.into(), words.into());
    let selector = id.clone();
    div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .role(Role::Label)
        .aria_label(words.clone())
        .child(words)
}

/// The managed-checkout glyph before a repository (the old `BranchIcon`), in `ink`.
fn branch(ink: Hsla) -> gpui::Svg {
    svg()
        .path(Icon::Branch.path())
        .size(px(SMALL))
        .flex_none()
        .text_color(ink)
}
