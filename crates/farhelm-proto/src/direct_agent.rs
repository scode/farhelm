//! The direct-agent stream: how a directly integrated agent's session reaches its viewer, and what the viewer sends
//! back. Experimental.
//!
//! A directly integrated agent has no terminal as its main surface. The supervisor speaks the agent's
//! own protocol and turns what the agent reports into
//! [`DirectAgentOutput`] events; the desktop app renders them as a terminal-styled transcript with a local prompt
//! editor, and sends [`DirectAgentInput`] messages for what the user does. An attachment's data channel carries one
//! stream or the other, never both: [`crate::AgentKind::stream_kind`] says which, and `Attach`/`Attached` name it.
//!
//! ## Layers
//!
//! These types are the general direct-integration layer, the only one on the wire. An ACP
//! `session/update`, a Codex `app-server` notification or a Claude `stream-json` line can all map onto
//! the same events, and that mapping is the supervisor's (its protocol driver and harness adapter). The vocabulary
//! includes keyed replies and thoughts, tool calls with a coarse [`ToolKind`] and diff, patch or text bodies,
//! a plan, permission requests with option IDs, structured questions as forms
//! ([`QuestionRequest`]), turns with a stop reason, the session's advertised modes, configuration choices and commands,
//! manual compaction and context usage. The source of an estimate tells the viewer how to qualify the reading.
//!
//! ## Framing and bounds
//!
//! Each message is one JSON object in one data frame, tagged by `"t"` like `GridInput`, in both directions. The
//! stream belongs to the helm–supervisor–desktop protocol, not to any permanent host surface: it changes with an
//! ordinary `PROTOCOL_VERSION` bump, and a peer of another version is refused at the hello, so nothing here decodes
//! another version's messages.
//!
//! Decoding is hardened the way the grid's is (R-29ZYE): the byte length is checked before parsing, the message must
//! be a JSON object, an unknown `"t"` is an error, and every string and list has a bound checked before the value is
//! used. An output message is at most [`DIRECT_AGENT_MAX_OUTPUT_MESSAGE`] (the helm's outbound frame bound) and an
//! input message at most [`DIRECT_AGENT_MAX_INPUT_MESSAGE`] (the 64 KiB client frame ceiling, R-4DZA6). A
//! [`DirectAgentInput::SendPrompt`] is held to [`DIRECT_AGENT_MAX_PROMPT_MESSAGE`], strictly below that ceiling, so
//! the composer can refuse an over-long prompt itself rather than have the helm end the attachment for it. A
//! [`DirectAgentInput::RespondQuestion`] has a bound of its own below the ceiling, for the same reason and because its
//! answers have to fit one transcript event ([`DIRECT_AGENT_MAX_QUESTION_RESPONSE`]).
//!
//! The helm relays both directions whole and unread, except that it reads an input message's `"t"` alone, to tell
//! whether the user's hand produced it (R-QFDQ8).
//!
//! ## Text is untrusted
//!
//! Every string an output message carries came from the agent or the host. Nothing here escapes it: the desktop app
//! renders all of it, structured controls and transcript prose alike, through its host-text escaping (R-07RYQ).
//! Identifiers are opaque and refused when they hold control characters. A viewer only echoes back the ones
//! it needs for input. Reply and thought IDs stay on the output side.

use serde::{Deserialize, Serialize};

use crate::FailedRun;

mod question;

pub use question::{
    AnsweredField, DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, DIRECT_AGENT_MAX_PENDING_QUESTIONS,
    DIRECT_AGENT_MAX_QUESTION_CHOICES, DIRECT_AGENT_MAX_QUESTION_FIELDS,
    DIRECT_AGENT_MAX_QUESTION_RESPONSE, QuestionAction, QuestionAnswer, QuestionContentProblem,
    QuestionField, QuestionFieldKind, QuestionOption, QuestionOutcome, QuestionProblem,
    QuestionRequest, QuestionTextFormat, QuestionValue, question_bytes, question_response_fits,
};

/// The largest output message: the helm's outbound frame bound (R-4DZA6), shared with the grid.
pub const DIRECT_AGENT_MAX_OUTPUT_MESSAGE: usize = crate::grid::GRID_MAX_MESSAGE;

/// The largest input message: the client frame ceiling the helm enforces on every terminal socket (R-4DZA6).
pub const DIRECT_AGENT_MAX_INPUT_MESSAGE: usize = crate::grid::GRID_MAX_INPUT_MESSAGE;

/// The largest encoded [`DirectAgentInput::SendPrompt`] message, strictly below [`DIRECT_AGENT_MAX_INPUT_MESSAGE`].
///
/// Measured on the encoded message, not on the text, because JSON escaping can multiply a prompt's length (a control
/// character becomes six bytes): a cap on the text alone could not promise the frame fits. The 4 KiB of headroom
/// keeps a prompt the composer accepted from ever meeting the helm's attachment-ending bound.
pub const DIRECT_AGENT_MAX_PROMPT_MESSAGE: usize = DIRECT_AGENT_MAX_INPUT_MESSAGE - 4 * 1024;

/// The most attachments one prompt carries.
pub const DIRECT_AGENT_MAX_ATTACHMENTS: usize = 32;

/// Maximum duration a prompt recording can report, in milliseconds (R-Q6JN1).
pub const DIRECT_AGENT_MAX_RECORDING_MS: u64 = 600_000;

/// The longest attachment path: the common `PATH_MAX`.
pub const DIRECT_AGENT_MAX_PATH_BYTES: usize = 4096;

/// The longest opaque identifier, including those used only to update transcript items.
pub const DIRECT_AGENT_MAX_ID_BYTES: usize = 256;

/// The longest short label: a tool call's title, an option's or mode's name, a command's description.
pub const DIRECT_AGENT_MAX_LABEL_BYTES: usize = 4 * 1024;

/// The ordinary list bound for plan entries, options, modes, commands, tool locations and bodies.
/// Transcript events, prompt records, save notices and undelivered prompts have their own bounds.
pub const DIRECT_AGENT_MAX_LIST: usize = 512;

/// The most transcript events one [`DirectAgentSnapshot`] carries.
pub const DIRECT_AGENT_MAX_SNAPSHOT_EVENTS: usize = 4096;

/// The most prompts the supervisor holds for one agent ([`DirectAgentSnapshot::queued_prompts`]), whoever sent them: a
/// viewer, or another agent's delivery. A prompt past it is refused.
///
/// Shared so a viewer can refuse a prompt the supervisor would refuse before it clears the editor, keeping the draft
/// (`crates/gui/farhelm-gui/src/direct_agent`); the supervisor's refusal stays the authority.
pub const DIRECT_AGENT_MAX_QUEUED_PROMPTS: usize = 16;

/// The most sent prompts [`DirectAgentSnapshot::unread_prompts`] can name. New prompts are refused at 64 unread ones, and
/// the queue can still release its 16 after that.
pub const DIRECT_AGENT_MAX_UNREAD_PROMPTS: usize = 64 + DIRECT_AGENT_MAX_QUEUED_PROMPTS;

/// A missing prompt never reached the host if the same ledger has advanced at most this far since
/// the send. The supervisor keeps settled entries by acceptance order, however late one settles (R-ACCKR).
pub const DIRECT_AGENT_SETTLED_PROMPTS: usize = 64;

/// Older checkpoints can have 4,096 unwritten prompts in addition to the queue. They all have to fit
/// until the agent reads them, even though a new send is refused at 64 unread ones.
pub const DIRECT_AGENT_MAX_PROMPT_RECORD: usize =
    4096 + DIRECT_AGENT_MAX_QUEUED_PROMPTS + DIRECT_AGENT_SETTLED_PROMPTS;

/// A viewer can retain this many undelivered prompts across live updates, oldest first.
pub const DIRECT_AGENT_MAX_UNDELIVERED: usize = 128;

/// Measure the whole list as JSON, including escaped text and attachment paths.
pub const DIRECT_AGENT_MAX_UNDELIVERED_BYTES: usize = 1024 * 1024;

/// The most bytes the prompts the supervisor holds take together, each measured by [`queued_prompt_bytes_with_intent`].
///
/// Every viewer's catch-up snapshot lists them whole so it can take any one back (R-6A50T).
/// An eighth of the stream's output bound leaves room for the pending
/// permission requests and the trimmed session state beside them. Sixteen prompts at the prompt bound would not fit.
/// The wire reports each slot's cost because an older checkpoint can hold a different ID or none at all.
pub const DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES: usize = 128 * 1024;

/// Count an ordinary prompt's checkpoint bytes against [`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`].
/// For an explicit Queue or a steer use [`queued_prompt_bytes_with_intent`].
/// An empty attachment list is written. An empty recording list is omitted, and so is an absent prompt ID.
///
/// The viewer checks this before clearing the draft. It must agree with the supervisor to the byte,
/// including JSON escapes (a control character can take six bytes) and the ID the viewer is about to send:
/// leaving the ID out would let the viewer give up a draft that the supervisor then refuses for its size.
pub fn queued_prompt_bytes(
    text: &str,
    attachments: &[String],
    recordings: &[PromptRecording],
    prompt_id: Option<&str>,
) -> usize {
    queued_prompt_bytes_with_intent(
        text,
        attachments,
        recordings,
        prompt_id,
        PromptIntent::Default,
        None,
        false,
    )
}

/// The checkpoint includes a held steer's turn or an explicit Queue choice. Count those
/// fields too so the composer and supervisor agree even at the last byte of queue space.
pub fn queued_prompt_bytes_with_intent(
    text: &str,
    attachments: &[String],
    recordings: &[PromptRecording],
    prompt_id: Option<&str>,
    intent: PromptIntent,
    steer_turn: Option<u64>,
    synthetic: bool,
) -> usize {
    /// The measured shape. Field order matters for nothing but readability; JSON length does not depend on it.
    #[derive(Serialize)]
    struct Measured<'a> {
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        synthetic: bool,
        text: &'a str,
        attachments: &'a [String],
        #[serde(skip_serializing_if = "<[PromptRecording]>::is_empty")]
        recordings: &'a [PromptRecording],
        #[serde(skip_serializing_if = "Option::is_none")]
        prompt_id: Option<&'a str>,
        #[serde(skip_serializing_if = "PromptIntent::is_default")]
        intent: PromptIntent,
        #[serde(skip_serializing_if = "Option::is_none")]
        steer_turn: Option<u64>,
    }
    serde_json::to_vec(&Measured {
        synthetic,
        text,
        attachments,
        recordings,
        prompt_id,
        intent,
        steer_turn,
    })
    .map_or(usize::MAX, |bytes| bytes.len())
}

/// The text of the [`NoticeKind::Info`] notice a Restart puts below the transcript it carries into the new run: the
/// line between the two runs (R-MG4R6).
///
/// It is shared because a viewer reads it, not only draws it: the notice is the one mark of where the current run's
/// transcript begins, and the desktop app hides an earlier run's checkout-preparation notices by it (R-20EX4). The
/// supervisor writes it into the carried transcript, which a checkpoint keeps, so changing the text would leave the
/// separators of runs carried before the change unrecognized; an earlier run's notices would then read as the current
/// run's while it starts.
pub const RESTART_SEPARATOR: &str = "Restarted: the conversation continues below";

/// What earlier supervisors put last in a tool call's body when a diff in it lost changed lines. Checkpoints still hold it
/// and viewers recognize a shortened call by it, so the text never changes (R-BGGMT).
pub const CUT_DIFF_TEXT: &str =
    "This edit is too long to show in full. Any +/− counts above only include the lines shown.";

/// Why a direct-agent message was refused. Callers never branch on the text.
#[derive(Debug, thiserror::Error)]
pub enum DirectAgentError {
    /// The message is larger than its direction, or its kind, allows.
    #[error("direct-agent message is {len} bytes, over the {max}-byte limit")]
    TooLarge { len: usize, max: usize },
    /// Not JSON, an unknown `t`, or a missing or mistyped field.
    #[error("direct-agent message is malformed: {0}")]
    Json(#[from] serde_json::Error),
    /// A field breaks a bound.
    #[error("direct-agent message breaks a bound: {0}")]
    Bound(String),
}

/// Shorthand for a [`DirectAgentError::Bound`] with a formatted message.
macro_rules! bound {
    ($($arg:tt)*) => {
        DirectAgentError::Bound(format!($($arg)*))
    };
}

pub mod permissions;

// ---- What keeps a `/clear` from running ----------------------------------------------------------------------------

/// What stands in the way of a `/clear` on a ready agent.
///
/// The app refuses the command itself for whatever it can see, and the supervisor refuses it for whatever changed
/// meanwhile (R-QHC43, R-BWGME). The user can't tell which of the two spoke, so both take their words from here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearObstacle {
    /// A turn runs, or prompts wait for one.
    Working,
    /// The agent waits for the user to answer a permission request.
    Permission,
    /// The agent waits for the user to answer a form.
    Question,
    /// The agent hasn't answered a change of its mode or settings.
    Setting,
    /// Confirmation can finish after the turn ends. There is no
    /// setting request the user can cancel during this wait.
    ConfirmingSetting,
    /// An earlier `/clear` still waits for its new conversation, and a stop can give up on it.
    Clearing,
    /// Escape can't cancel the earlier clear. Claude may already have read it, or an older supervisor
    /// switched a Guarded ACP run before it finished setup (R-BWGME, R-AE47K).
    SettingUp {
        /// Whether Restart is offered. Where it isn't, Stop is the way out (R-3XDE5).
        restart: bool,
        /// Whether prompts wait for that conversation. Restart is refused until the user has taken them back.
        waiting: bool,
    },
}

impl ClearObstacle {
    /// What is in the way and how to get past it, to follow [`clear_refused`]'s opening words.
    pub fn reason(self) -> &'static str {
        match self {
            Self::Working => {
                "the agent is still working. Press Escape until it stops, then try again."
            }
            Self::Permission => {
                "the agent is waiting for permission. Answer the request or press Escape, then try again."
            }
            Self::Question => {
                "the agent is waiting for an answer to its question. Answer it or press Escape, then try again."
            }
            Self::Setting => {
                "the agent has not confirmed a setting yet. Try again, or press Escape to stop waiting."
            }
            Self::ConfirmingSetting => {
                "the agent is still confirming a model or effort change. Try again in a moment."
            }
            Self::Clearing => {
                "a new conversation is already being started. Press Escape to stop waiting."
            }
            Self::SettingUp {
                restart: true,
                waiting: false,
            } => {
                "the agent has not finished setting up the new conversation. If it doesn't finish, use Restart."
            }
            Self::SettingUp {
                restart: false,
                waiting: false,
            } => {
                "the agent has not finished setting up the new conversation. If it doesn't finish, use Stop."
            }
            Self::SettingUp {
                restart: true,
                waiting: true,
            } => {
                "the agent has not finished setting up the new conversation. If it doesn't finish, take the queued \
                 prompts back with Escape, then use Restart."
            }
            Self::SettingUp {
                restart: false,
                waiting: true,
            } => {
                "the agent has not finished setting up the new conversation. If it doesn't finish, take the queued \
                 prompts back with Escape to keep them, then use Stop."
            }
        }
    }
}

/// The sentence a refused `/clear` shows, whoever refused it: that nothing was cleared, and why.
pub fn clear_refused(reason: &str) -> String {
    format!("The conversation was not cleared: {reason}")
}

// ---- Supervisor to viewer ------------------------------------------------------------------------------------------

/// One supervisor-to-viewer message on a direct-agent stream.
///
/// An attach's catch-up is one [`DirectAgentOutput::Snapshot`], one or more [`DirectAgentOutput::Prompts`]
/// messages, then the ordinary `ReplayComplete` marker, then live events. Neither prompt records nor
/// acknowledgements belong in the transcript. It also excludes snapshots
/// and the live-only [`DirectAgentOutput::PhaseChanged`], [`DirectAgentOutput::QueueUpdated`],
/// [`DirectAgentOutput::UnreadUpdated`], [`DirectAgentOutput::SubagentsUpdated`],
/// [`DirectAgentOutput::PendingChanged`], [`DirectAgentOutput::TurnUncertain`] and
/// [`DirectAgentOutput::QuestionRequested`]. It excludes [`DirectAgentOutput::PromptRefused`],
/// [`DirectAgentOutput::QuestionResponseRefused`], [`DirectAgentOutput::ClearRefused`],
/// [`DirectAgentOutput::CompactRefused`] and a notice of the kind
/// [`NoticeKind::InputRefused`] too, which answer one viewer and are no part of the conversation.
/// An accepted Compact belongs to the snapshot's current metadata, never a metadata update in its transcript.
///
/// Every answer to a [`DirectAgentInput::SendPrompt`] names the prompt by the `prompt_id` it was sent with: the
/// queue's [`QueuedPrompt`], the [`DirectAgentOutput::UserPrompt`] and the refusal. That ID is how a viewer tells its
/// own prompts apart from each other, from another viewer's and from history with the same words (R-A70GF).
///
/// Optional times are Unix milliseconds when the supervisor observed the event live. A missing time stays unknown.
/// Replaying a conversation, catching up with a host's journal or drawing an event never dates it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum DirectAgentOutput {
    /// The session's current state and the most recent transcript that fits, sent first on every attach.
    ///
    /// Boxed because transcripts are lists of this enum, and no transcript holds a snapshot. Inline, the snapshot
    /// would set the size of every event in them, at about twice what the next largest variant needs. The box
    /// doesn't show on the wire.
    Snapshot(Box<DirectAgentSnapshot>),
    /// The prompt record taken with the snapshot. Wait for `last` before deciding a prompt is missing.
    /// All parts carry the same ledger ID and acceptance count. A later update carries only new undelivered
    /// prompts, each update complete in itself (`last` set). Neither kind belongs in the transcript.
    Prompts {
        ledger: String,
        accepted: u64,
        record: Vec<PromptEntry>,
        undelivered: Vec<Undelivered>,
        last: bool,
    },
    /// A checkpoint first holds these prompts or their undelivered entries. An echo by itself is no
    /// reason to forget an unsaved prompt. This acknowledgement is live only.
    PromptsSaved {
        prompt_ids: Vec<String>,
        accepted: u64,
    },
    /// ACP echoes a new turn's prompts immediately before `TurnStarted`, one row for each of those that had waited
    /// for it together (R-ACCKR). So does Claude. Codex announces the turn first
    /// and echoes its prompts only on acceptance. A rejected start has no echo. A steer appears inside the open
    /// turn once Codex adds it to the conversation, which may be long after it accepted it, or never. A load
    /// can also replay past prompts without starting turns (R-6A50T).
    UserPrompt {
        /// An agent supplied this message. Keep the attribution with
        /// the echo even after its prompt record ages out.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        synthetic: bool,
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachments: Vec<String>,
        /// Only an echo of a viewer's prompt can have recordings. Replay can't establish their origin.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        recordings: Vec<PromptRecording>,
        /// The ID the prompt was sent with ([`DirectAgentInput::SendPrompt`]), or the supervisor's own for a prompt
        /// from another agent or at launch. A replay cannot give the ID back because the agent never saw it.
        /// Older builds also recorded some prompts without IDs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt_id: Option<String>,
    },
    /// The prompt was refused before dispatch or the agent rejected the start or steer after dispatch.
    /// `text` is the reason, for the user. An input that has no ID to name is refused with a
    /// [`NoticeKind::InputRefused`] notice.
    ///
    /// Live only, and sent only to the viewer whose prompt it was: [`DirectAgentOutput::validate`] refuses it inside
    /// a snapshot's transcript. It says nothing about any other prompt, since it can overtake the answers to earlier
    /// ones (R-HCKBW). A full refusal backlog ends the attachment so the viewer gets a fresh record (R-1RGP7).
    PromptRefused { prompt_id: String, text: String },
    /// The [`DirectAgentInput::NewConversation`] this viewer sent did nothing: the conversation and every waiting
    /// prompt stay as they are. `text` is the whole sentence for the user ([`clear_refused`]).
    ///
    /// It is an event of its own because the app emptied its editor when it sent the command, and gives the command
    /// back on this. Live only and sent only to the viewer that asked (R-1RGP7).
    ClearRefused { text: String },
    /// The supervisor declined this viewer's Compact before it started. The old reading still applies.
    /// After acceptance, even failure belongs to [`SessionMeta::compact`] so a reconnect sees the outcome.
    CompactRefused { request_id: String, text: String },
    /// A change to one visible reply. The supervisor mints the item ID, so a later run reusing the
    /// agent's own IDs cannot rewrite an earlier reply in the same transcript (R-5B6V2).
    AssistantTextDelta {
        item_id: String,
        /// Strictly increasing per item. A bounded snapshot can start partway through the sequence.
        revision: u64,
        /// Replace the entire item in place, withdrawing it if the replacement is empty.
        /// Otherwise append, even if another item has since appeared.
        replace: bool,
        text: String,
        /// A reply block takes its last chunk's time, even if that clears an earlier observation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        observed_at_ms: Option<u64>,
    },
    /// A change to one collapsed thought. Identity, revision and replacement have the same
    /// meaning as on [`DirectAgentOutput::AssistantTextDelta`].
    ThoughtDelta {
        item_id: String,
        revision: u64,
        replace: bool,
        text: String,
    },
    /// The agent started a tool call.
    ToolCallStarted {
        id: String,
        /// Absent for a call first seen complete. Repeated starts never reset the original time.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        started_at_ms: Option<u64>,
        kind: ToolKind,
        title: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        locations: Vec<ToolLocation>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        body: Vec<ToolBody>,
        /// Counts for the whole edit, including diffs left out of the body.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        diff_totals: Option<ToolDiffTotals>,
        /// Body parts left out entirely. Several can concern the same file.
        #[serde(default, skip_serializing_if = "is_zero")]
        omitted_parts: u32,
    },
    /// The agent changed a running tool call. A supplied body replaces the previous body and both counts
    /// together, even when the counts default. An absent title, location list or body leaves that part alone.
    ToolCallUpdated {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locations: Option<Vec<ToolLocation>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        body: Option<Vec<ToolBody>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        diff_totals: Option<ToolDiffTotals>,
        #[serde(default, skip_serializing_if = "is_zero")]
        omitted_parts: u32,
    },
    /// A tool call ended. A supplied body replaces the previous body and both counts as on an update.
    ToolCallFinished {
        id: String,
        /// Only the first completion counts. A call first seen complete has neither endpoint.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        finished_at_ms: Option<u64>,
        outcome: ToolOutcome,
        /// Only a reported command exit code. Completion alone says nothing about whether it was zero.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        exit_code: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        body: Option<Vec<ToolBody>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        diff_totals: Option<ToolDiffTotals>,
        #[serde(default, skip_serializing_if = "is_zero")]
        omitted_parts: u32,
    },
    /// The agent's plan, whole: each update replaces the previous plan.
    PlanUpdated { entries: Vec<PlanEntry> },
    /// The agent asks the user to choose before it goes on (see R-N40W8 for how the viewer presents the request). The
    /// viewer answers with [`DirectAgentInput::RespondPermission`] naming one of `options`.
    PermissionRequested(PermissionRequest),
    /// A permission request was answered or withdrawn, from this viewer, another, or the agent itself.
    PermissionResolved {
        request_id: String,
        outcome: PermissionOutcome,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resolved_at_ms: Option<u64>,
    },
    /// The agent asks the user to fill in a form, which can leave the conversation open to prompts. The viewer uses
    /// [`DirectAgentInput::RespondQuestion`] naming the form and its fields by the IDs given here.
    ///
    /// Live only: [`DirectAgentOutput::validate`] refuses it inside a snapshot's transcript, and a viewer that attaches
    /// later reads the waiting forms from the snapshot's `pending_questions`. A form in history could otherwise come
    /// back to life, or be trimmed while it still waits. What stays in the transcript is its
    /// [`DirectAgentOutput::QuestionResolved`].
    QuestionRequested(QuestionRequest),
    /// A form stopped waiting: this viewer or another answered it, or it was withdrawn. It takes the form out of the
    /// list the snapshot or a [`DirectAgentOutput::QuestionRequested`] put it in, and is the one lasting record of it,
    /// so an answered form carries everything it asked and everything submitted.
    QuestionResolved {
        request_id: String,
        /// What the agent asked. The supervisor may cut it, visibly, for an outcome without answers.
        message: String,
        outcome: QuestionOutcome,
        /// The tool call that asked ([`QuestionRequest::tool_call`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool_call: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resolved_at_ms: Option<u64>,
    },
    /// The supervisor did not take the response this viewer sent as `submission_id`, and the form still stands as the
    /// viewer last saw it unless a [`DirectAgentOutput::QuestionResolved`] says otherwise. `text` is the reason, for
    /// the user.
    ///
    /// It names both the form and the attempt so a viewer unlocks exactly the submission it was waiting on, whatever
    /// order warnings and other answers arrive in. Live only and sent only to the viewer that responded (R-1RGP7).
    QuestionResponseRefused {
        request_id: String,
        submission_id: String,
        text: String,
    },
    /// A new turn, including one the agent started without a prompt. A viewer can target it
    /// with Stop immediately, even while the agent has yet to accept a prompt.
    TurnStarted {
        /// Supervisor-minted, increasing within one agent run.
        turn: u64,
        /// Unix milliseconds, for the viewer's elapsed-time display and, with `turn`, to tell a Restart's new turn
        /// from an earlier run's turn of the same number (R-6A50T, R-W4Y0S).
        started_at_ms: u64,
    },
    /// Lost output makes this turn's elapsed time unreliable through its end, even if no gap row survives.
    /// Live only. Reattaching viewers get [`ActiveTurn::uncertain`] instead.
    TurnUncertain { turn: u64 },
    /// A turn ended. The agent waits for the next prompt, unless a newer prompt ended this turn
    /// ([`StopReason::Superseded`], R-S4ME6).
    TurnFinished {
        turn: u64,
        stop_reason: StopReason,
        /// Absent on supersession, after lost continuity or on a synthetic close so replay cannot revive a
        /// duration the supervisor never measured (R-MG4R6).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        finished_at_ms: Option<u64>,
    },
    /// Replace all session metadata. A Compact outcome and its optional reading take effect together.
    /// An omitted reading clears the old one.
    SessionMetaUpdated(SessionMeta),
    /// A line from Farhelm or the agent that is not part of the conversation.
    Notice { kind: NoticeKind, text: String },
    /// Earlier events were lost because the agent produced more than the supervisor keeps; the transcript before
    /// this point is incomplete. A permission request lost in the gap is resolved explicitly, never left hanging.
    OutputGap {
        /// How many events were lost, when the supervisor knows.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        omitted: Option<u64>,
    },
    /// The agent process ended. The transcript stays viewable.
    Exited {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        signal: Option<i32>,
    },
    /// The session's [`DirectAgentPhase`] changed; the new value replaces the one the snapshot or an earlier change
    /// gave. Live only: it is never part of a transcript, so [`DirectAgentOutput::validate`] refuses it inside a
    /// snapshot's, and a viewer that attaches later reads the phase from the snapshot instead.
    PhaseChanged { phase: DirectAgentPhase },
    /// Replace the whole pinned roster, including the count of work outside the root turn. Live only.
    SubagentsUpdated(Subagents),
    /// The prompts the supervisor holds for the agent changed: `prompts` is the whole queue after the change, oldest
    /// first, and replaces the list the snapshot or an earlier update gave. The supervisor sends one whenever a prompt
    /// joins the queue, leaves it for the agent, is taken back with [`DirectAgentInput::Stop`] or is dropped
    /// because the agent can take no more work. It also sends one when what a listed prompt waits for changes.
    /// The dequeue precedes any [`DirectAgentOutput::UserPrompt`]
    /// echo. Prompts that open a turn together leave in one update. ACP keeps the echoes adjacent to `TurnStarted`.
    /// Codex waits for acceptance to echo a start, and keeps an
    /// accepted steer listed until it adds the steer to the conversation (R-6A50T). Live only, like
    /// a phase change: [`DirectAgentOutput::validate`] refuses it inside a snapshot's transcript, and a viewer that
    /// attaches later reads the queue from the snapshot's `queued_prompts`.
    QueueUpdated {
        prompts: Vec<QueuedPrompt>,
        /// The ID of the prompt taken back at a viewer's request, absent for every other change. The viewer that
        /// asked already has the text and attachments, either from its own send or from the queue it saw.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retracted: Option<String>,
    },
    /// Sent prompts that already have a row but show no sign of a read. `prompts` replaces the whole list. Live only, like
    /// the queue: an old list replayed from a transcript would mark answered prompts as unread again.
    UnreadUpdated { prompts: Vec<UnreadPrompt> },
    /// What the supervisor waits for between turns changed; the new value replaces the one the snapshot or an earlier
    /// change gave. Without this a viewer sees an idle agent while a `/clear` is refused for a reason it cannot name,
    /// and has nothing to aim a stop at. Live only, like a phase change: [`DirectAgentOutput::validate`] refuses it
    /// inside a snapshot's transcript, and a viewer that attaches later reads the snapshot's `pending`.
    PendingChanged {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pending: Option<PendingChange>,
    },
}

// ---- Prompt settlement -------------------------------------------------------------------------------------------

/// One accepted prompt. A turn ending locally does not prove the agent read it. Likewise a new state
/// can reach a viewer before a checkpoint holds it, so neither fact follows from `state`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptEntry {
    pub prompt_id: String,
    pub state: PromptState,
    /// The open turn this prompt started or joined. The last sent prompt needn't belong to
    /// the open turn, since the agent can start one by itself and the transcript can be cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<u64>,
    pub read: bool,
    pub saved: bool,
}

/// A prompt leaves `Waiting` on release, refusal or take-back. A run can end with no evidence either
/// way about a prompt it handed off. A protocol refusal can establish non-delivery even after a write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptState {
    Waiting,
    Sent,
    /// Give the prompt back from the sender's outbox, even if its live refusal was lost.
    Refused,
    TakenBack,
    Undelivered,
    Uncertain,
}

/// A prompt the host kept outside the transcript for recall. Missing text means the host couldn't keep
/// the whole text. An empty string means the prompt had only files. A recording counts as one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Undelivered {
    pub prompt_id: String,
    pub text: Option<String>,
    pub attachments: Vec<String>,
    /// When even the paths didn't fit, the viewer still needs to say how many files it can't restore.
    /// Keep the field order and omission of zero in sync with the checkpoint for `undelivered_bytes`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub missing_files: u8,
    pub uncertain: bool,
    pub after: After,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub synthetic: bool,
}

/// Keep zero counts out of the byte budgets for undelivered prompts and tool calls.
fn is_zero<T: Default + PartialEq>(count: &T) -> bool {
    *count == T::default()
}

/// Where the prompt belongs in recall order. Replayed history and old transcripts can lack prompt IDs.
/// Keep the checkpoint's spelling so its byte bound also holds here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum After {
    First,
    LastWithoutId,
    Prompt(String),
}

/// Measure the list as the host stores it, including JSON escapes, commas and brackets. When a live
/// update pushes the list over its bound the viewer must evict exactly the same entries as the host.
pub fn undelivered_bytes(entries: &[Undelivered]) -> usize {
    serde_json::to_vec(entries).map_or(usize::MAX, |bytes| bytes.len())
}

impl Undelivered {
    /// The recall anchor names a prompt just as the entry itself does. A missing text doesn't
    /// exempt either ID or any path from the usual bounds.
    fn validate(&self) -> Result<(), DirectAgentError> {
        check_id("undelivered prompt id", &self.prompt_id)?;
        if let After::Prompt(id) = &self.after {
            check_id("preceding prompt id", id)?;
        }
        if self.missing_files != 0
            && (self.text.is_some()
                || !self.attachments.is_empty()
                || usize::from(self.missing_files) > DIRECT_AGENT_MAX_ATTACHMENTS)
        {
            return Err(bound!("invalid missing file count for undelivered prompt"));
        }
        validate_prompt(
            self.text.as_deref().unwrap_or_default(),
            &self.attachments,
            &[],
        )
    }
}

/// Apply the same bounds to a single message and to the assembled record. A viewer must bound the
/// whole catch-up even if each individual frame would fit.
pub fn check_prompt_record(
    record: &[PromptEntry],
    undelivered: &[Undelivered],
) -> Result<(), DirectAgentError> {
    if record.len() > DIRECT_AGENT_MAX_PROMPT_RECORD
        || undelivered.len() > DIRECT_AGENT_MAX_UNDELIVERED
    {
        return Err(bound!("too many prompt entries"));
    }
    for entry in record {
        check_id("recorded prompt id", &entry.prompt_id)?;
    }
    for entry in undelivered {
        entry.validate()?;
    }
    if !undelivered.is_empty() {
        check_len(
            undelivered_bytes(undelivered),
            DIRECT_AGENT_MAX_UNDELIVERED_BYTES,
        )?;
    }
    Ok(())
}

/// Split catch-up at entry boundaries. Even an empty record needs a final message so a viewer can
/// distinguish a new session from a link that broke after the snapshot. Preserve both lists' order
/// and repeat the same ledger and count in each part. An individual undelivered entry has to fit
/// with the envelope. An oversized entry fails here (R-7KWMV).
pub fn prompt_messages(
    ledger: &str,
    accepted: u64,
    record: Vec<PromptEntry>,
    undelivered: Vec<Undelivered>,
) -> Result<Vec<DirectAgentOutput>, DirectAgentError> {
    check_prompt_record(&record, &undelivered)?;
    prompt_frames(ledger, accepted, Some(record), undelivered)
}

/// Append in the host's order. A single exit can add more than the list will retain. Send even
/// entries evicted later in the same batch, since adding a large entry can evict an older one that
/// would fit beside the final survivors. Each frame stands alone once catch-up has finished.
pub fn prompt_additions(
    ledger: &str,
    accepted: u64,
    additions: Vec<Undelivered>,
) -> Result<Vec<DirectAgentOutput>, DirectAgentError> {
    if additions.is_empty() {
        return Ok(Vec::new());
    }
    prompt_frames(ledger, accepted, None, additions)
}

/// Share the frame budget and packing order. A record, even an empty one, means this is catch-up,
/// where only the final frame permits the viewer to act on the record.
fn prompt_frames(
    ledger: &str,
    accepted: u64,
    record: Option<Vec<PromptEntry>>,
    undelivered: Vec<Undelivered>,
) -> Result<Vec<DirectAgentOutput>, DirectAgentError> {
    check_id("prompt ledger", ledger)?;
    let live = record.is_none();
    let message = |record, undelivered, last| DirectAgentOutput::Prompts {
        ledger: ledger.into(),
        accepted,
        record,
        undelivered,
        last,
    };
    // Measure escaped JSON, including the envelope. `false` takes one byte more than `true`.
    let envelope = serde_json::to_vec(&message(vec![], vec![], false))?.len();
    let mut used = envelope;
    let mut messages = Vec::new();
    let mut entries = Vec::new();
    let mut kept = Vec::new();
    // Each record entry is only an ID, a state and two flags. An undelivered entry can be much
    // bigger, so check it fits on its own before starting a fresh frame for it.
    for entry in record.unwrap_or_default() {
        let size = serde_json::to_vec(&entry)?.len();
        if used + size + usize::from(!entries.is_empty()) > DIRECT_AGENT_MAX_OUTPUT_MESSAGE {
            messages.push(message(std::mem::take(&mut entries), vec![], false));
            used = envelope;
        }
        used += size + usize::from(!entries.is_empty());
        entries.push(entry);
    }
    for entry in undelivered {
        if live {
            entry.validate()?;
        }
        let size = serde_json::to_vec(&entry)?.len();
        check_len(envelope + size, DIRECT_AGENT_MAX_OUTPUT_MESSAGE)?;
        if kept.len() == DIRECT_AGENT_MAX_UNDELIVERED
            || used + size + usize::from(!kept.is_empty()) > DIRECT_AGENT_MAX_OUTPUT_MESSAGE
        {
            messages.push(message(
                std::mem::take(&mut entries),
                std::mem::take(&mut kept),
                live,
            ));
            used = envelope;
        }
        used += size + usize::from(!kept.is_empty());
        kept.push(entry);
    }
    messages.push(message(entries, kept, true));
    Ok(messages)
}

/// A request of the user's that the agent has not answered, while no turn is open (R-ZE9PQ).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingChange {
    /// What a [`StopTarget::Pending`] quotes to give up on it. It names the change only on the attachment that was
    /// shown it (R-ZE9PQ, R-HCKBW).
    pub id: u64,
    pub kind: PendingKind,
}

/// What a [`PendingChange`] waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum PendingKind {
    /// The agent's answer to one or more mode or setting changes. Every one up to the shown ID is given up together.
    Settings,
    /// A clear can still be pending on either side of the switch to the new conversation (R-BWGME).
    Clear {
        /// Whether a stop can end the wait. Claude and a Guarded ACP clear already switched by an
        /// older supervisor can require Restart or Stop instead (R-AE47K).
        can_give_up: bool,
        /// True once the run has switched. The agent may have supplied the new ID earlier
        /// (R-6A50T). For the viewer's prompt hold see R-A70GF.
        named: bool,
    },
}

/// Where the agent's protocol session stands, so a viewer can tell an agent that cannot take work yet from one that
/// can, and either from one that never will.
///
/// It is the session's protocol state, not its activity: a turn in progress, a permission request or a conversation
/// clear all happen while the phase stays [`DirectAgentPhase::Ready`]. The supervisor's direct-agent runtime decides
/// it and says when it changes (R-ZE9PQ, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirectAgentPhase {
    /// The agent process or its protocol session is still being set up: prompts are held until it is ready.
    Starting,
    /// The protocol session is open and takes prompts.
    Ready,
    /// The run failed before the conversation the viewer holds could take a prompt, and the agent will take none.
    /// Which failures read this way is the supervisor's (R-ZE9PQ).
    Failed,
    /// The protocol session opened and was then lost (the agent's output ended, say): the agent will take no further
    /// prompt, though the transcript up to that point stays.
    SessionLost,
}

/// Cap the space taken from the transcript and editor. The count of hidden rows travels separately.
pub const DIRECT_AGENT_SUBAGENT_ROWS: usize = 3;

/// Current observations only. A viewer gets no child conversation or address it could send input to.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subagents {
    pub rows: Vec<Subagent>,
    pub overflow: u32,
    /// Includes running children outside the visible rows and commands that outlived their turn.
    /// A child waiting for a decision alone contributes nothing.
    pub background_count: u32,
    /// Lost output or a tracking limit means zero confirmed workers no longer establishes inactivity.
    pub incomplete: bool,
}

/// The key follows one child across follow-ups within a run. The time belongs to its current interval
/// alone. Both text fields are untrusted and need the same escaping as the rest of the conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subagent {
    pub key: u64,
    pub label: String,
    /// What this run was asked to do, for display only. A roster update
    /// can add or replace a progress report here. When the assignment
    /// is unknown, the report can be the entire text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignment: Option<String>,
    pub state: SubagentState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at_ms: Option<u64>,
}

/// Idle and completed children leave the pinned list. Neither outcome proves success.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubagentState {
    Running,
    Waiting,
    Unknown,
    Interrupted,
    Failed,
}

impl Subagents {
    /// Empty rosters cost nothing on sessions without delegation or background work.
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// Apply the same bounds on attach and on each live replacement. Duplicate keys would make a
    /// reused child indistinguishable from two children working at once.
    fn validate(&self) -> Result<(), DirectAgentError> {
        if self.rows.len() > DIRECT_AGENT_SUBAGENT_ROWS {
            return Err(bound!("too many pinned subagents"));
        }
        for (index, row) in self.rows.iter().enumerate() {
            if row.key == 0 || self.rows[..index].iter().any(|other| other.key == row.key) {
                return Err(bound!("invalid or repeated subagent key"));
            }
            check_label("subagent", &row.label)?;
            if let Some(assignment) = &row.assignment {
                check_label("subagent assignment", assignment)?;
            }
        }
        Ok(())
    }
}

/// The state a fresh attach starts from: what the session looks like now, and the transcript that led here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectAgentSnapshot {
    /// Where the agent's protocol session stands as of this snapshot. Required: a viewer has no safe default to
    /// assume, since `Ready` would offer a prompt box an agent cannot take and `Starting` would never end.
    pub phase: DirectAgentPhase,
    /// Which agent run this snapshot shows (R-6A50T): the opaque identity a direct Error also carries, taken from the
    /// agent host the supervisor adopted. It stays the same across reattachments to one run, a supervisor restart
    /// included, and differs for any other run, a Restart's replacement included, whatever the transcript still shows:
    /// a carried transcript, a `session/load` replay or a trim can each hide the Restart separator. A viewer binds
    /// prompts waiting locally to the run they were typed for and sends them to no other (R-A70GF). `Unknown` means
    /// the supervisor cannot say, and a viewer never takes it for the same run as anything. Required, like the phase:
    /// a peer that ignored it would deliver those prompts to whichever run answered.
    pub run: FailedRun,
    /// How many clears opened a new conversation in this run. A reattach can miss the whole clear,
    /// so the pending change alone cannot tell a viewer where a held draft would go.
    pub conversation: u64,
    /// The latest transcript opened independently of the requested clear.
    /// Required even after setup ends. A reconnect can miss every live event
    /// and must never send a held batch to this unintended destination.
    pub unexpected_reset: bool,
    /// Current session metadata. No reading from transcript history carries over to this snapshot.
    pub meta: SessionMeta,
    /// The agent's current plan, empty when it has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plan: Vec<PlanEntry>,
    /// The turn in progress, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<ActiveTurn>,
    /// Every permission request still waiting for an answer, oldest first,
    /// except a restored one that cannot be offered (R-2G0T3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_permissions: Vec<PermissionRequest>,
    /// Every form still waiting for an answer, whole, oldest first. This list alone says what can be answered: a form
    /// that is not here is over, whatever the transcript shows (R-6A50T).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_questions: Vec<QuestionRequest>,
    /// The pinned rows as of attach. A later [`DirectAgentOutput::SubagentsUpdated`] replaces them all.
    #[serde(default, skip_serializing_if = "Subagents::is_empty")]
    pub subagents: Subagents,
    /// Prompts the supervisor still holds, oldest first. Every later change reaches a live viewer as a
    /// [`DirectAgentOutput::QueueUpdated`]. Settle a send from the record that follows this snapshot (R-6A50T).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub queued_prompts: Vec<QueuedPrompt>,
    /// Sent prompts without a sign of a read, oldest first. Every later change reaches a live viewer as a
    /// [`DirectAgentOutput::UnreadUpdated`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread_prompts: Vec<UnreadPrompt>,
    /// What the supervisor waits for between turns, if anything. Later changes reach a live viewer as a
    /// [`DirectAgentOutput::PendingChanged`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<PendingChange>,
    /// The most recent transcript events that fit, oldest first, led while the phase is starting or failed by a
    /// bounded prefix of the current run's checkout-preparation notices (R-6A50T). Excludes snapshots and live-only
    /// events (see [`DirectAgentOutput`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transcript: Vec<DirectAgentOutput>,
    /// Events before or between those in `transcript` exist but are not here (R-6A50T): the supervisor's transcript
    /// bound or this message's size bound dropped them. The viewer says so above the first event.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub earlier_omitted: bool,
}

/// Only the app that recorded the audio can identify it and the instruction it inserted.
/// The supervisor keeps this for viewers. The agent gets only the prompt text and attachment paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptRecording {
    /// Zero-based index in this prompt's attachments. Each attachment can appear at most once.
    pub attachment: usize,
    /// Length of the captured audio, up to ten minutes.
    pub duration_ms: u64,
    /// Half-open byte range in the sent text. Absent if dictation inserted nothing or the user edited it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "instruction_range"
    )]
    pub instruction: Option<std::ops::Range<usize>>,
}

/// The stream tolerates extra fields even inside an instruction (R-W3HK1).
/// Serde's decoder for Range rejects them, so use the same shape with a derived decoder here.
fn instruction_range<'de, D: serde::Deserializer<'de>>(
    decoder: D,
) -> Result<Option<std::ops::Range<usize>>, D::Error> {
    #[derive(Deserialize)]
    struct Bounds {
        start: usize,
        end: usize,
    }
    Ok(Option::<Bounds>::deserialize(decoder)?.map(|bounds| bounds.start..bounds.end))
}

/// What a listed prompt is waiting for. The drivers decide, so a viewer needn't know which agent it talks to (R-48XTJ).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitsOn {
    /// A new turn. The prompt is the supervisor's until the open one ends, and can be taken back.
    TurnEnd,
    /// The agent accepted the prompt and will read it before its next model step. It can no longer be taken back or
    /// refused, and doesn't count as queued for the user. It still counts toward the queue's limits.
    CurrentStep,
}

/// The wait to explain under a listed prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptWait {
    pub on: WaitsOn,
    /// When the supervisor took the prompt. Absent for a prompt restored from a checkpoint that didn't save it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since_ms: Option<u64>,
}

/// A prompt the agent was given and hasn't shown any sign of reading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreadPrompt {
    /// The ID of its [`DirectAgentOutput::UserPrompt`].
    pub prompt_id: String,
    /// When the wait began: the start of the prompt's turn for an agent that reports reads, else when the supervisor
    /// took the prompt. Absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since_ms: Option<u64>,
    /// Whether the agent reports reads at all. Without it a missing sign proves nothing, however long the wait.
    pub reports_reads: bool,
}

/// A held prompt keeps its recordings so a viewer can take it back even after reconnecting.
/// A steer the agent accepted stays listed until the agent adds it to the conversation ([`WaitsOn::CurrentStep`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedPrompt {
    /// Take-back and recall preserve the original sender.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub synthetic: bool,
    /// The same ID across queue updates, a supervisor restart and the eventual echo or take-back (R-QEZRK).
    pub prompt_id: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recordings: Vec<PromptRecording>,
    /// Use the reported cost because a derived ID takes no space in the restored queue slot (R-7KWMV).
    pub checkpoint_bytes: usize,
    /// Absent when the supervisor holds the prompt for any reason other than the two in [`WaitsOn`], such as a steer
    /// whose request hasn't been answered yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<PromptWait>,
}

/// A turn in progress, as a snapshot reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveTurn {
    pub turn: u64,
    /// The original start still identifies the turn across reattachments even when elapsed time is unknown.
    pub started_at_ms: u64,
    /// Lost output may have hidden the end of this turn. Trimming the transcript alone never sets this.
    pub uncertain: bool,
}

/// What a tool call does, coarsely, for the viewer's icon and default folding (which the desktop app's direct-agent
/// module specifies). Protocol-neutral: a driver maps its protocol's kinds onto these and anything else onto
/// [`ToolKind::Other`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    Other,
}

/// A file a tool call touches, for the viewer's clickable path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolLocation {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// Line counts as drawn by the desktop. When present on a tool event, these cover all its diffs
/// before any cut, even when the body no longer contains a diff (R-BGGMT).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDiffTotals {
    pub added: u64,
    pub removed: u64,
}

/// How to read a file change when the agent supplies a patch instead of both versions of a file.
/// Count all supplied lines for adds and deletes. Show an update as a unified diff, possibly with a move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum PatchKind {
    Add,
    Delete,
    Update {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        move_path: Option<String>,
    },
}

/// A proposed change is no evidence that the agent wrote the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatchStatus {
    Proposed,
    Applied,
    Failed,
}

/// One part of what a tool call shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ToolBody {
    /// A file change, with no `old_text` for a new file. Both texts keep what a viewer needs to draw the change.
    /// In a tool event they can be excerpts around the first difference (R-BGGMT).
    Diff {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        old_text: Option<String>,
        new_text: String,
        /// Changed text is missing, even if only part of a line. Dropping identical context leaves this
        /// false. Permission requests must always have every changed line (R-77XBE).
        #[serde(default, skip_serializing_if = "is_false")]
        truncated: bool,
    },
    /// Keep the supplied patch as written. Reconstructing file contents from hunks would
    /// misrepresent every region the patch leaves out (R-BGGMT).
    Patch {
        path: String,
        kind: PatchKind,
        patch: String,
        status: PatchStatus,
        /// Only a tool event may shorten a patch. Permission requests must show the whole action.
        #[serde(default, skip_serializing_if = "is_false")]
        truncated: bool,
    },
    /// Text output, such as a command's.
    Text { text: String },
}

/// How a tool call ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolOutcome {
    Completed,
    Failed,
    Cancelled,
}

/// One step of the agent's plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanEntry {
    pub content: String,
    pub status: PlanStatus,
}

/// Where one plan step stands; the viewer's `plan n/m` counts the completed ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    Pending,
    InProgress,
    Completed,
}

/// A question the agent asks before it goes on, usually whether a tool call may run.
///
/// The request carries the whole action it asks about: `title`, `locations` and `body` together are what the ask bar
/// shows, as the agent gave them, merged with what it had already reported about the call (R-2G0T3,
/// `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), except that a diff leaves out the byte-identical lines
/// around its change that a viewer does not draw ([`diff_as_drawn`], R-BGGMT). A viewer never fills them in from the
/// transcript, whose copy of a call may be cut to the transcript's bounds, trimmed away, or describe an earlier state of
/// the call: what the user approves is what this request says, and nothing the request names changes while it waits. A
/// request that gives its call a title other than the call's own can have the call's own title as its body's first part
/// (R-2G0T3), so the ask bar shows a command the request's summary title would hide; a viewer draws it as any body. A
/// request the supervisor holds from a checkpoint whose saved action is missing, or is no longer trusted because an
/// older build wrote it, has empty `locations` and `body`, and is answered only as a refusal (R-6A50T, R-2G0T3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRequest {
    /// Supervisor-assigned, unique among the session's requests while it waits; echoed back in the answer.
    pub request_id: String,
    /// A linked child is waiting for permission. The root can still take prompts while the child waits.
    /// Changing who asks invalidates any choice the viewer carried over a reconnect.
    #[serde(default, skip_serializing_if = "is_false")]
    pub child: bool,
    /// The tool call the request is about, when it is about one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call: Option<String>,
    /// What the agent wants to do, untruncated (a command, a path), for the ask bar.
    pub title: String,
    /// The files the action touches, whole, in the agent's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locations: Vec<ToolLocation>,
    /// What the action would change or run (a diff, a command), never cut to the transcript's event bound: a command
    /// whole, a diff with every line that differs in any byte, each as the agent wrote it, and only the identical lines
    /// around them a viewer needs (R-BGGMT).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body: Vec<ToolBody>,
    /// The choices, in the agent's order. An answer names one by its ID, never by position (R-N40W8).
    pub options: Vec<PermissionOption>,
    /// Unix milliseconds when the supervisor observed the request live. A snapshot may omit this to fit the
    /// exact actions and choices of every pending request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_at_ms: Option<u64>,
}

/// One answer a permission request offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionOption {
    pub id: String,
    pub label: String,
    pub kind: PermissionOptionKind,
}

/// What an answer means, for the viewer's single-key shortcuts (`y`, `a`, `n`) and colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionOptionKind {
    AllowOnce,
    AllowAlways,
    RejectOnce,
    RejectAlways,
}

/// How a permission request ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum PermissionOutcome {
    /// Someone chose this option.
    Selected { option_id: String },
    /// The request was withdrawn without an answer: its turn was cancelled, the agent exited, or it was lost in an
    /// output gap.
    Cancelled,
}

/// Why a turn ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    /// The agent finished its reply.
    EndTurn,
    /// The supervisor ended this turn to send a newer prompt. Its tools can still be running (R-S4ME6).
    Superseded,
    /// The model hit its output limit.
    MaxTokens,
    /// The agent hit its own limit on requests in one turn.
    MaxTurnRequests,
    /// The model refused to go on.
    Refusal,
    /// The user cancelled the turn.
    Cancelled,
    /// The agent's own hook kept the prompt from the model. A [`NoticeKind::Warning`] notice before this says so, with
    /// the hook's reason if it gave one.
    Blocked,
    /// The turn failed; a [`NoticeKind::Error`] notice says why.
    Error,
}

/// How the viewer should describe a context reading. Two samples with identical counts can differ here.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextSource {
    /// An ordinary usage report. Saved readings without a source have this meaning.
    #[default]
    Reported,
    /// The recomputed estimate from a manual compaction.
    CodexEstimate,
    /// The SDK estimate against Claude's effective window.
    ClaudeEstimate,
}

impl ContextSource {
    /// Keep the original two-field encoding for ordinary usage reports.
    fn is_reported(&self) -> bool {
        *self == Self::Reported
    }
}

/// The latest context reading for the current run, conversation and model, in tokens.
/// Both counts belong to the same observation. Usage can decrease between reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextUsage {
    pub used: u64,
    pub size: u64,
    #[serde(default, skip_serializing_if = "ContextSource::is_reported")]
    pub source: ContextSource,
}

impl ContextUsage {
    /// Check an ordinary report. An estimate needs its source set separately.
    /// A window can be empty or full. A zero capacity or a count beyond capacity gives no usable reading.
    pub fn new(used: u64, size: u64) -> Option<Self> {
        (size > 0 && used <= size).then_some(Self {
            used,
            size,
            source: ContextSource::Reported,
        })
    }

    /// Size metadata against both maximum counts and the longest source tag. Otherwise a change in
    /// source alone could displace a command from the next update (R-ZE9PQ).
    pub const fn largest() -> Self {
        Self {
            used: u64::MAX,
            size: u64::MAX,
            source: ContextSource::ClaudeEstimate,
        }
    }
}

/// The accepted request a viewer can still stop or see the result of after reattaching.
/// Only the viewer that submitted this ID can use it to settle its draft.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactOperation {
    pub request_id: String,
    pub status: CompactStatus,
}

/// Only `Running` keeps submissions paused. Success can come without a usable context reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactStatus {
    Running,
    Succeeded,
    Failed,
    /// The conversation may have changed. A retry could compact it a second time.
    Uncertain,
    Stopped,
}

/// How to label the pending model and effort together. An older supervisor may send the choices without a phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionPhase {
    /// The supervisor has accepted a pick for the next new turn.
    NextStart,
    /// The supervisor sent the pick and is waiting to learn what the agent applied.
    Checking,
}

/// A pick the agent might have applied. Only the viewer uses these IDs, never Restart or prompt delivery.
/// No effort means there is no effort to show, even if the previous model had one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnverifiedSelection {
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
}

/// Current choices, commands, prompt policy, manual compaction and optional context reading.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionMeta {
    /// Present only when the running adapter provides permission evidence.
    /// Launch settings alone never supply a live choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Box<permissions::PermissionOffer>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<ModeInfo>,
    /// The current mode's ID, when the agent has modes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub config_options: Vec<ConfigOption>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<CommandInfo>,
    /// The supervisor's policy for a prompt sent during a turn (R-S4ME6).
    #[serde(default, skip_serializing_if = "MidTurnBehavior::is_wait")]
    pub mid_turn_behavior: MidTurnBehavior,
    /// Positive evidence that the model for an immediate send takes audio. A queued prompt
    /// may reach a different model, so the supervisor checks again on delivery.
    #[serde(default, skip_serializing_if = "is_false")]
    pub audio_supported: bool,
    /// The running adapter offers manual compaction. An agent command with that name proves nothing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub compact_supported: bool,
    /// The current operation or its last outcome, independent of whether the adapter still offers Compact.
    /// Keep the outcome until the next accepted Compact, ordinary turn or reset (R-6A50T).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compact: Option<CompactOperation>,
    /// Display only. The supervisor can omit it to fit the message and must omit it during compaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<ContextUsage>,
    /// A newer unsent pick takes precedence over a switch still being checked.
    /// Either can block Compact but neither authorizes a send (R-MG4R6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection_phase: Option<SelectionPhase>,
    /// Separate from current and pending so a reconnect cannot mistake an attempt for an acknowledgement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unverified: Option<UnverifiedSelection>,
}

/// The viewer needs this distinction before sending. Only a steer targets an existing turn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MidTurnBehavior {
    /// Hold the prompt until the turn ends.
    #[default]
    Wait,
    /// Supersede the current turn and start another.
    Split,
    /// Join the observed turn without restarting its clock.
    Steer,
}

impl MidTurnBehavior {
    /// An absent policy never authorizes a mid-turn send.
    fn is_wait(&self) -> bool {
        *self == Self::Wait
    }
}

/// Omit false flags so the default metadata and whole diffs stay compact.
fn is_false(value: &bool) -> bool {
    !*value
}

/// One of the agent's modes (Antigravity's Guarded is its `auto` mode).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeInfo {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// One configuration choice the agent offers, such as its model or reasoning effort.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigOption {
    pub id: String,
    pub name: String,
    /// What the choice is, so the viewer can show the model and effort where a launch shows them.
    pub category: ConfigCategory,
    /// The current value's ID.
    pub current: String,
    /// A requested next-turn value, separate from the last confirmed choice even after a steer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<String>,
    pub choices: Vec<ConfigChoice>,
}

/// What a configuration option chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigCategory {
    Model,
    Effort,
    Other,
}

/// One value a configuration option accepts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigChoice {
    pub id: String,
    pub name: String,
}

/// A slash command the agent accepts in a prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandInfo {
    /// The command's name, without the slash.
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Where a [`DirectAgentOutput::Notice`] comes from, for how the viewer shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeKind {
    /// A dim informational line, such as an agent update this build does not handle.
    Info,
    /// Output from preparing a managed checkout before the agent started.
    CheckoutPrep,
    Warning,
    /// A warning that marks a break in observed activity. It survives
    /// replay even after the affected turn ends.
    OutputLost,
    Error,
    /// The supervisor refused an input that has no ID to name, such as a setting change, a permission answer or a stop.
    /// The text is the reason.
    ///
    /// Live only, and sent only to the viewer whose input it was: [`DirectAgentOutput::validate`] refuses it inside a
    /// snapshot's transcript. That is why it isn't a [`NoticeKind::Warning`], which the conversation keeps. A viewer
    /// has to know which of its notices will be gone after a reattach, because the text on both sides of such a notice
    /// is one text then.
    InputRefused,
}

impl DirectAgentOutput {
    /// Decode one data frame's payload, refusing anything a viewer must refuse: too large, not a JSON object,
    /// malformed, an unknown `t`, or a broken bound.
    pub fn decode(bytes: &[u8]) -> Result<DirectAgentOutput, DirectAgentError> {
        check_len(bytes.len(), DIRECT_AGENT_MAX_OUTPUT_MESSAGE)?;
        check_object(bytes)?;
        let message: DirectAgentOutput = serde_json::from_slice(bytes)?;
        message.validate()?;
        Ok(message)
    }

    /// Encode as one data frame's payload, refusing what a viewer would refuse.
    pub fn encode(&self) -> Result<Vec<u8>, DirectAgentError> {
        self.validate()?;
        let bytes = serde_json::to_vec(self)?;
        check_len(bytes.len(), DIRECT_AGENT_MAX_OUTPUT_MESSAGE)?;
        Ok(bytes)
    }

    /// Check every bound of this message. Free text (prompts, replies, diffs, notices) is bounded only by the message
    /// size; identifiers and labels have their own bounds, and identifiers refuse control characters.
    pub fn validate(&self) -> Result<(), DirectAgentError> {
        match self {
            DirectAgentOutput::Snapshot(snapshot) => {
                snapshot.meta.validate()?;
                snapshot.subagents.validate()?;
                validate_plan(&snapshot.plan)?;
                check_list("pending permissions", snapshot.pending_permissions.len())?;
                for request in &snapshot.pending_permissions {
                    request.validate()?;
                }
                question::validate_pending(&snapshot.pending_questions)?;
                check_list("queued prompts", snapshot.queued_prompts.len())?;
                for prompt in &snapshot.queued_prompts {
                    prompt.validate()?;
                }
                check_unread(&snapshot.unread_prompts)?;
                if snapshot.transcript.len() > DIRECT_AGENT_MAX_SNAPSHOT_EVENTS {
                    return Err(bound!(
                        "snapshot transcript of {} events, over {DIRECT_AGENT_MAX_SNAPSHOT_EVENTS}",
                        snapshot.transcript.len()
                    ));
                }
                for event in &snapshot.transcript {
                    match event {
                        DirectAgentOutput::Snapshot(_) => {
                            return Err(bound!("a snapshot's transcript holds another snapshot"));
                        }
                        DirectAgentOutput::Prompts { .. }
                        | DirectAgentOutput::PromptsSaved { .. } => {
                            return Err(bound!(
                                "a snapshot's transcript holds a prompt record or save"
                            ));
                        }
                        // A phase change is live-only state, not conversation: in a transcript it would replay a
                        // stale phase over the snapshot's own.
                        DirectAgentOutput::PhaseChanged { .. } => {
                            return Err(bound!("a snapshot's transcript holds a phase change"));
                        }
                        DirectAgentOutput::SubagentsUpdated(_) => {
                            return Err(bound!("a snapshot's transcript holds a subagent update"));
                        }
                        // The same for the queue: the snapshot's `queued_prompts` is the queue, and a replayed update
                        // would put back prompts that have since left it.
                        DirectAgentOutput::QueueUpdated { .. } => {
                            return Err(bound!("a snapshot's transcript holds a queue update"));
                        }
                        DirectAgentOutput::UnreadUpdated { .. } => {
                            return Err(bound!(
                                "a snapshot's transcript holds an unread prompt update"
                            ));
                        }
                        // The same for what the supervisor waits for: replayed, it would offer a stop for a change
                        // that was settled long ago.
                        DirectAgentOutput::PendingChanged { .. } => {
                            return Err(bound!("a snapshot's transcript holds a pending change"));
                        }
                        // A turn number can recur across runs. Only the snapshot's active turn can say whether
                        // the current turn lost continuity.
                        DirectAgentOutput::TurnUncertain { .. } => {
                            return Err(bound!(
                                "a snapshot's transcript holds a turn uncertainty update"
                            ));
                        }
                        // A refusal answers one viewer about a prompt that never entered the conversation.
                        DirectAgentOutput::PromptRefused { .. } => {
                            return Err(bound!("a snapshot's transcript holds a prompt refusal"));
                        }
                        // The same for a refused `/clear`.
                        DirectAgentOutput::ClearRefused { .. } => {
                            return Err(bound!("a snapshot's transcript holds a clear refusal"));
                        }
                        DirectAgentOutput::CompactRefused { .. } => {
                            return Err(bound!("a snapshot's transcript holds a compact refusal"));
                        }
                        // A replayed operation could pause submissions again after the operation finished.
                        DirectAgentOutput::SessionMetaUpdated(meta) if meta.compact.is_some() => {
                            return Err(bound!(
                                "a snapshot's transcript holds a compact operation"
                            ));
                        }
                        // The same for an input that had no ID to name.
                        DirectAgentOutput::Notice {
                            kind: NoticeKind::InputRefused,
                            ..
                        } => {
                            return Err(bound!("a snapshot's transcript holds an input refusal"));
                        }
                        // `pending_questions` is the only list of forms that can be answered. One replayed from
                        // history would put controls back on a form that is over.
                        DirectAgentOutput::QuestionRequested(_) => {
                            return Err(bound!("a snapshot's transcript holds a question request"));
                        }
                        // Like a prompt refusal, an answer to one viewer.
                        DirectAgentOutput::QuestionResponseRefused { .. } => {
                            return Err(bound!("a snapshot's transcript holds a question refusal"));
                        }
                        _ => event.validate()?,
                    }
                }
            }
            DirectAgentOutput::UserPrompt {
                synthetic: _,
                text,
                attachments,
                recordings,
                prompt_id,
            } => {
                validate_prompt(text, attachments, recordings)?;
                check_prompt_id(prompt_id.as_deref())?;
            }
            DirectAgentOutput::PromptRefused { prompt_id, .. } => {
                check_prompt_id(Some(prompt_id))?;
            }
            DirectAgentOutput::CompactRefused { request_id, .. } => check_compact_id(request_id)?,
            DirectAgentOutput::AssistantTextDelta {
                item_id, revision, ..
            }
            | DirectAgentOutput::ThoughtDelta {
                item_id, revision, ..
            } => {
                check_id("item id", item_id)?;
                if *revision == 0 {
                    return Err(bound!("zero item revision"));
                }
            }
            DirectAgentOutput::Notice { .. }
            | DirectAgentOutput::ClearRefused { .. }
            | DirectAgentOutput::TurnStarted { .. }
            | DirectAgentOutput::TurnUncertain { .. }
            | DirectAgentOutput::TurnFinished { .. }
            | DirectAgentOutput::OutputGap { .. }
            | DirectAgentOutput::Exited { .. }
            | DirectAgentOutput::PhaseChanged { .. }
            | DirectAgentOutput::PendingChanged { .. } => {}
            DirectAgentOutput::ToolCallStarted {
                id,
                title,
                locations,
                body,
                ..
            } => {
                check_id("tool call id", id)?;
                check_label("tool call title", title)?;
                validate_locations(locations)?;
                validate_body(body)?;
            }
            DirectAgentOutput::ToolCallUpdated {
                id,
                title,
                locations,
                body,
                diff_totals,
                omitted_parts,
            } => {
                check_id("tool call id", id)?;
                if let Some(title) = title {
                    check_label("tool call title", title)?;
                }
                if let Some(locations) = locations {
                    validate_locations(locations)?;
                }
                validate_replacement(body.as_deref(), *diff_totals, *omitted_parts)?;
            }
            DirectAgentOutput::ToolCallFinished {
                id,
                body,
                diff_totals,
                omitted_parts,
                ..
            } => {
                check_id("tool call id", id)?;
                validate_replacement(body.as_deref(), *diff_totals, *omitted_parts)?;
            }
            DirectAgentOutput::PlanUpdated { entries } => validate_plan(entries)?,
            DirectAgentOutput::PermissionRequested(request) => request.validate()?,
            DirectAgentOutput::PermissionResolved {
                request_id,
                outcome,
                ..
            } => {
                check_id("permission request id", request_id)?;
                match outcome {
                    PermissionOutcome::Selected { option_id } => {
                        check_id("permission option id", option_id)?
                    }
                    PermissionOutcome::Cancelled => {}
                }
            }
            DirectAgentOutput::QuestionRequested(request) => request.validate()?,
            DirectAgentOutput::QuestionResolved {
                request_id,
                outcome,
                tool_call,
                ..
            } => {
                check_id("question request id", request_id)?;
                if let Some(tool_call) = tool_call {
                    check_id("tool call id", tool_call)?;
                }
                outcome.validate()?;
            }
            DirectAgentOutput::QuestionResponseRefused {
                request_id,
                submission_id,
                text,
            } => question::validate_refusal(request_id, submission_id, text)?,
            DirectAgentOutput::SessionMetaUpdated(meta) => meta.validate()?,
            DirectAgentOutput::SubagentsUpdated(roster) => roster.validate()?,
            DirectAgentOutput::Prompts {
                ledger,
                record,
                undelivered,
                ..
            } => {
                check_id("prompt ledger", ledger)?;
                check_prompt_record(record, undelivered)?;
            }
            DirectAgentOutput::PromptsSaved { prompt_ids, .. } => {
                if prompt_ids.len() > DIRECT_AGENT_MAX_PROMPT_RECORD {
                    return Err(bound!("too many saved prompts"));
                }
                for id in prompt_ids {
                    check_id("saved prompt id", id)?;
                }
            }
            DirectAgentOutput::UnreadUpdated { prompts } => check_unread(prompts)?,
            DirectAgentOutput::QueueUpdated { prompts, retracted } => {
                check_prompt_id(retracted.as_deref())?;
                check_list("queued prompts", prompts.len())?;
                for prompt in prompts {
                    prompt.validate()?;
                }
            }
        }
        Ok(())
    }
}

/// Hold the unread list to its bound and to one line per prompt. Two entries for one ID could disagree about which line
/// belongs under its row.
fn check_unread(prompts: &[UnreadPrompt]) -> Result<(), DirectAgentError> {
    if prompts.len() > DIRECT_AGENT_MAX_UNREAD_PROMPTS {
        return Err(bound!(
            "{} unread prompts, over {DIRECT_AGENT_MAX_UNREAD_PROMPTS}",
            prompts.len()
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for prompt in prompts {
        check_prompt_id(Some(&prompt.prompt_id))?;
        if !seen.insert(prompt.prompt_id.as_str()) {
            return Err(bound!("an unread prompt is listed twice"));
        }
    }
    Ok(())
}

impl QueuedPrompt {
    /// Whether the agent accepted this prompt for its current step, so it can't be taken back.
    pub fn accepted(&self) -> bool {
        self.wait
            .is_some_and(|wait| wait.on == WaitsOn::CurrentStep)
    }

    /// Include restored slots at their original cost when checking whether a new draft fits.
    pub fn checkpoint_bytes(&self) -> usize {
        self.checkpoint_bytes
    }

    /// Check a held prompt the way its echo will be checked, the ID included.
    fn validate(&self) -> Result<(), DirectAgentError> {
        if !(1..=DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES).contains(&self.checkpoint_bytes) {
            return Err(bound!("invalid queued prompt size"));
        }
        validate_prompt(&self.text, &self.attachments, &self.recordings)?;
        check_prompt_id(Some(&self.prompt_id))
    }
}

impl PermissionRequest {
    /// Whether the answer target, exact action and ordered choices still match.
    /// Only the observation time may differ. See R-K1HWE and R-N40W8 for use on reconnect.
    pub fn same_ask_content(&self, other: &Self) -> bool {
        // Keep this exhaustive so adding a field forces a decision about its effect on consent.
        let Self {
            request_id,
            child,
            tool_call,
            title,
            locations,
            body,
            options,
            requested_at_ms: _,
        } = self;
        request_id == &other.request_id
            && child == &other.child
            && tool_call == &other.tool_call
            && title == &other.title
            && locations == &other.locations
            && body == &other.body
            && options == &other.options
    }

    /// Check the request's identifiers, labels, action and option list; a request with no option could never be
    /// answered. The title and the body's text are bounded by the message size alone, as a tool call's body is: the
    /// action is shown whole or not at all.
    fn validate(&self) -> Result<(), DirectAgentError> {
        check_id("permission request id", &self.request_id)?;
        if let Some(tool_call) = &self.tool_call {
            check_id("tool call id", tool_call)?;
        }
        validate_locations(&self.locations)?;
        validate_body(&self.body)?;
        if self.body.iter().any(|part| {
            matches!(
                part,
                ToolBody::Diff {
                    truncated: true,
                    ..
                } | ToolBody::Patch {
                    truncated: true,
                    ..
                }
            )
        }) {
            return Err(bound!("a permission request contains a shortened diff"));
        }
        if self.body.iter().any(|part| {
            matches!(
                part,
                ToolBody::Patch {
                    status: PatchStatus::Applied | PatchStatus::Failed,
                    ..
                }
            )
        }) {
            return Err(bound!("a permission request contains a settled patch"));
        }
        if self.options.is_empty() {
            return Err(bound!("a permission request offers no option"));
        }
        check_list("permission options", self.options.len())?;
        for option in &self.options {
            check_id("permission option id", &option.id)?;
            check_label("permission option label", &option.label)?;
        }
        Ok(())
    }
}

impl SessionMeta {
    /// A completed operation stays visible for reattachment but no longer holds up submissions.
    pub fn compacting(&self) -> bool {
        self.compact
            .as_ref()
            .is_some_and(|op| op.status == CompactStatus::Running)
    }

    /// Snapshots and live replacements must both be safe to use, including the denominator of the context gauge.
    fn validate(&self) -> Result<(), DirectAgentError> {
        if let Some(operation) = &self.compact {
            check_compact_id(&operation.request_id)?;
        }
        if self.compacting() && self.context.is_some() {
            return Err(bound!("context reading during manual compaction"));
        }
        if let Some(context) = self.context
            && ContextUsage::new(context.used, context.size).is_none()
        {
            return Err(bound!("invalid context window usage"));
        }
        if let Some(offer) = &self.permissions {
            offer.validate()?;
        }
        check_list("modes", self.modes.len())?;
        for mode in &self.modes {
            check_id("mode id", &mode.id)?;
            check_label("mode name", &mode.name)?;
            if let Some(description) = &mode.description {
                check_label("mode description", description)?;
            }
        }
        if let Some(current) = &self.current_mode {
            check_id("current mode id", current)?;
        }
        if let Some(attempt) = &self.unverified {
            check_id("unverified model id", &attempt.model)?;
            if let Some(effort) = &attempt.effort {
                check_id("unverified effort id", effort)?;
            }
        }
        check_list("configuration options", self.config_options.len())?;
        for option in &self.config_options {
            check_id("configuration option id", &option.id)?;
            check_label("configuration option name", &option.name)?;
            check_id("configuration value id", &option.current)?;
            if let Some(pending) = &option.pending {
                check_id("pending configuration value id", pending)?;
            }
            check_list("configuration choices", option.choices.len())?;
            for choice in &option.choices {
                check_id("configuration value id", &choice.id)?;
                check_label("configuration value name", &choice.name)?;
            }
        }
        check_list("commands", self.commands.len())?;
        for command in &self.commands {
            check_id("command name", &command.name)?;
            if let Some(description) = &command.description {
                check_label("command description", description)?;
            }
        }
        Ok(())
    }
}

/// Check a plan's length and each step's label.
fn validate_plan(entries: &[PlanEntry]) -> Result<(), DirectAgentError> {
    check_list("plan entries", entries.len())?;
    for entry in entries {
        check_label("plan entry", &entry.content)?;
    }
    Ok(())
}

/// Check a tool call's locations: bounded paths without NUL.
fn validate_locations(locations: &[ToolLocation]) -> Result<(), DirectAgentError> {
    check_list("tool locations", locations.len())?;
    for location in locations {
        check_path("tool location", &location.path)?;
    }
    Ok(())
}

/// An update or finish without a body leaves the old body and its counts intact. An empty replacement
/// can have counts of its own, for example when every part was left out (R-77XBE).
fn validate_replacement(
    body: Option<&[ToolBody]>,
    diff_totals: Option<ToolDiffTotals>,
    omitted_parts: u32,
) -> Result<(), DirectAgentError> {
    match body {
        Some(parts) => validate_body(parts),
        None if diff_totals.is_some() || omitted_parts != 0 => {
            Err(bound!("tool call counts without a body"))
        }
        None => Ok(()),
    }
}

/// Check a tool call's body parts; their text is bounded only by the message.
fn validate_body(body: &[ToolBody]) -> Result<(), DirectAgentError> {
    check_list("tool body parts", body.len())?;
    for part in body {
        match part {
            ToolBody::Diff { path, .. } => check_path("diff path", path)?,
            ToolBody::Patch { path, kind, .. } => {
                check_path("patch", path)?;
                if let PatchKind::Update {
                    move_path: Some(destination),
                } = kind
                {
                    check_path("patch destination", destination)?;
                }
            }
            ToolBody::Text { .. } => {}
        }
    }
    Ok(())
}

// ---- Viewer to supervisor ------------------------------------------------------------------------------------------

/// Explicit Queue always waits for a new turn, even on a session that normally steers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptIntent {
    #[default]
    Default,
    Queue,
}

impl PromptIntent {
    /// The ordinary send adds no bytes to a checkpoint queue entry.
    pub fn is_default(&self) -> bool {
        *self == Self::Default
    }
}

/// One viewer-to-supervisor message on a direct-agent stream: what the user did in the direct surface.
///
/// The helm reads only `t` (R-QFDQ8). The supervisor validates each message against the session's current state
/// (an unknown request or option ID is refused there, not here).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum DirectAgentInput {
    /// Send a prompt. `attachments` are host paths the attachment pipeline already uploaded, never file contents.
    SendPrompt {
        /// A viewer can resubmit an agent's message from history.
        /// This changes attribution only, never permissions.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        synthetic: bool,
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachments: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        recordings: Vec<PromptRecording>,
        /// The sender's name for this prompt, unique across apps and sends: the desktop app makes a random UUID for
        /// each. The supervisor returns it unchanged in every answer about the prompt and never gives it to the
        /// agent. It refuses an ID still in the prompt record (R-QEZRK).
        prompt_id: String,
        #[serde(default, skip_serializing_if = "PromptIntent::is_default")]
        intent: PromptIntent,
        /// Only a steer names the turn the viewer saw. If it ended, refuse this prompt
        /// instead of silently starting or steering a different turn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        steer_turn: Option<u64>,
    },
    /// One of several prompts that belong together, such as those typed while a `/clear` ran (R-BWGME). The supervisor
    /// keeps it until the same viewer's next [`Self::SendPrompt`], then gives the agent all of them at once. Sent one
    /// by one, the first would start a turn and leave the others waiting for its end. Each keeps its own ID and its own
    /// answer. One whose viewer detaches before the last prompt arrives was never accepted.
    HoldPrompt { prompt: HeldPrompt },
    /// Stop the one thing the viewer was shown. Nothing happens, and nothing is said, when it is already over: what
    /// runs instead was not what the user asked to stop (R-HCKBW).
    Stop { target: StopTarget },
    /// Answer a permission request with one of its options, by the IDs the viewer rendered.
    RespondPermission {
        request_id: String,
        option_id: String,
    },
    /// Set a configuration option, such as the model, to one of its advertised values.
    SetConfigOption { option_id: String, value: String },
    /// Switch the agent's mode.
    SetMode { mode_id: String },
    /// A fieldless request to open a fresh conversation (R-119V8). It is refused, changing nothing, while anything runs
    /// or waits ([`DirectAgentOutput::ClearRefused`]). See R-BWGME for the driver's rules and R-QHC43 for the editor's
    /// handling of `/clear`.
    NewConversation,
    /// Compact only the run and conversation the user saw. A fresh viewer UUID correlates this attempt
    /// with its refusal or its accepted operation. The request carries no prompt or agent command text.
    Compact {
        request_id: String,
        run: FailedRun,
        conversation: u64,
    },
    /// Submit a waiting form by its IDs, or decline or cancel it if [`QuestionRequest::submit_only`] is false.
    ///
    /// The supervisor takes at most one response per form. It answers this one with a
    /// [`DirectAgentOutput::QuestionResolved`] or, to this viewer alone, a
    /// [`DirectAgentOutput::QuestionResponseRefused`].
    RespondQuestion {
        request_id: String,
        /// The sender's name for this attempt, unique across apps and sends, so a refusal can say which attempt it is
        /// about. The agent never sees it.
        submission_id: String,
        action: QuestionAction,
        /// The answers, for a submission only; a field left out was skipped. The order carries no meaning.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        content: Vec<QuestionAnswer>,
    },
}

/// The prompt of a [`DirectAgentInput::HoldPrompt`]. Every field means what it does in [`DirectAgentInput::SendPrompt`],
/// which the prompt becomes once the last one of its group arrives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldPrompt {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub synthetic: bool,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recordings: Vec<PromptRecording>,
    pub prompt_id: String,
    #[serde(default, skip_serializing_if = "PromptIntent::is_default")]
    pub intent: PromptIntent,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steer_turn: Option<u64>,
}

impl From<HeldPrompt> for DirectAgentInput {
    fn from(prompt: HeldPrompt) -> Self {
        let HeldPrompt {
            synthetic,
            text,
            attachments,
            recordings,
            prompt_id,
            intent,
            steer_turn,
        } = prompt;
        DirectAgentInput::SendPrompt {
            synthetic,
            text,
            attachments,
            recordings,
            prompt_id,
            intent,
            steer_turn,
        }
    }
}

/// What a [`DirectAgentInput::Stop`] is aimed at: what the frame on the user's screen showed.
///
/// Each names one thing, so a stop that arrives late cannot end whatever took its place, a queued prompt's turn say. A
/// stop that meant "whatever is in the way" would also refuse a permission request nobody has seen yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum StopTarget {
    /// The turn with this number, as [`DirectAgentOutput::TurnStarted`] and [`ActiveTurn`] give it.
    Turn { turn: u64 },
    /// The turn this prompt started or joined, even before the viewer sees its echo.
    Prompt {
        /// The ID the prompt was sent with.
        prompt_id: String,
        /// For a waiting prompt, take it back or stop the named turn. A named turn also applies
        /// to a steer still awaiting an answer on that turn, even if the steer is refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        if_waiting: Option<IfWaiting>,
    },
    /// Take back a prompt the viewer saw waiting. If it has since gone to the agent, leave its turn alone.
    /// A successful take-back names the prompt in [`DirectAgentOutput::QueueUpdated`].
    Queued { prompt_id: String },
    /// One permission request that waits with no turn open, which is answered as cancelled. A request of an open turn
    /// goes with the turn instead.
    Request { request_id: String },
    /// The unanswered change shown under this ID ([`PendingChange::id`]).
    Pending { id: u64 },
    /// Stop this manual compaction only, even if a later one is already running.
    Compact { request_id: String },
}

/// The viewer hasn't seen whether its prompt started or joined a turn. A single stop lets the supervisor decide against
/// the queue and turn together, so release can't race a second request (R-HCKBW).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IfWaiting {
    /// Remove only the waiting prompt (R-DBDAA).
    TakeBack,
    /// Stop only the named turn (R-DBDAA).
    Turn(u64),
}

impl StopTarget {
    fn validate(&self) -> Result<(), DirectAgentError> {
        match self {
            StopTarget::Prompt { prompt_id, .. } | StopTarget::Queued { prompt_id } => {
                check_prompt_id(Some(prompt_id))
            }
            StopTarget::Request { request_id } => check_id("permission request id", request_id),
            StopTarget::Compact { request_id } => check_compact_id(request_id),
            StopTarget::Turn { .. } | StopTarget::Pending { .. } => Ok(()),
        }
    }
}

impl DirectAgentInput {
    /// Decode one data frame's payload, refusing anything the supervisor must refuse.
    pub fn decode(bytes: &[u8]) -> Result<DirectAgentInput, DirectAgentError> {
        check_len(bytes.len(), DIRECT_AGENT_MAX_INPUT_MESSAGE)?;
        check_object(bytes)?;
        let message: DirectAgentInput = serde_json::from_slice(bytes)?;
        message.validate()?;
        check_len(bytes.len(), message.max_encoded())?;
        Ok(message)
    }

    /// Encode as one data frame's payload, refusing what the supervisor would refuse. The composer calls this
    /// before it sends a prompt, so an over-long one is refused in the composer rather than by the helm.
    pub fn encode(&self) -> Result<Vec<u8>, DirectAgentError> {
        self.validate()?;
        let bytes = serde_json::to_vec(self)?;
        check_len(bytes.len(), self.max_encoded())?;
        Ok(bytes)
    }

    /// The most bytes this kind of message may take encoded. The two that carry the user's text stop short of the
    /// frame ceiling, so the app can refuse one itself instead of losing its attachment over it.
    fn max_encoded(&self) -> usize {
        match self {
            DirectAgentInput::SendPrompt { .. } => DIRECT_AGENT_MAX_PROMPT_MESSAGE,
            DirectAgentInput::RespondQuestion { .. } => DIRECT_AGENT_MAX_QUESTION_RESPONSE,
            // The wrapper adds a few bytes to a prompt that may already be at the bound for one sent alone.
            DirectAgentInput::HoldPrompt { .. }
            | DirectAgentInput::Stop { .. }
            | DirectAgentInput::RespondPermission { .. }
            | DirectAgentInput::SetConfigOption { .. }
            | DirectAgentInput::SetMode { .. }
            | DirectAgentInput::Compact { .. }
            | DirectAgentInput::NewConversation => DIRECT_AGENT_MAX_INPUT_MESSAGE,
        }
    }

    /// Check every bound of this message other than its encoded size.
    pub fn validate(&self) -> Result<(), DirectAgentError> {
        match self {
            DirectAgentInput::SendPrompt {
                synthetic: _,
                text,
                attachments,
                recordings,
                prompt_id,
                intent,
                steer_turn,
            }
            | DirectAgentInput::HoldPrompt {
                prompt:
                    HeldPrompt {
                        synthetic: _,
                        text,
                        attachments,
                        recordings,
                        prompt_id,
                        intent,
                        steer_turn,
                    },
            } => {
                if *intent == PromptIntent::Queue && steer_turn.is_some() {
                    return Err(bound!("a queued prompt cannot target an open turn"));
                }
                validate_prompt(text, attachments, recordings)?;
                check_prompt_id(Some(prompt_id))
            }
            DirectAgentInput::Stop { target } => target.validate(),
            DirectAgentInput::NewConversation => Ok(()),
            DirectAgentInput::Compact {
                request_id, run, ..
            } => {
                if *run == FailedRun::Unknown {
                    return Err(bound!("manual compaction requires a known run"));
                }
                check_compact_id(request_id)
            }
            DirectAgentInput::RespondPermission {
                request_id,
                option_id,
            } => {
                check_id("permission request id", request_id)?;
                check_id("permission option id", option_id)
            }
            DirectAgentInput::SetConfigOption { option_id, value } => {
                check_id("configuration option id", option_id)?;
                check_id("configuration value id", value)
            }
            DirectAgentInput::SetMode { mode_id } => check_id("mode id", mode_id),
            DirectAgentInput::RespondQuestion {
                request_id,
                submission_id,
                action,
                content,
            } => question::validate_response(request_id, submission_id, *action, content),
        }
    }
}

/// Every copy of a prompt has the same path and recording constraints (R-MQ6EB, R-Q6JN1).
/// The helm chooses the files. We check the path shape and how the recordings refer to the prompt,
/// without looking up any file on the host.
fn validate_prompt(
    text: &str,
    attachments: &[String],
    recordings: &[PromptRecording],
) -> Result<(), DirectAgentError> {
    if attachments.len() > DIRECT_AGENT_MAX_ATTACHMENTS {
        return Err(bound!(
            "{} attachments, over {DIRECT_AGENT_MAX_ATTACHMENTS}",
            attachments.len()
        ));
    }
    for path in attachments {
        check_path("attachment", path)?;
        if !path.starts_with('/') {
            return Err(bound!("an attachment is not an absolute host path"));
        }
        if path.chars().any(char::is_control) {
            return Err(bound!("an attachment path holds a control character"));
        }
    }
    validate_recordings(text, attachments, recordings)
}

/// Check the recording list independently so a checkpoint reader can discard a bad list and keep the
/// transcript prompt. The caller still has to validate the paths and the rest of the message.
pub fn validate_recordings(
    text: &str,
    attachments: &[String],
    recordings: &[PromptRecording],
) -> Result<(), DirectAgentError> {
    // At most 32 entries. Comparing each pair lets the sender list recordings in any order.
    if recordings.len() > DIRECT_AGENT_MAX_ATTACHMENTS || recordings.len() > attachments.len() {
        return Err(bound!("too many prompt recordings"));
    }
    for (i, recording) in recordings.iter().enumerate() {
        if recording.attachment >= attachments.len() {
            return Err(bound!("recording names a missing attachment"));
        }
        if recording.duration_ms > DIRECT_AGENT_MAX_RECORDING_MS {
            return Err(bound!("recording exceeds ten minutes"));
        }
        if let Some(range) = &recording.instruction
            && (range.is_empty() || text.get(range.clone()).is_none())
        {
            return Err(bound!("invalid recording instruction range"));
        }
        for earlier in &recordings[..i] {
            if earlier.attachment == recording.attachment {
                return Err(bound!("duplicate recording attachment"));
            }
            if let (Some(a), Some(b)) = (&earlier.instruction, &recording.instruction)
                && a.start < b.end
                && b.start < a.end
            {
                return Err(bound!("overlapping recording instructions"));
            }
        }
    }
    Ok(())
}

// ---- Shared checks -------------------------------------------------------------------------------------------------

/// Refuse an encoded payload larger than `max`, before parsing it.
fn check_len(len: usize, max: usize) -> Result<(), DirectAgentError> {
    if len > max {
        return Err(DirectAgentError::TooLarge { len, max });
    }
    Ok(())
}

/// Refuse a message that is not a JSON object, before parsing it: serde reads an internally tagged enum from an
/// array too, which no peer sends (the grid's `check_object` explains the same trap).
fn check_object(bytes: &[u8]) -> Result<(), DirectAgentError> {
    match bytes
        .iter()
        .find(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
    {
        Some(b'{') => Ok(()),
        _ => Err(bound!("the message is not a JSON object")),
    }
}

/// Check an opaque identifier: non-empty, bounded, and free of control characters, since a viewer echoes it back
/// and may show it.
fn check_id(name: &str, id: &str) -> Result<(), DirectAgentError> {
    if id.is_empty() {
        return Err(bound!("an empty {name}"));
    }
    if id.len() > DIRECT_AGENT_MAX_ID_BYTES {
        return Err(bound!(
            "{name} of {} bytes, over {DIRECT_AGENT_MAX_ID_BYTES}",
            id.len()
        ));
    }
    if id.chars().any(char::is_control) {
        return Err(bound!("{name} holds a control character"));
    }
    Ok(())
}

/// A Compact ID must also fit the state returned on attach. Apply the same tighter bound to every echo.
fn check_compact_id(id: &str) -> Result<(), DirectAgentError> {
    check_id("compact request id", id)?;
    if id.len() > 64 {
        return Err(bound!("compact request id of {} bytes, over 64", id.len()));
    }
    Ok(())
}

/// Check the ID a prompt was sent with, wherever one appears. None is fine: some prompts have no sender's ID
/// ([`DirectAgentOutput::UserPrompt`]).
fn check_prompt_id(id: Option<&str>) -> Result<(), DirectAgentError> {
    id.map_or(Ok(()), |id| check_id("prompt id", id))
}

/// Check a short label's length. Its characters are the renderer's to escape.
fn check_label(name: &str, label: &str) -> Result<(), DirectAgentError> {
    if label.len() > DIRECT_AGENT_MAX_LABEL_BYTES {
        return Err(bound!(
            "{name} of {} bytes, over {DIRECT_AGENT_MAX_LABEL_BYTES}",
            label.len()
        ));
    }
    Ok(())
}

/// Check a path's length and that it holds no NUL, which no host path can.
fn check_path(name: &str, path: &str) -> Result<(), DirectAgentError> {
    if path.is_empty() || path.len() > DIRECT_AGENT_MAX_PATH_BYTES {
        return Err(bound!(
            "{name} path of {} bytes, outside 1 to {DIRECT_AGENT_MAX_PATH_BYTES}",
            path.len()
        ));
    }
    if path.contains('\0') {
        return Err(bound!("{name} path holds NUL"));
    }
    Ok(())
}

/// Check a list's length against [`DIRECT_AGENT_MAX_LIST`].
fn check_list(name: &str, len: usize) -> Result<(), DirectAgentError> {
    if len > DIRECT_AGENT_MAX_LIST {
        return Err(bound!("{len} {name}, over {DIRECT_AGENT_MAX_LIST}"));
    }
    Ok(())
}

// ---- How a viewer draws a diff ---------------------------------------------------------------------------------------
//
// R-BGGMT: a viewer draws a [`ToolBody::Diff`] as its changed region alone: the lines between the longest common
// leading and trailing lines of the old and new text ([`diff_common_lines`]). The supervisor relies on that to send a
// diff without the identical lines around the change ([`diff_as_drawn`]), so a whole-file diff of a large file fills
// neither a call's event nor the pending requests' budget with lines nobody is shown. It drops only lines identical to
// the byte, so every changed line reaches the request, and it keeps what a viewer needs to draw the same region whether
// it compares lines as written (the desktop, so a tab against spaces or a line ending shows as a change) or as laid out
// ([`layout_lines`], which shows neither). No viewer in this tree compares as laid out, but R-BGGMT lets one do so. A
// viewer that starts drawing context or line numbers must change [`diff_as_drawn`] with it, under a protocol bump
// (R-BHMV9).

/// How many columns a tab in agent text stands for when a viewer lays it out: the terminal's tab stop.
pub const DIRECT_AGENT_TAB_WIDTH: usize = 8;

/// The lines of agent text as a viewer lays them out: split at line breaks (a `\r\n` counts as one), with tabs
/// expanded to [`DIRECT_AGENT_TAB_WIDTH`] stops, so a renderer's escaping only ever meets characters that are not
/// layout. A lone `\r` and every other control character stay, to be escaped. An empty text is one empty line; a
/// trailing line break adds no empty line, as a terminal would not.
pub fn layout_lines(text: &str) -> Vec<String> {
    exact_lines(text)
        .into_iter()
        .map(|line| {
            let shown = line
                .strip_suffix("\r\n")
                .or_else(|| line.strip_suffix('\n'))
                .unwrap_or(line);
            expand_tabs(shown)
        })
        .collect()
}

/// `line` with each tab replaced by the spaces to the next [`DIRECT_AGENT_TAB_WIDTH`] stop, counted in characters.
fn expand_tabs(line: &str) -> String {
    if !line.contains('\t') {
        return line.to_owned();
    }
    let mut out = String::with_capacity(line.len() + DIRECT_AGENT_TAB_WIDTH);
    let mut column = 0;
    for ch in line.chars() {
        if ch == '\t' {
            let to = DIRECT_AGENT_TAB_WIDTH - column % DIRECT_AGENT_TAB_WIDTH;
            out.extend(std::iter::repeat_n(' ', to));
            column += to;
        } else {
            out.push(ch);
            column += 1;
        }
    }
    out
}

/// How many lines a diff's old and new text share at the start, then at the end of what is left: the lines between
/// are its changed region, drawn as removed and added. A cheap stand-in for a real diff, which is enough for a stat
/// and a capped drawer. The shared lines never overlap: the trailing count is taken only within what follows the
/// leading one.
pub fn diff_common_lines<T: PartialEq>(old: &[T], new: &[T]) -> (usize, usize) {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (prefix, suffix)
}

/// Count a single file's patch before the supervisor shortens it, or on the desktop when
/// the whole patch arrived. For an update only signs inside hunks are changes. In particular, file headers
/// don't count, but an added line of text starting with two plus signs does.
pub fn patch_line_counts(kind: &PatchKind, patch: &str) -> ToolDiffTotals {
    let mut counts = ToolDiffTotals::default();
    match kind {
        PatchKind::Add => counts.added = patch.lines().count() as u64,
        PatchKind::Delete => counts.removed = patch.lines().count() as u64,
        PatchKind::Update { .. } => {
            for line in patch.lines().skip_while(|line| !line.starts_with("@@")) {
                match line.as_bytes().first() {
                    Some(b'+') => counts.added += 1,
                    Some(b'-') => counts.removed += 1,
                    _ => {}
                }
            }
        }
    }
    counts
}

/// Count the changed lines the desktop draws (R-BGGMT), including changes to line endings.
/// An empty file has no lines here, even though [`layout_lines`] gives it one blank row.
/// The counts survive [`diff_as_drawn`], which drops only identical lines outside the change.
pub fn diff_line_counts(old: Option<&str>, new: &str) -> ToolDiffTotals {
    let old: Vec<_> = old.unwrap_or_default().split_inclusive('\n').collect();
    let new: Vec<_> = new.split_inclusive('\n').collect();
    let (prefix, suffix) = diff_common_lines(&old, &new);
    ToolDiffTotals {
        added: (new.len() - prefix - suffix) as u64,
        removed: (old.len() - prefix - suffix) as u64,
    }
}

/// A diff without the lines around its change that are identical to the byte (R-BGGMT): the old and new text cut down
/// to the lines between their longest exactly equal leading and trailing lines, line breaks included, each kept as
/// written, so every line that differs in any byte stays. A viewer drawing the result draws exactly what it would draw
/// from the whole text.
///
/// A viewer comparing lines exactly as written (the desktop) draws the same from any cut of identical lines around the
/// change. One comparing them as laid out ([`layout_lines`]) can count more lines as shared than exact equality does,
/// and the keeping below is for it.
/// Where its shared leading lines would reach into the identical trailing lines of the shorter text, those trailing
/// lines are kept, unless both texts have as many lines (then that viewer draws nothing either way): cut, they could
/// let its comparison of the cut text pair different lines and draw the change elsewhere. Where one side would be cut
/// to nothing (a pure insertion or deletion), one identical line beside the change is kept, since laid out an empty
/// text is one empty line and could not stand for no lines; either comparison takes that line out again. A new file
/// (`old_text` absent) and a diff with no identical lines around its change come back unchanged.
pub fn diff_as_drawn(old_text: Option<&str>, new_text: &str) -> (Option<String>, String) {
    let Some(old_text) = old_text else {
        return (None, new_text.to_owned());
    };
    let unchanged = || (Some(old_text.to_owned()), new_text.to_owned());
    let (old, new) = (exact_lines(old_text), exact_lines(new_text));
    let (exact_prefix, exact_suffix) = diff_common_lines(&old, &new);
    // Cutting trailing lines the viewer's shared leading lines reach into would let its comparison of the cut text
    // pair an inserted line with the one it repeats, drawing the insertion elsewhere: keep those, unless the texts are
    // as long, in which case every line past its shared leading ones is shared and nothing is drawn either way.
    let (drawn_prefix, _) = diff_common_lines(&layout_lines(old_text), &layout_lines(new_text));
    let room = old.len().min(new.len()) - drawn_prefix;
    let mut back = if old.len() == new.len() {
        exact_suffix
    } else {
        exact_suffix.min(room)
    };
    let mut from = exact_prefix;
    if from + back == old.len() || from + back == new.len() {
        if from > 0 {
            from -= 1;
        } else if back > 0 {
            back -= 1;
        } else {
            return unchanged();
        }
    }
    if from == 0 && back == 0 {
        return unchanged();
    }
    (
        Some(old[from..old.len() - back].concat()),
        new[from..new.len() - back].concat(),
    )
}

/// `text` split into its lines exactly as written, each with its line break: one entry per line [`layout_lines`]
/// gives, so the two index alike, and joining any run of them gives back that part of `text` byte for byte. An empty
/// text is one empty line, as there.
fn exact_lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return vec![""];
    }
    text.split_inclusive('\n').collect()
}

#[cfg(test)]
mod tests;
