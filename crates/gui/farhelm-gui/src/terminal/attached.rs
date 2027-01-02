//! One attached session terminal: the owner between a helm client terminal stream and the renderer.
//!
//! The attachment shows the terminal's output, takes focus and sends the program its keys. It handles paste,
//! committed text from the platform's text input, focus reports, scrollback, the local selection,
//! mouse reporting with the drag-copy notice for a drag the program kept without copying ("The drag-copy notice"
//! below), web links with a program's hyperlink's destination display, and the Mac's tunnel offer for a remote
//! host's loopback links ([`super::tunnels`]), the host-colored frame and the dimmed, inert presentation a status card
//! stands over ([`AttachedTerminal::set_inert`]), the reconnect card with its phase and attempt line and its
//! Reconnect now (below), and a pasted or dropped file or image. Its host path is typed or shown in
//! the attachments' strip over the bottom right (R-FSQB0, [`super::attachments`]). The session pane
//! ([`crate::session_pane`]) mounts one for the selected session.
//!
//! [`AttachedTerminal`] owns one stream ([`TerminalHandle`] and [`TerminalEvents`]) and the [`TerminalView`]s that show
//! it. Here's the TLDR of what it adds on top of the stream and the renderer, each a rule the old app or the GPUI
//! prototype learned the hard way:
//!
//! - Fit before attach. Ask for the measured size from the start (the prototype lost 9 of 12,000 lines to an eager
//!   80x24 attach followed by a resize). Later size changes go out as resizes, only when the size changes.
//!   If the program ended on its alternate screen, the supervisor keeps that screen's dimensions (R-7BF1B).
//!   The exit line's existing lift puts excess rows in reach of scrollback, even with no history. Left and Right,
//!   a horizontal wheel or Shift+wheel move the grid sideways under the same clip. The exit line stays put.
//! - Staged replay. Each attachment replays the whole screen and history from nothing, so its output goes into a fresh
//!   view kept off screen until the helm says the replay is complete; only then does it replace what is shown. A
//!   reconnect, a detach or a refusal therefore never replaces a shown screen with half a replay, and the last
//!   complete screen stays up while the stream is not live. The stream's own end of a replay that went quiet partway
//!   (its idle bound, the old app's rule; the helm client's "The catch-up's idle bound") is the one ending that shows
//!   what arrived as it is, a whole screen or not, and goes live: it is a stall, not a broken format. The other
//!   exception is a detach (a stall, say) during the first replay, with no earlier screen to keep: what arrived of it
//!   is shown, once it holds a whole screen, as the detached viewer's snapshot.
//! - Bounded delivery. Each GUI turn takes at most [`BATCH`] events from the stream, applies consecutive output as one
//!   batch (so a flood redraws once per turn, not once per message), and then yields to the executor, so a flood cannot
//!   hold the main thread and frames keep their turn.
//! - One status line, or the reconnect card. Whenever the stream is not live and not catching up, one line in the old
//!   app's red banner says why, with a Reconnect button where the stream waits for the user. A stream that keeps
//!   retrying says so on a calm card over the kept screen instead ("The reconnect card" below).
//!   Its owner can hold these back, with the exit line, while something else explains what is happening
//!   ([`AttachedTerminal::hold_notices`]).
//! - A protocol fault restarts the stream. A message the grid model refuses, or one the helm client could not decode,
//!   means the peer broke the format, so that attachment cannot go on; the owner closes its stream and, after a
//!   backoff, opens a fresh one, whose replay rebuilds the screen from nothing. Only a peer that keeps faulting ends on
//!   the red band ("Protocol faults" below).
//! - It retires with its UI session. A reset or a displacement retires the [`UiSession`] the owner was made for
//!   (R-PFA82); the owner then closes its stream, cancels its delivery and drops its
//!   views, so no reconnect worker or old screen outlives the session.
//!
//! The owner does not own the grid itself: each [`TerminalView`] owns its grid model, as the renderer's module explains,
//! and this module decides which view is shown and which one receives output.
//!
//! ## The reconnect card
//!
//! R-48MNQ governs what the card says and when it shows a spinner. A stream can keep
//! checking even when waiting alone won't help. The red band covers a stopped stream,
//! including a shell tab waiting for the user to retry (R-2VD3M). After that press a neutral
//! band names the wait while the old screen is still visible but takes no input (R-X2Z4P).
//!
//! - **When.** From the stream's `Reconnecting` until the attachment it comes back on has replayed and gone live
//!   ([`AttachedTerminal::reconnecting`]). The card stays through that catch-up, as the old one stayed until the replay
//!   was revealed: the kept screen is not live and takes no input until then. A protocol fault restarts the stream
//!   and keeps the card up through the restart's wait and catch-up ("Protocol faults" below). A detach that waits for
//!   the user, a refusal that stops retries, a close, or a protocol fault past the restarts' bound ends it.
//! - **Retry and scroll.** Reconnect now asks the stream to skip its backoff ([`AttachedTerminal::reconnect_now`]).
//!   After a brief delay the button keeps focus but says why it's unavailable. Only the button checks this so a host coming
//!   back can still trigger an immediate retry (R-CSP8M). The reason goes
//!   with the next attempt's result, an attachment included, since it may no longer be true. The last complete screen
//!   stays up beneath it. A pane too short for the card scrolls the card, as the old one scrolled: the wheel over it
//!   scrolls it, and so do Page Up, Page Down, Home and End while Reconnect now holds focus
//!   ([`crate::components::scroll_from_controls`]), as WebKit scrolled the old card around its focused button. Without
//!   the keys, Tab onto the button would scroll the explanation above it out of view with no way back from the keyboard.
//! - **The pointer.** The scrim around the card draws no hitbox, like the Delete scrim's: a press there still reaches
//!   the terminal, which takes focus as usual, and the wheel still scrolls its history, so the kept screen stays
//!   readable and nothing on its way out eats a click. The card itself takes the pointer, because it holds a button: a
//!   press on its words must not start a selection or a mouse report in the screen behind it, and its own wheel turns
//!   scroll the card. (The old overlay took every press across the whole pane; letting the scrim's through is the
//!   Delete scrim's rule, which this card shares the look of.)
//! - **Focus.** The card takes no focus by itself: a focused terminal keeps focus when it appears and when it goes, and
//!   stays home. Reconnect now is an ordinary button, tracked by the focus coordinator, drawn after the grid's area, so
//!   Tab's order runs through the terminal, then Reconnect now, then whatever follows the terminal. From a focused
//!   terminal, Tab is the program's (R-Y35VV), so the keyboard reaches the button from the controls around the
//!   terminal: Shift+Tab from the one after it. On a Mac with Keyboard navigation off, plain Tab skips Reconnect now
//!   (R-HHRNV).
//! - **Under the veil, and held.** An inert terminal draws no card: the status card standing over it (the unreachable
//!   host's) explains the pane, and a button there could still be reached with Tab. The owner's hold
//!   ([`AttachedTerminal::hold_notices`]) can hold back the card alone (the session pane does while its Restart of the
//!   session is pending) or with every other notice (while its Delete is). A recovery that begins under the card-only
//!   hold stays held after the hold lifts, until it ends or its first attempt fails: the helm answers a Restart before
//!   the stream reattaches, so a hold that ended with the answer would still show the card on almost every Restart.
//!
//! ### The phase line
//!
//! The latest report ([`Recovery`]) selects the phase line ([`chrome::reconnect_line`], R-X2Z4P).
//! The stream reports waits and attempts even for a lasting refusal (R-48MNQ).
//!
//! The seconds are the wait as it was scheduled, rounded to the nearest whole second (the old `Math.round`, so the
//! first rung's half second reads "1s"), and they do not count down. That is the old card's rule, kept on purpose: its
//! source says a per-second repaint of the overlay buys nothing a user is watching for, since the number's job is to
//! say "soon, and by itself". The line changes only when the stream reports a new wait or the start of an attempt, so
//! it needs no clock of its own. Reconnect now's brief delay can redraw the same line.
//!
//! The probing lines name no attempt, as the old ones did not (a number that keeps rising reads as escalating failure
//! rather than patience), though the stream keeps counting there. Through the catch-up of the attachment the stream
//! comes back on, the line keeps the attempt that attached, which still reads as in flight: the old card said the same
//! until the replay was revealed.
//!
//! ## Protocol faults
//!
//! The grid format's rule is that a receiver which refuses a message ends that attachment: the peer broke the format,
//! and nothing after it can be trusted to apply to the screen this side holds. The old app treated that ending as one
//! more transport loss (`streamFailed` in terminal.js at the reference commit): the terminal went onto its reconnect
//! ladder, a fresh attach replayed it from nothing, and the red "Terminal stream error" banner showed only where
//! recovery could not run. This owner does the same, as far as the stream lets it:
//!
//! - **The seam.** The stream cannot be told to drop its socket and reattach: its handle closes it or, from a stopped
//!   state, takes control, and nothing in between. So the owner closes the faulted stream and opens a new one through
//!   its opener ([`OpenStream`], which is reusable for this), the ordinary attach under the view's lease, at the size
//!   last fitted. Nothing the old stream had queued is applied: delivery goes on only while the owner holds a stream's
//!   handle, and the fault drops it.
//! - **The screen.** The last complete screen stays up, the half-applied replay or the faulted live screen's update
//!   goes, and the restart's replay is staged off screen and replaces the kept screen only once complete, as for any
//!   reattach. Nothing is live in between, so no input goes anywhere.
//! - **The card.** The reconnect card shows from the fault until the restart's replay goes live, with the phase line
//!   counting the restarts on the stream ladder's rungs (R-X2Z4P). Reconnect now skips the wait.
//! - **The bound.** Consecutive faults wait the ladder's six active retries in turn, 0.5, 1, 2, 4, 8 and 15 s, and the
//!   seventh shows the red band, "Terminal stream error: …" with the model's own words (or "an undecodable message"
//!   when the helm client could not decode one, R-6TMK4), and Reconnect, which opens a fresh stream at once and counts
//!   again from the first rung. There is no probing phase as for a lost network: a peer that breaks the format on
//!   every replay does not get better with time (a judgment, not a measurement).
//! - **When the count starts over.** Once a restart has stayed live for [`FAULTS_FORGOTTEN_AFTER`] with no fault, or
//!   on the user's Reconnect. A drop the stream recovers from meanwhile does not stop that clock, but its reattach
//!   going live starts it again.
//!
//! The restart's own outages are the stream's: a restart whose socket drops climbs the stream's ladder, numbered
//! afresh from its first attempt, and a restart that is refused or detached for good shows that band.
//!
//! ## The drag-copy notice
//!
//! R-5QGED: "When a plain drag goes to a program under mouse reporting and no OSC 52 write follows, a notice says the
//! program handles selection itself". What it says, where it sits and what it draws are [`super::drag_notice`]'s; when
//! it shows and goes is this owner's, ported from the old `terminal.js` driver and `copy-on-select.js`
//! (`dragMayHaveCopiedNothing`) at the reference commit:
//!
//! - **Which drags.** A primary press the program's mouse reporting took (mouse reporting on at the press, the forcing
//!   modifier not held, not a press on a web link Farhelm withholds from the program), released at least
//!   [`super::drag_notice::DRAG_THRESHOLD`] pixels from where it went down, with no program clipboard write since the
//!   press, and no other mouse press or non-left release in between (R-DVRZ1). A forced press never counts, even one
//!   that selected nothing: telling that user to hold the key they are holding would be wrong. A press on the scrollbar
//!   is the bar's and never reaches the press handler.
//! - **The grace window.** The notice opens [`super::drag_notice::GRACE`] after the release unless a program
//!   clipboard write (either target, a primary-selection write included) or another press in this terminal came first,
//!   or the terminal stopped taking input, even if it takes input again by then.
//!   Writes are counted as output applies them, so a write that arrives between press and release suppresses the notice
//!   too. A key press in that time doesn't, nor a click elsewhere in the window: a user who presses the copy key right
//!   after the drag is the one who needs the notice, so whether they have moved on is judged only from the window's end
//!   (R-5QGED). The notice is dropped, not delayed, when at that moment this terminal isn't on screen, a dialog or menu
//!   holds the keyboard, or this terminal's link destination display is open: the notice lets the pointer through, so
//!   drawn over the display it would hide the target a click on the link then opens, and the display's coverage check
//!   counts only hitboxes that block the pointer.
//! - **Where.** A non-focusing popover that lets the pointer through (`layers::Popover::passes_pointer`), on a
//!   zero-size anchor this owner draws at the release point, placed by [`super::drag_notice::place`] from the pane's
//!   bounds in this frame (read from an anchor the pane draws, as the layer manager places the notice) and the row
//!   height this owner sets as it renders that frame. It takes no focus and no pointer but on its ×.
//! - **Until.** [`super::drag_notice::SHOWN_FOR`], its ×, or the next press in this terminal, any button, the
//!   scrollbar's included (the grid's area sees it in its capture phase, before the bar or the program does): R-CVZHA's
//!   list. Going inert or retiring puts it away too, and so do the layer manager's own closes (the anchor no longer
//!   drawn because the pane is hidden, a reset); a notice the layer manager closed does not come back. Escape never
//!   closes it: the layer manager passes over a popover that lets the pointer through when Escape or a dismissible
//!   veil looks for the layer the user is answering, so Escape goes on to whatever would get it without the notice,
//!   and R-CVZHA's list of closers has no Escape.
//! - **Wording.** The agent terminal names the session's own copy key where its kind has one
//!   ([`super::drag_notice::copy_hint`], by the row's recorded agent kind); a tab runs a shell, whatever the session's
//!   agent is, and gets the generic advice, as in the old app.
//!
//! NOTE: Where this notice differs from the old one is listed in the terminal's parity notes,
//! `docs/gpui/parity/terminal.md`, "Deviations from the old app".
//!
//! ## Input
//!
//! The grid's area (the pane below its status line) is one focusable element in [`actions::TERMINAL_CONTEXT`], tracked
//! through the focus coordinator as an element a press focuses ([`OnPress::Focus`]); the session view makes it home and
//! hands it focus through [`focus::choose_terminal`] and its siblings, with [`AttachedTerminal::focus_handle`]. Keys
//! reach its listener only after the keymap has had them, so a key some binding takes (an app shortcut that has its
//! feature) never gets here. For every key that does, [`TerminalComposition::key`] asks the keymap whose it is
//! ([`actions::terminal_key_owner`]). It shares the input method's state with [`TerminalInputHandler`] through
//! the handler's weak reference to the view.
//! The opening tab uses the same mapping and hands the composition to this terminal on first delivery (R-8E0C9).
//!
//! - An app shortcut whose feature has no binding yet is dropped, press and repeats alike. It is Farhelm's, so it
//!   must not reach the program in the meantime either.
//! - The terminal's own commands have their actions, whose bindings take their keys before this listener sees them:
//!   paste ([`actions::Paste`], [`AttachedTerminal::paste`]) and paste via file upload
//!   ([`actions::PasteViaFileUpload`]), the page keys, Shift+PageUp and Shift+PageDown
//!   ([`actions::ScrollTerminalPageUp`] and its sibling), Copy ([`actions::CopyTerminalSelection`], R-8NRAE),
//!   and on a Mac Cmd+A ([`actions::SelectAllInTerminal`]). Should one of their keys reach the
//!   listener anyway it is dropped rather than sent, so a program never learns to depend on getting it.
//! - Every other key is the running program's. `farhelm-input-mapping`'s `map_key` decides what it means (the supervisor
//!   encodes the bytes). A key it sends as a key goes out as one, and the listener stops it there. A key it leaves to
//!   text input (a Shift letter, a space, an Option character, a dead key, a key typed while an input method composes)
//!   keeps propagating, so GPUI hands it to the platform's text input, which commits whatever text it makes through the
//!   terminal's input handler (the `EntityInputHandler` impl below): the character, a Mac dead key's `é` once the
//!   letter follows, an input method's string. That text goes to the program once, as typed text. This is the old
//!   app's split too, where the browser's hidden input element supplied the text. A paging decision (Shift+PageUp or
//!   Shift+PageDown with Ctrl, Alt or Cmd also held, which the keymap does not bind) pages the history, as the bindings
//!   do, and sends nothing. Held keys repeat to the program, as in any terminal: the keystroke interceptor
//!   stops a held app shortcut's repeats (`actions::ONCE_PER_PRESS`) and those of a key first pressed elsewhere
//!   (R-TJPYT) before they get here, and `map_key` holds back nothing else.
//!
//! NOTE: On Linux a key's text reaches text input only when at most Shift is held (GPUI's Linux rule, on Wayland and
//! X11 alike), so a key the mapping leaves to text input with Ctrl+Alt held, or a keypad key with Alt, types nothing
//! there. The old app never had a Linux window to compare with; the gap is recorded, not built around.
//!
//! An input method's composition in progress (marked text) is not shown at the cursor, and its candidate window sits
//! wherever the platform puts it for a field it cannot locate, as in the old app: input method work stays at what
//! GPUI gives (decided by the maintainer on 2026-11-12). Shift+Enter is a key the mapping sends, so it still reaches
//! the program as one write. The keymap's once-per-press guard cannot see a composition (actions.rs says why); a
//! listed shortcut typed mid-composition still runs, which is recorded, not built around.
//!
//! When the program asks for focus reports (mode 1004), it is told when the terminal gains or loses focus, and the
//! current state when it starts asking or a new attachment goes live ([`AttachedTerminal::report_focus`]).
//!
//! Input goes out only while the terminal is live ([`AttachedTerminal::is_live`]): never while it catches up on a
//! replay, reconnects, restarts after a protocol fault, waits detached, refused or on a stream error, or once retired.
//! Keys typed then are dropped, not kept for later, as the helm client drops input for a stream that is not attached.
//! Each group of input is stamped with the attachment it was typed for, so the helm client never writes it to a later
//! one. Stamps are counted per stream, so a paste still reading the clipboard when a fault closes the stream is
//! dropped rather than stamped into the restart's.
//!
//! The cursor blinks on the ticker ([`ticker::blink`]) only while the terminal has focus in an active window and is
//! live, and is drawn outlined otherwise. Blinking only while focused is the old app's rule. Drawing the outline in an
//! inactive window is new: the old app kept a focused terminal's filled cursor there and froze its blink, possibly in
//! the hidden half. A cursor the program asked to stay steady never blinks, and under reduced motion none does.

#[cfg(test)]
pub(super) mod tests;

use std::cell::Cell;
use std::future::Future;
use std::ops::Range;
use std::pin::Pin;
use std::rc::Rc;
use std::task::Poll;
use std::time::Duration;

use farhelm_grid_model::{
    ExitState, GridOutput, LinkKind, Position, ReadingPlace, Selection, SelectionMode,
    TerminalLink, web_target,
};
use farhelm_helm_client::terminal::{
    Attachment, AttachmentLease, ReconnectStatus, StreamState, TerminalAttach, TerminalEvent,
    TerminalEvents, TerminalHandle,
};
use farhelm_input_mapping::pointer::{
    Geometry, MouseDeduper, WheelAccumulator, WheelUnit, mode_reports, wheel_goes_to_program,
    wheel_pixels,
};
use farhelm_input_mapping::{
    Composition, Decision, KeyDown, NativeIdentity, NativeKey, Platform, Route, committed_text,
    map_key, pasted_text,
};
use farhelm_proto::grid::{GridInput, MouseEventKind, MouseMode, TerminalState};
use farhelm_proto::host_appearance::HostColor;
use farhelm_proto::ui_channel::{PREFERENCES_KEY, Preferences, SessionRow};
use farhelm_proto::{DetachCode, SessionStatus, StreamKind};
use gpui::{
    AnyElement, AnyView, App, AppContext as _, Bounds, ClipboardItem, Context, DispatchPhase,
    ElementInputHandler, Entity, EntityInputHandler, ExternalPaths, FocusHandle, HoverListenerMode,
    InteractiveElement, IntoElement, KeyDownEvent, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, NativeKeyIdentity, ParentElement, Pixels, Point, Render,
    ScrollDelta, ScrollEvent, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Task, UTF16Selection, WeakEntity, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};

use super::attachments::{self, Attachments, Offered, Paste, Unready, UploadTarget, Uploaded};
use super::disclosure::{self, Hidden};
use super::files::{ClickAction, FileDisclosureView, FileLinks, LinkRange, StatusShown};
use super::tunnels::{self, TunnelPill, Tunnels};
use super::{CellMetrics, CursorPhase, SelectionModifier, TerminalView, style};
use crate::actions::{self, KeyOwner};
use crate::assets::TERMINAL_FONT;
use crate::components::{
    self, Banner, HoverHelp, Role, SCROLLBAR_WIDTH, Scrollbar, ScrollbarEvent, Spinner,
};
use crate::focus::{self, Mark, OnPress};
use crate::host_text::HostSentence;
// What the tests' `use super::*` still finds here, though the code that used them moved to `super::chrome`.
#[cfg(test)]
use crate::host_text::HostText;
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::render_count;
use crate::session::{self, UiSession};
use crate::voice::controller::Withheld;
use crate::voice::files::{Stopped, Undelivered};
use crate::voice::overlay::Refusal;
use crate::voice::recordings::{self, RecordingId};
use crate::{theme, ticker};
#[cfg(test)]
use farhelm_helm_client::terminal::{ReconnectPhase, TerminalLadder};

/// The most stream events one GUI turn takes before it yields. The prototype's bound (eight messages, at most 2 MiB);
/// the byte half is gone because the helm client hands over decoded messages, but each one came from a frame of at
/// most 1 MiB, so a turn still handles a bounded amount of output.
pub(crate) const BATCH: usize = 8;

/// Padding between the pane's edge and the grid: the old `.terminal`'s 4 pixels plus the `.grid-terminal`'s 4 inside
/// it, at the reference commit.
const PANE_PADDING: f32 = 8.;

/// How long the scrollbar stays shown after a scroll once the pointer is off the terminal (`SCROLLBAR_FADE_MS` in
/// grid-terminal.js, which faded it out over that time instead; see the scrollbar component on why there is no fade).
const SCROLLBAR_HOLD: Duration = Duration::from_millis(800);

/// The scrollbar's hover help. The old bar had none; the component layer gives every control one.
const SCROLLBAR_HELP: &str = "Drag to scroll back through the terminal's history";

/// The largest grid in either direction the format allows (`MAX_DIMENSION` in grid-terminal.js).
const MAX_DIMENSION: f32 = 1000.;

/// The old app's catch-up placeholder (`CONNECTING_TEXT` in terminal.js at the reference commit): plain and
/// unalarming, because every attach passes through it.
pub(crate) const CONNECTING_TEXT: &str = "Connecting — catching up on this terminal's history…";

/// A listed shell still drops input until replay finishes, including when opened again with no screen yet.
const SHELL_CONNECTING_TEXT: &str =
    "Connecting to the terminal… Anything you type before it’s ready is discarded.";

/// The manual retry's progress, distinct from both the stopped stream and automatic recovery.
const MANUAL_RECONNECT_ID: &str = "terminal-manual-reconnect";
const MANUAL_RECONNECT_TEXT: &str = "Reconnecting…";

/// The placeholder's text size and padding: `.terminal-connecting`'s `font-size: 14px` and `padding: 2em`.
const PLACEHOLDER_TEXT: f32 = 14.;
const PLACEHOLDER_PADDING: f32 = 28.;

// The stream notices every main surface shares (the red band, the reconnect card, the hold, the fault ladder, the host
// frame and the inert veil) live in `super::chrome`; their names stay importable from here, where they began.
pub(crate) use super::chrome::{FAULTS_FORGOTTEN_AFTER, STATUS_BANNER_ID};
pub use super::chrome::{Hold, NoticeHold, StatusLine};
// The ids and words the terminal's tests (and the session view's) find its notices by.
use super::chrome::{self, Recovery, host_frame, inert_scrim};
#[cfg(test)]
pub(crate) use super::chrome::{
    HOST_FRAME_ID, INERT_SCRIM_ID, RECONNECT_CARD_ID, RECONNECT_EXPLANATION,
    RECONNECT_EXPLANATION_ID, RECONNECT_LINE_ID, RECONNECT_NOW_ID, RECONNECT_REASON_ID,
    RECONNECTING_TEXT, STATUS_RECONNECT_ID, reconnect_line,
};

/// Which terminal an owner attaches: the session's agent terminal or one of its tabs, under the session view's lease.
#[derive(Clone, Debug)]
pub struct TerminalTarget {
    /// The session's served id, as the sessions collection keys it.
    pub session: String,
    /// `None` for the agent terminal, otherwise exactly that tab.
    pub tab: Option<String>,
    /// The session view's lease, shared by its agent terminal and tabs (see [`AttachmentLease`]).
    pub lease: AttachmentLease,
}

/// Keep the run beside the coordinates because the passage alone cannot identify it (R-SA04J).
#[derive(Clone, Copy)]
pub(crate) struct SavedPlace {
    place: ReadingPlace,
    agent_generation: Option<i64>,
}

impl SavedPlace {
    /// Keep the run with the place even while a history resend is in progress.
    fn capture(view: &TerminalView) -> Option<Self> {
        Some(Self {
            place: view.reading_place()?,
            agent_generation: view.agent_generation,
        })
    }

    /// The main terminal needs two known, equal runs. A shell tab is
    /// independent of Restart and has no run number (R-SA04J).
    fn restore(self, target: &TerminalTarget, view: &TerminalView) -> Option<ReadingPlace> {
        let same_run =
            self.agent_generation.is_some() && self.agent_generation == view.agent_generation;
        // While catching up, the sender can evict an owed prefix and
        // start over with a longer history. Don't reclaim a row that
        // was already on screen at attach. The model checks the latest
        // boundary and clamps to the oldest remaining line.
        ((target.tab.is_some() || same_run) && self.place.in_history(view.attach_origin))
            .then_some(self.place)
    }
}

/// Opens a stream once the owner knows its size. The app passes its UI session's [`UiSession::terminal_opener`],
/// which opens nothing once the session is retired; tests pass one that hands out a fake terminal's handle and feed.
///
/// Called once when the terminal is first fitted, and again only to replace a stream the owner closed over a protocol
/// fault (see "Protocol faults" in the module docs): a stream reconnects by itself, and the status line's Reconnect
/// after a stop goes through the same stream. The owner closes the old stream before it opens the next, so it never
/// holds two live streams under one lease.
pub type OpenStream = Box<dyn FnMut(TerminalAttach) -> (TerminalHandle, TerminalEvents)>;

/// What a remembered shell tab's first attach proved. Restore waits through a transient reconnect and falls back
/// only on a definitive tab refusal before an attachment starts.
pub(super) enum InitialTabAttach {
    Pending,
    Refused,
    Settled,
}

/// Told the pane's size each time the terminal is drawn and measures it (see [`AttachedTerminal::on_measured`]): the
/// session view's terminal set hands it on to the terminals it is not drawing.
pub type Measured = Rc<dyn Fn(Bounds<Pixels>, f32, &mut App)>;

/// The terminal as it was when the user sent a recording, compared with how it is once the upload lands (R-D30DP).
/// Losing the destination rules out even a paste. Typing or opening a dialog only rules out Enter. All three counts
/// survive a change back before the upload completes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VoiceGuard {
    destination: u64,
    input: u64,
    window: gpui::AnyWindowHandle,
    layer: Option<LayerId>,
    /// Whether Enter is still allowed as far as single looks can tell: no open dialog or composed text at Send, and no
    /// composed text at the handover for upload ([`AttachedTerminal::voice_attach`]). Unlike the counts, it can change
    /// after Send, but only to `false`.
    can_submit: bool,
}

/// The owner of one attached terminal. See the module docs.
pub struct AttachedTerminal {
    /// Fixed for the view's whole lifetime, including reconnects. A replacement gets a new view.
    agent_instance: Option<String>,
    target: TerminalTarget,
    /// The shell tab's display name at the time input fails. Its row can disappear before the user
    /// reads the warning. The main terminal has no numbered tab.
    pub(super) tab_label: Option<String>,
    /// A stream restart can reuse the old attachment number. Count interruptions here across streams.
    voice_destination: u64,
    user_inputs: u64,
    _selection: Subscription,
    /// Holds back as much of the notices as it says; `None` holds nothing.
    hold: Option<NoticeHold>,
    metrics: CellMetrics,
    /// Opens the first stream and each restart after a protocol fault. Dropped on retirement so a late fit or a
    /// restart's wait cannot open one.
    opener: Option<OpenStream>,
    /// The current stream's handle. `None` before the first fit, and after a protocol fault closed the stream until
    /// the restart (or the user's Reconnect) opens the next.
    handle: Option<TerminalHandle>,
    /// The delivery loop, which owns the stream's event feed. Dropping it cancels delivery and ends the stream. It
    /// delivers only while `handle` is set: a protocol fault drops the handle inside the loop's own delivery, so
    /// `deliver` returns false and the loop ends in that same turn, before any restart can open the next stream. The
    /// next open replaces the finished task.
    pump: Option<Task<()>>,
    /// Protocol faults since the count last started over ([`FAULTS_FORGOTTEN_AFTER`] after a restart went live, or the
    /// user's Reconnect), which picks the next restart's rung and, past the last rung, the red band.
    faults: u32,
    /// The wait before restarting a stream closed over a protocol fault; firing opens the next stream.
    restart: Option<ticker::Deadline>,
    /// Forgets the fault count [`FAULTS_FORGOTTEN_AFTER`] after a restart's replay went live; cancelled by the next
    /// fault.
    forget_faults: Option<ticker::Deadline>,
    /// The stream state last delivered.
    stream: StreamState,
    /// A recovery and a complete replay can arrive in one batch, even before the open
    /// reply names this tab. The set must still know the first attempt ended (R-8E0C9).
    first_attempt: bool,
    /// The stream's latest report while retrying a drop or refusal. Set by each
    /// `Reconnecting`, kept through the catch-up of the attachment it comes back on, and cleared once that attachment
    /// goes live or the stream moves to any state but those two. Whether it is `Some` decides the reconnect card
    /// ([`AttachedTerminal::reconnecting`]); `stream` alone cannot, because it reads `Attached` during that catch-up
    /// exactly as during a first attach's. What it holds is what the card's phase and reason lines say, which is why it
    /// is kept rather than read from `stream`.
    recovery: Option<Recovery>,
    /// Whether the current recovery began while the owner held the reconnect card back for its own request (a
    /// Restart), and so stays held after that request is answered. The helm answers a Restart while the stream is
    /// still waiting to reattach, so holding the card only until the answer would show it on nearly every Restart.
    /// Released when the recovery ends, or when an attempt fails (the ladder schedules a second, or a reattach that
    /// attached drops before it goes live): a reattach that fails is real news the user must see. This assumes the
    /// Restart's detach reaches the window before the helm's answer, which it does because the supervisor detaches the
    /// viewer before it relaunches and answers after; if they ever crossed, the hold would already be gone when the
    /// recovery began, and the card would show for the first wait.
    recovery_held: bool,
    /// The view on screen: the last attachment whose replay completed, or the first attachment's cut-off replay that a
    /// detach made the snapshot (see `stream_changed`).
    committed: Option<Entity<TerminalView>>,
    /// The current attachment's view while its replay is still arriving. Never drawn.
    staging: Option<Entity<TerminalView>>,
    /// Whether `committed` belongs to the live attachment, so output goes to it rather than being dropped.
    live: bool,
    /// The status line once protocol faults ran past the restarts' bound. While set there is no stream, nothing is
    /// delivered and nothing restarts by itself; the user's Reconnect clears it and opens a fresh stream.
    fault: Option<SharedString>,
    /// The grid size last fitted, which the stream was opened at or last resized to.
    fit: Option<(u16, u16)>,
    /// Whether a resize went out since the current attach began: its first screen can then still show the size the
    /// attach asked for, and the resize already on its way corrects it, so `output` must not ask again. Cleared when
    /// the attach ends (a dropped link, a detach notice or a refusal), so every attach gets its own one correction.
    resized_since_attach: bool,
    /// The display's scale at the last fit, which the exit line's placement needs to know the grid's cell.
    scale: Option<f32>,
    /// Room for the grid and exit line, measured separately from the fit. The fit ignores
    /// the status line and uses reference cells that can differ from the ones drawn.
    room: Option<gpui::Size<Pixels>>,
    /// Where the grid's area (inside the padding, below the status line) sits in the window, measured with `room`:
    /// where a wheel event's position is turned into a cell.
    grid_origin: Option<Point<Pixels>>,
    /// The part of a line the wheel has gathered toward the program's next wheel report, per terminal.
    program_wheel: WheelAccumulator,
    /// Whether the pointer is over the grid's area, which shows the scrollbar (when there is history to scroll).
    pointer_over: bool,
    /// Keeps the scrollbar shown for [`SCROLLBAR_HOLD`] after the last scroll; it clears itself when it fires.
    scrollbar_hold: Option<ticker::Deadline>,
    /// The local selection being dragged, from its press to its release.
    select: Option<SelectGesture>,
    /// A primary press on a link, until its release decides whether it was a click.
    link_press: Option<LinkPress>,
    /// A press on the attachment messages, of any button, until the pointer shows whether it is a click or a drag
    /// ([`AttachedTerminal::strip_press_moved`]).
    strip_press: Option<MouseDownEvent>,
    /// True until the first draw and again after [`AttachedTerminal::tab_hidden`]. Even a terminal nobody has
    /// seen yet can have a live stream and an upload left over from the last visit (R-FSQB0).
    hidden: bool,
    /// Where the pointer last rested over the grid (window coordinates), by which a destination display is anchored.
    hover_point: Option<Point<Pixels>>,
    /// The destination display of the program hyperlink the pointer rests on, and the anchor it is drawn by.
    disclosure: Option<Disclosure>,
    /// The anchor the current display is drawn by, built as the owner draws.
    disclosure_anchor: Option<Anchor>,
    /// How many displays this terminal has opened, which numbers the next.
    disclosure_count: u64,
    /// The drag-copy notice: the drag that may raise it, its grace window and the notice shown (see "The drag-copy
    /// notice" in the module docs).
    drag_notice: DragNotice,
    /// The link panel's visibility at capture, before the press can put it away, handed to [`LinkPress`] in the
    /// bubble phase. `None` means capture had no link to check.
    press_visibility: Option<Result<(), Hidden>>,
    /// The explanation of a refused link click, shown at the top of the terminal until the next press there.
    refusal: Option<SharedString>,
    /// Suppress the destination panel until the pointer reaches a new cell, so the hover does not immediately
    /// reopen over the refusal. An adjacent cell of the same link is enough to hover again. Also set when the panel
    /// opened over the resting pointer itself ([`AttachedTerminal::display_covers_pointer`]), so it does not close and
    /// reopen forever; with no panel shown, a click on its link is refused, unless the panel was a file over the
    /// download limit's ([`HeldBackFile::refusal`]). For a held-back file panel, output that puts another link under
    /// the resting pointer also ends the wait ([`AttachedTerminal::held_back_file`]). Set only by
    /// [`AttachedTerminal::hold_back`].
    refusal_waits_for_hover: bool,
    /// Where the link goes whose panel was too large for the window when this hold began, or `None` for a hold with
    /// another cause. No panel is open during a hold, so this is what lets a click on that link still advise a larger
    /// window ([`AttachedTerminal::click_visibility`]). It names the destination because output can put another link
    /// under the resting pointer while the hold lasts. The destination alone, since that is most of what makes a panel
    /// large. A program that rewrites only the link's text can take away a warning that added to the height, so the
    /// advice can outlast a panel that would now fit. Rewritten as each hold begins and read only during one, so nothing
    /// clears it.
    held_back_too_large: Option<String>,
    /// The file disclosure held back after a refusal or because it painted over its own pointer.
    /// Retain its identity after the layer and host check are dropped, for two jobs that
    /// differ by file: for any held-back file, `render` ends the hold when output replaces the path under the resting
    /// pointer, so the new path gets its own check; only for a downloadable one may a click on that path explain why
    /// it cannot transfer the file ([`HeldBackFile`]).
    held_back_file: Option<HeldBackFile>,
    /// The line stays above approvals as long as the pointer is still on the refused link, even if moving within
    /// the span has already restarted the disclosure.
    refusal_target: Option<RefusalTarget>,
    /// The explanation's line, and its display-only copy over the approval cards while raised
    /// ([`super::disclosure::RefusalLine`]).
    refusal_line: super::disclosure::RefusalLine,
    /// The session's tunnels: what the destination display offers for a remote host's loopback link, and what a
    /// Cmd-click opens through ([`super::tunnels`]). One per session: a tab shares its agent terminal's
    /// ([`AttachedTerminal::sharing`]).
    tunnels: Entity<Tunnels>,
    /// The terminal's file links: the host check behind a hovered printed path, whose ready answer the file
    /// disclosure snapshots when it opens ([`super::files`]).
    files: Entity<FileLinks>,
    /// Redraws the terminal when a file check answers, since a printed path shows the pointing hand only then.
    _files: Subscription,
    /// Puts a refused click's explanation away when the file status line shows something newer
    /// ([`AttachedTerminal::file_status_shown`]).
    _file_status: Subscription,
    /// The upload queue for this session and tab. A returning view can take it over before the last frame
    /// releases this one, so only the currently attached view may act on it (R-6YTCT).
    attachments: Entity<Attachments>,
    /// Redraws the terminal when its attachment lines change and handles each finished upload
    /// ([`AttachedTerminal::attachment_uploaded`]).
    _attachments: [Subscription; 2],
    /// The platform the tunnel offer, a file display's opening hint and a file click's opening modifier are decided
    /// for: this one, except in tests, which decide them for either platform on any machine
    /// ([`AttachedTerminal::set_platform`]).
    platform: Platform,
    /// The buttons held in a press the program's mouse reporting took, as a bit per button (1 left, 2 middle, 4
    /// right); 0 while none is. Moves and releases go to the program until the last of them comes up.
    reporting: u8,
    /// The last mouse report sent, so motion within one cell is not reported again (the format leaves that to the
    /// client). Forgotten with each new attachment.
    mouse_dedupe: MouseDeduper,
    retired: bool,
    /// The pane's focus: a tab stop, which a press on the pane focuses. Lives as long as the owner, so the session
    /// view can name it as home across redraws.
    focus: FocusHandle,
    /// The attachment the stream last announced, which input is stamped with. Output, and so liveness, is always the
    /// latest announced attachment's, so this is the attachment the screen shows whenever the terminal is live.
    attachment: Option<Attachment>,
    /// The pending dead key and marked range. Forgotten on blur so a key pressed before focus moved away cannot
    /// change a key pressed after it came back.
    pub(super) composition: TerminalComposition,
    /// The focus state last reported to the program (mode 1004), for the attachment that is live now; `None` when
    /// nothing has been reported to it, or it is not asking for reports. See [`AttachedTerminal::report_focus`].
    reported_focus: Option<bool>,
    /// Whether the pane holds focus in a window the platform says is active, as last seen while drawing or when the
    /// window's activation changed ([`AttachedTerminal::window_focus`]). Kept so that a report due without a frame (a
    /// program that starts asking, a reconnect going live, while the window is hidden and draws nothing) can still be
    /// sent at once. A focus move asks for a frame, so in an active window this can lag one by a frame (a program that
    /// starts asking in that gap hears the old state, then the correction); in an inactive window, and in a terminal
    /// out of view, it is false wherever focus sits.
    window_focus: bool,
    /// The cursor blink's ticks, held while the cursor blinks (see the module docs, "Input").
    blink: Option<ticker::Blinking>,
    /// The latest paste still waiting for the clipboard, which holds the one before it (see
    /// [`AttachedTerminal::paste`]). Dropped on retirement, which cancels every waiting paste.
    paste: Option<Task<()>>,
    /// The input handler GPUI is given each frame ([`TerminalInputHandler`]), made once so its identity is stable.
    text_input: Entity<TerminalInputHandler>,
    /// Reports focus to the program when the window's activation changes, at the moment it changes (see
    /// [`AttachedTerminal::report_focus`]). Set up on the first render, which is where the owner first has its window.
    activation: Option<Subscription>,
    _session: [Subscription; 3],
    /// Whether the terminal is drawn dimmed and takes no input and no focus ([`AttachedTerminal::set_inert`]): set by
    /// the session view while a status card stands over the terminal, as the unreachable-host card does.
    inert: bool,
    /// The reconnect card's spinner, held exactly while drawn in an active window, and worked out at the top
    /// of each frame, as the session pane works out its own: what decides it (the stream, the hold, the window's
    /// activation) redraws the terminal when it changes.
    spinner: Option<Spinner>,
    /// The one redraw that can change Reconnect now while the stream is quiet (R-CSP8M).
    reconnect_busy: Option<ticker::Deadline>,
    /// The reconnect card's scroll position, for a pane too short to show the whole card. Kept on the owner so it
    /// survives redraws, and made anew as each outage begins, so every card starts at its top.
    card_scroll: ScrollHandle,
    /// The host identity color the thin frame around the terminal is drawn in, while the shared **Color terminal
    /// frames by host** preference is on; `None` while it is off or the session's host is not known. Kept by the store
    /// observer ([`AttachedTerminal::follow_store`]), which redraws only when it changes, so the terminal is not redrawn
    /// on every push.
    frame: Option<HostColor>,
    /// Redraws the terminal when its tunnels change, since it draws their failure notice.
    _tunnels: Subscription,
    /// Redraws the bar of a recording kept at this session.
    _kept: Option<Subscription>,
    /// Follows the pushed state ([`AttachedTerminal::follow_store`]): reads the session's tunnels when they are due, and
    /// keeps the frame's color, as the terminal is made and whenever the store changes.
    _tunnel_reads: session::ObservingCurrent,
    /// Follows text size steps this client has sent and the helm has not answered yet ([`super::text_size`]).
    _size_steps: Subscription,
    /// Told the pane's size whenever this terminal is drawn and measures it ([`AttachedTerminal::on_measured`]).
    measured: Option<Measured>,
    /// The text size the terminal is drawn at: the size current when it was made, then each size
    /// [`AttachedTerminal::follow_text_size`] took on. The maker measures the metrics it passes in at that same current
    /// size (the session pane does); a terminal handed metrics for another size would keep them until the size moves.
    text_size: super::TextSize,
    /// How many delivery turns ran, and how many times output was applied to a view, so tests can check the per-turn
    /// bound and that consecutive output is applied as one batch.
    #[cfg(test)]
    turns: usize,
    #[cfg(test)]
    applies: usize,
}

impl AttachedTerminal {
    /// An owner for `target`, made for `session`, that opens its stream through `open` once it has been drawn and
    /// measured. An owner made for a session that is already retired starts retired and never opens a stream.
    pub fn new(
        session: &Entity<UiSession>,
        target: TerminalTarget,
        metrics: CellMetrics,
        open: OpenStream,
        cx: &mut Context<Self>,
    ) -> Self {
        let takes_carried = target.tab.is_none();
        Self::sharing(session, target, metrics, open, None, takes_carried, cx)
    }

    /// [`AttachedTerminal::new`], reading and opening tunnels through `tunnels` when given: the session's terminal set
    /// hands its tabs the agent terminal's, since tunnels belong to the session, so a tunnel a tab opens shows in the
    /// top row's pill and a remote session's tabs read the list once between them rather than once each.
    /// `takes_carried` says whether this terminal takes its session's carried upload lines itself. A set passes
    /// `false` and routes them to the terminal it shows; only a lone agent terminal ([`AttachedTerminal::new`], made by
    /// tests and the goldens) takes them.
    pub(crate) fn sharing(
        session: &Entity<UiSession>,
        target: TerminalTarget,
        metrics: CellMetrics,
        open: OpenStream,
        tunnels: Option<Entity<Tunnels>>,
        takes_carried: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let retired = session.read(cx).is_retired();
        let id = cx.entity_id();
        // A retiring session notifies its observers; one that is dropped outright never does, hence both.
        let subscriptions = [
            cx.observe(session, |owner, session, cx| {
                if session.read(cx).is_retired() {
                    owner.retire(cx);
                }
            }),
            cx.observe_release(session, |owner, _, cx| owner.retire(cx)),
            cx.on_release(move |owner, cx| {
                owner.files.update(cx, |files, cx| files.owner_released(cx));
                owner
                    .attachments
                    .update(cx, |uploads, cx| uploads.detach_view(id, cx));
            }),
        ];
        #[cfg(any(feature = "agent", test))]
        probe::enroll(cx.weak_entity(), cx);
        super::text_size::enroll(cx.weak_entity(), cx);
        let tunnels = tunnels.unwrap_or_else(|| Tunnels::for_session(&target.session, cx));
        let tunnel_watch = cx.observe(&tunnels, |_, _, cx| cx.notify());
        let kept_watch = crate::voice::recordings::watch(cx);
        let transfers = session.read(cx).transfers().cloned();
        let owner = cx.weak_entity();
        // Under the veil the overlay that holds the file status line isn't drawn either.
        let on_screen = move |cx: &App| {
            owner.upgrade().is_some_and(|owner| {
                let owner = owner.read(cx);
                !owner.hidden && !owner.inert
            })
        };
        let files = cx.new(|_| FileLinks::new(target.session.clone(), transfers, on_screen));
        let files_watch = cx.observe(&files, |_, _, cx| cx.notify());
        let file_status = cx.subscribe(&files, |owner, _, _: &StatusShown, cx| {
            owner.file_status_shown(cx)
        });
        let attachments = Attachments::for_target(
            session,
            UploadTarget {
                session: target.session.clone(),
                tab: target.tab.clone(),
            },
            StreamKind::Grid,
            takes_carried,
            cx,
        );
        attachments.update(cx, |uploads, cx| uploads.attach_view(id, cx));
        let attachment_watch = [
            cx.observe(&attachments, |_, _, cx| cx.notify()),
            cx.subscribe(&attachments, Self::attachment_uploaded),
        ];
        let tunnel_reads =
            session::observe_current(cx, |owner: &mut Self, cx| owner.follow_store(cx));
        // A text size step this client sent is held before the helm answers, outside the store, so the store observer
        // above does not see it.
        let size_steps =
            cx.observe_global::<super::text_size::State>(|owner, cx| owner.follow_text_size(cx));
        AttachedTerminal {
            agent_instance: if target.tab.is_none() {
                session::listed_agent(&target.session, cx).flatten()
            } else {
                None
            },
            target,
            tab_label: None,
            voice_destination: 0,
            user_inputs: 0,
            // Selection writes notify only on an actual switch. A view can still be alive when the selection
            // has already moved on, e.g. while the last frame still holds it.
            _selection: cx.observe_global::<crate::local_state::LocalState>(|owner, cx| {
                owner.leave_voice_target(Stopped::Switched, cx);
            }),
            hold: None,
            metrics,
            opener: (!retired).then_some(open),
            handle: None,
            pump: None,
            faults: 0,
            restart: None,
            forget_faults: None,
            stream: StreamState::Attaching,
            first_attempt: true,
            recovery: None,
            recovery_held: false,
            committed: None,
            staging: None,
            live: false,
            fault: None,
            fit: None,
            resized_since_attach: false,
            scale: None,
            room: None,
            grid_origin: None,
            program_wheel: WheelAccumulator::default(),
            pointer_over: false,
            scrollbar_hold: None,
            select: None,
            link_press: None,
            strip_press: None,
            hidden: true,
            hover_point: None,
            disclosure: None,
            disclosure_anchor: None,
            disclosure_count: 0,
            drag_notice: DragNotice::default(),
            press_visibility: None,
            refusal: None,
            refusal_waits_for_hover: false,
            held_back_too_large: None,
            held_back_file: None,
            refusal_target: None,
            refusal_line: super::disclosure::RefusalLine::default(),
            tunnels,
            files,
            _files: files_watch,
            _file_status: file_status,
            attachments,
            _attachments: attachment_watch,
            platform: actions::THIS_PLATFORM,
            reporting: 0,
            mouse_dedupe: MouseDeduper::default(),
            retired,
            focus: cx.focus_handle().tab_stop(true),
            text_input: {
                let owner = cx.weak_entity();
                cx.new(|_| TerminalInputHandler::new(owner))
            },
            activation: None,
            attachment: None,
            composition: TerminalComposition::default(),
            reported_focus: None,
            window_focus: false,
            blink: None,
            paste: None,
            _session: subscriptions,
            inert: false,
            spinner: None,
            reconnect_busy: None,
            card_scroll: ScrollHandle::new(),
            frame: None,
            _tunnels: tunnel_watch,
            _kept: kept_watch,
            _tunnel_reads: tunnel_reads,
            _size_steps: size_steps,
            measured: None,
            text_size: super::text_size::current(cx),
            #[cfg(test)]
            turns: 0,
            #[cfg(test)]
            applies: 0,
        }
    }

    /// Draw the terminal dimmed and inert, or stop: the presentation the session view's status cards stand over
    /// (R-WHJ9X: "A terminal already open keeps its last screen and tab strip dimmed and inert beneath the card").
    ///
    /// While inert, the terminal keeps its stream, its screen and its scrollback, and goes on drawing what arrives, but
    /// under the old app's terminal scrim (`--scrim`, as its outage card's veil was) across the whole pane, its status
    /// line included, which takes every press, hover and wheel turn; its grid takes no keys and no actions (no key
    /// context, so Tab and Escape are the window's, not the program's), and nothing the user types, commits or pastes
    /// is sent; its pane is no Tab stop, its cursor is drawn as unfocused, the platform's text input is not handed to
    /// it, the status line's Reconnect, the tunnel notice and the reconnect card, which Tab could still reach under
    /// the veil, are not drawn, and neither is the refused-click line. Going inert ends whatever was under way: a selection drag or a press
    /// on a link is dropped, and a paste still reading the clipboard is not sent. A failed save or copy moves to a notice
    /// ([`FileLinks::dimmed`]). Going inert sends no release for a
    /// press the program's mouse reporting took (the old app sent none either, and the card this serves stands over a
    /// terminal whose stream is down, where nothing could be sent); a real release while inert is dropped like other
    /// input, and one after the terminal is usable again reaches the program.
    ///
    /// An inert terminal holds no focus: its pane tracks no focus handle, so it is no Tab stop and a click does not
    /// focus it. Focus it held goes home through the focus coordinator (GPUI reports it lost once a frame no longer
    /// tracks the handle, and the coordinator's recovery sends it home), and a layer that closes while the terminal is
    /// inert and would give focus back to it falls back the same way. The caller, which puts the card up, makes
    /// something else home meanwhile (the card), so focus never rests on a terminal that takes nothing. The card draws
    /// itself over this, with no veil of its own. Turning it off undoes all of it.
    pub fn set_inert(&mut self, inert: bool, cx: &mut Context<Self>) {
        if self.inert == inert {
            return;
        }
        if inert {
            self.leave_voice_target(Stopped::Disconnected, cx);
            self.select = None;
            self.link_press = None;
            self.strip_press = None;
            self.refusal_target = None;
            // Dropping the task drops the paste still reading the clipboard, and the earlier ones it waits on, as
            // retiring the terminal does.
            self.paste = None;
            self.files.update(cx, |files, cx| {
                // The set dims hidden tabs too. Only the shown tab lost a visible save.
                if !self.hidden {
                    files.covered(cx);
                }
                files.dimmed(cx);
            });
            // The status card over the terminal explains the pane now; guidance about the program under it is stale.
            self.put_drag_notice_away(cx);
        }
        self.inert = inert;
        self.update_upload_visibility(cx);
        // A drop refused while the veil stood over a live terminal asked for exactly this.
        if !inert
            && self.is_live()
            && let Some(uploads) = self.attached_uploads(cx)
        {
            uploads.update(cx, |uploads, cx| uploads.live(cx));
        }
        cx.notify();
    }

    /// A stream event, clipboard read or even session retirement can reach the old view after a new
    /// one has taken over the queue. Only the view attached now may change it.
    fn attached_uploads(&self, cx: &Context<Self>) -> Option<&Entity<Attachments>> {
        self.attachments
            .read(cx)
            .is_attached(cx.entity_id())
            .then_some(&self.attachments)
    }

    /// The strip can report a failure only while the user can see it (R-EDBS2). A reconnecting terminal
    /// still shows its strip. The unavailable card covers it.
    fn update_upload_visibility(&self, cx: &mut Context<Self>) {
        let id = cx.entity_id();
        self.attachments.update(cx, |uploads, _| {
            uploads.set_shown(id, !self.hidden && !self.inert);
        });
    }

    /// Whether the terminal shows its live attachment's complete screen and carries input. Input is sent only while
    /// this holds.
    pub fn is_live(&self) -> bool {
        self.live && self.fault.is_none() && !self.retired
    }

    /// An opening may hand input only to its original connection and a running program.
    pub(super) fn ready_for_input(&self, cx: &App) -> bool {
        self.first_attempt && self.unready(cx).is_none()
    }

    /// The connecting line is the one phase during which the opening can still wait.
    pub(super) fn waiting_for_input(&self) -> bool {
        self.first_attempt && self.connecting()
    }

    fn connecting(&self) -> bool {
        self.status_line().is_none()
            && !self.reconnecting()
            && self.committed.is_none()
            && !self.retired
    }

    /// Preserve the same attachment stamp and user activity accounting as a live key.
    pub(super) fn send_early(&mut self, group: Vec<GridInput>, cx: &mut Context<Self>) {
        if let Some(attachment) = self.attachment
            && self.ready_for_input(cx)
        {
            self.send_user(attachment, group, cx);
        }
    }

    /// A previous attachment settles restoration even if the set observes the stream after another state change.
    /// A stopped stream with an unrelated error keeps its own visible explanation and can receive carried notices.
    pub(super) fn initial_tab_attach(&self) -> InitialTabAttach {
        if self.attachment.is_some() {
            return InitialTabAttach::Settled;
        }
        match self.stream {
            StreamState::Attaching | StreamState::Reconnecting { .. } => InitialTabAttach::Pending,
            StreamState::Detached {
                code: Some(DetachCode::TabClosed),
                ..
            }
            | StreamState::Detached {
                tab_unavailable: true,
                ..
            } => InitialTabAttach::Refused,
            StreamState::Attached(_)
            | StreamState::Detached { .. }
            | StreamState::Refused { .. }
            | StreamState::Closed => InitialTabAttach::Settled,
        }
    }

    /// The pane's focus handle, for the focus coordinator: the session view passes it to [`focus::choose_terminal`]
    /// when the user chooses this terminal's session, and to [`focus::set_home`] when it becomes or stops being home.
    /// Never focus it any other way.
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    /// The focused terminal still has a platform composition in progress.
    pub(crate) fn is_composing(&self, window: &Window) -> bool {
        self.composition.marked().is_some() && self.focus.is_focused(window)
    }

    /// The shown screen's text, as the renderer reads it from its paint cache; `None` before any screen is shown.
    pub fn terminal_text(&self, cx: &App) -> Option<String> {
        self.committed
            .as_ref()
            .and_then(|view| view.read(cx).terminal_text())
    }

    /// What the red status line says now, if anything. `None` while live, while catching up, while the stream
    /// retries ([`AttachedTerminal::reconnecting`]), and once retired. The
    /// words are the shared band's ([`chrome::status_line`]), the same for every main surface.
    pub fn status_line(&self) -> Option<StatusLine> {
        if self.retired {
            return None;
        }
        chrome::status_line(&self.stream, self.fault.as_ref(), self.attachment.is_some())
    }

    /// The old screen still looks usable after Reconnect takes the red band away.
    /// The first attach already has a placeholder, and automatic retries keep their
    /// recovery through replay. Only a manual retry leaves this gap.
    fn manual_reconnect_pending(&self) -> bool {
        !self.retired
            && self.fault.is_none()
            && self.recovery.is_none()
            && self.committed.is_some()
            && !self.live
            && matches!(
                self.stream,
                StreamState::Attaching | StreamState::Attached(_)
            )
    }

    /// Hold back this terminal's own notices, both status bands, the exit line and the reconnect card, as far as `hold`
    /// says ([`Hold`]), and show them again, as the stream and program then are, once it stops saying so. Nothing is
    /// dropped: the notices are drawn from the terminal's current state, so a notice that arose while held appears on
    /// release if it still applies.
    ///
    /// The session pane holds them while a Delete of its session is in flight (R-GDF5Z: the
    /// terminal's own "Detached" notice, which the delete itself causes, is held back meanwhile), because the Delete
    /// kills the agent and detaches the viewer, and those notices would otherwise read as failures. Only drawing
    /// changes: a stream that waits for Reconnect still waits, input still goes out only while live, and
    /// [`AttachedTerminal::status_line`] keeps reporting the stream's own line.
    ///
    /// The hold does not tell the Delete's notices from others: one already showing when the hold begins (an ended
    /// agent's exit line under "Stopping tabs…", a stall's band with Reconnect) goes too, and the screen drops
    /// the lift it had for it. That is accepted because the pane's scrim covers the terminal for exactly as long, and
    /// the notice comes back on release if it still applies.
    ///
    /// The pane holds the reconnect card alone ([`Hold::ReconnectCard`]) while its Restart of the session is in flight
    /// (`session_pane.rs` says why). That hold is narrower on purpose: a stall or a refusal during a Restart is not the
    /// Restart's doing, so its band still shows.
    ///
    /// `hold` is asked while drawing, so whatever it reads must notify when its answer changes.
    pub fn hold_notices(&mut self, hold: NoticeHold) {
        self.hold = Some(hold);
    }

    /// How much of the notices is held back now.
    fn held(&self, cx: &App) -> Hold {
        self.hold.as_ref().map_or(Hold::Nothing, |hold| hold(cx))
    }

    /// Whether every notice is held back now, the status line and the exit line among them.
    fn notices_held(&self, cx: &App) -> bool {
        self.held(cx) == Hold::Everything
    }

    /// Whether the stream is retrying or catching up after a drop or refusal. Like
    /// [`AttachedTerminal::status_line`], this is the stream's own state, held or not, and drawn or not: an inert
    /// terminal draws no card, and a hold keeps it back.
    pub fn reconnecting(&self) -> bool {
        self.recovery.is_some() && self.fault.is_none() && !self.retired
    }

    /// The stream's report the card's phase line is drawn from, while [`AttachedTerminal::reconnecting`]: for tests
    /// that check the attempt the probing lines do not name (the old card kept it in `data-reconnect-attempt`).
    #[cfg(test)]
    pub(crate) fn reconnect_status(&self) -> Option<ReconnectStatus> {
        self.recovery
            .as_ref()
            .filter(|_| self.reconnecting())
            .map(|recovery| recovery.status)
    }

    /// Skip the backoff on Reconnect now or when the host returns (R-58N4A). Only the button
    /// checks whether it's busy. During a restart's wait after a
    /// protocol fault that opens the restart's stream now; otherwise it asks the stream to skip its own wait. Does
    /// nothing outside automatic recovery. During the catch-up of the attachment it came back on
    /// there is no backoff left to skip, and the stream ignores the request then.
    pub fn reconnect_now(&mut self, cx: &mut Context<Self>) {
        if !self.reconnecting() {
            return;
        }
        if self.restart.is_some() {
            self.restart_stream(cx);
        } else if let Some(handle) = &self.handle {
            handle.reconnect_now();
        }
    }

    /// The stream's exit, so a test can distinguish a silent tab exit from one that hasn't arrived yet.
    #[cfg(test)]
    pub(super) fn shown_exit(&self, cx: &App) -> Option<ExitState> {
        self.committed.as_ref()?.read(cx).state?.exit
    }

    /// How far the shown screen is lifted now (see [`lift_rows`]), for the session pane's tests, which check that held
    /// notices take no room; `None` before a screen is shown and measured.
    #[cfg(test)]
    pub(crate) fn shown_lift(&self, cx: &App) -> Option<f32> {
        let view = self.committed.as_ref()?;
        self.placement(view.read(cx), cx)
            .map(|placement| placement.lift)
    }

    /// How many program clipboard writes (OSC 52, either target) this terminal has applied: the drag-copy notice's own
    /// count. A primary-selection write leaves the clipboard alone, so this count is the one place it shows; the file
    /// links' tests read it to prove such a write really was applied before they rely on it cancelling nothing.
    #[cfg(test)]
    pub(crate) fn program_clipboard_writes(&self) -> u64 {
        self.drag_notice.writes
    }

    /// The user's Reconnect on the status line: attach again after a detach that stopped the stream (a stall, say), a
    /// refusal, or protocol faults past the restarts' bound. Only the states that wait for it offer it, and it does
    /// nothing in any other. Unlike [`AttachedTerminal::reconnect_now`], which only shortens a recovery already under
    /// way, this starts the attach that nothing else would.
    ///
    /// After the stream error there is no stream left to ask, so this opens a fresh one at once. Either way the fault
    /// count starts over: the user asked to try again, and a fault after this is the start of a new recovery.
    pub fn reconnect(&mut self, cx: &mut Context<Self>) {
        // No retired check: retiring drops the opener and the handle, so neither branch can attach anything then.
        if self.fault.take().is_some() {
            self.faults = 0;
            if let Some(fit) = self.fit {
                self.open(fit, cx);
            }
            cx.notify();
            return;
        }
        let waiting = matches!(
            self.stream,
            StreamState::Detached { .. } | StreamState::Refused { .. }
        );
        if let (Some(handle), true) = (&self.handle, waiting) {
            self.faults = 0;
            self.forget_faults = None;
            handle.take_control();
            cx.notify();
        }
    }

    /// Tell `measured` the pane's size each time this terminal is drawn and measures it. The session view's terminal
    /// set draws only the terminal of the tab the user chose, and hands that size on to the others
    /// ([`AttachedTerminal::fit_hidden`]), so a hidden tab attaches and keeps the geometry it would have if shown (the
    /// old app laid hidden tabs out with `visibility: hidden` for the same reason).
    pub(crate) fn on_measured(&mut self, measured: Measured) {
        self.measured = Some(measured);
    }

    /// Fit to `pane` as if drawn there on a display of `scale`, while the terminal is not drawn: open the stream at the
    /// size that fits, or resize it. The terminal set calls this with the shown terminal's measured pane, which every
    /// terminal of a session shares.
    pub(crate) fn fit_hidden(&mut self, pane: Bounds<Pixels>, scale: f32, cx: &mut Context<Self>) {
        self.fitted(pane, scale, cx);
    }

    /// The pane was drawn at `pane` on a display of `scale`: open the stream at the size that fits, or resize it when
    /// the size changed. Runs deferred after the frame that measured it, never during paint.
    fn fitted(&mut self, pane: Bounds<Pixels>, scale: f32, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        if self.scale != Some(scale) {
            self.scale = Some(scale);
            // Only the screen's placement reads it; anything else a new scale changes arrives as output.
            cx.notify();
        }
        let width = f32::from(pane.size.width) - 2. * PANE_PADDING;
        let height = f32::from(pane.size.height) - 2. * PANE_PADDING;
        let Some(size) = fit(self.metrics, width, height, scale) else {
            return;
        };
        if self.fit == Some(size) {
            return;
        }
        self.fit = Some(size);
        match &self.handle {
            // The stream delivers a resize whatever state it is in: at once on an open socket, as the first message
            // of a socket still connecting, and in the query of a later attach otherwise.
            Some(handle) => {
                handle.resize(size.0, size.1);
                self.resized_since_attach = true;
            }
            // No stream yet: the first fit opens it.
            None if self.restart.is_none() && self.fault.is_none() => self.open(size, cx),
            // A stream closed over a protocol fault: the restart, or the user's Reconnect after the stream error,
            // opens the next at the size kept above.
            None => {}
        }
    }

    /// The grid's clip inside its padding, below the status line. A frozen screen can
    /// keep its size indefinitely, so a change in the clip alone must redraw it.
    fn grid_measured(
        &mut self,
        bounds: Bounds<Pixels>,
        pointer: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.grid_origin = Some(bounds.origin);
        if self.room != Some(bounds.size) {
            self.room = Some(bounds.size);
            if let Some(view) = &self.committed {
                view.read(cx).painted_grid.set(None);
                cx.notify();
            }
        }
        // The screen can move under a still pointer without scrolling (lifted for the exit line or the status band, or
        // the pane moved), which leaves the hovered cell naming another row: look again where the pointer is. The view
        // skips the lookup when the cell is unchanged, so this costs nothing frame to frame.
        if self.pointer_over && !self.pressing() {
            self.hover_link_at(Some(pointer), cx);
        }
    }

    /// Open a stream at `size` and start delivering its events: the first one, or the next after a protocol fault
    /// closed the last (the caller has closed it already).
    fn open(&mut self, (cols, rows): (u16, u16), cx: &mut Context<Self>) {
        let Some(open) = self.opener.as_mut() else {
            return;
        };
        let (handle, mut events) = open(TerminalAttach {
            agent_instance: self.agent_instance.clone(),
            session: self.target.session.clone(),
            tab: self.target.tab.clone(),
            lease: self.target.lease.clone(),
            cols,
            rows,
        });
        self.handle = Some(handle);
        // This attach asks for the size in its query, so no resize is on its way for it.
        self.resized_since_attach = false;
        self.pump = Some(cx.spawn(async move |owner, cx| {
            while let Some(first) = events.recv().await {
                let mut batch = vec![first];
                while batch.len() < BATCH {
                    match events.try_recv() {
                        Some(event) => batch.push(event),
                        None => break,
                    }
                }
                let more = owner
                    .update(cx, |owner, cx| owner.deliver(batch, cx))
                    .unwrap_or(false);
                if !more {
                    break;
                }
                // A full feed is ready again at once, so without this one task would apply a whole flood in a single
                // turn of the main thread. Yielding puts it behind everything else queued there, frames included.
                YieldNow(false).await;
            }
        }));
    }

    /// Apply one turn's events of the current stream, in order. Returns whether delivery should go on: not once the
    /// owner retired or closed the stream over a protocol fault, both of which drop the handle.
    ///
    /// The handle is what tells this stream's events from a later one's. That holds because a fault drops it only
    /// from inside this delivery (the grid model refuses a message this call applies, or the stream reports one it
    /// could not decode), so the loop that called it ends before a restart's wait or the user's Reconnect can open the
    /// next stream and set a handle again. A fault raised anywhere else would need a per-stream token instead.
    fn deliver(&mut self, batch: Vec<TerminalEvent>, cx: &mut Context<Self>) -> bool {
        #[cfg(test)]
        {
            self.turns += 1;
        }
        let mut events = batch.into_iter().peekable();
        while let Some(event) = events.next() {
            // The rest of a faulted stream's batch is never applied to the screen the restart keeps.
            if self.handle.is_none() {
                break;
            }
            match event {
                TerminalEvent::Output(first) => {
                    let mut run = vec![first];
                    while matches!(events.peek(), Some(TerminalEvent::Output(_))) {
                        if let Some(TerminalEvent::Output(next)) = events.next() {
                            run.push(next);
                        }
                    }
                    self.output(run, cx);
                }
                TerminalEvent::ReplayComplete => self.replay_complete(true, cx),
                TerminalEvent::ReplayIdle => self.replay_complete(false, cx),
                TerminalEvent::State(state) => self.stream_changed(state, cx),
                // The stream has ended itself (its `Closed` follows, unapplied): counted like a refused message.
                TerminalEvent::ProtocolFault => self.fail(chrome::UNDECODABLE, cx),
            }
        }
        self.handle.is_some()
    }

    /// Apply consecutive output to the view that should get it: the staged replay, or the live screen.
    fn output(&mut self, run: Vec<GridOutput>, cx: &mut Context<Self>) {
        // If the first screen doesn't fit, request the pane's size once
        // (R-0BN45), unless a resize is already on its way.
        // Hello precedes State, so only the supervisor knows yet whether the program
        // ended on its alternate screen. It holds the correction until that screen closes.
        for message in &run {
            if let GridOutput::Hello { cols, rows, .. } = message
                && let (Some(fit), Some(handle)) = (self.fit, &self.handle)
                && fit != (*cols, *rows)
                && !self.resized_since_attach
            {
                handle.resize(fit.0, fit.1);
                self.resized_since_attach = true;
            }
        }
        let (view, live) = match (&self.staging, &self.committed) {
            (Some(staging), _) => (staging.clone(), false),
            (None, Some(committed)) if self.live => (committed.clone(), true),
            // The stream announces every attachment before its output, so this is output for no attachment.
            _ => return,
        };
        #[cfg(test)]
        {
            self.applies += 1;
        }
        let state = view.read(cx).state;
        let reset = live
            && run
                .iter()
                .any(|message| matches!(message, GridOutput::HistoryReset { .. }));
        let (effects, applied) = view.update(cx, |view, cx| view.apply(run, cx));
        // A pending drag tick scrolls before extending the selection.
        // Cancel it as soon as its anchor disappears from the shown grid.
        if live && self.select.is_some() && view.read(cx).selection().is_none() {
            self.select = None;
        }
        if reset && self.files.read(cx).tracking().is_some() {
            // A restored path can be equal down to its line numbers.
            // End its check before the next draw can reuse it (R-7V1TS).
            self.files
                .update(cx, |files, cx| files.follow(None, self.platform, cx));
            self.held_back_file = None;
            self.refusal_waits_for_hover = false;
            self.refusal_target = None;
            cx.notify();
        }
        // The view redraws itself for what it draws, but this owner draws from the terminal's state too (the pane's
        // ground and the exit line), so a live state change must redraw it: a program that exits while watched sends
        // nothing but a new state.
        if live && view.read(cx).state != state {
            if view
                .read(cx)
                .state
                .is_some_and(|state| state.exit.is_some())
            {
                self.leave_voice_target(Stopped::AgentEnded, cx);
            }
            cx.notify();
            // Not left to the redraw: a hidden window draws no frame, and a program that starts asking for focus
            // reports there must hear that it is unfocused now, not when the window next draws.
            self.report_focus(self.window_focus, cx);
        }
        // Any completed write, a primary-selection one too, means the program handled its own copy: it suppresses the
        // drag-copy notice for a drag pressed before it (see "The drag-copy notice" in the module docs).
        if effects.clipboard_written {
            self.drag_notice.writes += 1;
        }
        // A program's own copy (OSC 52), as the old app applied it. The supervisor sends clipboard writes only once a
        // replay is complete, so a replay never repeats an old one. Counted like every Farhelm write, so a file contents
        // copy still reading stands down for it (R-1JGRX); a primary-selection write leaves the clipboard alone and so
        // carries no text here, and cancels nothing.
        if let Some(text) = effects.clipboard_text {
            components::write_clipboard(ClipboardItem::new_string(text), cx);
        }
        if let Err(error) = applied {
            self.fail(error, cx);
        }
    }

    /// The current attachment's catch-up is over: show it and go live. `marker` says the helm said the replay is
    /// complete, which the model checks; without it the stream's idle bound ended a replay that went quiet, and what
    /// arrived is shown as it is, a whole screen or not, as the old app revealed it (the helm client's "The catch-up's
    /// idle bound"). A stall is not a broken format, so only the marker can fault.
    fn replay_complete(&mut self, marker: bool, cx: &mut Context<Self>) {
        let Some(staging) = self.staging.take() else {
            // Idle may already have revealed this attachment.
            return;
        };
        // Use the old screen at the swap, since even a disconnected
        // terminal takes local wheel input (R-VW7J4).
        let shown = staging.update(cx, |view, cx| {
            if marker {
                view.model.mark_replay_complete()?;
            } else {
                view.model.reveal();
            }
            let place = match self.committed.as_ref().map(|old| old.read(cx)) {
                Some(old) if old.owns_place => SavedPlace::capture(old),
                _ => crate::session_pane::saved_place(&self.target, self.agent_instance(), cx),
            };
            view.owns_place = true;
            view.pending_place = place.and_then(|place| place.restore(&self.target, view));
            view.sync(cx);
            Ok::<_, farhelm_grid_model::GridError>(())
        });
        match shown {
            Ok(()) => {
                self.committed = Some(staging);
                // A drag on the replaced view ends with it: its anchor names that view's lines.
                self.select = None;
                self.live = true;
                // Back, if it was coming back: the reconnect card goes in the same redraw that shows the new screen.
                self.recovery = None;
                self.recovery_held = false;
                // A restart after protocol faults is back, but its count stands for a while in case it faults again.
                if self.faults > 0 {
                    let owner = cx.weak_entity();
                    self.forget_faults =
                        Some(ticker::after(FAULTS_FORGOTTEN_AFTER, cx, move |cx| {
                            let _ = owner.update(cx, |owner, _| {
                                owner.faults = 0;
                                owner.forget_faults = None;
                            });
                        }));
                }
                cx.notify();
                // What a refusal said about the terminal may no longer hold, so it goes.
                if let Some(uploads) = self.attached_uploads(cx) {
                    uploads.update(cx, |uploads, cx| uploads.live(cx));
                }
                // As for a state change in `output`: a reconnect that goes live in a hidden window draws nothing.
                self.report_focus(self.window_focus, cx);
            }
            Err(error) => self.fail(error, cx),
        }
    }

    /// The stream moved to `state`.
    fn stream_changed(&mut self, state: StreamState, cx: &mut Context<Self>) {
        self.first_attempt &= matches!(state, StreamState::Attaching | StreamState::Attached(_));
        // A detach that cuts off the first replay leaves no complete screen to keep, and no end of replay will come for
        // it, so the part that arrived becomes the detached viewer's non-live snapshot (a stalled viewer keeps its
        // snapshot, decided by the migration's orchestrator on 2026-11-15), as the old app showed it. Only once a whole
        // first screen is there (the model refuses an earlier release), and never for a reconnect, whose own replay
        // follows. The history arrives after the screen, oldest first, so a replay cut during it keeps the screen and
        // its oldest lines, with nothing marking the newer lines that never came.
        if self.committed.is_none()
            && matches!(state, StreamState::Detached { .. })
            && let Some(staging) = self.staging.take()
            && staging
                .update(cx, |view, cx| view.mark_replay_complete(cx))
                .is_ok()
        {
            self.committed = Some(staging);
        }
        // Whatever the new state, a replay that had not completed will not: drop it and keep the last complete screen.
        // An attachment going live starts a new one, because its replay rebuilds the grid from nothing.
        self.staging = None;
        self.live = false;
        // The terminal has stopped taking input. That suppresses the drag-copy notice even when the terminal is live
        // again before the grace window ends (R-5QGED), so the check there can't be the only one.
        self.drag_notice.grace = None;
        self.leave_voice_target(Stopped::Disconnected, cx);
        if let StreamState::Attached(attachment) = state {
            self.attachment = Some(attachment);
            // A new attachment's program has heard nothing from this one, so it gets the current focus state again
            // once it is live and asking, as the old app's freshly built grid did on every attach.
            self.reported_focus = None;
            // Nor has it had a mouse report: the next one goes out whatever the last one was.
            self.mouse_dedupe.reset();
            self.reporting = 0;
            let metrics = self.metrics;
            self.staging = Some(cx.new(|_| TerminalView::new(metrics)));
        }
        // Each of these ends the attach, and the next one (a reconnect by itself, or the user's Reconnect) asks for the
        // size last fitted: no resize is on its way for it yet. Resetting here rather than on `Attaching` keeps a
        // resize sent while the new attach is opening from being forgotten; the first attach starts with none.
        if matches!(
            state,
            StreamState::Reconnecting { .. }
                | StreamState::Detached { .. }
                | StreamState::Refused { .. }
        ) {
            self.resized_since_attach = false;
        }
        // An attachment announced during a recovery is the one the stream comes back on, still catching up; every
        // other state but the drop itself ends the recovery (a detach that waits for the user, a refusal, a close).
        match &state {
            StreamState::Reconnecting {
                status,
                reason,
                origin,
                lasting_refusal,
                input_failed,
            } => {
                // A whole reconnect can fit in one batch. Record the failure here even if the
                // card will never draw. Later ticks and failed retries don't repeat this signal.
                if *input_failed {
                    crate::session_pane::input_warning::report(
                        &self.target,
                        self.tab_label.as_deref(),
                        cx,
                    );
                }
                // The reattach attached and then dropped before it went live. The ladder starts over at attempt 1
                // after any attachment, so the attempt number alone would never show this failure.
                let reattach_dropped =
                    self.recovery.is_some() && matches!(self.stream, StreamState::Attached(_));
                self.recovering(
                    *status,
                    chrome::RecoveryReason::from_report(
                        *origin,
                        reason.as_deref(),
                        *lasting_refusal,
                    ),
                    reattach_dropped,
                    cx,
                );
            }
            // The card stays through replay. The old disconnect or refusal reason expires
            // immediately, since the attachment has already succeeded.
            StreamState::Attached(_) => {
                if let Some(recovery) = &mut self.recovery {
                    recovery.reason = None;
                }
            }
            // A stream opened to restart after a protocol fault begins here: that is the restart's attempt under way,
            // which the card goes on showing, not the end of the recovery. No other `Attaching` arrives during a
            // recovery: a stream's own reconnect reports `Reconnecting`, and a take-control's follows a detach or a
            // refusal, which ended the recovery.
            StreamState::Attaching if self.recovery.is_some() => {}
            StreamState::Attaching
            | StreamState::Detached { .. }
            | StreamState::Refused { .. }
            | StreamState::Closed => {
                self.recovery = None;
                self.recovery_held = false;
            }
        }
        self.stream = state;
        cx.notify();
    }

    /// Record where automatic recovery stands now. `status` is the stream's own report
    /// of a reconnect, or a restart's after a protocol fault. `failed` says the attempt before this report failed in a
    /// way its number cannot show (a reattach that attached, then dropped or faulted before it went live).
    fn recovering(
        &mut self,
        status: ReconnectStatus,
        reason: Option<chrome::RecoveryReason>,
        failed: bool,
        cx: &mut Context<Self>,
    ) {
        if self.recovery.is_none() {
            self.card_scroll = ScrollHandle::new();
            self.recovery_held = self.held(cx) == Hold::ReconnectCard;
        }
        // An attempt failed: past the owner's request, this outage is the user's to see.
        if status.attempt > 1 || failed {
            self.recovery_held = false;
        }
        self.recovery = Some(Recovery::reported(
            status,
            reason,
            self.recovery.as_ref(),
            cx.background_executor().now(),
        ));
    }

    /// A message the grid model refused, or one the helm client could not decode (R-6TMK4): the peer broke the format,
    /// so this attachment cannot go on (the format's rule). Close the stream and restart it after the next rung's
    /// wait, or past the last rung show the stream error with Reconnect (see "Protocol faults" in the module docs).
    /// `error` is the model's own wording or the app's ([`chrome::UNDECODABLE`]), never peer text, and it is logged
    /// because the card does not show it.
    fn fail(&mut self, error: impl std::fmt::Display, cx: &mut Context<Self>) {
        self.first_attempt = false;
        // A fault during a recovery's catch-up is that reattach failing; any other fault starts a recovery.
        let failed = self.recovery.is_some();
        // Taking the handle also ends delivery: `deliver` applies nothing more of this batch and its loop ends.
        if let Some(handle) = self.handle.take() {
            handle.close();
        }
        self.staging = None;
        self.live = false;
        // As in `stream_changed`: a restart can have the terminal live again within the grace window (R-5QGED).
        self.drag_notice.grace = None;
        self.leave_voice_target(Stopped::Disconnected, cx);
        // A paste still reading the clipboard is stamped with this stream's attachment, and the next stream counts its
        // stamps from 1 again, so it could match the restart's attachment: drop it, as going inert does. Only review
        // checks this line so far; `simulate_foreign_clipboard` can now hold a test's read while the stream faults.
        self.paste = None;
        // A count that a restart's hold was about to forget stands again: this fault is part of the same recovery.
        self.forget_faults = None;
        self.faults = self.faults.saturating_add(1);
        let restart = chrome::fault_restart(self.faults);
        tracing::warn!(
            %error,
            fault = self.faults,
            restarting = restart.is_some(),
            "a terminal stream broke the grid format; closing it"
        );
        match restart {
            Some(status) => {
                self.recovering(status, None, failed, cx);
                let owner = cx.weak_entity();
                let wait = status.next_attempt_in.unwrap_or_default();
                self.restart = Some(ticker::after(wait, cx, move |cx| {
                    let _ = owner.update(cx, |owner, cx| owner.restart_stream(cx));
                }));
            }
            None => {
                self.fault = Some(format!("Terminal stream error: {error}").into());
                self.recovery = None;
                self.recovery_held = false;
            }
        }
        cx.notify();
    }

    /// A restart's wait after a protocol fault is over (or the user skipped it): open the next stream at the size last
    /// fitted, with the card showing the restart's attempt as under way.
    fn restart_stream(&mut self, cx: &mut Context<Self>) {
        // No retired check: retiring cancels the wait and drops the opener, and Reconnect now is not offered then.
        self.restart = None;
        if let Some(recovery) = &mut self.recovery {
            recovery.start_attempt(cx.background_executor().now());
        }
        if let Some(fit) = self.fit {
            self.open(fit, cx);
        }
        cx.notify();
    }

    /// A key reached the pane's listener. Only the program's keys are sent, and only while live; every key that gets
    /// here is consumed, whoever it belongs to, except one left to the platform's text input, which commits its text
    /// through the input handler (see the module docs, "Input").
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Only the pane that holds focus types into its program. Nothing inside the pane takes focus today, so this is
        // a guard for when something does (a link card, say): that element's keys are its own, not the program's.
        if !self.focus.is_focused(window) {
            return;
        }
        match self.composition.key(event) {
            KeyRoute::Send(input) => {
                cx.stop_propagation();
                // Wait for the mapping above so an input method composing
                // text still has first use of the arrows.
                let direction = match event.keystroke.key.as_str() {
                    "left" => -1.,
                    "right" => 1.,
                    _ => 0.,
                };
                if direction != 0.
                    && !event.keystroke.modifiers.modified()
                    && let Some(cell) = self.cell(cx)
                    && self.pan_by(direction * cell.width, cx)
                {
                    return;
                }
                if let Some(attachment) = self.attachment {
                    self.send_user(attachment, vec![input], cx);
                }
            }
            KeyRoute::TextInput => {}
            KeyRoute::Page(direction) => {
                cx.stop_propagation();
                self.scroll_page(direction, cx);
            }
            KeyRoute::Nothing => cx.stop_propagation(),
        }
    }

    /// Send `group`, which the user made while `attachment` was live, to the program as one request. Dropped unless
    /// the terminal is live, and so is an empty group. The stream itself writes a group only to the attachment it is
    /// stamped for ([`TerminalHandle::input`]), so input made before a reconnect and sent after it (a paste whose
    /// clipboard read finished late) never lands in the later attachment.
    fn send(&mut self, attachment: Attachment, group: Vec<GridInput>) {
        if !self.is_live() || group.is_empty() {
            return;
        }
        if let Some(handle) = &self.handle {
            handle.input(attachment, group);
        }
    }

    /// Input matters on both sides of a voice paste (R-D30DP). Before it, disarm automatic
    /// Enter. After it, retire the advice about sending the old prompt. An uploaded path
    /// does both even though it leaves the view and selection alone.
    fn record_user_input(&mut self, cx: &mut Context<Self>) {
        self.user_inputs += 1;
        crate::voice::controller::clear_terminal_note(cx.entity_id(), cx);
    }

    /// Send input the user made (a key, typed or committed text, a paste, a wheel report) and bring the view back to
    /// the bottom, where it lands, as the old app did (grid-terminal.js's `sendUserInput` at the reference commit).
    ///
    /// Focus reports, pointer motion with no button held and ordinary upload completions go through
    /// [`AttachedTerminal::send`] to preserve the view and selection (R-KAMR0, R-FSQB0). Of those three,
    /// only the uploaded path counts as user input. Like each call here, it prevents automatic submission
    /// of a dictated prompt on its way (R-D30DP, [`AttachedTerminal::voice_guard`]).
    fn send_user(&mut self, attachment: Attachment, group: Vec<GridInput>, cx: &mut Context<Self>) {
        // An inert terminal takes no input: whatever path the user's input came by (a key, committed or pasted text,
        // a wheel or mouse report), it stops here.
        if !self.is_live() || group.is_empty() || self.inert {
            return;
        }
        self.record_user_input(cx);
        // Cancel the drag too. Its scheduled scroll can otherwise pull
        // the view back into history before the program even responds.
        self.select = None;
        if let Some(view) = &self.committed {
            view.update(cx, |view, cx| {
                view.follow(cx);
                view.set_selection(None, cx);
            });
        }
        self.send(attachment, group);
    }

    /// The shown screen's cell size on this display, `None` before it is measured.
    fn cell(&self, cx: &App) -> Option<gpui::Size<f32>> {
        let view = self.committed.as_ref()?.read(cx);
        let rows = u16::try_from(view.rows.len()).unwrap_or(u16::MAX);
        Some(view.metrics.cell_size(view.cols, rows, self.scale?))
    }

    /// The screen cell under `position` (window coordinates), clamped into the screen, or `None` before the grid is
    /// measured. The screen may be lifted for the exit or status line ([`lift_rows`]), which moves its cells up with it.
    /// The lookup is the old app's mouse cell (`Geometry::cell`), where a point exactly on a boundary belongs to the
    /// cell before it.
    fn cell_at(&self, position: Point<Pixels>, cx: &App) -> Option<(u16, u16)> {
        let origin = self.grid_origin?;
        let view = self.committed.as_ref()?.read(cx);
        let placement = self.placement(view, cx)?;
        let cell = self.cell(cx)?;
        let geometry = Geometry {
            cell_width: f64::from(cell.width),
            cell_height: f64::from(placement.cell_height),
            columns: view.cols,
            rows: placement.rows,
        };
        geometry.cell(
            f64::from(f32::from(position.x - origin.x) + placement.pan),
            f64::from(f32::from(position.y - origin.y) + placement.lift),
        )
    }

    /// Consume horizontal navigation only where there are columns to reach. At
    /// either edge the gesture still belongs to the view. A new column under the
    /// pointer cannot be clicked until the translated grid has actually painted.
    fn pan_by(&mut self, pixels: f32, cx: &mut Context<Self>) -> bool {
        let Some(view) = self.committed.clone() else {
            return false;
        };
        let Some(placement) = self.placement(view.read(cx), cx) else {
            return false;
        };
        if placement.max_pan == 0. {
            return false;
        }
        let pan = (placement.pan + pixels).clamp(0., placement.max_pan);
        if pan != placement.pan {
            view.update(cx, |view, _| {
                view.pan = pan;
                view.painted_grid.set(None);
            });
            if !self.pressing() {
                self.hover_link_at(self.hover_point, cx);
            }
            cx.notify();
        }
        true
    }

    /// The wheel over the terminal, by the old app's policy (grid-terminal.js's wheel listener at the reference
    /// commit; `wheel_goes_to_program`): with mouse reporting on, or on the alternate screen, it is the program's, as
    /// one wheel message per event that completes a line (a mouse report, or arrow keys the supervisor makes on
    /// the alternate screen without reporting). On a Mac, a clicking wheel sends one per event however little it turned
    /// ([`WheelAccumulator::consume`]). Otherwise the wheel scrolls the terminal's own history. While the terminal is
    /// not live no program hears the wheel, so it scrolls the history of the screen that was kept whatever the program
    /// had asked for, as it does after exit (R-VW7J4). An inert terminal gets no wheel at all: its scrim lies over it.
    ///
    /// A turn over an attachment strip that scrolls is the strip's alone ([`Attachments::takes_wheel`]).
    fn wheel(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.attachments.read(cx).takes_wheel(event.position) {
            cx.stop_propagation();
            return;
        }
        let Some(view) = self.committed.clone() else {
            return;
        };
        let Some(cell) = self.cell(cx) else {
            return;
        };
        cx.stop_propagation();
        let (unit, horizontal, delta) = match event.delta {
            ScrollDelta::Pixels(delta) => (
                WheelUnit::Pixels,
                f64::from(f32::from(delta.x)),
                f64::from(f32::from(delta.y)),
            ),
            ScrollDelta::Lines(delta) => (WheelUnit::Lines, f64::from(delta.x), f64::from(delta.y)),
        };
        let modifiers = event.modifiers;
        let (mouse, alternate) = program_mouse_state(view.read(cx).state);
        let program = self
            .attachment
            .filter(|_| self.is_live() && wheel_goes_to_program(mouse, alternate));
        if let Some(attachment) = program {
            let mods = modifier_bits(modifiers);
            let rows = u16::try_from(view.read(cx).rows.len()).unwrap_or(u16::MAX);
            // The accumulator takes the browser's sign (positive toward newer lines), the opposite of GPUI's.
            let lines = self.program_wheel.consume(
                -delta,
                unit,
                f64::from(cell.height),
                rows,
                mods,
                actions::THIS_PLATFORM == Platform::Mac,
            );
            let Some((x, y)) = self.cell_at(event.position, cx) else {
                return;
            };
            if lines == 0.0 {
                return;
            }
            let button = if delta > 0.0 { 0 } else { 1 };
            // A wheel report resets the deduper's comparison like any report (the next move in this cell is sent);
            // on the alternate screen without reporting it is an arrow key, which the deduper never sees.
            if mouse != MouseMode::Off {
                self.mouse_dedupe
                    .admit(MouseEventKind::Wheel, button, x, y, mods);
            }
            let wheel = GridInput::Mouse {
                kind: MouseEventKind::Wheel,
                button,
                x,
                y,
                mods,
            };
            self.send_user(attachment, vec![wheel], cx);
            return;
        }
        // Some platforms turn Shift+wheel horizontal for us. Take the
        // dominant axis so a sideways swipe doesn't also move through history.
        let sideways = horizontal.abs() > delta.abs();
        if sideways || modifiers.shift {
            let pixels = wheel_pixels(
                if sideways { horizontal } else { delta },
                unit,
                modifiers.alt,
                false,
                actions::THIS_PLATFORM == Platform::Mac,
            );
            if self.pan_by(-pixels as f32, cx) {
                return;
            }
        }
        let pixels = wheel_pixels(
            delta,
            unit,
            modifiers.alt,
            modifiers.shift,
            actions::THIS_PLATFORM == Platform::Mac,
        );
        if pixels != 0. {
            view.update(cx, |view, cx| {
                view.scroll_pixels(pixels as f32, cell.height, cx)
            });
            self.hold_scrollbar(cx);
        }
    }

    /// Show the scrollbar for [`SCROLLBAR_HOLD`] from now, wherever the pointer is: after a scroll through the history
    /// (by the wheel, the page keys or the scrollbar), and when the pointer leaves the grid's area (the old app's
    /// `showScrollbarActivity`). A later call restarts the hold.
    fn hold_scrollbar(&mut self, cx: &mut Context<Self>) {
        let owner = cx.weak_entity();
        self.scrollbar_hold = Some(ticker::after(SCROLLBAR_HOLD, cx, move |cx| {
            let _ = owner.update(cx, |owner, cx| {
                owner.scrollbar_hold = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// Whether the scrollbar is drawn (when there is history to scroll): while the pointer is over the grid's area,
    /// and for [`SCROLLBAR_HOLD`] after a scroll or the pointer leaving, as in the old app.
    pub(super) fn scrollbar_shown(&self) -> bool {
        self.pointer_over || self.scrollbar_hold.is_some()
    }

    /// A press or drag on the scrollbar moves the view there; letting go starts the hold, as a scroll does.
    fn scrollbar(&mut self, event: ScrollbarEvent, cx: &mut Context<Self>) {
        if let ScrollbarEvent::Scroll(index) = event
            && let Some(view) = &self.committed
        {
            view.update(cx, |view, cx| view.scroll_to_index(index, cx));
        }
        self.hold_scrollbar(cx);
    }

    /// The scrollbar over the shown screen's history, in the column the fit leaves free at the grid's right edge. It is
    /// drawn while the pointer is over the grid's area or a scroll was recent, and only when there is history to
    /// scroll, which the component itself decides.
    fn scrollbar_element(&self, view: &Entity<TerminalView>, cx: &Context<Self>) -> AnyElement {
        let shown = view.read(cx);
        let (fg, _) = style::defaults(shown.state);
        let owner = cx.weak_entity();
        Scrollbar::new(
            "terminal-scrollbar",
            "Terminal history",
            HoverHelp::tooltip(SCROLLBAR_HELP),
            Role::ScrollBar,
            shown.scroll_position(),
            fg.hsla(1.),
        )
        .shown(self.scrollbar_shown())
        .on_scroll(move |event, _, cx| {
            let _ = owner.update(cx, |owner, cx| owner.scrollbar(event, cx));
        })
        .into_any_element()
    }

    /// Shift+PageUp or Shift+PageDown leaves one visible line in common across pages. A one-row pane must still
    /// move. Reaching the live screen follows it again. After an alternate-screen exit the keys reach primary history.
    fn scroll_page(&mut self, direction: i64, cx: &mut Context<Self>) {
        let Some(view) = self.committed.clone() else {
            return;
        };
        let rows = view.read(cx).visible_grid_rows();
        if rows == 0 {
            return;
        }
        let page = rows.saturating_sub(1).max(1);
        let lines = direction * i64::try_from(page).unwrap_or(i64::MAX);
        view.update(cx, |view, cx| view.scroll_lines(lines, cx));
        self.hold_scrollbar(cx);
    }

    /// The user's Paste ([`actions::Paste`], from a key or a menu): send the clipboard's text to the program as one
    /// paste, or attach the files or the image it holds. Text goes nowhere unless the terminal is live; files and an
    /// image are refused visibly while it can't take their paths ([`AttachedTerminal::unready`]).
    ///
    /// Which it is, is the attachments' rule ([`attachments::classify`]): files first, then images, then text, so a
    /// Finder copy on macOS, which carries the file's path as text too, attaches the file and types no path. An attached
    /// file's host path is typed or shown at completion ([`AttachedTerminal::attachment_uploaded`]). On Wayland a
    /// file manager's URI list supplies local files, while a browser's link can still supply plain text. Text within
    /// the 8 MiB limit goes out as one group of the input mapping's paste parts, in order.
    /// Bracketed paste, its markers, line endings and the sanitizing that strips an embedded end marker so the paste
    /// cannot end early are all the supervisor's (`grid_input.rs`), so nothing here rewrites the text.
    ///
    /// The clipboard is read asynchronously, because R-4YZ96 has nothing in Farhelm stall on a slow or hung clipboard
    /// and Wayland's synchronous read cannot see another program's clipboard at all (waiting on its pipe would block
    /// the main thread). It is the payload read, which prefers files and images; a text field's paste reads text first
    /// instead. Only Wayland's read is really asynchronous in the vendored GPUI: the macOS read answers at once from
    /// the main thread, so a hung pasteboard there still stalls the window (R-SPM3V allows that). So the paste is
    /// stamped with the attachment that was live when the user asked, and goes nowhere if a different one is live by
    /// the time the text arrives. Each paste waits for the one before it, so two quick pastes reach the program in the
    /// order asked even if their reads finish the other way round.
    fn paste(&mut self, _: &actions::Paste, _: &mut Window, cx: &mut Context<Self>) {
        self.start_paste(false, cx);
    }

    /// The user's Paste via file upload ([`actions::PasteViaFileUpload`], from its key or the Mac Edit menu): a
    /// [`AttachedTerminal::paste`] whose text is uploaded as a file and whose path is typed, rather than the text
    /// itself (R-E2PP7). Files and an image upload exactly as Paste's do, and an empty clipboard does
    /// nothing. It shares Paste's queue, so the two are handled in the order asked, but the uploaded file's path is
    /// typed only when its upload completes: an ordinary paste made meanwhile reaches the program first.
    fn paste_via_file_upload(
        &mut self,
        _: &actions::PasteViaFileUpload,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.start_paste(true, cx);
    }

    /// Read the clipboard for a paste and hand what it holds to [`AttachedTerminal::pasted`] once it arrives, behind
    /// every paste still waiting; `as_file` says whether text is uploaded rather than typed.
    pub(super) fn start_paste(&mut self, as_file: bool, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        // Read even when nothing is live: ordinary text then goes nowhere, but a file, an image or text to upload must
        // be refused visibly.
        let attachment = self.attachment.filter(|_| self.is_live());
        let read = cx.read_from_clipboard_payload_async();
        let earlier = self.paste.take();
        self.paste = Some(cx.spawn(async move |owner, cx| {
            if let Some(earlier) = earlier {
                earlier.await;
            }
            // A failed read is silent, as every clipboard failure is (R-3FK26).
            let Ok(Some(item)) = read.await else {
                return;
            };
            let _ = owner.update(cx, |owner, cx| owner.pasted(attachment, &item, as_file, cx));
        }));
    }

    /// The paste hook: `item`, read for a paste the user made while `attachment` was live (`None` when none was),
    /// typed as text or handed to the attachments ([`attachments::classify`]). Text keeps the paste's stamp, so it goes
    /// nowhere if another attachment is live by now, or if none was. A paste too large for ordinary input gets
    /// a refusal on the same terminal (R-DMFXM). An uploaded path follows R-FSQB0 instead.
    /// Files or an image go where a drop's do ([`AttachedTerminal::offer`]), and so
    /// does text when `as_file` says to upload it: then, like a file, it is refused visibly by a terminal that can't
    /// take a path rather than dropped, since the user asked for an upload and would otherwise see nothing happen. (An
    /// inert terminal takes no paste at all: it registers no actions, and going inert drops a read still in flight.)
    fn pasted(
        &mut self,
        attachment: Option<Attachment>,
        item: &ClipboardItem,
        as_file: bool,
        cx: &mut Context<Self>,
    ) {
        // Count the original UTF-8 before splitting or encoding (R-DMFXM).
        // Leave the encoded input budget to the supervisor (R-25WX5).
        const MAX_TEXT_PASTE: usize = 8 * 1024 * 1024;
        match attachments::classify(item) {
            Paste::Text(text) if as_file => self.offer(vec![Offered::Text(text)], cx),
            Paste::Text(text) => {
                let Some(stamp) = attachment else { return };
                let oversized = text.len() > MAX_TEXT_PASTE;
                // A retry with less text replaces the refusal. Leaving it visible could prompt
                // a second paste. Never clear another attachment's message on a stale read.
                if attachment == self.attachment
                    && self.unready(cx).is_none()
                    && let Some(uploads) = self.attached_uploads(cx)
                {
                    uploads.update(cx, |strip, cx| {
                        if oversized {
                            strip.refuse_large_paste(cx);
                        } else {
                            strip.live(cx);
                        }
                    });
                }
                if !oversized {
                    self.send_user(stamp, pasted_text(&text), cx);
                }
            }
            Paste::Attach(offered) => self.offer(offered, cx),
            Paste::Nothing => {}
        }
    }

    /// The drop hook: files dropped anywhere on this terminal's pane, its veil included, are offered as a paste's are.
    fn dropped(&mut self, paths: &ExternalPaths, _: &mut Window, cx: &mut Context<Self>) {
        let offered: Vec<Offered> = paths.paths().iter().cloned().map(Offered::File).collect();
        if !offered.is_empty() {
            self.offer(offered, cx);
        }
    }

    /// Why this terminal can't take a path now, or `None` when it can. A live stream isn't enough: the last screen of a
    /// program that has ended stays connected (R-7BF1B), and the supervisor discards what is typed there without a word.
    fn unready(&self, cx: &App) -> Option<Unready> {
        if self.inert {
            return Some(Unready::Inert);
        }
        if !self.is_live() {
            return Some(Unready::Detached);
        }
        // A live terminal can lack a state while it shows a screen that never arrived whole. Nothing says then that its
        // program has ended, so it takes the path as usual.
        let ended = self
            .committed
            .as_ref()
            .and_then(|view| view.read(cx).state)
            .is_some_and(|state| state.exit.is_some());
        ended.then_some(Unready::Ended)
    }

    /// Paste and drop can upload files only when the terminal can take their paths. A new replay or the veil lifting
    /// from a live terminal clears a refusal.
    fn offer(&mut self, offered: Vec<Offered>, cx: &mut Context<Self>) {
        let Some(uploads) = self.attached_uploads(cx) else {
            return;
        };
        let unready = self.unready(cx);
        uploads.update(cx, |attachments, cx| match unready {
            None => attachments.attach(offered, cx),
            Some(why) => attachments.refuse(why, cx),
        });
    }

    /// Only the grid itself can start a recording. A composing key belongs to the input method.
    pub(crate) fn voice_focused(&self, window: &Window, _cx: &App) -> bool {
        self.focus.is_focused(window) && self.composition.marked().is_none()
    }

    /// Only a live agent terminal is a destination. Even the main tab can be a shell, and a retained
    /// exit screen can still have a live stream. The raw status matters only at delivery (R-3N5WK).
    fn voice_destination_status<'a>(&self, cx: &'a App) -> Option<&'a SessionStatus> {
        if !self.is_live()
            || self.inert
            || self.attachment.is_none()
            || crate::local_state::selected(cx).as_ref() != Some(&self.target.session)
            || self.committed.as_ref()?.read(cx).state?.exit.is_some()
        {
            return None;
        }
        self.agent_status(cx)
    }

    /// The session row describes the main program. Its exit and stop annotation
    /// have no bearing on the independent shell in a tab.
    fn main_row<'a>(&self, cx: &'a App) -> Option<&'a SessionRow> {
        if self.target.tab.is_some() {
            return None;
        }
        session::current_store(cx)?
            .read(cx)
            .collections()
            .get::<SessionRow>(&self.target.session)
    }

    /// The status the session row carries for the agent in this terminal, the blocked mark left aside (R-3N5WK). `None`
    /// for a shell, a tab's or a whole session's, and for a session no longer listed.
    fn agent_status<'a>(&self, cx: &'a App) -> Option<&'a SessionStatus> {
        let row = self.main_row(cx)?;
        (!row.info.launch.is_shell()).then_some(&row.info.status)
    }

    /// The controller explains shell refusals. Check that the agent terminal can still take input.
    pub(crate) fn voice_ready(&self, _window: &Window, cx: &App) -> Result<(), String> {
        if self.voice_destination_status(cx).is_none() {
            return Err("Voice dictation requires a connected, running agent.".into());
        }
        Ok(())
    }

    /// Whether a kept recording can be sent here or continued.
    pub(crate) fn voice_accepts_kept(&self, cx: &App) -> Result<(), Refusal> {
        if self.voice_destination_status(cx).is_some() {
            return Ok(());
        }
        let ended = self
            .committed
            .as_ref()
            .and_then(|view| view.read(cx).state.as_ref())
            .is_some_and(|state| state.exit.is_some());
        Err(if ended {
            Refusal::AgentEnded
        } else {
            Refusal::Disconnected
        })
    }

    /// The set is about to draw another tab, or the pane another session while it keeps this set mounted. This terminal
    /// keeps its stream but loses its mouse listeners, so it could miss the drag or release of a press held across the
    /// switch, and a later release here would open the link. The frame still on screen can deliver one more press, which
    /// [`AttachedTerminal::press`] ignores for the same reason.
    ///
    /// Nothing draws it either, so nothing would notice that focus and the pointer have gone elsewhere. The program is
    /// told here that it lost focus (R-CAP7W), and the hover ends here, or the scrollbar and an underlined link would
    /// still show on return with the pointer long gone. The next draw works out the real focus and reports it, and
    /// brings the hover back if the pointer is over the grid. Until then the hover listeners do nothing, since a move
    /// can arrive through that last frame too.
    pub(super) fn tab_hidden(&mut self, cx: &mut Context<Self>) {
        self.hidden = true;
        self.reconnect_busy = None;
        self.update_upload_visibility(cx);
        self.cancel_gesture(cx);
        self.window_focus = false;
        self.report_focus(false, cx);
        self.pointer_over = false;
        self.hover_link_at(None, cx);
        // A file link's check on the host ends with the hover (R-7V1TS), which the next draw sees to elsewhere.
        self.follow_files(cx);
        // The frame its links were painted in is going (R-ESYF1).
        if let Some(view) = &self.committed {
            view.read(cx).painted_grid.set(None);
        }
        self.leave_voice_target(Stopped::Switched, cx);
    }

    /// Forget a primary press that hasn't been released: its link click, its selection and the drag-copy notice it may
    /// raise (R-DVRZ1). A press held over the attachment messages goes too, whatever its button. Text the press itself
    /// selected is complete, so it's copied as its release would have done. A drag's unfinished highlight goes instead,
    /// since nothing copied it. Unlike [`AttachedTerminal::set_inert`], this keeps a pending paste and a notice already
    /// up. A press the program took through mouse reporting stays its own.
    ///
    /// Leave `press_visibility` alone. When another press is what cancels this one, capture may already have recorded
    /// the display for that new press, and without the record a link that must show its destination would never open.
    ///
    /// This runs on every press in the window, so it redraws only if it dropped something: a pending press holds the
    /// link's display closed, and dropping it can let the display come back.
    fn cancel_gesture(&mut self, cx: &mut Context<Self>) {
        self.drag_notice.pressed = None;
        self.strip_press = None;
        let link = self.link_press.take();
        if link.is_none() && self.select.is_none() {
            return;
        }
        cx.notify();
        let Some(gesture) = &self.select else {
            return;
        };
        let pressed = gesture.pressed;
        // Output during the press can drop the oldest lines and trim the selection with them. That isn't a drag, so
        // trim the press's own selection the same way before comparing.
        let untouched = !pressed.is_empty()
            && self.committed.as_ref().is_some_and(|view| {
                let view = view.read(cx);
                view.selection()
                    .is_some_and(|current| pressed.trim_before(view.oldest_line()) == Some(current))
            });
        if untouched {
            self.end_selection(None, cx);
            return;
        }
        self.select = None;
        if let Some(view) = &self.committed {
            view.update(cx, |view, cx| view.set_selection(None, cx));
        }
    }

    /// Whether a link press and a selection drag are pending, and whether anything is selected, for tests.
    #[cfg(test)]
    pub(super) fn gestures(&self, cx: &App) -> (bool, bool, bool) {
        let selected = self.committed.as_ref().unwrap().read(cx).selection();
        (
            self.link_press.is_some(),
            self.select.is_some(),
            selected.is_some(),
        )
    }

    /// A tab switch, outage or lost session ends capture, keeping what was said with the reason `why`, and permanently
    /// disqualifies recordings already on their way here. They still upload, and then wait for a new Send.
    pub(super) fn leave_voice_target(&mut self, why: Stopped, cx: &mut Context<Self>) {
        self.voice_destination += 1;
        let left = Undelivered::after_leaving(&why);
        if let Some(uploads) = self.attached_uploads(cx) {
            uploads.update(cx, |uploads, _| uploads.leave(left));
        }
        crate::voice::controller::interrupt_target(cx.entity_id(), why, cx);
    }

    /// Start watching for input and dialogs that would make an automatic Enter unsafe. Call this as soon as the
    /// user sends, since they can already type while the recorder delivers its last buffer. `window` must be the
    /// one drawing this terminal, because its open dialogs are part of the snapshot.
    pub(crate) fn voice_guard(&self, window: &Window, cx: &App) -> attachments::SubmitGuard {
        attachments::SubmitGuard::Terminal(VoiceGuard {
            destination: self.voice_destination,
            input: self.user_inputs,
            window: window.window_handle(),
            layer: layers::last_focus_layer(window, cx),
            can_submit: !layers::focus_layer_open(window, cx)
                && self.composition.marked().is_none(),
        })
    }

    /// Queue a recording for upload once [`Self::voice_accepts_kept`] has agreed to it. Pass the `guard` taken at
    /// Send. Without a snapshot, start watching here, before joining the queue. Time spent waiting
    /// behind a file upload counts either way. Text being composed right now also leaves Enter to the
    /// user, even if they had not started it at Send (R-D30DP). The agent can start asking a question at any point, so
    /// check its status only when deciding what to type.
    pub(crate) fn voice_attach(
        &mut self,
        id: RecordingId,
        guard: Option<attachments::SubmitGuard>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut guard = guard.unwrap_or_else(|| self.voice_guard(window, cx));
        // Typing and dialogs since Send leave a changed count or layer for `recording_input` to find. A composition the
        // user abandons before the upload finishes sends no input and leaves nothing, so look for one here too.
        if let attachments::SubmitGuard::Terminal(guard) = &mut guard {
            guard.can_submit &= self.composition.marked().is_none();
        }
        self.offer(vec![Offered::Recording(id, guard)], cx);
    }

    /// Return the paste and, only when Enter is withheld, whether the status was unknown.
    /// The caller posts the explanation after sending the group, since input clears the previous one.
    /// One input group keeps Enter behind the complete paste on the same
    /// attachment. The error says why it must not be typed: the user or the program has left the terminal it was sent
    /// to, the agent is waiting and might treat even the paste as an answer, or the session reads ended (R-D30DP).
    fn recording_input(
        &self,
        uploaded: &Uploaded,
        cx: &mut App,
    ) -> Result<(Vec<GridInput>, Option<Withheld>), Undelivered> {
        let (Some(preamble), Some(guard)) = (uploaded.voice_preamble(), uploaded.terminal_guard())
        else {
            return Err(Undelivered::Switched);
        };
        if self.hidden || guard.destination != self.voice_destination {
            return Err(uploaded.left().unwrap_or(Undelivered::Switched));
        }
        let Some(status) = self.voice_destination_status(cx) else {
            return Err(Undelivered::Disconnected);
        };
        // Only delivery asks whether the session reads ended. After a Restart the row can go on saying so until the
        // host's next refresh, so asking before recording or Send would refuse a running agent. Here the same lag costs
        // one more Send.
        let may_submit = match status {
            SessionStatus::Running | SessionStatus::Idle => true,
            // Nobody can say whether a question is up, which Enter would answer.
            SessionStatus::Unknown => false,
            SessionStatus::Waiting => return Err(Undelivered::Waiting),
            SessionStatus::Exited { .. }
            | SessionStatus::Error { .. }
            | SessionStatus::Interrupted => return Err(Undelivered::ReadEnded),
        };
        let mut group = pasted_text(&format!("{preamble} {}", uploaded.typed()));
        // If we can't inspect the window, we can't rule out an intervening dialog. As with a known
        // dialog, leave Enter to the user.
        if may_submit
            && guard.can_submit
            && guard.input == self.user_inputs
            && self.composition.marked().is_none()
            && guard
                .window
                .update(cx, |_, window, cx| {
                    layers::last_focus_layer(window, cx) == guard.layer
                        && !layers::focus_layer_open(window, cx)
                })
                .unwrap_or(false)
        {
            group.extend(committed_text("\r"));
            return Ok((group, None));
        }
        Ok((
            group,
            Some(if may_submit {
                Withheld::Changed
            } else {
                Withheld::Unknown
            }),
        ))
    }

    /// Type at the current cursor only if this terminal is shown and can take input at completion (R-FSQB0).
    /// Otherwise the path stays in the strip. Drawing this tab later never types it. A recording requires
    /// an uninterrupted visit from Send to delivery (R-D30DP).
    ///
    /// A waiting agent might treat even a paste as an answer, so it gets neither. Any other status, unknown included,
    /// still gets a file's path. No Enter follows it, and withholding it would lose the ordinary behavior on every host
    /// that can't tell what its agent is doing.
    fn attachment_uploaded(
        &mut self,
        attachments: Entity<Attachments>,
        uploaded: &Uploaded,
        cx: &mut Context<Self>,
    ) {
        if !attachments.read(cx).is_attached(cx.entity_id()) {
            return;
        }
        let unready = self.unready(cx);
        let attachment = self.attachment.filter(|_| unready.is_none());
        if let Some(id) = uploaded.recording() {
            match (self.recording_input(uploaded, cx), attachment) {
                (Ok((group, withheld)), Some(attachment)) => {
                    self.send_user(attachment, group, cx);
                    recordings::delivered(id, cx);
                    if let Some(reason) = withheld {
                        crate::voice::controller::withheld_send(cx.entity_id(), reason, cx);
                    }
                }
                (Err(why), _) => recordings::not_sent(id, why, cx),
                (Ok(_), None) => recordings::not_sent(id, Undelivered::Disconnected, cx),
            }
            return;
        }
        let why = match (unready, attachment) {
            _ if self.hidden => attachments::LANDED_WHILE_AWAY,
            (Some(why), _) => why.landed(),
            (None, None) => attachments::LANDED_NOT_TYPED,
            (None, Some(_)) if self.agent_status(cx) == Some(&SessionStatus::Waiting) => {
                attachments::LANDED_IN_QUESTION
            }
            (None, Some(attachment)) => {
                // The user may have started reading or selecting text during the upload
                // (R-FSQB0). The path still changes what a pending dictation would submit (R-D30DP).
                self.record_user_input(cx);
                self.send(attachment, pasted_text(&uploaded.typed()));
                return;
            }
        };
        attachments.update(cx, |attachments, cx| {
            attachments.not_typed(uploaded, why, cx);
        });
    }

    /// The cursor as it should be drawn now, and the blink's ticks held or dropped to match. Called from `render`:
    /// everything it reads redraws this owner when it changes, so working it out there cannot miss a change. A focus
    /// move and a window's activation redraw the whole window, and the blink's ticks notify this owner. Output notifies
    /// the shown view, not this owner (unless the terminal's state changed), but GPUI redraws a notified view's
    /// ancestors with it, so a program that turns the blink on reaches this too.
    fn cursor_phase(&mut self, window: &Window, cx: &mut Context<Self>) -> CursorPhase {
        let focused = self.is_live()
            && !self.inert
            && self.focus.is_focused(window)
            && ticker::is_active(window, cx);
        self.window_focus = self.focus_in_active_window(window);
        self.report_focus(self.window_focus, cx);
        if !focused {
            self.composition = TerminalComposition::default();
        }
        let blinks = focused
            && self.committed.as_ref().is_some_and(|view| {
                view.read(cx)
                    .cursor
                    .is_some_and(|cursor| cursor.visible && cursor.blink)
            });
        // A new handle starts the blink on its shown half, so a terminal that takes focus shows its cursor at once.
        if blinks != self.blink.is_some() {
            self.blink = blinks.then(|| ticker::blink(window, cx));
        }
        CursorPhase {
            focused,
            on: self.blink.as_ref().is_none_or(|blink| blink.is_on(cx)),
        }
    }

    /// Whether the pane holds focus in a window the platform says is active: the focus state focus reports carry
    /// (whether the program is live and asking is [`AttachedTerminal::report_focus`]'s question).
    ///
    /// It asks GPUI about the window, not the ticker (`ticker::is_active`), which the cursor uses: agent builds pin the
    /// ticker's notion of an active window on, because headless Mutter reports every window inactive, and a focus
    /// report taken from that pin would never tell a program its window went to the background, in the bridge runs
    /// that check exactly that on a Mac. The flip side: on headless Linux, where Mutter reports every window inactive,
    /// a program asking for reports always hears that it is unfocused, while the cursor (on the ticker's pin) shows
    /// the terminal focused. Only bridge runs there are affected, and none of them asks for reports today.
    ///
    /// A terminal out of view never holds it. Its handle can still be the focused one until the next frame, and a
    /// window coming to the front before that frame would report focus that no later draw of this terminal takes back.
    fn focus_in_active_window(&self, window: &Window) -> bool {
        !self.hidden && self.focus.is_focused(window) && window.is_window_active()
    }

    /// Tell the program that its terminal gained or lost focus, when it asked to hear about it (mode 1004), as the old
    /// app did: once whenever the state changes, and once with the current state when the program starts asking or a
    /// new attachment goes live. `focused` is [`AttachedTerminal::focus_in_active_window`], so switching to another app
    /// reports focus out, as a browser's blur did in the old app.
    ///
    /// Called while drawing (a focus move redraws the whole window), from the window's activation observer, as the
    /// terminal goes out of view ([`AttachedTerminal::tab_hidden`]), and where the program starts asking or a new
    /// attachment goes live, with the focus last seen. Not only while drawing, because a terminal out of view is not
    /// drawn, and because a redraw is only a request for a frame: on macOS a window that is hidden (Cmd-H, minimized,
    /// fully covered) draws none, so a report made only while drawing would miss the switch away and, the state being
    /// unchanged by the time it draws again, the switch back too.
    fn report_focus(&mut self, focused: bool, cx: &App) {
        let asking = self.is_live()
            && self
                .committed
                .as_ref()
                .is_some_and(|view| view.read(cx).state.is_some_and(|state| state.focus));
        let report = asking.then_some(focused);
        if report == self.reported_focus {
            return;
        }
        self.reported_focus = report;
        if let (Some(focused), Some(attachment)) = (report, self.attachment) {
            self.send(attachment, vec![GridInput::Focus { focused }]);
        }
    }

    /// Moving between sessions also hands off failures on tabs the user left hidden.
    pub(super) fn leave_session(&self, cx: &mut App) {
        self.remember_place(cx);
        self.files.update(cx, FileLinks::leave_session);
    }

    /// Hand off the current reading place without repeating the session's departure
    /// effects. A shell can finish a replay while the pane keeps it parked.
    pub(super) fn remember_place(&self, cx: &mut App) {
        if let Some(view) = &self.committed
            && view.read(cx).owns_place
        {
            // Returning to the bottom while disconnected also clears the save.
            let place = SavedPlace::capture(view.read(cx));
            crate::session_pane::remember_place(&self.target, self.agent_instance(), place, cx);
        }
    }

    /// The agent the stream must confirm before accepting any input. Shell tabs have no agent.
    pub(crate) fn agent_instance(&self) -> Option<&str> {
        self.agent_instance.as_deref()
    }

    /// The last frame can keep a terminal alive. End the stream before opening the next one under
    /// the same lease, but leave the upload queue with the session.
    pub(super) fn retire_replaced(&mut self, cx: &mut Context<Self>) {
        self.leave_voice_target(Stopped::AgentEnded, cx);
        let id = cx.entity_id();
        self.attachments
            .update(cx, |uploads, cx| uploads.detach_view(id, cx));
        self.retire(cx);
    }

    /// The UI session or the agent is gone. Close the stream, cancel delivery and drop the screens.
    fn retire(&mut self, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        self.retired = true;
        self.reconnect_busy = None;
        self.opener = None;
        if let Some(handle) = self.handle.take() {
            handle.close();
        }
        self.pump = None;
        self.restart = None;
        self.forget_faults = None;
        self.committed = None;
        self.select = None;
        self.staging = None;
        self.live = false;
        self.blink = None;
        self.paste = None;
        self.put_drag_notice_away(cx);
        self.files.update(cx, |files, cx| {
            if !self.hidden && !self.inert {
                files.covered(cx);
            }
            files.retire_copy();
            // A reset loses the status line even on a tab hidden behind another.
            // End the copy first so clearing the failure cannot restore its progress.
            files.leave_session(cx);
        });
        // A reset ends even background uploads. The UI session takes active queues first. This view may
        // still have strip lines to pass to its replacement (R-6YTCT).
        if let Some(uploads) = self.attached_uploads(cx) {
            uploads.update(cx, |uploads, cx| uploads.hand_over(cx));
        }
        cx.notify();
    }

    /// Paint and hit testing use the same translation from the grid into the pane.
    /// Before the first measurement the grid starts at the pane's origin.
    ///
    /// NOTE: The room is measured after the frame that draws it, so when the status line appears or goes away, the
    /// lift follows one frame later: for one frame the newest rows are clipped under a new band, or the screen keeps a
    /// lift it no longer needs. Accepted for the first milestone.
    fn placement(&self, shown: &TerminalView, cx: &App) -> Option<Placement> {
        let (scale, room) = (self.scale?, self.room?);
        let rows = u16::try_from(shown.rows.len()).unwrap_or(u16::MAX);
        let cell = shown.metrics.cell_size(shown.cols, rows, scale);
        let cell_height = cell.height;
        let frozen = shown
            .state
            .is_some_and(|state| state.alt_screen && state.exit.is_some());
        // Leave the same gutter as the live fit so the scrollbar cannot
        // cover the last column when the user reaches the right edge.
        let max_pan = if frozen {
            (f32::from(shown.cols) * cell.width + SCROLLBAR_WIDTH - f32::from(room.width)).max(0.)
        } else {
            0.
        };
        // Held notices take no room, so the screen is not lifted for a line nobody sees.
        let held = self.notices_held(cx);
        let exit_line = shown
            .state
            .and_then(|state| state.exit)
            .filter(|_| !held && self.target.tab.is_none());
        let band = !held && (self.status_line().is_some() || self.manual_reconnect_pending());
        let lifted_rows = lift_rows(
            rows,
            cell_height,
            f32::from(room.height),
            exit_line.is_some(),
            band || frozen,
        );
        Some(Placement {
            exit_line,
            pan: shown.pan.min(max_pan),
            max_pan,
            lift: f32::from(lifted_rows) * cell_height,
            lifted_rows,
            cell_height,
            rows,
        })
    }
}

/// The grid starts `pan` pixels to the left and `lift` pixels above the pane's clip.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    /// Reserve and draw the same row. A shell tab's exit can arrive before the tab disappears
    /// (R-X6VMT), so the stream can have an exit even when there's no line to make room for.
    exit_line: Option<ExitState>,
    /// Pixels clipped off the left, bounded again on each fit or text size change.
    pan: f32,
    max_pan: f32,
    lift: f32,
    /// Also used by navigation and selection so they agree with the physical clip.
    lifted_rows: u16,
    cell_height: f32,
    rows: u16,
}

/// The grid size that fits a `width` by `height` area (logical pixels, the pane less its padding) on a display of
/// `scale`, by the old app's fit: the cell of an 80x24 reference grid (a fixed reference keeps one fit from depending
/// on the previous answer), the scrollbar's column left out, never below 2x1 and never past 1000x1000. `None` for an
/// area with no room at all, as for a pane that has not been laid out, which proposes nothing.
///
/// Ported from the old app's `fit` and `proposeSize` (grid-terminal.js at the reference commit), which came from
/// @xterm/addon-fit 0.11.0's `proposeDimensions` (MIT; notices in `farhelm-input-mapping`'s LICENSE-PORTED, where the
/// cell rounding lives).
fn fit(metrics: CellMetrics, width: f32, height: f32, scale: f32) -> Option<(u16, u16)> {
    if !(width > 0. && height > 0.) {
        return None;
    }
    let cell = Geometry::for_character(
        f64::from(metrics.char_width),
        f64::from(metrics.char_height),
        80,
        24,
        f64::from(scale),
    )?;
    // The old fit read the container's CSS size with `parseInt`, so it saw whole pixels.
    let cols = ((f64::from(width.floor()) - f64::from(SCROLLBAR_WIDTH)) / cell.cell_width).floor();
    let rows = (f64::from(height.floor()) / cell.cell_height).floor();
    Some((
        cols.clamp(2., f64::from(MAX_DIMENSION)) as u16,
        rows.clamp(1., f64::from(MAX_DIMENSION)) as u16,
    ))
}

/// The user's Stop explains a signal, but the program may instead have handled
/// the signal and returned an exit code. Keep that code alongside the explanation.
fn exit_text(exit: ExitState, row: Option<&SessionRow>) -> String {
    use farhelm_proto::{
        LEGACY_STOP_BEFORE_START_ANNOTATION, STOP_ANNOTATION, STOP_BEFORE_START_ANNOTATION,
    };

    let annotation = row
        .filter(|row| matches!(row.info.status, SessionStatus::Exited { .. }))
        .and_then(|row| row.info.annotation.as_deref());
    let stop = match annotation {
        Some(STOP_ANNOTATION) => Some(("Stopped by user", STOP_ANNOTATION)),
        Some(STOP_BEFORE_START_ANNOTATION | LEGACY_STOP_BEFORE_START_ANNOTATION) => Some((
            "Stopped before it finished starting",
            STOP_BEFORE_START_ANNOTATION,
        )),
        _ => None,
    };
    match (exit, stop) {
        (ExitState::Code(code), Some((_, reason))) => {
            format!("Process exited with status {code} — {reason}")
        }
        (ExitState::Code(code), None) => format!("Process exited with status {code}"),
        (ExitState::Signal(_), Some((reason, _))) => reason.into(),
        (ExitState::Signal(signal), None) => chrome::signal_exit("The process", signal)
            .unwrap_or_else(|| format!("Process ended by signal {signal}")),
    }
}

/// What becomes of a key that is the program's (see [`program_input`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum KeyRoute {
    /// Send these messages: the key itself, as the input mapping encodes it.
    Send(GridInput),
    /// Leave the key to the platform's text input: the listener lets it propagate, and whatever text it commits (the
    /// character it types, a dead-key composition, an input method's string) arrives once, through the terminal's input
    /// handler ([`TerminalInputHandler`]).
    TextInput,
    /// Page through the history, -1 up and 1 down: Shift+PageUp or Shift+PageDown with more modifiers held, which the
    /// old app paged on too. The plain chords never get here: their bindings take them first.
    Page(i64),
    /// Nothing at all: the key is swallowed.
    Nothing,
}

/// What becomes of a key that is the program's, typed on `platform`: sent as a key, left to text input, or nothing.
///
/// `map_key` (`farhelm-input-mapping`, ported from the old app's key handling) decides. A key it sends is one
/// message: a `Key`, or a `Text` for Alt with a character no US key types. A key it leaves to text input (a Shift
/// letter, a space, an Option character on a Mac, a dead key, a key typed while an input method composes) goes to the
/// platform's text input, which commits text through the input handler, as the old app's hidden input element got its
/// text from the browser. A key it cancels and anything it does not handle send nothing. Its paging decision covers
/// Shift+PageUp and Shift+PageDown with any further modifiers, as the old app's key handling did; the keymap binds only
/// the plain chords, so the others page from here. Select all is the keymap's to make, which already gave its key to the
/// terminal, so it sends nothing here.
///
/// NOTE: A key routed to text input must keep propagating (GPUI hands a key's text to the input handler only then),
/// and a key sent here must not (or its text would arrive a second time through the handler). The listener's
/// `stop_propagation` follows the route for exactly that reason.
fn program_input(
    event: &KeyDownEvent,
    platform: Platform,
    composition: &mut Composition,
) -> KeyRoute {
    let keystroke = &event.keystroke;
    let native = event.native_key.as_ref().map(|native| NativeKey {
        identity: match &native.identity {
            NativeKeyIdentity::Xkb(name) => NativeIdentity::Xkb(name.as_ref()),
            NativeKeyIdentity::Mac(code) => NativeIdentity::Mac(*code),
        },
        shift: native.shift,
    });
    let key = KeyDown {
        native,
        modifiers: input_modifiers(keystroke.modifiers),
        key: &keystroke.key,
        key_char: keystroke.key_char.as_deref(),
        is_held: event.is_held,
        prefer_character_input: event.prefer_character_input,
    };
    let route = Route {
        terminal_focused: true,
        ..Route::default()
    };
    match map_key(key, platform, composition, route) {
        Decision::Send(input) => KeyRoute::Send(input),
        Decision::Text { cancel: false } | Decision::Composition => KeyRoute::TextInput,
        Decision::PageUp => KeyRoute::Page(-1),
        Decision::PageDown => KeyRoute::Page(1),
        Decision::Text { cancel: true }
        | Decision::AppShortcut
        | Decision::Suppress
        | Decision::SelectAll
        | Decision::Unhandled
        | Decision::Unsupported => KeyRoute::Nothing,
    }
}

/// How many rows the screen moves up to fit `room`: at most all of them, so no row is left half visible and the
/// newest rows (a program's latest output, a shell's prompt) are the ones that show.
///
/// With an `exit` line the screen needs a row more, and any shortfall lifts it, so the line never covers a row: the old
/// app's `layoutExit`. Without one, keep the last row in view when the status band takes space the fit ignores
/// or the grid is frozen at its original dimensions. Otherwise nothing is lifted, whatever the
/// shortfall: the fit sizes rows by an 80x24 reference cell while the grid is drawn with its own, so at fractional
/// scales (1.25, 1.75, 2.5) a fitted grid can be a pixel or two taller than its room, and lifting a whole row of a live
/// terminal away for that would hide its top row for nothing. The bottom few pixels are clipped instead.
fn lift_rows(rows: u16, cell_height: f32, room: f32, exit: bool, keep_bottom: bool) -> u16 {
    let rows_height = f32::from(rows) * cell_height;
    let needed = if exit {
        rows_height + cell_height
    } else if keep_bottom {
        rows_height
    } else {
        return 0;
    };
    let shortfall = needed - room;
    if shortfall > 0. && cell_height > 0. {
        rows.min((shortfall / cell_height - 1e-6).ceil() as u16)
    } else {
        0
    }
}

impl AttachedTerminal {
    /// The status line: the shared red band ([`chrome::status_banner`]). It sits above the grid in the pane's flow, as
    /// the old banner did, but the fit measures the whole pane, so showing or hiding it never resizes the program. The
    /// screen is lifted by whole rows (see [`lift_rows`]).
    fn banner(&self, line: StatusLine, cx: &mut Context<Self>) -> Banner {
        let owner = cx.weak_entity();
        // Reconnect is not offered under an inert terminal's veil, where Tab could still reach it.
        chrome::status_banner(line, !self.inert, move |cx| {
            let _ = owner.update(cx, |owner, cx| owner.reconnect(cx));
        })
    }

    /// The reconnect card over its scrim, its spinner at `step` (see "The reconnect card" in the module docs), drawn by
    /// [`chrome::reconnect_card`] with this terminal's Reconnect now and drop handler.
    fn reconnect_card(&self, step: u8, recovery: &Recovery, cx: &mut Context<Self>) -> AnyElement {
        let owner = cx.weak_entity();
        let dropped = cx.weak_entity();
        chrome::reconnect_card(
            step,
            recovery,
            &self.card_scroll,
            move |cx| {
                let _ = owner.update(cx, |owner, cx| owner.reconnect_now(cx));
            },
            move |paths, window, cx| {
                let _ = dropped.update(cx, |owner, cx| owner.dropped(paths, window, cx));
            },
            cx,
        )
    }

    /// Move the whole element so its text, backgrounds, links and selection agree.
    /// The exit line stays at the left of the pane even at the rightmost column.
    fn screen(
        &self,
        view: &Entity<TerminalView>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let shown = view.read(cx);
        let Some(placement) = self.placement(shown, cx) else {
            return vec![view.clone().into_any_element()];
        };
        let screen = div()
            .mt(px(-placement.lift))
            .ml(px(-placement.pan))
            .child(view.clone())
            .into_any_element();
        let Some(exit) = placement.exit_line else {
            return vec![screen];
        };
        let cell_height = placement.cell_height;
        // Reverse the terminal's defaults to distinguish the line from the program's output.
        let (fg, bg) = style::defaults(shown.state);
        // The lift reserves exactly one row. The signal number or stop reason can fall past the ellipsis,
        // so keep the full line in both the accessible name and the hover help.
        let words: SharedString = exit_text(exit, self.main_row(cx)).into();
        let help = (!self.inert).then(|| HoverHelp::tooltip(words.clone()));
        let id: SharedString = "terminal-exit".into();
        let line = div()
            .id(id.clone())
            .role(Role::Status)
            .aria_label(words.clone())
            .debug_selector(|| "terminal-exit".into())
            .absolute()
            .top(px(f32::from(placement.rows) * cell_height - placement.lift))
            .left_0()
            .right_0()
            .h(px(cell_height))
            .px(px(4.))
            .truncate()
            .font_family(TERMINAL_FONT)
            .text_size(shown.metrics.font_size())
            .line_height(px(cell_height))
            .text_color(bg.hsla(1.))
            .bg(fg.hsla(1.))
            .child(words);
        let line = components::with_hover_help(line, &id, help.as_ref(), false, None, window, cx);
        vec![screen, line.into_any_element()]
    }
}

impl Render for AttachedTerminal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_count::record("attached-terminal", cx);
        if self.hidden {
            self.hidden = false;
            self.update_upload_visibility(cx);
        }
        // Output can replace a held-back path without moving the pointer. The new hover starts its own check. This
        // holds for every held-back file panel, a file over the download limit's included: refusability only decides
        // what a click on the old path says, and must not keep the new path from being checked.
        if self.held_back_file.as_ref().is_some_and(|held| {
            self.committed
                .as_ref()
                .and_then(|view| view.read(cx).hovered_link())
                != Some(&held.link)
        }) {
            self.held_back_file = None;
            self.refusal_waits_for_hover = false;
        }
        if self.activation.is_none() {
            self.activation = Some(cx.observe_window_activation(window, |owner, window, cx| {
                owner.window_focus = owner.focus_in_active_window(window);
                owner.report_focus(owner.window_focus, cx);
            }));
        }
        // Handed to the shown view before it draws in this same frame, as a parent passes a child its props: the view's
        // own notify is not acted on while the frame is drawn, and is not needed, since the view draws next. That holds
        // only while the view stays uncached (drawn as a plain view in `screen`): a cached view would check whether it
        // is dirty against what was known before this frame, keep its old paint and show the old cursor.
        let phase = self.cursor_phase(window, cx);
        if let Some(view) = &self.committed {
            let (padding, pan) = self
                .placement(view.read(cx), cx)
                .map_or((0, 0.), |placement| (placement.lifted_rows, placement.pan));
            view.update(cx, |view, cx| {
                view.set_cursor_phase(phase, cx);
                // Once the pane widens, shrinking again starts where the user
                // last saw the grid, without reviving a discarded offset.
                view.pan = pan;
                // The layout and navigation agree before the uncached child draws in this frame.
                if view.viewport.set_top_padding(padding) {
                    view.update_shown();
                }
                // The host has no file at the hovered path, which may be two paths printed one per line. The view then
                // hovers the row's own path, and `follow_files`, later in this frame, checks that one.
                let missing = view.hovered_link().is_some_and(|link| {
                    self.files.read(cx).missing(&LinkRange::Grid(link.clone()))
                });
                if missing {
                    view.take_row_path();
                }
                let ready = view
                    .hovered_link()
                    .is_some_and(|link| self.file_hover_ready(link, cx));
                view.set_path_hover_ready(ready, cx);
            });
        }
        let state = self.committed.as_ref().and_then(|view| view.read(cx).state);
        let (_, ground) = style::defaults(state);
        // The placeholder goes by the stream's own line and its own recovery, held or not: while a notice is held back,
        // the pane shows neither it nor "Connecting", which would claim a catch-up that is not happening.
        let status = self.status_line();
        let held = self.notices_held(cx);
        let banner = status.clone().filter(|_| !held);
        let manual = !held && self.manual_reconnect_pending();
        let placeholder = self.connecting().then(|| {
            div()
                .debug_selector(|| "terminal-connecting".into())
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .p(px(PLACEHOLDER_PADDING))
                .text_size(px(PLACEHOLDER_TEXT))
                // With no screen yet, the terminal uses the same dark ground in both appearances.
                .text_color(theme::color(theme::DARK.fg_dim))
                .child(HostSentence::new("terminal-connecting").text(
                    if self.target.tab.is_some() {
                        SHELL_CONNECTING_TEXT
                    } else {
                        CONNECTING_TEXT
                    },
                ))
        });
        // The reconnect card, never under the veil and only while nothing holds it back (see "The reconnect card" in
        // the module docs). Its spinner turns only while it shows in an active window, like every spinner.
        let card = self.reconnecting()
            && !self.inert
            && !self.recovery_held
            && self.held(cx) == Hold::Nothing;
        let card = self.recovery.as_ref().filter(|_| card);
        // Recovery can be held back or finish between frames. Only a drawn card
        // obscures the line, including a save that finished under the scrim.
        if card.is_some() {
            self.files.update(cx, FileLinks::covered);
        }
        let spins = card.is_some_and(|recovery| !recovery.lasting_refusal())
            && ticker::is_active(window, cx);
        if spins != self.spinner.is_some() {
            self.spinner = spins.then(|| Spinner::start(window, cx));
        }
        self.reconnect_busy = chrome::busy_deadline(card, cx);
        let card = card.map(|recovery| {
            let step = self.spinner.as_ref().map_or(0, |spinner| spinner.step(cx));
            self.reconnect_card(step, recovery, cx)
        });
        let owner = cx.weak_entity();
        // Measures the room the screen has, below the status line and inside the padding, handed over after the frame
        // like the pane's fit. It is there before any screen is, so a first screen is placed in its first frame. It
        // also hands the platform the terminal's input handler for this frame (see "Input" in the module docs), which
        // GPUI takes only during paint and uses only while the pane holds focus.
        let room = {
            let owner = owner.clone();
            let focus = self.focus.clone();
            let text_input = self.text_input.clone();
            let inert = self.inert;
            canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| {
                    // An inert terminal is handed no text input: an input method composes nothing into it.
                    if !inert {
                        window.handle_input(
                            &focus,
                            ElementInputHandler::new(bounds, text_input),
                            cx,
                        );
                    }
                    // A selection drag follows the pointer anywhere in the window, and ends at the release wherever
                    // it happens, as the old app's document-level listeners did. Registered in every frame, not only
                    // in frames drawn while a drag is held: a press, its moves and its release can all arrive before
                    // the next frame (a fast drag, or the test bridge's), and a listener that waited for a frame to
                    // appear would miss them. Outside a drag they return at once.
                    // A press the program's mouse reporting took is followed the same way.
                    let moved = owner.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble {
                            let _ = moved.update(cx, |owner, cx| {
                                // First, since it may start the drag that the others then follow.
                                owner.strip_press_moved(event, window, cx);
                                owner.link_press_moved(event.position);
                                owner.report_moved(event, cx);
                                owner.drag_moved(event, cx);
                            });
                        }
                    });
                    // Another press, or another button's release, ends a click or drag under way (R-DVRZ1). On macOS
                    // GPUI maps Control-left to right separately on down and up, so pressing Control mid-click turns
                    // the left release into a right one, and the first press would wait for a later click's release.
                    // Capture sees events that something over the terminal keeps from the bubble phase, and runs before
                    // the grid starts a new press's own gesture.
                    let down = owner.clone();
                    window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture {
                            let _ = down.update(cx, Self::cancel_gesture);
                        }
                    });
                    let released = owner.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture {
                            if event.button != MouseButton::Left {
                                let _ = released.update(cx, Self::cancel_gesture);
                            }
                            return;
                        }
                        let _ = released.update(cx, |owner, cx| {
                            // Released in place: a click on the attachment messages, which does nothing.
                            owner.strip_press = None;
                            owner.report_released(event, cx);
                            if event.button == MouseButton::Left {
                                owner.drag_notice_released(event, cx);
                                owner.end_selection(Some(event), cx);
                                owner.link_released(event, window, cx);
                                // Hover lookups pause during a press; the pointer may rest on other text now. Only
                                // while it is over the grid: a release over a dialog covering the terminal must not
                                // underline a link through its scrim.
                                if owner.pointer_over {
                                    owner.hover_link_at(Some(event.position), cx);
                                }
                            }
                        });
                    });
                    let pointer = window.mouse_position();
                    window.defer(cx, move |_, cx| {
                        let _ =
                            owner.update(cx, |owner, cx| owner.grid_measured(bounds, pointer, cx));
                    });
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        };
        let screen = self
            .committed
            .as_ref()
            .map(|view| self.screen(view, window, cx))
            .unwrap_or_default();
        // In the body's padding box, as the old bar sat in its element's: over the right padding and the column the
        // fit leaves free (`SCROLLBAR_WIDTH`), the full height of the grid's area.
        let scrollbar = self.committed.as_ref().map(|view| {
            div()
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .w(px(SCROLLBAR_WIDTH))
                .child(self.scrollbar_element(view, cx))
        });
        let disclosure_anchor = self.place_disclosure(window, cx);
        // The whole pane as an anchor, for the drag-copy notice's placement: its tracker records the pane's bounds as
        // this frame is prepared, before the layer manager places the notice, where the pane's measurement (`fitted`)
        // is handed over only after the frame.
        let pane_anchor = Anchor::for_element("attached-terminal-pane-anchor", window, cx);
        let notice_anchor = self.place_drag_notice(&pane_anchor, window, cx);
        // The file links' download status line has the refused click's place, as the old app's one message line did:
        // a refusal stands in for it ([`FileLinks::status_line`]).
        let refusal = self
            .refusal_line(window, cx)
            .or_else(|| self.files_line(cx));
        let tunnel_notice = tunnels::notice_line(&self.tunnels, window, cx);
        // The attachments' strip, over the bottom right of the grid's area: it takes no room, so it never resizes the
        // program. Only its buttons take presses. Elsewhere a drag can still select text ([`AttachedTerminal::press`]).
        // While dictating, stack both in the same absolute box. A failure
        // can wrap to several lines and must not cover the Send button.
        let voice = crate::voice::overlay::for_surface(cx.entity_id(), cx).filter(|_| !self.inert);
        // The agent's own terminal also shows a recording kept at this session, unless a live one needs the place.
        let kept = (voice.is_none() && self.target.tab.is_none() && !self.inert)
            .then(|| crate::voice::recordings::kept(&self.target.session, cx))
            .flatten();
        let voice = match (voice, kept) {
            (Some(status), _) => Some(crate::voice::overlay::indicator(
                status,
                &self.refusal_line.presses,
                crate::voice::overlay::Placement::Terminal,
                window,
                cx,
            )),
            (None, Some(kept)) => Some(crate::voice::overlay::kept_bar(
                kept,
                self.voice_accepts_kept(cx),
                Ok(()),
                &crate::voice::overlay::Placement::Terminal,
                cx,
            )),
            (None, None) => None,
        };
        let attachment_strip = self.attachments.read(cx).strip_over(
            (!self.inert).then(|| self.attachments.downgrade()),
            &self.refusal_line.presses,
        );
        let bottom = match voice {
            Some(voice) => Some(voice.children(attachment_strip).into_any_element()),
            // Outside the grid's element, as the overlay below is, so that the terminal's key context doesn't reach the
            // strip: Tab and the scroll keys are the strip's own while it has focus.
            None => attachment_strip.map(|strip| {
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .items_end()
                    .child(strip)
                    .into_any_element()
            }),
        };
        // The refused click's explanation and the tunnel notice, stacked at the top of the grid's area so neither
        // hides the other. Drawn outside the grid's element: a press on the notice's Dismiss must not also be a press
        // on the terminal (a selection, a mouse report, a link under it), and its button must not sit inside the
        // terminal's key context, where Tab and Escape are the program's.
        // Neither the refusal line nor the tunnel notice (whose Dismiss Tab could reach) is drawn under the veil.
        let overlay = (!self.inert && (refusal.is_some() || tunnel_notice.is_some())).then(|| {
            div()
                .absolute()
                .top(px(PANE_PADDING + 4.))
                .left(px(PANE_PADDING + 4.))
                .right(px(PANE_PADDING + 4.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(refusal)
                .children(tunnel_notice)
        });
        let hovering_link = self.points_at_link(cx);
        // The grid's area is what takes focus and keys, not the whole pane: the status line above it holds a Take
        // control button, whose own Tab and Escape the terminal's key context would otherwise give to the program
        // (`actions::TERMINAL_KEYS` binds them to nothing there), leaving a focused button with no way off it.
        let inert = self.inert;
        let body = div()
            .id("terminal-grid")
            // An inert terminal takes no keys and no actions, and its key context goes with them: keys, the menu's
            // Copy, Paste and Select All, and Tab and Escape go on to the window as if the terminal were not focused.
            .when(!inert, |body| {
                body.key_context(actions::TERMINAL_CONTEXT)
                    .on_key_down(cx.listener(Self::key))
                    .on_action(cx.listener(Self::paste))
                    .on_action(cx.listener(Self::paste_via_file_upload))
                    .on_action(cx.listener(Self::select_all))
                    .on_action(cx.listener(Self::copy_selection))
                    .on_action(
                        cx.listener(|owner, _: &actions::ScrollTerminalPageUp, _, cx| {
                            owner.scroll_page(-1, cx)
                        }),
                    )
                    .on_action(
                        cx.listener(|owner, _: &actions::ScrollTerminalPageDown, _, cx| {
                            owner.scroll_page(1, cx)
                        }),
                    )
            })
            // Before anything handles the press (the layer manager closes popovers on a press outside them, the
            // destination display among them), decide whether a click on a link starting here may open it.
            .capture_any_mouse_down(cx.listener(|owner, event: &MouseDownEvent, window, cx| {
                // Dismissing a session outcome can move the grid under the pointer.
                // Leave the drag notice and link preview alone for the rest of that sequence.
                if focus::absorbs_click(event, cx) {
                    return;
                }
                // Any press in the terminal puts the drag-copy notice away, the scrollbar's too, which the bar keeps
                // from the bubble phase.
                owner.drag_notice_pressed(window, cx);
                // A repeated click on the upload strip's Dismiss never reaches `press`, but still closes the preview
                // of a link it uncovered. The preview must come back for the next independent click (R-EDBS2).
                if let Some(shown) = &mut owner.disclosure {
                    shown.pressed = true;
                }
                owner.press_visibility = if event.button == MouseButton::Left {
                    owner
                        .pressed_link(event.position, cx)
                        .map(|link| owner.click_visibility(&link, window, cx))
                } else {
                    None
                };
            }))
            .on_any_mouse_down(cx.listener(Self::press))
            // A link under the pointer shows the pointing hand, as the old app's hovered links did.
            .when(hovering_link, |body| body.cursor_pointer())
            .on_mouse_move(
                cx.listener(|owner, event: &MouseMoveEvent, _, cx| owner.hover_moved(event, cx)),
            )
            .on_scroll(cx.listener(Self::wheel))
            // Typing does not count as the pointer leaving: the old app kept the bar shown while the pointer stayed
            // over the terminal, keys or not.
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|owner, hovered: &bool, window, cx| {
                if owner.hidden {
                    return;
                }
                // The pointer did not leave: the link's own panel opened over it. Clearing the hover would close the
                // panel, uncover the pointer and open it again on the next frame, without end. Hold the panel back
                // instead, keeping the hover, until the pointer reaches another cell. Any panel is held back, and any
                // file panel is remembered, a file over the download limit's included, but only a downloadable file's
                // can have its click refused ([`HeldBackFile::refusal`]). Read readiness before the hold below
                // withdraws it.
                if !*hovered && owner.display_covers_pointer(window) {
                    // The last bounds of a dismissed panel can still cover the pointer.
                    let too_large = owner
                        .disclosure
                        .as_ref()
                        .filter(|shown| disclosure::too_tall_beside(&shown.drawn, shown.at))
                        .map(|shown| shown.link.uri.clone());
                    owner.held_back_file = owner
                        .disclosure
                        .as_ref()
                        .filter(|shown| shown.link.kind == LinkKind::Path)
                        .map(|shown| HeldBackFile {
                            refusal: owner.file_hover_ready(&shown.link, cx).then_some(
                                if too_large.is_some() {
                                    Hidden::NotVisible
                                } else {
                                    Hidden::Absent
                                },
                            ),
                            link: shown.link.clone(),
                        });
                    owner.hold_back(too_large);
                    cx.notify();
                    return;
                }
                if !*hovered {
                    owner.hover_link_at(None, cx);
                }
                if owner.pointer_over != *hovered {
                    owner.pointer_over = *hovered;
                    // Leaving shows the bar for the hold, as the old app's `mouseleave` did.
                    if *hovered {
                        cx.notify();
                    } else {
                        owner.hold_scrollbar(cx);
                    }
                }
            }))
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .p(px(PANE_PADDING))
            .child(
                div()
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .child(room)
                    .children(screen)
                    .children(disclosure_anchor)
                    .children(notice_anchor),
            )
            .children(scrollbar);
        // An inert terminal tracks no focus handle, so it holds none: focus it held is reported lost once a frame no
        // longer tracks it, and the coordinator sends it home (see `set_inert`).
        let body = if inert {
            body
        } else {
            // Dictation apps can ask what has focus before sending the paste shortcut. Without a role GPUI
            // leaves the grid out of that answer. The opening tab has its own input until this grid is live.
            // The program owns the line being edited. There's no field value to read or replace
            // with the contents of the grid.
            let body = body.when(self.is_live(), |body| {
                body.role(gpui::Role::MultilineTextInput)
                    .aria_label("Terminal")
            });
            focus::track(body, &self.focus, OnPress::Focus)
        };
        // Measures the whole pane, banner included (see `banner`). The measurement is handed over after the frame:
        // a notify during paint would be lost.
        let measure = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let scale = window.scale_factor();
                window.defer(cx, move |_, cx| {
                    let measured = owner
                        .update(cx, |owner, cx| {
                            owner.fitted(bounds, scale, cx);
                            owner.measured.clone()
                        })
                        .ok()
                        .flatten();
                    // Outside the update: the hook reaches the other terminals of the set, which may reach this one.
                    if let Some(measured) = measured {
                        measured(bounds, scale, cx);
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        div()
            .id("attached-terminal")
            // The one drop target: the whole pane, its status line and placeholder included, so a file dropped on a
            // terminal that is catching up or reconnecting is refused rather than ignored.
            .on_drop(cx.listener(Self::dropped))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(ground.hsla(1.))
            .children(banner.map(|line| {
                div()
                    .debug_selector(|| STATUS_BANNER_ID.into())
                    .child(self.banner(line, cx))
            }))
            .when(manual, |pane| {
                pane.child(
                    div()
                        .id(MANUAL_RECONNECT_ID)
                        .debug_selector(|| MANUAL_RECONNECT_ID.into())
                        .role(Role::Status)
                        .aria_label(MANUAL_RECONNECT_TEXT)
                        .child(Banner::new(MANUAL_RECONNECT_TEXT).neutral()),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    // The frame first, so the grid's content, the scrollbar among it, draws over its band, as the old
                    // inset shadow lay beneath the terminal's content.
                    .children(self.frame.map(|color| host_frame(color, cx)))
                    .child(body)
                    .children(overlay)
                    .children(bottom)
                    // The recording bar can move into the strip's place too.
                    .child(self.refusal_line.presses.guard()),
            )
            .children(placeholder)
            // Over the screen and the frame, and after the grid's area in Tab's order (see the module docs).
            .children(card)
            // Last, over everything the pane draws: the status line and the placeholder too. It takes drops as the pane
            // does, since it covers the pane, so a file dropped on the terminal's veil is refused, not lost; one dropped
            // on the card standing over it is ignored, as the old app ignored drops that missed the terminal.
            .children(
                self.inert
                    .then(|| inert_scrim(cx).on_drop(cx.listener(Self::dropped))),
            )
            .child(measure)
            .child(pane_anchor.track())
    }
}

// ---- Links -----------------------------------------------------------------------------------------------------------

/// How far, in pixels, a press on a link may wander before its release and still count as a click (the old app's
/// `CLICK_JITTER_PX`); R-Y6G4A: small pointer jitter still counts as a click, a drag never opens.
pub(crate) const CLICK_JITTER: f32 = 4.;

/// Who a click on a web link belongs to, from the Terminal settings' link choice (the shared preference
/// `terminal_link_click`; unset means intercept).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LinkClick {
    /// Farhelm opens the link; under mouse reporting the press is withheld from the program, with its drag and
    /// release, so a program that opens links itself cannot open a second tab from the same click.
    Intercept,
    /// Farhelm opens the link and the program gets the click too.
    Both,
    /// The program alone gets the click; Farhelm opens nothing.
    Program,
}

impl LinkClick {
    /// The current choice, from the helm's preferences; intercept when they have not arrived or say nothing else.
    fn current(cx: &App) -> Self {
        let preferences = session::current_store(cx).and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<Preferences>(PREFERENCES_KEY)
                .and_then(|preferences| preferences.terminal_link_click.clone())
        });
        match preferences.as_deref() {
            Some("both") => LinkClick::Both,
            Some("program") => LinkClick::Program,
            _ => LinkClick::Intercept,
        }
    }
}

/// What survives the loss of the panel and its host check. Even an over-limit file needs a link identity
/// so replacing the path ends the hold. Only a downloadable file has a refusal to repeat (R-8CCXS).
struct HeldBackFile {
    /// The link whose panel was held back.
    link: TerminalLink,
    /// Keep the reason because the next click may ask to copy instead of download.
    refusal: Option<Hidden>,
}

/// A primary press that landed on a link, followed to its release: the link it was on, and where it was pressed, so a
/// release on the same link within [`CLICK_JITTER`] of the press is a click.
struct LinkPress {
    link: TerminalLink,
    at: Point<Pixels>,
    /// The disposition of the disclosure at mouse down, before the layer manager can close the panel or the cover.
    visibility: Result<(), Hidden>,
    /// What the helm had established at mouse down. A reply at release cannot authorize an earlier press.
    destination: tunnels::Destination,
    /// The file disclosure the press was about ([`disclosure::file_press_counts`]). A new stat cannot borrow that
    /// panel's authorization even if the terminal restores the original path text before release.
    file_disclosure: Option<u64>,
    /// A hold at press time can explain a refusal but can never authorize a transfer.
    file_held_back: Option<Hidden>,
    /// A later press of a double- or triple-click. Its release opens nothing, since the first click already did what the
    /// link does; it can only refuse again ([`AttachedTerminal::link_released`]).
    repeated: bool,
}

/// Whether `link` is held to the strict rule for printed addresses (the grid model's `web_target`): a printed one is, a
/// program's hyperlink may spell its target in any way that parses.
fn is_printed(link: &TerminalLink) -> bool {
    link.kind == LinkKind::Text
}

/// The web address a click on `link` opens: a printed address by the strict rule for text, a program's hyperlink by
/// its parsed scheme (the grid model's `web_target`). `None` for anything else, which a click never opens.
fn link_web_target(link: &TerminalLink) -> Option<String> {
    web_target(&link.uri, is_printed(link)).map(|url| url.to_string())
}

impl AttachedTerminal {
    /// The view cell under `position` (window coordinates) for links, as (column, row) of what is shown: `None` off
    /// the shown screen (the old app's `linkCell`). Unlike a selection's position, nothing clamps to the edge. Also
    /// `None` where the attachment messages lie over the screen: a link the user can't see is not one they point at
    /// or click (R-2VP7A, R-QGTVP).
    fn link_cell(&self, position: Point<Pixels>, cx: &App) -> Option<(u16, u16)> {
        if self.attachments.read(cx).covers(position) {
            return None;
        }
        let origin = self.grid_origin?;
        let view = self.committed.as_ref()?.read(cx);
        let placement = self.placement(view, cx)?;
        let cell = self.cell(cx)?;
        let local_x = f32::from(position.x - origin.x);
        if local_x < 0. || local_x >= f32::from(self.room?.width) {
            return None;
        }
        let x = local_x + placement.pan;
        let y = f32::from(position.y - origin.y) + placement.lift;
        let width = f32::from(view.cols) * cell.width;
        let height = f32::from(placement.rows) * placement.cell_height;
        if !(x >= 0. && x < width && y >= placement.lift && y < height) {
            return None;
        }
        Some((
            (x / cell.width).floor() as u16,
            (y / placement.cell_height).floor() as u16,
        ))
    }

    /// The line position under `position` for links: [`AttachedTerminal::link_cell`]'s cell, by the line its row
    /// shows; `None` on the notice line, which holds no link.
    fn link_position(&self, position: Point<Pixels>, cx: &App) -> Option<Position> {
        let (col, row) = self.link_cell(position, cx)?;
        let view = self.committed.as_ref()?.read(cx);
        if view.row_is_notice(row) {
            return None;
        }
        Some(Position {
            line: view.line_at_row(row)?,
            col,
        })
    }

    /// The pointer rests on `position` with no press under way: tell the view, which finds the link there. Reaching
    /// another cell counts as hovering again, after a refused click or a display put away with no press (Escape), and
    /// redraws so the display shows again.
    fn hover_link_at(&mut self, position: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let was = self
            .hover_point
            .and_then(|position| self.link_cell(position, cx));
        self.hover_point = position;
        let cell = position.and_then(|position| self.link_cell(position, cx));
        if cell != was {
            self.held_back_file = None;
            // Reaching another cell counts as hovering again, after a refused click or a display put away with no
            // press (Escape). Nothing else redraws for a move within one link, so ask for the frame that shows it.
            let dismissed = self
                .disclosure
                .as_ref()
                .is_some_and(|shown| shown.dismissed_at.is_some());
            if std::mem::take(&mut self.refusal_waits_for_hover) || dismissed {
                cx.notify();
            }
        }
        if let Some(view) = self.committed.clone() {
            let before = view.read(cx).hovered_link().cloned();
            view.update(cx, |view, cx| view.set_hover(cell, cx));
            // Moving directly from one link to another can withdraw the pointing hand and start a new check.
            if view.read(cx).hovered_link() != before.as_ref() {
                cx.notify();
            }
        }
        if self.refusal_target.is_some() && !self.refusal_still_raised(cx) {
            self.refusal_target = None;
            cx.notify();
        }
    }

    /// Where a pointer rests on the first place the screen shows `needle` ([`TerminalView::find_shown`]): the centre of
    /// that cell in window coordinates, checked to map back to the same cell ([`AttachedTerminal::link_cell`] is the
    /// inverse), so the destination display is anchored where a real pointer would have put it.
    #[cfg(any(feature = "agent", test))]
    pub(super) fn place_of(&self, needle: &str, cx: &App) -> Option<Point<Pixels>> {
        let origin = self.grid_origin?;
        let view = self.committed.as_ref()?.read(cx);
        let (col, row) = view.find_shown(needle)?;
        let placement = self.placement(view, cx)?;
        let cell = self.cell(cx)?;
        let position = gpui::point(
            origin.x + px((f32::from(col) + 0.5) * cell.width - placement.pan),
            origin.y + px((f32::from(row) + 0.5) * placement.cell_height - placement.lift),
        );
        (self.link_cell(position, cx) == Some((col, row))).then_some(position)
    }

    /// Rest the hover on the middle of the first place the screen shows `needle` ([`TerminalView::find_shown`]), as
    /// a pointer resting there would, and say whether the screen showed it. For an agent build's staged file hover
    /// ([`hover_staged_file`]); the hover lasts until the grid sees the pointer move or leave.
    #[cfg(any(feature = "agent", test))]
    fn hover_text(&mut self, needle: &str, cx: &mut Context<Self>) -> bool {
        match self.place_of(needle, cx) {
            Some(position) => {
                self.hover_link_at(Some(position), cx);
                true
            }
            None => false,
        }
    }

    /// The hovered link a primary press at `position` landed on: the link the pointer is over, not one found anew at
    /// the press (the old app's rule).
    fn pressed_link(&self, position: Point<Pixels>, cx: &App) -> Option<TerminalLink> {
        let cell = self.link_position(position, cx)?;
        let view = self.committed.as_ref()?.read(cx);
        view.hovered_link()
            .filter(|link| link.covers(cell))
            .cloned()
    }

    /// Whether a primary press on `link` under mouse reporting is withheld from the program: in intercept mode, for a
    /// link Farhelm would open, the press and its drag and release are Farhelm's alone (the old app's
    /// `interceptLinkPress`): a printed web address or a program's hyperlink to one.
    fn withholds_press(link: &TerminalLink, cx: &App) -> bool {
        LinkClick::current(cx) == LinkClick::Intercept && link_web_target(link).is_some()
    }

    /// Whether a press that began in this terminal is still held, during which the hovered link stays as it was.
    fn pressing(&self) -> bool {
        self.link_press.is_some()
            || self.strip_press.is_some()
            || self.select.is_some()
            || self.reporting != 0
    }

    /// The pointer moved during a press on a link: once it is farther than [`CLICK_JITTER`] from the press, the press
    /// is a drag and opens nothing at its release.
    fn link_press_moved(&mut self, position: Point<Pixels>) {
        let Some(press) = &self.link_press else {
            return;
        };
        let moved = position - press.at;
        if f32::from(moved.x).hypot(f32::from(moved.y)) > CLICK_JITTER {
            self.link_press = None;
        }
    }

    /// The primary button came up: a press on a link that is released on the same link, still in the text, within
    /// the jitter, with nothing selected, is a click, and opens the link's web address in the browser with no prompt
    /// (R-MMYJW) unless the link choice leaves clicks to the program. A link that has a destination display (a
    /// program's hyperlink, or a printed address with a tunnel hint) opens only while that display is fully visible
    /// and has been on screen; otherwise the click is refused, and says why at the top of the terminal. On a Mac, both
    /// loopback clicks need the helm's answer before mouse down. Cmd alone on a remote loopback link opens it through a
    /// tunnel ([`super::tunnels`]) instead of as printed, or is refused when no tunnel can carry the link (R-47Y29). A
    /// click on a file link (a printed path) goes to its host check instead ([`super::files`]), whatever the link
    /// choice, and never reaches the browser. A program's hyperlink that is not a web address is never pressed here: the
    /// view finds no link over it ([`TerminalView::link_at`]).
    ///
    /// Only the first click of a double- or triple-click opens the link, or it would open twice (R-MMYJW, R-M5XPE). The
    /// press of a later one has cleared a refused click's explanation, though, so while a web link or downloadable
    /// file is held back, the release refuses again (R-MMYJW, R-M5XPE). It does so
    /// even over the word or line that its press selected.
    fn link_released(&mut self, event: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(press) = self.link_press.take() else {
            return;
        };
        if press.repeated && !self.refusal_waits_for_hover {
            return;
        }
        let moved = event.position - press.at;
        if f32::from(moved.x).hypot(f32::from(moved.y)) > CLICK_JITTER {
            return;
        }
        let Some(view) = self.committed.clone() else {
            return;
        };
        let still = self
            .link_position(event.position, cx)
            .and_then(|cell| view.read(cx).link_at(cell));
        if still.as_ref() != Some(&press.link)
            || !press.repeated && view.read(cx).selected_text().is_some()
        {
            return;
        }
        // A file link goes to its check ([`FileLinks::clicked`]) whatever the link choice, and its press was not
        // withheld from a program under mouse reporting ([`AttachedTerminal::withholds_press`] asks about web links
        // only): both as in the old app at the reference commit. There the release activated whatever link the press
        // was on, reporting or not (grid-terminal.js:1684-1688, the press reported at :1787 unless withheld); only a
        // web link could be withheld (terminal.js:4338-4342 passes `link.web`, which `interceptLinkPress` in
        // terminal-links.js:171-172 requires, and a file link's `web` is false, terminal.js:1033 and :1089); and a file
        // link's activation downloaded without reading the link choice (terminal.js:1050 and :1104), which only
        // `activateWeb` passed on (terminal.js:1012).
        if press.link.file_path().is_some() {
            let refusal = if let Some(reason) = press.file_held_back {
                self.files.update(cx, |files, cx| files.clear_status(cx));
                Some(reason)
            } else {
                // A normal press closes the layer but keeps its disclosure record until release. Replacing the hover
                // replaces that record, even if the same printed path comes back before mouse-up.
                let Some(shown) = self
                    .disclosure
                    .as_ref()
                    .filter(|shown| Some(shown.generation) == press.file_disclosure)
                else {
                    return;
                };
                let released = disclosure::visibility(&shown.drawn, window, cx);
                let modifiers = event.modifiers;
                let link = LinkRange::Grid(press.link.clone());
                self.files.update(cx, |files, cx| {
                    files.clicked(
                        &link,
                        press.visibility,
                        released,
                        modifiers,
                        window.window_handle(),
                        cx,
                    )
                })
            };
            let action = ClickAction::of(event.modifiers, self.platform);
            if let Some(reason) = refusal
                && let Some(words) = reason.file_words(action)
            {
                self.refuse(words, press.link.clone(), Err(reason), cx);
                self.held_back_file = Some(HeldBackFile {
                    link: press.link,
                    refusal: Some(reason),
                });
            }
            return;
        }
        if LinkClick::current(cx) == LinkClick::Program {
            return;
        }
        // Only a web address opens. The view already finds no link over a program's hyperlink to another scheme, so
        // this refuses nothing that could be pressed; it keeps the opener's own rule next to the opening.
        let Some(target) = link_web_target(&press.link) else {
            return;
        };
        let current = self.destination(&press.link, cx);
        let route =
            press
                .destination
                .admit(current, press.visibility, event.modifiers, self.platform);
        // A held-back link can become one that opens: a localhost address refused before the helm's tunnel answer, once
        // the answer is in. Only a new click opens it. The later click's press took the explanation down, so it is
        // refused again rather than dropped in silence (R-MMYJW).
        let route = if press.repeated {
            route.and(Err(tunnels::DESTINATION_CHANGED))
        } else {
            route
        };
        match route {
            // The link as printed: the helm rewrites it to the tunnel's local address.
            Ok(tunnels::Route::Tunnel) => {
                let mark = Mark::take(cx);
                let uri = press.link.uri.clone();
                self.tunnels
                    .update(cx, |tunnels, cx| tunnels.open(uri, &mark, window, cx));
            }
            Ok(tunnels::Route::Browser) => cx.open_url(&target),
            Err(reason) => {
                self.refuse(reason, press.link, press.visibility, cx);
                // The refusal takes the file status line's place, as it took the old app's one message's.
                self.files.update(cx, |files, cx| files.clear_status(cx));
            }
        }
    }

    /// Refuse the click on `link` with `words`: show them, raised above the approval cards while the pointer is still on
    /// the link, and hold its panel back until the pointer reaches another cell. A file cover can show up as late
    /// as release, so use the visibility that actually refused the click.
    fn refuse(
        &mut self,
        words: &'static str,
        link: TerminalLink,
        visibility: Result<(), Hidden>,
        cx: &mut Context<Self>,
    ) {
        self.refusal = Some(words.into());
        // A repeat click on a link already held back for its size sees `NotVisible` too, so the reason carries over.
        self.hold_back((visibility == Err(Hidden::NotVisible)).then(|| link.uri.clone()));
        self.refusal_target = Some(RefusalTarget::Link(link));
        cx.notify();
    }

    /// Hold the link panel back until the pointer reaches another cell. `too_large` is where the link goes whose panel
    /// didn't fit the window, when that is why ([`AttachedTerminal::held_back_too_large`]).
    fn hold_back(&mut self, too_large: Option<String>) {
        self.refusal_waits_for_hover = true;
        self.held_back_too_large = too_large;
    }

    /// Where the session's tunnels say `link` leads ([`Tunnels::destination`]), whatever the link choice.
    fn destination(&self, link: &TerminalLink, cx: &App) -> tunnels::Destination {
        self.tunnels
            .read(cx)
            .destination(&link.uri, is_printed(link), self.platform, cx)
    }
}

/// The destination display of the link the pointer rests on: a program's hyperlink, a printed address with a tunnel
/// hint, or a file link whose host check found a downloadable file or one over the download limit
/// ([`super::files`]).
struct Disclosure {
    /// The link it is for: a program's hyperlink, a printed address with a tunnel hint, or a file link.
    link: TerminalLink,
    /// The tunnel hint it ends with, for a remote host's loopback link on a Mac, whether or not a tunnel can carry it.
    hint: Option<HostSentence>,
    /// Where the pointer was when it opened, which it stays anchored by while the pointer rests on the link.
    at: Point<Pixels>,
    /// Which display this is, counting every one this terminal opened: its anchor's key, so each display has an anchor
    /// of its own and a new one never reuses an old one's.
    generation: u64,
    /// Its layer once opened. A display whose layer has closed (a press elsewhere, Escape, a reset) shows nothing.
    layer: Option<LayerId>,
    /// Where the display was last drawn; a click checks it was fully visible and had been on screen.
    drawn: super::disclosure::Drawn,
    /// Whether a press in the terminal came since it opened. A press closes it (the layer manager closes a popover on
    /// any press outside it) and it comes back once the press ends, so a second click works; closed with no press (by
    /// Escape, chiefly), it stays closed while the pointer rests, rather than reopening at once and losing the Escape.
    pressed: bool,
    /// The cell the pointer rested on when it was found closed with no press since it opened ([`Disclosure::pressed`]):
    /// it stays closed until the pointer reaches another cell, which counts as hovering again.
    dismissed_at: Option<(u16, u16)>,
}

impl AttachedTerminal {
    /// The hovered link when it gets a destination display, with the tunnel hint the display ends with: a program's
    /// hyperlink to a web address always, since its text need not resemble where it goes; a printed web address only
    /// when the session's tunnels give it a hint (a remote host's loopback address on a Mac), since otherwise what it
    /// shows is what opens. A file link needs a host check that found a downloadable file, or one over the download
    /// limit, before it gets a disclosure ([`super::files`]).
    fn disclosed_link(&self, cx: &App) -> Option<(TerminalLink, Option<HostSentence>)> {
        let view = self.committed.as_ref()?.read(cx);
        let link = view.hovered_link()?;
        if link.file_path().is_some() {
            return self
                .file_hover_disclosed(link, cx)
                .then(|| (link.clone(), None));
        }
        link_web_target(link)?;
        let hint = self.tunnel_hint(link, cx);
        (matches!(link.kind, LinkKind::Osc { .. }) || hint.is_some()).then(|| (link.clone(), hint))
    }

    /// The same ready hover drives the underline, pointing hand and click. A changed hover starts over even when the
    /// new link's cells and path would match the looser identity used at click release. A file over the download limit
    /// is never ready: it gets a disclosure ([`AttachedTerminal::file_hover_disclosed`]) and nothing that invites a
    /// click.
    fn file_hover_ready(&self, link: &TerminalLink, cx: &App) -> bool {
        let files = self.files.read(cx);
        !self.refusal_waits_for_hover
            && files.tracking().and_then(LinkRange::grid) == Some(link)
            && files.ready_for(&LinkRange::Grid(link.clone()))
    }

    /// Whether the hovered file link gets its disclosure: the same hover as [`AttachedTerminal::file_hover_ready`],
    /// but for a file over the download limit too, whose disclosure explains why the path does nothing.
    fn file_hover_disclosed(&self, link: &TerminalLink, cx: &App) -> bool {
        let files = self.files.read(cx);
        !self.refusal_waits_for_hover
            && files.tracking().and_then(LinkRange::grid) == Some(link)
            && files
                .disclosure_stat(&LinkRange::Grid(link.clone()))
                .is_some()
    }

    /// Follow the hovered path after the frame. Pending and unsuccessful checks are tracked without a popover.
    fn follow_files(&self, cx: &mut Context<Self>) {
        let wanted = self
            .committed
            .as_ref()
            .and_then(|view| view.read(cx).hovered_link())
            .filter(|link| link.kind == LinkKind::Path && !self.refusal_waits_for_hover);
        if self.files.read(cx).tracking().and_then(LinkRange::grid) != wanted {
            let (files, platform) = (self.files.clone(), self.platform);
            let wanted = wanted.cloned().map(LinkRange::Grid);
            cx.defer(move |cx| files.update(cx, |files, cx| files.follow(wanted, platform, cx)));
        }
    }

    /// Ask for the session's tunnels the first time the pointer rests on a loopback link on a Mac, which is when the
    /// hover and its clicks first depend on them. The read goes out after this frame: the owner is drawing.
    fn request_tunnels(&mut self, cx: &mut Context<Self>) {
        let loopback = self
            .committed
            .as_ref()
            .and_then(|view| view.read(cx).hovered_link())
            .is_some_and(|link| tunnels::loopback_link(&link.uri, is_printed(link)).is_some());
        tunnels::follow_loopback_hover(&self.tunnels, loopback, self.platform, cx);
    }

    /// What the terminal takes from the pushed state, on every change of it: the tunnel reads that are due
    /// ([`AttachedTerminal::keep_tunnels_current`]) and the frame's color ([`AttachedTerminal::frame_color`]), redrawn
    /// only when that changed.
    fn follow_store(&mut self, cx: &mut Context<Self>) {
        self.keep_tunnels_current(cx);
        self.follow_text_size(cx);
        let frame = self.frame_color(cx);
        if frame != self.frame {
            self.frame = frame;
            cx.notify();
        }
    }

    /// The color the thin frame around this session's terminal takes ([`chrome::frame_color`]).
    fn frame_color(&self, cx: &App) -> Option<HostColor> {
        chrome::frame_color(&self.target.session, cx)
    }

    /// Draw at the current text size ([`super::text_size::current`]) when it changed: re-measure the cell, hand the new
    /// metrics to the views, and redraw, after which the pane's fit sends the program its new rows and columns. Every
    /// open terminal does this, so they step together.
    fn follow_text_size(&mut self, cx: &mut Context<Self>) {
        let size = super::text_size::current(cx);
        if size == self.text_size {
            return;
        }
        // Recorded only once measured, so a size the text system could not measure is tried again at the next change.
        let Some(metrics) = CellMetrics::measure(size, cx) else {
            tracing::warn!(
                points = size.points(),
                "could not measure the terminal font at its new size"
            );
            return;
        };
        self.text_size = size;
        self.metrics = metrics;
        for view in [self.committed.clone(), self.staging.clone()]
            .into_iter()
            .flatten()
        {
            view.update(cx, |view, cx| view.set_metrics(metrics, cx));
        }
        cx.notify();
    }

    /// Whether the terminal is inert ([`AttachedTerminal::set_inert`]), for tests.
    #[cfg(test)]
    pub(crate) fn is_inert(&self) -> bool {
        self.inert
    }

    /// The frame's color as last taken from the pushed state, for tests.
    #[cfg(test)]
    pub(crate) fn frame(&self) -> Option<HostColor> {
        self.frame
    }

    /// The cell the grid is fitted and drawn at, for tests that check a terminal opened at the current text size.
    #[cfg(test)]
    pub(crate) fn metrics(&self) -> CellMetrics {
        self.metrics
    }

    /// Read the session's tunnels when they are due ([`Tunnels::stale`]): as a remote session's terminal opens, so its
    /// pill lists them at once, and whenever the shared consent changed since the last read. Called by the store
    /// observer, never while drawing; the read goes out after the update that called it. The list may be shared by a
    /// session's terminals ([`AttachedTerminal::sharing`]), which all hear the same store change and all find it due,
    /// so the deferred read asks again: the first one sent makes it current for the rest.
    fn keep_tunnels_current(&mut self, cx: &mut Context<Self>) {
        let remote = tunnels::session_is_remote(&self.target.session, cx);
        if self.tunnels.read(cx).stale(remote, cx) {
            let tunnels = self.tunnels.clone();
            cx.defer(move |cx| {
                tunnels.update(cx, |tunnels, cx| {
                    if tunnels.stale(remote, cx) {
                        tunnels.refresh(cx);
                    }
                })
            });
        }
    }

    /// The pill for this session's open tunnels, with the narrowest it shrinks to, for the session's top row to place in
    /// its left region; `None` while there are none ([`tunnels::pill`]).
    pub(crate) fn tunnel_pill(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<TunnelPill> {
        tunnels::pill(&self.tunnels, window, cx)
    }

    /// The tunnel hint `link` gets in its destination display, if the session's tunnels give it one.
    fn tunnel_hint(&self, link: &TerminalLink, cx: &App) -> Option<HostSentence> {
        if LinkClick::current(cx) == LinkClick::Program {
            return None;
        }
        self.destination(link, cx).hint()
    }

    /// Decide the tunnel offer, the file opening hint and the opening modifier for `platform` instead of this
    /// machine's, so tests on any machine cover both platforms. A file hover's opening modifier follows it from the
    /// next check, and the opening hint from the next disclosure.
    #[cfg(test)]
    pub(crate) fn set_platform(&mut self, platform: Platform) {
        self.platform = platform;
    }

    /// Where the current destination display was last drawn, for tests that stage one past the window's edge.
    #[cfg(test)]
    pub(crate) fn disclosure_drawn(&self) -> Option<super::disclosure::Drawn> {
        self.disclosure.as_ref().map(|shown| shown.drawn.clone())
    }

    /// Whether a click on this held path has an explanation. An over-limit file also suppresses the panel
    /// but stays silent.
    #[cfg(test)]
    pub(super) fn file_disclosure_held_back(&self, path: &str) -> bool {
        self.held_back_file
            .as_ref()
            .filter(|held| held.refusal.is_some())
            .and_then(|held| held.link.file_path())
            .as_deref()
            == Some(path)
    }

    /// Whether the panel is suppressed until the pointer reaches another cell, whatever it was for. A file over the
    /// download limit's panel held back over its pointer shows here and not in
    /// [`AttachedTerminal::file_disclosure_held_back`], which tracks only panels a click could be refused for.
    #[cfg(test)]
    pub(super) fn display_waits_for_hover(&self) -> bool {
        self.refusal_waits_for_hover
    }

    /// Stage a refused open in the screenshot scene. The pointer dispatch and cover check are exercised by the
    /// attached-terminal tests. The scene pins only where the result draws.
    #[cfg(test)]
    pub(crate) fn stage_covered_refusal(&mut self) {
        self.refusal = Some(Hidden::Covered.link_words().into());
        self.hold_back(None);
        self.refusal_target = Some(RefusalTarget::Golden);
    }

    /// Keep the scrollbar visible in the status screenshot so it shows the lift's effect on the thumb.
    #[cfg(test)]
    pub(crate) fn stage_scrollbar(&mut self) {
        self.pointer_over = true;
    }

    /// The terminal's file links, for tests: they hand in the fake transfers and read the clicks a check admitted.
    #[cfg(test)]
    pub(crate) fn files(&self) -> &Entity<FileLinks> {
        &self.files
    }

    /// The underlines from the same committed grid that resolves the hovered link.
    #[cfg(test)]
    pub(super) fn underlined_rows(&self, cx: &App) -> Vec<(usize, std::ops::Range<u16>)> {
        self.committed
            .as_ref()
            .map_or_else(Vec::new, |view| view.read(cx).underlined_rows())
    }

    /// The session's tunnels: tests answer their reads and check their notice, and the terminal set hands the agent
    /// terminal's to its tabs.
    pub(crate) fn tunnels(&self) -> &Entity<Tunnels> {
        &self.tunnels
    }

    /// The attachment strip's owner. The terminal set routes messages left by an earlier view here.
    pub(crate) fn attachments(&self) -> &Entity<Attachments> {
        &self.attachments
    }

    /// Keep the destination display in step with the hovered link, as the owner draws, and return the anchor to draw.
    ///
    /// A hyperlink under the pointer gets a display, opened after this frame once its anchor has been drawn. Crossing
    /// rows within the same link keeps that anchor. Changing links or ending a press that closed the display gets a
    /// fresh display or none. Escape dismisses the display until the hover changes. No display shows after a refused
    /// click until the pointer moves to another cell, and none opens while a dialog or menu holds the keyboard.
    fn place_disclosure(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let pressing = self.pressing();
        self.request_tunnels(cx);
        self.follow_files(cx);
        let wanted = self
            .disclosed_link(cx)
            .filter(|_| !self.refusal_waits_for_hover);
        // The hint counts too: a display opened before the session's tunnels were read opens again with it.
        let cell = self
            .committed
            .as_ref()
            .and_then(|view| view.read(cx).hover_cell());
        // A display closed with no press since it opened stays dismissed for the cell the pointer rested on then.
        if let Some(shown) = &mut self.disclosure
            && !shown.pressed
            && shown.dismissed_at.is_none()
            && shown
                .layer
                .is_some_and(|layer| !layers::is_open(layer, window, cx))
        {
            shown.dismissed_at = cell;
        }
        let current = self.disclosure.as_ref().is_some_and(|shown| {
            wanted.as_ref() == Some(&(shown.link.clone(), shown.hint.clone()))
                && (pressing
                    || shown.dismissed_at.is_some_and(|at| Some(at) == cell)
                    || shown
                        .layer
                        .is_none_or(|layer| layers::is_open(layer, window, cx)))
        });
        if !current {
            let old = self.disclosure.take().and_then(|shown| shown.layer);
            if let (Some((link, hint)), Some(at)) = (wanted, self.hover_point) {
                self.disclosure_count += 1;
                let generation = self.disclosure_count;
                self.disclosure = Some(Disclosure {
                    link,
                    hint,
                    at,
                    generation,
                    layer: None,
                    drawn: super::disclosure::Drawn::default(),
                    pressed: false,
                    dismissed_at: None,
                });
            }
            let opening = self.disclosure.as_ref().map(|shown| shown.generation);
            let mark = Mark::take(cx);
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                // The layer manager also closes the old display once its anchor is no longer drawn; closing it here
                // takes it away in the same frame the new one opens.
                if let Some(old) = old {
                    layers::close(old, window, cx);
                }
                if let Some(generation) = opening {
                    let _ = owner.update(cx, |owner, cx| {
                        owner.open_disclosure(generation, &mark, window, cx)
                    });
                }
            });
        }
        self.disclosure_anchor_element(window, cx)
    }

    /// Whether the current display was drawn over the pointer while it rested where it last moved over the terminal.
    ///
    /// The layer manager keeps every popover inside the window's content area, and one taller than the room above and
    /// below the pointer is pushed back over it: a long destination, drawn in full, in a small window. Holding such a
    /// panel back is a refusal condition of its own (R-5V0FF: a hover the window could only show over the link itself),
    /// not a restatement of the fit check: the panel may fit the content area and be uncovered, yet it hides the link
    /// it describes and takes the hover from it. A click on the link then finds no panel and gets the ordinary "not
    /// visible" refusal, whose advice (enlarge the window) is what helps ([`AttachedTerminal::held_back_too_large`]). On
    /// each new cell of the link the panel opens again and is drawn for one frame before this takes it back; so does the
    /// frame after a download's status clears the shared hold-back flag ([`AttachedTerminal::file_status_shown`]). A
    /// pointer that moved onto the panel is not this case: the terminal saw no move there, so the positions differ.
    ///
    /// NOTE: This doesn't check that the panel is still open. The bounds of one put away with Escape stay behind, so
    /// something else drawn over the pointer there is taken for the panel. That panel fitted, so the caller asks
    /// [`disclosure::too_tall_beside`] before it blames the window's size.
    fn display_covers_pointer(&self, window: &Window) -> bool {
        let pointer = window.mouse_position();
        self.hover_point == Some(pointer)
            && self
                .disclosure
                .as_ref()
                .and_then(|shown| shown.drawn.get())
                .is_some_and(|panel| panel.bounds.contains(&pointer))
    }

    /// The zero-width element the current display is anchored to, drawn by the pointer where the display opened.
    fn disclosure_anchor_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shown = self.disclosure.as_ref()?;
        let origin = self.grid_origin?;
        let anchor = Anchor::for_element(
            gpui::ElementId::Name(format!("terminal-link-disclosure-{}", shown.generation).into()),
            window,
            cx,
        );
        self.disclosure_anchor = Some(anchor.clone());
        Some(
            div()
                .absolute()
                .left(shown.at.x - origin.x + px(disclosure::OFFSET_X))
                .top(shown.at.y - origin.y - px(disclosure::ABOVE))
                .w(px(0.))
                .h(px(disclosure::ABOVE + disclosure::BELOW))
                .child(anchor.track())
                .into_any_element(),
        )
    }

    /// Open display `generation`, if it is still the one wanted: a popover that takes no focus, on the anchor drawn in
    /// the frame that asked. A display that is still wanted but cannot open (a dialog or menu holds the keyboard, or
    /// its anchor or view is gone) is dropped rather than left pending, so the next frame asks again: left pending, it
    /// would count as current for as long as the same link stays hovered, showing nothing and refusing every click on
    /// it.
    fn open_disclosure(
        &mut self,
        generation: u64,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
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

    /// The layer of the pending display, opened now; `None` when it may not open. No display opens while a dialog or
    /// menu holds the keyboard: it would float above it, for a hover that started before it or that a menu (which has
    /// no veil) lets through. The display follows the hover once the dialog or menu closes.
    fn open_layer(
        &self,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<LayerId> {
        if layers::focus_layer_open(window, cx) {
            return None;
        }
        let shown = self.disclosure.as_ref()?;
        let view = self.committed.clone()?;
        let anchor = self.disclosure_anchor.clone()?;
        let content: AnyView = if shown.link.file_path().is_some() {
            let stat = self
                .files
                .read(cx)
                .disclosure_stat(&LinkRange::Grid(shown.link.clone()))?
                .clone();
            let drawn = shown.drawn.clone();
            cx.new(|_| FileDisclosureView {
                stat,
                platform: self.platform,
                drawn,
            })
            .into()
        } else {
            let text = view.read(cx).link_disclosure(&shown.link)?;
            let drawn = shown.drawn.clone();
            let hint = shown.hint.clone();
            cx.new(|_| super::disclosure::DisclosureView::new(&text, hint, drawn))
                .into()
        };
        layers::open_popover(
            Popover::floating(content, cx.focus_handle(), anchor),
            mark,
            window,
            cx,
        )
    }

    /// Check the panel before the press closes popovers. An ordinary printed address needs none. A loopback link
    /// still needs a known destination at the press, which [`Self::link_released`] checks separately. A link held back
    /// because its panel was too large has no panel open either, but still counts as not visible (R-7RPY1).
    fn click_visibility(
        &self,
        link: &TerminalLink,
        window: &Window,
        cx: &App,
    ) -> Result<(), Hidden> {
        // An OSC 8 panel may have been painted before the tunnel read answered. A matching URL alone cannot
        // establish that the panel showed the host and port.
        let hint = self.tunnel_hint(link, cx);
        let shown = self.disclosure.as_ref().filter(|shown| shown.link == *link);
        if link.kind == LinkKind::Text && hint.is_none() && shown.is_none() {
            return Ok(());
        }
        let panel = shown
            .filter(|shown| {
                shown.hint == hint
                    && shown
                        .layer
                        .is_some_and(|layer| layers::is_open(layer, window, cx))
            })
            .ok_or_else(|| {
                if self.refusal_waits_for_hover
                    && self.held_back_too_large.as_ref() == Some(&link.uri)
                {
                    Hidden::NotVisible
                } else {
                    Hidden::Absent
                }
            })?;
        disclosure::visibility(&panel.drawn, window, cx)
    }

    /// Web links get the pointing hand immediately. Printed paths get it when their file check is ready.
    pub(crate) fn points_at_link(&self, cx: &App) -> bool {
        self.committed
            .as_ref()
            .and_then(|view| view.read(cx).hovered_link())
            .is_some_and(|link| link.kind != LinkKind::Path || self.file_hover_ready(link, cx))
    }

    /// Keep the line at its ordinary position even when an approval card could cover it, raising a copy over the cards
    /// while the refused link's panel is held back ([`super::disclosure::RefusalLine`] does the handoff).
    fn refusal_line(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.refusal_line.lost(window, cx) {
            // The terminal left the frame. Its cached hover cannot justify raising a notice when it returns.
            self.refusal_target = None;
        } else if !self.refusal_still_raised(cx) {
            self.refusal_target = None;
        }
        // Raised only while the link's panel is still held back. The first move to another cell reopens the panel,
        // and a raised line would then paint over its top, the destination line, while the cover check (which sees
        // only hit areas) let the next click through.
        let raise = self.refusal_waits_for_hover
            && self.refusal_target.is_some()
            && !self.inert
            && self.refusal.is_some();
        let text = self.refusal.clone();
        // A terminal sets no font or line height of its own over its message lines, so both copies inherit the
        // window's and already match.
        let look = super::disclosure::LineLook::default();
        self.refusal_line
            .draw(TERMINAL_REFUSAL, text, look, raise, window, cx)
    }

    /// The file links' status line, which a press on it puts away. That press is one in this terminal too, so it ends
    /// the drag-copy notice, shown or due (R-CVZHA, R-5QGED).
    fn files_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let line = self.files.read(cx).status_line(cx)?;
        Some(self.refusal_line.presses.taken_by(
            line,
            cx.listener(|owner, _: &MouseDownEvent, window, cx| {
                owner.drag_notice_pressed(window, cx);
                owner.files.update(cx, |files, cx| files.put_away(cx));
            }),
        ))
    }

    /// Take a refused click's explanation away, raised or not, for a new press in the terminal or on the line itself.
    fn clear_refusal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.refusal_line.hide(window, cx);
        if self.refusal.take().is_some() {
            cx.notify();
        }
        self.refusal_target = None;
    }

    /// Compare the hovered link itself. A redraw can change the link while leaving the pointer in its former cells.
    fn refusal_still_raised(&self, cx: &App) -> bool {
        match &self.refusal_target {
            Some(RefusalTarget::Link(refused)) => {
                self.committed
                    .as_ref()
                    .and_then(|view| view.read(cx).hovered_link())
                    == Some(refused)
            }
            #[cfg(test)]
            Some(RefusalTarget::Golden) => true,
            None => false,
        }
    }

    /// The file status line shows something new (a save started or finished): it replaces a refused click's
    /// explanation, as the old app's late message replaced its refusal, so a failure is seen rather than hidden behind
    /// the refusal and cleared with it at the next press.
    fn file_status_shown(&mut self, cx: &mut Context<Self>) {
        let refused = self.refusal.take().is_some();
        self.held_back_file = None;
        let raised = std::mem::take(&mut self.refusal_waits_for_hover)
            | self.refusal_target.take().is_some();
        if refused || raised {
            cx.notify();
        }
    }
}

/// A real refusal follows the link's identity. A screenshot stages the outcome without injecting a mouse event.
enum RefusalTarget {
    Link(TerminalLink),
    #[cfg(test)]
    Golden,
}

/// The terminal's refused-click explanation: its ids, and when a raised copy may still go up after the frame (a move,
/// a new press or a retirement can come first).
const TERMINAL_REFUSAL: super::disclosure::RefusalOwner<AttachedTerminal> =
    super::disclosure::RefusalOwner {
        line: "terminal-link-refusal",
        anchor: "terminal-link-refusal-anchor",
        slot: |owner| &mut owner.refusal_line,
        still_raised: |owner, expected, cx| {
            owner.refusal_still_raised(cx)
                && owner.refusal_waits_for_hover
                && !owner.inert
                && owner.refusal.as_ref() == Some(expected)
        },
        // Like a press on the file links' line ([`AttachedTerminal::files_line`]).
        put_away: |owner, window, cx| {
            owner.drag_notice_pressed(window, cx);
            owner.clear_refusal(window, cx);
        },
    };

// ---- The drag-copy notice --------------------------------------------------------------------------------------------

/// The drag-copy notice's state, from the press that may raise it to the notice's going (see "The drag-copy notice" in
/// the module docs).
#[derive(Default)]
struct DragNotice {
    /// Completed program clipboard writes this terminal has applied, counted so a press can tell whether one came
    /// after it.
    writes: u64,
    /// The plain primary press the program's mouse reporting took, until its release.
    pressed: Option<ProgramPress>,
    /// The grace window after a qualifying release; firing raises the notice. Dropped, which cancels it, by the next
    /// press, the stream dropping or failing, going inert and retiring, so a grace window that fires is still the
    /// latest drag's.
    grace: Option<ticker::Deadline>,
    /// The notice raised, from the grace window's end until it goes.
    shown: Option<ShownNotice>,
    /// How many notices this terminal has raised, which numbers the next: its anchor's key and its deferred open's
    /// check.
    count: u64,
    /// Layers to close at the next frame: notices put away where no window was at hand (their deadline, a retirement),
    /// closed through the window rather than left for their anchor's going, which would draw them one frame more.
    closing: Vec<LayerId>,
    /// The height a terminal row is drawn at, the unit of the notice's three-row gap: set as the terminal renders and
    /// read as the layer manager places the notice later in the same frame. Only this is relayed; the pane's bounds
    /// come from its anchor's tracker ([`AttachedTerminal::place_drag_notice`]), which records them in that frame.
    row_height: Rc<Cell<f32>>,
}

/// A press the program's mouse reporting took, as its release judges it.
struct ProgramPress {
    /// Where it went down (window coordinates).
    at: Point<Pixels>,
    /// [`DragNotice::writes`] at the press.
    writes: u64,
}

/// A raised notice.
struct ShownNotice {
    text: SharedString,
    /// The release it is placed by (window coordinates).
    at: Point<Pixels>,
    /// Its number ([`DragNotice::count`]).
    generation: u64,
    /// The user's input as of the grace window's end, which the layer's open is checked against (R-5QGED).
    mark: Mark,
    /// Its layer once opened. `None` while the open waits for the frame that draws its anchor; each frame until then
    /// asks for it again, and `open_drag_notice` ignores every ask after the one that opened or dropped it.
    layer: Option<LayerId>,
    /// Puts it away [`super::drag_notice::SHOWN_FOR`] after it was raised. It lives in the notice, so a notice put
    /// away or replaced takes its deadline with it: one that fires is always the notice shown.
    _expiry: ticker::Deadline,
}

impl AttachedTerminal {
    /// A press of any button anywhere in the terminal's grid area (its capture phase): the old notice's "a new press
    /// dismisses old guidance". It retires a grace window still running and the press a release would have judged.
    fn drag_notice_pressed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drag_notice.pressed = None;
        self.drag_notice.grace = None;
        self.dismiss_drag_notice(window, cx);
    }

    /// The primary button came up anywhere in the window: if it ends a press the program took, moved far enough to be
    /// a drag and answered by no clipboard write so far, start the grace window that gives the program its last chance
    /// to copy (the old `dragMayHaveCopiedNothing` at the release, and its `OSC52_GRACE_MS` wait).
    fn drag_notice_released(&mut self, event: &MouseUpEvent, cx: &mut Context<Self>) {
        let Some(press) = self.drag_notice.pressed.take() else {
            return;
        };
        let moved = event.position - press.at;
        let distance = f32::from(moved.x).hypot(f32::from(moved.y));
        if distance < super::drag_notice::DRAG_THRESHOLD || self.drag_notice.writes != press.writes
        {
            return;
        }
        let (writes, release) = (press.writes, event.position);
        let owner = cx.weak_entity();
        self.drag_notice.grace = Some(ticker::after(super::drag_notice::GRACE, cx, move |cx| {
            let _ = owner.update(cx, |owner, cx| owner.drag_grace_over(writes, release, cx));
        }));
    }

    /// The grace window after the latest drag ended with no clipboard write since the count stood at `writes`: raise
    /// the notice, unless the terminal takes no input or is not on screen. The next frame draws its anchor and opens its
    /// layer ([`AttachedTerminal::place_drag_notice`]).
    fn drag_grace_over(&mut self, writes: u64, release: Point<Pixels>, cx: &mut Context<Self>) {
        self.drag_notice.grace = None;
        // The notice is advice about a program that takes input, so there is none once the program has ended or the
        // stream has dropped (R-5QGED). Going inert drops the grace window, but the scrim that keeps presses off an
        // inert terminal is drawn only in the next frame, and a press that reaches the grid before then can still start
        // one. A hidden terminal draws no frames, so a notice raised now could still open if its tab came back within
        // [`super::drag_notice::SHOWN_FOR`] with no key or click in between, well after the drag.
        if self.unready(cx).is_some() || self.hidden || self.drag_notice.writes != writes {
            return;
        }
        // Taken here, not at the release: the copy key pressed right after the drag is just when the notice is needed,
        // and the layer manager would refuse the open for it (R-5QGED).
        let mark = Mark::take(cx);
        let text = super::drag_notice::text(self.copy_hint(cx), actions::THIS_PLATFORM);
        self.drag_notice.count += 1;
        let generation = self.drag_notice.count;
        let owner = cx.weak_entity();
        let expiry = ticker::after(super::drag_notice::SHOWN_FOR, cx, move |cx| {
            let _ = owner.update(cx, |owner, cx| owner.put_drag_notice_away(cx));
        });
        self.drag_notice.shown = Some(ShownNotice {
            text: text.into(),
            at: release,
            generation,
            mark,
            layer: None,
            _expiry: expiry,
        });
        cx.notify();
    }

    /// The agent's own copy instruction for this terminal's notice: the session's recorded agent kind's
    /// ([`super::drag_notice::copy_hint`]) for the agent terminal, and none for a tab, which runs a shell whatever the
    /// session's agent is. `None` too while the session's row is not listed.
    fn copy_hint(&self, cx: &App) -> Option<&'static str> {
        if self.target.tab.is_some() {
            return None;
        }
        let store = session::current_store(cx)?;
        let row = store
            .read(cx)
            .collections()
            .get::<SessionRow>(&self.target.session)?;
        super::drag_notice::copy_hint(row.info.agent_kind)
    }

    /// Put the notice away where no window is at hand: its layer is closed at the next frame.
    fn put_drag_notice_away(&mut self, cx: &mut Context<Self>) {
        let notice = &mut self.drag_notice;
        notice.pressed = None;
        notice.grace = None;
        if let Some(shown) = notice.shown.take() {
            notice.closing.extend(shown.layer);
            cx.notify();
        }
    }

    /// The notice's ×: put it away now. It is no press in the terminal (the × takes the pointer), so it sends the
    /// program nothing and leaves focus where it was.
    fn dismiss_drag_notice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(shown) = self.drag_notice.shown.take() {
            if let Some(layer) = shown.layer {
                layers::close(layer, window, cx);
            }
            cx.notify();
        }
    }

    /// Keep the notice in step as the owner draws, and return its anchor to draw: close the layers put away without a
    /// window, refresh the row height its placement reads, forget a notice whose layer something else closed, and ask
    /// for a raised notice's layer once its anchor is drawn. `pane` is the anchor the whole pane draws this frame,
    /// whose bounds the placement reads as the layer manager asks it.
    fn place_drag_notice(
        &mut self,
        pane: &Anchor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let closing = std::mem::take(&mut self.drag_notice.closing);
        if !closing.is_empty() {
            window.defer(cx, move |window, cx| {
                for layer in closing {
                    layers::close(layer, window, cx);
                }
            });
        }
        let row_height = self
            .committed
            .as_ref()
            .and_then(|view| self.placement(view.read(cx), cx))
            .map_or(self.metrics.char_height, |placement| placement.cell_height);
        self.drag_notice.row_height.set(row_height);
        // Closed by the layer manager (a reset, the anchor not drawn while the pane was hidden): it stays gone.
        if self
            .drag_notice
            .shown
            .as_ref()
            .and_then(|shown| shown.layer)
            .is_some_and(|layer| !layers::is_open(layer, window, cx))
        {
            self.drag_notice.shown = None;
        }
        let origin = self.grid_origin?;
        let shown = self.drag_notice.shown.as_mut()?;
        // The rule captures the pane's anchor and a cell, never this entity: the layer keeps it until it closes. Read
        // while the layer manager places the notice, the pane's anchor gives this frame's bounds, so a pane that moved
        // without this terminal redrawing still places the notice right.
        let (pane, row) = (pane.clone(), self.drag_notice.row_height.clone());
        let anchor = Anchor::for_element(
            gpui::ElementId::Name(
                format!("terminal-drag-copy-notice-anchor-{}", shown.generation).into(),
            ),
            window,
            cx,
        )
        .placed_by(move |at, size, area| {
            super::drag_notice::place(at.origin, pane.drawn_bounds(), row.get(), size, area)
        });
        let element = div()
            .absolute()
            .left(shown.at.x - origin.x)
            .top(shown.at.y - origin.y)
            .w(px(0.))
            .h(px(0.))
            .child(anchor.track())
            .into_any_element();
        if shown.layer.is_none() {
            let generation = shown.generation;
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                let _ = owner.update(cx, |owner, cx| {
                    owner.open_drag_notice(generation, anchor, window, cx)
                });
            });
        }
        Some(element)
    }

    /// Open notice `generation`'s layer on `anchor`, drawn in the frame that asked, if it is still the notice raised.
    /// Not while a dialog or menu holds the keyboard, which it would float above (the destination display's rule), not
    /// while this terminal's link destination display is open, and not once the user has moved on since the grace window
    /// ended (the layer manager's rule): each way the notice is dropped rather than left pending.
    ///
    /// The display rule is a deviation from the old app, which drew the display above the notice, chosen in the
    /// notice's code review on 2026-11-16. Here both are popovers in stack order, so a notice opening after the
    /// display is drawn over it; letting the pointer through, it would leave a click on the link opening a target the
    /// notice hides, and R-7RPY1 admits that click only while the display is not covered. The cover check is to be a
    /// hit test, which a popover that registers no hit area is invisible to, so keeping the notice off the display is
    /// this owner's job.
    fn open_drag_notice(
        &mut self,
        generation: u64,
        anchor: Anchor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((text, mark)) = self
            .drag_notice
            .shown
            .as_ref()
            .filter(|shown| shown.generation == generation && shown.layer.is_none())
            .map(|shown| (shown.text.clone(), shown.mark))
        else {
            return;
        };
        let owner = cx.weak_entity();
        let dismiss: super::drag_notice::Dismiss = Rc::new(move |window, cx| {
            let _ = owner.update(cx, |owner, cx| owner.dismiss_drag_notice(window, cx));
        });
        let display_open = self
            .disclosure
            .as_ref()
            .and_then(|shown| shown.layer)
            .is_some_and(|layer| layers::is_open(layer, window, cx));
        let layer = (!layers::focus_layer_open(window, cx) && !display_open)
            .then(|| {
                let view = cx.new(|_| super::drag_notice::NoticeView::new(text, dismiss));
                layers::open_popover(
                    Popover::floating(view, cx.focus_handle(), anchor).passes_pointer(),
                    &mark,
                    window,
                    cx,
                )
            })
            .flatten();
        match layer {
            Some(layer) => {
                if let Some(shown) = &mut self.drag_notice.shown {
                    shown.layer = Some(layer);
                }
            }
            None => self.drag_notice.shown = None,
        }
    }

    /// Whether the drag-copy notice's layer is open, for tests.
    #[cfg(test)]
    pub(crate) fn drag_notice_open(&self, window: &Window, cx: &App) -> bool {
        self.drag_notice
            .shown
            .as_ref()
            .and_then(|shown| shown.layer)
            .is_some_and(|layer| layers::is_open(layer, window, cx))
    }
}

// ---- Mouse reporting -------------------------------------------------------------------------------------------------

/// The format's number for `button` in a press, release or move report: 0 left, 1 middle, 2 right; `None` for the
/// buttons the format has no number for (the old app's `pressButton`).
fn report_button(button: MouseButton) -> Option<i8> {
    match button {
        MouseButton::Left => Some(0),
        MouseButton::Middle => Some(1),
        MouseButton::Right => Some(2),
        MouseButton::Navigate(_) => None,
    }
}

/// The button a move report carries when none is held.
const NO_BUTTON: i8 = -1;

/// Preserve all five GPUI modifier fields for the terminal input mapper. Key routing can inspect
/// Fn, while mouse reports use the mapper's four wire bits.
fn input_modifiers(modifiers: Modifiers) -> farhelm_input_mapping::Modifiers {
    farhelm_input_mapping::Modifiers {
        control: modifiers.control,
        alt: modifiers.alt,
        shift: modifiers.shift,
        platform: modifiers.platform,
        function: modifiers.function,
    }
}

/// The input mapping's modifier bits for GPUI's `modifiers`, which a mouse report carries.
fn modifier_bits(modifiers: Modifiers) -> u8 {
    input_modifiers(modifiers).bits()
}

/// The modes that let a running program take pointer input. A retained exit frame
/// can still carry its last modes, but browsing and selection now belong to the view.
fn program_mouse_state(state: Option<TerminalState>) -> (MouseMode, bool) {
    state
        .filter(|state| state.exit.is_none())
        .map_or((MouseMode::Off, false), |state| {
            (state.mouse, state.alt_screen)
        })
}

impl AttachedTerminal {
    /// Send the program a mouse report of `kind` for `button` at the cell under `position`, if its mouse reporting
    /// mode asks for that kind (`mode_reports`: presses and releases in every mode, moves with a button held from drag
    /// mode up, moves without one only in motion mode), the terminal is live, and it is not a move in the same cell as
    /// the last report (the deduper). A report is input from the user, so like a key it clears the selection and
    /// brings the view to the live screen (the old app's `mouseMessage`), except motion with no button held, which
    /// only tells the program where the pointer is ([`AttachedTerminal::send_user`] says why).
    fn mouse_report(
        &mut self,
        kind: MouseEventKind,
        button: i8,
        position: Point<Pixels>,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = &self.committed else {
            return;
        };
        let (mode, _) = program_mouse_state(view.read(cx).state);
        if !mode_reports(mode, kind, button) {
            return;
        }
        // An inert terminal sends no reports: checked before the deduper, which must only hear reports that are sent,
        // or a move dropped while inert would suppress the same move once the terminal is usable again.
        let (true, false, Some(attachment)) = (self.is_live(), self.inert, self.attachment) else {
            return;
        };
        let Some((x, y)) = self.cell_at(position, cx) else {
            return;
        };
        let mods = modifier_bits(modifiers);
        if !self.mouse_dedupe.admit(kind, button, x, y, mods) {
            return;
        }
        let report = GridInput::Mouse {
            kind,
            button,
            x,
            y,
            mods,
        };
        if kind == MouseEventKind::Move && button == NO_BUTTON {
            self.send(attachment, vec![report]);
        } else {
            self.send_user(attachment, vec![report], cx);
        }
    }

    /// A press while the program reports the mouse and the forcing modifier is not held: the program's. Its button is
    /// held from now until its release, and moves meanwhile go to the program as a drag.
    fn report_press(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let Some(button) = report_button(event.button) else {
            return;
        };
        self.reporting |= 1 << button;
        self.mouse_report(
            MouseEventKind::Down,
            button,
            event.position,
            event.modifiers,
            cx,
        );
    }

    /// The pointer moved anywhere in the window while the program holds a press: report the move with the lowest of the
    /// buttons the program holds (the old app's `moveButton`: the left first, then the middle, then the right). The
    /// buttons come from this terminal's own record, not the event's: GPUI's Wayland backend reports only the button
    /// pressed last, and a side button (Back, Forward) pressed during a drag shows up there too.
    ///
    /// A move with no button down is a release the window did not deliver (one a native menu or another listener
    /// took, say): the program hears the release of each button it still thinks is held, so it is not left mid-drag.
    /// On Wayland, letting go of one button of a held pair also reads as no button down, so that ends the whole press
    /// early; the backend tracks one button.
    fn report_moved(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.reporting == 0 {
            return;
        }
        if event.pressed_button.is_none() {
            let held = std::mem::take(&mut self.reporting);
            for button in (0..3).filter(|button| held & (1 << button) != 0) {
                self.mouse_report(
                    MouseEventKind::Up,
                    button,
                    event.position,
                    event.modifiers,
                    cx,
                );
            }
            return;
        }
        let button = (0..3)
            .find(|button| self.reporting & (1 << button) != 0)
            .unwrap_or(0);
        self.mouse_report(
            MouseEventKind::Move,
            button,
            event.position,
            event.modifiers,
            cx,
        );
    }

    /// A button came up anywhere in the window: if the program held it, report the release; the press is over when its
    /// last button is up.
    fn report_released(&mut self, event: &MouseUpEvent, cx: &mut Context<Self>) {
        let Some(button) = report_button(event.button) else {
            return;
        };
        if self.reporting & (1 << button) == 0 {
            return;
        }
        self.reporting &= !(1 << button);
        self.mouse_report(
            MouseEventKind::Up,
            button,
            event.position,
            event.modifiers,
            cx,
        );
    }

    /// The pointer moved over the grid with no press under way: the view learns which link it rests on, and in motion
    /// mode the program hears the move, with [`NO_BUTTON`] (the old app's `mousemove` without buttons).
    fn hover_moved(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        // A move can still come through the frame drawn before the tab changed ([`AttachedTerminal::tab_hidden`]).
        if self.hidden
            || event.pressed_button.is_some()
            || self.reporting != 0
            || self.select.is_some()
        {
            return;
        }
        self.hover_link_at(Some(event.position), cx);
        self.mouse_report(
            MouseEventKind::Move,
            NO_BUTTON,
            event.position,
            event.modifiers,
            cx,
        );
    }
}

// ---- Selection -------------------------------------------------------------------------------------------------------

/// A drag held past the top or bottom of the screen scrolls a step this often while it stays there: 20 steps a second,
/// the old app's `DRAG_SCROLL_INTERVAL_MS`.
const DRAG_SCROLL_INTERVAL: Duration = Duration::from_millis(50);

/// How far past the screen's edge the pointer must be for the fastest drag scroll, in pixels, and how many lines that
/// step moves (`DRAG_SCROLL_MAX_DISTANCE` and `DRAG_SCROLL_MAX_LINES`, from xterm.js 6.0.0's
/// `DRAG_SCROLL_MAX_THRESHOLD` and `DRAG_SCROLL_MAX_SPEED`; MIT, notices in `farhelm-input-mapping`'s LICENSE-PORTED).
const DRAG_SCROLL_MAX_DISTANCE: f32 = 50.;
const DRAG_SCROLL_MAX_LINES: f32 = 15.;

/// What a selection gesture's moving end selects, set by the press that started it, with what stays put.
#[derive(Clone, Copy, Debug)]
enum SelectMode {
    /// From the press's cell boundary (`anchor`) to the pointer's: a plain or Shift drag.
    Char { anchor: Position },
    /// A rectangle from the press's corner (`anchor`) to the pointer's (Alt-drag off a Mac).
    Column { anchor: Position },
    /// Whole words, always keeping the double-clicked one (`pressed`).
    Word { pressed: Selection },
    /// Whole soft-wrapped lines, always keeping the triple-clicked one (`pressed`).
    Line { pressed: Selection },
}

/// A local selection being dragged, from its press to its release. The view holds the selection itself; this holds
/// what the drag needs to move its far end. One exists only for a press that was allowed to select (mouse reporting
/// off, or the forcing modifier held), so its release always copies what was selected.
struct SelectGesture {
    mode: SelectMode,
    /// What the press itself selected: a word, a line or a Shift-click's extension, and empty for a plain press. While
    /// this is still the selection (less any lines history dropped), canceling the gesture copies it ([`AttachedTerminal::cancel_gesture`]).
    pressed: Selection,
    /// Where the pointer last was (window coordinates): where a drag-scroll step extends the selection to.
    pointer: Point<Pixels>,
    /// Lines a drag-scroll step moves, negative toward older lines; 0 while the pointer is over the screen.
    scroll_lines: i64,
    /// The next drag-scroll step, while one is due.
    scroll_tick: Option<ticker::Deadline>,
    /// Whether an Alt-click may still move the cursor: true until [`ALT_CLICK_WINDOW`] after the press, when
    /// `_quick_window` clears it, and never for a press on a link Farhelm acts on, whose click is the link's.
    quick: Rc<Cell<bool>>,
    _quick_window: ticker::Deadline,
}

/// An Alt-click moves the program's cursor only when its release comes within this long of its press (the old app's
/// `altClickMovesCursor`, which compared the events' timestamps against 500 ms): a slower Alt-press is a selection.
const ALT_CLICK_WINDOW: Duration = Duration::from_millis(500);

/// Lines a drag-scroll step moves for a pointer `distance` pixels past the screen's edge (negative above it): at least
/// one, and up to [`DRAG_SCROLL_MAX_LINES`] at [`DRAG_SCROLL_MAX_DISTANCE`] or farther, the old app's
/// `updateDragScroll`.
fn drag_scroll_lines(distance: f32) -> i64 {
    if distance == 0. || !distance.is_finite() {
        return 0;
    }
    let speed = (distance.abs().min(DRAG_SCROLL_MAX_DISTANCE) / DRAG_SCROLL_MAX_DISTANCE
        * DRAG_SCROLL_MAX_LINES)
        .round()
        .max(1.);
    speed as i64 * distance.signum() as i64
}

impl AttachedTerminal {
    /// The line position under `position` (window coordinates) for a selection: the nearest cell boundary when
    /// `boundary` (how a character or column selection's ends move), else the cell itself. Rows above or below the
    /// visible screen clamp to its first or last row, so a drag past an edge selects to it. The notice line stands
    /// for the line below it. `None` before the grid is measured or when the lift clips every row.
    fn selection_position(
        &self,
        position: Point<Pixels>,
        boundary: bool,
        cx: &App,
    ) -> Option<Position> {
        let origin = self.grid_origin?;
        let view = self.committed.as_ref()?.read(cx);
        let placement = self.placement(view, cx)?;
        let cell = self.cell(cx)?;
        let geometry = Geometry {
            cell_width: f64::from(cell.width),
            cell_height: f64::from(placement.cell_height),
            columns: view.cols,
            rows: placement.rows,
        };
        let (col, row) = geometry.selection_cell(
            f64::from(
                f32::from(position.x - origin.x).clamp(0., f32::from(self.room?.width))
                    + placement.pan,
            ),
            f64::from(f32::from(position.y - origin.y) + placement.lift),
            boundary,
        )?;
        let row = row.max(placement.lifted_rows);
        if row >= placement.rows {
            return None;
        }
        let line = view.line_at_row(row)?;
        Some(Position { line, col })
    }

    /// A press of any button in the terminal. Copy and Dismiss consume their own presses. A press on the attachment
    /// text is only remembered. A click there is on a message, whatever lies under it, so nothing is selected,
    /// opened or reported unless the press turns out to start a drag ([`AttachedTerminal::strip_press_moved`]).
    /// Any other is the grid's at once ([`AttachedTerminal::grid_press`]).
    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.hidden {
            return;
        }
        // Option can force a local selection on macOS. Only grid presses
        // count here so the recording pill still gets its own clicks.
        actions::cancel_modifier_combo(window, cx);
        // A refused click's explanation stays until the next press in the terminal, as the old app's did.
        self.clear_refusal(window, cx);
        // So does a failed download's line ([`FileLinks::pressed`]).
        self.files.update(cx, |files, cx| files.pressed(cx));
        if self.attachments.read(cx).covers(event.position) {
            self.strip_press = Some(event.clone());
            return;
        }
        self.grid_press(event, window, cx);
    }

    /// The pointer moved during a press on the attachment messages. Reaching another cell more than [`CLICK_JITTER`]
    /// away makes it a drag, which is the terminal's (R-QGTVP): the press now does what it would have done on the
    /// grid, where it went down, and the caller hands on the move that follows it. A drag selects from there or
    /// extends what is selected, or is reported to a program that asked for the mouse. The distance matters as well as
    /// the cell, because a click close to a cell's edge often crosses it, and the program would then hear that click.
    ///
    /// It counts as a single press however quickly it followed another, and never as the quick Alt-click that moves
    /// the program's cursor: both act on the text under the pointer, which the messages hide. A move with no button
    /// down is a release the window never delivered, so the press is dropped.
    fn strip_press_moved(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(press) = &self.strip_press else {
            return;
        };
        let held = event.pressed_button.is_some();
        let moved = event.position - press.position;
        let click = f32::from(moved.x).hypot(f32::from(moved.y)) <= CLICK_JITTER
            || self.cell_at(event.position, cx) == self.cell_at(press.position, cx);
        if held && click {
            return;
        }
        let Some(press) = self.strip_press.take().filter(|_| held) else {
            return;
        };
        let press = MouseDownEvent {
            click_count: 1,
            ..press
        };
        self.grid_press(&press, window, cx);
        if let Some(gesture) = &self.select {
            gesture.quick.set(false);
        }
    }

    /// A press of any button on the grid. With mouse reporting off, or with the forcing modifier held, a primary press
    /// starts a local selection: a click an empty one at the nearest boundary (which clears what was selected), a
    /// double click the word, a triple click the soft-wrapped line, Alt off a Mac a rectangle, and Shift with a
    /// selection already there extends it (the old app's `startSelection`, from xterm.js 6.0.0's `SelectionService`;
    /// MIT, notices in `farhelm-input-mapping`'s LICENSE-PORTED). Under mouse reporting a press without the forcing
    /// modifier, of any button, is the running program's ([`AttachedTerminal::report_press`]) and selects nothing.
    ///
    /// A press on a link is also remembered for its release ([`LinkPress`]). The later presses of a double- or
    /// triple-click are too, though they open nothing: they select or are withheld as usual.
    fn grid_press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.committed.clone() else {
            return;
        };
        let (mode, _) = program_mouse_state(view.read(cx).state);
        let tracking = mode != MouseMode::Off;
        let forced =
            SelectionModifier::for_platform(actions::THIS_PLATFORM).is_held(event.modifiers);
        let link = if event.button == MouseButton::Left {
            self.pressed_link(event.position, cx)
        } else {
            None
        };
        let visibility = self.press_visibility.take().unwrap_or(Err(Hidden::Absent));
        // Output may have moved a new address under the pointer before paint. Mouse reporting follows its own
        // setting, but Farhelm cannot open that address until the terminal has drawn it at the press position.
        let admitted = link.clone().filter(|link| {
            // A change of preference before release cannot turn a program's press into a Farhelm open.
            if link.file_path().is_none() && LinkClick::current(cx) == LinkClick::Program {
                return false;
            }
            // A scroll can put another row of the same hyperlink under the pointer.
            // The disclosure still matches, but the cell has yet to paint (R-ESYF1).
            link.kind == LinkKind::Path
                || self
                    .link_cell(event.position, cx)
                    .is_some_and(|cell| view.read(cx).web_link_was_painted(event.position, cell))
        });
        let repeated = event.click_count > 1;
        let press = admitted.map(|link| LinkPress {
            destination: self.destination(&link, cx),
            file_held_back: self
                .held_back_file
                .as_ref()
                .filter(|held| held.link == link)
                .and_then(|held| held.refusal),
            file_disclosure: self
                .disclosure
                .as_ref()
                .filter(|shown| {
                    shown.link == link
                        && disclosure::file_press_counts(&shown.drawn, window, cx)
                        && self.file_hover_ready(&link, cx)
                })
                .map(|shown| shown.generation),
            link,
            at: event.position,
            visibility,
            repeated,
        });
        // A copy click on a file link whose check found a downloadable file (the press was about its disclosure, or a
        // hold can explain a refusal) is about the file, not the text. A click only
        // counts with nothing selected ([`AttachedTerminal::link_released`]), and Shift is the selection's extending
        // modifier (and Linux's forcing one), so without this an earlier selection would grow to the link and swallow
        // the copy. So the selection goes, and the press starts none. The copy gesture is read with the terminal's own
        // platform, as the click's action is, so tests of either platform behave alike on any machine. A file over the
        // download limit qualifies for neither, so a copy chord on it is an ordinary press on text: its click would do
        // nothing, and the selection should not be lost for it.
        //
        // The second press of a double-click can come before the display that the first one closed is back. It is about
        // the file all the same: selecting the word there would copy it and cancel the file's copy (R-1JGRX).
        let on_file = press.as_ref().is_some_and(|press| {
            press.link.file_path().is_some()
                && (press.file_disclosure.is_some()
                    || press.file_held_back.is_some()
                    || repeated && self.file_hover_ready(&press.link, cx))
        });
        let copy_press =
            on_file && ClickAction::of(event.modifiers, self.platform) == ClickAction::Copy;
        if copy_press {
            view.update(cx, |view, cx| view.set_selection(None, cx));
        }
        // A click that this link takes is not also one that moves the program's cursor (R-DVRZ1). A path whose file
        // isn't ready opens nothing, so there an Alt-click still moves it.
        let acts = on_file
            || press
                .as_ref()
                .is_some_and(|press| link_web_target(&press.link).is_some());
        self.link_press = press;
        if tracking && !forced {
            // A press on a web link Farhelm opens is withheld from the program, in intercept mode, with its drag and
            // release: it is never reported, so its release is not either. It clears the selection, as the old app's
            // did.
            if link.is_some_and(|link| Self::withholds_press(&link, cx)) {
                view.update(cx, |view, cx| view.set_selection(None, cx));
                return;
            }
            // The program takes this press; if it turns out to be a drag it did not copy, the release raises the
            // drag-copy notice. A withheld press (above) never does.
            if event.button == MouseButton::Left {
                self.drag_notice.pressed = Some(ProgramPress {
                    at: event.position,
                    writes: self.drag_notice.writes,
                });
            }
            self.report_press(event, cx);
            return;
        }
        if event.button != MouseButton::Left || copy_press {
            return;
        }
        let mac = actions::THIS_PLATFORM == Platform::Mac;
        let current = view.read(cx).selection();
        let (mode, selection) = match event.click_count {
            2 | 3 => {
                // Clamping belongs to drags. A multi-click on a status or exit line must not select nearby text.
                let Some(cell) = self.link_position(event.position, cx) else {
                    return;
                };
                let range = if event.click_count == 2 {
                    view.read(cx).word_range(cell)
                } else {
                    view.read(cx).line_range(cell)
                };
                let Some(range) = range else {
                    return;
                };
                let mode = if event.click_count == 2 {
                    SelectMode::Word { pressed: range }
                } else {
                    SelectMode::Line { pressed: range }
                };
                (mode, range)
            }
            _ => {
                let Some(at) = self.selection_position(event.position, true, cx) else {
                    return;
                };
                if event.modifiers.alt && !mac {
                    let selection = Selection::new(at, at, SelectionMode::Column);
                    (SelectMode::Column { anchor: at }, selection)
                } else if let Some(current) = current.filter(|current| {
                    event.modifiers.shift
                        && !current.is_empty()
                        && current.mode == SelectionMode::Linear
                }) {
                    let selection = Selection::new(current.start, at, SelectionMode::Linear);
                    (
                        SelectMode::Char {
                            anchor: current.start,
                        },
                        selection,
                    )
                } else {
                    let selection = Selection::new(at, at, SelectionMode::Linear);
                    (SelectMode::Char { anchor: at }, selection)
                }
            }
        };
        view.update(cx, |view, cx| view.set_selection(Some(selection), cx));
        let quick = Rc::new(Cell::new(!acts));
        let expired = quick.clone();
        let quick_window = ticker::after(ALT_CLICK_WINDOW, cx, move |_| expired.set(false));
        self.select = Some(SelectGesture {
            mode,
            pressed: selection,
            pointer: event.position,
            scroll_lines: 0,
            scroll_tick: None,
            quick,
            _quick_window: quick_window,
        });
    }

    /// Move a selection drag's far end to `pointer`, by its mode (the old app's `extendTo`).
    fn extend_selection(&mut self, pointer: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(gesture) = &self.select else {
            return;
        };
        let mode = gesture.mode;
        let boundary = matches!(mode, SelectMode::Char { .. } | SelectMode::Column { .. });
        let Some(at) = self.selection_position(pointer, boundary, cx) else {
            return;
        };
        let Some(view) = self.committed.clone() else {
            return;
        };
        // The view cleared the selection under the drag: a reset (a resize, a history reset, the alternate screen
        // switching) made its line numbers name other text, history trimming dropped all of it, or input went to the
        // program. The drag ends with it, and copies nothing; extending from the old anchor would select text the
        // user never pointed at.
        if view.read(cx).selection().is_none() {
            self.select = None;
            return;
        }
        let selection = match mode {
            SelectMode::Char { anchor } => Selection::new(anchor, at, SelectionMode::Linear),
            SelectMode::Column { anchor } => Selection::new(anchor, at, SelectionMode::Column),
            SelectMode::Word { pressed } | SelectMode::Line { pressed } => {
                let found = match mode {
                    SelectMode::Word { .. } => view.read(cx).word_range(at),
                    _ => view.read(cx).line_range(at),
                };
                let found = found.unwrap_or(Selection::new(at, at, SelectionMode::Linear));
                Selection::new(
                    found.start.min(pressed.start),
                    found.end.max(pressed.end),
                    SelectionMode::Linear,
                )
            }
        };
        view.update(cx, |view, cx| view.set_selection(Some(selection), cx));
    }

    /// The pointer moved while a selection is dragged (anywhere in the window): extend the selection, and scroll while
    /// the pointer is held past the screen's top or bottom. A move with the primary button up is a release the window
    /// never saw (let go outside it), which ends the drag.
    fn drag_moved(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.select.is_none() {
            return;
        }
        if event.pressed_button != Some(MouseButton::Left) {
            self.end_selection(None, cx);
            return;
        }
        if let Some(gesture) = &mut self.select {
            gesture.pointer = event.position;
        }
        self.extend_selection(event.position, cx);
        let lines = self
            .drag_scroll_distance(event.position, cx)
            .map_or(0, drag_scroll_lines);
        let Some(gesture) = &mut self.select else {
            return;
        };
        gesture.scroll_lines = lines;
        if lines == 0 {
            gesture.scroll_tick = None;
        } else if gesture.scroll_tick.is_none() {
            self.schedule_drag_scroll(cx);
        }
    }

    /// How far `pointer` is past the shown screen's top (negative) or bottom (positive), 0 inside it.
    fn drag_scroll_distance(&self, pointer: Point<Pixels>, cx: &App) -> Option<f32> {
        let origin = self.grid_origin?;
        let view = self.committed.as_ref()?.read(cx);
        let placement = self.placement(view, cx)?;
        let top = f32::from(origin.y);
        let bottom = top + f32::from(placement.rows) * placement.cell_height - placement.lift;
        let y = f32::from(pointer.y);
        Some(if y < top {
            y - top
        } else if y > bottom {
            y - bottom
        } else {
            0.
        })
    }

    /// Arm the next drag-scroll step: one [`DRAG_SCROLL_INTERVAL`] from now it scrolls by the gesture's current step,
    /// extends the selection to the pointer's last place, and arms the next while the drag is still held past an edge.
    fn schedule_drag_scroll(&mut self, cx: &mut Context<Self>) {
        let owner = cx.weak_entity();
        let tick = ticker::after(DRAG_SCROLL_INTERVAL, cx, move |cx| {
            let _ = owner.update(cx, |owner, cx| {
                let Some(gesture) = &mut owner.select else {
                    return;
                };
                gesture.scroll_tick = None;
                let (lines, pointer) = (gesture.scroll_lines, gesture.pointer);
                if lines == 0 {
                    return;
                }
                // No link is hovered while a drag scrolls: the frozen press cell would otherwise underline each
                // link passing under it. The release looks again.
                if let Some(view) = &owner.committed {
                    view.update(cx, |view, cx| {
                        view.set_hover(None, cx);
                        view.scroll_lines(lines, cx);
                    });
                }
                owner.hold_scrollbar(cx);
                owner.extend_selection(pointer, cx);
                owner.schedule_drag_scroll(cx);
            });
        });
        if let Some(gesture) = &mut self.select {
            gesture.scroll_tick = Some(tick);
        }
    }

    /// The primary button came up while a selection is dragged: the gesture ends, and a non-empty selection goes to the
    /// clipboard, every time, even when it is the text already there (R-TASG4: every completed selection re-copies;
    /// the old app's `copySelectionOnMouseUp`). A plain click left an empty selection, so it copies nothing and leaves
    /// the clipboard alone. A quick Alt-click then moves the program's cursor ([`AttachedTerminal::alt_click`]);
    /// `release` is the button's release. It's `None` for one the window never saw, and for a gesture canceled while the
    /// button may still be down ([`AttachedTerminal::cancel_gesture`]); neither moves the cursor.
    fn end_selection(&mut self, release: Option<&MouseUpEvent>, cx: &mut Context<Self>) {
        let Some(gesture) = self.select.take() else {
            return;
        };
        let text = self
            .committed
            .as_ref()
            .and_then(|view| view.read(cx).selected_text());
        // Through the counted write, so a file contents copy still reading stands down for it (R-1JGRX).
        if let Some(text) = &text {
            components::write_clipboard(ClipboardItem::new_string(text.clone()), cx);
        }
        if let Some(release) = release
            && release.modifiers.alt
            && gesture.quick.get()
        {
            self.alt_click(release.position, text.as_deref(), cx);
        }
    }

    /// A quick Alt-click (Option on a Mac) that selected at most one character, with the view on the live screen,
    /// moves the running program's cursor to the clicked cell by typing arrow keys, as the old app did
    /// (`altClickMovesCursor`, with the input mapping's port of xterm.js's MoveToCell). The keys go to the program as
    /// one group of ordinary key messages, so the supervisor encodes them in the program's cursor-key mode; like any
    /// input they clear the selection.
    fn alt_click(
        &mut self,
        position: Point<Pixels>,
        selected: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        // The old app's `text.length > 1`, which counts UTF-16 units: one character beyond the Basic Multilingual
        // Plane (an emoji) already counts as more than one there, and here too.
        if selected.is_some_and(|text| text.encode_utf16().count() > 1) {
            return;
        }
        let (Some(view), Some(attachment)) = (self.committed.clone(), self.attachment) else {
            return;
        };
        let shown = view.read(cx);
        if !shown.is_following() || shown.state.is_some_and(|state| state.exit.is_some()) {
            return;
        }
        let Some((x, y)) = self.cell_at(position, cx) else {
            return;
        };
        let keys = view.read(cx).cursor_moves_to(x, y, actions::THIS_PLATFORM);
        self.send_user(attachment, keys, cx);
    }

    /// Select the screen and all reachable history ([`actions::SelectAllInTerminal`], Cmd+A on a Mac).
    /// Copy is a separate action (R-8NRAE).
    fn select_all(
        &mut self,
        _: &actions::SelectAllInTerminal,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A drag in progress ends: its anchor would otherwise rebuild a selection over this one at the next move. So
        // does a press on the attachment messages, which is a drag that hasn't started.
        self.select = None;
        self.strip_press = None;
        if let Some(view) = &self.committed {
            view.update(cx, |view, cx| view.select_all(cx));
        }
    }

    /// Copy the local selection to the clipboard ([`actions::CopyTerminalSelection`], R-8NRAE). With nothing
    /// selected it does nothing, so the clipboard keeps what another program put there.
    fn copy_selection(
        &mut self,
        _: &actions::CopyTerminalSelection,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = self
            .committed
            .as_ref()
            .and_then(|view| view.read(cx).selected_text());
        // Through the counted write, so a file contents copy still reading stands down for it (R-1JGRX).
        if let Some(text) = text {
            components::write_clipboard(ClipboardItem::new_string(text), cx);
        }
    }
}

// ---- Text input ------------------------------------------------------------------------------------------------------

/// A key and the text it produces can arrive through different callbacks. Keep the input mapping's dead key and
/// the platform's marked range together so both callbacks see the same composition.
#[derive(Default)]
pub(super) struct TerminalComposition {
    mapping: Composition,
    marked: Option<usize>,
}

impl TerminalComposition {
    /// Route a key after checking focus. Only [`KeyRoute::TextInput`] may keep propagating (see [`program_input`]).
    pub(super) fn key(&mut self, event: &KeyDownEvent) -> KeyRoute {
        match actions::terminal_key_owner(event) {
            KeyOwner::App | KeyOwner::Terminal => KeyRoute::Nothing,
            KeyOwner::Program => program_input(event, actions::THIS_PLATFORM, &mut self.mapping),
        }
    }

    /// The platform measures its marked range in UTF-16 units. The terminal has no use for the text itself.
    pub(super) fn marked(&self) -> Option<usize> {
        self.marked
    }

    /// An empty mark ends the input method's composition. A dead key can still be waiting for its letter.
    pub(super) fn mark_text(&mut self, text: &str) {
        self.marked = (!text.is_empty()).then(|| text.encode_utf16().count());
        self.mapping.marked = self.marked.is_some();
    }

    /// A commit ends both kinds of composition. Leaving a dead key pending would hold back the next Enter after
    /// a composed `é`. Even a commit that bypassed key-down during a quick-launch sequence ends the composition,
    /// though none of its text goes to the program (R-TWPXK).
    pub(super) fn commit_text(&mut self, text: &str) -> Vec<GridInput> {
        *self = Self::default();
        committed_text(text)
    }
}

impl AttachedTerminal {
    /// Send the text the platform committed. Even without an attachment a commit ends the composition.
    pub(super) fn commit_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let group = self.composition.commit_text(text);
        if let Some(attachment) = self.attachment {
            self.send_user(attachment, group, cx);
        }
    }

    /// An input method is composing `text` (empty when it gave up): recorded, neither drawn nor sent.
    pub(crate) fn mark_text(&mut self, text: &str) {
        self.composition.mark_text(text);
    }

    /// A paste handed to the focused text input by the platform: the same as the app's own Paste
    /// ([`AttachedTerminal::paste`]), never typed text.
    ///
    /// NOTE: No platform GPUI ships for Farhelm calls this today (GPUI names only the web's DOM paste as a caller); it
    /// is here so that the input handler's default, which would type a paste as text, can never apply to a terminal.
    /// It does not wait behind the app's own pastes still reading the clipboard.
    pub(super) fn paste_item(&mut self, item: &ClipboardItem, cx: &mut Context<Self>) {
        let attachment = self.attachment.filter(|_| self.is_live());
        self.pasted(attachment, item, false, cx);
    }
}

/// The destination named by a frame's input handler. Hold the view weakly (R-R92HH) and ignore callbacks after
/// that destination goes away. GPUI replaces the handler each frame, so a commit can go to a different
/// handler from the one that took the mark.
pub(super) trait TerminalInputTarget: 'static {
    /// The target's composition while the target exists.
    fn composition<'a>(&self, cx: &'a App) -> Option<&'a TerminalComposition>;
    /// Update the marked range, or clear it for an empty string.
    fn mark_text(&self, text: &str, cx: &mut App);
    /// Give the commit to [`TerminalComposition::commit_text`] before delivering it.
    fn commit_text(&self, text: &str, cx: &mut App);
    /// Platform pastes have the same semantics as the Paste action, even for plain text.
    fn paste_item(&self, item: &ClipboardItem, cx: &mut App);
}

impl TerminalInputTarget for WeakEntity<AttachedTerminal> {
    fn composition<'a>(&self, cx: &'a App) -> Option<&'a TerminalComposition> {
        Some(&self.upgrade()?.read(cx).composition)
    }

    fn mark_text(&self, text: &str, cx: &mut App) {
        let _ = self.update(cx, |owner, _| owner.mark_text(text));
    }

    fn commit_text(&self, text: &str, cx: &mut App) {
        let _ = self.update(cx, |owner, cx| owner.commit_text(text, cx));
    }

    fn paste_item(&self, item: &ClipboardItem, cx: &mut App) {
        let _ = self.update(cx, |owner, cx| owner.paste_item(item, cx));
    }
}

/// The terminal's input handler: where the platform's text input commits text (see "Input" in the module docs).
///
/// A terminal has no document for an input method to edit, so this answers as an empty field with the caret at the
/// end of whatever is being composed: no text to read back, no position on screen for the candidate window (the old
/// app left it where the browser put it, too), and the target takes commits as typed text. Only the length of marked
/// text (an input method's composition, a Mac dead key's accent) is recorded. The text isn't drawn or sent. Showing it
/// at the cursor was left out of the old app as not worth its complexity, and the migration keeps input method work
/// to what GPUI gives (decided by the maintainer on 2026-11-12).
///
/// NOTE: It is an entity of its own that points at its terminal weakly, rather than the terminal itself. GPUI keeps
/// the frame's input handler (and so a strong handle to whatever implements it) past the frame that drew it, so a
/// terminal that was its own handler outlived its retirement by a frame, and with it its focus handle: focus stayed
/// on a terminal nobody drew, the focus coordinator's recovery never ran, and the window was left with nothing
/// focused (`session_pane`'s reset test caught it). Once the terminal is gone, every call here does nothing.
pub(super) struct TerminalInputHandler<T = WeakEntity<AttachedTerminal>> {
    target: T,
}

impl<T: TerminalInputTarget> TerminalInputHandler<T> {
    /// Use one handler for the lifetime of the target so its identity is stable across redraws.
    pub(super) fn new(target: T) -> Self {
        Self { target }
    }
}

impl<T: TerminalInputTarget> EntityInputHandler for TerminalInputHandler<T> {
    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        None
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let caret = self.target.composition(cx)?.marked().unwrap_or(0);
        Some(UTF16Selection {
            range: caret..caret,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, cx: &mut Context<Self>) -> Option<Range<usize>> {
        let marked = self.target.composition(cx)?.marked();
        marked.map(|length| 0..length)
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.target.mark_text("", cx);
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A quick-launch sequence takes the keys but can still produce a platform commit. End
        // the composition on either target without typing that text into a terminal (R-TWPXK).
        let text = if actions::key_capture_armed(cx) {
            ""
        } else {
            text
        };
        self.target.commit_text(text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        new_text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // While a template sequence is open, its text is dropped (R-TWPXK), and so must be its marks. On Linux the
        // letter that finishes a dead key arrives as an ordinary key, which the sequence takes. The terminal would never
        // hear that the composition is over, and would go on holding back Enter and Escape. A Mac's input method takes
        // that letter only while it sees a mark, and its commit clears the mark.
        let sequence = actions::key_capture_armed(cx) && actions::THIS_PLATFORM == Platform::Linux;
        let text = if sequence { "" } else { new_text };
        self.target.mark_text(text, cx);
    }

    fn paste(&mut self, item: ClipboardItem, _: &mut Window, cx: &mut Context<Self>) {
        self.target.paste_item(&item, cx);
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        None
    }

    fn character_index_for_point(
        &mut self,
        _: gpui::Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

/// Go to the back of the executor's queue once: what a stream's delivery loop awaits between batches, so a flood of
/// events never takes a whole turn of the main thread. The direct-agent view's loop uses it too.
pub(crate) async fn yield_now() {
    YieldNow(false).await
}

/// A future that is pending once, waking itself, so the task awaiting it goes to the back of its executor's queue.
struct YieldNow(bool);

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// The test bridge's `terminal_text` probe, which `scripts/gui-agent.py terminal-text` reads: the screen of the
/// terminal that holds focus in its window, which is the one a script's typing goes to. With focus elsewhere (a
/// control the script clicked, say) it reads nothing, rather than guessing which terminal was meant. The registry and
/// its reader are compiled into test builds too, so ordinary test runs cover them; only the bridge registration is
/// agent-only.
#[cfg(any(feature = "agent", test))]
mod probe {
    use gpui::{App, Global, WeakEntity};

    use super::AttachedTerminal;

    /// Every owner made so far, oldest first; dropped owners are pruned as new ones enroll.
    #[derive(Default)]
    struct Owners(Vec<WeakEntity<AttachedTerminal>>);

    impl Global for Owners {}

    /// Record a new owner, and make sure the bridge knows the probe.
    pub(super) fn enroll(owner: WeakEntity<AttachedTerminal>, cx: &mut App) {
        let owners = cx.default_global::<Owners>();
        owners.0.retain(|owner| owner.upgrade().is_some());
        owners.0.push(owner);
        #[cfg(feature = "agent")]
        gpui_agent::probe(cx, "terminal_text", |cx| {
            terminal_text(cx).map_or(serde_json::Value::Null, serde_json::Value::String)
        });
    }

    /// The screen text of the owner whose pane holds focus in its window; `None` when none does, or it shows no screen
    /// yet. Asks each window rather than trusting a flag the owner keeps, so an owner that stopped being drawn while
    /// it held focus is not read: focus moved on without it. Each window can have a focused terminal, so the active
    /// window's comes first, as that is the one a script types into; among inactive ones the oldest owner wins.
    pub(super) fn terminal_text(cx: &mut App) -> Option<String> {
        let owners: Vec<_> = cx
            .try_global::<Owners>()?
            .0
            .iter()
            .filter_map(|owner| owner.upgrade())
            .collect();
        let windows = cx.windows();
        // Per owner: whether its pane holds focus in some window, and whether that window is active.
        let focus_of = |owner: &gpui::Entity<AttachedTerminal>, cx: &mut App| {
            let focus = owner.read(cx).focus.clone();
            windows.iter().find_map(|window| {
                window
                    // The ticker's notion of active, which the headless bridge runs pin on.
                    .update(cx, |_, window, cx| {
                        focus
                            .is_focused(window)
                            .then(|| super::ticker::is_active(window, cx))
                    })
                    .ok()
                    .flatten()
            })
        };
        let mut fallback = None;
        for owner in owners {
            match focus_of(&owner, cx) {
                Some(true) => return owner.read(cx).terminal_text(cx),
                Some(false) if fallback.is_none() => fallback = Some(owner),
                _ => {}
            }
        }
        fallback?.read(cx).terminal_text(cx)
    }

    /// Hover the first staged file path a live owner's screen shows, owners whose pane holds focus first and then the
    /// oldest, each trying its host's staged paths in the pins file's order
    /// ([`crate::agent_startup::staged_file_paths`]); whether one was hovered. Focus first for the same reason as
    /// [`terminal_text`]: the focused terminal is the one a script is looking at.
    pub(super) fn hover_staged_file(cx: &mut App) -> bool {
        let Some(owners) = cx.try_global::<Owners>() else {
            return false;
        };
        let owners: Vec<_> = owners
            .0
            .iter()
            .filter_map(|owner| owner.upgrade())
            .collect();
        let windows = cx.windows();
        let focused = |owner: &gpui::Entity<AttachedTerminal>, cx: &mut App| {
            let focus = owner.read(cx).focus.clone();
            windows.iter().any(|window| {
                window
                    .update(cx, |_, window, _| focus.is_focused(window))
                    .unwrap_or(false)
            })
        };
        let mut ordered = Vec::with_capacity(owners.len());
        let mut rest = Vec::new();
        for owner in owners {
            if focused(&owner, cx) {
                ordered.push(owner);
            } else {
                rest.push(owner);
            }
        }
        ordered.extend(rest);
        ordered.into_iter().any(|owner| {
            let paths = crate::agent_startup::staged_file_paths(&owner.read(cx).target.session, cx);
            owner.update(cx, |owner, cx| {
                paths.iter().any(|path| owner.hover_text(path, cx))
            })
        })
    }

    /// Whether any live owner's view says the pointer rests on a link: a test's premise that a terminal it cannot
    /// reach directly (inside the main view) is seeing the hover it then checks the consequences of.
    #[cfg(test)]
    pub(crate) fn any_hovered_link(cx: &App) -> bool {
        cx.try_global::<Owners>().is_some_and(|owners| {
            owners
                .0
                .iter()
                .filter_map(|owner| owner.upgrade())
                .any(|owner| {
                    owner
                        .read(cx)
                        .committed
                        .as_ref()
                        .is_some_and(|view| view.read(cx).hovered_link().is_some())
                })
        })
    }
}

/// Whether any terminal says the pointer rests on a link ([`probe::any_hovered_link`]), for tests outside this module.
#[cfg(test)]
pub(crate) fn any_hovered_link(cx: &App) -> bool {
    probe::any_hovered_link(cx)
}

/// Hover the first staged file path a terminal shows ([`probe::hover_staged_file`]): `super::hover_staged_file`'s
/// work, kept here because it needs the owners' registry and their private hover.
#[cfg(any(feature = "agent", test))]
pub(crate) fn hover_staged_file(cx: &mut App) -> bool {
    probe::hover_staged_file(cx)
}
