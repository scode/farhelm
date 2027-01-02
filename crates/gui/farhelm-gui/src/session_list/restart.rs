//! A session's plain Restart: whether it is offered and why not, whether it asks, what the question says, the consent
//! the request carries, and how its wait and its refusal show.
//!
//! R-75ND8, R-3XDE5: Restart asks the agent to resume the session's conversation in the same directory. The offer
//! describes what Farhelm can request (see R-X7AK4 for the lookup exception).
//!
//! Ported from the old app's `restart_consequence`, `restart_prompt_stops_agent` (`status.rs`), the header's Restart button,
//! `direct_restart_stops_agent`, `offer_clause`, `feedback_note`, `not_captured_clause` and `restart_button_label`
//! (`session_view.rs`), and `restart_session` (`api.rs`) at the reference commit. The old row menu had no Restart, and
//! neither does this app's: the open session's header and its interrupted card offer it for one session, and the marked
//! bar's Restart/Replace (`super::bulk`) sends it for each marked session that can resume. Here's the TLDR of the
//! rules:
//!
//! - **Offered only when the conversation can be resumed.** The supervisor supplies `restart_offer`. A retired agent
//!   can't be relaunched regardless of that offer. An unavailable Restart stays greyed but focusable, and its hover
//!   help says why ([`hover_help`]), so the reason stays reachable. Where the user can supply the missing conversation,
//!   point to Restart with… before suggesting Replace. Direct agents give no timing for a missing capture.
//!   Claude (Farhelm) can't take a manual ID, so suggest New to keep the old history. The others can reopen
//!   a conversation by ID with a launch whose agent can continue it ([`not_captured_clause`], [`restart_with_pointer`]).
//! - **Ask to stop only while the agent reads working.** Running and Waiting with known background work ask first,
//!   unless Skip session confirmations is on. A question by itself doesn't mean a Restart interrupts work.
//! - **The consent is what the user was shown.** The stop question opens only on a working agent and says it is stopped
//!   first, so a confirmed question authorizes that; a click that asked nothing authorizes it only when Skip session
//!   confirmations let a working agent go ahead unasked. The supervisor refuses a restart of a working agent without
//!   that consent, so an agent that turned working after the click is refused rather than stopped unconfirmed
//!   (R-9BG71). A chat listed as unknown can turn out to be working when Restart reaches its host (R-2AHS7).
//! - **Stopping work and starting it are separate decisions.** Even the recovery card checks whether a resumed
//!   goal could start work without a prompt. Only the helm can tell us what the supervisor found.
//! - **A host change comes first.** Restart waits for one ([`super::menu::launch_wait`]).
//! - **Restart progress (R-N3XXK).** Keep [`super::outcome`]'s clock through an inactive goal check.
//!   A goal question breaks the wait, so the next clock starts when the user confirms.
//! - **A refusal stays on the session** as "Restart: <the helm's words>", in the operation store's slot for the session,
//!   for as long as [`super::outcome`] says. A success says nothing: the pushed list shows the session running again,
//!   once the host's next listing reaches the helm (the interrupted card bridges that gap).
//!
//! [`begin`] and [`confirm`] decide stop consent. The interrupted card goes straight to [`resume`] without it.

use farhelm_helm_client::{ApiPath, Lane, Method, PathError};
use farhelm_proto::session_requests::RestartSessionBody;
use farhelm_proto::ui_channel::SessionRow;
use farhelm_proto::{
    AgentKind, LaunchKind, ReadinessWording, RestartHookBlocker, RestartOffer, RestartReadiness,
    SessionInfo, SessionStatus, StreamKind,
};
use farhelm_proto::{InspectResumeGoalBody, ResumeGoal, ResumeGoalInspection};
use gpui::{App, AppContext as _, Window};
use serde_json::json;

use super::availability::{Availability, Blocker, SessionAction};
use super::bulk::BulkStatement;
use super::{menu, outcome};
use crate::components::{HoverHelp, Tier, capitalize_validation};
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::{self, Answer, Question};
use crate::{focus, operations, session};

// ---- Whether Restart is offered, and the words that say so -----------------------------------------------------------

/// Even a cached Resume offer from before the upgrade cannot establish that a saved Grok command still works.
/// Legacy launches have no agent type for the ordinary retirement check.
pub(crate) fn offered(row: &SessionRow) -> bool {
    row.info.restart_offer.can_restart()
        && row.info.launch.restart_compatibility_refusal().is_none()
        && super::replace::retired_agent(row).is_none()
}

/// The header and recovery card must give the same reason even when hooks are off or a callback has arrived.
/// The launch distinguishes a missing command from one whose compatibility Farhelm cannot verify.
pub(crate) fn compatibility_refusal(row: &SessionRow) -> Option<String> {
    let launch = &row.info.launch;
    let reason = launch.restart_compatibility_refusal()?;
    let feedback = if launch.has_resume() {
        " If you expected Restart, please send feedback."
    } else {
        ""
    };
    Some(format!(
        "{reason} Use Replace with… to start over.{feedback}"
    ))
}

/// A conversation can resume even though the build the agent started is gone. Idle and exited agents
/// get no confirmation, so every enabled Restart needs this warning in its help. The marked action
/// adds what Replace does to those same tabs.
pub(super) fn job_warning() -> HostSentence {
    HostSentence::new("restart-jobs").text(
        "Restart can stop background jobs the agent started, even if the agent is idle or has exited. \
         It leaves separate terminal tabs running.",
    )
}

/// Keep the warning visible even after a long explanation of the offer (R-VVCRW).
pub(crate) fn with_job_warning(offer: HostSentence) -> HoverHelp {
    HoverHelp::paragraphs([offer, job_warning()])
}

/// The opening paragraph of Restart's help, or the whole explanation when it is unavailable.
/// Use Restart with…'s availability from this frame (`edited`) so the advice follows the menu even after
/// a custom agent's registration changes. The host's error stays escaped separately from the words around it.
pub(crate) fn hover_help(row: &SessionRow, edited: Availability, id: &'static str) -> HostSentence {
    offer_continuation(HostSentence::new(id), row, edited, false)
}

/// The plain Restart menu item omits the hover label unless it's part of the compatibility refusal.
pub(crate) fn menu_description(row: &SessionRow, edited: Availability) -> HostSentence {
    offer_continuation(HostSentence::new("restart-menu-reason"), row, edited, true)
}

/// The reason follows the conditions already visible in the header. Menu styling changes only app words, leaving
/// the error's separately escaped value intact in both the tooltip and the menu.
fn offer_continuation(
    sentence: HostSentence,
    row: &SessionRow,
    edited: Availability,
    menu: bool,
) -> HostSentence {
    if let Some(reason) = compatibility_refusal(row) {
        return sentence.text(reason);
    }
    let sentence = if menu {
        sentence
    } else {
        let opening = if offered(row) {
            "Resume conversation"
        } else {
            "Restart unavailable"
        };
        sentence.text(format!("{opening} — "))
    };
    let status = &row.info.status;
    let ended = status.has_ended();
    let lead = match status {
        SessionStatus::Interrupted => {
            "interrupted by a host reboot or a Farhelm update — ".to_owned()
        }
        SessionStatus::Error { .. } if super::stop::may_run_after_error(row) => {
            let program = super::stop::program_word(row);
            format!("the {program} failed — ")
        }
        SessionStatus::Error { .. } => {
            let program = super::stop::program_word(row);
            format!("the {program}'s launch failed — ")
        }
        SessionStatus::Running
        | SessionStatus::Waiting
        | SessionStatus::Idle
        | SessionStatus::Unknown
        | SessionStatus::Exited { .. } => String::new(),
    };
    let capitalize_clause = menu && lead.is_empty();
    let lead = if menu {
        capitalize_validation(lead)
    } else {
        lead
    };
    let pointer = terminal_pointer(&row.info, edited);
    let clause = offer_clause(
        sentence.text(lead),
        row,
        ended,
        capitalize_clause,
        pointer.as_deref(),
    );
    let verification = verification_note(&row.info, ended);
    let note = feedback_note(&row.info, ended);
    if offered(row) && uses_claude_sdk(&row.info) {
        clause.text(". ").text(CLAUDE_WARNING)
    } else if menu && note.is_empty() && verification.is_empty() {
        clause
    } else {
        clause.text(".").text(verification).text(note)
    }
}

/// Explain why a reported ID can still leave Restart unavailable. The ordinary timing already explains
/// verification. Keep the full note for setup problems and the recovery card, which omits timing even
/// when the last known status still says the agent runs.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn verification_note(info: &SessionInfo, ended: bool) -> &'static str {
    if info.restart_offer != RestartOffer::NotCaptured || !info.launch.reports_before_records() {
        return "";
    }
    match info.agent_kind.restart_readiness() {
        Some(RestartReadiness::GrokBuild)
            if !ended
                && info.persistent_hook_setup == farhelm_proto::PersistentHookSetup::Installed =>
        {
            " A Grok update can prevent Restart until Farhelm is updated too."
        }
        Some(RestartReadiness::GrokBuild) => {
            " Restart stays unavailable until Farhelm can confirm Grok's saved conversation. Updates to Grok can \
             occasionally break this until Farhelm is updated."
        }
        None
        | Some(
            RestartReadiness::ShortlyAfterStart
            | RestartReadiness::AtStart
            | RestartReadiness::FirstPrompt
            | RestartReadiness::FirstReply
            | RestartReadiness::FirstPromptWithHooks(_),
        ) => "",
    }
}

/// Use the menu's own availability even during temporary waits (R-0B625), so the card and hover help
/// agree with it. Direct agents have separate instructions in [`not_captured_clause`].
pub(crate) fn terminal_pointer(info: &SessionInfo, edited: Availability) -> Option<String> {
    if !matches!(
        info.restart_offer,
        RestartOffer::NotCaptured | RestartOffer::NoConversationReporting
    ) || info.agent_kind.stream_kind() == StreamKind::DirectAgent
        || matches!(
            edited.blocker(),
            Some(Blocker::RestartWithUnavailable | Blocker::Retired | Blocker::Deleting(_))
        )
    {
        return None;
    }
    let harness = info.launch.agent_selection()?.harness;
    let field = harness.conversation_field_name();
    let path = if harness.named_conversation_is_file() {
        " path"
    } else {
        ""
    };
    Some(format!(
        "To reopen the conversation, choose Restart with… in the Restart menu and enter the {field}{path}."
    ))
}

/// Whether a restart resumes the conversation, and why not when it cannot, as one clause without its period. Name
/// Replace with when the launch can't be copied and plain Replace otherwise. No "Restart is unavailable" here: the
/// hover help puts that in front ([`offer_continuation`]). The interrupted card's text (`session_pane/card.rs`) is
/// built from the same clause, so the card and the hover help cannot drift apart. Both use [`terminal_pointer`]
/// from the same frame's Restart with… offer. The card also uses it to omit its usual Replace lead-in.
pub(crate) fn offer_clause(
    sentence: HostSentence,
    row: &SessionRow,
    ended: bool,
    capitalize: bool,
    pointer: Option<&str>,
) -> HostSentence {
    if let Some(reason) = super::replace::retired_agent_reason(row) {
        return sentence.text(reason);
    }
    // A legacy session may resume. When it can't, both the card and the header must point to an action the user
    // can actually take, even when the reason for the missing conversation is the same as on a newer session.
    let legacy = row.info.launch.launch_kind() == LaunchKind::Legacy;
    let words = match row.info.restart_offer {
        RestartOffer::Resume => "restarting resumes this conversation",
        RestartOffer::NotCaptured => {
            return not_captured_clause(
                sentence,
                &row.info,
                ended,
                pointer,
                if legacy {
                    "Replace with… opens this session's command in the session launcher"
                } else {
                    "Replace starts the session over"
                },
                capitalize,
            );
        }
        RestartOffer::NoConversationReporting if legacy => {
            "Farhelm can't resume conversations for this agent. Use Replace with… to start over"
        }
        RestartOffer::NoResumeCommand if legacy => {
            "this session can't be resumed. Use Replace with… to start over"
        }
        RestartOffer::NoConversationReporting if row.info.launch.is_shell() => {
            "this shell has no conversation to resume, so Replace starts a fresh shell"
        }
        // Without a declaration we know what Farhelm tracked, but nothing about the program's own state.
        RestartOffer::NoConversationReporting if super::stop::is_plain_command(row) => {
            "Farhelm can't resume this plain command, so Replace starts it over"
        }
        RestartOffer::NoConversationReporting => {
            if let Some(pointer) = pointer {
                let subject = if capitalize {
                    "This agent"
                } else {
                    "this agent"
                };
                return sentence.text(format!(
                    "{subject} doesn't report conversations to Farhelm. {pointer} Replace starts the session over"
                ));
            }
            "Farhelm can't resume conversations for this agent, so Replace starts over"
        }
        RestartOffer::NoResumeCommand if row.info.launch.launch_kind() == LaunchKind::Agent => {
            "this session can't be resumed, so Replace starts over"
        }
        RestartOffer::NoResumeCommand => {
            "this command isn't configured for Resume, so use Replace to start over"
        }
    };
    if capitalize {
        sentence.text(capitalize_validation(words.to_owned()))
    } else {
        sentence.text(words)
    }
}

/// Use the listed explanation (R-F9K19). `NotCaptured` alone leaves open the possibility of a later report.
pub(crate) fn tracking_skip_reason(info: &SessionInfo) -> Option<String> {
    if info.restart_offer != RestartOffer::NotCaptured {
        return None;
    }
    info.tracking_skip?
        .restart_blocker(info.agent_kind, ReadinessWording::ToTheUser)
}

/// What an uncaptured conversation means for this session, ending in `start_over`, the way the surface offers to
/// start the session over (Replace with for a legacy launch). While
/// the agent may still report, it says, naming the agent, when Restart normally becomes available (the agent kind's own
/// timing, the one source of those facts); once the agent has ended that would be false, so it says the conversation
/// was never captured. A kind that names no agent gets the same shape with no per-agent claim.
///
/// An ended Grok Build 2.x session gets other words. That agent reports its conversation at startup, before the
/// records Restart needs exist, so Farhelm may well have the ID when only the check of those records failed, and
/// "never captured" would be false. Its reason says that no saved conversation was found, as a greyed Restart with…
/// does for a command launch (`launcher/entry.rs`).
///
/// Claude (Farhelm) needs a confirmed conversation. Suggest New in place of both a manual ID and `start_over`.
/// For other direct agents (R-1DHJ0), running or ended, the reason says Farhelm has no conversation
/// it can resume for the session, naming the agent, then [`restart_with_pointer`], then `start_over`, so the way back
/// to a conversation comes before the way to start over. An ended run can supply an unsaved ID for that choice.
/// Without one the reason states no timing and no capture, because its
/// `not_captured` offer can also stand for a run whose agent can continue no conversation, where "Restart becomes
/// available as soon as it starts" never comes true, and for a session that kept an earlier run's capture, where
/// "never captured" is false. The hook blocker's wording stays first; no directly integrated agent has one.
fn not_captured_clause(
    sentence: HostSentence,
    info: &SessionInfo,
    ended: bool,
    pointer: Option<&str>,
    start_over: &str,
    capitalize: bool,
) -> HostSentence {
    if uses_claude_sdk(info) {
        return sentence.text(CLAUDE_NO_CAPTURE);
    }
    let kind = info.agent_kind;
    // A skipped or failed hook explains why plain Restart is unavailable. It doesn't rule out a named start.
    let next = pointer.map(|hint| format!("{hint} {start_over}"));
    let start_over = next.as_deref().unwrap_or(start_over);
    if let Some(reason) = tracking_skip_reason(info) {
        return sentence.text(format!("{reason}. {start_over}"));
    }
    if let Some(blocker) = info
        .persistent_hook_setup
        .restart_blocker_parts(kind, ReadinessWording::ToTheUser)
    {
        return append_restart_blocker(sentence, blocker).text(format!(". {start_over}"));
    }
    let words = if let Some(pointer) = restart_with_pointer(kind) {
        let session = kind.display_name().map_or_else(
            || "this session".to_owned(),
            |name| format!("this {name} session"),
        );
        let lead = format!("Farhelm doesn't have a conversation to resume for {session}.");
        if kind.requires_goal_inspection() {
            let mut words = sentence.text(lead);
            if let Some(id) = info.unsaved_conversation.as_deref() {
                words = words
                    .text(" The last ID Farhelm saw but couldn't save was “")
                    .host(&HostText::from_host(id))
                    .text("”.");
            }
            return words.text(format!(
                " {pointer} an ID Farhelm saved for this host and folder. A failed restart may show the ID it tried. {start_over}"
            ));
        }
        if let Some(id) = info.unsaved_conversation.as_deref() {
            return sentence
                .text(format!("{lead} The last conversation Farhelm saw was “"))
                .host(&HostText::from_host(id))
                .text(format!(
                    "”. {pointer} that ID with an agent that can continue it. {start_over}"
                ));
        }
        format!(
            "{lead} {pointer} a conversation ID with an agent that can continue it (if an earlier start or restart \
             failed, its error message includes the ID), or {start_over}"
        )
    } else {
        let readiness = kind
            .display_name()
            .zip(kind.restart_readiness())
            .map(|(name, readiness)| (name, readiness.clause(ReadinessWording::ToTheUser)));
        let separator = if pointer.is_some() { ". " } else { "; " };
        let wait = if pointer.is_some() {
            ". "
        } else {
            "; until then, "
        };
        match (readiness, ended) {
            // When the ID arrives first, "until then" after its timing would suggest that the report suffices.
            (Some((name, timing)), false) if info.launch.reports_before_records() => {
                format!("for {name} sessions, Restart becomes available {timing}. {start_over}")
            }
            (Some((name, timing)), false) => {
                format!("for {name} sessions, Restart becomes available {timing}{wait}{start_over}")
            }
            (None, false) => format!(
                "Restart becomes available once Farhelm captures this session's conversation{wait}{start_over}"
            ),
            (Some((name, _)), true) if info.launch.reports_before_records() => format!(
                "Farhelm couldn't find a saved conversation to resume for this {name} session{separator}{start_over}"
            ),
            (Some((name, _)), true) => format!(
                "Farhelm never captured this {name} session's conversation, so Restart can't resume it{separator}{start_over}"
            ),
            (None, true) => format!(
                "Farhelm never captured this session's conversation, so Restart can't resume it{separator}{start_over}"
            ),
        }
    };
    sentence.text(if capitalize {
        capitalize_validation(words)
    } else {
        words
    })
}

/// Directions for a direct agent that takes a manual ID. [`not_captured_clause`] handles Claude (Farhelm)
/// before calling this. [`feedback_note`] uses the same stream distinction for all direct agents.
///
/// Only a directly integrated agent needs this longer explanation. Its `not_captured` offer can also mean the
/// session keeps a conversation its current run cannot continue (the supervisor's `direct_agent` R-A6JEC).
/// A Restart that could not continue it fails
/// rather than starting a new conversation, as does a start that named a conversation it could not continue, and that
/// error, which the session list keeps showing as the session's error, names the conversation's ID. Restart with naming
/// that ID is the way back, and Restart with is always offered for such a launch (R-0B625, the launcher's R-AVXBQ).
/// Without this pointer the explanation would steer the user to Replace, which starts the session over and loses that
/// conversation.
///
/// What the words must hold to stay true:
///
/// - **The launch condition.** While the current run can continue no conversation, the supervisor refuses a plain
///   Restart and a Restart with the same launch, named or not (R-A6JEC, and `service/core`'s R-8J5JV), so the words
///   ask for a launch whose agent can continue the conversation. That is required in every state, so it stays true
///   whichever one the offer stands for.
/// - **No claim about the capture.** The caller names the last conversation the supervisor saw when the listing
///   gives its unsaved ID (R-1DHJ0). Otherwise it points to a possible earlier error conditionally, since the
///   same offer also shows on a running session and one that exited cleanly.
/// - **Where Restart with is.** It is a choice in the session's Restart menu (the caret beside the header's Restart),
///   not on every surface that shows these words: the recovery card has no Restart with, and the header row with that
///   menu is drawn above it. "In the Restart menu" is true from the card, from Restart's hover help, and from the
///   menu's own description of plain Restart, where it names the menu already open, so one text serves all three.
///
/// Decided by stream kind, the one answer to whether an agent is directly integrated (the `agent_kind` map in
/// `farhelm-supervisor`, R-48XTJ), so no harness is named here and a new kind must answer there.
///
/// Its `Some` also determines which feedback invitation to use when one applies. [`not_captured_clause`]
/// takes its directly integrated wording on it, and [`feedback_note`] picks its invitation by it. Keep both on this
/// one answer, so the invitation never asks about a timing the reason did not state.
fn restart_with_pointer(kind: AgentKind) -> Option<&'static str> {
    match kind.stream_kind() {
        StreamKind::Grid => None,
        StreamKind::DirectAgent => Some("Open the Restart menu and choose Restart with… to enter"),
    }
}

/// The CLI escapes the error as text. The desktop gives it a host part so hidden controls are escaped and the
/// surrounding parentheses and prose keep their direction when the host's error is right-to-left.
pub(crate) fn append_restart_blocker(
    sentence: HostSentence,
    blocker: RestartHookBlocker<'_>,
) -> HostSentence {
    let sentence = sentence.text(blocker.message);
    if let Some(error) = blocker.host_error {
        sentence.host(&HostText::from_host(error)).text(")")
    } else {
        sentence
    }
}

/// Append a feedback invitation only for an unexplained missing capture (R-1DHJ0).
/// Without evidence of a skip the app cannot distinguish a late report from a missing one.
///
/// A directly integrated agent's reason claims nothing about Restart becoming available ([`not_captured_clause`]), so
/// even while it runs it gets the invitation that asks to hear when Restart was expected, not the one about Restart
/// failing to arrive.
pub(crate) fn feedback_note(info: &SessionInfo, ended: bool) -> &'static str {
    if tracking_skip_reason(info).is_some() {
        return "";
    }
    if info.agent_kind.offers_persistent_hooks()
        && info.persistent_hook_setup != farhelm_proto::PersistentHookSetup::Installed
    {
        return "";
    }
    let expected_now = ended || restart_with_pointer(info.agent_kind).is_some();
    match (info.restart_offer, expected_now) {
        (RestartOffer::NotCaptured, false) => {
            " (If Restart doesn't become available, please send feedback from the Help (?) menu.)"
        }
        (RestartOffer::NotCaptured, true) => {
            " (If you expected Restart here, please send feedback from the Help (?) menu.)"
        }
        (
            RestartOffer::Resume
            | RestartOffer::NoConversationReporting
            | RestartOffer::NoResumeCommand,
            _,
        ) => "",
    }
}

// ---- What a Restart asks and sends -----------------------------------------------------------------------------------

/// Whether the header needs consent to stop work. A goal question can follow either way.
pub(crate) fn asks(row: &SessionRow, skipped: bool) -> bool {
    row.info.reports_work() && !skipped
}

/// The consent a Restart that asked nothing carries: it stops a working agent only when the question was skipped by the
/// preference and the click showed the agent working, as the old `direct_restart_stops_agent` decided. With
/// confirmations on, a click that asked nothing showed an idle, waiting-only or unknown agent. Keep consent off for an
/// unknown chat even when skipping questions (R-2AHS7). A bulk Restart/Replace sends each Restart the same
/// consent even when a Replace made the press ask (R-4B1FS). See [`bulk_consequence`] for the result.
pub(super) fn direct_consent(row: &SessionRow, skipped: bool) -> bool {
    skipped && row.info.reports_work()
}

/// Only a working agent opens this question. Spell out what survives so the user can tell Restart
/// from Replace or Stop without cancelling to check the button help.
const CONSEQUENCE: &str = "The agent is working. Restart stops it and its processes, then resumes this conversation. Terminal tabs stay open.";

pub(crate) use farhelm_proto::CLAUDE_NO_CAPTURE;

/// The same work can resume whether or not the user edits the launch first.
pub(crate) const CLAUDE_WARNING: &str =
    "Claude may continue work and incur charges when the conversation resumes.";

/// Terminal Claude uses a different resume path and has no SDK consent switch.
pub(crate) fn uses_claude_sdk(info: &SessionInfo) -> bool {
    info.launch
        .agent_type()
        .is_some_and(farhelm_proto::LaunchHarness::requires_claude_consent)
}

/// What a bulk Restart/Replace question says of a row it restarts with `stop_if_running` ([`direct_consent`]), in the
/// same list as [`super::replace::bulk_consequence`]. A row reaches the question only once it ended
/// or lost its terminal, so an agent named here is one that may have outlived its terminal, or a directly integrated
/// agent that failed. Without consent a Restart of a working agent is refused (R-2AHS7), so the row must not promise
/// one.
pub(super) fn bulk_consequence(row: &SessionRow, stop_if_running: bool) -> BulkStatement {
    let words = bulk_restart_effect(row, stop_if_running);
    if uses_claude_sdk(&row.info) {
        BulkStatement::new(format!("{words} {CLAUDE_WARNING}"))
    } else {
        BulkStatement::new(words)
    }
}

/// What happens to the old run is independent of what the resumed agent
/// might do. Even an ended run can resume work on Restart.
fn bulk_restart_effect(row: &SessionRow, stop_if_running: bool) -> &'static str {
    if super::stop::shows_agent_ended(row) {
        return "Restarting resumes the conversation.";
    }
    match row.info.status {
        SessionStatus::Running | SessionStatus::Waiting
            if !stop_if_running && row.info.reports_work() =>
        {
            "The agent is working. If it's still working when Restart runs, Farhelm won't stop it or resume the conversation."
        }
        SessionStatus::Running | SessionStatus::Waiting | SessionStatus::Idle => {
            "Restart stops the agent, then resumes the conversation."
        }
        SessionStatus::Unknown => {
            "Status unknown — the agent may still be running. Restart stops it and resumes the conversation unless Farhelm finds it working."
        }
        SessionStatus::Error { .. } | SessionStatus::Exited { .. } | SessionStatus::Interrupted => {
            "The agent failed and may still be running. Restart stops it, then resumes the conversation."
        }
    }
}

/// Stop consent belongs to the row the user saw. In particular, check a goal against that row's launch
/// and host even if the listing changed while the stop question was open.
#[derive(Clone)]
pub(crate) struct Frozen {
    pub(crate) key: String,
    row: std::rc::Rc<SessionRow>,
}

/// The question covers stopping work. Include the risk of further charges
/// for Claude even when the account preference is already on.
fn question(key: &str, row: &SessionRow) -> Question<Frozen> {
    let question = Question::new(
        "Restart session",
        Answer::new(
            "Confirm restart",
            HoverHelp::tooltip(
                "Confirm restart: stop the running agent, then resume its conversation",
            ),
            Tier::Danger,
        ),
        Frozen {
            key: key.to_owned(),
            row: std::rc::Rc::new(row.clone()),
        },
    )
    .line(CONSEQUENCE);
    let question = if uses_claude_sdk(&row.info) {
        question.line(CLAUDE_WARNING)
    } else {
        question
    };
    question
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Cancel: leave the agent running"),
            Tier::Neutral,
        ))
        .keeps_focus_on_empty_click()
}

/// Ask the header for permission to stop work when necessary. Skip session confirmations can waive that
/// question alone. Either path still goes through [`resume`] before dispatch.
pub(crate) fn begin<'a>(
    key: &'a str,
    row: &'a SessionRow,
    skipped: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl Fn() -> Question<Frozen> + 'a> {
    if !offered(row) {
        return None;
    }
    if !asks(row, skipped) {
        let stop = direct_consent(row, skipped);
        resume(key, row, Origin::Header { stop }, window, cx);
        return None;
    }
    Some(move || question(key, row))
}

/// Confirmation grants permission to stop the working agent. A goal can still require a separate answer.
pub(crate) fn confirm(frozen: Frozen, window: &mut Window, cx: &mut App) {
    resume(
        &frozen.key,
        &frozen.row,
        Origin::Header { stop: true },
        window,
        cx,
    );
}

/// Use the same warning for the user's own launch and for an agent asking to launch on their behalf.
pub(crate) const GOAL_WARNING: &str =
    "Codex may start work on its own and spend money before you send a message.";

/// The warning authorizes only the inspected conversation. The host's goal text is neither needed for the
/// decision nor trusted to describe the risk. Keep the message in the app's own words.
pub(crate) fn goal_question(
    host: &HostText,
    inspection: ResumeGoalInspection,
) -> Question<ResumeGoalInspection> {
    let reason = match &inspection.inspection.goal {
        ResumeGoal::Active(_) => "This conversation has an active goal.",
        ResumeGoal::Unknown => {
            "Farhelm couldn't check whether this conversation has an active goal."
        }
        ResumeGoal::Inactive => "The goal is inactive.",
    };
    let target = HostSentence::new("resume-goal-target")
        .text("Conversation ")
        .host(&HostText::from_host(
            inspection.inspection.thread_id.as_str(),
        ))
        .text(" on ")
        .host(host);
    Question::new(
        "Resume this Codex conversation?",
        Answer::new(
            "Resume conversation",
            HoverHelp::tooltip("Resume even if Codex starts work immediately"),
            Tier::Danger,
        ),
        inspection,
    )
    .line(target)
    .line(reason)
    .line(GOAL_WARNING)
    .starts_on_cancel()
    .keeps_focus_on_empty_click()
}

/// Reserve the pending operation's key while the helm reads metadata. Sending the inspection as a Restart
/// would tell the outbox the run is being replaced before the user has even agreed. A UI reset drops both the
/// reservation and the reply. An unreadable reply carries no binding and cannot authorize even an unknown goal.
pub(crate) fn inspect(
    key: OpKey,
    work: Work,
    request: InspectResumeGoalBody<'_>,
    cx: &mut App,
    then: impl FnOnce(Result<ResumeGoalInspection, operations::SendFailure>, &mut App) + 'static,
) -> Result<(), NotStarted> {
    let path = ApiPath::api(&["inspect-resume-goal"]).map_err(NotStarted::Path)?;
    let store = session::current_operations(cx).ok_or(NotStarted::Retired)?;
    store.update(cx, |ops, cx| ops.hold(&key, work, cx))?;
    let held = key.clone();
    let owner = store.entity_id();
    let route = "POST /api/inspect-resume-goal";
    if !operations::send_judged_in_lane(
        Lane::Unordered,
        Method::Post,
        path,
        Some(json!(request)),
        route,
        cx,
        move |result, cx| {
            let Some(store) =
                session::current_operations(cx).filter(|store| store.entity_id() == owner)
            else {
                return;
            };
            store.update(cx, |ops, cx| ops.release(&held, cx));
            // Inspection can be the first request to discover an ID conflict. Both Restart
            // and the launcher need the raw ID even though neither will dispatch a launch.
            then(operations::decode_judged(result, route), cx);
        },
    ) {
        store.update(cx, |ops, cx| ops.release(&key, cx));
        return Err(NotStarted::Retired);
    }
    Ok(())
}

/// Only a header Restart can authorize stopping work. Even when it doesn't, Escape on its questions
/// goes home (R-M8STH). On the recovery card Escape restores the previous focus as usual (R-DK175).
pub(crate) enum Origin {
    Header { stop: bool },
    InterruptedCard,
}

/// An ordinary Restart, including one from the interrupted card. A goal answer never supplies permission to
/// stop a working agent. Preserve the separate decision the user made at the original press.
pub(crate) fn resume(
    key: &str,
    row: &SessionRow,
    origin: Origin,
    window: &mut Window,
    cx: &mut App,
) {
    let (stop, home_on_escape) = match origin {
        Origin::Header { stop } => (stop, true),
        Origin::InterruptedCard => (false, false),
    };
    if uses_claude_sdk(&row.info) && !crate::settings::claude_allowed(cx) {
        enable_for_restart(key, row, stop, home_on_escape, window, cx);
        return;
    }
    if !row.info.agent_kind.requires_goal_inspection() {
        send_checked(
            key,
            body(stop, false, row.info.agent_instance.clone()),
            None,
            cx,
        );
        return;
    }
    if menu::refuse_for_host_change(key, Work::Restart, cx) {
        return;
    }
    let mark = focus::Mark::take(cx);
    let handle = window.window_handle();
    let target = key.to_owned();
    let host = row.host;
    let name = HostText::from_host(row.host_name.as_str());
    let identity = row.host_identity.clone();
    let launch = row.info.launch.clone();
    let agent = row.info.agent_instance.clone();
    let request = body(stop, false, agent.clone());
    let read = InspectResumeGoalBody::Restart {
        session_id: key,
        request: &request,
    };
    let started = inspect(
        OpKey::session(key),
        Work::Restart,
        read,
        cx,
        move |reply, cx| {
            let note = |failure: operations::SendFailure, cx: &mut App| {
                if let Some(store) = session::current_operations(cx) {
                    store.update(cx, |ops, cx| {
                        let key = OpKey::session(&target);
                        ops.note_duplicate(
                            &key,
                            Work::Restart,
                            failure.words,
                            failure.duplicate_identity.map(|duplicate| *duplicate),
                            cx,
                        );
                    });
                }
            };
            let inspection = match reply {
                Ok(value)
                    if value.host == host
                        && !session::agent_changed(&target, agent.as_deref(), cx)
                        && value.identity == identity
                        && value.inspection.expected_launch.as_ref() == Some(&launch) =>
                {
                    value
                }
                Ok(_) => {
                    return note(
                        HostText::from_host(
                            "The host or session changed. Review it and choose Restart again.",
                        )
                        .into(),
                        cx,
                    );
                }
                Err(failure) => return note(failure, cx),
            };
            if !inspection.inspection.goal.requires_consent() {
                send_checked(
                    &target,
                    body(stop, false, agent),
                    Some(Box::new(inspection)),
                    cx,
                );
                return;
            }
            let session = target.clone();
            let opened = cx.update_window(handle, |_, window, cx| {
                let subject = crate::layers::Subject::session_with_agent(
                    target.clone(),
                    Some(agent.clone()),
                    cx,
                )?;
                let question = goal_question(&name, inspection);
                let question = match origin {
                    Origin::Header { .. } => question.returns_home_on_escape(),
                    Origin::InterruptedCard => question,
                };
                prompt::ask(
                    question,
                    Some(subject),
                    &mark,
                    move |answer, _, cx| {
                        send_checked(
                            &session,
                            body(stop, false, agent),
                            Some(Box::new(answer)),
                            cx,
                        );
                    },
                    window,
                    cx,
                )
            });
            if !matches!(opened, Ok(Some(_))) {
                note(
                    HostText::from_host(
                        "Farhelm needs your confirmation before resuming this Codex conversation. Choose Restart again.",
                    ).into(),
                    cx,
                );
            }
        },
    );
    match started {
        Ok(()) => outcome::start_clock(key, Work::Restart, cx),
        Err(reason) => super::bulk::not_sent(key, Work::Restart, "Restart", reason, cx),
    }
}

/// Keep the stop answer separate from SDK consent (R-XAMK5).
/// Preserve the original choice, including the recovery card's
/// unconditional false, and require the same session after the save.
fn enable_for_restart(
    key: &str,
    row: &SessionRow,
    stop: bool,
    home_on_escape: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(subject) = crate::layers::Subject::session(key, cx) else {
        return;
    };
    let Some(shown) = menu::Actionable::drawn(key, row.clone(), cx) else {
        return;
    };
    crate::settings::ask_claude_consent(
        subject,
        home_on_escape,
        |_| {},
        move |_, cx| {
            if crate::settings::claude_allowed(cx)
                && let Some(live) = menu::actionable(&shown.key, cx)
                && shown.same_presented(&live)
                && shown.allows_action(SessionAction::Restart, cx)
            {
                send_checked(
                    &shown.key,
                    body(stop, false, shown.row.info.agent_instance.clone()),
                    None,
                    cx,
                );
            } else {
                // No Restart was sent. Keep any outstanding Replace's wait
                // and its editor lock even if the user dismissed the line.
                super::bulk::leave_line(
                    &shown.key,
                    Work::Restart,
                    "Restart",
                    "The session or settings changed. Review them and choose Restart again.",
                    cx,
                );
            }
        },
        window,
        cx,
    );
}

/// Inspection and dispatch use the same flags. An intervening replacement must not inherit the inspected goal.
fn body(
    stop_if_running: bool,
    bulk: bool,
    expected_agent_instance: Option<String>,
) -> RestartSessionBody {
    RestartSessionBody {
        expected_agent_instance,
        goal_consent: None,
        bulk,
        expected_incarnation: None,
        conversation: None,
        stop_if_running,
        with: None,
        with_command: None,
        confirm_yolo: false,
    }
}

/// The session's plain Restart, `POST /api/sessions/{id}/restart`, whose body is the route's shared client body
/// ([`RestartSessionBody`], which the helm's tests decode into its own request type). Only a batch requires the
/// session still to have ended or lost its terminal. An individual Restart can deliberately stop a running agent.
fn command(session: &str, request: RestartSessionBody) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Restart,
        Method::Post,
        ApiPath::api(&["sessions", session, "restart"])?,
        Some(json!(request)),
        "POST /api/sessions/[session]/restart",
    ))
}

/// Send `key`'s Restart with `stop_if_running` through the operation store and start its wait's clock. Nothing is sent for
/// a session that already has a request in flight ([`super::bulk::not_sent`]) or while a host change is in flight
/// ([`menu::refuse_for_host_change`]), and the row says which.
#[cfg(test)]
pub(crate) fn send(key: &str, stop_if_running: bool, cx: &mut App) {
    send_checked(key, body(stop_if_running, false, None), None, cx);
}

/// A second launch or registry change may have started while the user read the warning.
fn send_checked(
    key: &str,
    mut request: RestartSessionBody,
    consent: Option<Box<ResumeGoalInspection>>,
    cx: &mut App,
) {
    if menu::refuse_for_host_change(key, Work::Restart, cx) {
        return;
    }
    request.goal_consent = consent;
    if let Err(refused) = start_request(key, request, |_| {}, cx) {
        super::bulk::not_sent(key, Work::Restart, "Restart", refused, cx);
    }
}

/// Start a Restart for [`send_checked`] or the marked sessions (`super::bulk`). The latter sets `bulk` even for a
/// one-row batch, shows a refused start on the row and advances its host's queue once each Restart settles.
/// Returns the reason if nothing was sent. Otherwise the reply runs `then` unless a reset drops the wait.
///
/// Unlike [`send_checked`] it does not check for a host change in flight: the caller does, with
/// [`menu::refuse_for_host_change`], since that refusal leaves its own line on the row and must not be mistaken for the
/// busy refusal this returns.
pub(super) fn start(
    key: &str,
    agent: Option<String>,
    stop_if_running: bool,
    bulk: bool,
    then: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) -> Result<(), NotStarted> {
    start_request(key, body(stop_if_running, bulk, agent), then, cx)
}

/// Only a dispatched Restart can dismiss the recovery card on success.
fn start_request(
    key: &str,
    request: RestartSessionBody,
    then: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) -> Result<(), NotStarted> {
    // An inactive goal goes straight from the inspection hold to Restart in the same update. Keep its
    // clock, including a deadline that hasn't fired yet. A warning interrupts the wait. Its answer starts
    // a fresh one so time the user spent deciding doesn't count against the host.
    let continuing_inspection = request
        .goal_consent
        .as_ref()
        .is_some_and(|checked| !checked.inspection.goal.requires_consent());
    // A successful reply that published a terminal lets the recovery card give way before the listing catches up.
    // If the supervisor could not publish the new terminal, its reply keeps the card in place.
    let session = key.to_owned();
    let started = super::start_request(
        &OpKey::session(key),
        command(key, request),
        cx,
        move |settled, cx| {
            if let Outcome::Done(body) = &settled.outcome {
                crate::session_pane::card::restart_finished(&session, body.as_ref(), cx);
            }
            then(cx);
        },
    );
    match &started {
        Ok(()) if continuing_inspection => {}
        Ok(()) => outcome::start_clock(key, Work::Restart, cx),
        Err(NotStarted::Path(_)) => {
            tracing::warn!("a session key that cannot be a path segment was not restarted");
        }
        Err(NotStarted::Retired | NotStarted::Busy(_)) => {}
    }
    started
}

/// Whether `key`'s Restart is in flight in this window, from the moment its request is sent until the helm answers.
/// Restart with runs as the same work on the same key, so it counts too.
///
/// The open session's pane asks it while the terminal draws, to hold back the terminal's reconnect card: a Restart
/// relaunches the agent and the supervisor moves the viewer to the new terminal with a detach that reconnects, so the
/// card would announce an outage the user just asked for (`session_pane.rs`).
pub(crate) fn in_flight(key: &str, cx: &App) -> bool {
    outcome::in_flight(key, cx) == Some(Work::Restart)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    /// Read the hover help as the button supplies it to assistive technology, with Restart with… offered.
    fn hover_help(row: &SessionRow) -> String {
        super::hover_help(row, Availability::Available, "restart-help")
            .accessible_name()
            .to_string()
    }

    /// A row with `status`, `offer` and `agent`, from the helm's pinned fixture.
    fn row(status: Value, offer: &str, agent: &str) -> SessionRow {
        let mut entry = crate::test_support::session_entry("a").value;
        entry["status"] = status;
        entry["restart_offer"] = json!(offer);
        entry["agent_kind"] = json!(agent);
        serde_json::from_value(entry).unwrap()
    }

    /// Only the declaration distinguishes these offers. Name the plain launch
    /// and explain how to start over without guessing whether the program has a conversation.
    #[test]
    fn command_restart_help_distinguishes_an_undeclared_command_from_opencode() {
        use crate::session_list::lifecycle_tests::opencode_command;
        assert_eq!(
            hover_help(&opencode_command(false).row()),
            "Restart unavailable — Farhelm can't resume this plain command, so Replace starts it over."
        );
        assert!(
            hover_help(&opencode_command(true).row())
                .contains("can't resume conversations for this agent")
        );
    }

    /// The opening paragraph is where a sighted user learns why Restart is greyed, so
    /// its wording per offer is pinned. Specified: a resumable session; an uncaptured running Codex session (the
    /// timing, and the feedback invitation for a report still to come); an uncaptured exited Claude session (never
    /// captured, and the other invitation); an uncaptured running session of no known agent; an agent without
    /// conversation reporting; and an interrupted session's lead. Each missing capture still has a named way back.
    /// The header and interrupted-card tests exercise missing resume commands with fixtures for both launch kinds.
    #[test]
    fn the_hover_help_names_the_offer_then_says_why() {
        let running = json!({"state": "running"});
        assert_eq!(
            hover_help(&row(running.clone(), "resume", "claude")),
            "Resume conversation — restarting resumes this conversation."
        );
        assert_eq!(
            hover_help(&row(running.clone(), "not_captured", "codex")),
            "Restart unavailable — for Codex sessions, Restart becomes available once you submit your first prompt. \
             To reopen the conversation, choose Restart with… in the Restart menu and enter the conversation ID. \
             Replace starts the session over. (If Restart doesn't become available, please send feedback \
             from the Help (?) menu.)"
        );
        assert_eq!(
            hover_help(&row(
                json!({"state": "exited", "exit_code": 0}),
                "not_captured",
                "claude"
            )),
            "Restart unavailable — Farhelm never captured this Claude session's conversation, so Restart can't \
             resume it. To reopen the conversation, choose Restart with… in the Restart menu and enter the \
             conversation ID. Replace starts the session over. (If you expected Restart here, please send feedback from the \
             Help (?) menu.)"
        );
        assert_eq!(
            hover_help(&row(running.clone(), "not_captured", "generic")),
            "Restart unavailable — Restart becomes available once Farhelm captures this session's conversation. \
             To reopen the conversation, choose Restart with… in the Restart menu and enter the conversation ID. \
             Replace starts the session over. (If Restart doesn't become available, please send feedback from \
             the Help (?) menu.)"
        );
        assert_eq!(
            hover_help(&row(running, "no_conversation_reporting", "generic")),
            "Restart unavailable — this agent doesn't report conversations to Farhelm. To reopen the conversation, \
             choose Restart with… in the Restart menu and enter the conversation ID. Replace starts the session over."
        );
        assert_eq!(
            hover_help(&row(json!({"state": "interrupted"}), "resume", "claude")),
            "Resume conversation — interrupted by a host reboot or a Farhelm update — restarting resumes this \
             conversation."
        );
    }

    /// The Restart with… editor holds the harness fixed. A user looking for an ID when the agent needs a
    /// file path has no way to follow the advice. A temporary wait doesn't change which field they'll need.
    #[test]
    fn restart_advice_names_the_field_even_during_a_wait() {
        for (agent, field) in [
            ("codex", "conversation ID"),
            ("goose", "session ID"),
            ("pi", "session file path"),
            ("omp", "session file path"),
        ] {
            let row = crate::session_list::tests::session("a")
                .launch(json!({
                    "kind": "agent", "selection": {"harness": agent},
                    "start": [agent, "{farhelm_args}"],
                    "resume": [agent, "{conversation}", "{farhelm_args}"],
                }))
                .agent_kind(agent)
                .restart_offer("not_captured")
                .row();
            assert!(row.info.launch.has_resume() && !offered(&row));
            let expected =
                format!("choose Restart with… in the Restart menu and enter the {field}. Replace");
            for edited in [
                Availability::Available,
                Availability::Unavailable(Blocker::Busy),
            ] {
                let help = menu_description(&row, edited).accessible_name();
                assert!(help.contains(&expected), "{agent}: {help}");
            }
        }
    }

    /// Why this matters: the question over marked sessions is the only warning that a Restart in it stops an agent, and
    /// a promise to stop a working agent without the consent for it would be false (R-2AHS7).
    /// Specified: [`bulk_consequence`] for an agent working without and with consent, one idle, one whose status is
    /// unknown, a directly integrated agent's failed run that may still run, the same run ended, and an exited agent.
    #[test]
    fn a_bulk_restart_row_says_whether_it_stops_the_agent() {
        let says = |status: Value, agent: &str, stop: bool| {
            bulk_consequence(&row(status, "resume", agent), stop)
                .text()
                .to_string()
        };
        let working = json!({"state": "running"});
        assert_eq!(
            says(working.clone(), "claude", false),
            "The agent is working. If it's still working when Restart runs, Farhelm won't stop it or resume the conversation."
        );
        let running = "Restart stops the agent, then resumes the conversation.";
        assert_eq!(says(working, "claude", true), running);
        assert_eq!(says(json!({"state": "idle"}), "claude", false), running);
        assert_eq!(
            says(json!({"state": "unknown"}), "claude", false),
            "Status unknown — the agent may still be running. Restart stops it and resumes the conversation unless Farhelm finds it working."
        );
        let mut failed =
            json!({"state": "error", "detail": "protocol failed", "failed_run": "ab".repeat(16)});
        assert_eq!(
            says(failed.clone(), "antigravity-acp", false),
            "The agent failed and may still be running. Restart stops it, then resumes the conversation."
        );
        let ended = "Restarting resumes the conversation.";
        failed["agent_ended"] = json!(true);
        assert_eq!(says(failed, "antigravity-acp", false), ended);
        let exited = json!({"state": "exited", "exit_code": 0});
        assert_eq!(says(exited, "claude", false), ended);
    }

    /// With no ID in the listing, point to the earlier error that may have named one.
    const POINTER: &str = "Open the Restart menu and choose Restart with… to enter a conversation ID with an agent \
                           that can continue it (if an earlier start or restart failed, its error message includes \
                           the ID), or Replace starts the session over";

    /// A directly integrated agent's session whose plain Restart is not offered may keep a conversation that only
    /// Restart with, naming it on a launch whose agent can continue it, can get back to; an explanation that sent the
    /// user straight to Replace would lose it, and one that left out the launch condition or where Restart with is
    /// would send the user to a request the supervisor refuses or a control they cannot find. Its reason must also
    /// claim no timing and no capture (R-1DHJ0): that offer can stand for a run whose agent can continue no
    /// conversation, where "Restart becomes available as soon as it starts" never comes true, and for a session that
    /// kept an earlier run's capture, where "never captured" is false. A terminal agent gets a shorter pointer
    /// and keeps its timing and feedback invitation while running. The menu and hover help must agree in both states.
    #[test]
    fn a_direct_agents_restart_reason_points_to_restart_with_before_replace() {
        let running = json!({"state": "running"});
        let exited = json!({"state": "exited", "exit_code": 0});
        let reason = format!(
            "Farhelm doesn't have a conversation to resume for this Antigravity (Farhelm) session. {POINTER}. (If you \
             expected Restart here, please send feedback from the Help (?) menu.)"
        );
        for state in [running.clone(), exited.clone()] {
            let direct = row(state.clone(), "not_captured", "antigravity-acp");
            assert_eq!(
                hover_help(&direct),
                format!("Restart unavailable — {reason}"),
                "{state}"
            );
            assert_eq!(
                menu_description(&direct, Availability::Available)
                    .accessible_name()
                    .to_string(),
                reason,
                "{state}"
            );
        }

        let running_terminal = row(running, "not_captured", "claude");
        let ended_terminal = row(exited, "not_captured", "claude");
        let running_words = "or Claude sessions, Restart becomes available a few seconds after it starts. \
                             To reopen the conversation, choose Restart with… in the Restart menu and enter the conversation ID. \
                             Replace starts the session over. (If Restart doesn't become available, please send \
                             feedback from the Help (?) menu.)";
        let ended_words = "Farhelm never captured this Claude session's conversation, so Restart can't resume it. \
                           To reopen the conversation, choose Restart with… in the Restart menu and enter the conversation ID. \
                           Replace starts the session over. (If you expected Restart here, please send feedback from \
                           the Help (?) menu.)";
        assert_eq!(
            hover_help(&running_terminal),
            format!("Restart unavailable — f{running_words}")
        );
        assert_eq!(
            menu_description(&running_terminal, Availability::Available)
                .accessible_name()
                .to_string(),
            format!("F{running_words}")
        );
        assert_eq!(
            hover_help(&ended_terminal),
            format!("Restart unavailable — {ended_words}")
        );
        assert_eq!(
            menu_description(&ended_terminal, Availability::Available)
                .accessible_name()
                .to_string(),
            ended_words
        );
    }

    /// With nothing saved, the user needs the last ID to try Restart with… again. All three explanations must show
    /// the whole ID with hidden characters spelled out and keep plain Restart unavailable. An older listing
    /// without the ID keeps the original advice about where to find it.
    #[test]
    fn restart_help_names_the_unsaved_conversation_as_host_text() {
        let mut direct = row(
            json!({"state": "exited", "exit_code": 0}),
            "not_captured",
            "antigravity-acp",
        );
        let lead =
            "Farhelm doesn't have a conversation to resume for this Antigravity (Farhelm) session.";
        for (id, shown) in [
            (None, None),
            (Some("chat-123"), Some("chat-123")),
            (Some("a\u{200b}b\u{202e}c"), Some("a<U+200B>b<U+202E>c")),
        ] {
            direct.info.unsaved_conversation = id.map(str::to_owned);
            assert!(!offered(&direct));
            let clause = match shown {
                Some(id) => format!(
                    "{lead} The last conversation Farhelm saw was “{id}”. Open the Restart menu and choose Restart \
                     with… to enter that ID with an agent that can continue it. Replace starts the session over"
                ),
                None => format!("{lead} {POINTER}"),
            };
            assert_eq!(
                offer_clause(HostSentence::new("test"), &direct, true, false, None)
                    .accessible_name()
                    .to_string(),
                clause
            );
            let reason = format!(
                "{clause}. (If you expected Restart here, please send feedback from the Help (?) menu.)"
            );
            assert_eq!(
                hover_help(&direct),
                format!("Restart unavailable — {reason}")
            );
            assert_eq!(
                menu_description(&direct, Availability::Available)
                    .accessible_name()
                    .to_string(),
                reason
            );
        }
    }

    /// Even a stale offer to resume a captured conversation can't establish compatibility. The refusal must
    /// explain that separately from hook setup in both the tooltip and the menu, including on a legacy launch.
    #[test]
    fn old_grok_restart_refusal_does_not_promise_a_callback_will_help() {
        use crate::session_list::tests::session;

        let expected = "Restart unavailable. Farhelm can’t verify that Grok Build 2.x can reopen this conversation \
                        with the saved command and permissions. Use Replace with… to start over. If you expected \
                        Restart, please send feedback.";
        for fixture in [
            session("a").grok_agent("grok"),
            session("a").old_grok_command(),
            session("a").legacy_grok(),
        ] {
            let mut row = fixture
                .waiting_for_hooks(farhelm_proto::PersistentHookSetup::NotRequested)
                .row();
            assert!(row.info.launch.has_resume());
            for offer in [RestartOffer::NotCaptured, RestartOffer::Resume] {
                row.info.restart_offer = offer;
                assert!(!offered(&row));
                assert_eq!(hover_help(&row), expected);
                assert_eq!(
                    menu_description(
                        &row,
                        Availability::Unavailable(Blocker::RestartWithUnavailable)
                    )
                    .accessible_name()
                    .to_string(),
                    expected
                );
            }
        }
    }

    /// An old command launch may have declared its agent without supplying a resume command. Give the
    /// concrete reason and the editable way out, without suggesting verification of a nonexistent command.
    #[test]
    fn an_old_grok_declaration_without_a_resume_command_explains_what_is_missing() {
        let row = crate::session_list::tests::session("a")
            .launch(json!({
                "kind": "command", "command": "wrapped-agent {farhelm_args}", "yolo": false,
                "agent": "grok", "resume": null,
            }))
            .agent_kind("grok")
            .restart_offer("no_resume_command")
            .row();
        assert!(!row.info.launch.has_resume());
        assert_eq!(
            hover_help(&row),
            "Restart unavailable. This session has no stored resume command. Use Replace with… to start over."
        );
    }

    /// An off switch and a failed install must not look like a normal wait. Even with working hooks the
    /// startup ID isn't enough. Explain when the records normally arrive and what can keep verification from working.
    #[test]
    fn restart_hover_explains_grok_hook_setup_from_the_launch() {
        use farhelm_proto::PersistentHookSetup;

        let mut row = crate::session_list::tests::session("a")
            .grok_agent("grok-build")
            .waiting_for_hooks(PersistentHookSetup::NotRequested)
            .row();
        let missing = hover_help(&row);
        assert!(
            missing.contains("Settings → Agents → Grok Build 2.x"),
            "{missing}"
        );
        assert!(missing.contains("start a new session"));
        row.info.persistent_hook_setup = PersistentHookSetup::Failed {
            reason: "read-only directory".into(),
        };
        let failed = hover_help(&row);
        assert!(failed.contains("read-only directory"));
        assert!(!failed.contains("after the first reply"));
        row.info.persistent_hook_setup = PersistentHookSetup::Installed;
        let installed = hover_help(&row);
        for words in [
            "ID at startup",
            "after the first reply",
            "when an existing conversation opens",
            "Farhelm verifies the saved conversation",
            "A Grok update",
        ] {
            assert!(installed.contains(words), "{installed}");
        }
    }

    /// Why this matters: Grok Build 2.x reports its conversation at startup, and Restart waits for the saved records.
    /// When such a session ends without them, "Farhelm never captured this conversation" can be false.
    /// Specified: ended or interrupted, the hover help and the menu's description say that no saved conversation was
    /// found, then how to try a named conversation before starting over, then the note on Grok's saved conversation
    /// and the invitation. While the session runs, the timing stays.
    #[test]
    fn an_ended_grok_build_session_is_not_called_never_captured() {
        let grok = |status: Value| {
            let mut row = crate::session_list::tests::session("a")
                .grok_agent("grok-build")
                .status(status)
                .row();
            row.info.restart_offer = RestartOffer::NotCaptured;
            row.info.persistent_hook_setup = farhelm_proto::PersistentHookSetup::Installed;
            row
        };
        let reason = "Farhelm couldn't find a saved conversation to resume for this Grok Build 2.x session. \
                      To reopen the conversation, choose Restart with… in the Restart menu and enter the conversation ID. Replace \
                      starts the session over. Restart stays unavailable until Farhelm can confirm Grok's saved \
                      conversation. Updates to Grok can occasionally break this until Farhelm is updated. (If you \
                      expected Restart here, please send feedback from the Help (?) menu.)";
        let exited = grok(json!({"state": "exited", "exit_code": 0}));
        assert_eq!(
            hover_help(&exited),
            format!("Restart unavailable — {reason}")
        );
        assert_eq!(
            menu_description(&exited, Availability::Available)
                .accessible_name()
                .to_string(),
            reason
        );
        let interrupted = grok(json!({"state": "interrupted"}));
        for words in [
            hover_help(&interrupted),
            menu_description(&interrupted, Availability::Available)
                .accessible_name()
                .to_string(),
        ] {
            assert!(words.ends_with(reason), "{words}");
        }

        let running = hover_help(&grok(json!({"state": "running"})));
        assert!(
            running.contains(
                "for Grok Build 2.x sessions, Restart becomes available once Farhelm verifies"
            ) && !running.contains("couldn't find"),
            "{running}"
        );
    }

    /// Skipping the question only grants consent for work known at the click.
    /// In particular, an incomplete roster alone can't authorize stopping a
    /// child that starts working between the click and the supervisor's check.
    #[test]
    fn only_a_working_agent_asks_and_a_skipped_question_consents_only_for_it() {
        for (status, working) in [
            (json!({"state": "running"}), true),
            (json!({"state": "idle"}), false),
            (json!({"state": "waiting"}), false),
            (json!({"state": "unknown"}), false),
            (json!({"state": "exited", "exit_code": 0}), false),
        ] {
            let row = row(status.clone(), "resume", "claude");
            assert_eq!(asks(&row, false), working, "{status}");
            assert!(!asks(&row, true), "{status}: skipped");
            assert!(!direct_consent(&row, false), "{status}: asked nothing");
            assert_eq!(direct_consent(&row, true), working, "{status}: skipped");
        }
        let mut waiting = row(json!({"state": "waiting"}), "resume", "claude");
        waiting.info.background_work_unknown = true;
        assert!(!asks(&waiting, false));
        assert!(!direct_consent(&waiting, true));
        waiting.info.has_background_work = true;
        assert!(asks(&waiting, false));
        assert!(!asks(&waiting, true));
        assert!(direct_consent(&waiting, true));
        assert!(!direct_consent(&waiting, false));
    }

    /// A Restart goes to its session's own restart route as the Restart work. Specified: `Work::Restart` on
    /// `/api/sessions/<key>/restart` for both consents; the body is checked where the window sends it.
    #[test]
    fn a_restart_goes_to_its_sessions_restart_route() {
        for consent in [false, true] {
            let built = command("a", body(consent, false, None)).unwrap();
            assert_eq!(built.work(), Work::Restart);
            assert_eq!(built.path().as_str(), "/api/sessions/a/restart");
        }
    }
}
