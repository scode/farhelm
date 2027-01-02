//! The recovery card stands in for the open session's main terminal when its program was interrupted or that terminal
//! is missing (R-S4T8H). Both cases use the same lifecycle controls, with an explanation specific to the row.
//!
//! The card explains which recovery actions the row offers (R-2DFP2, R-3XDE5).
//! Ported from the old app's `.interrupted-card` (`session_view.rs`
//! and `app.css` at the reference commit).
//! Here's the TLDR of the rules:
//!
//! - **When.** The card takes a reachable session whose row says Interrupted or whose supervisor reports no agent
//!   terminal ([`shows`]), unless a Restart has just brought it back (below). An unreachable host has its own card,
//!   and retired containerized sessions have their own rules. The top row and details bar stay, so the session's
//!   metadata remains visible.
//! - **Where.** The card takes the main tab's place and no more. Shell tabs can outlive the agent, so while any are
//!   listed ([`lists_tabs`]) the tab strip stays and a chosen shell tab shows instead of the card, which still applies:
//!   nothing attaches for the agent, and New terminal is unavailable. With none listed the card stands alone, without
//!   the strip. The module docs of `session_pane` say how the pane does this.
//! - **Restarted, until the list says so.** The helm's reply to a Restart comes before its list stops saying
//!   Interrupted: the supervisor's reply carries a provisional Unknown status, which the helm's session cache never
//!   lets overwrite a definite one, and the real status arrives with the host's next listing, after the reply. So a Restart that
//!   publishes a terminal marks its session restarted ([`restart_finished`]), and the card treats it as recovered: it goes
//!   on the reply and the pane mounts the new terminal. The card's Restart goes with it, so a second click there cannot
//!   send a second Restart into the gap; the header's Restart stays available meanwhile, as the old header's did. The
//!   mark goes once the store no longer calls for a recovery card. In particular, an exited row whose terminal is
//!   still listed as missing retains the mark until terminal presence is refreshed. An unreachable host clears it,
//!   so a later report of absence can show the recovery card again.
//! - **The text** says what happened and what the card offers ([`text`]), from the same clauses as Restart's hover help
//!   (`session_list::restart`), so the two cannot drift apart.
//! - **Restart** asks only when a resumed goal might start work on its own (R-A8JR4). It never grants permission
//!   to stop work. A missing terminal alone doesn't prove the agent stopped (R-6EKEX). Restart appears only for
//!   a resumable conversation.
//!   **Replace** shares `replace::begin` and `confirm` with the row and header. When it asks (R-CR7XB), it asks
//!   inline in the card. A legacy launch (a session from before launch kinds) or a launch naming a retired
//!   agent cannot be copied, so its card offers the launcher's
//!   Replace with in Replace's place. Once the launcher opens, the sidebar shows Sessions in place of the Hosts panel,
//!   a New handoff like the header's Replace with… (`super::header`). Restart and Replace need the supervisor. The
//!   environment can already be frozen while the row still says reachable. The card shares the header's action snapshot
//!   and uses `session_list::availability` for those waits and for Replace with, which can open the launcher even when
//!   the launch will first have to wake the host.
//! - **While it asks.** The card's open Replace question is a lifecycle confirmation like any other, so it refuses the
//!   session's other lifecycle actions (R-DEXZZ: "While a session has an open lifecycle confirmation or pending
//!   request, another lifecycle action ... on it is refused"): the header's, the row menu's and the card's own Restart.
//!   It is inline, so a press elsewhere does not close it as it closes the row's and the header's anchored questions;
//!   they have to refuse on their own. So the question is kept here, under the UI session and the session it was asked
//!   for, rather than by the pane alone, and [`asks`] is the fact `session_list::menu::refused` reads with only `&App`.
//!   The fact goes when the question closes by any path: an answer (Escape is Cancel) closes it, which [`asks`] reads
//!   from the prompt itself, and the pane drops it unanswered ([`drop_question`]) whenever the selection moves (the
//!   session deleted elsewhere included) and whenever the card is not shown: the session recovered, its host dropped
//!   away, or the user switched to a shell tab, each of which hides the card and with it the question. A card that
//!   shows again starts with no question, as the old card's did. A reset makes a new UI session, under which nothing
//!   kept earlier is read.
//! - **The lines move in.** While the card is drawn, a long Restart's or Replace's wait, the session's refusal or
//!   notice, and the YOLO question its Replace met (or one asked on the session's row while the sidebar does not draw
//!   that row) are drawn in the card and not below the top row, so nothing shows twice; the wait line is the one copy
//!   announced, as the header's is otherwise. A notice that offers Suspend (a Stop and suspend that stopped the session
//!   but suspended nothing) brings its button along (R-CCZG5), or the message would name a problem with nothing beside
//!   it to press. While a shell tab is shown instead, they are below the top row, as without a card.
//! - **Too little room.** The card fills the area and centers its contents. When they are taller than the area (a YOLO
//!   question in a small window), the area scrolls, by the wheel, by Page Up and Page Down, and to whatever takes focus.
//!   A question that moves here from the row brings its focus along without a focus move, so the pane scrolls to the
//!   focused answer itself (R-1QBY8). Being in a scroll region is also what makes Enter on an answer that is out of
//!   view bring it back rather than run it (R-G9KB0).
//! - **Focus.** The card is home while it is drawn (R-KE5VJ: "When the selected session has stopped, focus rests on its
//!   card while the main tab is shown"; the migration's orchestrator decided on 2026-11-14 that the stopped session's
//!   card is this one), and a shown shell tab is home instead. The card is a tab stop with nothing bound to Enter, so
//!   typing already under way cannot restart anything. After a reboot, Copy for each waiting message comes
//!   first, followed by the notice's Suspend when it offers one, the unsent draft's text and its Copy, then Restart and
//!   Replace. The old card was never a stop; R-KE5VJ was written after the old app. It is the
//!   component layer's focus stop (`components::focus_stop`) on a handle the pane keeps, so the pane can make it home
//!   before its first frame. It has no hover help: a tooltip over the whole card would cover the explanation it is
//!   there to show.

use std::collections::HashMap;

use farhelm_proto::SessionStatus;
use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    AnyElement, App, BorrowAppContext as _, Context, FocusHandle, Global, InteractiveElement as _,
    IntoElement, ParentElement, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled, Subscription, WeakEntity, Window, div, px, relative,
};

use super::SessionPane;
use crate::components::{self, Button, HoverHelp, Ring, Tier};
use crate::focus::{self, Mark};
use crate::host_text::HostSentence;
use crate::launcher::entry::YoloAsk;
use crate::operations::Work;
use crate::prompt::{self, Inline, ShownAction};
use crate::session::{self, ObservingCurrent, PerSession};
use crate::session_list::availability::{
    Availability, SessionAction, SessionAvailability, offers_replace_with,
};
use crate::session_list::replace_yolo::Surface;
use crate::session_list::{self, menu, outcome, replace, restart};
use crate::terminal::attachments;
use crate::theme::{self, metrics};
use crate::{launcher, local_state};
use gpui::prelude::FluentBuilder as _;

/// `.interrupted-card`'s `max-width: 42rem`. The retired card has the same look (`super::retired`).
pub(super) const MAX_WIDTH: f32 = 672.;
/// `.interrupted-card`'s `padding: 2rem`.
pub(super) const PAD: f32 = 32.;
/// `.interrupted-card`'s `gap`.
pub(super) const GAP: f32 = 12.;

// ---- When the card shows, and what it says ---------------------------------------------------------------------------

/// The two explanations the recovery card can show. The follower tracks the reason to refresh the explanation
/// even when the pane keeps the same card and focus handle.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reason {
    Interrupted,
    MissingTerminal,
}

/// A recovery card needs a reachable, operable session. Interruption carries a more specific explanation than
/// the missing-terminal fact, which can accompany any status.
fn reason(row: &SessionRow) -> Option<Reason> {
    if row.stale || session_list::retired::is(row) {
        return None;
    }
    if row.info.status == SessionStatus::Interrupted {
        Some(Reason::Interrupted)
    } else {
        row.info.terminal_missing.then_some(Reason::MissingTerminal)
    }
}

/// The row's recovery reason unless a successful Restart already supplied a new terminal.
fn shown_reason(key: &str, row: &SessionRow, cx: &App) -> Option<Reason> {
    reason(row).filter(|_| !is_restarted(key, cx))
}

/// Whether the recovery card applies to the session filed under `key`, even while the user is elsewhere.
/// The pane draws it only for the open session's main tab (the module docs, "Where").
pub(crate) fn shows_row(key: &str, row: &SessionRow, cx: &App) -> bool {
    shown_reason(key, row, cx).is_some()
}

/// [`shows_row`] for the row the current UI session's store holds under `key`. `false` while the store holds none (a
/// selection the helm has not answered for yet), which gets a terminal as before.
pub(crate) fn shows(key: &str, cx: &App) -> bool {
    row(key, cx).is_some_and(|row| shows_row(key, &row, cx))
}

/// Whether the row of the session filed under `key` lists shell tabs, which stay usable beside its recovery card
/// (R-S4T8H).
pub(super) fn lists_tabs(key: &str, cx: &App) -> bool {
    row(key, cx).is_some_and(|row| !row.info.tabs.is_empty())
}

/// Whether the store holds a row for the session filed under `key` on a host the helm reaches. The pane mounts
/// terminals that the card no longer stands in for only then. A missing row is not reachable: it is the moment between
/// the helm removing a Replace's source and its reply, while the selection stays on the source, and terminals mounted
/// then would attach to a session that is gone.
pub(crate) fn reachable(key: &str, cx: &App) -> bool {
    row(key, cx).is_some_and(|row| !row.stale)
}

/// Whether the current UI session's store shows that there are no sessions at all ([`session_list::empty_fleet`]: an
/// available, complete, unfiltered listing with no rows). That is also the proof the pane needs to make Start a
/// session home (R-R9CNH). Keep it beside [`Follow`] so the pane and its follower use the same
/// evidence.
pub(super) fn empty_fleet(cx: &App) -> bool {
    session::current_store(cx)
        .is_some_and(|store| session_list::empty_fleet(store.read(cx).collections()))
}

/// The row the current UI session's store holds under `key`.
fn row(key: &str, cx: &App) -> Option<SessionRow> {
    session::current_store(cx)?
        .read(cx)
        .collections()
        .get::<SessionRow>(key)
        .cloned()
}

// ---- Restarted sessions ----------------------------------------------------------------------------------------------

/// The sessions a Restart relaunched while the store may still give a reason to show the recovery card. The marks
/// belong to their UI session (see "Restarted, until the list says so"). A global, because the Restart's completion
/// marks it from the operation store, with no view at hand, and the follower and the pane read it. The marked keys are
/// read through [`PerSession::read`], since [`is_restarted`] answers while drawing, with only `&App`; they are written
/// through `current` inside a global update, which takes the global off the app for the closure, so `current` can
/// borrow the app to read the connection.
#[derive(Default)]
struct Restarted(PerSession<HashMap<String, Option<String>>>);

impl Global for Restarted {}

/// The helm acknowledged a Restart of `key`, plain or Restart with, with the body `reply`. The reply can bridge a stale
/// listing as soon as it reports a terminal. A later reply reporting absence revokes that evidence, including when
/// Restart came from the header during the gap.
pub(crate) fn restart_finished(key: &str, reply: Option<&serde_json::Value>, cx: &mut App) {
    // A late Restart can acknowledge the previous agent even while the new
    // one needs its own recovery card. Use the identity in the reply even if the listing lags.
    let agent = reply
        .and_then(|body| body.get("agent_instance"))
        .and_then(serde_json::Value::as_str);
    if session::agent_changed(key, agent, cx) {
        return;
    }
    let terminal_missing = reply
        .and_then(|body| body.get("terminal_missing"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or_default();
    if terminal_missing {
        if is_restarted(key, cx) {
            cx.update_global::<Restarted, _>(|marks, cx| {
                marks.0.current(cx).remove(key);
            });
        }
    } else {
        cx.update_default_global::<Restarted, _>(|marks, cx| {
            marks
                .0
                .current(cx)
                .insert(key.to_owned(), agent.map(str::to_owned));
        });
    }
}

/// Whether the session filed under `key` is marked restarted under the current UI session.
fn is_restarted(key: &str, cx: &App) -> bool {
    cx.try_global::<Restarted>()
        .and_then(|marks| marks.0.read(cx))
        .and_then(|keys| keys.get(key))
        .is_some_and(|agent| !session::agent_changed(key, agent.as_deref(), cx))
}

/// Drop marks when the agent changes, recovers or leaves the listing. A mark matters only while the card
/// would show. The open session always has a row unless it is gone. A row that left the listing (a filter, the cap,
/// another session opened) could otherwise keep its mark until a later terminal loss and then hide that card. Changes
/// the global (which notifies its observers) only when a mark goes, since the follower that calls this observes the global.
///
/// Marks of an earlier UI session are left alone: no read finds them ([`is_restarted`] reads through
/// [`PerSession::read`]), and the next mark starts them over. Dropping them here would notify the follower of a change
/// nothing can see.
fn forget_settled(cx: &mut App) {
    let Some(keys) = cx
        .try_global::<Restarted>()
        .and_then(|marks| marks.0.read(cx))
    else {
        return;
    };
    let gone: Vec<String> = keys
        .iter()
        .filter(|(key, agent)| {
            row(key, cx).is_none_or(|row| {
                reason(&row).is_none() || row.info.agent_instance.as_deref() != agent.as_deref()
            })
        })
        .map(|(key, _)| key.clone())
        .collect();
    if gone.is_empty() {
        return;
    }
    cx.update_global::<Restarted, _>(|marks, cx| {
        // The marks were just read under the current UI session, so this starts nothing over.
        let keys = marks.0.current(cx);
        for key in gone {
            keys.remove(&key);
        }
    });
}

// ---- The card's question ---------------------------------------------------------------------------------------------

/// The Replace question the open session's card asked, with the key of the session it is about, under the UI session it
/// was asked in (see the module docs, "While it asks"). A global, because the row menu and the header read it through
/// `session_list::menu::refused`, with only `&App` and no pane at hand; the pane is its one writer ([`keep_question`],
/// [`drop_question`]). One question at most, since only the open session shows a card.
///
/// The global exists only while it holds a question: [`keep_question`] makes it and [`drop_question`] removes it. It is
/// read through [`PerSession::read`], so a question a reset left behind is never drawn or counted under the new UI
/// session, even before the pane drops it.
#[derive(Default)]
struct Asked(PerSession<Option<CardQuestion>>);

/// The recovery reason can stay the same across a replacement. The answer belongs to one agent.
struct CardQuestion {
    key: String,
    agent: Option<String>,
    question: Inline<replace::Frozen>,
}

impl Global for Asked {}

/// Keep `question`, which the card for the displayed agent just asked, in place of any earlier one.
fn keep_question(target: &menu::Actionable, question: Inline<replace::Frozen>, cx: &mut App) {
    cx.update_default_global::<Asked, _>(|asked, cx| {
        *asked.0.current(cx) = Some(CardQuestion {
            key: target.key.clone(),
            agent: target.row.info.agent_instance.clone(),
            question,
        });
    });
}

/// Drop the card's question, unanswered if it is still open: the pane calls this whenever it stops showing the card the
/// question belongs to, for a shell tab beside it included. Dropping is what ends the fact then, since a question
/// dropped unanswered still reads open for any clone of it (`prompt::Inline::is_open`), this one included. A question
/// kept under an earlier UI session goes too, as it always has: removing the whole global needs no comparison with the
/// session, and since the global exists only while it holds a question, the pane's calls while none is kept change
/// nothing.
pub(super) fn drop_question(cx: &mut App) {
    if cx.has_global::<Asked>() {
        cx.remove_global::<Asked>();
    }
}

/// The question the card of the session filed under `key` asked, if one is kept for it under the current UI session,
/// open or answered: what the card draws while it is open.
pub(super) fn question(key: &str, cx: &App) -> Option<Inline<replace::Frozen>> {
    let asked = cx.try_global::<Asked>()?.0.read(cx)?.as_ref()?;
    (asked.key == key && !session::agent_changed(key, asked.agent.as_deref(), cx))
        .then(|| asked.question.clone())
}

/// Whether the recovery card of the session filed under `key` asks its Replace question now: one is kept for it
/// under the current UI session and has had no answer. While it does, the session's lifecycle commands are refused
/// everywhere (`session_list::menu::refused`).
pub(crate) fn asks(key: &str, cx: &App) -> bool {
    question(key, cx).is_some_and(|question| question.is_open(cx))
}

/// Name the reason the pane has no terminal and what each recovery action does. An interrupted session keeps the
/// explanation about a reboot or update. The missing-terminal report does not identify a cause.
/// A saved Grok command gets the header's compatibility refusal before the general advice for retired agents.
/// A hook setup error stays separate from the card's recovery instructions when it is drawn.
fn text(row: &SessionRow, edited: Availability) -> HostSentence {
    let lead = match row.info.status {
        SessionStatus::Interrupted if row.info.launch.is_shell() => {
            "A host reboot or a Farhelm update ended this session's shell"
        }
        SessionStatus::Interrupted if session_list::stop::is_plain_command(row) => {
            "A host reboot or a Farhelm update ended this session's command"
        }
        SessionStatus::Interrupted if restart::offered(row) => {
            "A host reboot or a Farhelm update ended this session's agent. Restart it when you're ready"
        }
        SessionStatus::Interrupted => {
            "A host reboot or a Farhelm update ended this session's agent"
        }
        _ => {
            "This session's terminal is no longer running — it may have exited outside Farhelm, never started, or been \
             lost on the host"
        }
    };
    if let Some(reason) = restart::compatibility_refusal(row) {
        return HostSentence::new("session-recovery-reason").text(format!("{lead}. {reason}"));
    }
    if let Some(agent) = replace::retired_agent(row) {
        let name = agent.display_name();
        let reason = replace::RETIRED_AGENT_REASON;
        return HostSentence::new("session-recovery-reason").text(format!(
            "{lead}. This {name} session can't restart. {reason}."
        ));
    }
    let replace = if offers_replace_with(row) {
        "Replace with"
    } else {
        "Replace"
    };
    let restart = if restart::offered(row) {
        "Restart or "
    } else {
        ""
    };
    // Don't recommend Replace before a way to reopen a conversation or keep its history.
    let pointer = restart::terminal_pointer(&row.info, edited);
    let keep_history = row.info.restart_offer == farhelm_proto::RestartOffer::NotCaptured
        && row.info.agent_kind.requires_confirmed_conversation();
    let sentence =
        HostSentence::new("session-recovery-reason").text(if pointer.is_some() || keep_history {
            format!("{lead}. ")
        } else {
            format!("{lead}. Choose {restart}{replace} to continue — ")
        });
    restart::offer_clause(sentence, row, true, pointer.is_some(), pointer.as_deref())
        .text(".")
        .text(restart::verification_note(&row.info, true))
        .text(restart::feedback_note(&row.info, true))
}

// ---- Following the store ---------------------------------------------------------------------------------------------

/// What tells the pane that the open session's recovery card, its reason or whether shell tabs are listed beside it
/// changed, or its host came into or out of reach
/// (and so into or out of the unavailable card, `unavailable.rs`), or that its row turned out to be a retired
/// containerized session's (`retired.rs`), so it can drop, mount or make inert its terminals then, and that the fleet
/// became empty or stopped being empty, so it can make Welcome's Start a session home or stop: the store pushes the change (or a Restart
/// marks the session), and nothing else the pane observes (the selection, the user's choices, the connection) moves.
/// It also drops the restarted marks the store has caught up with ([`forget_settled`]).
///
/// It is built on [`session::observe_current`], which cannot serve the pane by itself: its callback gets no window,
/// which every focus move the pane makes needs, and it calls on every pushed change, where the pane wants only these
/// transitions. So the pane observes this entity with its window, as it observes the terminal set that follows the
/// session's tabs, and this entity notifies when the open session, its shown recovery reason, whether that comes with
/// listed shell tabs, the state of its row's host (reached, not reached, or no row at all), whether it is retired, or
/// whether the fleet is empty changes. The two unreached states are told apart because a stale row shows the
/// unavailable card and a missing one does not, so a row that goes from one to the other changes what the pane does
/// with its terminals although neither is reachable. The fleet's emptiness is followed on its own, apart from the open
/// session, because it can change with nothing open and the selection staying as it was: a failed or cut listing, which
/// opens nothing, coming back complete and empty.
///
/// It also notifies while the pane's own map still parks a set for a session that is over, so the pane drops it.
/// It interrupts uploads directly, since a card can apply to a session the pane no longer has a view for.
pub(super) struct Follow {
    /// The pane this follows the store for.
    pane: WeakEntity<SessionPane>,
    last: Option<Followed>,
    /// Whether the store showed an empty fleet at the last check ([`empty_fleet`]).
    empty: bool,
    _following: ObservingCurrent,
    _marks: Subscription,
}

/// What [`Follow`] compares of the open session from one push to the next.
#[derive(PartialEq, Eq)]
struct Followed {
    key: String,
    /// The recovery card's reason, if it applies.
    card: Option<Reason>,
    /// Whether the card applies and the row lists shell tabs, which decides whether the pane mounts terminals beside
    /// the card. `false` without a card, when the listed tabs change nothing the pane decides.
    tabs: bool,
    /// Whether the row is stale; `None` with no row.
    stale: Option<bool>,
    /// Whether it is a retired containerized session, which never gets terminals (`super::retired`).
    retired: bool,
}

impl Follow {
    /// The follower, which reads the current UI session's store and the restarted marks from the next update on.
    pub(super) fn new(pane: WeakEntity<SessionPane>, cx: &mut Context<Self>) -> Self {
        Follow {
            pane,
            last: None,
            empty: false,
            _following: session::observe_current(cx, |follow: &mut Self, cx| follow.check(cx)),
            _marks: cx.observe_global::<Restarted>(|follow, cx| follow.check(cx)),
        }
    }

    /// Drop the settled marks, then notify when what [`Followed`] says of the open session or the fleet's emptiness
    /// changes, or while a set is parked for a session that is over.
    ///
    /// Reading the pane is safe here: GPUI calls observers, and the deferred first check, only once every update has
    /// returned, so the pane is never being updated.
    fn check(&mut self, cx: &mut Context<Self>) {
        forget_settled(cx);
        if let Some(asked) = cx
            .try_global::<Asked>()
            .and_then(|global| global.0.read(cx))
            .and_then(Option::as_ref)
            && session::agent_changed(&asked.key, asked.agent.as_deref(), cx)
        {
            drop_question(cx);
            cx.notify();
        }
        // A session can have an upload with no mounted or parked view left to see the card.
        // Check even when nothing about the open session changed. Listed shells survive (R-S4T8H).
        for target in attachments::active_targets(cx) {
            if target.tab.is_none() && shows(&target.session, cx) {
                attachments::interrupt(&target, cx);
            }
        }
        let now = local_state::selected(cx).map(|key| {
            // One read of the row for both answers, so they describe the same push.
            let row = row(&key, cx);
            let card = row.as_ref().and_then(|row| shown_reason(&key, row, cx));
            Followed {
                tabs: card.is_some() && row.as_ref().is_some_and(|row| !row.info.tabs.is_empty()),
                retired: row.as_ref().is_some_and(session_list::retired::is),
                stale: row.map(|row| row.stale),
                key,
                card,
            }
        });
        let empty = empty_fleet(cx);
        let pane = self.pane.upgrade();
        let parks_in_vain = pane.is_some_and(|pane| pane.read(cx).parks_in_vain(cx));
        if now != self.last || empty != self.empty || parks_in_vain {
            self.last = now;
            self.empty = empty;
            cx.notify();
        }
    }
}

// ---- Drawing ---------------------------------------------------------------------------------------------------------

/// What the card draws for the open session filed under `key`: its row as the store holds it, the focus handle the
/// card tracks (home while it shows), the question it asked if one is kept, why the launcher cannot open now
/// if it cannot, the notice's Suspend if it offers one, and the spinner's step.
pub(crate) struct Drawn<'a> {
    pub(crate) key: &'a str,
    pub(crate) row: &'a SessionRow,
    /// Shared with the header. A held card can still draw after its session is missing from the store, but has no
    /// live action snapshot until the row returns.
    pub(crate) action: Option<ShownAction<menu::Actionable>>,
    pub(crate) focus: &'a FocusHandle,
    pub(crate) question: Option<Inline<replace::Frozen>>,
    /// The YOLO question a Replace of the session met, when its place is the pane
    /// ([`crate::session_list::replace_yolo::shown`]). The pane asks, since it can tell whether the sidebar draws the
    /// session's row.
    pub(crate) yolo: Option<Inline<YoloAsk>>,
    /// [`menu::launcher_wait`], read by the caller, which has the `&mut App` it needs (the pane's render, as for the
    /// header's `Shown::launcher_wait`), so that drawing keeps to `&App`.
    pub(crate) launcher_wait: Option<&'static str>,
    /// [`outcome::recovery`]'s Suspend for the session's notice, built by the caller for the same reason. Drawn only
    /// beside that notice.
    pub(crate) recovery: Option<Button>,
    /// Where the card is scrolled to when its contents are taller than the area, kept by the pane across frames.
    pub(crate) scroll: &'a ScrollHandle,
    pub(crate) step: u8,
}

/// Only an interruption establishes that the host lost track of this run. A missing terminal
/// or a dropped connection alone says nothing about the queue. An interrupted row has no run ID
/// to compare, so describe the last observation, which may predate the reboot by hours.
fn waiting_messages(key: &str, can_restart: bool, cx: &App) -> Option<gpui::Div> {
    let queue = crate::drafts::last_queue(key, cx)?;
    let queue = queue.borrow();
    let count = queue.messages.len();
    let notice = match count {
        0 => return None,
        1 => {
            "Farhelm last saw 1 message waiting and can't tell whether it was delivered.".to_owned()
        }
        _ => format!(
            "Farhelm last saw {count} messages waiting and can't tell whether they were delivered."
        ),
    };
    let mut list = div().w_full().flex().flex_col().gap(px(8.)).child(
        div()
            .id("waiting-unknown")
            .debug_selector(|| "waiting-unknown".into())
            .role(Role::Status)
            .aria_label(notice.clone())
            .child(notice),
    );
    if queue.messages.iter().any(|m| !m.text.is_empty()) {
        // Drawn bare, these words would have no accessible name of their own (R-R6TZG).
        list = list.child(
            HostSentence::new("waiting-copy-first").text(if can_restart {
                "Copy any text you need before you restart or replace this session."
            } else {
                "Copy any text you need before you replace this session."
            }),
        );
    }
    for (index, message) in queue.messages.iter().enumerate() {
        let text = &message.text;
        // The number is the place in the list. Elements take the message's own ID, so that a row keeps
        // its identity when an earlier message leaves.
        let number = index + 1;
        let id = &message.prompt_id;
        let mut files = match message.attachments.len() {
            0 => None,
            1 => Some("1 file to attach again".to_owned()),
            n => Some(format!("{n} files to attach again")),
        };
        let label = HostSentence::new(SharedString::from(format!("waiting-message-{id}")))
            .text(format!("{number}. "));
        let line = if text.trim().is_empty() && files.is_some() {
            label.text(files.take().unwrap_or_default())
        } else {
            crate::direct_agent::view::with_prompt(label, text, std::iter::empty())
        };
        list = list.child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().child(line))
                        .children(files.map(|files| {
                            HostSentence::new(SharedString::from(format!("waiting-files-{id}")))
                                .text(files)
                        })),
                )
                .when(!text.is_empty(), |row| {
                    row.child(
                        components::copy_button(
                            format!("copy-waiting-{id}"),
                            "Copy",
                            HoverHelp::tooltip("Copy the full message text"),
                            text.clone(),
                        )
                        .accessible_name(format!("Copy message {number}")),
                    )
                }),
        );
    }
    Some(list)
}

/// The card for `drawn`, centered in the area the terminals would take, its buttons acting through `pane`. Visible to
/// the crate for the screenshot goldens.
///
/// The old `.interrupted-card`: a box on `--bg-1` with the ordinary border, as tall as the area between the top row
/// and the details bar so the bar stays in the window, at most 42rem wide, its contents centered and wrapped. Contents
/// that need more height make the box taller, and the area scrolls (the module docs, "Too little room"). While its
/// Replace question is open, Replace reads as pressed and does nothing, and Restart is unavailable, as the old card's
/// claim held them; while the session has a request in flight (or its YOLO question is open), both are unavailable.
pub(crate) fn draw(
    drawn: Drawn,
    pane: WeakEntity<SessionPane>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let Drawn {
        key,
        row,
        action,
        focus,
        question,
        yolo,
        launcher_wait,
        recovery,
        scroll,
        step,
    } = drawn;
    let palette = theme::palette(cx);
    let question = question.filter(|question| question.is_open(cx));
    let asking = question.is_some();
    // Even a held card with no action snapshot needs to draw its controls. With no store the row alone
    // supplies the presentation and no handler can pass the shown-frame check.
    let availability = match session::current_store(cx) {
        Some(store) => {
            SessionAvailability::of(key, row, store.read(cx).collections(), launcher_wait, cx)
        }
        None => SessionAvailability::of(key, row, &Default::default(), launcher_wait, cx),
    };
    let edited = availability.get(SessionAction::RestartWith);
    let text = text(row, edited);
    let name = text.accessible_name();
    let ink = theme::color(palette.fg_0);
    let mut lines: Vec<AnyElement> = Vec::new();
    for work in [Work::Restart, Work::Replace] {
        // Announced: the header leaves its copy out while the card shows (see the module docs, "The lines move in").
        if let Some(line) = outcome::wait_line("session-card", work, true, key, row, step, ink, cx)
        {
            lines.push(
                div()
                    .flex()
                    .justify_center()
                    .w_full()
                    .child(line)
                    .into_any_element(),
            );
        }
    }
    if let Some(line) = outcome::pane_line(key, "session-card", recovery, cx) {
        lines.push(line.w_full().into_any_element());
    }
    let mut buttons: Vec<AnyElement> = Vec::new();
    if restart::offered(row) {
        let restart = availability.get(SessionAction::Restart);
        let captured = action.clone();
        buttons.push(
            Button::new(
                "session-card-restart",
                "Restart",
                restart.reason().map_or_else(
                    || {
                        restart::with_job_warning(restart::hover_help(
                            row,
                            edited,
                            "recovery-restart-help",
                        ))
                    },
                    HoverHelp::tooltip,
                ),
                Role::Button,
            )
            .help_below()
            .tier(Tier::Primary)
            .busy(restart.is_focusable_wait())
            .disabled(!restart.is_available() && !restart.is_focusable_wait())
            .on_click(move |_, window, cx| restart_from_card(captured.as_ref(), window, cx))
            .into_any_element(),
        );
    }
    let replace_button = if offers_replace_with(row) {
        let captured = action.clone();
        let launch = availability.get(SessionAction::ReplaceWith);
        Button::new(
            "session-card-replace-with",
            "Replace with",
            launch.reason().map_or_else(
                || {
                    crate::session_list::stop::cleanup_help(
                        "Edit the settings, then swap this session for a new one",
                    )
                },
                HoverHelp::tooltip,
            ),
            Role::Button,
        )
        .help_below()
        .busy(launch.is_focusable_wait())
        .disabled(!launch.is_available() && !launch.is_focusable_wait())
        // A New handoff, as the header's Replace with… is (`super::header`, "Into the launcher from Hosts"): once
        // the launcher opens, Sessions shows in place of the Hosts panel, as the old card's did through the header's
        // path.
        .on_click(move |_, window, cx| {
            if let Some(target) = captured.as_ref().and_then(|action| action.shown_before_press(cx))
                && local_state::selected(cx).as_deref() == Some(target.key.as_str())
                && target.allows_action(SessionAction::ReplaceWith, cx)
                // The launcher can still open from the header after this card swaps back to Replace.
                && self::row(&target.key, cx).is_some_and(|live| {
                    shows_row(&target.key, &live, cx) && offers_replace_with(&live)
                })
                && launcher::entry::open_replace_with(&target.key, window, cx)
            {
                session_list::show_sessions(window, cx);
            }
        })
    } else {
        let replace = availability.get(SessionAction::Replace);
        let discards = !asking
            && replace.is_available()
            && session::current_store(cx).is_some_and(|store| {
                let skipped = menu::skips_questions(store.read(cx).collections());
                replace::discards_work(key, row, skipped, cx)
            });
        Button::new(
            "session-card-replace",
            "Replace",
            replace.reason().map_or_else(
                || crate::session_list::stop::cleanup_help(replace::menu_help(row)),
                HoverHelp::tooltip,
            ),
            Role::Button,
        )
        .help_below()
        // Its own question refuses a second Replace. Leave the trigger pressed and focusable so
        // Escape can return there, even though the other controls are unavailable.
        .busy(replace.is_focusable_wait())
        .disabled(!asking && !replace.is_available() && !replace.is_focusable_wait())
        .discards(discards)
        .expanded(asking)
        .on_click(move |_, window, cx| {
            if !asking
                && let Some(target) = action
                    .as_ref()
                    .and_then(|action| action.shown_before_press(cx))
            {
                let mark = Mark::take(cx);
                let _ = pane.update(cx, |pane, cx| {
                    pane.replace_from_card(target, &mark, window, cx)
                });
            }
        })
    };
    buttons.push(replace_button.tier(Tier::Primary).into_any_element());
    let card = div()
        .id("session-interrupted-card")
        .debug_selector(|| "session-interrupted-card".into())
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_center()
        .content_center()
        .gap(px(GAP))
        .w_full()
        .max_w(px(MAX_WIDTH))
        // At least the area's height, not exactly that, so contents that need more are inside the box to scroll to.
        .min_h_full()
        .p(px(PAD))
        .bg(theme::color(palette.bg_1))
        .border_1()
        .border_color(theme::color(palette.border))
        .rounded(metrics::RADIUS_SM)
        .text_center()
        .text_color(ink)
        .child(
            div()
                .w_full()
                .text_size(metrics::TEXT_MD)
                .line_height(relative(1.5))
                .child(text.named_by_parent()),
        )
        .children(
            crate::drafts::offers_queue(row)
                .then(|| waiting_messages(key, restart::offered(row), cx))
                .flatten(),
        )
        .children(lines)
        // The missing agent has no attached surface. The draft belongs to the session
        // and remains copyable even when there is no conversation to resume.
        .children(
            crate::direct_agent::view::ended_draft(key, false, cx).map(|draft| {
                // Two consecutive cards must not share the draft's scroll position.
                div()
                    .id(gpui::SharedString::from(format!("card-draft-{key}")))
                    .w_full()
                    .child(draft)
            }),
        )
        .children(buttons)
        .children(question.map(|question| div().w_full().child(question)))
        .children(yolo.map(|question| div().w_full().child(question)));
    // The focus stop: named by the card's words, so assistive technology reads the explanation where focus rests, with
    // the keyboard's ring over the card's own edge. A press on the card's own space takes focus there, as home would
    // anyway; its buttons take their presses first.
    let ring = Ring {
        ink: None,
        inset_x: px(0.),
        inset_y: px(0.),
        radius: metrics::RADIUS_SM,
    };
    let card = components::focus_stop(
        card,
        "session-interrupted-card",
        focus,
        Role::Group,
        name,
        ring,
        window,
        cx,
    );
    let area = div()
        .id("session-interrupted-scroller")
        .debug_selector(|| "session-interrupted-scroller".into())
        .size_full()
        .overflow_y_scroll()
        .flex()
        .items_start()
        .justify_center()
        .child(card);
    focus::scroll_region(components::scroll_from_controls(area, scroll), scroll).into_any_element()
}

// ---- Acting ----------------------------------------------------------------------------------------------------------

/// The card never grants stop consent. Resuming can still start work on a saved goal, so keep the header's
/// inspection and spending question even when no agent is running.
/// The supervisor still checks for a live run, including a terminal published since the row was drawn.
/// An agent still running in an earlier release's tmux server is invisible to that check
/// (the accepted gap of R-A8JR4).
/// The shown row supplies the guard while the current row still offers Restart on this card.
fn restart_from_card(
    snapshot: Option<&ShownAction<menu::Actionable>>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(target) = snapshot.and_then(|action| action.shown_before_press(cx))
        && local_state::selected(cx).as_deref() == Some(target.key.as_str())
        && shows(&target.key, cx)
        && target.allows_action(SessionAction::Restart, cx)
    {
        restart::resume(
            &target.key,
            &target.row,
            restart::Origin::InterruptedCard,
            window,
            cx,
        );
    }
}

impl SessionPane {
    /// The card's Replace at `mark`: ask Replace's question inside the card and keep it ([`keep_question`]), or send it
    /// at once when `replace::begin` allows skipping the question (R-CR7XB). Nothing happens
    /// while the card's question is open, when the card is no longer shown for this target, or when the session refuses
    /// competing commands.
    fn replace_from_card(
        &mut self,
        target: &menu::Actionable,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &target.key;
        if self.open_key(cx).as_ref() != Some(key)
            || !self
                .mounted
                .current(cx)
                .as_ref()
                .is_some_and(|mounted| mounted.draws_card(cx))
            || !target.allows_action(SessionAction::Replace, cx)
        {
            return;
        }
        let asked = replace::begin(
            key,
            &target.row,
            target.skips_questions,
            Surface::Card,
            window.window_handle(),
            cx,
        )
        .map(|ask| prompt::ask_inline(ask(), mark, replace::confirm, window, cx));
        match asked {
            Some(question) => keep_question(target, question, cx),
            // Sent at once: an earlier question, answered by now, has nothing left to draw.
            None => drop_question(cx),
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// Compare the card's accessible words. The runtime tests separately exercise direction isolation when drawn.
    fn text(row: &SessionRow, edited: Availability) -> String {
        super::text(row, edited).accessible_name().to_string()
    }

    /// A row interrupted with `offer` for an agent of `kind`, launched as `launch` when one is given.
    fn row(offer: &str, kind: &str, launch: Option<Value>) -> SessionRow {
        let mut entry = crate::test_support::session_entry("a").value;
        entry["status"] = json!({"state": "interrupted"});
        // The helm's fixture row is on a host it cannot reach; these are on one it reaches.
        entry["stale"] = json!(false);
        entry["restart_offer"] = json!(offer);
        entry["agent_kind"] = json!(kind);
        if let Some(launch) = launch {
            entry["launch"] = launch;
        }
        serde_json::from_value(entry).unwrap()
    }

    /// The supervisor can offer Resume or report a missing capture only when the old session kept a resume command.
    fn legacy(has_resume: bool) -> Value {
        let resume = has_resume.then_some(["claude", "--resume", "{conversation}"]);
        json!({"kind": "legacy", "invocation": "claude", "agent_kind": "claude", "resume_template": resume})
    }

    /// The card's words are the only place an interrupted session says why it has no terminal and what each choice
    /// does. When a named conversation could recover the session, explain that before mentioning Replace.
    /// A legacy launch names Replace with instead and never promises that Replace starts it over.
    #[test]
    fn the_cards_words_say_what_ended_and_what_each_choice_does() {
        use crate::session_list::availability::Blocker;
        let unavailable = Availability::Unavailable(Blocker::RestartWithUnavailable);
        let ended = "A host reboot or a Farhelm update ended this session's agent";
        assert_eq!(
            text(&row("resume", "claude", None), Availability::Available),
            format!(
                "{ended}. Restart it when you're ready. Choose Restart or Replace to continue — restarting resumes \
                 this conversation."
            )
        );
        assert_eq!(
            text(
                &row("not_captured", "claude", None),
                Availability::Available
            ),
            format!(
                "{ended}. Farhelm never captured this Claude session's conversation, so Restart can't resume it. \
                 To reopen the conversation, choose Restart with… in the Restart menu and enter the conversation ID. \
                 Replace starts the session over. (If you expected Restart here, please send \
                 feedback from the Help (?) menu.)"
            )
        );
        assert_eq!(
            text(
                &row("no_conversation_reporting", "generic", None),
                unavailable
            ),
            format!(
                "{ended}. Choose Replace to continue — Farhelm can't resume conversations for this agent, so Replace \
                 starts over."
            )
        );
        let older_muse = json!({"kind": "agent", "selection": {"harness": "muse"},
            "start": ["muse", "{farhelm_args}"], "resume": null});
        assert_eq!(
            text(
                &row("no_resume_command", "muse", Some(older_muse)),
                unavailable
            ),
            format!(
                "{ended}. Choose Replace to continue — this session can't be resumed, so Replace starts over."
            )
        );
        assert_eq!(
            text(&row("resume", "claude", Some(legacy(true))), unavailable),
            format!(
                "{ended}. Restart it when you're ready. Choose Restart or Replace with to continue — restarting \
                 resumes this conversation."
            )
        );
        assert_eq!(
            text(
                &row("not_captured", "claude", Some(legacy(true))),
                unavailable
            ),
            format!(
                "{ended}. Choose Replace with to continue — Farhelm never captured this Claude session's conversation, \
                 so Restart can't resume it; Replace with… opens this session's command in the session launcher. (If \
                 you expected Restart here, please send feedback from the Help (?) menu.)"
            )
        );
        let other = text(
            &row("no_resume_command", "claude", Some(legacy(false))),
            unavailable,
        );
        assert_eq!(
            other,
            format!(
                "{ended}. Choose Replace with to continue — this session can't be resumed. Use Replace with… to start \
                 over."
            )
        );
        assert!(!other.contains("Replace starts it over"));
    }

    /// The card distinguishes an exited agent with a retained screen from a missing terminal. Interruption gets its
    /// own explanation even if both conditions hold, and an unreachable host owns the surface in either case.
    #[test]
    fn a_reachable_session_takes_the_card_when_interrupted_or_missing_its_terminal() {
        let mut row = row("resume", "claude", None);
        assert!(matches!(reason(&row), Some(Reason::Interrupted)));
        row.info.terminal_missing = true;
        assert!(matches!(reason(&row), Some(Reason::Interrupted)));
        row.stale = true;
        assert!(reason(&row).is_none());
        row.stale = false;
        row.info.status = SessionStatus::Exited { exit_code: Some(0) };
        assert!(matches!(reason(&row), Some(Reason::MissingTerminal)));
        row.info.terminal_missing = false;
        assert!(reason(&row).is_none());
    }
}
