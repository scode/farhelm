//! A session's plain Replace as the session list runs it: the question, the precondition the request carries, what the
//! row shows while it waits, and where the user ends up once the replacement exists.
//!
//! See R-FHFW5 and R-QK6P5 for what the Replace question can promise.
//! Ported from the old app's `replace_consequence` and `delete_guard`
//! (`status.rs`), the row's Replace question (`list/row.rs`), `do_replace` (`list/view.rs`) and `LaunchProgress`
//! (`launch_progress.rs`) at the reference commit. Here's the TLDR of the rules:
//!
//! - **Only copy a launch that's still offered.** A legacy launch or a retired agent requires editing in Replace
//!   with, even when confirmations are skipped ([`unavailable`]).
//! - **Individual Replace asks** unless Skip session confirmations applies ([`begin`], R-CR7XB).
//!   Drafts and local recovery copies belong to the old session. Warn even with Skip and keep that consent
//!   separate from YOLO.
//!   An individual Replace can deliberately start over a resumable session. A batch ([`super::bulk`]) has no such
//!   consent, so every request it sends carries the batch marker (R-M429Y), including a retry after a YOLO question.
//! - **Removal uses Delete's guard.** Freeze [`delete::guard`] from the row that supplied the question, or the
//!   row on screen at the click if the question was skipped. A row with no tabs gives the request a tab precondition
//!   even for a running agent (R-9BG71). Keep that guard through a YOLO retry. See R-5ET5A for refusal after creation.
//! - **No retry key.** The GUI writes no retry keys (R-B403W), so the request carries no `intent_key`. It sets
//!   `confirm_yolo` only when it is sent again after the user confirmed the YOLO question ([`super::replace_yolo`]): a
//!   host that asks before YOLO launches refuses a YOLO launch's Replace without it, and that refusal asks the
//!   question. It then also names the launch the question showed, and the helm refuses a source whose launch on its
//!   host has changed since (R-WCVME). Every other refusal shows on the row as described below.
//! - **A host change comes first.** Replace waits for one ([`menu::launch_wait`]).
//! - **A long wait says so.** After two seconds the row shows "Replacing on <host>… <n> s", the host by the name
//!   [`super::environment::host_name`] gives it and the whole seconds since the request went out, moved on once a
//!   second ([`super::outcome`]'s clock and its [`super::outcome::row_wait_line`], which a Restart shares); a quick
//!   reply adds nothing.
//! - **The replacement opens only where the source was open.** On success the replacement is selected only if the
//!   source is still the selected session when the reply lands, and its terminal takes focus only if the user has not
//!   moved on since the click (R-V4P1S); otherwise it just appears in the list. That the source is
//!   still selected when the reply lands, although the helm removed it first, is the selection rules' doing
//!   ([`super::selection`], "A Replace keeps its own source open until it answers"). A refusal shows as "Replace: <the
//!   helm's words>" on the row and in its menu, for as long as [`super::outcome`] says.
//! - **The source's Delete notice goes to the Delete notice band.** The reply's `delete_notice` (the source's Delete
//!   reporting, say, a checkout it could not archive) shows in the list's band ([`super::delete_notice`]), unprefixed,
//!   as the old app showed it and as an ordinary Delete's notice shows, beside any other Delete's notices, until the
//!   user dismisses the band. The source's row is gone by then, and the band is what outlives it.
//!
//! The question, the precondition, the command and the progress line are functions of a session's row, so the open
//! session's header (`session_pane/header.rs`) asks the same question and sends the same request, and so does the
//! interrupted card (`session_pane/card.rs`), inline and without the quoted title. Each names its [`Surface`], which
//! decides where a YOLO question for its Replace shows.

use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::session_requests::{CreateSessionBody, ReplaceSessionBody};
use farhelm_proto::ui_channel::SessionRow;
use farhelm_proto::{
    DeleteGuard, LaunchHarness, LaunchKind, SessionLaunch, SessionReplaceReply, SessionStatus,
};
use gpui::{AnyWindowHandle, App, Context, SharedString, Window};
use serde_json::json;

use super::bulk::BulkStatement;
use super::replace_yolo::{self, Surface};
use super::{SessionList, delete, delete_notice, menu, outcome, selection};
use crate::components::{HoverHelp, Tier};
use crate::focus::{self, Mark};
use crate::host_text::HostSentence;
use crate::operations::{Command, HelmMarker, NotStarted, OpKey, Outcome, Settled, Work};
use crate::prompt::{Answer, Question};
use crate::{local_state, session};

/// Why the old chat can still be read but must accept no new writing (R-DEXZZ).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReplaceLock {
    InFlight,
    TimedOut,
    /// The question itself controls when its Cancel buttons are available.
    YoloQuestion,
}

/// Plain Replace, Replace with and even a queued bulk Replace hold the same
/// session key. A host timeout releases that key before we know whether the
/// old session will survive. Follow the request through late settlement so
/// switching sessions or dismissing its waiting line cannot reopen the editor.
pub(crate) fn lock_state(key: &str, cx: &App) -> Option<ReplaceLock> {
    if in_flight(key, cx) {
        return Some(ReplaceLock::InFlight);
    }
    if replace_yolo::open(key, cx) {
        return Some(ReplaceLock::YoloQuestion);
    }
    session::current_operations(cx)?
        .read(cx)
        .waiting_for_replace(&OpKey::session(key))
        .then_some(ReplaceLock::TimedOut)
}

/// The first paragraph of Replace help explains what changes. The shared cleanup warning follows it.
pub(crate) fn menu_help(row: &SessionRow) -> &'static str {
    if row.info.launch.is_shell() {
        "Start a fresh shell with the same settings"
    } else if super::stop::is_plain_command(row) {
        "Start the command over with the same settings"
    } else {
        "Swap this session for a fresh conversation with the same settings"
    }
}

/// In the row and header questions the quoted session title follows this clause.
const SUCCESSOR: &str = "a fresh session with the same folder and settings takes its place:";

// ---- What a Replace of a row asks and sends --------------------------------------------------------------------------

/// What happens to the source's program, by its status. A live status says the program
/// is killed, an unknown one only that it may be, and an ended one claims no kill. A directly integrated agent's Error
/// counts as live until the listing shows its agent ended ([`super::stop::shows_agent_ended`]). Then name only the
/// failure, since cleanup can still be unconfirmed (R-CF6Z6). For a terminal, Error means the launch failed
/// but the program may have run (R-NDD3T). Warn about losing an agent's conversation even after a failed
/// launch, since the session may still be able to resume an earlier conversation. Farhelm tracks none
/// for shells or plain commands.
fn replaced_program(row: &SessionRow) -> String {
    if row.info.launch.is_shell() || super::stop::is_plain_command(row) {
        let program = super::stop::program_word(row);
        return match row.info.status {
            SessionStatus::Running | SessionStatus::Waiting | SessionStatus::Idle => {
                format!("still running — replacing stops the {program}")
            }
            SessionStatus::Unknown => {
                format!("status unknown — replacing stops the {program} if it is still running")
            }
            SessionStatus::Exited { .. } => {
                format!("the {program} exited, but replacing can stop background jobs")
            }
            SessionStatus::Interrupted => {
                format!("a host reboot or a Farhelm update ended the {program}")
            }
            SessionStatus::Error { .. } => format!("the {program}'s launch failed"),
        };
    }
    match row.info.status {
        SessionStatus::Running | SessionStatus::Waiting | SessionStatus::Idle => {
            "still running — replacing kills the agent and discards the conversation"
        }
        SessionStatus::Unknown => {
            "status is unknown — the agent may still be running and will be stopped, and the conversation will be \
             discarded"
        }
        SessionStatus::Exited { .. } => {
            "replacing discards the conversation and can stop background jobs"
        }
        SessionStatus::Interrupted => {
            "a host reboot or a Farhelm update ended the agent. Replacing discards the conversation"
        }
        SessionStatus::Error { .. }
            if super::stop::may_run_after_error(row) && super::stop::shows_agent_ended(row) =>
        {
            "the agent failed, but replacing still discards any conversation the session could resume"
        }
        SessionStatus::Error { .. } if super::stop::may_run_after_error(row) => {
            "the agent failed and may still be running — replacing kills it and discards any conversation the \
             session could resume"
        }
        SessionStatus::Error { .. } => {
            "the agent's launch failed, but replacing still discards any conversation the session could resume"
        }
    }.to_owned()
}

/// The question's consequence for `row`: its open tabs, its main program, then what takes its place, in the shape Delete's
/// consequence has.
pub(crate) fn consequence(row: &SessionRow) -> String {
    delete::with_tabs(
        "replacing",
        row.info.tabs.len(),
        &format!("{}; {SUCCESSOR}", replaced_program(row)),
    )
}

/// The interrupted card and bulk rows both omit the title after the warning. Make the replacement
/// explicit even for a shell whose process has already exited.
pub(super) fn bulk_consequence(row: &SessionRow) -> BulkStatement {
    BulkStatement::new(delete::with_tabs(
        "replacing",
        row.info.tabs.len(),
        &format!(
            "{}. A fresh session with the same folder and settings replaces this one.",
            replaced_program(row)
        ),
    ))
}

/// Replace with warns about what the source stands to lose and sends the Delete guard of that same row (R-2PHC8).
/// Even with nothing left to stop, warn if deleting the source takes away a working Restart action. The
/// replacement might reopen the same conversation if the user supplies its ID. Agreeing to lose Restart on
/// the source gives no permission to stop a program that starts after the press.
pub(crate) fn launcher_warning(row: &SessionRow) -> (Option<String>, DeleteGuard) {
    if delete::shows_nothing_alive(row) {
        let warning = super::restart::offered(row).then(|| {
            "Replacing deletes this session. You won't be able to use Restart on it to reopen this conversation.".to_owned()
        });
        return (warning, DeleteGuard::NothingAlive);
    }
    // The launcher lets the user edit the copy, so plain Replace's "same settings" would be wrong here.
    let warning = delete::with_tabs(
        "replacing",
        row.info.tabs.len(),
        &format!(
            "{}; the session launched here takes its place.",
            replaced_program(row)
        ),
    );
    (Some(warning), delete::guard(row))
}

/// What a confirmed Replace acts on: the source, by the key the helm files it under, the guard of the row the question
/// was drawn from, and the surface it was asked on, which decides where a YOLO question for it would show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Frozen {
    pub(crate) key: String,
    source: delete_notice::Source,
    pub(crate) guard: DeleteGuard,
    pub(crate) surface: Surface,
    /// One warning covers both the unsent draft and local recovery copies. Either can
    /// appear while the question is open, without any change to the host's guard.
    warned_about_draft: bool,
}

/// The row's Replace question for `row`, filed under `key`, asked on `surface` with `guard`: the consequence, then the
/// title quoted on a line of its own, as the old row's question had them. Its answer is "Confirm replace" in the danger
/// tier, and its Cancel says in its help what Cancel keeps, as the old row's did.
///
/// The interrupted card ([`Surface::Card`]) already identifies the session. Use [`bulk_consequence`]
/// there because it ends with a period instead of introducing a title. The inline question
/// cannot carry a rule for a click on empty space (R-K8WN2).
fn question(
    key: &str,
    row: &SessionRow,
    guard: DeleteGuard,
    surface: Surface,
    warned_about_draft: bool,
) -> Question<Frozen> {
    let source = delete_notice::Source::from_row(row);
    let title = source.title.clone();
    let mut question = Question::new(
        "Replace session",
        Answer::new(
            "Confirm replace",
            HoverHelp::tooltip("Replace this session now, as described"),
            Tier::Danger,
        ),
        Frozen {
            key: key.to_owned(),
            source,
            guard,
            surface,
            warned_about_draft,
        },
    )
    .cancel_answer(Answer::new(
        "Cancel",
        HoverHelp::tooltip("Cancel: keep this session as it is"),
        Tier::Neutral,
    ));
    if warned_about_draft {
        question = question.line(crate::drafts::DRAFT_LOSS_WARNING);
    }
    if surface == Surface::Card {
        return question.line(bulk_consequence(row).text());
    }
    let question = question.line(consequence(row));
    question
        .line(
            HostSentence::new(SharedString::from(format!("session-replace-title-{key}")))
                .text("\"")
                .host(&title)
                .text("\""),
        )
        .keeps_focus_on_empty_click()
}

/// What the user's answer to the YOLO question adds to the Replace that is then sent again.
///
/// Kept beside [`Sent`] because a question freezes the `Sent` of the refused Replace,
/// while these belong to one answer.
pub(super) enum YoloAnswer {
    /// Start the source's saved launch in YOLO mode, once or for good.
    AsShown {
        /// The launch the question showed, which is all this answer covers. The helm refuses any other.
        launch: Box<SessionLaunch>,
        /// The host's name, including any environment label, if the permanent answer saved the setting. If the
        /// Replace then fails, the session says that this setting changed all the same ([`say_yolo_allowed`]).
        yolo_allowed_on: Option<HostSentence>,
    },
    /// Start this guarded copy of the source instead.
    Guarded(Box<CreateSessionBody>),
}

/// Send the source's Delete guard and, for a batch, require that it still qualifies for Replace. An answer to the YOLO
/// question adds the user's consent and the launch it covers, or a new Guarded launch through `with` instead. All use
/// the same [`ReplaceSessionBody`].
///
/// `with` is always a copy of the listed row here (the launcher's Replace with builds its own body), so its presence
/// alone marks the settings as copied. The helm then remembers none of them (R-2ET33): the owning host listed them, and
/// a wrapper command among them would otherwise become the user's default on every host.
fn command(
    session: &str,
    guard: DeleteGuard,
    expected_agent_instance: Option<String>,
    bulk: bool,
    answer: Option<YoloAnswer>,
) -> Result<Command, PathError> {
    let (expected_launch, with) = match answer {
        None => (None, None),
        Some(YoloAnswer::AsShown { launch, .. }) => (Some(*launch), None),
        Some(YoloAnswer::Guarded(with)) => (None, Some(*with)),
    };
    let body = ReplaceSessionBody {
        expected_agent_instance,
        bulk,
        confirm_yolo: expected_launch.is_some(),
        expected_launch,
        settings_from_source: with.is_some(),
        with,
        only_if_nothing_alive: guard.only_if_nothing_alive(),
        only_if_agent_ended: guard.only_if_agent_ended(),
        refuse_if_tabs_open: guard.refuse_if_tabs_open(),
        failed_run: guard.failed_run(),
    };
    Ok(Command::new(
        Work::Replace,
        Method::Post,
        ApiPath::api(&["sessions", session, "replace"])?,
        Some(json!(body)),
        "POST /api/sessions/[session]/replace",
    ))
}

// ---- Starting a Replace ----------------------------------------------------------------------------------------------

impl SessionList {
    /// Replace `target`'s row at `mark`: place the question beside its menu button if the row is drawn, or center it.
    /// [`begin`] decides whether to send at once under R-CR7XB. The menu checks whether the live session
    /// accepts a new action.
    pub(crate) fn replace(
        &mut self,
        target: &menu::Actionable,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &target.key;
        if let Some(ask) = begin(
            key,
            &target.row,
            target.skips_questions,
            Surface::Row,
            window.window_handle(),
            cx,
        ) {
            self.ask_about_row(key, ask, mark, confirm, window, cx);
        }
    }
}

/// A saved agent choice or command declaration can outlive the ability to launch it. Only the choice matters here.
/// A command that happens to run the same program without declaring that agent can still be copied.
/// This leaves the session's terminals and other controls alone, unlike the old container model's Delete-only rule.
pub(crate) fn retired_agent(row: &SessionRow) -> Option<LaunchHarness> {
    row.info
        .launch
        .agent_type()
        .filter(|agent| agent.is_retired())
}

/// The same advice applies to a single session and to a selection spanning several retired agent types.
pub(crate) const RETIRED_AGENT_REASON: &str =
    "Farhelm no longer supports this agent. Use Replace with… to pick another agent or command";

/// Restart and plain Replace both need the same remedy when the user has to choose a different agent.
pub(crate) fn retired_agent_reason(row: &SessionRow) -> Option<&'static str> {
    retired_agent(row).map(|_| RETIRED_AGENT_REASON)
}

/// A launch that needs the user's input can only be replaced through Replace with. This decides plain Replace
/// alone. A legacy session can still have a captured conversation and a working resume command.
pub(crate) fn unavailable(row: &SessionRow) -> Option<&'static str> {
    match row.info.launch.launch_kind() {
        LaunchKind::Legacy => Some(
            "This session was created with an older version of Farhelm. Use Replace with… to update its command",
        ),
        LaunchKind::Agent | LaunchKind::Command => retired_agent_reason(row),
    }
}

/// The header needs the same decision for focus return. A draft can force a question
/// even when the preference and the row alone would let Replace go ahead.
pub(crate) fn asks(row: &SessionRow, skipped: bool, loss: bool) -> bool {
    !skipped || delete::always_asks(row) || loss
}

/// The header and recovery card can both replace a session in one press.
/// Even a file alone needs safe focus return, though it doesn't force a
/// confirmation when the user deliberately chooses Replace.
pub(crate) fn discards_work(key: &str, row: &SessionRow, skipped: bool, cx: &App) -> bool {
    !asks(row, skipped, crate::drafts::replacement_loss(key, cx))
        && crate::drafts::unfinished_session(key, cx)
}

/// Start a Replace of `row`, filed under `key`, on `surface` in `window`, with Skip session confirmations as `skipped`:
/// the one statement of Replace's ask-or-send rule, for the row's menu, the open session's header and the recovery card
/// alike (R-KJ5VF). Losing local text can veto Skip independently of the row's tab and status checks (R-CR7XB).
/// Both immediate dispatch and the question for [`confirm`] take the Delete guard from `row` as drawn.
/// Callers check [`menu::refused`] while the session has a request in flight or its YOLO question is open,
/// so a Replace never races the one that question's answer sends.
pub(crate) fn begin<'a>(
    key: &'a str,
    row: &'a SessionRow,
    skipped: bool,
    surface: Surface,
    window: AnyWindowHandle,
    cx: &mut App,
) -> Option<impl Fn() -> Question<Frozen> + 'a> {
    if unavailable(row).is_some() {
        return None;
    }
    let guard = delete::guard(row);
    let loss = crate::drafts::replacement_loss(key, cx);
    if !asks(row, skipped, loss) {
        send_plain(
            key,
            Some(&delete_notice::Source::from_row(row)),
            guard,
            surface,
            window,
            cx,
        );
        return None;
    }
    Some(move || question(key, row, guard, surface, loss))
}

/// The supervisor checks the frozen Delete guard. Only the desktop can refuse a draft loss
/// that the question didn't cover.
pub(crate) fn confirm(frozen: Frozen, window: &mut Window, cx: &mut App) {
    if !frozen.warned_about_draft && crate::drafts::replacement_loss(&frozen.key, cx) {
        replace_yolo::source_changed(&frozen.key, None, cx);
        return;
    }
    send_plain(
        &frozen.key,
        Some(&frozen.source),
        frozen.guard,
        frozen.surface,
        window.window_handle(),
        cx,
    );
}

/// A YOLO answer can outlive the batch that prompted it. Keep the original guard and batch marker here so
/// the retry still has both after the batch clears its marks.
#[derive(Clone)]
pub(crate) struct Sent {
    /// A YOLO answer must not follow a new agent with identical settings.
    pub(super) agent_instance: Option<String>,
    guard: DeleteGuard,
    bulk: bool,
    /// The permission question cannot authorize a new loss. A draft or the only copy of a
    /// failed message can appear between the original request and the YOLO answer.
    pub(super) baseline: Rc<crate::drafts::ReplacementLoss>,
    /// Where to draw the question if the host asks for YOLO consent.
    pub(super) surface: Surface,
    /// Which press to count focus movement from, including across a host setting write.
    pub(super) mark: Mark,
}

impl Sent {
    /// An individual Replace can deliberately discard a resumable conversation. It still carries the displayed
    /// Delete guard, and needs a separate answer if the host asks for YOLO consent.
    pub(crate) fn single(guard: DeleteGuard, surface: Surface, mark: Mark) -> Self {
        Self {
            agent_instance: None,
            guard,
            bulk: false,
            baseline: Rc::default(),
            surface,
            mark,
        }
    }
}

/// Put a plain Replace in flight without drawing a question, for tests of competing actions.
#[cfg(test)]
pub(crate) fn send(
    key: &str,
    guard: DeleteGuard,
    surface: Surface,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    send_plain(key, None, guard, surface, window, cx);
}

/// Send the Replace authorized by this press. Keep the source from the question for
/// the cleanup notice in case a filter has since hidden the session.
fn send_plain(
    key: &str,
    source: Option<&delete_notice::Source>,
    guard: DeleteGuard,
    surface: Surface,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let sent = Sent {
        agent_instance: source.and_then(|s| s.agent_instance.clone()),
        baseline: Rc::new(crate::drafts::replacement_baseline(key, cx)),
        ..Sent::single(guard, surface, Mark::take(cx))
    };
    send_as(key, source, sent, None, window, cx);
}

/// Settle the YOLO question by sending a guarded replacement or confirming
/// the original launch. Both preserve the source's Delete guard and the batch's
/// eligibility check, and count focus movement from this answer's press at `mark`.
pub(super) fn send_after_yolo_question(
    key: &str,
    original: Sent,
    mark: Mark,
    answer: YoloAnswer,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    // A YOLO answer requires a live row (R-WCVME).
    send_as(
        key,
        None,
        Sent { mark, ..original },
        Some(answer),
        window,
        cx,
    );
}

/// Send `key`'s Replace as `sent` says, unless a host change is in flight ([`menu::refuse_for_host_change`]) or the
/// session has other work in flight ([`super::bulk::not_sent`]). Both say so on the session. A YOLO question's
/// permanent answer confirmed then has already written its host's setting, which stays written while the Replace waits
/// for the user to ask again, so the session's line says that too.
fn send_as(
    key: &str,
    source: Option<&delete_notice::Source>,
    sent: Sent,
    answer: Option<YoloAnswer>,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let allowed_on = yolo_allowed_on(answer.as_ref());
    if menu::refuse_for_host_change(key, Work::Replace, cx) {
        say_yolo_allowed(key, allowed_on, cx);
        return;
    }
    let labels = delete_notice::Labels::capture(key, source, cx);
    if let Err(refused) = start_sent(key, labels, sent, answer, window, |_| {}, cx) {
        let busy = matches!(refused, NotStarted::Busy(_));
        super::bulk::not_sent(key, Work::Replace, "Replace", refused, cx);
        // The other reasons leave no line, so one that is there is about something else.
        if busy {
            say_yolo_allowed(key, allowed_on, cx);
        }
    }
}

/// The host whose setting `answer` changed before its Replace was sent, if it did.
fn yolo_allowed_on(answer: Option<&YoloAnswer>) -> Option<HostSentence> {
    match answer {
        Some(YoloAnswer::AsShown {
            yolo_allowed_on, ..
        }) => yolo_allowed_on.clone(),
        Some(YoloAnswer::Guarded(_)) | None => None,
    }
}

/// End `key`'s line, which has just said why its Replace started nothing or failed, with the news that `host` now
/// starts YOLO sessions without asking: the permanent answer saved that first, and the user might otherwise take the
/// whole answer for undone (R-Y0FQK, R-WCVME). Nothing for an answer that changed no setting.
pub(super) fn say_yolo_allowed(key: &str, host: Option<HostSentence>, cx: &mut App) {
    let Some((host, operations)) = host.zip(session::current_operations(cx)) else {
        return;
    };
    operations.update(cx, |operations, cx| {
        operations.note_yolo_allowed(&OpKey::session(key), host, cx);
    });
}

/// The plain Replace a bulk Restart/Replace of the marked sessions (`super::bulk`) sends `key` with `guard`, settling
/// in `window` as the row's own Replace does: asked on the row ([`Surface::Row`], a YOLO question's first place)
/// and counting "moved on" from `mark`, the press that let the batch run (the bar's button, or the question's answer).
/// A row queued behind others on its host is sent well after that press, so the mark must be the press's rather than
/// one taken here: otherwise a replacement would take focus, or its YOLO question would, after the user had moved on
/// (R-V4P1S). Says why nothing was sent, and otherwise runs `then` once the Replace has settled, so the batch can move
/// its host's queue on; a reset drops `then` with the Replace's own waiting.
///
/// Unlike the row's own send it does not check for a host change in flight: the caller does, with
/// [`menu::refuse_for_host_change`], since that refusal leaves its own line on the row and must not be mistaken for the
/// busy refusal this returns.
pub(super) fn start(
    key: &str,
    source: delete_notice::Source,
    guard: DeleteGuard,
    mark: Mark,
    window: AnyWindowHandle,
    then: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) -> Result<(), NotStarted> {
    let labels = delete_notice::Labels::capture(key, Some(&source), cx);
    let sent = Sent {
        agent_instance: source.agent_instance,
        guard,
        bulk: true,
        // The batch checks queued rows for a new draft before dispatch. Keep that decision
        // through any later YOLO question, just as for an individual Replace.
        baseline: Rc::new(crate::drafts::replacement_baseline(key, cx)),
        surface: Surface::Row,
        mark,
    };
    start_sent(key, labels, sent, None, window, then, cx)
}

/// Send `key`'s Replace as `sent` says through the operation store, its completion settling in `window` before `then`
/// runs, and start its row's clock. A session that already has a request in flight sends nothing, and the reason comes
/// back.
fn start_sent(
    key: &str,
    labels: delete_notice::Labels,
    sent: Sent,
    answer: Option<YoloAnswer>,
    window: AnyWindowHandle,
    then: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) -> Result<(), NotStarted> {
    let source = key.to_owned();
    let allowed_on = yolo_allowed_on(answer.as_ref());
    let started = super::start_request(
        &OpKey::session(key),
        command(
            key,
            sent.guard,
            sent.agent_instance.clone(),
            sent.bulk,
            answer,
        ),
        cx,
        move |settled, cx| {
            settle_sent(&source, labels, sent, window, settled, cx);
            // R-WCVME keeps the setting note off a Replace the helm is still waiting for.
            // A lost create answer also gives a 504, but ends the Replace.
            if matches!(&settled.outcome, Outcome::Refused(refusal) if !refusal.has(HelmMarker::HostReplyBound))
            {
                say_yolo_allowed(&source, allowed_on, cx);
            }
            then(cx);
        },
    );
    match &started {
        Ok(()) => outcome::start_clock(key, Work::Replace, cx),
        Err(NotStarted::Path(_)) => {
            tracing::warn!("a session key that cannot be a path segment was not replaced");
        }
        Err(NotStarted::Retired | NotStarted::Busy(_)) => {}
    }
    started
}

/// `source`'s plain Replace, sent as `sent`, settled. A refusal that carries the helm's YOLO marker asks the YOLO
/// question where the Replace was asked ([`replace_yolo`]), which then says it in place of the store's record; any other
/// refusal is the operation store's to keep. A success goes on as [`settle`], counting "moved on" from the user's answer
/// in `sent` as well as from the store's own mark: a Replace sent again with consent counts from the YOLO answer's
/// press, before the store sent it, and the permanent answer's host write ran in between.
///
/// The launcher's Replace with does not come here: its YOLO refusal asks the launcher's own question in the launcher
/// (with its guarded answer), and only its success goes through [`settle`].
fn settle_sent(
    source: &str,
    labels: delete_notice::Labels,
    sent: Sent,
    window: AnyWindowHandle,
    settled: &Settled,
    cx: &mut App,
) {
    if let Outcome::Refused(refusal) = &settled.outcome {
        if refusal.has(HelmMarker::YoloConfirmation)
            && replace_yolo::ask(source, sent, window, cx)
            && let Some(operations) = session::current_operations(cx)
        {
            // Called from the refusal's own completion, so the record is still this refusal's.
            operations.update(cx, |operations, cx| {
                operations.forget(&OpKey::session(source), cx)
            });
        }
        return;
    }
    let settled = Settled {
        outcome: settled.outcome.clone(),
        user_moved_on: settled.user_moved_on || focus::has_moved_on(&sent.mark, cx),
    };
    settle(source, labels, &settled, cx);
}

/// `source`'s Replace settled, from the row's question, the header's or the launcher's Replace with alike. A refusal is
/// not handled here: plain Replace's is [`settle_sent`]'s, and Replace with's the launcher's. A success's reply
/// ([`SessionReplaceReply`]) is the replacement's own session (its `id` the key the helm files it under) and, when the
/// source's Delete carried one, its `delete_notice`. It goes to the band with the source's pre-dispatch labels
/// and any paths in the reply whether or not the replacement opens. A malformed reply selects nothing and shows no notice.
/// `settled.user_moved_on` is the caller's to combine with the mark of the answer it counts from.
pub(crate) fn settle(source: &str, labels: delete_notice::Labels, settled: &Settled, cx: &mut App) {
    let Outcome::Done(body) = &settled.outcome else {
        return;
    };
    // Success proves the source gone (R-5ET5A) even if the user moved on and a filter hides it.
    // Release any parked view and interrupt uploads even if the replacement's reply can't be decoded.
    delete::record_removal(source, cx);
    // A copy of the body, because decoding from a borrowed `Value` needs serde's `Deserialize` trait, which this crate
    // does not depend on directly.
    let reply = body
        .clone()
        .map(serde_json::from_value::<SessionReplaceReply>);
    let Some(Ok(SessionReplaceReply {
        session: replacement,
        delete_notice,
        delete_notice_id,
        delete_notice_paths,
    })) = reply
    else {
        tracing::warn!("a Replace succeeded with a reply that does not read as its replacement");
        return;
    };
    let replacement = replacement.id.as_str();
    delete_notice::publish(
        labels,
        farhelm_proto::SessionDeleteOutcome {
            notice: delete_notice,
            notice_id: delete_notice_id,
            notice_paths: delete_notice_paths,
            ..Default::default()
        },
        cx,
    );
    if local_state::selected(cx).as_deref() != Some(source) {
        return;
    }
    if settled.user_moved_on {
        selection::open_automatically(replacement, cx);
    } else {
        selection::choose(replacement, cx);
    }
}

// ---- What the row shows ----------------------------------------------------------------------------------------------

/// Whether `key` has a Replace in flight.
pub(crate) fn in_flight(key: &str, cx: &App) -> bool {
    outcome::in_flight(key, cx) == Some(Work::Replace)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::session_list::lifecycle_tests::opencode_command;

    /// Even if the executable happens to be an agent, Replace knows only that it will rerun the
    /// command. A declared agent still gets its warning about losing the conversation.
    #[test]
    fn replace_warns_about_a_conversation_only_for_a_declared_agent() {
        for status in [
            json!({"state":"running"}),
            json!({"state":"unknown"}),
            json!({"state":"exited", "exit_code":0}),
            json!({"state":"interrupted"}),
            json!({"state":"error", "detail":"launch failed"}),
        ] {
            let row = opencode_command(false).status(status.clone()).row();
            for words in [
                menu_help(&row),
                &consequence(&row),
                bulk_consequence(&row).text().as_ref(),
            ] {
                assert!(
                    words.contains("command")
                        && !words.contains("agent")
                        && !words.contains("conversation"),
                    "{words}"
                );
            }
            let declared = opencode_command(true).status(status).row();
            assert!(consequence(&declared).contains("conversation"));
            assert!(menu_help(&declared).contains("fresh conversation"));
        }
    }

    /// The consequence is the old `replace_consequence`: the tab clause in Delete's shape, the agent clause by status,
    /// and the clause saying what takes the source's place, which is what tells this question from Delete's.
    /// A bulk row for the same exited session still warns about its open tab but introduces no title.
    #[test]
    fn the_consequence_warns_about_tabs_and_the_agent_then_names_the_replacement() {
        let row = |tabs: usize, status: Value| -> SessionRow {
            let mut entry = crate::test_support::session_entry("a").value;
            entry["tabs"] = Value::Array(
                (0..tabs)
                    .map(|tab| json!({ "id": format!("t{tab}") }))
                    .collect(),
            );
            entry["status"] = status;
            serde_json::from_value(entry).unwrap()
        };
        assert_eq!(
            consequence(&row(0, json!({"state": "running"}))),
            "Still running — replacing kills the agent and discards the conversation; a fresh session with the same folder and settings takes its place:"
        );
        assert_eq!(
            consequence(&row(1, json!({"state": "exited", "exit_code": 0}))),
            "1 terminal tab is still open — replacing closes it and anything running inside. Replacing discards the \
             conversation and can stop background jobs; a fresh session with the same folder and settings takes its place:"
        );
        assert_eq!(
            bulk_consequence(&row(1, json!({"state": "exited", "exit_code": 0})))
                .text()
                .as_ref(),
            "1 terminal tab is still open — replacing closes it and anything running inside. Replacing discards the \
             conversation and can stop background jobs. A fresh session with the same folder and settings replaces this one."
        );
        assert_eq!(
            consequence(&row(2, json!({"state": "unknown"}))),
            "2 terminal tabs are still open — replacing closes them and anything running inside. Status is unknown — \
             the agent may still be running and will be stopped, and the conversation will be discarded; a fresh \
             session with the same folder and settings takes its place:"
        );
    }

    /// A Replace goes to its source's own replace route as the Replace work, whatever its guard; what the body holds is
    /// checked where the window sends it (`lifecycle_tests.rs`), since a command's body is the operation store's.
    /// Specified: for each guard, `Work::Replace` on `/api/sessions/<key>/replace`.
    #[test]
    fn a_replace_goes_to_its_sources_replace_route() {
        for guard in [
            DeleteGuard::Unconditional,
            DeleteGuard::NoTabs,
            DeleteGuard::AgentEnded,
            DeleteGuard::NothingAlive,
        ] {
            let built = command("a", guard, None, false, None).unwrap();
            assert_eq!(built.work(), Work::Replace);
            assert_eq!(
                built.path().as_str(),
                "/api/sessions/a/replace",
                "{guard:?}"
            );
        }
    }
}
