//! A session's Stop as the session list runs it: whether to ask, what the question says, the preconditions the request
//! carries, and what the row shows while it runs and once it has settled.
//!
//! See R-B6ZV0 for the effects the Stop question has to explain.
//! Ported from the old app's `stop_consequence`
//! (`status.rs`), the row's Stop question and `.stop-progress` (`list/row.rs`), and `stop_session` (`api.rs`) at the
//! reference commit. Here's the TLDR of the rules:
//!
//! - **Ask about work and tabs.** [`asks`] and [`guard`] use the same row and Skip setting. In a batch,
//!   confirming one session's work must never authorize stopping another's (R-94YRK, R-9BG71).
//! - **The preconditions are what the row showed.** The request refuses a tab the click did not show
//!   (`refuse_if_tabs_open` when the row listed none) and an agent that is alive again after the row showed it ended
//!   (`refuse_if_agent_running`). For a directly integrated agent showing Error whose agent is not shown ended, it
//!   names the only run Stop may end (`failed_run`). A question that named tabs authorizes closing every tab, one
//!   opened since included (R-7KJS4).
//!   What "showed it ended" means is [`shows_agent_ended`], which every consent drawn from a row shares.
//! - **A pending Stop is an expected wait, beside the title.** The row shows the spinner and "Stopping…" before its
//!   title, which stays, unlike Delete's, since the session stays too.
//! - **What the reply says stays on the row.** A refusal shows as "Stop: <the helm's words>", and a success whose reply
//!   names a tab the host could not close as "Stop: <that notice>", for as long as [`super::outcome`] says. A plain
//!   success says nothing: the pushed list already shows the session stopped.
//!
//! - **A confirmed Stop is sent or says why not.** The question carries its session's host, so the Stop is still sent when
//!   a filter has taken the row out of the listing meanwhile (R-M9ES0). When it cannot be sent, the reason stays on the
//!   session's row, and a question centered in the window, whose row may be out of sight, stays up and shows it too.
//!
//! - **Only a resolved host can authorize plain Stop.** Where the provider replaces it, every click goes through
//!   [`super::environment::begin_shown`]. Where it permits plain Stop the question says what stays running in the
//!   environment and offers **Stop and suspend** between Cancel and Confirm stop, sending that request with the
//!   question's own preconditions ([`super::environment`]).
//!
//! The question, the preconditions, the command and the progress are functions of a session's row, so the open
//! session's header (`session_pane/header.rs`) asks the same question and sends the same request, and a bulk Stop of
//! the marked sessions (`super::bulk`) sends each of them the request its row would, through [`start`].

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::ui_channel::SessionRow;
use farhelm_proto::{SessionStopOutcome, SessionStopRequest, StreamKind};
use gpui::{App, Context, SharedString, Window};
use serde_json::{Value, json};

use super::bulk::BulkStatement;
use super::environment;
use super::{SessionList, menu, outcome};
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::{ProviderUi, STOP_UNRESOLVED_IN_QUESTION, StopTarget};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Settled, Work};
use crate::prompt::{self, Answer, Attempt, Question};
use crate::session;

/// Stop, Delete and Replace can reap work that outlived the main program (R-A4QZ1). Some paths
/// ask no question, so put the warning in the control's help. Use paragraphs to keep the last
/// sentence visible and expose the same warning to screen readers (R-VVCRW).
pub(crate) fn cleanup_help(words: impl Into<SharedString>) -> HoverHelp {
    HoverHelp::paragraphs(cleanup_paragraphs(words))
}

/// The help of every Stop, alone or with a suspend, of one session or of all the marked ones: the background-job
/// warning and the shared tmux server's (R-XEDC6). The first paragraph can differ because Stop and suspend also explains
/// what happens to the environment.
pub(crate) fn stop_warnings(action: impl Into<SharedString>) -> HoverHelp {
    let [action, jobs] = cleanup_paragraphs(action);
    HoverHelp::paragraphs([
        action,
        jobs,
        HostSentence::new("stop-tmux").text(
            "If a tmux server first started in a session or one of its tabs, stopping that session \
             can end the server and work you started in it from another login.",
        ),
    ])
}

/// What an action does, then the background jobs it can stop: the start of every such control's help.
fn cleanup_paragraphs(words: impl Into<SharedString>) -> [HostSentence; 2] {
    [
        HostSentence::new("session-cleanup-action").text(words),
        HostSentence::new("session-cleanup-jobs")
            .text("This action can stop background jobs even after the agent or shell exits."),
    ]
}

/// The menu's Stop item's hover help. In a sandbox or container the item's description line says something else: what
/// keeps running there after the Stop.
pub(super) fn menu_help(row: &SessionRow) -> &'static str {
    if row.info.launch.is_shell() {
        "End the shell and its processes, and close terminal tabs"
    } else if is_plain_command(row) {
        "End the command and its processes, and close terminal tabs"
    } else {
        "End the agent and its processes, and close terminal tabs"
    }
}

/// What a pending Stop says beside its spinner: on its row, and in place of the open session's header's Stop label.
pub(crate) const PROGRESS_LABEL: &str = "Stopping…";

// ---- What a Stop of a row asks and sends -----------------------------------------------------------------------------

/// The preconditions a Stop of `row` as drawn carries, as the route's own request type, shared with the helm.
/// Keep the agent even with Skip on or when the question mentions only terminal tabs.
/// `refuse_if_tabs_open` is set when the row listed no terminal tab, so a tab open by the time the supervisor acts is
/// refused rather than closed. `refuse_if_agent_running` is set when the row showed the agent ended, so an agent alive
/// again is refused. A direct agent's Error requires its own run even if that row lacked a run id. In that case
/// the explicit unknown guard makes the supervisor refuse (R-5939G).
///
/// A question about tabs alone doesn't authorize stopping an agent that got busy after the click. Neither
/// does a batch question about a different session. With Skip on the user already authorized stopping work.
pub(crate) fn guard(row: &SessionRow, skipped: bool) -> SessionStopRequest {
    SessionStopRequest {
        expected_agent_instance: row.info.agent_instance.clone(),
        refuse_if_tabs_open: row.info.tabs.is_empty(),
        refuse_if_agent_running: shows_agent_ended(row),
        refuse_if_working: !skipped && !work_at_risk(row),
        failed_run: row.info.failed_run_guard(),
    }
}

/// Whether `row` shows its agent ended, as every consent drawn from a row reads it: Stop's agent guard and wording,
/// whether Delete and Replace ask and the guard they send, and what an environment's Stop names. It is the listing's
/// own `SessionInfo::agent_known_ended`, which the helm's agent Delete and uninstall check share: an Error row counts
/// as ended (R-NDD3T), except for a directly integrated agent, whose program can start and its protocol session still
/// fail (the supervisor's R-N0Z5E). That row stays in Error even after the process exits, so it shows its
/// agent ended only once its listing says so (`agent_ended`). Until then Delete and Replace warn that it may still run,
/// and all three actions guard the run the row showed (R-9BG71). After that they take the ended-agent guards.
/// Delete and Replace say only that the agent failed, since cleanup can still be unconfirmed (R-CF6Z6).
pub(crate) fn shows_agent_ended(row: &SessionRow) -> bool {
    row.info.agent_known_ended()
}

/// Whether an Error on `row` can leave its agent running with its host still up: true for a directly integrated agent,
/// whose Error can be a failed protocol session. A terminal agent's or a shell's Error counts as ended (R-NDD3T), which
/// does not say that its program never ran. The consent wording of Delete, Replace and Restart picks its Error sentence
/// by it: the program failed and may still be running, or its launch failed.
/// Decided by stream kind, the one answer to whether an agent is directly integrated (the `agent_kind` map in
/// `farhelm-supervisor`, R-48XTJ), so no harness is named here.
pub(crate) fn may_run_after_error(row: &SessionRow) -> bool {
    match row.info.agent_kind.stream_kind() {
        StreamKind::Grid => false,
        StreamKind::DirectAgent => true,
    }
}

/// Read the same underlying work status as Restart. A blocked mark can make a busy agent look like it's
/// waiting. For a shell, even an idle prompt can have jobs running behind it. Until we know
/// the shell exited, a missing status offers no assurance those jobs are safe.
fn work_at_risk(row: &SessionRow) -> bool {
    row.info.reports_work() || (row.info.launch.is_shell() && !shows_agent_ended(row))
}

/// What the single Stop and Stop and suspend questions say about the program the user is about to end.
pub(super) fn work_warning(row: &SessionRow) -> Option<&'static str> {
    work_at_risk(row).then(|| {
        if row.info.launch.is_shell() {
            "Stopping ends any work running in the shell."
        } else if is_plain_command(row) {
            "Stopping ends the command and any running work."
        } else {
            "Stopping ends the agent's current work."
        }
    })
}

/// The Stop reasons to ask, independent of a host-wide activity or selection warning.
pub(crate) fn asks(row: &SessionRow, skipped: bool) -> bool {
    !skipped && (work_at_risk(row) || !row.info.tabs.is_empty())
}

/// Only the launch declaration tells us to call a command an agent. The program name and the generic
/// integration can be identical with or without that declaration. Legacy launches have no declaration either.
pub(crate) fn is_plain_command(row: &SessionRow) -> bool {
    row.info.launch.is_undeclared_command()
}

/// Stop, Delete and Replace name the same program (R-94YRK, R-6PA0Z). Plain commands use "command".
/// A command declaring a built-in or custom agent keeps the agent wording, as do legacy launches.
pub(crate) fn program_word(row: &SessionRow) -> &'static str {
    if row.info.launch.is_shell() {
        "shell"
    } else if is_plain_command(row) {
        "command"
    } else {
        "agent"
    }
}

/// Only single Stop asks this question. Both bulk actions use [`bulk_consequence`] even for one target.
pub(crate) fn consequence(row: &SessionRow) -> String {
    let ended = shows_agent_ended(row);
    let program = program_word(row);
    match (row.info.tabs.len(), ended) {
        (0, false) => format!("Stop the {program}?"),
        (0, true) => "Stop this session?".to_owned(),
        (1, false) => format!("Stop the {program} and close 1 terminal tab?"),
        (1, true) => "Close 1 terminal tab? This can also stop background jobs.".to_owned(),
        (tabs, false) => format!("Stop the {program} and close {tabs} terminal tabs?"),
        (tabs, true) => format!("Close {tabs} terminal tabs? This can also stop background jobs."),
    }
}

/// Both bulk Stop questions can include a tabless session because another row made the batch ask.
/// Even after the program exited, Stop can reap background jobs it left behind (R-A4QZ1).
pub(super) fn bulk_consequence(row: &SessionRow) -> BulkStatement {
    let program = program_word(row);
    let tabs = row.info.tabs.len();
    let noun = if tabs == 1 {
        "terminal tab"
    } else {
        "terminal tabs"
    };
    if shows_agent_ended(row) {
        return if tabs == 0 {
            BulkStatement::new("Stopping can end background jobs.")
        } else {
            BulkStatement::new(format!(
                "Stopping closes {tabs} {noun} and can end background jobs."
            ))
        };
    }
    // A failed direct agent or one with no status can still have a live process. Keep that
    // uncertainty visible when explaining what the Stop guard permits.
    let mut words = match row.info.status {
        farhelm_proto::SessionStatus::Error { .. } => {
            "The agent failed and may still be running. Stopping ends it and its processes"
                .to_owned()
        }
        farhelm_proto::SessionStatus::Unknown => {
            format!("The {program} may still be running. Stopping ends it and its processes")
        }
        _ if row.info.reports_work() && is_plain_command(row) => {
            "The command is running. Stopping ends it and its processes".to_owned()
        }
        _ if row.info.reports_work() && !row.info.launch.is_shell() => {
            format!("The {program} is working. Stopping ends the {program} and its processes")
        }
        _ => format!("Stopping ends the {program} and its processes"),
    };
    if tabs > 0 {
        words.push_str(&format!(" and closes {tabs} {noun}"));
    }
    words.push('.');
    BulkStatement::new(words)
}

/// What a confirmed Stop acts on: the session, by the key the helm files it under, its host, and the preconditions of the
/// row the question was drawn from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Frozen {
    pub(crate) key: String,
    /// The row's host, whose registry entry [`send`] checks. Frozen because a filter can take the row out of the listing
    /// while the question is open, and the host could not be looked up then. It cannot go stale, since `key` is bound
    /// to that host's entry (R-CD77R).
    pub(crate) host: i64,
    pub(crate) guard: SessionStopRequest,
}

/// The centered Stop as drawn by the screenshot fixtures, with the same answers as a real dialog.
#[cfg(test)]
pub(crate) fn question(
    key: &str,
    row: &SessionRow,
    guard: SessionStopRequest,
    environment: Option<(ProviderUi, i64)>,
) -> Question<Frozen> {
    question_for(
        key,
        row,
        guard,
        environment,
        &prompt::Presentation::Centered,
    )
}

/// A Stop question names what ends, warns about work at risk, then quotes the session title on
/// a line of its own. Its answer is "Confirm stop" in the danger tier, and its
/// Cancel says in its help what Cancel keeps, as the old row's did. For an environment session that permits plain Stop
/// (`environment`, its provider's words and its host's id) the consequence goes on to say what plain Stop leaves
/// running, and the question offers Stop and suspend between Cancel and Confirm stop, sending it at once with the
/// question's preconditions (`super::environment::stop_and_suspend`). A launch on that host holds the alternate
/// answer while leaving Confirm stop available.
fn question_for(
    key: &str,
    row: &SessionRow,
    guard: SessionStopRequest,
    environment: Option<(ProviderUi, i64)>,
    presentation: &prompt::Presentation,
) -> Question<Frozen> {
    let title = HostText::from_host(row.info.title.as_str());
    let stop = environment::stop_target(row);
    let cancel_help = match stop {
        StopTarget::ProgramWithoutTabs(program) => format!("Keep the {program} running"),
        StopTarget::ProgramWithTabs(program, 1) => {
            format!("Keep the {program} and terminal tab running")
        }
        StopTarget::ProgramWithTabs(program, _) => {
            format!("Keep the {program} and terminal tabs running")
        }
        StopTarget::Tabs(1) => "Leave the terminal tab open".to_owned(),
        StopTarget::Tabs(_) => "Leave the terminal tabs open".to_owned(),
        StopTarget::EndedWithoutTabs => "Leave background jobs running".to_owned(),
    };
    let consequence = match environment {
        Some((ui, _)) => format!("{} {}", consequence(row), environment::stop_note(ui, stop)),
        None => consequence(row),
    };
    let question = Question::new(
        "Stop session",
        Answer::new(
            "Confirm stop",
            HoverHelp::tooltip(stop.action()),
            Tier::Danger,
        ),
        Frozen {
            key: key.to_owned(),
            host: row.host,
            guard,
        },
    )
    .line(consequence);
    let question = match work_warning(row) {
        Some(warning) => question.line(warning),
        None => question,
    };
    let question = question
        .line(
            HostSentence::new(SharedString::from(format!("session-stop-title-{key}")))
                .text("\"")
                .host(&title)
                .text("\""),
        )
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip(cancel_help),
            Tier::Neutral,
        ))
        .keeps_focus_on_empty_click();
    let Some((ui, host)) = environment else {
        return question;
    };
    // R-X70QV determines how to wire the extra answer. Both presentations reuse the primary answer's Stop guards.
    let answer = environment::stop_and_suspend_answer(stop, host, ui);
    match presentation {
        prompt::Presentation::Anchored(_) => question.alternative(answer, move |frozen, _, cx| {
            let _ = environment::stop_and_suspend(&frozen.key, host, frozen.guard, cx);
        }),
        prompt::Presentation::Centered => {
            question.fallible_alternative(answer, move |frozen, attempt, _, cx| {
                let result = environment::stop_and_suspend(&frozen.key, host, frozen.guard, cx);
                finish_attempt(result, attempt, cx);
            })
        }
    }
}

/// Send the complete guard even when no prompt appeared. Only the desktop knows which consequences it showed.
pub(crate) fn command(session: &str, guard: SessionStopRequest) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Stop,
        Method::Post,
        ApiPath::api(&["sessions", session, "stop"])?,
        Some(json!(guard)),
        "POST /api/sessions/[session]/stop",
    ))
}

// ---- Starting a Stop -------------------------------------------------------------------------------------------------

impl SessionList {
    /// Stop `target`'s row at `mark`. Ask beside the menu button while the row is in view
    /// and centered when it is not. The menu checks that the live session accepts a new action before calling this.
    ///
    /// The question beside the row closes with the row, so a refusal is always seen on the row it leaves its note on.
    /// Only the centered one can outlive its row, so it stays up and shows a refusal itself ([`confirm_centered`]).
    pub(crate) fn stop(
        &mut self,
        target: &menu::Actionable,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ask) = begin(target, cx) {
            self.ask_about_row_or(
                &target.key,
                ask,
                mark,
                confirm,
                |question, subject, window, cx| {
                    prompt::ask_fallible(question, subject, mark, confirm_centered, window, cx)
                },
                window,
                cx,
            );
        }
    }
}

/// Start plain Stop only if both the shown and live host permit it. The ask-or-send choice, request guards and option to
/// suspend the environment all come from that same snapshot. The returned builder is used only when Stop asks.
pub(crate) fn begin<'a>(
    target: &'a menu::Actionable,
    cx: &mut App,
) -> Option<impl Fn(&prompt::Presentation) -> Question<Frozen> + 'a> {
    let (key, row) = (&target.key, &target.row);
    if target.stop != environment::StopDisposition::Plain
        || plain_allowed(key, row.host, cx).is_err()
    {
        return None;
    }
    let guard = guard(row, target.skips_questions);
    if !asks(row, target.skips_questions) {
        // No question is open to show a refusal in: its note on the session says it.
        let _ = send(
            &Frozen {
                key: key.clone(),
                host: row.host,
                guard,
            },
            cx,
        );
        return None;
    }
    let environment = target.environment.map(|shown| (shown.ui, shown.host));
    Some(move |presentation: &prompt::Presentation| {
        question_for(key, row, guard.clone(), environment, presentation)
    })
}

/// A Stop question beside its row or its header button was confirmed: send the Stop it froze. The question has closed,
/// so a refusal shows only as the note [`send`] leaves on the session, which the user still sees there.
pub(crate) fn confirm(frozen: Frozen, _: &mut Window, cx: &mut App) {
    let _ = send(&frozen, cx);
}

/// The Stop question centered in the window was confirmed: send the Stop it froze. When nothing is sent, the question
/// stays up with the reason, since the session's row, where the note goes, may be scrolled away or filtered out
/// (R-GYPW2, R-X70QV). Otherwise it closes as soon as the request is on its way: what the helm answers belongs to the
/// row, as after any other Stop.
pub(crate) fn confirm_centered(frozen: Frozen, attempt: Attempt, _: &mut Window, cx: &mut App) {
    finish_attempt(send(&frozen, cx), attempt, cx);
}

/// A local refusal is safe to retry. Once sent, even a failed reply must never rearm the old consent.
pub(super) fn finish_attempt(result: Result<(), String>, attempt: Attempt, cx: &mut App) {
    match result {
        Ok(()) => attempt.succeeded(cx),
        Err(reason) => attempt.failed(reason, cx),
    }
}

/// Send the Stop `frozen` describes through the operation store, and keep what its reply says on the row. Whether it is
/// sent does not depend on finding the session's row, which a filter may have hidden. When nothing is sent it returns
/// the reason for the open question. The session keeps a note too when the host rules out plain Stop, another
/// operation holds the session key or Farhelm cannot send the request.
/// The two are worded apart: the question says that the session wasn't stopped and may tell the user to close it, while
/// the note stands beside the session's own controls.
pub(crate) fn send(frozen: &Frozen, cx: &mut App) -> Result<(), String> {
    let key = &frozen.key;
    plain_allowed(key, frozen.host, cx)?;
    start(key, frozen.guard.clone(), |_| {}, cx).map_err(|refused| {
        let reason = match &refused {
            NotStarted::Busy(_) => format!("Not stopped: {}", NotStarted::BUSY_REASON),
            NotStarted::Retired | NotStarted::Path(_) => {
                super::bulk::leave_line(
                    key,
                    Work::Stop,
                    "Stop",
                    "Farhelm couldn't send the request.",
                    cx,
                );
                NOT_SENT.to_owned()
            }
        };
        super::bulk::not_sent(key, Work::Stop, "Stop", refused, cx);
        reason
    })
}

/// What a Stop question says when the Stop was not sent for a reason the user can do nothing about: the window has no
/// connection (which closes the question anyway), or the session's key cannot name a route, a bug. It does not say to
/// try again, since that would not help.
const NOT_SENT: &str = "Farhelm couldn't send the stop request, so this session wasn't stopped.";

/// What a Stop question says when the session's host has come to need Stop and suspend. Not expected in practice, since a
/// host keeps its provider. A question about an ordinary host has no Stop and suspend answer, so the text sends the user
/// to the session's own control.
const NEEDS_SUSPEND: &str =
    "This session wasn't stopped. Close this dialog and use Stop and suspend instead.";

/// Whether `host`, the host of the session under `key`, still permits a plain Stop. If not, the reason in the words of a
/// question that is still open, with the row's own words for it left as a note on the session. A host refresh can fail
/// or reveal an environment while a Stop question waits. Never reinterpret the user's answer as permission to freeze the
/// host.
///
/// A deletion rules out Stop even with a free session key. Check before trying the key so a busy
/// refusal can't hide the advice to retry a failed deletion in Hosts. A failed registry refresh
/// can leave an old host entry in the store, so resolve the host before trusting its phase.
fn plain_allowed(key: &str, host: i64, cx: &mut App) -> Result<(), String> {
    let Some(store) = session::current_store(cx) else {
        return Err(NOT_SENT.to_owned());
    };
    let collections = store.read(cx).collections();
    let (note, reason) = match (
        environment::stop_disposition(host, collections),
        environment::deleting_on_host(host, collections),
    ) {
        (environment::StopDisposition::Unresolved(help), _) => (help, STOP_UNRESOLVED_IN_QUESTION),
        (_, Some(deleting)) => (deleting.help, deleting.help),
        (environment::StopDisposition::Plain, None) => return Ok(()),
        (environment::StopDisposition::StopAndSuspend(_), None) => {
            ("Use Stop and suspend for this session.", NEEDS_SUSPEND)
        }
    };
    // Nothing started. Explain the refusal beside any slow Delete that may still take the session away.
    super::bulk::leave_line(key, Work::Stop, "Stop", note, cx);
    // The deletion help has a final period only for a failed deletion. The question always needs one.
    Err(format!("{}.", reason.trim_end_matches('.')))
}

/// [`send`] for a caller that has to know what happened: the bulk Stop (`super::bulk`), which shows a refused start on
/// the row and moves its host's queue on when each Stop settles. Says why nothing was sent, and otherwise runs `then`
/// once the Stop has settled and its row keeps what the reply said; a reset drops `then` with the Stop's own waiting.
pub(super) fn start(
    key: &str,
    guard: SessionStopRequest,
    then: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) -> Result<(), NotStarted> {
    let stopped = key.to_owned();
    super::start_request(
        &OpKey::session(key),
        command(key, guard),
        cx,
        move |settled, cx| {
            settle(&stopped, settled, cx);
            then(cx);
        },
    )
    .inspect_err(|refused| {
        if let NotStarted::Path(_) = refused {
            tracing::warn!("a session key that cannot be a path segment was not stopped");
        }
    })
}

/// `key`'s Stop settled. A refusal is the operation store's to keep; a success whose reply names cleanup the host could
/// not finish leaves that notice on the row. A success moves no focus and opens nothing: the user stays where they are.
fn settle(key: &str, settled: &Settled, cx: &mut App) {
    let Outcome::Done(body) = &settled.outcome else {
        return;
    };
    if let (Some(words), Some(operations)) =
        (notice(body.as_ref()), session::current_operations(cx))
    {
        operations.update(cx, |operations, cx| {
            operations.note(
                &OpKey::session(key),
                Work::Stop,
                HostText::from_host(words),
                cx,
            )
        });
    }
}

/// The notice a successful Stop's reply carries, if any: its `notice` (a tab the host could not close, in the host's
/// words), or, for a reply that cannot be read, the old app's words saying such a notice may have been lost. An empty
/// reply is an ordinary success.
fn notice(body: Option<&Value>) -> Option<String> {
    let body = body?;
    match serde_json::from_value::<SessionStopOutcome>(body.clone()) {
        Ok(outcome) => outcome.notice,
        Err(error) => Some(format!(
            "Session stopped, but Farhelm couldn't read the host's response ({error}). Some terminal tabs may still be \
             open."
        )),
    }
}

// ---- What the row shows ----------------------------------------------------------------------------------------------

/// Whether `key` has a Stop in flight. Its row then shows the Stop's progress before its title.
pub(crate) fn in_flight(key: &str, cx: &App) -> bool {
    outcome::in_flight(key, cx) == Some(Work::Stop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_list::{lifecycle_tests::opencode_command, tests::session};

    /// A plain command and an undeclared legacy launch both lack an agent type. Only the command
    /// loses agent wording. The declaration also counts for agents outside the built-in catalog.
    #[test]
    fn stop_names_the_command_only_without_a_declaration() {
        let custom = session("a")
            .launch(json!({
                "kind": "command", "command": "acme-code {farhelm_args}", "yolo": true,
                "agent": "custom", "custom_agent": "acme-code", "resume": null
            }))
            .agent_kind("custom")
            .restart_offer("no_resume_command");
        for (fixture, program) in [
            (opencode_command(false), "command"),
            (opencode_command(true), "agent"),
            (custom, "agent"),
            (session("a").legacy_claude(true), "agent"),
        ] {
            let row = fixture.row();
            assert!(asks(&row, false));
            assert_eq!(consequence(&row), format!("Stop the {program}?"));
            assert_eq!(
                work_warning(&row).unwrap(),
                if program == "command" {
                    "Stopping ends the command and any running work."
                } else {
                    "Stopping ends the agent's current work."
                }
            );
            assert_eq!(
                menu_help(&row),
                format!("End the {program} and its processes, and close terminal tabs")
            );
            assert_eq!(
                bulk_consequence(&row).text().as_ref(),
                if program == "command" {
                    "The command is running. Stopping ends it and its processes."
                } else {
                    "The agent is working. Stopping ends the agent and its processes."
                }
            );
        }
    }

    /// Both the single question and the bulk statement name the same losses. An ended agent must
    /// never be claimed as stopped, even when the user is about to lose all of its terminal tabs.
    #[test]
    fn the_consequence_names_the_agent_only_while_it_lives_and_counts_the_tabs() {
        let row = |tabs: usize, ended: bool| -> SessionRow {
            let mut entry = crate::test_support::session_entry("a").value;
            entry["tabs"] = Value::Array(
                (0..tabs)
                    .map(|tab| json!({ "id": format!("t{tab}") }))
                    .collect(),
            );
            entry["status"] = if ended {
                json!({"state": "exited", "exit_code": 0})
            } else {
                json!({"state": "running"})
            };
            serde_json::from_value(entry).unwrap()
        };
        for (tabs, ended, words, bulk) in [
            (
                0,
                false,
                "Stop the agent?",
                "The agent is working. Stopping ends the agent and its processes.",
            ),
            (
                0,
                true,
                "Stop this session?",
                "Stopping can end background jobs.",
            ),
            (
                1,
                false,
                "Stop the agent and close 1 terminal tab?",
                "The agent is working. Stopping ends the agent and its processes and closes 1 terminal tab.",
            ),
            (
                1,
                true,
                "Close 1 terminal tab? This can also stop background jobs.",
                "Stopping closes 1 terminal tab and can end background jobs.",
            ),
            (
                3,
                false,
                "Stop the agent and close 3 terminal tabs?",
                "The agent is working. Stopping ends the agent and its processes and closes 3 terminal tabs.",
            ),
            (
                3,
                true,
                "Close 3 terminal tabs? This can also stop background jobs.",
                "Stopping closes 3 terminal tabs and can end background jobs.",
            ),
        ] {
            assert_eq!(bulk_consequence(&row(tabs, ended)).text().as_ref(), bulk);
            assert_eq!(
                consequence(&row(tabs, ended)),
                words,
                "{tabs} tabs, ended {ended}"
            );
        }
    }

    /// A Stop's reply is the helm's `SessionStopOutcome`: an empty object for a Stop that closed every tab, and a
    /// notice naming a tab it could not close. The old client also refused to lose that notice silently when the reply
    /// could not be read. Specified: an empty object and no body give no notice; a notice is passed on verbatim; a
    /// reply of the wrong shape gives the old app's words about a possibly lost notice.
    #[test]
    fn only_a_reply_that_names_leftover_cleanup_leaves_a_notice() {
        assert_eq!(notice(Some(&json!({}))), None);
        assert_eq!(notice(None), None);
        assert_eq!(
            notice(Some(
                &json!({"notice": "Terminal 2 could not be closed: host unavailable"})
            ))
            .as_deref(),
            Some("Terminal 2 could not be closed: host unavailable")
        );
        let unread = notice(Some(&json!({"notice": 7}))).unwrap();
        assert!(
            unread.starts_with("Session stopped, but Farhelm couldn't read the host's response ("),
            "{unread}"
        );
        assert!(
            unread.ends_with("Some terminal tabs may still be open."),
            "{unread}"
        );
    }
}
