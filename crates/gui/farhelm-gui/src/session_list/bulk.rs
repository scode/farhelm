//! Bulk Stop, Delete and Restart/Replace of the marked sessions shown ([`super::marking`]), the question they ask,
//! and the line any bulk action leaves on a row it skipped.
//! [`super::bulk_environment`] shares the one question slot and the batch's mark accounting. Its unit of work
//! is a host, so it has no queue of individual requests to pace.
//!
//! CONTRACT/session-list.md (the batch rules), CONTRACT/destructive-consent.md (the bulk question) and R-CR7XB (Skip
//! session confirmations). Ported from the old app's `list/lifecycle.rs` (`admit_batch`, `run_paced`, `DeleteSnapshot`,
//! `DialogCopy`, `row_consequence`, `reconcile`, `DeleteDialog`) and its integration in `list/view.rs` (`bulk_run`,
//! `bulk_lifecycle`, the confirm and cancel callbacks, the question's reconciling on each listing) at reference commit
//! `24bc0580`. Here's the TLDR of the rules:
//!
//! - **Targets are frozen as drawn.** The bar's Stop or Delete takes the marked rows the last frame showed, each frozen
//!   as a [`Target`]: what the question draws of it and the precondition its request carries, from the row and
//!   preferences the rendered control captured. The request a target gets is the one its
//!   row would send ([`super::stop`], [`super::delete`]), so a session that became more alive since is refused rather
//!   than killed. A press then leaves out every target unmarked or gone from the list since that frame
//!   ([`marking::still_marked`], [`SessionList::shown_now`]), before anything else is decided: it gets no request and
//!   no line, and has no say in whether to ask.
//! - **A retired containerized session is never a Stop target** ([`super::retired`]): it supports Delete only, so the
//!   bar's Stop leaves it out with no line said and its mark left alone (it was never the batch's), and the bar draws
//!   no Stop while every mark shown is one ([`super::marking`]). The bar's Delete takes it like any other mark. The old
//!   app's bar did the same.
//! - **Ask once, or not at all.** The question opens when any target the batch would act on would ask on its own row,
//!   by the same policy ([`super::stop::asks`], [`super::delete::asks_row`]). This covers Stop with work or tabs
//!   at risk and Delete of anything alive or interrupted unless confirmations are skipped. It always covers
//!   the Deletes that switch never skips (R-CR7XB; "Environment sessions" below has more on theirs).
//!   [`warnings`] keeps the risks of Stop, Delete and Restart/Replace visible above the rows in sidebar order.
//!   Restart/Replace has a policy of its own ("Ask once before any replacement" below).
//!   A row left out of the batch never makes the rest ask. Otherwise the batch starts at the press (R-BTHWQ).
//!   Opening the question counts as a marking choice.
//! - **The question's answer authorizes only what it drew.** One row per target with its
//!   status, title, full host, what the action does, and for a Delete the managed checkout's line. Confirming runs the
//!   frozen targets still shown and still marked, never one marked since. While the question is open, a listing that
//!   changes anything a target's row draws or its request carries (its status words too) rewords it in place
//!   ([`prompt::Open::reword`]), as the old question replaced itself: it stays open, focus stays where it was, and
//!   until the new words are on screen every answer but Cancel does nothing. A listing that proves a target gone
//!   removes it, and one that only leaves it out (filtered, cut, failed) does not. A Restart/Replace target can also
//!   leave while its session is listed ("Ask once before any replacement" below).
//!   A question with no target left closes. Cancel,
//!   Close and Escape keep the marks. Targets that Confirm drops because the list stopped showing them are counted in a
//!   window notice ([`report_skipped`]).
//! - **Focus.** Cancel, Close and Escape return focus to where it was before the question opened (R-0Q647, following
//!   R-DK175), and Confirm sends it to "N marked" (R-WDCMN), which stays while the batch runs. For the bar's own Stop
//!   or Delete that is the pressed button where the click focused it (Linux's click rule) and wherever focus already
//!   was otherwise (macOS's, where the click focuses nothing: usually the terminal). For the marked menu a right press
//!   or Shift+F10 opens (the bar's ⋯ menu offers no Stop or Delete) it is what held focus before that menu opened: the
//!   menu is closed before the question opens, which puts focus back there first. Neither names a control of its own.
//!   The old app returned a cancelled question to the bar's ⋯ instead, and this port did too until the focus-return
//!   rule was settled for every platform. When every target is proven gone the question closes before the frame that
//!   stops drawing the bar, so a bar button the click focused (Linux's rule) gets focus back and loses it a frame
//!   later, and the coordinator's recovery sends it to the open session's terminal (R-S0XCJ). The question's text is a
//!   keyboard scroll stop named "Sessions affected", the old body's region, so a keyboard user can bring every row into
//!   view before answering for it.
//! - **A batch paces itself per host.** Every target is admitted at acceptance: one whose commands are refused now
//!   ([`super::menu::refused`]) gets its not-started line, and every other one is held in the operation store as its
//!   intended work ([`crate::operations::Operations::hold_queued`]), so the row shows it pending and its own menu, the
//!   header and the shortcuts refuse it until it finishes, as the old app's reservation at acceptance did. Each host
//!   sends one request at a time, its next row's hold giving way to the request when the last one settles; hosts
//!   progress independently, and a second batch has queues of its own. Filtering, a failed listing, Clear and new marks
//!   change nothing a batch does. A refusal stays on its own row and the next row goes on. The queues belong to the UI
//!   session, and a reset drops them with the store and its holds.
//! - **A finished batch clears its own targets**, including failures and busy refusals. Two checks at dispatch take a
//!   row out of that set (R-Q4DVY). The host can rule out plain Stop, or the session can have changed since the
//!   Restart/Replace press or answer. Clearing happens only if no marking choice was made since acceptance
//!   ([`super::marking::Marks::revision`]). Otherwise the batch leaves every mark alone. When a focused control
//!   disappears with the bar, the focus coordinator recovers to the open session's terminal or the window's other
//!   resting place.
//! - **A bulk Delete holds the automatic selection back** until every admitted Delete has settled, queued ones and
//!   other hosts' included: a queued Delete is held in the operation store as a Delete, which the list's settle
//!   already counts as one in flight, so it never opens a session still waiting to be deleted. A Stop batch holds
//!   nothing back.
//!
//! **Restart/Replace.** The bar offers it while every marked session it would act on has ended or lost its terminal
//! ([`startable`]), the state a host reboot leaves a fleet in, so that one press starts them all again instead of one
//! at a time:
//!
//! - **Restart when possible, Replace when not**, its hover help. Each eligible session gets its own Restart when its
//!   conversation can be resumed ([`super::restart::offered`]), and its own Replace otherwise ([`How::of`]), so a
//!   session that can resume is never started over. Each request carries the consent of a click that asked nothing
//!   (the drawn row's Delete guard for Replace) and asks the host to check that the batch still offers that action.
//! - **Ask once before any replacement** (R-4B1FS, R-CR7XB). Restart alone never makes the press ask.
//!   Even with Skip on, a replacement asks about open tabs, drafts or recovery copies, or an unreliable last status.
//!   The question lists every session the press acts on, which ones restart and which are replaced, the tabs that
//!   close, the drafts lost and any agent stopped. A session leaves it once its row stands for another run or can't be
//!   started from here ([`Target::refrozen`]). An open bulk Stop or Delete follows a newer failed run instead
//!   (R-G7ACS).
//! - **Possibly running agents.** With confirmations on, a row whose Replace would end an agent that may
//!   still run (a live one beside a missing terminal, say) is left out with [`REPLACE_WOULD_END`]'s line and stays with
//!   its own Replace, which asks. With them skipped it is included, subject to R-4B1FS. A guard cannot stand
//!   in for asking: the helm creates the replacement before it removes the source, so a refused removal leaves both
//!   sessions (R-HEN3Y).
//! - **Paced as Stop and Delete are**, in the same per-host queues ([`Queued`]): one request at a time per host, hosts
//!   independently, each row held in the operation store until its turn and a refusal on its own row.
//!   [`super::outcome::row_wait_line`] distinguishes the queue (R-E517W) from a slow request (R-N3XXK,
//!   R-4WWSV). A Replace's YOLO question asks on its row or, for the
//!   open session while that row is not drawn, in the pane ([`super::replace_yolo`]).
//! - **What it leaves out.** A retired containerized session, silently and keeping its mark, as Stop leaves it.
//!   A session that needs a launch edit keeps its mark too but gets a line pointing to Replace with. An environment
//!   can exclude a row both when the bar draws and when the press arrives. Show the deletion reason or, for a
//!   suspended, stopped or changing environment, [`ENVIRONMENT_FROZEN`], or, for a row that also needs a launch edit,
//!   that environment state with the row's Replace with advice ([`frozen_needs_edit`]), since resuming would not let
//!   the batch start it. Keep the drawn reason if it reconnected.
//!   A press before redraw or with another free mark silently skips rows already starting.
//!   At its turn a row can still be refused ([`not_started`]), have changed since the press
//!   ([`CHANGED_WHILE_WAITING`]) or meet a host change in flight ([`super::menu::refuse_for_host_change`]).
//!   During a host change the bar shows Restart/Replace as busy ([`super::menu::launch_wait`]). Otherwise, when no
//!   target is free to start, both the bar and menu explain why ([`DrawnStart::unavailable`]).
//!   An eligible session on a host the helm cannot reach
//!   is still sent, as the open session's header sends it, and the helm's refusal stays on its row.
//! - **Focus and marks.** A press from the keyboard that asks nothing hands focus to "N marked", since the button goes
//!   once a restarted session lists as running; an answer moves focus there too. A Replace counts "moved on" from that
//!   press, or from the question's answer, however late its turn comes. A row left out at the press keeps its mark.
//!   So does a row skipped because it changed while the question was open or while queued. A row refused because a
//!   host change is in flight loses its mark with the rest of the batch.
//!
//! **The not-started line.** A bulk action that refuses a busy row, or an action on one session that finds it busy once
//! it is confirmed, leaves "<action>: not started, " and the operation store's shared reason on the row
//! ([`not_started`]), in the store's slot for the session, so the row, its menu, and the open session's header and card
//! draw it as any other line of the session's ([`super::outcome`]), and the session's next operation clears it.
//!
//! **Environment sessions** (a session in its own Tensorlake sandbox or Podman container,
//! [`super::environment_delete`]). Ported from the old `list/lifecycle.rs` (`sends_delete`, `delete_requests`,
//! `question_targets`, `DialogCopy`, `row_consequence`) and `list/marking.rs` (`LifecycleOffer`) at the reference
//! commit:
//!
//! - **Each gets the Delete its lane allows**, picked from the hosts read when the bar drew
//!   ([`super::environment_delete::lane`]). A reconnect replaces the whole-environment offer with a fresh question
//!   about the selected sessions. A marked session of an environment the helm can ask gets its own session-lane Delete; that
//!   environment's Farhelm takes them one at a time (they share its host's queue), and the last one seals it. The marked
//!   sessions of an environment it cannot ask share one whole-environment Delete, the first one's, since that destroys
//!   the rest with it: they send nothing of their own, the batch still clears their marks, and a refusal of that Delete
//!   goes on each of their rows. The question lists every one of them, the first with the whole warning and the rest
//!   with a line of their own ([`consequences`]).
//! - **Always asked.** A batch holding an environment Delete asks whatever Skip session confirmations says, as the
//!   single environment Delete does. Each such row states its lane's consequence in the provider's words. With a
//!   whole-environment row the title, answer and help name what goes outright, once per host. With only
//!   session-lane rows the help says that an environment goes with its last session. A bulk Stop's row for an
//!   environment session adds what plain Stop leaves running there (the provider's Stop help).
//! - **Settled as the single Delete settles**, with no way to ask again: a 404 counts as deleted, an "unasked" answer
//!   leaves the helm's words on the row and opens nothing, and each success hands its "stays" count or its retirement
//!   to the Delete notice band in the order the replies arrive ([`super::delete_notice::publish_environment`]).
//! - **A 504 stops the environment's queue.** The session whose Delete carries on gets the same notice
//!   as in a single Delete. Leave [`AFTER_CARRIES_ON`]'s line on the queued siblings so the user can tell
//!   which requests never went out (R-V1F7P).
//! - **Being deleted.** A running or failed deletion excludes the session from the question and the batch, with
//!   the reason on its row ([`not_started`]), and the bar's Stop and Delete are drawn unavailable while every mark each
//!   would act on is such a session ([`DrawnAction::unavailable`]).
//! - **Bulk Stop never suspends.** A session that needs Stop and suspend, or whose host can't be checked, stays
//!   marked with an explanation. If the row already shows a deadline notice or a Suspend remedy, the explanation
//!   shares its line and lifetime. A registry change can narrow an offer, question or queue, never widen it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use farhelm_helm_client::Collections;
use farhelm_proto::ui_channel::{Availability, Collection, HostView, SessionRow};
use farhelm_proto::{DeleteGuard, FailedRun, SessionStopRequest};
use gpui::{
    AnyWindowHandle, App, AppContext as _, Context, ElementId, EntityId, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::bulk_environment::AskedEnv;
use super::environment::{
    Deleting, Environment, StopDisposition, Verb, deleting_on_host, stop_disposition,
};
use super::environment_delete::{self, Lane};
use super::status::{self, EndedWords, Live};
use super::{SessionList, delete, marking, menu, outcome, replace, restart, retired, stop};
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::{self, BULK_STOP_UNRESOLVED, MIXED_STOP_EXCLUSIONS, ProviderUi};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText, Line};
use crate::layers;
use crate::notices::{self, Notice, SkippedSessions, SkippedWhy};
use crate::operations::{NotStarted, OpKey, Work};
use crate::prompt::{self, Answer, Question};
use crate::session;
use crate::theme::{self, metrics};

// ---- The not-started line --------------------------------------------------------------------------------------------

/// Leave `key`'s row the line saying that an action the user took sent nothing for it: "not started, " and the operation
/// store's shared reason ([`NotStarted::BUSY_REASON`]), recorded as `work`, the work the action would have sent (a pin,
/// a seen toggle, a Stop, a Delete), so the row's line leads with that work's ordinary name ([`super::outcome`]). A
/// work whose line shows the helm's words alone (a Delete's) gets `label` as its name instead. Nothing is recorded
/// while the window is inert. A bulk action uses it for the rows it skipped, and an action on one session for an answer
/// it couldn't carry out ([`not_sent`]).
///
/// A session whose environment is being deleted was refused for that, not for another operation, so its line gives
/// that reason alone after the name ([`super::environment::deleting_reason`]), as the old batch's "Delete: <reason>"
/// did: "another operation was in progress. Try again." would be false there, and trying again cannot help.
///
/// The line is recorded even while the request that refused the action is still in flight, which
/// [`crate::operations::Operations::note`] otherwise warns against: here outliving that request is the point, since the
/// action still did not happen once the request settles, and a refusal it settles with replaces the line, as a later
/// error replaced the old app's row error.
pub(super) fn not_started(key: &str, work: Work, label: &str, cx: &mut App) {
    let reason = match super::environment::deleting_reason(key, cx) {
        Some(reason) => reason.to_owned(),
        None => format!("not started, {}", NotStarted::BUSY_REASON),
    };
    leave_line(key, work, label, &reason, cx);
}

/// Report a refused start on the session even when a centered Stop, Suspend or Stop and suspend question
/// also shows the reason (R-08Z5Q). An anchored question has already closed. The controls refuse a busy
/// session before they ask, but a drag begun earlier can still send its move while the question is open.
///
/// Only a busy session gets the line ([`not_started`]). The store's other refusals mean an inert window, which every
/// control already shows, and a key no helm serves.
pub(super) fn not_sent(key: &str, work: Work, label: &str, refused: NotStarted, cx: &mut App) {
    tracing::debug!(?refused, label, "a session's action was not sent");
    if let NotStarted::Busy(_) = refused {
        not_started(key, work, label, cx);
    }
}

/// Why a queued environment Delete was not sent after an earlier one into the same environment met the helm's 504
/// (the module docs' "Environment sessions"). The app's own words for the rule the GPUI migration's orchestrator
/// decided on 2026-11-16; the old app waited instead, so it had none to port. They name no provider, as the helm's 504
/// does not.
pub(super) const AFTER_CARRIES_ON: &str = "Not started — an earlier delete is still running here. Wait for it to \
                                           finish, then try again.";

/// A skipped action explains itself beside a notice already on the row (R-1CJK0).
/// Use the action's own label there since the notice has no operation prefix.
pub(super) fn leave_line(key: &str, work: Work, label: &str, reason: &str, cx: &mut App) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    let lead = if outcome::prefix(work).is_none() {
        format!("{label}: ")
    } else {
        String::new()
    };
    let words = HostText::from_host(format!("{lead}{reason}"));
    operations.update(cx, |operations, cx| {
        let key = OpKey::session(key);
        let verb = match work {
            Work::Suspend => Verb::Suspend.name(),
            Work::Resume => Verb::Resume.name(),
            Work::StopAndSuspend => Verb::StopAndSuspend.name(),
            _ => label,
        };
        operations.skipped(&key, work, words, format!("{verb}: {reason}"), cx)
    });
}

/// Tell the user in the window that `action` skipped `count` of the sessions it was to cover, because the list shows
/// them no longer or could not be read (R-G7ACS). Their rows can't say it: they aren't there. Nothing is posted for
/// none.
///
/// The callers count only sessions that [`marking::hidden`] accepts and that no request of the action covers.
pub(super) fn report_skipped(action: &'static str, count: usize, cx: &mut App) {
    if count == 0 {
        return;
    }
    let read =
        session::current_store(cx).is_some_and(|store| listing_read(store.read(cx).collections()));
    let why = if read {
        SkippedWhy::NoLongerShown
    } else {
        SkippedWhy::ListUnread
    };
    let skipped = SkippedSessions::new(action, count, why);
    notices::post(Notice::SessionsSkipped(Rc::new(skipped)), cx);
}

/// Whether `collections` hold a session listing the helm could read.
fn listing_read(collections: &Collections) -> bool {
    collections
        .meta(Collection::Sessions)
        .is_some_and(|meta| meta.availability == Availability::Available)
}

// ---- What a target is ------------------------------------------------------------------------------------------------

/// Which bulk lifecycle action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lifecycle {
    Stop,
    Delete,
}

impl Lifecycle {
    /// Its name: the marked bar's button, and the verb of the question's title and Confirm.
    pub(super) fn label(self) -> &'static str {
        match self {
            Lifecycle::Stop => "Stop",
            Lifecycle::Delete => "Delete",
        }
    }
}

/// What an open [`Asked`] question asks to do, for its title and its confirming answer. What each target gets is its
/// own [`Guard`]'s: one Restart/Replace question can hold both kinds of start, and a target can move between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Lifecycle(Lifecycle),
    Start,
}

impl Action {
    /// The action by the name of its button. A Restart/Replace keeps both verbs, since a session it skipped was going
    /// to get one or the other.
    fn label(self) -> &'static str {
        match self {
            Action::Lifecycle(action) => action.label(),
            Action::Start => START_LABEL,
        }
    }
}

/// The title comes first in a bulk row. Its consequence must stand alone, with no question of its own
/// and no colon introducing a title that won't follow. This covers Stop and suspend's rows too.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BulkStatement(SharedString);

impl BulkStatement {
    /// Check the app's own words before combining them with any host text. A session title can
    /// legitimately contain a question mark.
    pub(super) fn new(text: impl Into<SharedString>) -> Self {
        let text = text.into();
        debug_assert!(text.ends_with('.') && !text.contains('?'), "{text}");
        Self(text)
    }

    /// Keep the original with the frozen target for comparison on a reword.
    pub(super) fn text(&self) -> SharedString {
        self.0.clone()
    }
}

/// One target as a bulk Stop, Delete or Restart/Replace drew it: what its row in the question shows and what its
/// request carries.
///
/// Compared whole to decide a reword: the open question rewords when the same session frozen afresh differs in
/// anything, which covers every field its row draws (status words included, as the old question compared) and the
/// precondition its answer authorizes. A different host registry id or a new failed run can leave every word
/// unchanged. Reword even then so the earlier answer cannot authorize the new target.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Target {
    pub(super) key: String,
    /// The registry id of the session's host: one request at a time goes to each.
    host: i64,
    /// The session's title, escaped from the row as read.
    title: HostText,
    /// Compare the whole label so a change to the container's machine also rewords the question.
    host_name: HostSentence,
    /// A filter can hide the only source of this fact while the question still names the session.
    retired: bool,
    /// What the row's status said when the target was frozen.
    status: Status,
    /// Even identical status words and guards need a fresh answer after a restart.
    generation: RunEvidence,
    /// What the action does to this session, stated in full since the title precedes it.
    consequence: BulkStatement,
    /// Keep the loss per session even when a shared environment warning is shortened on later rows.
    deletes_interrupted: bool,
    /// Whether a Delete row adds the managed checkout's line.
    managed: bool,
    /// The precondition the request carries, frozen from the same row.
    guard: Guard,
    /// For a Delete of a session in a disposable environment, the environment Delete it gets, with its lane as the
    /// hosts read at draw time picked it (the module docs' "Environment sessions"); `None` for an ordinary session and
    /// for every Stop. Only a reconnect can narrow the offer during a reword.
    environment: Option<environment_delete::Asked>,
}

/// Keep the exact name or alias beside the environment label in both kinds of bulk question
/// (R-MVW5B). Several sessions can have sandboxes from the same recipe. The sentence ID takes
/// part in equality, so it must stay the same across pushes for the same session.
pub(super) fn host_name(key: &str, row: &SessionRow, collections: &Collections) -> HostSentence {
    super::environment::host_sentence_with_exact(
        host_label_id(key),
        row,
        collections,
        "Unknown host",
    )
}

/// The listed and retained versions of a session need the same ID for label equality.
fn host_label_id(key: &str) -> SharedString {
    SharedString::from(format!("bulk-host-{key}"))
}

/// A filter can leave two rows for the same sandbox in the question but only one in the
/// store. Keep both on the current registry name. Without a verified environment, or for a
/// retired session, keep the name the question already showed. This changes no Stop or Delete guard.
pub(super) fn refresh_retained_host(
    label: &mut HostSentence,
    key: &str,
    host: i64,
    retired: bool,
    collections: &Collections,
) {
    if !retired
        && let Some(view) = collections.get::<HostView>(&HostView::key(host))
        && Environment::of_host(view).is_some()
    {
        *label = crate::hosts::identity::full_name(host_label_id(key), view);
    }
}

/// What a target's status says in the question: a live word, an ended status's words, or "Unknown" for one nobody
/// classified (the question names an uncertainty a row leaves undrawn).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Status {
    Live(Live),
    Ended(EndedWords),
    Unknown,
}

/// The preconditions from a target's row for Stop or Delete (see [`super::stop::guard`] and
/// [`super::delete::guard`]), or what a Restart/Replace gives the row ([`Start`]).
#[derive(Clone, Debug, PartialEq)]
enum Guard {
    Stop(SessionStopRequest),
    Delete(DeleteGuard),
    Start(Start),
}

/// What a bulk Restart/Replace gives one row, with the facts of that row its consent rests on.
///
/// `failed_run` and `ended` are here because `how` alone does not tell one run from the next: a Restart carries no run,
/// and the failure text of two runs can be the same ([`Start::same_run`]). A row whose run changed was never described
/// to the user, so an open question drops it ([`Target::refrozen`]) instead of following it as bulk Stop and Delete do
/// (R-G7ACS), and a row waiting for its turn is not sent ([`Target::changed_since_press`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Start {
    how: How,
    /// A Replace strands drafts and recovery copies under the old key. Warn about both
    /// without putting any of the user's text in the question.
    loses_draft: bool,
    /// Skip session confirmations as the bar drew it, which [`How::of`] reads again whenever the row is checked.
    skipped: bool,
    /// The failed run the row named: only a directly integrated agent's Error names one, ended or not.
    failed_run: Option<FailedRun>,
    /// Whether the row showed its agent ended, so that an agent running again is told from one that never stopped.
    ended: bool,
}

impl Start {
    /// Freeze the local draft warning alongside the run and the host's guards. The bar and
    /// the question must agree about which replacements would lose a draft.
    fn of(key: &str, row: &SessionRow, skipped: bool, cx: &App) -> Result<Self, CannotStart> {
        let how = How::of(row, skipped)?;
        Ok(Self {
            how,
            loses_draft: how.loses_draft(key, cx),
            skipped,
            failed_run: row.info.failed_run(),
            ended: stop::shows_agent_ended(row),
        })
    }

    /// Whether `row` still stands for the run this start was frozen from. Asked while the question is open and again
    /// at the row's turn, since a row can wait behind others on its host long after the user acted.
    ///
    /// An agent that was not shown as ended may have ended since: that is the same run, and less would stop.
    fn same_run(&self, row: &SessionRow, generation: &RunEvidence) -> bool {
        let current = listed_generation(row);
        current.agent_instance == generation.agent_instance
            && !generation
                .launch
                .zip(current.launch)
                .is_some_and(|(then, now)| then != now)
            && !generation
                .direct
                .zip(current.direct)
                .is_some_and(|(then, now)| then != now)
            && row.info.failed_run() == self.failed_run
            && (!self.ended || stop::shows_agent_ended(row))
    }
}

/// A terminal run has no direct permission summary. A direct run can have
/// two readings taken at different times. Either can disprove that a queued
/// action still targets the same run, but neither authorizes that action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RunEvidence {
    /// A new agent can have the same launch number. Even a hidden row keeps this id for dispatch.
    agent_instance: Option<String>,
    launch: Option<i64>,
    direct: Option<i64>,
}

pub(super) fn listed_generation(row: &SessionRow) -> RunEvidence {
    RunEvidence {
        agent_instance: row.info.agent_instance.clone(),
        launch: row.info.launch_order.generation(),
        direct: row
            .info
            .permission_summary
            .and_then(|summary| summary.listed_generation),
    }
}

impl Status {
    /// Freeze the status as drawn, including the pending read mark. Lifecycle
    /// preconditions still come from the supervisor's raw status.
    pub(super) fn of(row: &SessionRow, pending: Option<i64>) -> Self {
        match (
            status::live_with(row, pending),
            status::ended_words(row, false),
        ) {
            (Some(live), _) => Self::Live(live),
            (None, Some(ended)) => Self::Ended(ended),
            (None, None) => Self::Unknown,
        }
    }

    /// Ended words can contain host text and need a distinct id for each row.
    pub(super) fn line(&self, id: SharedString) -> Line {
        match self {
            Self::Live(live) => live.word().into(),
            Self::Ended(ended) => ended.line(id),
            Self::Unknown => "Unknown".into(),
        }
    }
}

impl Target {
    /// `row`, filed under `key`, as a target of `action`, with its host placed through `collections`' registry. A
    /// Delete of an environment session takes its lane from `collections`' hosts read now
    /// ([`environment_delete::asked_in`]).
    pub(super) fn of(
        action: Lifecycle,
        key: &str,
        row: &SessionRow,
        collections: &Collections,
        pending: Option<i64>,
    ) -> Target {
        let environment = match action {
            Lifecycle::Stop => None,
            Lifecycle::Delete => environment_delete::asked_in(row, collections),
        };
        Target::frozen_as(
            action,
            key,
            row,
            collections,
            environment,
            pending,
            menu::skips_questions(collections),
        )
    }

    /// `row` as a target of `action` whose environment Delete, if any, is `environment` as already frozen: what a
    /// reword freezes afresh. Only [`reconciled`] narrows a whole-environment offer,
    /// including for rows temporarily missing from a partial listing.
    fn frozen_as(
        action: Lifecycle,
        key: &str,
        row: &SessionRow,
        collections: &Collections,
        environment: Option<environment_delete::Asked>,
        pending: Option<i64>,
        skipped: bool,
    ) -> Target {
        let (consequence, guard) = match (action, &environment) {
            // An environment session's Stop also says what plain Stop leaves running there, as the old bulk row added
            // the provider's Stop help (not the row question's Stop and suspend note: the batch offers no such answer).
            (Lifecycle::Stop, _) => (
                match Environment::of(row, collections) {
                    Some(environment) => BulkStatement::new(format!(
                        "{} {}",
                        stop::bulk_consequence(row).text(),
                        environment.ui.stop_help()
                    )),
                    None => stop::bulk_consequence(row),
                },
                Guard::Stop(stop::guard(row, skipped)),
            ),
            // Both environment lanes cover all tabs. Session Delete still requires the failed run.
            (Lifecycle::Delete, Some(asked)) => (
                asked.bulk_lane_consequence(),
                Guard::Delete(delete::guard(row)),
            ),
            (Lifecycle::Delete, None) => (
                delete::bulk_consequence(row),
                Guard::Delete(delete::guard(row)),
            ),
        };
        Target {
            deletes_interrupted: action == Lifecycle::Delete && delete::interrupted(row),
            // An environment's checkouts go with it or are discarded, so its rows have no managed-checkout line.
            managed: action == Lifecycle::Delete
                && environment.is_none()
                && row.info.working_copy.is_some(),
            environment,
            ..Target::with(key, row, collections, consequence, guard, pending)
        }
    }

    /// What the question says about this session, including only the losses this action entails.
    fn starting(
        key: &str,
        row: &SessionRow,
        start: Start,
        collections: &Collections,
        pending: Option<i64>,
    ) -> Target {
        let consequence = match start.how {
            How::Restart { stop_if_running } => restart::bulk_consequence(row, stop_if_running),
            // Even a session with no conversation to resume can have output worth keeping.
            How::Replace(_) => {
                let loss = if start.loses_draft {
                    "You lose the old session, its output, and any unsent draft or copies of failed or unconfirmed messages."
                } else {
                    "You lose the old session and its output."
                };
                BulkStatement::new(format!("{} {loss}", replace::bulk_consequence(row).text()))
            }
        };
        Target::with(
            key,
            row,
            collections,
            consequence,
            Guard::Start(start),
            pending,
        )
    }

    /// The part every target draws from its row, around the `consequence` and `guard` of its action: no environment
    /// Delete, and no managed checkout's line.
    fn with(
        key: &str,
        row: &SessionRow,
        collections: &Collections,
        consequence: BulkStatement,
        guard: Guard,
        pending: Option<i64>,
    ) -> Target {
        Target {
            key: key.to_owned(),
            host: row.host,
            title: HostText::from_host(row.info.title.as_str()),
            host_name: host_name(key, row, collections),
            retired: retired::is(row),
            status: Status::of(row, pending),
            generation: listed_generation(row),
            consequence,
            managed: false,
            deletes_interrupted: false,
            guard,
            environment: None,
        }
    }

    /// This target as `row`, its session's row now, shows it: what an open question's reword draws and its answer then
    /// authorizes. A Stop or a Delete always has one. A Restart/Replace's may instead leave the question, and `Err` is
    /// then its row's line: Restart/Replace can no longer start it from here, or it is no longer the run that was
    /// listed. Without that check the answer could stop an agent nobody was asked about, since a new failure can read
    /// exactly like the old one.
    ///
    /// A change in action, tabs or draft loss rewords the same session's line.
    fn refrozen(
        &self,
        row: &SessionRow,
        collections: &Collections,
        cx: &App,
    ) -> Result<Target, String> {
        let pending = super::seen::pending(row, cx);
        let lifecycle = |action| {
            Target::frozen_as(
                action,
                &self.key,
                row,
                collections,
                self.environment.clone(),
                pending,
                // A plain Stop question can open only with Skip off. A later preference change
                // cannot authorize stopping work the question didn't show.
                false,
            )
        };
        let start = match self.guard {
            Guard::Stop(_) => return Ok(lifecycle(Lifecycle::Stop)),
            Guard::Delete(_) => return Ok(lifecycle(Lifecycle::Delete)),
            Guard::Start(start) => start,
        };
        let environment = Environment::of(row, collections).and_then(start_refusal);
        let current = Start::of(&self.key, row, start.skipped, cx)
            .map_err(|cannot| cannot_start(environment, cannot))?;
        if let Some(refusal) = environment {
            return Err(refusal.to_owned());
        }
        if row.host != self.host || !startable(row) || !start.same_run(row, &self.generation) {
            return Err(CHANGED_WHILE_ASKING.to_owned());
        }
        Ok(Target::starting(
            &self.key,
            row,
            current,
            collections,
            pending,
        ))
    }

    /// Whether this target gets the whole-environment Delete.
    fn whole(&self) -> bool {
        self.environment
            .as_ref()
            .is_some_and(|asked| asked.lane == Lane::Whole)
    }

    /// The work this target's request is, which its row draws pending while it is held and in flight.
    fn work(&self) -> Work {
        match (&self.guard, &self.environment) {
            (Guard::Stop(_), _) => Work::Stop,
            (Guard::Delete(_), Some(_)) => Work::EnvironmentDelete,
            (Guard::Delete(guard), None) => Work::Delete(*guard),
            (Guard::Start(start), _) => start.how.work(),
        }
    }

    /// The name its not-started line leads with ([`not_started`]).
    fn label(&self) -> &'static str {
        match self.guard {
            Guard::Stop(_) => Lifecycle::Stop.label(),
            Guard::Delete(_) => Lifecycle::Delete.label(),
            Guard::Start(start) => start.how.label(),
        }
    }

    /// Confirmation can beat a deferred reword. A later host push can also arrive while this row waits for
    /// the preceding reply. Each check may veto a Stop, never change the action or relax its guards.
    /// A veto leaves its explanation on the row unless a reset has already discarded the store.
    fn exclude_stop(&self, cx: &mut App) -> bool {
        if !matches!(self.guard, Guard::Stop(_)) {
            return false;
        }
        let Some(store) = session::current_store(cx) else {
            return true;
        };
        if let Some(reason) = self.stop_exclusion(store.read(cx).collections()) {
            reason.explain(self, cx);
            return true;
        }
        false
    }

    /// A draft or recovery copy can appear while the question is open or the row waits behind another
    /// on its host. Even a filtered-out row needs this check at dispatch. The
    /// supervisor has no way of knowing what text this window holds.
    fn unwarned_draft(&self, cx: &App) -> bool {
        matches!(self.guard, Guard::Start(start) if !start.loses_draft && start.how.loses_draft(&self.key, cx))
    }

    /// Refuse a Restart/Replace locally if it would lose an unwarned draft or the listing shows a different action or
    /// guard, or stands for another run ([`Start::same_run`]: a Restart's request is the same for both). This also
    /// checks the first row, whose offer may have changed since the bar drew.
    ///
    /// A filter or a failed listing can hide an admitted row (R-7VQSH). There is then nothing to compare, so only the
    /// draft check applies here. The supervisor still checks that the session qualifies (R-M429Y), but a Restart doesn't
    /// tell it which failed run was shown, so a newer one is restarted too (accepted, R-4B1FS). Even a visible row may
    /// still be missing a conversation report that's waiting at the supervisor.
    fn changed_since_press(&self, cx: &App) -> bool {
        let Guard::Start(start) = self.guard else {
            return false;
        };
        if self.unwarned_draft(cx) {
            return true;
        }
        let Some(store) = session::current_store(cx) else {
            return false;
        };
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(&self.key)
            .is_some_and(|row| {
                row.host != self.host
                    || !startable(row)
                    || !start.same_run(row, &self.generation)
                    || How::of(row, start.skipped) != Ok(start.how)
            })
    }

    /// Refuse a start while a host change is in flight, leaving the row the reason ([`menu::refuse_for_host_change`]),
    /// as the row's own Restart and Replace do; a Stop or a Delete starts no session and never waits for one. Checked
    /// at the row's turn, not only when the bar drew, since a host change can begin while the batch waits.
    fn waits_for_host_change(&self, cx: &mut App) -> bool {
        match self.guard {
            Guard::Stop(_) | Guard::Delete(_) => false,
            Guard::Start(_) => menu::refuse_for_host_change(&self.key, self.work(), cx),
        }
    }

    /// Send this target's request through its row's own send, running `then` once it has settled, told whether the helm
    /// answered an environment Delete with the 504 that says it carries on (never for any other request). A Replace
    /// settles in `window`, where a YOLO question for it would show (R-1QBY8), and counts "moved on" from `mark`
    /// ([`Queued::mark`]).
    fn start(
        &self,
        mark: Mark,
        then: impl FnOnce(bool, &mut App) + 'static,
        window: AnyWindowHandle,
        cx: &mut App,
    ) -> Result<(), NotStarted> {
        // Use the latest names at this row's turn. The question's title is still available
        // if a filter has since hidden the row.
        let source = || super::delete_notice::Source {
            agent_instance: self.generation.agent_instance.clone(),
            host: self.host,
            title: self.title.clone(),
        };
        match (self.guard.clone(), &self.environment) {
            (Guard::Stop(guard), _) => stop::start(&self.key, guard, |cx| then(false, cx), cx),
            // Neither an ordinary nor an environment Delete can offer wider consent from a batch.
            (Guard::Delete(guard), environment) => {
                let frozen = delete::Frozen {
                    key: self.key.clone(),
                    source: source(),
                    guard,
                    environment: environment.clone(),
                    warning: None,
                };
                if environment.is_some() {
                    environment_delete::start(frozen, None, then, cx)
                } else {
                    delete::start(&frozen, None, |cx| then(false, cx), cx)
                }
            }
            (Guard::Start(start), _) => match start.how {
                How::Restart { stop_if_running } => restart::start(
                    &self.key,
                    self.generation.agent_instance.clone(),
                    stop_if_running,
                    true,
                    |cx| then(false, cx),
                    cx,
                ),
                How::Replace(guard) => replace::start(
                    &self.key,
                    source(),
                    guard,
                    mark,
                    window,
                    |cx| then(false, cx),
                    cx,
                ),
            },
        }
    }
}

/// Hold `key`'s row in the operation store as `work`, pending until its turn in a batch ([`release`]), so its row shows
/// that work pending and its own menu, the header and the shortcuts refuse it meanwhile.
///
/// A held Restart or Replace reads as that work in flight, so any wait clock an earlier request of the key left behind
/// goes with the hold ([`outcome::forget_clock`]): the row's wait line counts from its own request, once it is sent.
pub(super) fn hold(key: &str, work: Work, cx: &mut App) -> Result<(), NotStarted> {
    let Some(operations) = session::current_operations(cx) else {
        return Err(NotStarted::Retired);
    };
    operations.update(cx, |operations, cx| {
        operations.hold_queued(&OpKey::session(key), work, cx)
    })?;
    outcome::forget_clock(key, cx);
    Ok(())
}

/// End a hold when its request takes over or when a sibling's refusal rules out the whole host.
pub(super) fn release(key: &str, cx: &mut App) {
    if let Some(operations) = session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            operations.release(&OpKey::session(key), cx)
        });
    }
}

// ---- What a Restart/Replace target is -------------------------------------------------------------------------------

/// What a bulk Restart/Replace sends one marked session: the row's own Restart when its conversation can be resumed,
/// and its own Replace otherwise. A question before the batch does not widen either: each request carries what a click
/// that asked nothing would have consented to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum How {
    /// Resume the session's own conversation ([`super::restart`]), with the consent a Restart that asked nothing carries
    /// ([`restart::direct_consent`]): it stops a working agent only when Skip session confirmations is on.
    Restart { stop_if_running: bool },
    /// Start the session over ([`super::replace`]), its source's removal guarded as `DeleteGuard` says.
    Replace(DeleteGuard),
}

/// Why this row needs an individual decision. Skipping confirmations can authorize ending a running program,
/// but it can't choose a different launch for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CannotStart {
    WouldEnd,
    NeedsEdit(&'static str),
}

impl How {
    /// Restart keeps the same draft, even when a different row makes the batch ask.
    fn loses_draft(self, key: &str, cx: &App) -> bool {
        matches!(self, How::Replace(_)) && crate::drafts::replacement_loss(key, cx)
    }

    /// The name a Replace's not-started line leads with, also for a row that gets no Replace ([`StartTarget::target`]).
    const REPLACE: &'static str = "Replace";

    /// The name a Restart's not-started line leads with.
    const RESTART: &'static str = "Restart";

    /// What `row` gets, with Skip session confirmations as `skipped`, or the reason the batch must not Replace it.
    /// Never a Replace of a session that can resume: R-3XDE5 makes Restart the one way a conversation survives. A
    /// Replace carries the drawn row's own guard. With confirmations skipped any row gets one. With confirmations on,
    /// only a row whose agent has ended does, and open tabs beside that agent don't rule it out: the press asks about
    /// them, whatever the setting ([`StartTarget::asks`]). An agent that may still run (a live one beside a missing
    /// terminal, or a directly integrated agent's Error whose listing does not show its agent ended) gets `WouldEnd`,
    /// since ending it is for the row's own Replace question to authorize. Sending such a row under a guard that
    /// refuses a running agent would be no answer either: the helm creates the replacement before it removes the
    /// source, so a refused removal leaves two sessions (R-HEN3Y).
    fn of(row: &SessionRow, skipped: bool) -> Result<How, CannotStart> {
        // A legacy command can still resume its conversation even though Farhelm can't copy the launch.
        if restart::offered(row) {
            return Ok(How::Restart {
                stop_if_running: restart::direct_consent(row, skipped),
            });
        }
        if let Some(reason) = replace::unavailable(row) {
            return Err(CannotStart::NeedsEdit(reason));
        }
        let guard = delete::guard(row);
        match guard {
            DeleteGuard::NothingAlive | DeleteGuard::AgentEnded => Ok(How::Replace(guard)),
            DeleteGuard::Unconditional | DeleteGuard::NoTabs | DeleteGuard::FailedRun { .. } => {
                skipped
                    .then_some(How::Replace(guard))
                    .ok_or(CannotStart::WouldEnd)
            }
        }
    }

    /// The work its row is held as and sends.
    fn work(self) -> Work {
        match self {
            How::Restart { .. } => Work::Restart,
            How::Replace(_) => Work::Replace,
        }
    }

    /// The name its not-started line leads with ([`not_started`]); the store's prefix for its work says the same.
    fn label(self) -> &'static str {
        match self {
            How::Restart { .. } => How::RESTART,
            How::Replace(_) => How::REPLACE,
        }
    }
}

/// One marked session as the bar's Restart/Replace drew it: its key and what it gets ([`How::of`]), frozen from the row
/// and the confirmations preference of the same frame, so a press asks about and sends what the presented bar would
/// have.
#[derive(Clone, Debug, PartialEq)]
struct StartTarget {
    key: String,
    /// An earlier start can fail without changing the listing or clearing the mark. Its row only
    /// rejoins the offer once a frame without the exclusion has appeared.
    already_starting: bool,
    /// Rows the batch can't replace keep their marks and show the reason alongside the row.
    target: Result<Target, CannotStart>,
    /// Only an included Replace can make the press ask (R-4B1FS). Keep this on the press because
    /// an open question stays open even if its last reason to ask goes away.
    asks: bool,
    /// [`DrawnStart::unavailable`] counts this row as unavailable, but another row can enable the button.
    /// Keep the reason for staying out even if the environment reconnects before the click reaches the bar.
    environment_refusal: Option<&'static str>,
}

impl StartTarget {
    /// Only another start silently removes a row from the batch. Other busy work has its own refusal.
    fn starting(key: &str, cx: &App) -> bool {
        matches!(
            outcome::in_flight(key, cx),
            Some(Work::Restart | Work::Replace)
        )
    }

    /// Focus classification and dispatch must agree on which replacements could discard work.
    fn excluded(&self, cx: &App) -> bool {
        self.already_starting || Self::starting(&self.key, cx)
    }
}

/// The marked bar's Restart/Replace's element id.
pub(super) const START_ID: &str = "session-marked-start";

/// The marked bar's Restart/Replace's label: both verbs, since one press restarts the sessions that can resume and
/// replaces the rest.
pub(super) const START_LABEL: &str = "Restart/Replace";

/// Keep the marked menu's visible description short. The bar and menu give the consequences in hover help.
pub(super) const START_HELP: &str = "Restart when possible, Replace when not";

/// One press can both restart and replace sessions. Only the restarted ones keep their tabs.
pub(super) fn start_help(unavailable: Option<&'static str>, resumes_claude: bool) -> HoverHelp {
    match unavailable {
        Some(reason) => HoverHelp::tooltip(reason),
        None => {
            let mut help = HostSentence::new("marked-start-help").text(START_HELP);
            if resumes_claude {
                help = help.text(". ").text(restart::CLAUDE_WARNING);
            }
            HoverHelp::paragraphs([
                help,
                restart::job_warning()
                    .text(" Replace can also stop background jobs and closes those tabs. It discards the old session and its output."),
            ])
        }
    }
}

/// Why a bulk Restart/Replace left a row out whose Replace would end an agent that may still run there ([`How::of`]):
/// one whose status is live or unknown beside a missing terminal, or a directly integrated agent's Error whose listing
/// does not show its agent ended (`stop::shows_agent_ended`). It says "this session" because a shell session can be
/// left out too. The app's own words: the old app had no bulk start.
pub(super) const REPLACE_WOULD_END: &str = "Not started — this session may still be running, and Replace would end it. \
                                            Use Replace from the session menu to confirm.";

/// The disabled button points to the confirmation each session needs before Replace can end it.
const MARKED_WOULD_END: &str = "Marked sessions may still be running, and Replace would end them. \
    Use Replace from the session menu to confirm.";

/// Why a bulk Restart/Replace did not send a row that changed while it waited for its turn on its host
/// ([`Target::changed_since_press`]): what it would get now differs from what the bar or the question showed, so
/// sending either would act on a state the user never saw. The app's own words, as for [`REPLACE_WOULD_END`].
pub(super) const CHANGED_WHILE_WAITING: &str =
    "Not started — this session changed before its turn. Try again.";

/// Why a row left an open Restart/Replace question that could no longer speak for it ([`Target::refrozen`]). Named
/// apart from [`CHANGED_WHILE_WAITING`] because nothing had been confirmed yet: the row had no turn to wait for.
pub(super) const CHANGED_WHILE_ASKING: &str =
    "Not started — this session changed while the dialog was open. Try again.";

/// Some marks may be unavailable for other reasons. Only the eligible sessions are already starting.
const MARKED_STARTING: &str = "The marked sessions that can start are already restarting, being replaced, \
    or waiting their turn.";

/// A mix of host and running-session refusals gives no reason to suggest editing a launch.
pub(super) const NONE_CAN_START: &str = "None of the marked sessions can be started from here. Either they may still \
                                         be running (confirm Replace individually) or their host isn't ready.";

/// Name the unsupported agent case explicitly. A row labelled "Retired container" only offers Delete.
const MIXED_REFUSALS: &str = "None of the marked sessions can be started from here. Sessions from older versions \
    of Farhelm, or with an agent it no longer supports, need Replace with…, and others may still be running or \
    have a host that needs resuming or is being deleted.";

/// The environment-state half of [`ENVIRONMENT_FROZEN`], kept as a macro so the line for a row that also needs Replace
/// with ([`frozen_needs_edit`]) states the same state in the same words.
macro_rules! frozen_state {
    () => {
        "Not started — this session's host is suspended, stopped, or changing"
    };
}

/// Why a bulk Restart/Replace left a row out whose environment is suspended, stopped or changing, where the supervisor's
/// lifecycle verbs are withheld ([`super::environment::Environment::frozen`]). The app's own words, as for
/// [`REPLACE_WOULD_END`]; an environment being deleted gives its own reason instead.
pub(super) const ENVIRONMENT_FROZEN: &str =
    concat!(frozen_state!(), ". Resume it, then try again.");

/// Before a press the button can point straight to Resume. No session has been skipped yet.
const MARKED_FROZEN: &str =
    "The host is suspended, stopped, or changing. Resume it, then try again.";

/// The line for a row left out both because its environment is frozen and because it needs Replace with
/// ([`CannotStart::NeedsEdit`]): a Cursor, old Grok or legacy session. Resuming the environment would not let a bulk
/// Restart/Replace start it, so the line keeps the environment state R-QJK5S asks for and gives the row's own
/// remedy (`why`) in place of the resume advice.
fn frozen_needs_edit(why: &str) -> String {
    format!("{}. {why}.", frozen_state!())
}

/// The line for a row Restart/Replace can't start (`cannot`), at the press or when it leaves an open question. An
/// `environment` that refuses it speaks first, since the row's own remedy would not work there yet. Deletion's reason
/// stands alone, while a frozen environment's keeps the row's Replace with advice ([`frozen_needs_edit`]).
fn cannot_start(environment: Option<&'static str>, cannot: CannotStart) -> String {
    match (environment, cannot) {
        (Some(ENVIRONMENT_FROZEN), CannotStart::NeedsEdit(why)) => frozen_needs_edit(why),
        (Some(refusal), _) => refusal.to_owned(),
        (None, CannotStart::WouldEnd) => REPLACE_WOULD_END.to_owned(),
        (None, CannotStart::NeedsEdit(why)) => format!("not started. {why}."),
    }
}

/// Why Restart/Replace leaves this environment out. Deletion counts as frozen too, but telling the user to
/// resume an environment being deleted would be wrong.
fn start_refusal(environment: Environment<'_>) -> Option<&'static str> {
    if let Some(deleting) = environment.deleting() {
        return Some(deleting.help);
    }
    environment.frozen().then_some(ENVIRONMENT_FROZEN)
}

/// Whether `row` is a session a bulk Restart/Replace is for: its status is an ended one (stopped, exited, interrupted
/// by a host reboot or a Farhelm update, or Error), or its terminal is gone, as after a host reboot. A directly
/// integrated agent's Error counts although its agent may still run: Restart stops it unasked as an idle agent, and with
/// confirmations on a Replace that would end it is left out ([`REPLACE_WOULD_END`]) until its listing shows the agent
/// ended. The bar offers the action only while
/// every marked session it would act on is one ([`super::marking::Projection`]'s `start`).
pub(super) fn startable(row: &SessionRow) -> bool {
    row.info.bulk_startable()
}

/// The marked bar's authority for one Restart/Replace, as [`DrawnAction`] is for a Stop or a Delete: the store that
/// supplied the frame (a reset invalidates the press even if the same keys come back) and each marked session shown
/// that is not a retired one (which supports Delete only, and keeps its mark, as a bulk Stop leaves it), in the order
/// shown.
#[derive(PartialEq)]
pub(super) struct DrawnStart {
    store: EntityId,
    targets: Vec<StartTarget>,
    /// Only warn about conversations this press can resume. A row already starting stays out of this press.
    pub(super) resumes_claude: bool,
}

impl DrawnStart {
    /// A row already restarting or replacing doesn't participate in the batch question.
    /// As at dispatch, even one other replacement that asks protects the whole batch.
    pub(super) fn discards_work(&self, cx: &App) -> bool {
        discards_work(
            self.targets
                .iter()
                .filter(|row| row.environment_refusal.is_none() && !row.excluded(cx))
                .filter_map(|row| Some((row.target.as_ref().ok()?, row.asks))),
            cx,
        )
    }

    /// Capture what each of `shown` gets from the rows and confirmations preference in `collections`, from `store`.
    pub(super) fn capture(
        shown: &[String],
        store: EntityId,
        collections: &Collections,
        cx: &App,
    ) -> Self {
        let skipped = menu::skips_questions(collections);
        let mut resumes_claude = false;
        let targets = shown
            .iter()
            .filter_map(|key| {
                let row = collections.get::<SessionRow>(key)?;
                (!retired::is(row)).then(|| {
                    let start = Start::of(key, row, skipped, cx);
                    let environment_refusal =
                        Environment::of(row, collections).and_then(start_refusal);
                    let already_starting = StartTarget::starting(key, cx);
                    resumes_claude |= !already_starting
                        && environment_refusal.is_none()
                        && start.is_ok_and(|s| matches!(s.how, How::Restart { .. }))
                        && restart::uses_claude_sdk(&row.info);
                    StartTarget {
                        key: key.clone(),
                        already_starting,
                        target: start.map(|start| {
                            Target::starting(
                                key,
                                row,
                                start,
                                collections,
                                super::seen::pending(row, cx),
                            )
                        }),
                        asks: start.is_ok_and(|start| {
                            matches!(start.how, How::Replace(_))
                                && super::replace::asks(row, skipped, start.loses_draft)
                        }),
                        environment_refusal,
                    }
                })
            })
            .collect();
        Self {
            store,
            targets,
            resumes_claude,
        }
    }

    /// One free row enables the batch. If every eligible row is already starting, explain the wait even
    /// when other rows have refusals. Only summarize refusals when no row qualifies at all.
    pub(super) fn unavailable(&self) -> Option<&'static str> {
        let mut starting = false;
        let mut reason = None;
        let mut mixed = false;
        let mut needs_edit = false;
        for target in &self.targets {
            let why = match (target.environment_refusal, &target.target) {
                (None, Ok(_)) if target.already_starting => {
                    starting = true;
                    continue;
                }
                (None, Ok(_)) => return None,
                // Resuming won't fix a launch that needs editing. Deletion rules out both remedies.
                (None | Some(ENVIRONMENT_FROZEN), Err(CannotStart::NeedsEdit(why))) => {
                    needs_edit = true;
                    *why
                }
                (Some(ENVIRONMENT_FROZEN), _) => MARKED_FROZEN,
                (Some(deleting), _) => deleting,
                (None, Err(CannotStart::WouldEnd)) => MARKED_WOULD_END,
            };
            mixed |= reason.is_some_and(|previous| previous != why);
            reason = Some(why);
        }
        if starting {
            return Some(MARKED_STARTING);
        }
        if mixed {
            return Some(if needs_edit {
                MIXED_REFUSALS
            } else {
                NONE_CAN_START
            });
        }
        Some(reason.unwrap_or(NONE_CAN_START))
    }
}

// ---- What the list keeps ---------------------------------------------------------------------------------------------

/// The bulk work of one UI session: the accepted batches and the open bulk question. Kept in the list's per-UI-session
/// state, so a reset drops the queues as it drops the operation store and the holds in it, and no completion is left
/// waiting on either.
#[derive(Default)]
pub(super) struct Bulk {
    batches: HashMap<u64, Batch>,
    /// The next batch's id: completions find their batch by it, and one that finished is never found again.
    next: u64,
    pub(super) question: Option<BulkQuestion>,
}

/// Both kinds of confirmation own the same marks. A second question must wait for the first to close.
pub(super) enum BulkQuestion {
    Lifecycle(Asked),
    Environment(AskedEnv),
}

/// One accepted batch.
struct Batch {
    /// [`super::marking::Marks::revision`] when the batch was accepted: a later choice keeps the batch from clearing.
    revision: u64,
    /// The marks to clear on completion. Refusals count. Dispatch can still drop a skipped row ([`Batch::keep_mark`]).
    targets: Vec<String>,
    /// Each host still busy with the batch, with its rows not sent yet, each held in the operation store. A host stays
    /// while its last request is in flight, with nothing left queued, and goes when that request settles.
    queues: HashMap<i64, VecDeque<Queued>>,
    /// For each host whose whole environment the batch deletes, every session that one Delete stands for, its sender
    /// included, and also one the list stopped showing before the answer. The others sent nothing, so this is how they
    /// learn that it was refused ([`SessionList::share_refusal`]).
    shared: HashMap<i64, Vec<String>>,
}

impl Batch {
    /// Give up the batch's claim to clear a skipped row. Marking it again here would undo a user's intervening
    /// unmark and count as a new marking choice, keeping the other rows marked too.
    fn keep_mark(&mut self, key: &str) {
        self.targets.retain(|target| target != key);
    }
}

/// One row a batch holds and sends in its host's turn. One queue serves every bulk lifecycle action, asked or not, so
/// each paces per host the same way, holds its rows the same way and clears the batch's marks the same way.
struct Queued {
    target: Target,
    /// The press that let the batch run: the bar's button, or the question's answer. A Replace counts "moved on" from
    /// it however late its turn comes ([`replace::start`]); nothing else reads it.
    mark: Mark,
}

/// A bulk question's targets as frozen when it was asked: one shared value, which the list keeps to reconcile against,
/// the prompt hands back to Confirm, and the question's body draws, so the three cannot drift apart.
type Targets = Rc<[Target]>;

/// The open bulk question, as the list checks it with the layer manager and rewords it.
pub(super) struct Asked {
    /// The prompt's handle: its layer for the layer manager, and the reword in place.
    open: prompt::Open<Targets>,
    action: Action,
    /// The question's frozen targets as last asked or reworded, shared with the prompt's value and its body
    /// ([`Targets`]). The prompt gives no way to read its value back, so the list keeps this handle to compare each
    /// listing against.
    targets: Targets,
    /// The window it is open in, which a reconciling settle (an observer, with no window) reaches it through.
    window: AnyWindowHandle,
}

/// Why a listed target left an open question while its session is still there.
enum Left {
    /// Its host now rules out plain Stop.
    Stop(Exclusion),
    /// Restart/Replace can't start it, or it is no longer the run that was listed: its row's line.
    Start(String),
}

impl Left {
    /// Say so on `target`'s row, which keeps its mark.
    fn explain(self, target: &Target, cx: &mut App) {
        match self {
            Self::Stop(reason) => reason.explain(target, cx),
            Self::Start(line) => leave_line(&target.key, target.work(), target.label(), &line, cx),
        }
    }
}

/// Refresh the original targets without widening consent. A filtered, cut or failed session listing
/// can't remove one, but a change to the host registry can rule out plain Stop independently, and a
/// Restart/Replace target leaves when its row no longer stands for what was listed ([`Target::refrozen`]).
/// Only the actual reword reports those exclusions. The observer just checks whether to schedule one.
fn reconciled(
    asked: &Asked,
    collections: &Collections,
    cx: &App,
) -> (Vec<Target>, Vec<(Target, Left)>) {
    let mut excluded = Vec::new();
    let targets = asked
        .targets
        .iter()
        .filter_map(|drawn| {
            let mut target = match collections.get::<SessionRow>(&drawn.key) {
                Some(row) => match drawn.refrozen(row, collections, cx) {
                    Ok(target) => target,
                    Err(line) => {
                        excluded.push((drawn.clone(), Left::Start(line)));
                        return None;
                    }
                },
                None if session::listing_proves_gone(collections, &drawn.key) => return None,
                None => {
                    let mut retained = drawn.clone();
                    refresh_retained_host(
                        &mut retained.host_name,
                        &drawn.key,
                        drawn.host,
                        drawn.retired,
                        collections,
                    );
                    retained
                }
            };
            // Host reachability is independent of the session listing. A retained
            // row must lose its whole-host offer too, or it would take the others with it.
            if let Some(asked) = &mut target.environment
                && asked.reconnected(collections)
            {
                asked.lane = Lane::Session;
                target.consequence = asked.bulk_lane_consequence();
            }
            if let Some(reason) = target.stop_exclusion(collections) {
                excluded.push((target, Left::Stop(reason)));
                return None;
            }
            Some(target)
        })
        .collect();
    (targets, excluded)
}

// ---- Starting ------------------------------------------------------------------------------------------------------

/// The marked bar's Stop's element id.
pub(super) const STOP_ID: &str = "session-marked-stop";

/// The marked bar's Stop's help, and its item's in a right press's marked menu.
pub(super) const STOP_HELP: &str = "Stop the marked sessions shown and close their terminal tabs. Skip sessions that need Stop and suspend.";

/// The marked bar's Delete's help, and its item's in a right press's marked menu.
pub(super) const DELETE_HELP: &str = "Delete the marked sessions currently shown";

/// The marked bar's Delete's element id.
pub(super) const DELETE_ID: &str = "session-marked-delete";

/// The marked bar's authority for one Stop or Delete. A store reset invalidates the whole snapshot even if the same
/// session keys appear in the next connection.
#[derive(PartialEq)]
pub(super) struct DrawnAction {
    store: EntityId,
    targets: Vec<DrawnTarget>,
}

/// A row refused when the bar drew stays out even if its environment reconnects before the press.
#[derive(PartialEq)]
struct DrawnTarget {
    target: Target,
    exclusion: Option<Exclusion>,
    /// Whether acting on this row asks first, with Skip session confirmations as this frame read it. It belongs to the
    /// press rather than to [`Target`]: a question already open rewords its targets as the store changes, and by then
    /// whether to ask has been settled.
    asks: bool,
}

/// Why a bulk action skips a row. Deletion rules out both actions. An unresolved host or a requirement
/// to suspend rules out plain Stop alone. Keep enough information for both row and collective advice.
#[derive(Clone, Copy, PartialEq)]
enum Exclusion {
    Deleting(Deleting),
    RequiresSuspend(ProviderUi),
    Unresolved(&'static str),
}

impl Exclusion {
    /// A previous Delete or Stop and suspend might still be running. Beside that outcome
    /// explain the exclusion without suggesting a second Stop.
    fn explain(self, target: &Target, cx: &mut App) {
        let (reason, beside_outcome) = match self {
            Self::Deleting(deleting) => {
                return leave_line(
                    &target.key,
                    target.work(),
                    target.label(),
                    deleting.help,
                    cx,
                );
            }
            Self::RequiresSuspend(ui) => (
                ui.bulk_stop_skipped().to_owned(),
                "Bulk Stop skips sessions that require Stop and suspend.",
            ),
            Self::Unresolved(why) => (
                format!("skipped — {why}"),
                "Bulk Stop skipped this session because Farhelm can't verify its host.",
            ),
        };
        if let Some(operations) = session::current_operations(cx) {
            operations.update(cx, |operations, cx| {
                operations.skipped(
                    &OpKey::session(&target.key),
                    Work::Stop,
                    HostText::from_host(reason),
                    beside_outcome.to_owned(),
                    cx,
                )
            });
        }
    }
}

impl Target {
    /// Check the registry by captured host id. A filter can hide a queued session without cancelling its Stop,
    /// but a missing host leaves us unable to tell whether plain Stop is safe.
    fn stop_exclusion(&self, collections: &Collections) -> Option<Exclusion> {
        if !matches!(self.guard, Guard::Stop(_)) {
            return None;
        }
        if let Some(deleting) = deleting_on_host(self.host, collections) {
            return Some(Exclusion::Deleting(deleting));
        }
        match stop_disposition(self.host, collections) {
            StopDisposition::Plain => None,
            StopDisposition::StopAndSuspend(env) => Some(Exclusion::RequiresSuspend(env.ui)),
            StopDisposition::Unresolved(reason) => Some(Exclusion::Unresolved(reason)),
        }
    }
}

/// A single question protects every target, even if the session with the unfinished
/// form doesn't itself require confirmation. Use the eligible rows from this frame.
/// The answers affect where focus returns, never what the press authorizes.
fn discards_work<'a>(targets: impl Iterator<Item = (&'a Target, bool)>, cx: &App) -> bool {
    let mut unsent = false;
    for (target, asks) in targets {
        if asks {
            return false;
        }
        // Only commands that remove the session strand its prompt as well.
        unsent |= match target.guard {
            Guard::Delete(_)
            | Guard::Start(Start {
                how: How::Replace(_),
                ..
            }) => crate::drafts::unfinished_session(&target.key, cx),
            Guard::Stop(_)
            | Guard::Start(Start {
                how: How::Restart { .. },
                ..
            }) => crate::drafts::has_unsent_answers(&target.key, cx),
        };
    }
    unsent
}

impl DrawnAction {
    /// Only included rows can lose a draft or require a question before Stop or Delete.
    pub(super) fn discards_work(&self, cx: &App) -> bool {
        discards_work(
            self.targets
                .iter()
                .filter(|row| row.exclusion.is_none())
                .map(|row| (&row.target, row.asks)),
            cx,
        )
    }

    /// Capture the guards, the environment lanes and whether each row asks from the store that supplied this frame.
    pub(super) fn capture(
        action: Lifecycle,
        shown: &[String],
        store: EntityId,
        collections: &Collections,
        cx: &App,
    ) -> Self {
        let skips_questions = menu::skips_questions(collections);
        let targets = shown
            .iter()
            .filter_map(|key| {
                let row = collections.get::<SessionRow>(key)?;
                // Retired sessions offer Delete only and keep their marks when a Stop finishes.
                (action == Lifecycle::Delete || !retired::is(row)).then(|| {
                    let target =
                        Target::of(action, key, row, collections, super::seen::pending(row, cx));
                    let exclusion = match action {
                        Lifecycle::Stop => target.stop_exclusion(collections),
                        Lifecycle::Delete => Environment::of(row, collections)
                            .and_then(Environment::deleting)
                            .map(Exclusion::Deleting),
                    };
                    let asks = match action {
                        Lifecycle::Stop => stop::asks(row, skips_questions),
                        Lifecycle::Delete => delete::asks_row(
                            row,
                            target.environment.is_some(),
                            skips_questions,
                            delete::Asks::AliveOrInterrupted,
                        ),
                    };
                    DrawnTarget {
                        target,
                        exclusion,
                        asks,
                    }
                })
            })
            .collect();
        Self { store, targets }
    }

    /// Both controls stay enabled for one eligible target. When no press is possible, the help has to
    /// explain the exclusions without relying on the lines a press would leave.
    pub(super) fn unavailable(&self) -> Option<String> {
        let mut reason = None;
        let mut deleting = Vec::new();
        for target in &self.targets {
            let why = match target.exclusion? {
                Exclusion::Deleting(phase) => {
                    deleting.push((target.target.host, phase.ui, phase.failed));
                    continue;
                }
                Exclusion::RequiresSuspend(ui) => ui.bulk_stop_exclusion(),
                Exclusion::Unresolved(_) => BULK_STOP_UNRESOLVED,
            };
            reason = Some(match reason {
                Some(previous) if previous != why => MIXED_STOP_EXCLUSIONS,
                _ => why,
            });
        }
        match (reason, deleting.is_empty()) {
            (reason, true) => reason.map(str::to_owned),
            (Some(_), false) => Some(MIXED_STOP_EXCLUSIONS.to_owned()),
            (None, false) => Some(environment_ui::bulk_deleting_unavailable(
                self.targets.len(),
                deleting.into_iter(),
            )),
        }
    }
}

impl SessionList {
    /// Whether the list as a whole shows no session now: Hosts is open in its place, or `collections` hold no listing
    /// the helm could read. No mark counts then, however the sessions themselves are doing (R-PTEYX).
    pub(super) fn list_out_of_sight(&mut self, collections: &Collections, cx: &App) -> bool {
        self.current.current(cx).hosts_shown || !listing_read(collections)
    }

    /// The marked sessions the last frame showed that the list still shows, by `collections` as they are now. A push
    /// can take a row away before the next frame does, and so can the switch to Hosts. The helm can also carry the open
    /// session outside the order it serves for the current query, so a row in the store is not yet a row in the list.
    pub(super) fn shown_now(&mut self, collections: &Collections, cx: &App) -> Vec<String> {
        if self.list_out_of_sight(collections, cx) {
            return Vec::new();
        }
        let Some(meta) = collections.meta(Collection::Sessions) else {
            return Vec::new();
        };
        let listed: HashSet<&String> = meta.order.iter().collect();
        self.marking
            .shown()
            .iter()
            .filter(|key| listed.contains(key))
            .cloned()
            .collect()
    }

    /// Use the presented bar's targets and consent to ask or run at once: the batch asks when any row it would act on
    /// asked in that frame ([`DrawnTarget`]'s `asks`), and a row left out of it, then or now, has no say. A row
    /// unmarked since that frame is left out without a line ([`marking::still_marked`]), since the user took it back,
    /// and so is one the list no longer shows.
    /// A reset invalidates the press, and a second press queued behind a question leaves that question in charge.
    /// The question returns focus to what held it when it opened ([`ask_bulk`](SessionList::ask_bulk)), so a marked
    /// menu that asks closes itself first.
    pub(super) fn bulk_lifecycle(
        &mut self,
        action: Lifecycle,
        drawn: &DrawnAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mark = Mark::take(cx);
        let Some(store) = session::current_store(cx) else {
            return;
        };
        if self.bulk_question_open(window, cx) || store.entity_id() != drawn.store {
            return;
        }
        let shown = self.shown_now(store.read(cx).collections(), cx);
        let marks = &self.current.current(cx).marks;
        let marked: Vec<&DrawnTarget> = drawn
            .targets
            .iter()
            .filter(|row| marking::still_marked(&row.target.key, &shown, marks))
            .collect();
        // Prefer current advice but never add a row the presented frame excluded.
        let mut targets = Vec::with_capacity(marked.len());
        let mut asks = false;
        for row in marked {
            let target = &row.target;
            let refusal = match action {
                Lifecycle::Stop => target.stop_exclusion(store.read(cx).collections()),
                Lifecycle::Delete => super::environment::of_key(&target.key, cx)
                    .and_then(Environment::deleting)
                    .map(Exclusion::Deleting),
            };
            if let Some(reason) = refusal.or(row.exclusion) {
                reason.explain(target, cx);
            } else {
                asks |= row.asks;
                targets.push(target.clone());
            }
        }
        if targets.is_empty() {
            return;
        }
        if asks {
            self.ask_bulk(Action::Lifecycle(action), targets.into(), &mark, window, cx);
        } else {
            self.run_batch(targets, Vec::new(), mark, window, cx);
        }
    }

    /// Ask the bulk question about `targets` under `mark`, the press that chose the action. Cancel, Close and Escape
    /// return focus to what held it when the question opened (R-0Q647, R-DK175; the module docs, "Focus"), and one
    /// whose opener went while the question was open leaves focus to the coordinator's recovery, which sends it to the
    /// open session's terminal.
    ///
    /// The question is a choice of its own: a batch accepted earlier must not clear the marks it asks about.
    fn ask_bulk(
        &mut self,
        action: Action,
        targets: Targets,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asked = question(action, targets.clone());
        let list = cx.weak_entity();
        let open = prompt::ask_rewordable(
            asked,
            None,
            mark,
            move |targets, window, cx| {
                let _ = list.update(cx, |list, cx| {
                    list.confirm_bulk(action, targets, window, cx)
                });
            },
            window,
            cx,
        );
        let Some(open) = open else {
            return;
        };
        let check_hosts = targets.iter().any(Target::whole);
        let current = self.current.current(cx);
        current.bulk.question = Some(BulkQuestion::Lifecycle(Asked {
            open,
            action,
            targets,
            window: window.window_handle(),
        }));
        current.marks.touch();
        // The registry update may have beaten the click on the old bar.
        if check_hosts {
            self.reconcile_bulk_question(cx);
        }
    }

    /// The bulk question is open: checked with the layer manager, so a question closed some other way (Cancel, Escape)
    /// is forgotten here.
    pub(super) fn bulk_question_open(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let bulk = &mut self.current.current(cx).bulk;
        if bulk.question.as_ref().is_some_and(|question| {
            let layer = match question {
                BulkQuestion::Lifecycle(asked) => asked.open.layer(),
                BulkQuestion::Environment(asked) => asked.open.layer(),
            };
            !layers::is_open(layer, window, cx)
        }) {
            bulk.question = None;
        }
        bulk.question.is_some()
    }

    /// The bulk question about `targets` was confirmed: move focus to "N marked", then run the targets still shown and
    /// still marked (an answer may lose a target, never gain one).
    ///
    /// An answer can beat a reword. A Restart/Replace target that the reword would have dropped,
    /// or whose draft loss the question didn't cover, gets a line here and keeps its mark.
    /// [`Target::changed_since_press`] would catch a changed run at dispatch but say it changed while queued.
    /// It doesn't check the environment, so a suspension alone would go unnoticed by that check.
    ///
    /// A target the list only stopped showing is dropped without a line, since it has no row to carry one. A notice then
    /// says how many were skipped ([`report_skipped`]), leaving out those that a whole-environment Delete sent for a
    /// listed session takes along. It comes after the batch is admitted, since only then is it known which Deletes go.
    fn confirm_bulk(
        &mut self,
        action: Action,
        targets: Targets,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mark = Mark::take(cx);
        self.current.current(cx).bulk.question = None;
        let mut admitted = Vec::with_capacity(targets.len());
        let mut hidden = Vec::new();
        if let Some(store) = session::current_store(cx) {
            let shown = self.shown_now(store.read(cx).collections(), cx);
            for target in targets.iter() {
                let collections = store.read(cx).collections();
                let marks = &self.current.current(cx).marks;
                if !marking::still_marked(&target.key, &shown, marks) {
                    if marking::hidden(&target.key, &shown, marks, collections) {
                        hidden.push(target.clone());
                    }
                    continue;
                }
                let left = collections
                    .get::<SessionRow>(&target.key)
                    .and_then(|row| target.refrozen(row, collections, cx).err());
                match left {
                    Some(line) => Left::Start(line).explain(target, cx),
                    None if target.unwarned_draft(cx) => {
                        Left::Start(CHANGED_WHILE_ASKING.to_owned()).explain(target, cx)
                    }
                    None => admitted.push(target.clone()),
                }
            }
        }
        // Before the batch runs: a batch that finishes at once hands focus on from the count as the bar goes.
        let count = self.marking.count_focus().clone();
        focus::focus_control(&count, &mark, window, cx);
        let skipped = self.run_batch(admitted, hidden, mark, window, cx);
        report_skipped(action.label(), skipped, cx);
    }

    // ---- Running -----------------------------------------------------------------------------------------------------

    /// Accept `targets` as one batch: give each refused target its not-started line, hold the rest in the operation
    /// store and queue them by host, and send each host's first. Of the targets that get one environment's
    /// whole-environment Delete, only the first held is queued; the rest send nothing of their own, since that one
    /// Delete destroys them with everything else in it. The batch still clears their marks, and a refusal of that Delete
    /// goes on all their rows ([`Batch::shared`]). `mark` is the press or the answer that let the batch run
    /// ([`Queued::mark`]).
    ///
    /// `hidden` are targets the answer covered but the list no longer shows. They get no request, no hold and no place
    /// in the batch, so they keep their marks. One whose environment the batch deletes whole goes with it all the same,
    /// so it is among the sessions a refusal of that Delete reaches. Returns how many of the others there are: sessions
    /// that were to be acted on and to which nothing happens.
    fn run_batch(
        &mut self,
        targets: Vec<Target>,
        hidden: Vec<Target>,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let mut hosts: Vec<i64> = Vec::new();
        let mut queues: HashMap<i64, VecDeque<Queued>> = HashMap::new();
        let mut wholes: HashSet<i64> = HashSet::new();
        let mut shared: HashMap<i64, Vec<String>> = HashMap::new();
        let mut keys = Vec::with_capacity(targets.len());
        for target in targets {
            if target.exclude_stop(cx) {
                continue;
            }
            keys.push(target.key.clone());
            let host = target.host;
            if target.whole() {
                shared.entry(host).or_default().push(target.key.clone());
                if wholes.contains(&host) {
                    continue;
                }
            }
            let held =
                !menu::refused(&target.key, cx) && hold(&target.key, target.work(), cx).is_ok();
            if !held {
                not_started(&target.key, target.work(), target.label(), cx);
                continue;
            }
            if target.whole() {
                wholes.insert(host);
            }
            if !queues.contains_key(&host) {
                hosts.push(host);
            }
            queues
                .entry(host)
                .or_default()
                .push_back(Queued { target, mark });
        }
        let mut skipped = 0;
        for target in hidden {
            if target.whole() && wholes.contains(&target.host) {
                shared.entry(target.host).or_default().push(target.key);
            } else {
                skipped += 1;
            }
        }
        let id = self.accept_batch(keys, queues, shared, cx);
        for host in hosts {
            self.advance(id, host, window, cx);
        }
        skipped
    }

    /// Each environment request represents a whole host. Its empty queue tracks just the outstanding reply.
    pub(super) fn accept_environments(
        &mut self,
        keys: Vec<String>,
        hosts: impl Iterator<Item = i64>,
        cx: &mut Context<Self>,
    ) -> u64 {
        self.accept_batch(
            keys,
            hosts.map(|host| (host, VecDeque::new())).collect(),
            HashMap::new(),
            cx,
        )
    }

    /// Freeze the marking revision once for the batch, even if all its hosts refused locally.
    fn accept_batch(
        &mut self,
        keys: Vec<String>,
        queues: HashMap<i64, VecDeque<Queued>>,
        shared: HashMap<i64, Vec<String>>,
        cx: &mut Context<Self>,
    ) -> u64 {
        let empty = queues.is_empty();
        let current = self.current.current(cx);
        let id = current.bulk.next;
        current.bulk.next += 1;
        current.bulk.batches.insert(
            id,
            Batch {
                revision: current.marks.revision(),
                targets: keys,
                queues,
                shared,
            },
        );
        if empty {
            self.finish_batch(id, cx);
        }
        id
    }

    /// Only the last host's reply can clear the batch's marks.
    pub(super) fn host_finished(&mut self, id: u64, host: i64, cx: &mut Context<Self>) {
        if let Some(batch) = self.current.current(cx).bulk.batches.get_mut(&id) {
            batch.queues.remove(&host);
            if batch.queues.is_empty() {
                self.finish_batch(id, cx);
            }
        }
    }

    /// Send batch `id`'s next row on `host`: end its hold and send its request in the hold's place, or, for one refused
    /// by now, give it its not-started line and go on, until one is sent or the host has none left; the sent one's
    /// settling calls this again. The batch finishes once no host is left.
    fn advance(&mut self, id: u64, host: i64, window: &mut Window, cx: &mut Context<Self>) {
        loop {
            let Some(batch) = self.current.current(cx).bulk.batches.get_mut(&id) else {
                return;
            };
            let Some(queue) = batch.queues.get_mut(&host) else {
                return;
            };
            let Some(Queued { target, mark }) = queue.pop_front() else {
                self.host_finished(id, host, cx);
                return;
            };
            // The release and the start below (or the not-started line) happen in this one update, which no frame
            // and no observer runs inside, so nothing ever sees the row free between its hold and its request.
            release(&target.key, cx);
            if target.exclude_stop(cx) {
                batch.keep_mark(&target.key);
                continue;
            }
            // The hold refused everything else on the row, so this finds the row as admission left it; checked all the
            // same, since a refusal here must leave a line rather than a request.
            if menu::refused(&target.key, cx) {
                not_started(&target.key, target.work(), target.label(), cx);
                continue;
            }
            if target.changed_since_press(cx) {
                batch.keep_mark(&target.key);
                leave_line(
                    &target.key,
                    target.work(),
                    target.label(),
                    CHANGED_WHILE_WAITING,
                    cx,
                );
                continue;
            }
            if target.waits_for_host_change(cx) {
                continue;
            }
            let (list, handle) = (cx.weak_entity(), window.window_handle());
            let sender = target.whole().then(|| target.key.clone());
            if let Some(sender) = &sender {
                self.forget_shared_lines(id, host, sender, cx);
            }
            let next = move |carries_on: bool, cx: &mut App| {
                // A window that has gone takes its queues with it.
                let _ = handle.update(cx, |_, window, cx| {
                    list.update(cx, |list, cx| {
                        if let Some(sender) = &sender {
                            list.share_refusal(id, host, sender, cx);
                        }
                        if carries_on {
                            list.give_up_on_host(id, host, cx);
                        }
                        list.advance(id, host, window, cx)
                    })
                });
            };
            match target.start(mark, next, handle, cx) {
                Ok(()) => return,
                Err(NotStarted::Busy(_)) => {
                    not_started(&target.key, target.work(), target.label(), cx)
                }
                // Inert, or a key no helm serves (logged where it was built): nothing to show on a row.
                Err(NotStarted::Retired | NotStarted::Path(_)) => {}
            }
        }
    }

    /// The sessions besides `sender` that batch `id`'s whole-environment Delete on `host` stands for
    /// ([`Batch::shared`]).
    fn sharers(&mut self, id: u64, host: i64, sender: &str, cx: &mut Context<Self>) -> Vec<String> {
        let batches = &self.current.current(cx).bulk.batches;
        let shared = batches.get(&id).and_then(|batch| batch.shared.get(&host));
        shared
            .into_iter()
            .flatten()
            .filter(|key| *key != sender)
            .cloned()
            .collect()
    }

    /// `sender`'s whole-environment Delete is about to go out for batch `id` on `host`: clear the last line of every
    /// other session it stands for, as the operation store clears the sender's when the request starts. Nothing is held
    /// for the others, so the refusal of an earlier attempt would stand on their rows while this Delete runs, and stay
    /// after a timeout, where the Delete carries on and no row may invite another (R-P529B). So would the not-started
    /// line of a busy session listed before `sender`, whose Delete goes out after all.
    fn forget_shared_lines(&mut self, id: u64, host: i64, sender: &str, cx: &mut Context<Self>) {
        let sharers = self.sharers(id, host, sender, cx);
        if let Some(operations) = session::current_operations(cx) {
            operations.update(cx, |operations, cx| {
                for key in &sharers {
                    operations.forget(&OpKey::session(key), cx);
                }
            });
        }
    }

    /// The whole-environment Delete `sender` sent for batch `id` on `host` has settled. If it left its refusal on
    /// `sender`'s row, put the same words on the rows of the other sessions it stood for. Their marks clear with the
    /// batch, so without a line of their own they would look as if nothing had been asked of them (R-87FAP).
    ///
    /// Nothing is classified a second time here: a success, a session already gone and a timeout whose Delete carries on
    /// leave no line on `sender` ([`super::environment_delete`]'s "Settling"), and so none on the others. A session with
    /// other work in flight gets the line too, as in [`not_started`], since its Delete still failed once that work ends.
    fn share_refusal(&mut self, id: u64, host: i64, sender: &str, cx: &mut Context<Self>) {
        let sharers = self.sharers(id, host, sender, cx);
        let Some(refusal) =
            outcome::current_line(sender, cx).filter(|line| line.work == Work::EnvironmentDelete)
        else {
            return;
        };
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        operations.update(cx, |operations, cx| {
            for key in &sharers {
                let (key, words) = (OpKey::session(key), refusal.message.clone());
                operations.note(&key, refusal.work, words, cx);
            }
        });
    }

    /// Batch `id`'s request on `host` met the helm's 504 at its bound, an environment Delete still running there: end
    /// the hold of every row the host still has queued and leave each the line that says why it was not sent
    /// ([`AFTER_CARRIES_ON`]), so nothing more goes into an environment whose Farhelm is still busy with the first
    /// (decided by the GPUI migration's orchestrator on 2026-11-16, in place of the old app's waiting). The host's queue
    /// is left empty, for [`Self::advance`] to finish.
    fn give_up_on_host(&mut self, id: u64, host: i64, cx: &mut Context<Self>) {
        let Some(queue) = self
            .current
            .current(cx)
            .bulk
            .batches
            .get_mut(&id)
            .and_then(|batch| batch.queues.get_mut(&host))
        else {
            return;
        };
        let queued = std::mem::take(queue);
        for Queued { target, .. } in queued {
            release(&target.key, cx);
            leave_line(
                &target.key,
                target.work(),
                target.label(),
                AFTER_CARRIES_ON,
                cx,
            );
        }
    }

    /// Batch `id` has nothing left in flight or queued: forget it, clear its own targets unless a marking choice came
    /// since it was accepted, and settle, since its Deletes may have been what held the automatic selection back.
    fn finish_batch(&mut self, id: u64, cx: &mut Context<Self>) {
        let current = self.current.current(cx);
        let Some(batch) = current.bulk.batches.remove(&id) else {
            return;
        };
        if current.marks.revision() == batch.revision {
            current
                .marks
                .prune(|key| batch.targets.iter().any(|target| target == key));
            cx.notify();
        }
        self.settle(cx);
    }

    // ---- Restart/Replace ---------------------------------------------------------------------------------------------

    /// The bar's Restart/Replace was pressed: start the targets the presented bar drew ([`DrawnStart`]) as one batch,
    /// after one question about all of them if any target asks ([`StartTarget::asks`], R-4B1FS).
    /// A reset invalidates the press, and a bulk question still open leaves it in charge, as for
    /// Stop and Delete. A row whose Restart or Replace is already held or in flight (an earlier press, a double click)
    /// is left alone without a line, since it is starting already, and so is a row unmarked or gone from the list since
    /// the bar drew, as for Stop and Delete. A row that cannot start now keeps its mark and gets a line naming its
    /// frozen or deleting environment, a needed launch edit, or a Replace that would end an agent that may still run.
    /// None of these has a say in whether to ask. The rest go to [`Self::run_batch`], now or once the question is
    /// confirmed, whose admission refuses a busy row and whose turns refuse a changed row or a start while a host
    /// change is in flight.
    ///
    /// When the button itself holds focus (a press from the keyboard), focus moves to "N marked" before an unasked
    /// batch runs, as a confirmed bulk question's does: the button goes from the bar as soon as a restarted session
    /// lists as running, which would otherwise drop keyboard focus partway. A click that left focus elsewhere (on macOS
    /// a click need not focus the button, so the open session's terminal may still hold it) leaves focus where it is.
    pub(super) fn bulk_start(
        &mut self,
        drawn: &DrawnStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mark = Mark::take(cx);
        let Some(store) = session::current_store(cx) else {
            return;
        };
        if self.bulk_question_open(window, cx) || store.entity_id() != drawn.store {
            return;
        }
        let shown = self.shown_now(store.read(cx).collections(), cx);
        let marks = &self.current.current(cx).marks;
        let marked: Vec<&StartTarget> = drawn
            .targets
            .iter()
            .filter(|target| marking::still_marked(&target.key, &shown, marks))
            .collect();
        let mut targets = Vec::with_capacity(marked.len());
        let mut asks = false;
        for row in marked {
            let key = &row.key;
            if row.excluded(cx) {
                continue;
            }
            // The live registry can still rule a row out, but it can't add one to the batch the user saw.
            // Prefer current advice when both exclude it. Deletion may have started since suspension.
            let refusal = super::environment::of_key(key, cx)
                .and_then(start_refusal)
                .or(row.environment_refusal);
            match (&row.target, refusal) {
                (Ok(target), None) => {
                    asks |= row.asks;
                    targets.push(target.clone());
                }
                (Ok(target), Some(refusal)) => {
                    leave_line(key, target.work(), target.label(), refusal, cx)
                }
                (Err(cannot), refusal) => leave_line(
                    key,
                    Work::Replace,
                    How::REPLACE,
                    &cannot_start(refusal, *cannot),
                    cx,
                ),
            }
        }
        if targets.is_empty() {
            return;
        }
        if asks {
            self.ask_bulk(Action::Start, targets.into(), &mark, window, cx);
            return;
        }
        if self.marking.start_focus().is_focused(window) {
            let count = self.marking.count_focus().clone();
            focus::focus_control(&count, &mark, window, cx);
        }
        self.run_batch(targets, Vec::new(), mark, window, cx);
    }

    // ---- Rewording -----------------------------------------------------------------------------------------------------

    /// Check store pushes, pending read marks and local drafts. A refused mark can change the
    /// status without a push, and a draft can appear without one.
    /// The deferred reword compares again after dispatch, before changing the question.
    pub(super) fn reconcile_bulk_question(&mut self, cx: &mut Context<Self>) {
        let Some(store) = session::current_store(cx) else {
            return;
        };
        let Some(question) = &self.current.current(cx).bulk.question else {
            return;
        };
        let collections = store.read(cx).collections();
        let window = match question {
            BulkQuestion::Lifecycle(asked) => {
                if *asked.targets == *reconciled(asked, collections, cx).0 {
                    return;
                }
                asked.window
            }
            BulkQuestion::Environment(asked) => {
                if !asked.changed(collections, cx) {
                    return;
                }
                asked.window
            }
        };
        let list = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                list.update(cx, |list, cx| list.reword_bulk_question(window, cx))
            });
        });
    }

    /// Reword the open bulk question in place to the targets the store gives now, or close it when no target is left.
    /// Done afresh from the store as it is when it runs, so several changes before it ran reword once; a question
    /// closed meanwhile is only forgotten.
    ///
    /// The prompt refuses a reword once the question has closed, and while an answer that can fail has an attempt in
    /// flight. The bulk question has no such answer, so today a refusal means it closed; one refused while still open
    /// stays tracked with the targets it last drew, so the bar's Stop and Delete keep refusing to ask a second question
    /// over it, and a later listing tries the reword again.
    fn reword_bulk_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.bulk_question_open(window, cx) {
            return;
        }
        let Some(store) = session::current_store(cx) else {
            return;
        };
        let asked = match self.current.current(cx).bulk.question.take() {
            None => return,
            Some(BulkQuestion::Lifecycle(asked)) => asked,
            Some(BulkQuestion::Environment(asked)) => {
                let kept = asked.reword(window, cx);
                self.current.current(cx).bulk.question = kept.map(BulkQuestion::Environment);
                return;
            }
        };
        let (targets, excluded) = reconciled(&asked, store.read(cx).collections(), cx);
        for (target, reason) in excluded {
            reason.explain(&target, cx);
        }
        if *asked.targets == *targets {
            self.current.current(cx).bulk.question = Some(BulkQuestion::Lifecycle(asked));
            return;
        }
        if targets.is_empty() {
            layers::close(asked.open.layer(), window, cx);
            return;
        }
        let targets: Targets = targets.into();
        let reworded = asked
            .open
            .reword(question(asked.action, targets.clone()), window, cx);
        let kept = if reworded {
            Some(Asked { targets, ..asked })
        } else {
            layers::is_open(asked.open.layer(), window, cx).then_some(asked)
        };
        self.current.current(cx).bulk.question = kept.map(BulkQuestion::Lifecycle);
    }
}

// ---- The question --------------------------------------------------------------------------------------------------

/// The bulk question's width: the old `.bulk-delete-dialog`'s 620 pixels, so a long host name or consequence wraps
/// less.
pub(super) const QUESTION_WIDTH: f32 = 620.;

/// The bulk question's words besides its rows: the old `DialogCopy`.
struct Words {
    /// The question's title.
    title: String,
    /// The confirming answer's label.
    answer: String,
    /// The confirming answer's hover help.
    help: String,
}

/// Even a bulk question can have just one target left after a reword.
fn session_noun(count: usize) -> &'static str {
    if count == 1 { "session" } else { "sessions" }
}

/// Recompute all three labels from the remaining targets. Count only whole-environment
/// Deletes (R-FMMJV), even when the question lists every session we know of on a host.
/// Restart/Replace counts each action separately because only its Replaces end anything for good.
fn words(action: Action, targets: &[Target]) -> Words {
    if targets.iter().any(Target::whole) {
        let whole = environment_ui::bulk_whole_delete_words(
            targets.len(),
            targets
                .iter()
                .filter(|target| target.whole())
                .filter_map(|target| target.environment.as_ref())
                .map(|asked| (asked.host, asked.ui)),
        );
        return Words {
            title: whole.title,
            answer: whole.answer,
            help: whole.help,
        };
    }
    let verb = match action {
        Action::Lifecycle(action) => action.label(),
        Action::Start => {
            let restarts = targets
                .iter()
                .filter(|target| target.work() == Work::Restart)
                .count();
            match (restarts, targets.len() - restarts) {
                (0, _) => How::REPLACE,
                (_, 0) => How::RESTART,
                (restarts, replaces) => {
                    return Words {
                        title: format!(
                            "Restart {restarts} {} and replace {replaces}?",
                            session_noun(restarts)
                        ),
                        answer: "Restart and replace sessions".to_owned(),
                        help: "Restart and replace the listed sessions".to_owned(),
                    };
                }
            }
        }
    };
    let noun = session_noun(targets.len());
    let help = if targets.iter().any(|target| target.environment.is_some()) {
        environment_ui::BULK_DELETE_HELP.to_owned()
    } else {
        format!("{verb} the listed sessions")
    };
    Words {
        title: format!("{verb} {} {noun}?", targets.len()),
        answer: format!("{verb} {noun}"),
        help,
    }
}

/// What each target's row says the action does to it, in the targets' order. Of the sessions one whole-environment
/// Delete takes, the first carries the full warning and the others a short line that they go the same way. Repeating
/// the warning would bury which sessions these are, and leaving out their rows, as the old app did, asks for a yes to
/// deletions it never names.
fn consequences(targets: &[Target]) -> impl Iterator<Item = BulkStatement> {
    let mut warned = HashSet::new();
    targets.iter().map(move |target| {
        let statement = match &target.environment {
            Some(asked) if target.whole() && !warned.insert(target.host) => {
                BulkStatement::new(asked.ui.also_deleted_whole())
            }
            _ => target.consequence.clone(),
        };
        if target.deletes_interrupted {
            BulkStatement::new(format!("{} {}", statement.text(), delete::RESUME_LOSS))
        } else {
            statement
        }
    })
}

/// Recover (program may still run, tabs will close) from the row frozen for Delete or Replace.
/// [`DeleteGuard::for_session`] gives Unconditional only to a live or possibly live row with tabs.
/// [`DeleteGuard::warned_about_tabs`] would miss that case.
fn delete_risks(guard: DeleteGuard) -> (bool, bool) {
    match guard {
        DeleteGuard::Unconditional => (true, true),
        DeleteGuard::AgentEnded => (false, true),
        DeleteGuard::NoTabs => (true, false),
        DeleteGuard::NothingAlive => (false, false),
        DeleteGuard::FailedRun {
            refuse_if_tabs_open,
            ..
        } => (true, !refuse_if_tabs_open),
    }
}

/// What the user could lose even if the affected row is out of sight (R-MVW5B, R-FMMJV). Count
/// affected sessions separately for each risk. Restart keeps tabs and drafts even when a Replace
/// in the same batch loses both. An environment Delete covers all tabs and its row stays the same
/// when a second tab opens, so a count of individual tabs would go stale without a reword.
fn warnings(targets: &[Target]) -> Vec<String> {
    let mut lines = Vec::new();
    for lane in [Lane::Whole, Lane::Session] {
        let providers = targets
            .iter()
            .filter_map(|target| target.environment.as_ref())
            .filter(|asked| asked.lane == lane)
            .map(|asked| (asked.host, asked.ui));
        lines.extend(environment_ui::bulk_delete_warning(
            providers,
            lane == Lane::Whole,
        ));
    }

    // The guards freeze the row's answer to stop::shows_agent_ended. The status word can say Waiting
    // for Unknown, and an Error can outlive its process. Neither word tells us whether the program ended.
    let (mut running, mut tabs, mut drafts) = (0, 0, 0);
    for target in targets {
        let (may_run, has_tabs) = match target.guard {
            Guard::Stop(ref stop) => (!stop.refuse_if_agent_running, !stop.refuse_if_tabs_open),
            Guard::Delete(guard) => delete_risks(guard),
            Guard::Start(start) => {
                drafts += usize::from(start.loses_draft);
                match start.how {
                    How::Restart { .. } => (!start.ended, false),
                    How::Replace(guard) => delete_risks(guard),
                }
            }
        };
        running += usize::from(may_run);
        tabs += usize::from(has_tabs);
    }
    let interrupted = targets
        .iter()
        .filter(|target| target.deletes_interrupted)
        .count();
    if interrupted > 0 {
        lines.push(format!(
            "Deleting removes any way to resume {interrupted} interrupted {} in Farhelm.",
            session_noun(interrupted)
        ));
    }
    if running > 0 {
        lines.push(format!(
            "{running} {} may still be running.",
            session_noun(running)
        ));
    }
    if tabs > 0 {
        lines.push(format!(
            "Open terminal tabs in {tabs} {} will close.",
            session_noun(tabs)
        ));
    }
    if drafts > 0 {
        lines.push(format!(
            "Unsent drafts or message copies in {drafts} {} will be lost.",
            session_noun(drafts)
        ));
    }
    lines
}

/// Freeze the warnings and rows together on opening and on every reword. Even a session-lane Delete can
/// permanently discard a checkout, and in a batch that row can be out of sight. Either environment lane
/// therefore starts a bulk Delete on Cancel (R-4PAGG). Only the initial focus matters here (R-DAVT7).
/// The asker sets where closing returns focus ([`SessionList`]'s `ask_bulk`).
fn question(action: Action, targets: Targets) -> Question<Targets> {
    let environment_delete = targets.iter().any(|target| target.environment.is_some());
    let band = warnings(&targets);
    let Words {
        title,
        answer,
        help,
    } = words(action, &targets);
    let mut confirm = Answer::new(answer, HoverHelp::tooltip(help), Tier::Danger);
    if targets.iter().any(Target::whole) {
        // The store observer defers its reword. Veto the entire old answer in
        // that gap so it neither clears marks nor starts the unaffected rows.
        let shown = targets.clone();
        confirm = confirm.disabled_while(move |cx| {
            let store = session::current_store(cx)?;
            let collections = store.read(cx).collections();
            shown
                .iter()
                .filter_map(|target| target.environment.as_ref())
                .any(|asked| asked.reconnected(collections))
                .then_some("The connection is back. Review what will be deleted.")
        });
    }
    let question = Question::new(title, confirm, targets)
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Cancel: keep the marked sessions"),
            Tier::Neutral,
        ))
        .keeps_focus_on_empty_click()
        .width(px(QUESTION_WIDTH))
        .top_band(band)
        .scroll_stop("Sessions affected")
        .body(move |targets: &Targets, _, cx| {
            let targets = targets.clone();
            cx.new(|_| Rows { targets })
        });
    if environment_delete {
        question.starts_on_cancel()
    } else {
        question
    }
}

/// The bulk question's body: one row per target, as the question froze them.
struct Rows {
    targets: Targets,
}

impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let rows = self.targets.iter().zip(consequences(&self.targets));
        div()
            .flex()
            .flex_col()
            .children(rows.enumerate().map(|(index, (target, consequence))| {
                let key = &target.key;
                let id = |part: &str| SharedString::from(format!("bulk-target-{part}-{key}"));
                let status = target.status.line(id("status")).sentence(id("status"));
                let selector = format!("bulk-target-{key}");
                // `.bulk-delete-row`: 14 pixels above and below, ruled off from the row before it; the identity line
                // (status, then the title wrapping in what is left), the host under it, then what the action does.
                div()
                    .id(ElementId::Name(selector.clone().into()))
                    .debug_selector(move || selector.clone())
                    .py(px(14.))
                    .when(index > 0, |row| {
                        row.border_t_1()
                            .border_color(theme::color(palette.border_dim))
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(8.))
                            .min_w_0()
                            .child({
                                // The status cell's own id, for tests that read its words: the sentence inside it
                                // already takes `bulk-target-status-<key>`.
                                let selector = format!("bulk-target-word-{key}");
                                div()
                                    .id(ElementId::Name(selector.clone().into()))
                                    .debug_selector(move || selector)
                                    .flex_none()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(status)
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(HostSentence::new(id("title")).host(&target.title)),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .text_color(theme::color(palette.fg_2))
                            .child(
                                HostSentence::new(id("host"))
                                    .line(&Line::Sentence(target.host_name.clone())),
                            ),
                    )
                    // A sentence of the app's own words, so a test can read a row's whole consequence by its id: an
                    // environment row's says which of its two Deletes it gets.
                    .child(
                        div()
                            .mt(px(8.))
                            .child(HostSentence::new(id("consequence")).text(consequence.text())),
                    )
                    .when(target.managed, |row| {
                        // A sentence too, so a screen reader gets this warning like the one above it (R-R6TZG).
                        row.child(
                            div().mt(px(8.)).child(
                                HostSentence::new(id("managed-checkout"))
                                    .text(delete::MANAGED_CHECKOUT),
                            ),
                        )
                    })
                    .text_size(metrics::TEXT_MD)
            }))
    }
}
