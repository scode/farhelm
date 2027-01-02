//! The main pane beside the session list: the selected session's top row and live terminal, or what the window says
//! with no session open.
//!
//! R-K1MAG: the agent's real TUI is live. The pane owns the selected session's
//! terminals, the agent terminal and one per shell tab (the terminal area's [`TerminalSet`], which draws whichever the
//! user chose), and draws the session's top row above them ([`header`]: the lifecycle actions, and the left region
//! holding the set's tab strip and the open-tunnels pill), with the lines a long Restart or Replace, a refusal and a
//! Replace's YOLO question add between the two, and the details bar below it ([`details`]: the session's status,
//! title, host, age, managed checkout, directory and command line). Neither row keeps anything that belongs to a
//! session's state: both read the store and the operation store while they draw. The bar's copy fields' brief
//! confirmations are the one thing kept, with the mounted terminals, so they go when the selection does.
//!
//! - **Recent conversations.** Switching sessions normally drops the terminal set and all its streams. For the
//!   most recent directly integrated agents visited ([`RECENT_CONVERSATIONS`]), including the open one, the pane keeps
//!   the direct view and its lease (R-SXBM3). The stream keeps feeding the same transcript, so a return needs no
//!   replay. A new set around it restores the shell tabs. Opening a terminal session leaves the order alone.
//!   A selection the list cannot show (past a cut listing, say) is still the open session.
//! - **Submitted work protects the whole set, however old the visit.** The outbox survives a switch (R-A70GF),
//!   but only the attachment can keep receiving live answers. So when the selection moves on while the surface
//!   holds submitted work (`DirectAgentView::holds_submitted_work`), or a note about prompts the user has yet to deal
//!   with (`DirectAgentView::names_unsent_work`) on a run that still takes prompts, the pane parks the set, attached,
//!   under its own lease, and not inert, so that work still settles while another session shows (R-CZFGC). A note on a
//!   run that takes none cannot be cleared by a send, so it keeps a set parked only until the user has seen it once.
//!   Selecting the session again mounts that very set. Until the work settles and no such note is left, even its
//!   shell tabs stay attached. Then only a recent conversation keeps its stream. R-CZFGC covers transfers.
//! - **Out of view.** Both reasons end when [`parking_over`] rules out reuse. Nothing draws a parked view, so
//!   it takes no keys (focus on an undrawn handle takes none, `crate::focus`). Both the automatic seen mark
//!   (`session_list::selection`) and the pane's interaction watch follow the open session alone. A held press
//!   on a link or selection ends as on a tab switch (R-DVRZ1, [`TerminalSet::hide_shown_terminal`]).
//! - **One UI session.** The terminal is made with the current UI session's opener and retires with that session. The
//!   pane keeps it in [`PerSession`], which compares the current UI session with the one it was made under each time
//!   the pane reaches it, drawing included, so a terminal made for an earlier connection is never drawn or focused. The
//!   session that a reset rebuilds gets a new terminal set for the selection that survived.
//! - **Focus.** The shown terminal is home (R-S0XCJ). When the pane makes the set, home is the
//!   remembered tab if it can be shown, or the agent terminal. It follows each choice in the strip. When a chosen
//!   tab goes, home follows the nearest earlier surviving tab, or the main terminal when there is none.
//!   Each time, the pane tells the focus coordinator, which gives it focus only if nothing else holds it. That covers
//!   the automatic choices: the session opened at startup, and the next session after the open one went away, from
//!   the command line or an agent included. When the user chooses a session ([`chosen`]), its terminal also takes
//!   focus, from whatever holds it, through [`focus::choose_terminal`] with the mark of the click that chose it.
//! - **A Delete of the open session.** From the moment its request is sent until the helm answers, the top row shows
//!   what the row says in place of its actions ([`header`]), a scrim over the terminal says it again (stopping the
//!   agent, stopping its terminal tabs, or deleting), and the terminal's own notices are held back
//!   ([`AttachedTerminal::hold_notices`](crate::terminal::attached::AttachedTerminal::hold_notices)): the Delete kills
//!   the agent and detaches the viewer, so the exit line ("The process was asked to stop (signal 15)") and the reconnect card
//!   ("Session unavailable — reconnecting") would otherwise read as failures while the Delete is going as asked.
//!   R-GDF5Z: "a scrim over its terminal says it again", and "The terminal's own 'Detached' notice, which the Delete
//!   itself causes, is held back meanwhile. If the Delete fails, the row and header come back with the refusal shown,
//!   and a held notice appears." Both the scrim and the hold ask the operation store while they draw
//!   ([`delete::in_flight`]), so neither keeps a copy that could outlive the request. A refusal therefore takes the
//!   scrim away and lets the terminal show whatever it has to say by then, while the row shows the refusal. A Delete
//!   that succeeds removes the session, and the selection rules take the pane from there. Ported from the old app's
//!   `.terminal-delete-overlay` (`session_view.rs` and app.css at the reference commit) and its held banner
//!   (`showBanner` in terminal.js), which held every banner the delete caused, not only "Detached".
//!
//!   The scrim draws no hitbox and tracks no focus, so the terminal under it keeps focus, keys and clicks: the old
//!   overlay took no pointer events either, so that a click is never eaten by something on its way out. The Delete
//!   holds the session's other operations meanwhile anyway.
//! - **A Restart of the open session.** While this window's Restart of the session (or its Restart with, which runs as
//!   the same work) is in flight, the terminal's reconnect card is held back, and nothing else is. A Restart stops the
//!   agent, and the supervisor moves the viewer to the relaunched terminal with a detach that reconnects, so the card
//!   would announce an outage the user just asked for; the old app's `terminal-restart.spec.ts` ("a restarted session
//!   reconnects without a detach banner") already ruled out even a brief red banner there. Holding the card for the
//!   Restart, and showing it if the reattach fails, was decided by the migration's orchestrator on 2026-11-15. The
//!   pane's hold is the Delete's ([`restart::in_flight`] in place of [`delete::in_flight`]), asked while drawing, so it
//!   keeps no copy that could outlive the request; but the helm answers a Restart while the stream still waits to
//!   reattach, so the terminal keeps holding the card for a recovery that began under the hold until that recovery
//!   ends or its first attempt fails ([`AttachedTerminal`](crate::terminal::attached::AttachedTerminal)'s
//!   `recovery_held`). A stall's or refusal's band and the exit line are not held: the decision named only the card,
//!   and only the agent's terminal is held, since a Restart detaches no tab.
//! - **A Suspend of the open session's host** from this window holds back the reconnect card too (decided by this area
//!   on 2026-11-16, extending the orchestrator's 2026-11-15 Restart hold). The stream can end before the host's
//!   suspended state reaches the window. Live pushes still arrive while the command is pending, and the hold keeps
//!   the requested disconnect from briefly looking like an outage. A shown tab or a Suspend from another row keeps
//!   the ordinary reconnect behavior.
//!
//! The pane acts from observers (the selection, the user's choices, the connection), never from drawing: focus moves
//! made while a frame is drawn are not reliably drawn themselves, and observers also run for a window that is not drawn
//! at all. Only the scrim's spinner handle is taken and dropped while drawing, as the session list's is, since it
//! matters only to frames. A terminal made in a hidden window opens its stream only once it is drawn and measured, as
//! any terminal does.
//!
//! With no session open, the pane shows Welcome only once the helm has shown that there are no sessions
//! ([`crate::session_list::empty_fleet`]). Before the session list has been read it says "Loading sessions…". It stays
//! blank if the list cannot prove the fleet empty or if a session still needs to open. The same proof makes Welcome's
//! Start a session button home (R-R9CNH), including while busy.
//!
//! - **The recovery card.** A session whose agent a host reboot or a Farhelm update ended, or whose terminal is gone,
//!   has no agent terminal to attach to, so the pane draws the recovery card ([`card`]) in its place, with the card as
//!   home. [`card::Follow`] tells it when. What becomes of the terminal set depends on the session's shell tabs, which can
//!   outlive the agent (R-S4T8H):
//!   - **None listed.** The pane mounts no set, or drops the one it has, streams and all, unless the shown shell tab
//!     has only just gone, which the set must remember for the next Cmd+W (R-X3S14). The card stands alone between the
//!     top row and the details bar. When the session comes out of its card (restarted, from here or anywhere), the pane
//!     mounts a new set under a new lease, as a fresh view would.
//!   - **Some listed.** The pane keeps or mounts the set, whose main surface gives way to the card
//!     ([`TerminalSet::set_card`]): the strip shows, the shell tabs work, and the card is drawn, and is home, only
//!     while the main tab is shown. A set kept this way stays while the card applies, also after its last shell tab
//!     goes, and then draws no strip. Out of the card, the same set makes the agent's surface again, so the tabs keep
//!     their streams.
//! - **The unavailable card.** A session whose host the helm cannot reach shows the unavailable card ([`unavailable`])
//!   over the area the terminals take, with its last-known status and age in a band above that area. Stale beats
//!   interrupted, so such a session never shows the interrupted card. The terminals the pane already shows stay, inert
//!   beneath the card with their notices held back, and come back to life when the host answers; a session opened while
//!   its host is away gets none until then, any parked attachment included. While the card shows it is home, and an inert
//!   terminal holds no focus, so focus one of the session's terminals held goes home to the card through the focus
//!   coordinator. For a suspended or stopped host the card offers Resume, and a session's own suspended environment
//!   reads "Session suspended" in its provider's words (`unavailable.rs`, "A suspended or stopped host offers Resume").
//!   When the host answers, retained terminals skip what is left of their reconnect wait (up to 30 seconds), as the
//!   old app's did when the session's `unavailable` flag cleared (`terminal.js` `sync`). A parked view does so when its
//!   session is opened again, because nobody watches its host while it is parked (R-58N4A).
//! - **The retired card.** A retired containerized session supports Delete only and has no terminal to attach to, so
//!   the pane mounts none for it, ever, and draws the retired card ([`retired`]) where the terminals would be, with the
//!   card as home, while its host is reachable; the unavailable card stands there alone while it is not. A set made
//!   before the session's row arrived is dropped once the row says it is retired.
//! - **The trust hint band** ([`trust_band`]), between the top row's lines and the terminal, taking height from it,
//!   while the session's agent (Claude, Codex or Muse) asks whether to trust its folder. Its state is an entity
//!   the pane keeps for the window's life: it reads trust, which the helm does not push, and remembers hidden
//!   occurrences across session switches.
//!
//! - **Interaction is attention.** While the open session reads as waiting ([`SessionRow::effectively_waiting`]) in an
//!   active window ([`ticker::is_active`]), a key pressed with focus inside the pane, or a press or scroll of the
//!   pointer over it, tells the helm the user is attending to that session (`POST /api/sessions/{id}/attention`,
//!   `interaction`), which withdraws its ntfy alert during the grace period (R-8XZ82). Merely having the
//!   session open is not evidence, so nothing is sent until the user does something; nor is anything sent for events
//!   elsewhere in the window, behind a dialog over the pane, or in another window. The listeners are passive: they run
//!   in the capture phase, before the terminal (whose wheel handler stops propagation) sees the event, and take
//!   nothing from it. Dictation, the Sessions focus shortcut and Command+comma can take a key before capture,
//!   and a lone modifier never generates a key-down. The interceptor checks the pane's context at the press
//!   and reports here too.
//!   All sources share one throttle per session, one signal every [`INTERACTION_GAP`], trailing edge: a burst
//!   (a trackpad scroll, typing) costs one request now and at most one more at the end of the gap. The window's
//!   activity and the open session are checked when the event happens; the trailing signal then goes for that session
//!   even if the user has since left the window or opened another, so a withdrawal is delayed, not swallowed by the
//!   throttle. It is dropped only if the session no longer reads as waiting by then (nothing is left to withdraw) or
//!   the pane is gone. A trailing signal carries the age of the interaction it stands for, so the helm counts the user
//!   aware from the interaction, not from the send: an alert that began in between is not one they saw.
//!
//! NOTE: The scrim covers whichever terminal is shown, as the old one covered every pane; a Delete holds back the
//! notices of all of them.

pub(crate) mod card;
pub(crate) mod details;
pub(crate) mod header;
mod hook_band;
pub(crate) mod input_warning;
#[cfg(test)]
pub(crate) use hook_band::golden as hook_band_golden;
#[cfg(test)]
pub(crate) use trust_band::golden as trust_band_golden;
mod retired;
pub(crate) mod trust_band;
pub(crate) mod unavailable;

#[cfg(test)]
mod card_tests;
#[cfg(test)]
mod carried_tests;
#[cfg(test)]
mod details_tests;
#[cfg(test)]
mod environment_tests;
#[cfg(test)]
mod header_tests;
#[cfg(test)]
pub(crate) mod interaction_tests;
#[cfg(test)]
mod retired_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trust_band_tests;
#[cfg(test)]
mod unavailable_tests;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use farhelm_helm_client::Collections;
use farhelm_proto::StreamKind;
use farhelm_proto::ui_channel::{Collection, SessionRow};
use gpui::{
    AnyElement, App, AppContext as _, BorrowAppContext as _, Context, DispatchPhase, Div, Entity,
    FocusHandle, Global, HitboxBehavior, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseDownEvent, ParentElement, Render, Role, ScrollEvent, ScrollHandle, Stateful,
    StatefulInteractiveElement as _, Styled, Subscription, WeakFocusHandle, Window, canvas, div,
    px,
};

use crate::components::{Spinner, status_card, status_heading};
use crate::desktop::title_band::{self, Row};
use crate::focus::{self, Mark};
use crate::host_text::HostSentence;
use crate::local_state::{self, LocalState};
use crate::local_time;
use crate::session::{self, PerSession, UiSession};
use crate::session_list::replace_yolo::{self, Surface};
use crate::session_list::{age, delete, environment, outcome, restart};
use std::rc::Rc;

use crate::terminal::CellMetrics;
use crate::terminal::attached::{Hold, SavedPlace, TerminalTarget};
use crate::terminal::set::{RetainedDirect, SharedHold, TabStep, TerminalSet};
use crate::voice::files::Stopped;
use crate::welcome::{PANE_PREFIX, WelcomeContent};
use crate::{session_list, theme, ticker};

/// The pane can drop a terminal entirely on a switch. Its place belongs to
/// this UI session, unlike the tab choice that survives a reset (R-SA04J).
#[derive(Default)]
struct ReadingPlaces(PerSession<HashMap<PlaceKey, SavedPlace>>);

// Two agents under one key can have the same run number. Shell tabs ignore both.
type PlaceKey = (String, Option<String>, Option<String>);

impl Global for ReadingPlaces {}

/// Save the last view of this terminal, clearing any earlier place if the
/// user returned to live output. The cap makes no recency guarantee.
pub(crate) fn remember_place(
    target: &TerminalTarget,
    agent: Option<&str>,
    place: Option<SavedPlace>,
    cx: &mut App,
) {
    cx.update_default_global::<ReadingPlaces, _>(|places, cx| {
        let places = places.0.current(cx);
        let key = (
            target.session.clone(),
            target.tab.clone(),
            agent.map(str::to_owned),
        );
        places.remove(&key);
        if let Some(place) = place {
            if places.len() >= 256
                && let Some(old) = places.keys().next().cloned()
            {
                places.remove(&old);
            }
            places.insert(key, place);
        }
    });
}

/// The last frame can keep a departed viewer alive through a replay.
/// Leave the saved place available for the viewer that replaces it.
pub(crate) fn saved_place(
    target: &TerminalTarget,
    agent: Option<&str>,
    cx: &mut App,
) -> Option<SavedPlace> {
    cx.update_default_global::<ReadingPlaces, _>(|places, cx| {
        places
            .0
            .current(cx)
            .get(&(
                target.session.clone(),
                target.tab.clone(),
                agent.map(str::to_owned),
            ))
            .copied()
    })
}

/// The user's latest choice of a session, kept until the pane has acted on it.
///
/// The session list records a choice when the user clicks a row, but the terminal that is to take focus does not exist
/// yet then: the pane makes it once it sees the selection change, after the click's handler has returned. So the click
/// leaves its session and mark here, and the pane picks them up.
///
/// NOTE: This is app-wide while focus is per window, so it assumes one window. With two windows each pane would act on
/// a click made in the other, whose mark has not moved on in that window, and pull focus off a control there. The app
/// opens one window today, and the selection itself ([`LocalState`]) is app-wide too. Supporting more would mean
/// recording the clicked window with the choice; the row's click handler has it.
#[derive(Default)]
struct Chosen {
    /// Counts the choices made, so the pane acts on each exactly once. A choice of the session already open changes
    /// nothing else the pane could notice.
    serial: u64,
    /// The latest choice: the session's key and the mark taken when the user made it.
    latest: Option<(String, Mark)>,
}

impl Global for Chosen {}

/// The user chose the session filed under `key`, with `mark` taken at the click that chose it: its terminal takes focus
/// once the pane has it, unless the user has moved on since `mark` (R-CAC7H: "Choosing a session, including the one
/// already selected, focuses its terminal"). The session list calls this beside selecting the session; automatic
/// selections do not, so their terminal only becomes home.
pub(crate) fn chosen(key: &str, mark: Mark, cx: &mut App) {
    let chosen = cx.default_global::<Chosen>();
    chosen.serial += 1;
    chosen.latest = Some((key.to_owned(), mark));
}

/// The shortest time between two interaction signals for one session (the module docs, "Interaction is attention").
/// Two seconds keeps a held alert's withdrawal well inside the shortest grace period the Settings card offers (five
/// seconds), while a burst of keys or scroll steps costs at most one request per gap.
pub(crate) const INTERACTION_GAP: Duration = Duration::from_secs(2);

/// When the pane last sent an interaction signal for each session still within its gap, and when the latest
/// interaction it held back for each session happened: the throttle's whole state. Pure over the times it is given, so
/// the pane reads the clock (the executor's, which tests control) and this only decides. `sent` entries go once their
/// gap has passed and `held_back` ones when their trailing signal goes, so it holds at most the few sessions acted on
/// in the last gap.
#[derive(Default)]
struct Interactions {
    sent: HashMap<String, Instant>,
    /// The trailing signal reports how long ago this was, so the helm dates the attention by the latest held-back
    /// interaction rather than by the send (`SessionAttentionRequest::age_ms`).
    held_back: HashMap<String, Instant>,
}

impl Interactions {
    /// Whether an interaction with `key` at `now` is sent now (`None`, recorded as sent) or must wait the returned
    /// time for the gap since the last signal for the same session to pass. The gap is per session: another session's
    /// signal never waits.
    fn admit(&mut self, key: &str, now: Instant) -> Option<Duration> {
        self.sent
            .retain(|_, at| now.saturating_duration_since(*at) < INTERACTION_GAP);
        if let Some(at) = self.sent.get(key) {
            return Some(INTERACTION_GAP - now.saturating_duration_since(*at));
        }
        self.sent.insert(key.to_owned(), now);
        None
    }
}

/// Whether the session filed under `key` reads as waiting ([`SessionRow::effectively_waiting`]) in the current UI
/// session's store: the condition for every interaction signal, since an alert is held only for such a session.
fn reads_waiting(key: &str, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .is_some_and(SessionRow::effectively_waiting)
    })
}

/// The main pane. The main view holds one for the window's life.
///
/// Like the session list, it must be made after the connection ([`session::start`]): it observes the connection it
/// finds when it is made.
pub struct SessionPane {
    /// The selected session's terminal under the current UI session, `None` with no session open (or while the window is
    /// inert). Reached only through [`PerSession::current`], so a reset drops it.
    mounted: PerSession<Option<Mounted>>,
    /// The visit order and the attachments kept out of view. A session opened while unavailable has a mounted
    /// card but leaves its attachment here until it can show terminals again.
    parked: PerSession<Parking>,
    /// The serial of the last choice acted on ([`Chosen`]).
    handled: u64,
    /// The pane's spinner, held exactly while the scrim, the Stop button's "Stopping…", a long Restart's or Replace's
    /// line or a spinning unavailable card shows in an active window, and worked out at the top of each frame as the session
    /// list works out its own: everything that decides it (the operation store, the shared clocks, the selection, the
    /// window's activation) redraws the window when it changes.
    spinner: Option<Spinner>,
    /// Where the top row's buttons were last drawn, and the question it opened ([`header::Header`]).
    header: header::Header,
    /// The exact input failures covered by the last visible Dismiss button.
    input_warning: crate::prompt::ActionFrame<Vec<std::rc::Rc<input_warning::Warning>>>,
    /// The pulse's ticks for the details bar's running mark, held exactly while the bar shows one in an active window,
    /// and worked out at the top of each frame like `spinner`.
    pulse: Option<ticker::Pulsing>,
    /// The ticker's 30-second clock, held exactly while the details bar or the stale band shows an age, so the age
    /// moves on with the rows' ages and no timer of the pane's own (R-6JJR1, R-S3PJN). Worked
    /// out at the top of each frame like `spinner`.
    clock: Option<ticker::Clock>,
    /// Tells the pane when the open session's recovery card changes or its host comes into or out of reach,
    /// when the fleet becomes empty or stops being so, and when a parked set's agent or session changes ([`card::Follow`]).
    _card: Entity<card::Follow>,
    /// Start a session stays home while busy over a proven empty fleet (R-R9CNH).
    ///
    /// Under R-6XCCZ, drop Welcome on the listing so the terminal can
    /// take focus at selection (R-7MQW1).
    welcome: WelcomeContent,
    /// The trust hint band's state ([`trust_band`]), drawn above the open session's terminal while it applies.
    trust_band: Entity<trust_band::TrustBand>,
    hook_band: Entity<hook_band::HookBand>,
    /// Act on a change of the selection, of the user's choice, of the connection and of the open session's card, and
    /// redraw when the trust hint band's state changes.
    _observing: Vec<Subscription>,
    /// The interaction signal's throttle (the module docs, "Interaction is attention").
    interactions: Interactions,
    /// The trailing signal a throttled interaction left to send at the end of the gap, per session: at most one each.
    /// Dropping one (the pane going) cancels it.
    trailing: HashMap<String, ticker::Deadline>,
}

/// What the pane keeps for the open session: the session's key, the terminals it shows (the session's agent terminal
/// and its tabs) unless its recovery card stands alone or it opened on an unreachable host, the cards' focus handle,
/// the cards' scroll state, and the details bar's copy confirmations. Only the attachments [`SessionPane::park`]
/// keeps survive a switch. The terminals also go when the session goes into
/// its recovery card with no shell tab listed. The Replace question the recovery card asked is kept by the card
/// ([`card::keep_question`]), since the row menu reads it too, and the pane drops it when the selection changes and
/// whenever the card is not shown, a shell tab or the unavailable card in its place included
/// ([`card::drop_question`]).
struct Mounted {
    key: String,
    /// `None` while the session's recovery card stands alone, while a session opened on an unreachable host waits for
    /// it, or when the terminal font could not be measured.
    set: Option<Entity<TerminalSet>>,
    /// Keeps home on the set's shown terminal as the user chooses tabs and tabs come and go.
    _home: Option<Subscription>,
    /// Where the shortcut left for Sessions. Keep this on the mount so switching away and
    /// back drops it even if the same chat and its fields stayed attached.
    sessions_origin: Option<WeakFocusHandle>,
    copies: details::Copies,
    /// The focus handle of whichever card shows, the interrupted card, the retired card or the unavailable one, a tab
    /// stop: home while one shows. One handle for all three, since a session never shows two, and a card that turns
    /// into another (its host dropping away) keeps focus on the card that replaces it.
    card_focus: FocusHandle,
    /// The scroll state of the unavailable card or the recovery card, whichever shows (a session never shows both), so
    /// it stays where the user scrolled it from frame to frame.
    scroll: ScrollHandle,
    /// The row the interrupted card was last drawn from, kept only to go on drawing the card while the store holds no
    /// row for the session at all: between the helm removing a confirmed Replace's source and its reply, the selection
    /// stays on the source (`session_list::selection`), and the card stays up with the Replace's wait line until the
    /// reply opens the replacement, as the old view, which kept its own copy of the session, did. Never drawn while the
    /// store has a row, so it cannot show anything the store contradicts. Kept with the key it was read under and drawn
    /// only for that key. A `Mounted` belongs to one session anyway (`sync` makes a new one whenever the selection's key
    /// changes, and `render` draws the key of the `Mounted` it holds), so the key only states that in the value, and
    /// `render` asserts it in debug builds.
    card_row: Option<(String, SessionRow)>,
    /// The row's stale reading at the last `sync`, kept per open session so that opening another session never reads as
    /// recovery. An attachment taken back from [`SessionPane::parked`] starts as stale whatever its row said last.
    /// Its host can have gone and come back while nobody watched, so its first `sync` on a reachable host has to
    /// count as the host answering again (R-58N4A).
    stale: bool,
}

/// Whether the store rules out reusing a direct attachment, even for protected work. A recovery card replaces
/// the main surface (R-S4T8H), so a Restart gets a fresh attachment. An omitted row can mean a filter or a cut
/// listing, so only a real row can tell us the main surface changed kind. On a partial listing the list can
/// still have evidence of removal from the query that named the open session, or a Delete or Replace reply.
fn parking_over(key: &str, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        let collections = store.read(cx).collections();
        match collections.get::<SessionRow>(key) {
            Some(row) => {
                session_list::retired::is(row)
                    || card::shows_row(key, row, cx)
                    || row.info.agent_kind.stream_kind() != StreamKind::DirectAgent
            }
            None => {
                session::listing_proves_gone(collections, key)
                    || delete::confirmed_gone(key, cx)
                    || delete::named_omission(cx) == Some(key)
            }
        }
    })
}

/// Count the open conversation too. Protected work can hold more than this many attachments.
const RECENT_CONVERSATIONS: usize = 5;

/// Both kinds of parking share the mounted set's lifetime boundary (`PerSession`). The order is local to the
/// pane. The helm's visit history also counts terminal sessions and survives resets, so it can't tell us what to keep.
#[derive(Default)]
struct Parking {
    /// Distinct full session keys, oldest first. Includes the mounted direct surface, which has no entry in `owners`.
    recent: Vec<String>,
    owners: HashMap<String, Parked>,
}

impl Parking {
    /// Count a visit once the selected session has a direct surface, even behind the unavailable card or on a
    /// shell tab. Only the selected session gets here, so notifications after the first find it newest already.
    fn visit(&mut self, mounted: &Mounted, cx: &App) {
        let key = &mounted.key;
        if self.recent.last() == Some(key) || parking_over(key, cx) {
            return;
        }
        if !self.owners.contains_key(key)
            && !mounted
                .set
                .as_ref()
                .is_some_and(|set| set.read(cx).main().direct_agent().is_some())
        {
            return;
        }
        // Move the incoming key before evicting. In particular, returning to the oldest of five drops nothing.
        self.recent.retain(|other| other != key);
        self.recent.push(key.clone());
        if self.recent.len() > RECENT_CONVERSATIONS {
            let oldest = self.recent.remove(0);
            if matches!(self.owners.get(&oldest), Some(Parked::Recent(_))) {
                self.owners.remove(&oldest);
            }
        }
    }

    /// A notification can arrive after another set has taken over the same key, even with the same direct view.
    /// Release only the set that subscribed. Settlement never changes the order or fills a vacancy.
    fn settled(&mut self, key: &str, watched: gpui::EntityId, cx: &mut App) {
        let Some(Parked::Protected { set, .. }) = self.owners.get(key) else {
            return;
        };
        if set.entity_id() != watched {
            return;
        }
        set.update(cx, |set, cx| set.remember_shell_places(cx));
        if self.recent.iter().any(|recent| recent == key)
            && let Some(direct) = set.read(cx).retain_direct()
        {
            self.owners.insert(key.to_owned(), Parked::Recent(direct));
        } else {
            self.owners.remove(key);
        }
    }
}

/// Only a protected set keeps shell viewers and observes settlement. Dropping the entry on return, eviction or
/// retirement ends any watch along with it.
enum Parked {
    Protected {
        set: Entity<TerminalSet>,
        _settled: Subscription,
    },
    Recent(RetainedDirect),
}

impl Parked {
    /// Kept views also own a stream when hidden. A row can replace its agent without changing
    /// either the session key or the stream kind.
    fn view(&self, cx: &App) -> Option<Entity<crate::direct_agent::DirectAgentView>> {
        match self {
            Self::Recent(direct) => Some(direct.view().clone()),
            Self::Protected { set, .. } => set.read(cx).main().direct_agent().cloned(),
        }
    }

    /// A hidden row may be missing for the duration of a filter. Keep its attachment until
    /// the store actually names another agent or proves the session gone.
    fn replaced(&self, key: &str, cx: &App) -> bool {
        session::listed_agent(key, cx).is_some_and(|listed| {
            self.view(cx)
                .is_some_and(|view| view.read(cx).agent_instance() != listed.as_deref())
        })
    }

    /// Protected sets return with their tabs intact. Otherwise restore the remembered tab as on a fresh open,
    /// supplying the existing direct attachment before the set opens anything.
    fn bring_back(
        self,
        session: &Entity<UiSession>,
        key: &str,
        card_focus: &FocusHandle,
        cx: &mut App,
    ) -> Entity<TerminalSet> {
        match self {
            Self::Protected { set, .. } => {
                set.update(cx, |set, cx| {
                    set.unpark(card_focus.clone());
                    set.returned(cx);
                });
                set
            }
            Self::Recent(direct) => cx.new(|cx| {
                TerminalSet::with_retained(
                    session,
                    key.to_owned(),
                    notice_hold(key),
                    card_focus.clone(),
                    direct,
                    cx,
                )
            }),
        }
    }
}

impl Mounted {
    /// What the pane keeps for the session filed under `key` under `session`: `parked` when the pane held that
    /// session's attachment out of view, else its terminals when `terminal` says so ([`terminals`]), beside the
    /// recovery card when `card` says that applies. `None` when it wants new terminals and they cannot be made.
    /// The pane then stays blank and tries again on the next change. With the card, only its shell tabs are missing.
    fn new(
        session: &Entity<UiSession>,
        key: String,
        parked: Option<Parked>,
        terminal: bool,
        card: bool,
        cx: &mut Context<SessionPane>,
    ) -> Option<Self> {
        let card_focus = cx.focus_handle().tab_stop(true);
        let stale = parked.is_some();
        let set = match parked {
            Some(parked) => Some(parked.bring_back(session, &key, &card_focus, cx)),
            None if terminal => {
                let set = terminals(session, &key, &card_focus, card, cx);
                if set.is_none() && !card {
                    return None;
                }
                set
            }
            None => None,
        };
        Some(Mounted {
            key,
            set,
            _home: None,
            sessions_origin: None,
            copies: details::Copies::new(cx),
            card_focus,
            scroll: ScrollHandle::new(),
            card_row: None,
            stale, // The `sync` that mounts this reads it and sets it at once.
        })
    }

    /// Where focus rests for this session: the unavailable card while `unavailable` says it shows, over the terminals
    /// or not; else what the set shows, which is the recovery card while that has the shown main tab's place
    /// ([`TerminalSet::home`]); or, without a set, the recovery or retired card while `card` says one applies. `None`
    /// with none of them (terminals that could not be made), rather than a handle nothing draws.
    fn home(&self, card: bool, unavailable: bool, cx: &App) -> Option<FocusHandle> {
        if unavailable {
            return Some(self.card_focus.clone());
        }
        match &self.set {
            Some(set) => set.read(cx).home(cx),
            None => card.then(|| self.card_focus.clone()),
        }
    }

    /// [`Mounted::home`] as the store says now.
    fn home_now(&self, cx: &App) -> Option<FocusHandle> {
        let card = card::shows(&self.key, cx) || retired::shows(&self.key, cx);
        self.home(card, unavailable::shows(&self.key, cx), cx)
    }

    /// Whether the pane shows the recovery card now: it applies, and no shell tab is shown instead (R-S4T8H).
    fn draws_card(&self, cx: &App) -> bool {
        card::shows(&self.key, cx)
            && self
                .set
                .as_ref()
                .is_none_or(|set| set.read(cx).shows_main())
    }
}

/// The terminals of the session filed under `key` ([`TerminalSet`]: the agent terminal and its tabs, under one lease of
/// their own, or its tabs beside the recovery card when `card` says that applies), made for `session`, at the text size
/// every open terminal is drawn at now ([`crate::terminal::text_size::current`]). `card_focus` is where focus rests on
/// the card. `None` when the text system cannot measure the terminal font, which is logged.
fn terminals(
    session: &Entity<UiSession>,
    key: &str,
    card_focus: &FocusHandle,
    card: bool,
    cx: &mut Context<SessionPane>,
) -> Option<Entity<TerminalSet>> {
    // At the size every open terminal is drawn at now, so a new one does not start at the default and jump.
    let Some(metrics) = CellMetrics::measure(crate::terminal::text_size::current(cx), cx) else {
        tracing::warn!("could not measure the terminal font; the session's terminal is not shown");
        return None;
    };
    let card_focus = card_focus.clone();
    Some(cx.new(|cx| {
        TerminalSet::new(
            session,
            key.to_owned(),
            metrics,
            notice_hold(key),
            card_focus,
            card,
            cx,
        )
    }))
}

/// Both new and restored terminals follow the current operation and host state, even across set replacements.
fn notice_hold(key: &str) -> SharedHold {
    let held = key.to_owned();
    // Asked while the terminals draw, from the current UI session's operation store, which notifies when a request
    // starts or settles, and its store, which notifies with every push. A terminal outlives no UI session (it retires
    // with its own), so the stores it reads are always the ones its Delete or Restart went through and its row arrives
    // in. Everything is held while a Delete runs (see the module docs) and while the unavailable card shows over the
    // terminals, which says why they are not live, so their own reconnect card would only say it again; the reconnect
    // card alone while this window's Restart or Suspend is in flight. A Delete and a Restart never overlap: one per
    // session at a time.
    Rc::new(move |cx| {
        if delete::in_flight(&held, cx).is_some() || unavailable::shows(&held, cx) {
            Hold::Everything
        } else if restart::in_flight(&held, cx) || environment::suspend_in_flight(&held, cx) {
            Hold::ReconnectCard
        } else {
            Hold::Nothing
        }
    })
}

impl SessionPane {
    /// Draw the mounted session's real header without the terminal body, so a golden can compare the row at two widths.
    #[cfg(test)]
    pub(crate) fn golden_header(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self
            .mounted
            .current(cx)
            .as_ref()
            .map(|mounted| mounted.key.clone());
        match key {
            Some(key) => self.header_row(&key, 0, window, cx),
            None => div().into_any_element(),
        }
    }

    /// The pane in `window`, which follows the selection, the user's choices and the connection from here on, and
    /// mounts the selected session's terminal once the window's first frame exists.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        crate::voice::controller::register(window, cx);
        let mut observing = vec![
            session_list::seen::observe(cx, |_, cx| cx.notify()),
            cx.observe_global_in::<LocalState>(window, Self::sync),
            cx.observe_global_in::<Chosen>(window, Self::sync),
            // A hidden session's successful Delete or Replace can follow a filtered push with no further
            // change to the store or selection (R-6XCCZ). Release its attachment on that reply.
            cx.observe_global::<delete::ConfirmedGone>(Self::prune_parked),
            cx.observe_global::<input_warning::Warnings>(|_, cx| cx.notify()),
            cx.observe_global_in::<crate::terminal::Carried>(window, |pane, _, cx| {
                pane.report_unmounted_uploads(false, cx);
            }),
        ];
        // The pane follows the connection, not the store: what it mounts depends on the UI session and the selection,
        // and on the store only for the open session's recovery card and reason, whether shell tabs are listed beside
        // it, whether its row's host is reached (a stale row shows the unavailable card), whether the session is
        // retired (the retired card, and never a terminal) and whether the fleet is empty (Start a session as home),
        // and for removals and agent changes affecting hidden views. The card's follower reports those changes.
        // Using `session::observe_current` here would add a sync on every pushed change, and its callback gets no
        // window, which every focus move of `sync` needs.
        if let Some(connection) = session::connection(cx) {
            observing.push(cx.observe_in(&connection, window, |pane, _, window, cx| {
                pane.sync(window, cx)
            }));
        }
        let pane = cx.weak_entity();
        let follow = cx.new(|cx| card::Follow::new(pane, cx));
        observing.push(cx.observe_in(&follow, window, |pane, _, window, cx| {
            pane.sync(window, cx);
            // A card can stay open while the reason for the missing terminal changes.
            cx.notify();
        }));
        let trust_band = cx.new(trust_band::TrustBand::new);
        observing.push(cx.observe(&trust_band, |_, _, cx| cx.notify()));
        let hook_band = cx.new(hook_band::HookBand::new);
        observing.push(cx.observe(&hook_band, |_, _, cx| cx.notify()));
        // After the window's first frame exists rather than during its construction, as the focus coordinator's own
        // first recovery is: the terminal becomes home, and home takes focus.
        cx.defer_in(window, Self::sync);
        SessionPane {
            mounted: PerSession::default(),
            parked: PerSession::default(),
            handled: cx.try_global::<Chosen>().map_or(0, |chosen| chosen.serial),
            spinner: None,
            header: header::Header::default(),
            input_warning: Default::default(),
            pulse: None,
            clock: None,
            _card: follow,
            welcome: WelcomeContent::new(PANE_PREFIX, cx),
            trust_band,
            hook_band,
            _observing: observing,
            interactions: Interactions::default(),
            trailing: HashMap::new(),
        }
    }

    /// Bring the pane up to date: terminals for the selected session under the current UI session (none when nothing is
    /// selected, while the window is inert, while the session's recovery card applies with no shell tab listed, when it
    /// opened on a host the helm cannot reach, or ever for a retired session), with the recovery card in the main
    /// tab's place exactly while it applies, inert exactly while the unavailable card shows over them, the shown
    /// terminal or the card made home every time (Welcome's Start a session over an empty fleet), and the user's latest
    /// choice acted on.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session =
            session::connection(cx).and_then(|connection| connection.read(cx).session().cloned());
        let wanted = session.as_ref().and_then(|_| local_state::selected(cx));
        let card = wanted.as_deref().is_some_and(|key| card::shows(key, cx));
        let reachable = wanted.as_deref().is_none_or(|key| card::reachable(key, cx));
        let unavailable = wanted
            .as_deref()
            .is_some_and(|key| unavailable::shows(key, cx));
        // A retired session never gets terminals, stale or not; its card shows only while its host is reachable.
        let retired = wanted.as_deref().is_some_and(|key| retired::is(key, cx));
        let retired_card = wanted.as_deref().is_some_and(|key| retired::shows(key, cx));
        // The recovery card leaves the session's shell tabs usable beside it. With none listed there is nothing to
        // mount (R-S4T8H).
        let nothing_to_mount = card
            && !wanted
                .as_deref()
                .is_some_and(|key| card::lists_tabs(key, cx));
        self.prune_parked(cx);
        let mounted = self.mounted.current(cx);
        if mounted.as_ref().map(|mounted| &mounted.key) != wanted.as_ref() {
            crate::voice::controller::interrupt(Stopped::Switched, cx);
            // The old card's question must stop refusing actions on the session the user just left.
            card::drop_question(cx);
            if let Some(previous) = mounted.take() {
                // This covers a change of selection. A reset drops the old mount
                // in PerSession::current, so each surface hands off failures as it retires.
                if let Some(set) = &previous.set {
                    set.update(cx, |set, cx| set.leave_session(cx));
                }
                Self::park(&mut self.parked, previous, cx);
            }
            // Opening while unavailable mounts nothing, even on a hit. Leave the attachment parked until the
            // host answers (R-WHJ9X). A recovery card has already ended both reasons to keep it.
            let mounts = !unavailable && !retired && !nothing_to_mount;
            let parked = wanted
                .as_deref()
                .filter(|_| mounts)
                .and_then(|key| self.parked.current(cx).owners.remove(key));
            *mounted = session
                .zip(wanted)
                .and_then(|(session, key)| Mounted::new(&session, key, parked, mounts, card, cx));
            cx.notify();
        } else if let (Some(mounted), Some(session)) = (mounted.as_mut(), session.as_ref()) {
            // The open session went into its card with no shell tab listed: its terminals go, streams and all. The set
            // stays when its last shell tab went beside the card, or only just before it or with it: it alone knows
            // that a Cmd+W may have been meant for that tab (R-M0DN7, R-X3S14). A retired session's row arriving after
            // its terminals were made drops them too, and nothing ever mounts new ones for it.
            let drops = mounted.set.as_ref().is_some_and(|set| {
                let set = set.read(cx);
                let remembers_a_tab = set.holds_card() || set.just_lost_shown_tab(cx);
                retired || (nothing_to_mount && !remembers_a_tab)
            });
            // It came out of its card (new terminals or the attachment the pane parked for it), or its row
            // began to list shell tabs beside the card. Either way on a host the helm reaches: a card whose host drops
            // away mounts nothing, since the terminal is gone there too.
            let mounts = mounted.set.is_none() && !retired && reachable && !nothing_to_mount;
            if drops || mounts {
                crate::voice::controller::interrupt(
                    if drops {
                        Stopped::AgentEnded
                    } else {
                        Stopped::Disconnected
                    },
                    cx,
                );
                mounted.set = if drops {
                    if let Some(set) = &mounted.set {
                        set.update(cx, |set, cx| set.agent_ended(cx));
                    }
                    None
                } else {
                    match self.parked.current(cx).owners.remove(&mounted.key) {
                        Some(parked) => {
                            // A missing row between the unavailable and reachable rows may have cleared stale.
                            mounted.stale = true;
                            Some(parked.bring_back(session, &mounted.key, &mounted.card_focus, cx))
                        }
                        None => terminals(session, &mounted.key, &mounted.card_focus, card, cx),
                    }
                };
                mounted._home = None;
                cx.notify();
            } else if let Some(set) = &mounted.set
                && (card || reachable)
            {
                // Into or out of the card with the set staying. While the host is away the main tab keeps what it had:
                // a card's session has nothing there to attach to until the host answers and says otherwise.
                let holds_card = set.read(cx).holds_card();
                // The main surface goes, so a dictation aimed at it stops, and what was said is kept (R-2P4J5). So does
                // the wait for why one was cut off: the surface that would have ended that wait never comes back, also
                // when the user has moved to a shell tab since. A shell tab takes no dictation, so this ends none there.
                if card != holds_card {
                    crate::voice::controller::interrupt(
                        if card {
                            Stopped::AgentEnded
                        } else {
                            Stopped::Disconnected
                        },
                        cx,
                    );
                }
                set.update(cx, |set, cx| set.set_card(card, cx));
            }
        }
        // The card's question goes whenever the card is not shown, however it went: the session recovered, its host
        // dropped away or a shell tab is shown (nothing would draw the question while it went on refusing the session's
        // actions), or another session is open. A card that comes back starts with no question, as the old card's did
        // (its `use_clear_when_hidden`).
        if !mounted
            .as_ref()
            .is_some_and(|mounted| mounted.draws_card(cx))
        {
            card::drop_question(cx);
        }
        // Home follows the shown terminal: a tab the user chooses (the set has already focused it) or the fallback
        // when the chosen tab goes. The fallback takes focus if the closed tab held it, while the set is still the one
        // mounted under the current UI session: a set a reset left behind must not pull home back to its retired
        // terminals.
        if let Some(mounted) = mounted.as_mut()
            && mounted._home.is_none()
            && let Some(set) = &mounted.set
        {
            mounted._home = Some(cx.observe_in(set, window, |pane, set, window, cx| {
                // Through the session's whole rule, not the set's alone: the set also notifies when it goes inert under
                // the unavailable card, which must stay home then.
                let Some(mounted) = pane
                    .mounted
                    .current(cx)
                    .as_ref()
                    .filter(|mounted| mounted.set.as_ref() == Some(&set))
                else {
                    return;
                };
                // A late row can give the selected set a direct surface without changing the selection.
                if local_state::selected(cx).as_ref() == Some(&mounted.key) {
                    pane.parked.current(cx).visit(mounted, cx);
                }
                let home = mounted.home_now(cx);
                focus::set_home(home.as_ref(), window, cx);
                // The user moved between the recovery card and a shell tab beside it. The card's question goes with
                // the card, and what waited for a surface to report it on is reported in the card's place.
                if !mounted.draws_card(cx) {
                    card::drop_question(cx);
                }
                pane.report_unmounted_uploads(true, cx);
            }));
        }
        // The unavailable card over the terminals: the set inert exactly while it shows. Inert terminals hold no focus,
        // so focus one of them held goes home through the focus coordinator once a frame no longer tracks it, and home
        // is the card (below), so it settles there. Focus anywhere else stays where it is.
        if let Some(mounted) = mounted.as_ref()
            && let Some(set) = &mounted.set
        {
            if unavailable {
                crate::voice::controller::interrupt(Stopped::Disconnected, cx);
            }
            set.update(cx, |set, cx| set.set_inert(unavailable, cx));
        }
        // The host answering again ends every reconnect wait (the module docs, "The unavailable card"), and so does a
        // parked set's return, which starts out as stale. An attempt already dialing is not cut short, as in the old
        // app: the helm refuses it, and the stream waits its next rung. A stream that is attached, or that waits for the
        // user, ignores this.
        if let Some(mounted) = mounted.as_mut() {
            self.parked.current(cx).visit(mounted, cx);
            if mounted.stale
                && !unavailable
                && let Some(set) = &mounted.set
            {
                set.update(cx, |set, cx| set.reconnect_now(cx));
            }
            mounted.stale = unavailable;
        }
        // Every time, not only when the pane mounted something else: a reset drops the mounted terminals when `mounted`
        // is next reached (above) while the selection stays, so the key compares equal, and home would otherwise keep
        // naming a terminal that is gone.
        //
        // A mounted session's home always wins (its terminal, its interrupted card or its unavailable card). With
        // nothing mounted, Welcome's Start a session is home over a proven empty fleet. Otherwise focus rests on the
        // root, where keys still reach Farhelm's bindings.
        let home = match mounted.as_ref() {
            Some(mounted) => mounted.home(card || retired_card, unavailable, cx),
            // `card::empty_fleet`, beside `card::Follow`, which notifies when it changes.
            None => card::empty_fleet(cx).then(|| self.welcome.start.clone()),
        };
        focus::set_home(home.as_ref(), window, cx);
        self.act_on_choice(window, cx);
        self.report_unmounted_uploads(true, cx);
    }

    /// Keep only the recent conversation unless submitted work or a note about prompts protects the whole set.
    /// A note on a run that takes no prompts does not park the set on departure. No send can clear it, so it
    /// would park on every switch for as long as the session lists (`DirectAgentView::parks_on_switch`).
    ///
    /// End any link press or selection drag on the transcript or shown shell tab. A surface kept across the
    /// switch would otherwise act on a release that belongs to something else (R-DVRZ1).
    ///
    /// A parked set is made live (not inert) even if the unavailable card had it inert: nothing draws it, and an inert
    /// surface sends nothing, so it would otherwise hold its queue until the user came back. Its stream still sends
    /// only on a live attachment. Once no submitted work or prompt note remains, [`Parking::settled`] releases
    /// the set and keeps the direct view and its stream if the session is still recent. A note keeps the set parked
    /// until the user comes back to read it, whatever the run. On a run that takes prompts, the note then lasts
    /// until the user's next send.
    ///
    /// A parked set also forgets which terminal the user was last shown, so that the close shortcut waits for the
    /// returning frame, and says in window notices why closing one of its tabs failed ([`TerminalSet::park`]).
    ///
    /// A session that is already over ([`parking_over`]) is never retained: the sync that parks has already pruned, and
    /// the follower may have made its last check before the selection moved.
    fn park(parked: &mut PerSession<Parking>, previous: Mounted, cx: &mut Context<Self>) {
        let Mounted { key, set, .. } = previous;
        let Some(set) = set else {
            return;
        };
        // Even a set we're dropping can outlive the switch in the last frame. An upload finishing
        // then must leave its path in the strip, never type it into the old terminal (R-FSQB0).
        set.update(cx, |set, cx| {
            set.hide_shown_terminal(cx);
            set.park(cx);
        });
        let Some(view) = set.read(cx).main().direct_agent().cloned() else {
            return;
        };
        view.update(cx, |view, cx| view.tab_hidden(cx));
        if parking_over(&key, cx) {
            return;
        }
        view.update(cx, |view, cx| view.left_for_another_session(cx));
        set.update(cx, |set, cx| set.set_inert(false, cx));
        let parking = parked.current(cx);
        if !view.read(cx).parks_on_switch() {
            if parking.recent.contains(&key)
                && let Some(direct) = set.read(cx).retain_direct()
            {
                parking.owners.insert(key, Parked::Recent(direct));
            }
            return;
        }
        let owner = Self::protect(&key, set, &view, cx);
        parking.owners.insert(key, owner);
    }

    /// A replacement keeps the protected set and shell viewers but changes which conversation
    /// can settle the outstanding work. A late notification from the previous view cannot release it.
    fn protect(
        key: &str,
        set: Entity<TerminalSet>,
        view: &Entity<crate::direct_agent::DirectAgentView>,
        cx: &mut Context<Self>,
    ) -> Parked {
        let watched = set.entity_id();
        let watched_key = key.to_owned();
        let settled = cx.observe(view, move |pane, view, cx| {
            if pane
                .parked
                .read(cx)
                .and_then(|parking| parking.owners.get(&watched_key))
                .and_then(|owner| owner.view(cx))
                .as_ref()
                != Some(&view)
            {
                return;
            }
            let view = view.read(cx);
            if view.holds_submitted_work() || view.names_unsent_work() {
                return;
            }
            pane.parked.current(cx).settled(&watched_key, watched, cx);
        });
        Parked::Protected {
            set,
            _settled: settled,
        }
    }

    /// A change from one chat to another keeps the visit, and any protected shell viewers.
    /// A change away from chat ends both reasons to keep the attachment.
    ///
    /// Forget the visit and attachment together ([`parking_over`]). Prompts a set still held for the run that
    /// ended go with it, as they do when the open session goes into its card. Uploads have their own
    /// lifetime (R-DYVZK). A listed shell tab's upload can outlive both the set and its main surface.
    ///
    /// Input warnings follow the same removal evidence even when there's no parked set. They survive
    /// anything short of removal or a reset, including a switch to a recovery card.
    ///
    /// Reaching the map at all is what drops every parked set after a reset or while the window is inert
    /// ([`PerSession::current`] starts over then), so it comes before anything that could return early.
    fn prune_parked(&mut self, cx: &mut Context<Self>) {
        input_warning::prune(cx);
        let parked = self.parked.current(cx);
        parked.owners.retain(|key, owner| {
            let changed = owner.replaced(key, cx);
            if !parking_over(key, cx) {
                if changed {
                    match owner {
                        Parked::Recent(direct) => {
                            if let Some(session) = session::connection(cx)
                                .and_then(|connection| connection.read(cx).session().cloned())
                            {
                                direct.replace(key, &session, cx);
                            }
                        }
                        Parked::Protected { set, .. } => {
                            set.update(cx, |set, cx| set.follow_agent(cx));
                            let view = set.read(cx).main().direct_agent().cloned();
                            if let Some(view) = view {
                                *owner = Self::protect(key, set.clone(), &view, cx);
                            }
                        }
                    }
                }
                return true;
            }
            if changed && let Some(view) = owner.view(cx) {
                view.update(cx, |view, cx| view.retire_replaced(cx));
            }
            // Recovery can retire the direct surface while leaving the shells usable.
            if let Parked::Protected { set, .. } = owner {
                set.update(cx, |set, cx| set.remember_shell_places(cx));
            }
            false
        });
        parked.recent.retain(|key| !parking_over(key, cx));
    }

    /// Ask the store follower for a sync even when only a hidden session or the mounted visit's eligibility changed.
    pub(crate) fn parks_in_vain(&self, cx: &App) -> bool {
        let parked = self.parked.read(cx);
        input_warning::needs_pruning(cx)
            || parked.is_some_and(|parked| {
                parked
                    .owners
                    .iter()
                    .any(|(key, owner)| owner.replaced(key, cx))
                    || parked
                        .owners
                        .keys()
                        .chain(&parked.recent)
                        .any(|key| parking_over(key, cx))
            })
    }

    /// Interruptions in other sessions already get window notices. The open session needs one when the connected
    /// pane settles without a terminal or shows the recovery card. A shown shell tab takes the interruptions itself
    /// (`TerminalSet::take_carried`). Only sync may interpret an absent mount as a failed attempt because a render can
    /// initialize the state before sync tries to mount anything.
    fn report_unmounted_uploads(&self, synced: bool, cx: &mut App) {
        if let Some(key) = local_state::selected(cx)
            && self.mounted.read(cx).is_some_and(|mount| {
                mount.as_ref().map_or(synced, |mount| {
                    mount.key == key
                        && mount
                            .set
                            .as_ref()
                            .is_none_or(|set| set.read(cx).shows_card())
                })
            })
        {
            crate::terminal::post_window_uploads(Some(&key), cx);
        }
    }

    /// Whether an input method is composing in the focused terminal, opening tab, prompt editor
    /// or form field. Session shortcuts can reach the main view before the surface sees their
    /// keys, so they ask the surface directly (R-VDCN9). Ignore marked text left in an editor
    /// that lost focus or that an inert or closed surface no longer draws. No key can be part
    /// of it, and counting it would hold the shortcuts back for as long as the surface lived
    /// (`DirectAgentView::composer_state`, `TextInputState::is_composing`).
    ///
    /// An associated function on the pane's entity rather than a method: reading a text field's marked text takes the
    /// window and the app mutably (`TextInputState::is_composing`), which a borrow of the pane would hold.
    pub(crate) fn surface_is_composing(
        pane: &Entity<SessionPane>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let Some(set) = pane
            .read(cx)
            .mounted
            .read(cx)
            .and_then(Option::as_ref)
            .and_then(|mounted| mounted.set.clone())
        else {
            return false;
        };
        let set = set.read(cx);
        if set.opening_is_composing(window) {
            return true;
        }
        if let Some(terminal) = set.shown() {
            return terminal.read(cx).is_composing(window);
        }
        // The prompt editor, and the text box of a form the agent waits on, which can be drawn in its place.
        let editors = set
            .shows_main()
            .then(|| set.main().direct_agent())
            .flatten()
            .map(|view| {
                let view = view.read(cx);
                [view.composer_state(), view.question_input_state()]
            });
        editors
            .into_iter()
            .flatten()
            .flatten()
            .any(|editor| editor.is_composing(window, cx))
    }

    /// Forward a tab shortcut only to the terminal set mounted under the current UI session. A card that stands alone
    /// has no set, and the unavailable card over a set makes that set inert. Beside shell tabs the recovery card is one
    /// more stop.
    pub(crate) fn step_terminal_tab(
        &mut self,
        direction: TabStep,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(set) = self
            .mounted
            .read(cx)
            .and_then(Option::as_ref)
            .and_then(|mounted| mounted.set.as_ref())
        {
            set.update(cx, |set, cx| set.step(direction, mark, window, cx));
        }
    }

    /// Voice input requires the mounted session to match the selection even during a handoff.
    pub(crate) fn voice_set(&self, cx: &App) -> Option<(String, Entity<TerminalSet>)> {
        let mounted = self.mounted.read(cx)?.as_ref()?;
        if local_state::selected(cx).as_ref() != Some(&mounted.key) {
            return None;
        }
        Some((mounted.key.clone(), mounted.set.clone()?))
    }

    /// Remember the focused handle for one trip to Sessions. Only the current question can
    /// recognize it as an answer field on return.
    pub(crate) fn remember_sessions_origin(&mut self, window: &Window, cx: &App) {
        if let Some(mounted) = self.mounted.current(cx) {
            mounted.sessions_origin = window.focused(cx).map(|handle| handle.downgrade());
        }
    }

    /// A question the user took up overrides the normal home landing, which can be Submit on review.
    /// A missing or stale field still calls for the neutral question frame. With no such question,
    /// return `None` so the caller goes home as usual.
    /// Only ask the view that owns the drawn home. A mounted chat can sit behind a card or shell tab.
    pub(crate) fn question_focus_after_sessions(
        &mut self,
        home: &FocusHandle,
        cx: &App,
    ) -> Option<FocusHandle> {
        let mounted = self.mounted.current(cx).as_mut()?;
        let previous = mounted
            .sessions_origin
            .take()
            .and_then(|handle| handle.upgrade());
        let view = mounted
            .set
            .as_ref()?
            .read(cx)
            .main()
            .direct_agent()?
            .read(cx);
        if view.focus_handle() != home {
            return None;
        }
        view.sessions_return_target(previous.as_ref(), cx)
    }

    /// The mounted set for tab shortcuts, including when a card has made it inert.
    fn mounted_set(&self, cx: &App) -> Option<Entity<TerminalSet>> {
        self.mounted
            .read(cx)
            .and_then(Option::as_ref)
            .and_then(|mounted| mounted.set.clone())
    }

    /// New terminal tab's shortcut: open a shell tab in the open session as its New terminal button would
    /// ([`TerminalSet::open_from_shortcut`]). Nothing with no session open or no terminal mounted.
    pub(crate) fn new_terminal_tab(pane: &Entity<SessionPane>, window: &mut Window, cx: &mut App) {
        if let Some(set) = pane.read(cx).mounted_set(cx) {
            TerminalSet::open_from_shortcut(&set, window, cx);
        }
    }

    /// Close terminal tab's shortcut: close the open session's shown shell tab as its × would
    /// ([`TerminalSet::close_shown`]). Returns whether the press was aimed at a shell tab, closed or refused, which is
    /// whether the Mac's Cmd+W must not fall back to deleting the session: `false` only on the main terminal as the
    /// user saw it or the recovery card in its place, on the main terminal before the strip is drawn (again, for a set
    /// that was parked), over an inert strip, or with no session open or no terminal mounted. A press refused because
    /// the shown tab changed on its own and that change is not on screen yet returns `true` (R-M0DN7).
    pub(crate) fn close_shown_terminal_tab(
        pane: &Entity<SessionPane>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let set = pane.read(cx).mounted_set(cx);
        set.is_some_and(|set| TerminalSet::close_shown(&set, window, cx))
    }

    /// The Mac's Cmd+W: close the shown shell tab as Close terminal tab's shortcut does, and otherwise run the header's
    /// Delete. The Delete asks even with **Skip session confirmations** on when nothing else was pressed since a shown
    /// shell tab went and left the main terminal, or the recovery card, in its place, since the press was most likely
    /// meant for that tab ([`TerminalSet::cmd_w_follows_a_tab`], R-X3S14). Decided here, on the shortcut's own path, so
    /// that a click on the header's Delete keeps following the preference: the user aimed that click at Delete.
    pub(crate) fn close_tab_or_delete(
        pane: &Entity<SessionPane>,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Asked before the press is handled, and for every press: one that does nothing must not use up the question.
        let follows_a_tab = pane
            .read(cx)
            .mounted_set(cx)
            .is_some_and(|set| set.update(cx, |set, cx| set.cmd_w_follows_a_tab(cx)));
        if SessionPane::close_shown_terminal_tab(pane, window, cx) {
            return;
        }
        let mark = Mark::take(cx);
        pane.update(cx, |pane, cx| {
            if follows_a_tab {
                pane.delete_always_asking(&mark, window, cx);
            } else {
                pane.header_action(header::Action::Delete, &mark, window, cx);
            }
        });
    }

    /// The open session's terminals under the current UI session, for tests.
    #[cfg(test)]
    pub(crate) fn terminal_set(&mut self, cx: &App) -> Option<Entity<TerminalSet>> {
        self.mounted
            .current(cx)
            .as_ref()
            .and_then(|mounted| mounted.set.clone())
    }

    /// The full key of the session the pane shows, including one showing only a card. Welcome can have a
    /// focus home too, but it has no session to reveal in the list.
    pub(crate) fn open_key(&self, cx: &App) -> Option<String> {
        self.mounted
            .read(cx)?
            .as_ref()
            .map(|mounted| mounted.key.clone())
    }

    /// The user pressed a key, or pressed or scrolled the pointer, inside the pane: if the window is active and the
    /// open session reads as waiting, send the interaction signal for it, now or at the end of the throttle's gap (the
    /// module docs, "Interaction is attention").
    pub(crate) fn interacted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !ticker::is_active(window, cx) {
            return;
        }
        let Some(key) = self.open_key(cx) else {
            return;
        };
        if reads_waiting(&key, cx) {
            let now = cx.background_executor().now();
            self.signal(key, now, cx);
        }
    }

    /// Send the interaction signal for `key`, for an interaction at `acted` that the caller has already checked, or
    /// leave one trailing signal to send at the end of the gap. The trailing signal checks only that `key` still reads
    /// as waiting: the interaction it stands for happened in an active window with `key` open, whatever has changed
    /// since. It carries that interaction's age, so the helm counts the user aware from then, not from the send, and
    /// an alert that began in between stays.
    fn signal(&mut self, key: String, acted: Instant, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some(wait) = self.interactions.admit(&key, now) else {
            self.trailing.remove(&key);
            self.interactions.held_back.remove(&key);
            let age = Some(now.saturating_duration_since(acted)).filter(|age| !age.is_zero());
            session_list::selection::send_interaction(&key, age, cx);
            return;
        };
        self.interactions.held_back.insert(key.clone(), acted);
        if self.trailing.contains_key(&key) {
            return;
        }
        // On the ticker's deadline, the GUI's one source of timers.
        let (pane, pending) = (cx.weak_entity(), key.clone());
        let deadline = ticker::after(wait, cx, move |cx| {
            let _ = pane.update(cx, |pane, cx| {
                pane.trailing.remove(&pending);
                let acted = pane.interactions.held_back.remove(&pending);
                if let Some(acted) = acted
                    && reads_waiting(&pending, cx)
                {
                    pane.signal(pending, acted, cx);
                }
            });
        });
        self.trailing.insert(key, deadline);
    }

    /// The pane's pointer listeners for the interaction signal, as an element that draws nothing over the whole pane.
    /// Its hitbox, inserted after everything the pane draws, says whether a press or scroll is over the pane and not
    /// under something that blocks the pointer (a dialog's backdrop); the listeners themselves see every event in the
    /// window, in the capture phase, and leave it alone.
    fn interaction_watch(cx: &Context<Self>) -> impl IntoElement {
        let pane = cx.weak_entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                let pressed = (pane.clone(), hitbox.clone());
                window.on_mouse_event(move |_: &MouseDownEvent, phase, window, cx| {
                    let (pane, hitbox) = &pressed;
                    if phase == DispatchPhase::Capture && hitbox.is_hovered(window) {
                        let _ = pane.update(cx, |pane, cx| pane.interacted(window, cx));
                    }
                });
                let scrolled = (pane.clone(), hitbox);
                window.on_mouse_event(move |_: &ScrollEvent, phase, window, cx| {
                    let (pane, hitbox) = &scrolled;
                    if phase == DispatchPhase::Capture && hitbox.should_handle_scroll(window) {
                        let _ = pane.update(cx, |pane, cx| pane.interacted(window, cx));
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Focus the terminal of the session the user last chose, once per choice, if it is the one mounted. A choice of
    /// another session (one the selection did not take) is dropped.
    fn act_on_choice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chosen) = cx.try_global::<Chosen>() else {
            return;
        };
        if chosen.serial == self.handled {
            return;
        }
        self.handled = chosen.serial;
        let Some((key, mark)) = chosen.latest.clone() else {
            return;
        };
        let home = self
            .mounted
            .current(cx)
            .as_ref()
            .filter(|mounted| mounted.key == key)
            .and_then(|mounted| mounted.home_now(cx));
        if let Some(handle) = home {
            focus::choose_terminal(&handle, &mark, window, cx);
        }
    }
}

impl Render for SessionPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Counted in test builds, so a test can tell what redraws the pane (the details bar's clock, say).
        crate::render_count::record("session-pane", cx);
        let shown = self.mounted.current(cx).as_ref().map(|mounted| {
            (
                mounted.key.clone(),
                mounted.set.clone(),
                mounted.copies.clone(),
                mounted.card_focus.clone(),
                mounted.scroll.clone(),
            )
        });
        let Some((key, terminals, copies, card_focus, scroll)) = shown else {
            self.header.clear_action();
            self.input_warning.clear();
            self.spinner = None;
            self.pulse = None;
            self.clock = None;
            self.trust_band
                .update(cx, |band, cx| band.tick_while(false, cx));
            return empty(&self.welcome, cx);
        };
        // Read from the store, not from whether terminals are mounted, so a frame drawn before `sync` has caught up
        // with a push already shows what the session is now.
        let stored = session::current_store(cx).and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<SessionRow>(&key)
                .cloned()
        });
        // The unavailable card's notice, worded from the store's row and registry now (`unavailable::Notice`).
        let notice = stored
            .as_ref()
            .filter(|row| unavailable::shows_row(row))
            .and_then(|row| {
                let store = session::current_store(cx)?;
                Some(unavailable::Notice::of(
                    row,
                    store.read(cx).collections(),
                    local_time::zone(cx),
                ))
            });
        // The stale band, from the store's row too, with the viewer's clock.
        let now = age::seconds(ticker::wall_now(cx));
        let zone = local_time::zone(cx);
        let band = stored.as_ref().and_then(|row| {
            unavailable::Band::of(row, now, zone, session_list::seen::pending(row, cx))
        });
        let deleting = delete::in_flight(&key, cx);
        let spins = (deleting.is_some()
            || outcome::spins(&key, cx)
            || notice.as_ref().is_some_and(unavailable::Notice::spins))
            && ticker::is_active(window, cx);
        if spins != self.spinner.is_some() {
            self.spinner = spins.then(|| Spinner::start(window, cx));
        }
        let step = self.spinner.as_ref().map_or(0, |spinner| spinner.step(cx));
        let header = self.header_row(&key, step, window, cx);
        // The store's row whenever it has one (remembered while it shows the card); the card's last row only while it
        // has none (see `Mounted::card_row`).
        let held = self
            .mounted
            .current(cx)
            .as_mut()
            .and_then(|mounted| match &stored {
                Some(row) => {
                    mounted.card_row =
                        card::shows_row(&key, row, cx).then(|| (key.clone(), row.clone()));
                    None
                }
                None => {
                    let (held, row) = mounted.card_row.clone()?;
                    debug_assert_eq!(
                        held, key,
                        "a held card row is drawn only for its own session"
                    );
                    (held == key).then_some(row)
                }
            });
        let row = stored.or(held);
        // Whether the recovery card applies, and whether it is what this frame draws: beside shell tabs it is only in
        // the main tab's place (R-S4T8H).
        let shows_card = row
            .as_ref()
            .is_some_and(|row| card::shows_row(&key, row, cx));
        let main_shown = terminals
            .as_ref()
            .is_none_or(|set| set.read(cx).shows_main());
        let draws_card = shows_card && main_shown;
        // Read once for the header's lines and the card, which are one place for the YOLO question between them.
        let row_listed = session_list::draws_row(&key, window, cx);
        let lines = self.header_lines(&key, step, draws_card, row_listed, window, cx);
        let bar = self.details_bar(
            &key,
            &copies,
            band.as_ref().is_some_and(|band| band.age.is_some()),
            now,
            window,
            cx,
        );
        let band = band.map(|band| band.draw(theme::palette(cx)));
        // Whether the unavailable card has no terminal under it, read before the terminals are drawn. One that comes
        // over the recovery card has none either: the card is not drawn then, and nothing else stands in its place.
        let alone = terminals
            .as_ref()
            .is_none_or(|set| set.read(cx).shows_card());
        // The trust hint band, only while the agent terminal is the one drawn and live: no tab chosen, and no card
        // over the terminals or in their place (`trust_band.rs`). A retired session or an interrupted one has none.
        let agent_shown = notice.is_none()
            && !shows_card
            && !row.as_ref().is_some_and(retired::shows_row)
            && terminals
                .as_ref()
                .is_some_and(|set| set.read(cx).shows_main());
        let trust = row
            .as_ref()
            .and_then(|row| trust_band::draw(&self.trust_band, &key, row, agent_shown, cx));
        let hooks = row
            .as_ref()
            .filter(|_| agent_shown)
            .and_then(|row| hook_band::draw(&self.hook_band, &key, row, cx));
        // The band reads trust on the ticker's clock exactly while it shows.
        let trust_shown = trust.is_some();
        self.trust_band
            .update(cx, |band, cx| band.tick_while(trust_shown, cx));
        let area: Option<AnyElement> = match row.as_ref() {
            Some(row) if draws_card => {
                let recovery = outcome::recovery(&key, "session-card", window, cx);
                let yolo = replace_yolo::shown(&key, Surface::Card, row_listed, cx);
                // The question just moved into the card with one of its answers focused: the card, as last drawn, does
                // not hold that answer yet. Moving is no focus move, so nothing else would scroll to it. Deferred,
                // because where the answer is drawn is known only once this frame is.
                if let Some(focused) = window.focused(cx)
                    && yolo.as_ref().is_some_and(|yolo| yolo.owns(&focused, cx))
                    && !card_focus.contains(&focused, window)
                {
                    window.defer(cx, move |window, cx| {
                        focus::reveal_control(&focused, window, cx);
                    });
                }
                let card = card::draw(
                    card::Drawn {
                        key: &key,
                        row,
                        action: self.header.action(),
                        focus: &card_focus,
                        question: card::question(&key, cx),
                        yolo,
                        launcher_wait: session_list::menu::launcher_wait(cx),
                        recovery,
                        scroll: &scroll,
                        step,
                    },
                    cx.weak_entity(),
                    window,
                    cx,
                );
                Some(match &terminals {
                    Some(set) => TerminalSet::beside_card(set, card, cx),
                    None => card,
                })
            }
            // A retired session keeps its own card even if its terminal is missing.
            Some(row) if retired::shows_row(row) => Some(retired::draw(&card_focus, window, cx)),
            _ => terminals.map(IntoElement::into_any_element),
        };
        // Restart and Suspend hold the reconnect card alone. Only an outage or a pending
        // Delete takes the input warning out of the pane and keyboard order.
        let warning = input_warning::draw(
            &mut self.input_warning,
            &key,
            notice.is_some() || deleting.is_some(),
            window,
            cx,
        );
        // Over the inert terminals, or alone where a session opened unreachable has none.
        let over = notice.map(|notice| {
            unavailable::draw(
                unavailable::Drawn {
                    key: &key,
                    notice,
                    focus: &card_focus,
                    scroll: &scroll,
                    step,
                    alone,
                },
                window,
                cx,
            )
        });
        // The top row, then the lines a long Restart or Replace, a refusal and a YOLO question add, then the trust hint
        // band, hook, stale and input notices, then the terminal (or the recovery card in its place, or the unavailable
        // card over it), which takes the rest of the height (R-HD5JQ: "the terminal loses no height in the
        // steady state"; the lines and the bands show only while there is something to say), then the details bar.
        // The bar comes last in drawing order as well as on screen, so its controls follow the top row and the terminal
        // in Tab's order (R-HD5JQ: "Keyboard order is top row, terminal, then bottom bar").
        //
        // The pane's interaction listeners (the module docs, "Interaction is attention"): keys in the capture phase on
        // the root, so only a key whose focus is inside the pane counts, and the pointer's watch drawn last, so its
        // hitbox is in front of everything the pane draws.
        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .key_context(crate::actions::SESSION_PANE_CONTEXT)
            .capture_key_down(cx.listener(|pane, _: &KeyDownEvent, window, cx| {
                pane.interacted(window, cx);
            }))
            .child(header)
            .children(lines)
            .children(
                row.as_ref()
                    // During an outage the card includes the first message alongside the other local copies.
                    .filter(|row| {
                        main_shown && !retired::shows_row(row) && !unavailable::shows_row(row)
                    })
                    .and_then(|row| first_message(&key, row, cx)),
            )
            .children(trust)
            .children(hooks)
            .children(band)
            .children(warning)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .children(area)
                    .children(over)
                    .children(deleting.map(|label| delete_scrim(label, step, cx)))
                    // The approval region starts its cards below this box's top, clear of the tabs and the lines
                    // above the terminal, as the old cards started below `.terminal-panes`.
                    .child(crate::approvals::region::track_terminal_area(window, cx)),
            )
            .children(bar)
            .child(Self::interaction_watch(cx))
            .into_any_element()
    }
}

/// A failed launch can have a terminal, a closed chat, or just a recovery card. While the host is
/// reachable, keep Copy above all three. Offline, the unavailable card owns the same action.
/// The status tells us when to offer help, never whether the agent read its arguments. Even Error can
/// describe a process that ran. Only a host prompt record can settle the message itself.
/// Earlier agents have no current status, so leave their outstanding copies available.
fn first_message(key: &str, row: &SessionRow, cx: &App) -> Option<AnyElement> {
    let slot = crate::drafts::last_queue(key, cx)?;
    let queue = slot.borrow();
    let current = queue
        .initial()
        .filter(|_| crate::drafts::offers_first_message(row));
    let palette = theme::palette(cx);
    let active = current.map(|(text, not_sent)| launch_copy(text, not_sent, None, palette));
    if queue.earlier.is_empty() {
        return active;
    }
    // A succession of replacements can leave several copies. Keep the
    // editor reachable even when none of them could be accounted for.
    Some(
        div()
            .id("launch-copies")
            .flex_none()
            .max_h(px(180.))
            .overflow_y_scroll()
            .children(active)
            .children(queue.earlier.iter().enumerate().map(|(index, copy)| {
                div().id(("earlier-launch", index)).child(launch_copy(
                    &copy.text,
                    copy.not_sent,
                    Some(index),
                    palette,
                ))
            }))
            .into_any_element(),
    )
}

/// The new agent's status can't establish delivery to a previous one.
/// Each button copies the text of the launch it describes.
fn launch_copy(
    text: &str,
    not_sent: bool,
    earlier: Option<usize>,
    palette: &theme::Palette,
) -> AnyElement {
    let (lead, help) = if earlier.is_some() && not_sent {
        (
            "Your first message for an earlier agent wasn't delivered. ",
            "Copy it now if you want to send it again.",
        )
    } else if earlier.is_some() {
        (
            "Your first message for an earlier agent may have been delivered. ",
            "Check before sending it again.",
        )
    } else if not_sent {
        (
            "Your first message wasn't delivered. ",
            "Copy it now if you want to send it again.",
        )
    } else {
        (
            "Your first message may have been delivered. ",
            "Check before sending it again.",
        )
    };
    let id = earlier.map_or_else(
        || "copy-first-message".to_owned(),
        |i| format!("copy-earlier-message-{i}"),
    );
    let copy = copy_first_message(id, "Copy first message", text);
    trust_band::strip("first-message", palette)
        .child(trust_band::copy(
            "first-message-status",
            lead,
            help,
            palette,
        ))
        .child(trust_band::action_row().child(copy))
        .into_any_element()
}

/// The returned launcher and the session both copy the original, even when the editor spells out
/// hidden characters. Give the same warning in both places.
pub(crate) fn copy_first_message(
    id: impl Into<gpui::SharedString>,
    label: impl Into<gpui::SharedString>,
    text: &str,
) -> crate::components::Button {
    crate::components::copy_button(
        id,
        label,
        crate::components::HoverHelp::tooltip(
            if crate::direct_agent::view::needs_disclosure(text) {
                "Copy the full first message, including hidden characters"
            } else {
                "Copy the full first message"
            },
        ),
        text.to_owned(),
    )
}

impl SessionPane {
    /// The details bar for the open session filed under `key`, read from the store by key whether or not the list
    /// shows it, or `None` when the store holds no row for it (see [`details`]'s module docs) or the window has no UI
    /// session, with the viewer's clock at `now`. Its copy fields confirm as `copies` records. Takes or drops the pulse
    /// and clock handles the bar needs for this frame, as the session list does for its rows; the clock also while the
    /// stale band shows an age (`band_ages`), since the band takes the age the bar leaves out then.
    fn details_bar(
        &mut self,
        key: &str,
        copies: &details::Copies,
        band_ages: bool,
        now: Option<i64>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let zone = local_time::zone(cx);
        let shown = session::current_store(cx).and_then(|store| {
            let collections = store.read(cx).collections();
            collections.get::<SessionRow>(key).map(|row| {
                details::Details::of(
                    row,
                    collections,
                    now,
                    zone,
                    session_list::seen::pending(row, cx),
                )
            })
        });
        let pulses =
            shown.as_ref().is_some_and(details::Details::pulses) && ticker::is_active(window, cx);
        if pulses != self.pulse.is_some() {
            self.pulse = pulses.then(|| ticker::pulse(window, cx));
        }
        let ages = band_ages || shown.as_ref().is_some_and(|shown| shown.age.is_some());
        if ages != self.clock.is_some() {
            self.clock = ages.then(|| ticker::clock(cx));
        }
        let pulse = self.pulse.as_ref().map_or(0, |pulse| pulse.step(cx));
        shown.map(|shown| details::bar(shown, copies, pulse, cx))
    }
}

/// The scrim repeats the row's Delete progress over the open terminal. The words and spinner sit on the floating
/// accent card ([`status_card`]). Visible to the crate for the screenshot goldens.
pub(crate) fn delete_scrim(label: &'static str, step: u8, cx: &App) -> Stateful<Div> {
    // The component layer's status card, which the terminal's reconnect card shares, as the old stylesheet's two
    // cards shared one look.
    let card = status_card(cx).child(status_heading(step, label, cx));
    // No listener, no focus tracking and no occlusion, so GPUI gives it no hitbox: the terminal below keeps every
    // press, and with it focus (see the module docs).
    div()
        .id("terminal-delete-scrim")
        .debug_selector(|| "terminal-delete-scrim".into())
        .role(Role::Status)
        .aria_label(label)
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::color(theme::palette(cx).scrim))
        .child(card)
}

/// The pane with no session open. In the macOS window a strip of the window's title band lies over its top, standing in
/// for the session's top row (the old `.main-empty-titlebar`), so the band still spans the whole window (R-N25GD:
/// "With no session open, the main pane's half of the band is empty background too").
fn empty(welcome: &WelcomeContent, cx: &mut App) -> AnyElement {
    let store = session::current_store(cx);
    let body = match empty_state(store.as_ref().map(|store| store.read(cx).collections())) {
        EmptyState::Welcome => Some(welcome.render(cx).into_any_element()),
        EmptyState::Loading => Some(
            div()
                .text_color(theme::color(theme::palette(cx).fg_2))
                .child(HostSentence::new("main-loading-sessions").text("Loading sessions…"))
                .into_any_element(),
        ),
        EmptyState::Blank => None,
    };
    div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .px(px(16.))
        .children(body)
        .children(
            title_band::strip("main-empty-titlebar", Row::EmptyPane)
                .map(|strip| div().absolute().top_0().left_0().right_0().child(strip)),
        )
        .into_any_element()
}

/// What the pane can tell the user with no session open. Welcome requires proof that the entire fleet is empty.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum EmptyState {
    /// The connection is ready, but the listing has yet to arrive.
    Loading,
    /// The helm listed the whole fleet and there are no sessions.
    Welcome,
    /// There is no proof of an empty fleet, or the window is inert.
    Blank,
}

/// Classify the pane before any session is open. An inert window has no collections and shows its connection state
/// in place of the pane.
pub(crate) fn empty_state(collections: Option<&Collections>) -> EmptyState {
    match collections {
        None => EmptyState::Blank,
        Some(collections) if collections.meta(Collection::Sessions).is_none() => {
            EmptyState::Loading
        }
        Some(collections) if session_list::empty_fleet(collections) => EmptyState::Welcome,
        Some(_) => EmptyState::Blank,
    }
}
