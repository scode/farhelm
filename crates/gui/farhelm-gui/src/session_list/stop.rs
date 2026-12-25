//! A session's Stop as the session list runs it: whether to ask, what the question says, the preconditions the request
//! carries, and what the row shows while it runs and once it has settled.
//!
//! R-B6ZV0: Stop ends the agent and its whole process tree, then closes the session's terminal
//! tabs; the session stays, its agent terminal still viewable. Ported from the old app's `stop_consequence`
//! (`status.rs`), the row's Stop question and `.stop-progress` (`list/row.rs`), and `stop_session` (`api.rs`) at the
//! reference commit. Here's the TLDR of the rules:
//!
//! - **Ask only about tabs.** The row asks only when it lists terminal tabs, and never just because the agent is alive:
//!   a live agent with no tabs stops on the first click, as in the old app. Skip session confirmations skips the
//!   question too. "Agent ended" changes the wording and a precondition, not whether it asks.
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

use super::environment;
use super::{SessionList, menu, outcome};
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::ProviderUi;
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Settled, Work};
use crate::prompt::{Answer, Question};
use crate::session;

/// The menu's Stop item's hover help (the item's description line says the same at more length).
pub(super) fn menu_help(row: &SessionRow) -> &'static str {
    if row.info.launch.is_shell() {
        "Stop: end the shell and its processes, and close terminal tabs"
    } else {
        "Stop: end the agent and its processes, and close terminal tabs"
    }
}

/// What a pending Stop says beside its spinner: on its row, and in place of the open session's header's Stop label.
pub(crate) const PROGRESS_LABEL: &str = "Stopping…";

// ---- What a Stop of a row asks and sends -----------------------------------------------------------------------------

/// The preconditions a Stop of `row` as drawn carries, as the route's own request type, shared with the helm.
/// `refuse_if_tabs_open` is set when the row listed no terminal tab, so a tab open by the time the supervisor acts is
/// refused rather than closed. `refuse_if_agent_running` is set when the row showed the agent ended, so an agent alive
/// again is refused. A direct agent's Error requires its own run even if that row lacked a run id. In that case
/// the explicit unknown guard makes the supervisor refuse (R-5939G).
pub(crate) fn guard(row: &SessionRow) -> SessionStopRequest {
    SessionStopRequest {
        refuse_if_tabs_open: row.info.tabs.is_empty(),
        refuse_if_agent_running: shows_agent_ended(row),
        failed_run: row.info.failed_run_guard(),
    }
}

/// Whether `row` shows its agent ended, as every consent drawn from a row reads it: Stop's agent guard and wording,
/// whether Delete and Replace ask and the guard they send, and what an environment's Stop names. It is the listing's
/// own `SessionInfo::agent_known_ended`, which the helm's agent Delete and uninstall check share: an Error row counts
/// as ended (R-NDD3T), except for a directly integrated agent, whose program can start and its protocol session still
/// fail (the supervisor's R-N0Z5E). That row stays in Error even after the process exits, so it shows its
/// agent ended only once its listing says so (`agent_ended`). Until then Delete and Replace warn that it may still run,
/// and all three actions guard the run the row showed (R-9BG71); after, they take the ended-agent guards and wording.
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

/// Whether Stop of `row` asks first: only when the row lists terminal tabs, and not when confirmations are skipped
/// (`skipped`).
pub(crate) fn asks(row: &SessionRow, skipped: bool) -> bool {
    !row.info.tabs.is_empty() && !skipped
}

/// Name what Stop ends in the user's session. The existing agent wording
/// stays with other session types.
pub(crate) fn program_word(row: &SessionRow) -> &'static str {
    if row.info.launch.is_shell() {
        "shell"
    } else {
        "agent"
    }
}

/// The question's one sentence: whether the agent is stopped (not when it has ended) and how many tabs close. The
/// tabless wordings are never asked from a row (a row without tabs does not ask), but a later surface whose tab count
/// moves while it asks can reach them.
pub(crate) fn consequence(row: &SessionRow) -> String {
    let ended = shows_agent_ended(row);
    let program = program_word(row);
    match (row.info.tabs.len(), ended) {
        (0, false) => format!("Stop the {program}?"),
        (0, true) => "Stop this session?".to_owned(),
        (1, false) => format!("Stop the {program} and close 1 terminal tab?"),
        (1, true) => "Close 1 terminal tab?".to_owned(),
        (tabs, false) => format!("Stop the {program} and close {tabs} terminal tabs?"),
        (tabs, true) => format!("Close {tabs} terminal tabs?"),
    }
}

/// What a confirmed Stop acts on: the session, by the key the helm files it under, and the preconditions of the row the
/// question was drawn from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Frozen {
    pub(crate) key: String,
    pub(crate) guard: SessionStopRequest,
}

/// The row's Stop question for `row`, filed under `key`, asked with `guard`: the consequence, then the title quoted on
/// a line of its own, as the old row's question had them. Its answer is "Confirm stop" in the danger tier, and its
/// Cancel says in its help what Cancel keeps, as the old row's did. For an environment session that permits plain Stop
/// (`environment`, its provider's words and its host's id) the consequence goes on to say what plain Stop leaves
/// running, and the question offers Stop and suspend between Cancel and Confirm stop, sending it at once with the
/// question's preconditions (`super::environment::stop_and_suspend`). A launch on that host holds the alternate
/// answer while leaving Confirm stop available.
pub(crate) fn question(
    key: &str,
    row: &SessionRow,
    guard: SessionStopRequest,
    environment: Option<(ProviderUi, i64)>,
) -> Question<Frozen> {
    let title = HostText::from_host(row.info.title.as_str());
    let program = program_word(row);
    let running_program = (!shows_agent_ended(row)).then_some(program);
    // Each answer and the environment note use the program state the question was drawn from.
    let (confirm_help, cancel_help) = if running_program.is_none() {
        (
            "Close this session's terminal tabs".to_owned(),
            "Cancel: leave the terminal tabs open".to_owned(),
        )
    } else {
        (
            format!("Stop this session's {program} and close its terminal tabs"),
            format!("Cancel: keep the {program} and terminal tabs running"),
        )
    };
    let consequence = match environment {
        Some((ui, _)) => format!(
            "{} {}",
            consequence(row),
            environment::stop_note(ui, running_program)
        ),
        None => consequence(row),
    };
    let question = Question::new(
        "Stop session",
        Answer::new(
            "Confirm stop",
            HoverHelp::tooltip(confirm_help),
            Tier::Danger,
        ),
        Frozen {
            key: key.to_owned(),
            guard,
        },
    )
    .line(consequence)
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
    match environment {
        Some((_, host)) => question.alternative(
            environment::stop_and_suspend_answer(running_program, host),
            move |frozen, _, cx| environment::stop_and_suspend(&frozen.key, host, frozen.guard, cx),
        ),
        None => question,
    }
}

/// The session's Stop, `POST /api/sessions/{id}/stop`, always spells out both booleans. An omitted body
/// means "refuse if any tab is open" to the helm, which is right only for a click that showed no tabs.
pub(crate) fn command(session: &str, guard: SessionStopRequest) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Stop,
        Method::Post,
        ApiPath::api(&["sessions", session, "stop"])?,
        // Both booleans and the optional run string always encode.
        Some(json!(guard)),
        "POST /api/sessions/[session]/stop",
    ))
}

// ---- Starting a Stop -------------------------------------------------------------------------------------------------

impl SessionList {
    /// Stop `target`'s row at `mark`: stop it at once when the row lists no tabs or
    /// confirmations are skipped, and otherwise ask, beside the row's menu button while the row is drawn and centered
    /// when it is not. The menu checks that the live session accepts a new action before calling this.
    pub(crate) fn stop(
        &mut self,
        target: &menu::Actionable,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ask) = begin(target, cx) {
            self.ask_about_row(&target.key, ask, mark, confirm, window, cx);
        }
    }
}

/// Start plain Stop only if both the shown and live host permit it. The ask-or-send choice, request guards and option to
/// suspend the environment all come from that same snapshot. The returned builder is used only when Stop asks.
pub(crate) fn begin<'a>(
    target: &'a menu::Actionable,
    cx: &mut App,
) -> Option<impl Fn() -> Question<Frozen> + 'a> {
    let (key, row) = (&target.key, &target.row);
    if target.stop != environment::StopDisposition::Plain || !plain_allowed(key, cx) {
        return None;
    }
    let guard = guard(row);
    if !asks(row, target.skips_questions) {
        send(key, guard, cx);
        return None;
    }
    let environment = target.environment.map(|shown| (shown.ui, shown.host));
    Some(move || question(key, row, guard, environment))
}

/// A Stop question was confirmed: send the Stop it froze.
pub(crate) fn confirm(frozen: Frozen, _: &mut Window, cx: &mut App) {
    send(&frozen.key, frozen.guard, cx);
}

/// Send `key`'s Stop with `guard` through the operation store, and keep what its reply says on the row. A session that
/// already has a request in flight sends nothing, and its row says so ([`super::bulk::not_sent`]).
pub(crate) fn send(key: &str, guard: SessionStopRequest, cx: &mut App) {
    if !plain_allowed(key, cx) {
        return;
    }
    if let Err(refused) = start(key, guard, |_| {}, cx) {
        super::bulk::not_sent(key, Work::Stop, "Stop", refused, cx);
    }
}

/// A host refresh can fail or reveal an environment while a Stop question waits. Never reinterpret the
/// user's answer as permission to freeze the host. Bulk Stop rechecks separately because its rows can be filtered.
fn plain_allowed(key: &str, cx: &mut App) -> bool {
    let Some(store) = session::current_store(cx) else {
        return false;
    };
    let collections = store.read(cx).collections();
    let Some(row) = collections.get::<SessionRow>(key) else {
        return false;
    };
    let reason = match environment::stop_disposition(row.host, collections) {
        environment::StopDisposition::Plain => return true,
        environment::StopDisposition::StopAndSuspend(_) => "Use Stop and suspend for this session.",
        environment::StopDisposition::Unresolved(reason) => reason,
    };
    if let Some(operations) = session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            operations.note(
                &OpKey::session(key),
                Work::Stop,
                HostText::from_host(reason),
                cx,
            )
        });
    }
    false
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

    /// The wording is the old `stop_consequence` table: an ended agent is never claimed to be stopped, and a tab count
    /// is spelled with its noun's number. Specified: every cell of the table, for no, one and three tabs, live and
    /// ended.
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
        for (tabs, ended, words) in [
            (0, false, "Stop the agent?"),
            (0, true, "Stop this session?"),
            (1, false, "Stop the agent and close 1 terminal tab?"),
            (1, true, "Close 1 terminal tab?"),
            (3, false, "Stop the agent and close 3 terminal tabs?"),
            (3, true, "Close 3 terminal tabs?"),
        ] {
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
