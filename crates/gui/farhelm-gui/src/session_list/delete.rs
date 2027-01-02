//! A session's Delete as the session list runs it: whether to ask, what the question says, the precondition the
//! request carries, and what the row shows from the moment the request is sent until the helm answers.
//!
//! CONTRACT/sessions-delete.md and CONTRACT/destructive-consent.md. Ported from the old app's `status.rs`
//! (`confirm_consequence`, `shows_nothing_alive`, `delete_guard`, `delete_progress_label`), the row's Delete question
//! in `list/row.rs` and the stylesheet's `.delete-progress` and `.delete-spinner` rules at the reference commit. Here's
//! the TLDR of the rules:
//!
//! - **Ask about live work and interruptions.** After ordinary completion without tabs, the menu deletes at once.
//!   An interruption still asks with the same [`DeleteGuard::NothingAlive`], so a stale row cannot kill a new run.
//!   The helm-wide **Skip session confirmations** preference can skip either kind of question. Then the click
//!   goes ahead with the guard of what the row showed. Open terminal tabs and an unreliable last status ask
//!   even then ([`always_asks`], R-CR7XB).
//! - **The answer authorizes only what the question said.** The guard is chosen from the same row the question was
//!   drawn from and frozen into the question with it ([`Frozen`]); confirming sends that guard, never one recomputed at
//!   the click from a row that may have moved on (R-MSEN9, R-9BG71).
//! - **A refusal can offer a different Delete.** Only a single session's Delete gets an [`AskAgain`], even when
//!   its first question was skipped. The new risk always gets its own warning starting on Cancel. Its answer carries
//!   no way to ask a third time.
//! - **The operation store carries the request.** Delete is refused while the session has any request in flight, a
//!   Rename included (R-DEXZZ: a pending request refuses another lifecycle action). The store keeps the guard the
//!   request was sent with ([`Work::Delete`]) and its refusal, and the row reads both back from it while drawing
//!   ([`in_flight`], and the row's line in [`super::outcome`], which says how long a refusal stays).
//! - **A pending Delete shows as an expected wait.** The row shows a spinner and what is happening in place of its
//!   title, in the accent rather than in danger red (the user just confirmed this, so the wait is the outcome they asked
//!   for), and in the fill's ink on the selected row. The title stays the row's accessible name. The spinner is the
//!   component layer's stepped one ([`Spinner`](crate::components::Spinner)), turned by one handle the list holds
//!   while a Delete shows and its window is active.
//!
//! While Delete is in flight, the header and terminal scrim use the same label from [`in_flight`] as the row.
//! The pane holds back the terminal's own notices (`session_pane.rs`) and turns its own
//! [`Spinner`](crate::components::Spinner).
//!
//! A success's own report outlives the row it was about: a notice the helm's reply carries (a checkout that could not
//! be archived, which R-74JV4 says is never silent) goes to the list's Delete notice band ([`super::delete_notice`]),
//! from [`start`]'s completion, which every ordinary Delete of this window passes through (an environment Delete's
//! completion is its own, `super::environment_delete`'s).
//!
//! A session in a disposable environment gets its own Delete in place of this one ([`super::environment_delete`]):
//! [`begin`] always asks it, in the lane the hosts read picks, [`question`] words it, and the answer
//! ([`confirming`]) sends it, with a way to ask the warned whole-environment question again at the same row or header
//! when the helm could not ask the environment's own Farhelm.
//!
//! The open session's header asks its own Delete question (`session_pane/header.rs`), and the Delete shortcut asks it
//! through the header, from these same functions ([`begin`]): beside the header's Delete button, and even for a session
//! with nothing alive, as R-PWN9D's header Delete does. A bulk Delete of the marked sessions (`super::bulk`) sends each
//! of them the request its row would, through [`start`], sharing the guard and status wording, and
//! an environment session's through `super::environment_delete`'s own start.
//!
//! **This window's own Delete or Replace is evidence.** The selection rules drop a selected session once a complete,
//! unfiltered listing proves it gone (`session::listing_proves_gone`), or once an available listing without it answers
//! a query that named it, with no cap having cut it away (`selection::absent_while_named`). That's how the list finds
//! out a filtered session was deleted elsewhere. A successful Delete or Replace from this window ([`confirmed_gone`]),
//! with the session gone from the store, counts as proof too, whatever query the helm serves. It is what proves a
//! filtered listing's loss of a session that the query in force does not name: a later query is in flight (the user
//! chose a filter while the Delete was on its way), or the helm refused the query naming it (`filters`'
//! `Choice::named`). Without it the pane would stay on the deleted session until the next reply, or the next query. A
//! Rename editor or a question about a hidden session deleted by an agent or the command line still stays open, since a
//! layer keeps the complete-listing rule, and the helm refuses what it then sends. Background uploads use the
//! list's verdict even after the selection changes (R-DYVZK), since they can't judge the query for themselves.

use std::collections::HashSet;
use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::ui_channel::SessionRow;
use farhelm_proto::{DeleteGuard, FailedRun, SessionDeleteOutcome};
use gpui::{App, BorrowAppContext as _, Context, Global, SharedString, Window};
use serde_json::Value;

use super::bulk::BulkStatement;
use super::{SessionList, delete_notice, environment, environment_delete, menu, outcome};
use crate::components::{HoverHelp, Tier};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, HelmMarker, NotStarted, OpKey, Outcome, Refusal, Work};
use crate::prompt::{Answer, Question};
use crate::session::{self, PerSession};

// ---- What a Delete of a row asks and sends ---------------------------------------------------------------------------

/// An ended agent with no terminal tabs needs no warning about stopping a program. Replacing it in a batch still
/// asks, since the old session and its output go, unless confirmations are skipped (R-4B1FS).
pub(super) fn shows_nothing_alive(row: &SessionRow) -> bool {
    guard(row) == DeleteGuard::NothingAlive
}

/// Freeze the guard from the row that supplied the warning, even if the user skipped that warning. Bulk Replace
/// uses the same rule on the host to check whether the live session would still get this guard.
pub(super) fn guard(row: &SessionRow) -> DeleteGuard {
    DeleteGuard::for_session(&row.info)
}

/// The question names what Delete will do to the session's terminal tabs and its main program. The three live
/// statuses share one wording because Delete kills the whole process tree in each case. Unknown status says the program
/// may still be running, and so does an Error that can leave a directly integrated agent running
/// ([`super::stop::may_run_after_error`]) until the listing shows that agent ended ([`super::stop::shows_agent_ended`]).
/// Then say only that it failed. The guard can count an agent as ended even when cleanup is unconfirmed (R-CF6Z6).
/// For terminal launches, name the failed launch. The program may have run before creation failed (R-NDD3T).
fn deleted_program(row: &SessionRow) -> String {
    use farhelm_proto::SessionStatus;
    let program = super::stop::program_word(row);
    match &row.info.status {
        SessionStatus::Running | SessionStatus::Waiting | SessionStatus::Idle => {
            format!("still running — deleting kills the {program}")
        }
        SessionStatus::Unknown => {
            format!("status unknown — the {program} may still be running and will be killed")
        }
        SessionStatus::Exited { .. } => {
            format!(
                "the {program} has already ended. Deleting removes the session and can stop background jobs"
            )
        }
        SessionStatus::Interrupted => format!(
            "a host reboot or a Farhelm update ended the {program}. Deleting discards this session"
        ),
        SessionStatus::Error { .. }
            if super::stop::may_run_after_error(row) && super::stop::shows_agent_ended(row) =>
        {
            format!("the {program} failed. Deleting discards the session")
        }
        SessionStatus::Error { .. } if super::stop::may_run_after_error(row) => {
            format!(
                "the {program} failed and may still be running. Deleting kills it and discards the session"
            )
        }
        SessionStatus::Error { .. } => {
            format!("the {program}'s launch failed. Deleting discards the session")
        }
    }
}

/// An interruption can leave a way back into the conversation even when no process remains.
/// The interruption alone matters here. A missing Resume offer must not make deletion silent.
pub(super) fn interrupted(row: &SessionRow) -> bool {
    row.info.status == farhelm_proto::SessionStatus::Interrupted
}

/// This holds even when Resume is unavailable today. The agent's own files are a separate matter.
pub(super) const RESUME_LOSS: &str =
    "You can't resume this interrupted session in Farhelm once it's deleted.";

/// Leave room for the session title after a long warning (R-66F7N).
pub(super) const SHORT_RESUME_LOSS: &str = "Once deleted, you can't resume in Farhelm.";

/// Only a single Delete can introduce the quoted title with "Delete anyway".
fn consequence(row: &SessionRow) -> String {
    let agent = if matches!(row.info.status, farhelm_proto::SessionStatus::Exited { .. }) {
        "deleting can stop background jobs. Delete anyway:".to_owned()
    } else {
        format!("{}:", deleted_program(row))
    };
    with_tabs("deleting", row.info.tabs.len(), &agent)
}

/// A bulk row already named the session. State the outcome even if the program exited.
pub(super) fn bulk_consequence(row: &SessionRow) -> BulkStatement {
    BulkStatement::new(with_tabs(
        "deleting",
        row.info.tabs.len(),
        &format!("{}.", deleted_program(row)),
    ))
}

/// A destructive question's consequence for a session with `tabs` terminal tabs: the tab clause first, saying that
/// `verb` ("deleting", "replacing") closes them and anything running inside, then the `agent` clause capitalized as the
/// next sentence; with no tabs, the agent clause alone, capitalized. Delete and Replace share the shape, as the old
/// app's `with_tabs` made them, so the two questions cannot drift apart in how they warn about tabs. The agent clauses
/// are the app's own lowercase words, never host text, so capitalizing the first letter is safe.
pub(super) fn with_tabs(verb: &str, tabs: usize, agent: &str) -> String {
    let mut chars = agent.chars();
    let agent: String = chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    });
    match tabs {
        0 => agent,
        1 => format!(
            "1 terminal tab is still open — {verb} closes it and anything running inside. {agent}"
        ),
        tabs => format!(
            "{tabs} terminal tabs are still open — {verb} closes them and anything running inside. {agent}"
        ),
    }
}

/// The row and header each know where to open a follow-up if the helm asks for different consent.
/// Opening a question leaves the refusal visible, even if a reconnect replaces the question.
pub(crate) type AskAgain = Rc<dyn Fn(Frozen, Mark, &mut App) -> bool>;

/// The two warnings authorize different requests. A run Farhelm can't identify needn't involve a damaged record,
/// and only the warning about a damaged record authorizes leaving an untracked process behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Warning {
    Unconditional,
    Force,
}

impl Warning {
    /// Only a helm marker can offer an override. The refusal's words may quote arbitrary host text.
    fn from_refusal(refusal: &Refusal) -> Option<Self> {
        if refusal.has(HelmMarker::DeleteConfirmForce) {
            Some(Self::Force)
        } else if refusal.has(HelmMarker::DeleteConfirmUnconditional) {
            Some(Self::Unconditional)
        } else {
            None
        }
    }

    /// Keep the warning short enough to leave room for the quoted title and checkout line (R-66F7N).
    fn consequence(self) -> &'static str {
        match self {
            Self::Unconditional => {
                "Farhelm can't verify what's still running. Deleting this session stops any \
                running agent or shell and closes all open terminal tabs."
            }
            Self::Force => {
                "Farhelm can't read a saved launch record. Deleting stops any tracked agent or shell \
                and closes all tracked terminal tabs. An untracked shell or host process may keep running."
            }
        }
    }
}

/// The initial guard comes from the row. An override warning replaces that guard with unconditional consent
/// for this same agent, and only a force warning permits skipping unreadable records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Frozen {
    pub(crate) key: String,
    pub(super) source: delete_notice::Source,
    pub(crate) guard: DeleteGuard,
    pub(crate) environment: Option<environment_delete::Asked>,
    pub(super) warning: Option<Warning>,
}

/// The Delete question for `row`, freezing `frozen`: the consequence first, then the title quoted on a line of its own
/// (so a long title can never push the consequence out of view), then, for a session in a managed checkout, what
/// happens to the checkout. Ported from the old row's question with its wording; Cancel keeps the prompt's own wording.
/// An environment session's question is its lane's instead: the lane's consequence, the environment's name and the
/// quoted title on one line, no checkout line, and the lane's answer ([`environment_delete`]). The whole lane starts on
/// Cancel because it can destroy other sessions and their work. That also gives the delayed re-ask its harmless first
/// answer. A warning after an ordinary Delete also starts on Cancel because the first press didn't cover the
/// risk the helm just reported.
/// Interrupted sessions also explain the loss of Resume after any lane or override warning.
///
/// The environment's name must stay off the consequence's line. The prompt draws a line of the app's own words whole
/// and lets a line that names a host value shrink and scroll (R-66F7N), so with the name beside it a long title
/// squeezed the warning that the whole sandbox goes out of sight. The name comes before the title for the same reason,
/// and they share a line because the question's keys scroll only its first host-value line.
pub(crate) fn question(row: &SessionRow, mut frozen: Frozen) -> Question<Frozen> {
    let key = frozen.key.clone();
    // An override can be asked after a rename. Keep the name that this question shows.
    if frozen.source.title.raw() != row.info.title || frozen.source.host != row.host {
        frozen.source.title = HostText::from_host(row.info.title.as_str());
        frozen.source.host = row.host;
    }
    let title = frozen.source.title.clone();
    let environment = frozen.environment.clone();
    let warning = frozen.warning;
    let answer = match &environment {
        Some(asked) => asked.answer(),
        None if warning.is_some() => Answer::new(
            "Delete anyway",
            HoverHelp::tooltip("Delete this session despite the warning"),
            Tier::Danger,
        ),
        None => Answer::new(
            "Confirm delete",
            HoverHelp::tooltip("Delete this session and its state now"),
            Tier::Danger,
        ),
    };
    let question = Question::new("Delete session", answer, frozen);
    // A lane warning must come first. The ordinary program line introduces the title, so it comes last.
    let warn = |question: Question<Frozen>, warning: &'static str| {
        if interrupted(row) {
            question.line(warning)
        } else {
            question
        }
    };
    let question = match &environment {
        Some(asked) => {
            // The sandbox warning can take nine lines. Leave room for at least one line of the name.
            let question = warn(question.line(asked.lane_consequence()), SHORT_RESUME_LOSS);
            if asked.lane == environment_delete::Lane::Whole {
                question.starts_on_cancel()
            } else {
                question
            }
        }
        None => match warning {
            Some(warning) => {
                warn(question.line(warning.consequence()), SHORT_RESUME_LOSS).starts_on_cancel()
            }
            None => warn(question, RESUME_LOSS).line(consequence(row)),
        },
    };
    let named = HostSentence::new(SharedString::from(format!("session-delete-title-{key}")));
    let named = match &environment {
        Some(asked) => asked.named(named),
        None => named,
    };
    let question = question
        .line(named.text("\"").host(&title).text("\""))
        .keeps_focus_on_empty_click();
    if environment
        .as_ref()
        .is_some_and(|asked| asked.lane == environment_delete::Lane::Whole)
    {
        // Preserve the displayed title and failed-run guard, even if the row
        // leaves a partial listing while the question stays open.
        let original = row.clone();
        question.refresh_on_change(move |frozen, cx| {
            let store = session::current_store(cx)?;
            if !frozen
                .environment
                .as_ref()?
                .reconnected(store.read(cx).collections())
            {
                return None;
            }
            let mut next = frozen.clone();
            // After an unasked Delete, frozen still carries the first request's guard.
            // The agent may have failed before the whole-environment question opened.
            next.guard = guard(&original);
            next.environment.as_mut()?.lane = environment_delete::Lane::Session;
            Some(self::question(&original, next))
        })
    } else if environment.is_none() && row.info.working_copy.is_some() {
        // Only the supervisor knows which other sessions still use the checkout.
        question.line(MANAGED_CHECKOUT)
    } else {
        question
    }
}

/// What a Delete question says about a session in a managed checkout: the row's question, the bulk question
/// (`super::bulk`) and the approval card for an agent's Delete (`approvals::model`) alike. It names both what
/// happens while other sessions use the checkout and what happens with its last one, so it stays true however many
/// sessions come and go while a question waits.
pub(crate) const MANAGED_CHECKOUT: &str = "The managed checkout stays while another session uses it. When its last \
                                           session is deleted, its folder moves to the trash; no files are deleted.";

// ---- Starting a Delete -----------------------------------------------------------------------------------------------

impl SessionList {
    /// Delete `target`'s row at `mark`: delete it after ordinary completion or when confirmations are skipped (with
    /// the exceptions of R-CR7XB, [`asks_row`]), and otherwise ask, beside the row's menu button while the row is in
    /// the list's view and centered when it is not (scrolled away).
    /// Called after checking that the live session accepts a new action. The screenshot goldens ask without a click.
    pub(crate) fn delete(
        &mut self,
        target: &menu::Actionable,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let again = self.ask_again_at_row(window, cx);
        if let Some(ask) = begin(target, Asks::AliveOrInterrupted, &again, cx) {
            self.ask_about_row(&target.key, ask, mark, confirming(again), window, cx);
        }
    }

    /// A follow-up belongs beside the same row, or in the center if the user scrolled it away while waiting.
    /// Scrolling alone doesn't count as moving on (R-8E0C9).
    fn ask_again_at_row(&self, window: &Window, cx: &Context<Self>) -> AskAgain {
        let (list, handle) = (cx.weak_entity(), window.window_handle());
        Rc::new(move |frozen: Frozen, mark: Mark, cx: &mut App| {
            let Some(target) = menu::actionable(&frozen.key, cx) else {
                return false;
            };
            let list = list.clone();
            handle
                .update(cx, move |_, window, cx| {
                    let key = frozen.key.clone();
                    list.update(cx, |list, cx| {
                        let again = list.ask_again_at_row(window, cx);
                        list.ask_about_row(
                            &key,
                            || question(&target.row, frozen.clone()),
                            &mark,
                            confirming(again),
                            window,
                            cx,
                        )
                    })
                    .unwrap_or(false)
                })
                .unwrap_or(false)
        })
    }
}

/// How readily a Delete asks where it was pressed, beyond the Deletes that ask from everywhere ([`asks_row`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asks {
    /// The row menu and marked bar ask about live work and interruptions unless skipped.
    AliveOrInterrupted,
    /// Unless the preference skips questions: the header's Delete and its shortcut (R-PWN9D).
    UnlessSkipped,
    /// Whatever the preference says: the Mac's Cmd+W right after a shown terminal tab went, which was most likely meant
    /// for that tab (R-X3S14).
    Always,
}

/// Whether the drawn Delete requires confirmation, before anything is sent: [`asks_row`] for one session's own
/// Delete. `pressed` says where it was pressed.
pub(super) fn asks(target: &menu::Actionable, pressed: Asks) -> bool {
    asks_row(
        &target.row,
        target.environment_delete.is_some(),
        target.skips_questions,
        pressed,
    )
}

/// The one policy for whether a Delete of `row` asks, shared by the single Delete ([`asks`]) and each row of a bulk
/// Delete (`super::bulk`), so that no way to delete a session can miss the Deletes that always ask (R-CR7XB): an
/// environment session's (`is_environment`, in either lane) and those [`always_asks`] names from the row. Anything else
/// depends on where Delete was pressed (`pressed`, [`Asks`]) and on whether the preference skips questions
/// (`skips_questions`).
///
/// Every argument must come from the frame the user pressed in, the preference included: the answer decides whether
/// that press alone is the user's consent (R-MSEN9).
pub(crate) fn asks_row(
    row: &SessionRow,
    is_environment: bool,
    skips_questions: bool,
    pressed: Asks,
) -> bool {
    is_environment
        || always_asks(row)
        || match pressed {
            Asks::AliveOrInterrupted => {
                !skips_questions && (interrupted(row) || !shows_nothing_alive(row))
            }
            Asks::UnlessSkipped => !skips_questions,
            Asks::Always => true,
        }
}

/// The exceptions to Skip session confirmations that Delete and Replace share (R-CR7XB). Both ask when the last
/// known status is no longer reliable. Keep the exceptions together for individual actions, marked sessions and the
/// header's Delete help. The list doesn't show a session's tabs, and on a Mac a ⌘W intended for a tab can reach
/// Delete instead. Either action would end every program running in those tabs (R-PAD9D).
///
/// A tab can open between the last frame and the press. Even when the question is skipped, [`guard`] uses
/// the row that supplied this decision, so seeing no tabs still gives the request a tab precondition (R-9BG71).
pub(crate) fn always_asks(row: &SessionRow) -> bool {
    !row.info.tabs.is_empty() || last_status_unreliable(row)
}

/// Whether the last known status is no longer reliable. The supervisor cannot tell what the agent is doing, so the
/// agent may still be running (R-A2A3P, R-8F034). The row shows no status then, or only the waiting mark of a
/// blocked session. A skipped question authorizes only what the screen showed (R-MSEN9), and neither says that the
/// status is lost, so the Delete or Replace question is where the user learns of it.
///
/// Use the row's authoritative flag (R-8F034, R-PR742). Asking on every Unknown would also warn during an
/// ordinary supervisor restart.
fn last_status_unreliable(row: &SessionRow) -> bool {
    row.info.status == farhelm_proto::SessionStatus::Unknown
        && !row.info.has_provisional_unknown_status()
}

/// Start a Delete from the activated control's snapshot. If it [`asks`], defer the request and return the question
/// builder for [`confirming`]. Otherwise send at once with the guard of the row as drawn. Either way, the
/// caller supplies the same place to ask again if the helm reports a risk the row didn't show.
pub(crate) fn begin<'a>(
    target: &'a menu::Actionable,
    pressed: Asks,
    again: &AskAgain,
    cx: &mut App,
) -> Option<impl Fn() -> Question<Frozen> + use<'a>> {
    let frozen = Frozen {
        key: target.key.clone(),
        source: delete_notice::Source::from_row(&target.row),
        guard: guard(&target.row),
        environment: target.environment_delete.clone(),
        warning: None,
    };
    if !asks(target, pressed) {
        send_delete(frozen, Some(again.clone()), cx);
        return None;
    }
    Some(move || question(&target.row, frozen.clone()))
}

/// A reconnect can narrow a whole-environment question to a session and make another offer necessary.
/// An ordinary override spends the only offer, even if the reply carries a different marker.
pub(crate) fn confirming(
    again: AskAgain,
) -> impl FnOnce(Frozen, &mut Window, &mut App) + Clone + 'static {
    move |frozen: Frozen, _: &mut Window, cx: &mut App| {
        if frozen.environment.is_some() {
            environment_delete::send(frozen, Some(again), cx);
        } else {
            let follow_up = frozen.warning.is_none().then_some(again);
            send_delete(frozen, follow_up, cx);
        }
    }
}

/// Keep the agent check even on a force override. Add it and any failed run to the
/// actual path only. The route shown on a refusal must keep internal ids out of the UI.
pub(super) fn with_target(
    path: ApiPath,
    run: Option<FailedRun>,
    agent: Option<&str>,
) -> Result<ApiPath, PathError> {
    let path = match agent {
        Some(id) => path.with_query(&[("expected_agent_instance", id)])?,
        None => path,
    };
    match run {
        Some(run) => path.with_query(&[("failed_run", &run.to_string())]),
        None => Ok(path),
    }
}

/// The ordinary session Delete, `DELETE /api/sessions/{id}`, carries the guard frozen when the user saw the row
/// or question, even if a different run now shows the same status.
///
/// The helm refuses this for a session in a disposable environment, whose Delete states what happens to the environment
/// and asks for it with a flag of its own ([`environment_delete::command`]). The row's, the header's, the shortcut's
/// and the bulk Delete send that one instead.
pub(crate) fn command(
    session: &str,
    guard: DeleteGuard,
    agent: Option<&str>,
) -> Result<Command, PathError> {
    let flag = match guard {
        DeleteGuard::NothingAlive => Some("only_if_nothing_alive"),
        DeleteGuard::AgentEnded => Some("only_if_agent_ended"),
        DeleteGuard::NoTabs | DeleteGuard::FailedRun { .. } => {
            guard.refuse_if_tabs_open().then_some("refuse_if_tabs_open")
        }
        DeleteGuard::Unconditional => None,
    };
    command_with_flag(session, guard, flag, agent)
}

/// Force uses the same route and progress as an unconditional Delete, with its own query flag and no run check.
fn command_with_flag(
    session: &str,
    guard: DeleteGuard,
    flag: Option<&str>,
    agent: Option<&str>,
) -> Result<Command, PathError> {
    let path = ApiPath::api(&["sessions", session])?;
    let (path, shown) = match flag {
        Some(flag) => (
            path.with_query(&[(flag, "true")])?,
            format!("DELETE /api/sessions/[session]?{flag}=true"),
        ),
        None => (path, "DELETE /api/sessions/[session]".to_owned()),
    };
    Ok(Command::new(
        Work::Delete(guard),
        Method::Delete,
        with_target(path, guard.failed_run(), agent)?,
        None,
        shown,
    ))
}

/// Send one session's Delete through the operation store. A session that already has a request in flight sends
/// nothing, since R-DEXZZ lets each session exclude its own competing actions, and its row says so
/// ([`super::bulk::not_sent`]).
fn send_delete(frozen: Frozen, again: Option<AskAgain>, cx: &mut App) {
    if let Err(refused) = start(&frozen, again, |_| {}, cx) {
        super::bulk::not_sent(
            &frozen.key,
            Work::Delete(frozen.guard),
            "Delete",
            refused,
            cx,
        );
    }
}

/// [`send_delete`] for a caller that has to know what happened: the bulk Delete (`super::bulk`), which shows a refused
/// start on the row and moves its host's queue on when each Delete settles. Says why nothing was sent, and otherwise
/// runs `then` once the Delete has settled, after its answer was noted for automatic selection ([`timed_out`]) and a
/// success was recorded for selection and the session pane ([`confirmed_gone`]), its
/// trash cue played and its notice, if the reply carried one, put in the list's Delete notice band
/// ([`delete_notice`]); a reset drops `then` with the Delete's own waiting.
///
/// Every ordinary Delete this window sends goes through here, so this completion is the one place its result reaches
/// the band: the row's, the header's, the shortcut's and the bulk Delete's alike. An environment Delete settles in
/// `super::environment_delete`, which reaches the band its own way. Only the first request for an individual
/// session supplies `again`. A batch or an override leaves any refusal on the row without asking.
pub(super) fn start(
    frozen: &Frozen,
    again: Option<AskAgain>,
    then: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) -> Result<(), NotStarted> {
    let deleted = frozen.key.clone();
    let source = frozen.source.clone();
    let labels = delete_notice::Labels::capture(&deleted, Some(&source), cx);
    let request = match frozen.warning {
        Some(Warning::Force) => command_with_flag(
            &deleted,
            DeleteGuard::Unconditional,
            Some("force_damaged_records"),
            source.agent_instance.as_deref(),
        ),
        None | Some(Warning::Unconditional) => {
            command(&deleted, frozen.guard, source.agent_instance.as_deref())
        }
    };
    super::start_request(
        &OpKey::session(&deleted),
        request,
        cx,
        move |settled, cx| {
            record_answer(&deleted, &settled.outcome, cx);
            if let Outcome::Done(reply) = &settled.outcome {
                record_removal(&deleted, cx);
                let outcome = decode(reply.as_ref());
                crate::trash::cue::archived(outcome.as_ref(), cx);
                // A checkout the host could not archive is never silent (R-74JV4).
                if let Some(outcome) = outcome {
                    delete_notice::publish(labels, outcome, cx);
                }
            } else if let Outcome::Refused(refusal) = &settled.outcome
                && !settled.user_moved_on
                && let Some(again) = again
                && let Some(warning) = Warning::from_refusal(refusal)
                && source.still_current(&deleted, cx)
            {
                // Keep the refusal even when the question opens.
                // It may be the only place the user can find the damaged record's path.
                again(
                    Frozen {
                        key: deleted,
                        source,
                        guard: DeleteGuard::Unconditional,
                        environment: None,
                        warning: Some(warning),
                    },
                    Mark::take(cx),
                    cx,
                );
            }
            then(cx);
        },
    )
    .inspect_err(|refused| {
        if let NotStarted::Path(_) = refused {
            tracing::warn!("a session key that cannot be a path segment was not deleted");
        }
    })
}

/// A Delete's success `reply`, the route's own answer, read as its outcome ([`SessionDeleteOutcome`]): `None` for no
/// reply or a body that does not read as one. Decoded once per completion, for both the trash cue and the band, and
/// for an environment Delete's count (`environment_delete`).
pub(super) fn decode(reply: Option<&Value>) -> Option<SessionDeleteOutcome> {
    reply.and_then(|reply| serde_json::from_value::<SessionDeleteOutcome>(reply.clone()).ok())
}

/// Remember a successful Delete (including an environment Delete's 404) or a successful Replace's source.
/// Only new evidence needs to wake the pane and the upload queues.
pub(super) fn record_removal(key: &str, cx: &mut App) {
    if confirmed_gone(key, cx) {
        return;
    }
    cx.update_default_global::<ConfirmedGone, _>(|removed, cx| {
        removed.0.current(cx).commands.insert(key.to_owned());
    });
}

/// Removal evidence the session pane and upload queues can't recover from the listing alone. A selection change
/// can already have replaced the query that proved removal by the time their observers run.
/// A reset's new store is read afresh. Kept app-wide like the selection itself (one window).
#[derive(Default)]
pub(crate) struct ConfirmedGone(PerSession<Removals>);

impl Global for ConfirmedGone {}

/// A successful Delete or Replace still counts if an older row lingers after a failed read. An omission
/// under a query naming the open session (R-269TH) can instead end with that same session reappearing.
#[derive(Default)]
struct Removals {
    commands: HashSet<String>,
    named: Option<String>,
    /// The list's verdicts after the Replace guard. The pane can release a parked view on the earlier
    /// named omission, even while Replace holds its source open. That omission alone can't interrupt an upload.
    settled: HashSet<String>,
}

/// Keep the selected session's removal across the automatic switch, until its row returns. This evidence
/// is for background work only. Feeding it back into selection would prejudge a new query (R-269TH).
pub(super) fn record_settled_removal(gone: Option<&str>, cx: &mut App) {
    let Some(store) = session::current_store(cx) else {
        return;
    };
    let collections = store.read(cx).collections();
    let new = gone.filter(|key| !recorded_gone(key, cx));
    if new.is_none()
        && !removals(cx).is_some_and(|removed| {
            removed
                .settled
                .iter()
                .any(|key| collections.get::<SessionRow>(key).is_some())
        })
    {
        return;
    }
    cx.update_default_global::<ConfirmedGone, _>(|removed, cx| {
        let settled = &mut removed.0.current(cx).settled;
        let collections = store.read(cx).collections();
        settled.retain(|key| collections.get::<SessionRow>(key).is_none());
        if let Some(key) = new {
            settled.insert(key.to_owned());
        }
    });
}

/// Read without notifying, since upload queues observe this same global.
fn removals(cx: &App) -> Option<&Removals> {
    cx.try_global::<ConfirmedGone>()
        .and_then(|removed| removed.0.read(cx))
}

/// A command or the list proved removal. The caller must also check that the store has no row.
pub(crate) fn recorded_gone(key: &str, cx: &App) -> bool {
    removals(cx)
        .is_some_and(|removed| removed.commands.contains(key) || removed.settled.contains(key))
}

/// The open session an answered query proved missing, until its row comes back or another omission takes
/// its place. Only the pane needs this after the query changes. Selection always judges the current query
/// afresh, including on a quick switch.
pub(crate) fn named_omission(cx: &App) -> Option<&str> {
    removals(cx)?.named.as_deref()
}

/// Carry one named omission through the selection change. Writing the global wakes the pane, so a repeated
/// observation while Replace holds the source open should leave it alone.
pub(super) fn set_named_omission(key: Option<&str>, cx: &mut App) {
    if named_omission(cx) != key {
        cx.update_default_global::<ConfirmedGone, _>(|removed, cx| {
            removed.0.current(cx).named = key.map(str::to_owned);
        });
    }
}

/// Whether a command confirmed removal of `key` even on a partial listing. Callers must check for a row too.
///
/// NOTE: The list's settle on the Delete's own settling sees the record only because GPUI runs the operation store's
/// observers when the update that settled the Delete returns, after its completion recorded the key here.
/// `session_pane/carried_tests.rs`'s `this_windows_delete_proves_its_session_gone_while_a_later_query_is_in_flight`
/// fails if that order changes, or if this record stops counting.
pub(crate) fn confirmed_gone(key: &str, cx: &App) -> bool {
    removals(cx).is_some_and(|removed| removed.commands.contains(key))
}

/// Take note of the helm's answer to this window's Delete of `key`, for [`timed_out`]: from the ordinary Delete's
/// completion and from an environment Delete's (`environment_delete`). A host timeout adds the session, since that
/// Delete may still finish. Any other answer is a later word on it and takes the session out again.
pub(super) fn record_answer(key: &str, outcome: &Outcome, cx: &mut App) {
    let carries_on =
        matches!(outcome, Outcome::Refused(refusal) if refusal.status == environment::CARRIES_ON);
    cx.update_default_global::<TimedOut, _>(|timed_out, cx| {
        let keys = timed_out.0.current(cx);
        if carries_on {
            keys.insert(key.to_owned());
        } else {
            keys.remove(key);
        }
    });
}

/// The sessions whose latest Delete from this window the helm answered with its host timeout, under the current UI
/// session. Kept app-wide and per UI session as [`ConfirmedGone`] is.
#[derive(Default)]
struct TimedOut(PerSession<HashSet<String>>);

impl Global for TimedOut {}

/// The sessions whose Delete from this window may still finish although the helm has stopped waiting for it, which
/// automatic selection skips (R-6B2BH): such a session is listed as usual, and opening it would put the user in one
/// that is about to go.
///
/// If the Delete fails after all, its session stays in here until another Delete of it gets an answer or the UI session
/// is reset. That is harmless, since the user can still open it.
pub(super) fn timed_out(cx: &mut App) -> HashSet<String> {
    cx.update_default_global::<TimedOut, _>(|timed_out, cx| timed_out.0.current(cx).clone())
}

// ---- What the row shows ----------------------------------------------------------------------------------------------

/// Whether `key` has any request in flight, whatever its kind, or is held for a bulk action not sent yet
/// ([`crate::operations::Operations::hold_queued`]): then every lifecycle command of the session (Rename, Replace, Stop and
/// Delete) is refused ([`super::menu::actionable`]) and its menu draws them unavailable, as R-DEXZZ (a pending
/// request refuses another lifecycle action) asks.
pub(crate) fn busy(key: &str, cx: &App) -> bool {
    outcome::in_flight(key, cx).is_some()
}

/// The row, header and terminal scrim all describe the same pending Delete. The guard says which processes the
/// request is allowed to stop, even while a bulk Delete is held before sending. The session's launch names the
/// program the Delete can stop. A filtered or truncated listing can omit an open session, so the
/// pending label uses "Stopping…" if the program is unavailable.
///
/// Environment Delete covers all the session's processes. Its label follows the current session row, or says
/// "Deleting…" when that row is gone.
pub(crate) fn in_flight(key: &str, cx: &App) -> Option<&'static str> {
    let work = outcome::in_flight(key, cx)?;
    let store = session::current_store(cx);
    let row = store
        .as_ref()
        .and_then(|store| store.read(cx).collections().get::<SessionRow>(key));
    let guard = match work {
        Work::Delete(guard) => guard,
        Work::EnvironmentDelete => row.map(guard).unwrap_or(DeleteGuard::NothingAlive),
        _ => return None,
    };
    Some(match guard {
        DeleteGuard::Unconditional | DeleteGuard::NoTabs | DeleteGuard::FailedRun { .. } => {
            match row {
                Some(row) if row.info.launch.is_shell() => "Stopping shell…",
                Some(row) if super::stop::is_plain_command(row) => "Stopping command…",
                Some(_) => "Stopping agent…",
                None => "Stopping…",
            }
        }
        DeleteGuard::AgentEnded => "Stopping tabs…",
        DeleteGuard::NothingAlive => "Deleting…",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_list::availability::Availability;
    use crate::session_list::lifecycle_tests::opencode_command;
    use crate::session_list::tests::session;
    use serde_json::json;

    /// The single question and a row in a batch must agree about what Delete kills, even when a
    /// declared agent uses the same generic status reader as a plain command.
    #[test]
    fn delete_names_the_command_only_without_a_declaration() {
        for (declared, program) in [(false, "command"), (true, "agent")] {
            let row = opencode_command(declared).row();
            let words = format!("Still running — deleting kills the {program}");
            assert_eq!(consequence(&row), format!("{words}:"));
            assert_eq!(bulk_consequence(&row).text().as_ref(), format!("{words}."));
        }
    }

    /// Delete's question must agree with the session row about what is running. A running, unknown or failed Bash
    /// session names the shell in the consequence. A running agent session still names the agent.
    #[test]
    fn a_shell_sessions_delete_question_names_the_shell() {
        let bash = json!({
            "kind": "agent",
            "selection": {"harness": "bash", "permissions": null},
            "start": ["bash", "{farhelm_args}"],
            "resume": null,
        });
        let shell = session("a").launch(bash.clone()).row();
        assert_eq!(
            consequence(&shell),
            "Still running — deleting kills the shell:"
        );
        assert_eq!(
            bulk_consequence(&shell).text().as_ref(),
            "Still running — deleting kills the shell."
        );
        let unknown = session("a")
            .launch(bash.clone())
            .status(json!({"state": "unknown"}))
            .row();
        assert_eq!(
            consequence(&unknown),
            "Status unknown — the shell may still be running and will be killed:"
        );
        let failed = session("a")
            .launch(bash)
            .status(json!({"state": "error", "detail": "no such program"}))
            .row();
        assert_eq!(
            consequence(&failed),
            "The shell's launch failed. Deleting discards the session:"
        );
        assert_eq!(
            consequence(&session("a").row()),
            "Still running — deleting kills the agent:"
        );
    }

    /// A Delete must ask for exactly the precondition its confirmation showed, or a session that became more alive
    /// since would be killed instead of refused (the old app's `api::delete_url`). Specified: an unconditional Delete
    /// carries no flag, and each guard that asks for something carries its own flag, on the session's own path.
    #[test]
    fn each_delete_guard_asks_for_its_own_precondition() {
        for (guard, path) in [
            (DeleteGuard::Unconditional, "/api/sessions/a"),
            (
                DeleteGuard::NoTabs,
                "/api/sessions/a?refuse_if_tabs_open=true",
            ),
            (
                DeleteGuard::AgentEnded,
                "/api/sessions/a?only_if_agent_ended=true",
            ),
            (
                DeleteGuard::NothingAlive,
                "/api/sessions/a?only_if_nothing_alive=true",
            ),
        ] {
            let built = command("a", guard, None).unwrap();
            assert_eq!(built.work(), Work::Delete(guard));
            assert_eq!(built.path().as_str(), path, "{guard:?}");
        }
    }

    /// Neither override gives permission to delete a replacement. The force
    /// flag changes the record checks while keeping the same agent.
    #[test]
    fn delete_overrides_keep_the_displayed_agent() {
        let guard = DeleteGuard::Unconditional;
        let normal = command("a", guard, Some("second")).unwrap();
        let force =
            command_with_flag("a", guard, Some("force_damaged_records"), Some("second")).unwrap();
        assert_eq!(
            normal.path().as_str(),
            "/api/sessions/a?expected_agent_instance=second"
        );
        assert_eq!(
            force.path().as_str(),
            "/api/sessions/a?force_damaged_records=true&expected_agent_instance=second"
        );
    }

    /// A directly integrated agent's Error row never promises that nothing runs, while a terminal agent's counts as
    /// ended; and no failed session's question says that its program never started.
    ///
    /// Why it matters: an Antigravity (Farhelm) session shows Error when its program started but its protocol session
    /// failed, and that agent's process stays, idle, until the user stops, replaces or deletes the session (R-NDD3T, the
    /// supervisor's R-N0Z5E). Treating that row as an ended agent made every consent drawn from it a guard the
    /// supervisor refuses for the very agent the row showed (R-9BG71): Stop answered "running again", and Delete and
    /// Replace answered "still running", so the app could not end it at all. A terminal agent's Error counts as ended
    /// (R-NDD3T), so its row keeps the guards that refuse an agent started behind the user's back. It does not prove
    /// that nothing ran: a create that failed after its program started keeps its session in the same state when its
    /// cleanup could not be confirmed, and telling the user then that the agent never started would be false.
    ///
    /// A cached direct Error may lack the run id. Require an explicit refusal for that case while still guarding
    /// against new tabs independently. Delete asks unless confirmations are skipped and says the agent may still
    /// run. Replace says the same, Restart's reason says the agent failed, and an environment's Stop names the agent.
    /// A terminal agent's Error row keeps Stop's agent guard, deletes under the nothing-alive guard and says its launch
    /// failed. An environment's Stop names nothing left to stop. Delete's, Replace's and Restart's words for a failed
    /// agent of either kind and for a failed shell never contain "never started".
    #[test]
    fn a_direct_agents_error_row_does_not_promise_that_nothing_runs() {
        let error =
            json!({"state": "error", "detail": "the agent ended before its session opened"});
        let direct = session("a")
            .agent_kind("antigravity-acp")
            .status(error.clone())
            .row();
        let terminal = session("a")
            .agent_kind("claude")
            .status(error.clone())
            .row();
        let shell = session("a")
            .launch(json!({
                "kind": "agent",
                "selection": {"harness": "bash", "permissions": null},
                "start": ["bash", "{farhelm_args}"],
                "resume": null,
            }))
            .status(error)
            .row();

        let stop = super::super::stop::guard(&direct, false);
        assert!(!stop.refuse_if_agent_running);
        assert!(stop.refuse_if_tabs_open);
        assert_eq!(stop.failed_run, Some(FailedRun::Unknown));
        assert!(!shows_nothing_alive(&direct));
        assert_eq!(
            command("a", guard(&direct), None).unwrap().path().as_str(),
            "/api/sessions/a?refuse_if_tabs_open=true&failed_run=unknown"
        );
        assert_eq!(
            consequence(&direct),
            "The agent failed and may still be running. Deleting kills it and discards the session:"
        );
        assert!(
            super::super::replace::consequence(&direct)
                .starts_with("The agent failed and may still be running"),
            "{}",
            super::super::replace::consequence(&direct)
        );

        assert!(
            super::super::restart::menu_description(&direct, Availability::Available)
                .accessible_name()
                .contains("agent failed"),
            "Restart's reason must not say the agent never started"
        );
        assert_eq!(
            super::super::environment::stop_target(&direct),
            crate::environment_ui::StopTarget::ProgramWithoutTabs("agent")
        );

        assert!(super::super::stop::guard(&terminal, false).refuse_if_agent_running);
        assert_eq!(super::super::stop::guard(&terminal, false).failed_run, None);
        assert!(
            super::super::restart::menu_description(&terminal, Availability::Available)
                .accessible_name()
                .contains("agent's launch failed")
        );
        assert_eq!(
            super::super::environment::stop_target(&terminal),
            crate::environment_ui::StopTarget::EndedWithoutTabs
        );
        assert!(shows_nothing_alive(&terminal));
        assert_eq!(guard(&terminal), DeleteGuard::NothingAlive);
        assert_eq!(
            consequence(&terminal),
            "The agent's launch failed. Deleting discards the session:"
        );
        assert!(
            super::super::replace::consequence(&terminal).starts_with(
                "The agent's launch failed, but replacing still discards any conversation"
            ),
            "{}",
            super::super::replace::consequence(&terminal)
        );
        assert!(
            super::super::replace::consequence(&shell).starts_with("The shell's launch failed"),
            "{}",
            super::super::replace::consequence(&shell)
        );

        for (label, row) in [("direct", &direct), ("agent", &terminal), ("shell", &shell)] {
            for said in [
                consequence(row),
                super::super::replace::consequence(row),
                super::super::restart::menu_description(row, Availability::Available)
                    .accessible_name()
                    .to_string(),
                super::super::restart::hover_help(row, Availability::Available, "help")
                    .accessible_name()
                    .to_string(),
            ] {
                assert!(!said.contains("never started"), "{label}: {said}");
            }
        }
    }

    /// A failed agent can count as ended for consent even when Farhelm couldn't confirm cleanup (R-CF6Z6).
    /// Keep the ended-agent guards, but say only that the agent failed. With a tab open, both Delete and
    /// Replace with must still warn about closing it before they describe what the user will lose.
    #[test]
    fn an_ended_direct_agents_error_row_takes_the_ended_agent_consents() {
        let run = "ab".repeat(16);
        let ended = session("a").ended_failed_direct(&run).row();
        assert!(super::super::stop::shows_agent_ended(&ended), "the premise");

        let stop = super::super::stop::guard(&ended, false);
        assert!(stop.refuse_if_agent_running);
        assert!(stop.refuse_if_tabs_open);
        assert_eq!(stop.failed_run, None);
        assert!(shows_nothing_alive(&ended));
        assert_eq!(guard(&ended), DeleteGuard::NothingAlive);
        assert_eq!(
            command("a", guard(&ended), None).unwrap().path().as_str(),
            "/api/sessions/a?only_if_nothing_alive=true"
        );
        assert_eq!(
            consequence(&ended),
            "The agent failed. Deleting discards the session:"
        );
        assert_eq!(
            super::super::replace::consequence(&ended),
            "The agent failed, but replacing still discards any conversation the session could resume; \
             a fresh session with the same folder and settings takes its place:"
        );
        assert!(
            super::super::restart::menu_description(&ended, Availability::Available)
                .accessible_name()
                .contains("agent failed"),
            "Restart's reason must not say the agent never started"
        );
        assert_eq!(
            super::super::environment::stop_target(&ended),
            crate::environment_ui::StopTarget::EndedWithoutTabs
        );

        let mut tabbed = ended.clone();
        tabbed.info.tabs = vec![farhelm_proto::TabInfo {
            id: "t".into(),
            number: None,
        }];
        assert_eq!(guard(&tabbed), DeleteGuard::AgentEnded);
        assert_eq!(
            consequence(&tabbed),
            "1 terminal tab is still open — deleting closes it and anything running inside. \
             The agent failed. Deleting discards the session:"
        );
        let (warning, guard) = super::super::replace::launcher_warning(&tabbed);
        assert_eq!(guard, DeleteGuard::AgentEnded);
        let warning = warning.expect("Replace with must warn about the open tab");
        assert!(warning.starts_with("1 terminal tab is still open — replacing closes it"));
        assert!(
            warning.contains("The agent failed, but replacing still discards any conversation")
        );
        assert!(!warning.contains("has ended"), "{warning}");
    }
}
