//! Layer 1's seam to a protocol driver: the launch plan a driver starts
//! from, what one step of a driver produces, and the thin
//! [`DirectAgentDriver`] trait the runtime drives.
//!
//! The runtime owns everything that is the same for every directly
//! integrated agent (the agent host, output framing into lines, the
//! transcript, checkpoints, the write-ahead record of input, viewers and
//! status); a driver owns one protocol's conversation state and turns lines
//! of the agent's stdout and the viewer's input into [`Effects`]. A driver
//! does no I/O and reads no clock: the runtime passes the time in, which is
//! what lets the driver tests run scripted transcripts deterministically.

use farhelm_proto::direct_agent::{
    ActiveTurn, DirectAgentInput, DirectAgentOutput, PendingChange, PermissionRequest, PlanEntry,
    QuestionRequest, QueuedPrompt, SessionMeta, WaitsOn,
};
use serde::{Deserialize, Serialize};

/// The first reply may wait on the login shell and checkout preparation
/// before the agent even starts. Later requests reach a running process.
pub(super) const INITIALIZE_MS: u64 = 30 * 60 * 1000;

/// Everything a direct agent's run starts from, decided by its launch:
/// what the driver opens, applies and sends before the user types anything.
///
/// Stored in every checkpoint, the host's initial one included, so a
/// supervisor that adopts the host learns what it runs from the host alone.
/// Part of every checkpoint format, so frozen like them. A field is
/// never changed or removed (`CONTRACT.md`, R-AE47K).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LaunchPlan {
    /// Absolute working directory for the agent's conversation.
    pub(crate) cwd: String,
    /// A conversation to continue (a named start's `--conversation`, or
    /// Restart's resume), or none for a new one.
    pub(crate) conversation: Option<String>,
    /// This run's model, applied through the agent's own configuration
    /// once its session is open; `None` keeps the agent's default.
    pub(crate) model: Option<String>,
    /// This run's reasoning effort, likewise.
    pub(crate) effort: Option<String>,
    /// Format 4. On plain Restart with saved choices, both fields above
    /// hold exact choice IDs. Even an absent choice replaces the launch's
    /// selector, leaving that setting up to the agent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) exact_config_overrides: bool,
    /// Which permission policy the driver must establish before taking input.
    pub(crate) guarded: bool,
    /// Format 11. An omitted reviewer leaves the protocol's Guarded
    /// default in force. An explicit choice must survive adoption.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) guarded_reviewer: Option<farhelm_proto::GuardedReviewer>,
    /// A prompt sent as the session's first turn, once the settings above
    /// are applied.
    pub(crate) initial_prompt: Option<String>,
    /// Format 15. A replacement supervisor can be the first one to
    /// dispatch an agent's initial message after Claude finishes setup.
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) synthetic_prompt: bool,
    /// The instructions pointer and the launch's extra instructions, or
    /// none when instructions are off. Each driver applies this through
    /// its own protocol. Never store the agent's own instructions here.
    pub(crate) system_prompt_append: Option<String>,
    /// This run is a Restart continuing the session's own conversation
    /// (`conversation`), a named Restart with included, rather than a first
    /// launch. Neither goes on in another conversation than the one it
    /// names (`CONTRACT.md`, R-A6JEC); this only picks the wording of the
    /// error when the agent cannot continue it, which for a Restart says
    /// that Restart never switches to another conversation (R-75ND8,
    /// R-3XDE5).
    ///
    /// Added to format 1 after its other fields, so it is written only when
    /// set: a first launch's plan encodes as it always did, and a plan
    /// stored without it reads as a first launch.
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) restart: bool,
}

/// Whether `value` is `false`, for leaving a default flag out of a frozen
/// encoding ([`LaunchPlan::restart`], and flags of a driver's own state
/// added to a format after it was first written).
pub(crate) fn is_false(value: &bool) -> bool {
    !*value
}

/// The most characters of a prompt's text [`held_prompt_label`] quotes.
const HELD_PROMPT_EXCERPT_CHARS: usize = 60;

/// How a warning names a held prompt it says was not delivered: the start
/// of its text, quoted and escaped (a newline shows as `\n`, a quote as
/// `\"`), cut at [`HELD_PROMPT_EXCERPT_CHARS`] characters with `…`, and
/// how many attachments it had. Escaped so that a prompt's own text can
/// never pass for the rest of the notice; bounded (about ten bytes per
/// character at worst) so a notice per prompt stays short whatever the
/// prompts held.
///
/// Use the same label at a live exit and when Restart reads a stopped run.
pub(crate) fn held_prompt_label(text: &str, attachments: usize) -> String {
    let mut excerpt: String = text
        .chars()
        .take(HELD_PROMPT_EXCERPT_CHARS)
        .flat_map(char::escape_debug)
        .collect();
    if text.chars().nth(HELD_PROMPT_EXCERPT_CHARS).is_some() {
        excerpt.push('…');
    }
    match attachments {
        0 => format!("\"{excerpt}\""),
        1 => format!("\"{excerpt}\", 1 attachment"),
        count => format!("\"{excerpt}\", {count} attachments"),
    }
}

/// What a message written to the agent's stdin is, for what the user is
/// told if it is lost and for whether its loss matters at all.
///
/// Recorded in every write-ahead intent of a checkpoint, so frozen like the
/// checkpoint formats: a variant is never renamed or removed, and a new one
/// is a new format, since an older supervisor refuses a kind it does not
/// know ([`OutboundKind::NewConversation`] and
/// [`OutboundKind::ClearSetup`] are format 2's,
/// [`OutboundKind::QuestionResponse`] format 8's and
/// [`OutboundKind::Compact`] format 17's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum OutboundKind {
    /// The protocol's own bookkeeping: the handshake, opening the session,
    /// settings, answers to requests this client does not serve.
    Protocol,
    /// A prompt the user (or an initial prompt, or another agent) sent.
    Prompt,
    /// The user's answer to a permission request.
    PermissionAnswer,
    /// A turn interrupted by the user or because the agent changed
    /// permissions mid-turn.
    Cancel,
    /// The mid-run `session/new` requested by `/clear` (R-BWGME). Unlike
    /// [`OutboundKind::Protocol`], it is the user's request and its loss
    /// calls for a warning (R-650Q4).
    /// Written from checkpoint format 2 on.
    NewConversation,
    /// A setting for a clear's candidate (Guarded's mode, a carried model
    /// or effort). A supervisor that wrote an older checkpoint may already
    /// have switched to that conversation (R-AE47K). This separate kind
    /// lets the driver distinguish the loss of a step the clear waits on
    /// from the loss of unrelated protocol messages, such as answers to
    /// unsupported requests. Written from checkpoint format 2 on.
    ClearSetup,
    /// What the user did with a form the agent asked them to fill in: its
    /// answers, or that they declined or cancelled it. A form the driver
    /// refuses or withdraws by itself is answered with
    /// [`OutboundKind::Protocol`], since nothing of the user's is lost with
    /// that. Written from checkpoint format 8 on.
    QuestionResponse,
    /// A manual compaction needs its own delivery evidence even though
    /// it keeps the current conversation and has no prompt record.
    Compact,
}

impl OutboundKind {
    /// How a lost message of this kind is named in a notice.
    pub(crate) fn noun(self) -> &'static str {
        match self {
            OutboundKind::Protocol => "a protocol message",
            OutboundKind::Prompt => "a prompt",
            OutboundKind::PermissionAnswer => "a permission answer",
            OutboundKind::Cancel => "a cancel",
            OutboundKind::NewConversation => "a request to clear the conversation",
            OutboundKind::ClearSetup => "a setting for the new conversation",
            OutboundKind::QuestionResponse => "an answer to a question",
            OutboundKind::Compact => "a request to compact the conversation",
        }
    }

    /// Whether the user (or another agent) asked for this message, so its
    /// loss is theirs to hear about: a message lost to an ended agent or a
    /// replaced runtime is a warning only then (R-650Q4). Protocol
    /// bookkeeping is not, a clear's setup included: the clear itself is
    /// the user's.
    pub(crate) fn is_users(self) -> bool {
        match self {
            OutboundKind::Prompt
            | OutboundKind::PermissionAnswer
            | OutboundKind::Cancel
            | OutboundKind::NewConversation
            | OutboundKind::Compact
            | OutboundKind::QuestionResponse => true,
            OutboundKind::Protocol | OutboundKind::ClearSetup => false,
        }
    }
}

/// One whole message for the agent's stdin, newline included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Outbound {
    pub(crate) bytes: Vec<u8>,
    pub(crate) kind: OutboundKind,
    /// Pairs the write-ahead intent with the driver's evidence. Kept
    /// outside the bytes because this ID never goes to the agent.
    pub(crate) prompt_id: Option<String>,
    /// The other prompts this message carries, in the order they were
    /// sent. Prompts that waited together go out together (R-ACCKR), so
    /// one write can deliver or lose several of them at once.
    pub(crate) joined: Vec<String>,
    /// The protocol's own identifier for the same message. Recovery
    /// can match a history item without giving the agent our prompt ID.
    pub(crate) client_user_message_id: Option<String>,
}

impl Outbound {
    /// Name every prompt the message just written carries. The first one
    /// keeps the slot that a message with a single prompt always used.
    pub(crate) fn carries<'a>(&mut self, mut prompts: impl Iterator<Item = &'a str>) {
        self.prompt_id = prompts.next().map(Into::into);
        self.joined = prompts.map(Into::into).collect();
    }
}

/// Manual compaction has no visible turn. Tell the activity sampler
/// which lines advance the command, independently of changes to the
/// viewer's metadata. Only a result counts during replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompactActivity {
    Progress,
    Finished,
}

/// Why a driver refuses a [`DirectAgentInput::HoldPrompt`]: the attachment
/// turns a group into ordinary prompts before the runtime sees it.
pub(super) const UNGROUPED: &str = "This message's group is incomplete.";

/// The observation time supplied to one driver step and what it produced, in order.
#[derive(Debug, Default)]
pub(crate) struct Effects {
    /// Evidence from this line only. The sampler consumes it even
    /// when there are no messages or events for the runtime to apply.
    pub(crate) compact_activity: Option<CompactActivity>,
    /// An output line can predate a write that the host already owns.
    /// Only the runtime knows whether it can still withdraw the command.
    /// This is input to the driver, like the previous text and event time.
    pub(crate) compact_withdrawable: bool,
    /// Unix milliseconds for a live observation. The agent host's output
    /// records carry no timestamps (R-BEYC2), and a driver replaying conversation history must
    /// clear this even when the runtime read the line live. The separate
    /// wall clock still dates prompts actually dispatched by this step.
    pub(crate) event_time: Option<u64>,
    /// An append-only protocol without message IDs continues the last
    /// reply or thought only while it is still the transcript's tail.
    /// A checkpoint and a live step therefore use the same boundary.
    pub(crate) previous_text: Option<super::transcript::TextTail>,
    /// Messages to write to the agent's stdin, in this order, after the
    /// runtime has recorded them write-ahead.
    pub(crate) outbound: Vec<Outbound>,
    /// A failure made it unsafe to finish sending earlier messages. Drop
    /// those still in the runtime's hands except cancels. The host can
    /// still deliver a message already handed over. This step may itself
    /// send an interrupt, which goes through ordinary write-ahead delivery.
    /// Only after reconciliation, when the runtime knows what it can
    /// still withdraw.
    pub(crate) withdraw_unsent: bool,
    /// Events for the transcript and every viewer.
    pub(crate) events: Vec<DirectAgentOutput>,
    /// Index of the first append to a new text stream. A Codex or Claude notification
    /// carries at most one delta. The runtime needs its boundary for replay,
    /// even when the live viewer has nothing to replace.
    pub(crate) first_append: Option<usize>,
    /// A session/load began replaying history: the runtime sets the
    /// carried transcript aside so the replay does not duplicate it.
    pub(crate) rehydrate: Option<Rehydrate>,
    /// The driver switched conversations (R-BWGME). The runtime drops
    /// the transcript and its omission marker before this step's events.
    /// Those events start the new transcript, and every viewer attaches
    /// again for a snapshot (R-ZE9PQ). A driver preparing a candidate
    /// keeps the old root until the candidate passes all checks.
    /// If the new root needs confirmation, report it through
    /// [`DirectAgentDriver::unconfirmed_conversation`] in this same
    /// step. The previous capture must be gone before either a
    /// prompt for the new root or an unsubscribe for the old one
    /// can leave the runtime.
    pub(crate) fresh_transcript: bool,
    /// The step took a prompt out of the queue at the user's request: a
    /// viewer took it back (R-HCKBW). The step's queue update says so live, but the removal
    /// sends the agent nothing and can be lost before the host accepts a
    /// checkpoint holding it, in which case a core rebuilt from the stored
    /// checkpoint still holds the prompt and may send it (R-650Q4). So
    /// the runtime shows viewers nothing of this step or any later one
    /// until a checkpoint holding it is accepted, and warns if the core is
    /// replaced first. Prompts dropped because the run cannot send them are
    /// not this: nothing the user asked for is undone if that is lost.
    /// It reaches viewers as the step's live queue update on their existing
    /// attachment (`CONTRACT.md`, R-ZE9PQ).
    pub(crate) queue_removed: bool,
    /// Prompt dispositions are independent of display events. Several
    /// older prompts can be proved read by a single reply.
    pub(crate) read_prompts: Vec<String>,
    /// The agent rejected a submission, or its target turn ended
    /// before it could go out. Only the originating attachment can
    /// return it to the editor. Otherwise the runtime needs its text
    /// and files for the undelivered list.
    pub(crate) refused_prompts: Vec<QueuedPrompt>,
    pub(crate) taken_back: Option<String>,
    /// Once dropped, a waiting prompt has no transcript row. Give the
    /// runtime its whole contents along with the reason for the warning.
    pub(crate) dropped_prompts: Vec<(QueuedPrompt, String)>,
    /// The agent accepted these and its turn then ended without a sign
    /// that it read them. Neither list above fits, since both claim the
    /// prompt never arrived. The runtime lists them as uncertain before
    /// the turn's end, on a continuing run too.
    pub(crate) abandoned_prompts: Vec<QueuedPrompt>,
    /// The agent broke the protocol so that nothing more can safely be said
    /// to it, and why, for the run's error. The runtime treats its output
    /// as closed from here on: it writes nothing more, reads nothing more,
    /// and the session is lost although the agent still runs (R-FW5K0). The
    /// driver sends nothing in such a step.
    pub(crate) protocol_broken: Option<String>,
}

/// Why a prompt the agent was given still needs a line under its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnreadWait {
    /// The agent says when it reads a prompt and hasn't yet. The wait
    /// counts from the start of the prompt's turn, if that is known.
    SinceTurn(Option<u64>),
    /// The agent never says, so only later output can settle it. The
    /// wait counts from when the host took the prompt.
    Unreported,
}

/// Why a driver's session is over, for the notices about what it leaves
/// unfinished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SessionEnd {
    /// The agent is gone, or as good as: it exited, or closed one of its
    /// protocol streams.
    AgentEnded,
    /// The agent broke the protocol ([`Effects::protocol_broken`]) and is
    /// still at work, perhaps on a command the user approved. Saying it
    /// ended would tell them that work has stopped.
    ProtocolBroken,
}

impl SessionEnd {
    /// The reason as a clause, to go before or after what was left undone.
    pub(crate) fn words(self) -> &'static str {
        match self {
            SessionEnd::AgentEnded => "the agent ended",
            SessionEnd::ProtocolBroken => "the agent's session was lost",
        }
    }
}

/// The two ends of replaying a conversation's history into the transcript
/// (`session/load`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rehydrate {
    /// History replay starts; set the carried transcript aside.
    Begin,
    /// The replay finished: drop what was set aside.
    Done,
    /// As Done, but a Restart had no conversation to show. Tell the
    /// viewer if the agent returned none either, before releasing input.
    History(&'static str),
    /// Restore the transcript and close any calls the driver forgot at
    /// Begin. The agent may still resume without the replay.
    Failed,
}

/// The most one driver step can add to the runtime's write-ahead record of
/// unwritten messages: how many messages, and how many bytes they take
/// together, newlines included ([`DirectAgentDriver::step_bound`]).
///
/// The runtime admits a step (a line of the agent's stdout, an output gap,
/// the last line when stdout closes, the protocol's start and settlement
/// of saved requests, a request timeout, a viewer's input) only while
/// this much room is left below the checkpoint's bounds
/// on unwritten messages (`super::checkpoint::MAX_INTENTS`,
/// `super::checkpoint::MAX_INTENT_BYTES`), and otherwise defers it until
/// the agent has read enough of its input (`CONTRACT.md`, R-PS4ZX). So the
/// bound must hold for every step the driver can take, whatever its state:
/// one step that wrote more than it declared could record a checkpoint the
/// next runtime cannot read (R-HADPJ).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StepBound {
    pub(crate) messages: usize,
    pub(crate) bytes: usize,
}

impl Effects {
    /// A broken host clock returns zero. Leave that observation undated.
    pub(crate) fn observed(now_ms: u64) -> Self {
        Self {
            event_time: (now_ms != 0).then_some(now_ms),
            ..Self::default()
        }
    }

    /// Whether the step produced nothing for the runtime to apply.
    pub(crate) fn is_empty(&self) -> bool {
        let Effects {
            compact_activity: _,
            compact_withdrawable: _,
            event_time: _,
            previous_text: _,
            outbound,
            withdraw_unsent,
            events,
            first_append: _,
            rehydrate,
            fresh_transcript,
            queue_removed,
            read_prompts,
            refused_prompts,
            taken_back,
            dropped_prompts,
            abandoned_prompts,
            protocol_broken,
        } = self;
        outbound.is_empty()
            && !withdraw_unsent
            && events.is_empty()
            && rehydrate.is_none()
            && !fresh_transcript
            && !queue_removed
            && read_prompts.is_empty()
            && refused_prompts.is_empty()
            && taken_back.is_none()
            && dropped_prompts.is_empty()
            && abandoned_prompts.is_empty()
            && protocol_broken.is_none()
    }

    pub(crate) fn event(&mut self, event: DirectAgentOutput) {
        self.events.push(event);
    }

    pub(crate) fn send(&mut self, kind: OutboundKind, message: &serde_json::Value) {
        let mut bytes = serde_json::to_vec(message).expect("a JSON value always encodes");
        bytes.push(b'\n');
        self.outbound.push(Outbound {
            bytes,
            kind,
            prompt_id: None,
            joined: Vec::new(),
            client_user_message_id: None,
        });
    }

    pub(crate) fn notice(&mut self, kind: farhelm_proto::direct_agent::NoticeKind, text: String) {
        self.events.push(DirectAgentOutput::Notice { kind, text });
    }
}

/// Where the agent's protocol session stands, for status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DriverPhase {
    /// Nothing sent yet: the runtime calls [`DirectAgentDriver::begin`].
    NotStarted,
    /// Handshake, opening the session and applying the launch's settings.
    Starting,
    /// The session is open. A pending `/clear` stays here so setup
    /// doesn't look like a second launch. Until the switch the runtime
    /// refuses viewer prompts and the driver holds other agents' prompts
    /// for whichever conversation remains (R-BWGME).
    Ready,
    /// The run failed for good. The handshake or the session could
    /// not be opened, a named start or a Restart could not continue its
    /// conversation, or a Guarded launch could not establish or keep its
    /// permissions. The driver sends no new prompt or setting and denies
    /// any further requests. The detail says why.
    Failed(String),
}

/// What the agent has open, without building a [`DriverView`]. The runtime
/// compares it around each line, and around lost output, to tell whether the
/// agent did something ([`super::runtime`]'s `apply_output`, R-R1Z4Y).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OpenWork {
    /// The open turn's number, which no two turns of a run share.
    pub(crate) turn: Option<u64>,
    /// How many permission requests and forms wait for the user. A
    /// hidden request waiting for the supervisor to cancel it doesn't count.
    pub(crate) waiting: usize,
}

/// A driver's state as status and a viewer's catch-up need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DriverView {
    pub(crate) phase: DriverPhase,
    pub(crate) turn: Option<ActiveTurn>,
    pub(crate) pending_permissions: Vec<PermissionRequest>,
    /// Every form waiting for an answer, whole, oldest first.
    pub(crate) pending_questions: Vec<QuestionRequest>,
    pub(crate) meta: SessionMeta,
    pub(crate) plan: Vec<PlanEntry>,
    /// The roster replaces itself independently of the root transcript.
    pub(crate) subagents: farhelm_proto::direct_agent::Subagents,
    /// The agent was switched to a mode that runs without asking
    /// (R-X3YRS/R-P951M): latched for the rest of the run, a lost
    /// connection and a refused Restart's reopened runtime included. Only
    /// a supervisor restart may clear it, never set it
    /// ([`DirectAgentDriver::after_supervisor_restart`], R-3CZP5).
    pub(crate) yolo_latched: bool,
    /// The conversation the session can capture for Restart (R-K32D7).
    /// `None` until one is open and confirmed, and always
    /// for an agent that advertises no way to continue a conversation: a
    /// capture would offer a Restart that Farhelm already knows cannot
    /// resume (R-3XDE5).
    pub(crate) conversation: Option<String>,
    /// The agent answered its handshake advertising no way to continue a
    /// conversation, so Farhelm knows a Restart of this run's launch can
    /// never resume one: the session is not offered Restart while this
    /// run lasts (R-3XDE5), and keeps a capture an earlier run made for a
    /// Restart with a launch that can continue it. `false` whenever that
    /// is not known, a resume or load that merely failed included, since
    /// that may pass and Restart stays offered for it.
    pub(crate) continues_no_conversation: bool,
}

/// The thin seam between the general runtime and one protocol's driver.
///
/// Every method is synchronous and pure in the sense above (no I/O, no
/// clock). `now_ms` is Unix milliseconds, for the turn timestamps viewers
/// show.
pub(crate) trait DirectAgentDriver: Send {
    /// Freeze the Restart decision before the host receives its initial
    /// checkpoint. Only a driver that can request replay needs this.
    fn prepare_restart(&mut self, _has_conversation: bool, _interrupted_load: Option<String>) {}

    /// A preferred replay can outlive its pending request in the journal,
    /// for example when the agent exits without answering.
    fn interrupted_load(&self) -> Option<&str> {
        None
    }

    /// An explanation shown once for the whole run must survive if a
    /// rejected replay is discarded but that run continues.
    fn keep_replay_notice(&self, _text: &str) -> bool {
        false
    }

    /// A partial reply can contain private fields the driver would never
    /// retain. These protocols rebuild the line from the host journal.
    fn replay_partial_stdout(&self) -> bool {
        false
    }

    /// The pair plain Restart should keep. None means leave the saved
    /// choices alone, including while a fresh conversation is opening.
    fn settled_config_overrides(&self) -> Option<crate::store::DirectConfigOverrides>;

    /// Recover the last settled pair during a clear's setup or after failure.
    /// The runtime uses it when adopting or acknowledging a checkpoint
    /// while a clear still hides the ordinary Ready sample.
    fn prior_choices(&self) -> Option<crate::store::DirectConfigOverrides>;

    /// The output position that established the saved pair, even while
    /// setup hides it. Restore checks it against the checkpoint offset.
    /// Zero means no choice has been accepted on this host.
    fn config_accepted_at(&self) -> u64;

    /// Start the protocol. `out.event_time` dates this live step so
    /// the first request can have a deadline too.
    fn begin(&mut self, plan: &LaunchPlan, out: &mut Effects);

    /// Earliest wake in Unix milliseconds, so adoption keeps the
    /// original wait. An ACP clear has no timeout. An unreadable
    /// candidate is due immediately so dropping it can release a
    /// prompt after replay, with room for a whole step (R-AE47K).
    fn next_deadline_ms(&self) -> Option<u64> {
        None
    }

    /// Settle due requests after journal replay. Like a line of output,
    /// this gets room for one step. Retire or advance the deadline even
    /// if nothing is sent, or the runtime will wake again immediately.
    fn on_deadline(&mut self, _now_ms: u64, _out: &mut Effects) {}

    /// One line of stdout without its newline. `end_offset` is the host's
    /// output position after the line, including the newline if present.
    ///
    /// A line can be a message too damaged to read. If the driver may have
    /// been waiting for it, or the agent waits for its answer, the line is
    /// lost output and is handled as [`Self::on_gap`] handles it, with
    /// `unsent` counted from where the line began, as for
    /// [`Self::on_dropped`]. The driver warns viewers itself, since only it
    /// can tell that the line was damaged.
    ///
    /// `unsent` is `None` for the unfinished last line that stdout closed
    /// on. What waits is then settled by the agent's exit or the error for a
    /// closed stdout, so a damaged one is never lost output.
    fn on_line(
        &mut self,
        line: &[u8],
        unsent: Option<&[OutboundKind]>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
        end_offset: u64,
    );
    /// A driver without live permission controls can still report what the
    /// root accepted or used. It owns the run's warning history in this case.
    fn permission_evidence(
        &self,
        _plan: &LaunchPlan,
    ) -> Option<farhelm_proto::direct_agent::permissions::PermissionSummary> {
        None
    }

    /// Only an adapter with a live, verified mapping can offer a grant.
    /// The runtime supplies the viewer binding. Driver checkpoints must
    /// never contain one, even for an uninterrupted conversation.
    fn permission_offer(
        &self,
        _plan: &LaunchPlan,
    ) -> Option<Box<farhelm_proto::direct_agent::permissions::PermissionOffer>> {
        None
    }

    /// Admit a choice after both the attachment and the live offer have
    /// been checked. The adapter must check its native target again and
    /// include the request in its next checkpoint before any dispatch.
    fn change_permission(
        &mut self,
        _change: &farhelm_proto::direct_agent::permissions::PermissionChange,
        _plan: &LaunchPlan,
        _out: &mut Effects,
    ) -> Result<(), String> {
        Err("This agent doesn't offer permission changes.".into())
    }

    /// Expire a staged choice when its viewer leaves. A dispatched
    /// change belongs to the process and must still be reconciled.
    /// Return true if the expiry needs a checkpoint.
    fn expire_permission(&mut self) -> bool {
        false
    }

    /// What the user did in the direct surface (or a prompt delivered for
    /// another agent). An `Err` is a refusal the viewer is told about, with
    /// nothing sent or changed. A fresh conversation (`/clear`) opens and
    /// sets up from the same launch `plan`. Accept Compact by emitting
    /// its Running metadata and one [`OutboundKind::Compact`] together.
    /// The runtime withholds the update until that write is saved.
    /// Retiring the operation before handoff withdraws that write.
    fn on_input(
        &mut self,
        input: DirectAgentInput,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String>;
    /// While `on`, a prompt only joins the queue, whatever the agent could
    /// take. The runtime holds it on for the length of one step, so that the
    /// first prompt of a group can't start a turn without the ones behind
    /// it, and then calls [`Self::release_prompts`]. Never saved.
    fn gather_prompts(&mut self, on: bool);
    /// Send the agent what waits for it, as far as it takes prompts now.
    fn release_prompts(&mut self, now_ms: u64, out: &mut Effects);
    /// Output was lost (an `OutputGap`): whatever the driver was waiting
    /// for may have gone with it, unless the request it waits for has not
    /// reached the agent yet. Anything the agent said unasked may have gone
    /// too, whatever was still unsent. A driver may also run this for a
    /// stdout line that was dropped ([`Self::on_dropped`]) or too damaged to
    /// read ([`Self::on_line`]) and that it cannot rule out. `unsent`
    /// lists the kinds of the messages that wait to be handed to this
    /// connection, oldest first, together with any an earlier connection
    /// handed over that the host's `Info` at the latest reconnect proved
    /// unwritten through all of the lost output: the agent never saw those
    /// before the lost output was produced, so no answer to them can have
    /// been in it.
    ///
    /// ACP drops a pending candidate even if its request is in `unsent`
    /// (R-BWGME). Only a clear saved after the switch by an earlier
    /// supervisor has no old conversation to keep. Then `plan` decides
    /// whether the gap fails the run (Guarded, R-AE47K).
    fn on_gap(
        &mut self,
        unsent: &[OutboundKind],
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    );
    /// The runtime dropped a stdout line for running past its bound, and
    /// has warned viewers that it ignored a message; `head` is the line's
    /// first bytes (`runtime::DROPPED_HEAD`), cut wherever the bound fell.
    /// Whether that line was lost output the driver waits on is the
    /// protocol's to judge from the head: one it could have waited on (an
    /// answer, a request it must answer, or a head it cannot read) is
    /// handled as [`Self::on_gap`] handles lost output, with `unsent`
    /// counted from where the line began (as near as the runtime can place
    /// it, never earlier); one that cannot be (a message nothing waits on,
    /// which a large update is) leaves everything the driver waits on
    /// waiting, and at most costs the driver what it knew of the agent's work
    /// that the message may have changed. Without that distinction an agent's
    /// large update, replayed by every `session/load`, would fail every
    /// Restart of its conversation.
    fn on_dropped(
        &mut self,
        head: &[u8],
        unsent: &[OutboundKind],
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    );
    /// The agent's process ended, or its protocol stream did: nothing it
    /// was asked will be answered.
    fn on_end(&mut self, why: SessionEnd, now_ms: u64, out: &mut Effects);
    /// A message of `kind` was never delivered. Settle whatever waited
    /// for its answer. Usually the host discarded it because the agent
    /// stopped reading stdin (R-650Q4), so no later message can get
    /// through either. For a compact this also covers local refusal
    /// before handoff, which leaves stdin usable. As on a gap, ACP
    /// needs the launch's Guarded choice for a clear an earlier
    /// supervisor saved after switching (R-AE47K).
    ///
    /// Sends nothing: the runtime settles deliveries whenever the host
    /// reports them, deferred agent output or not, so this step is not
    /// admitted against [`Self::step_bound`] (`CONTRACT.md`, R-PS4ZX).
    fn on_undelivered(&mut self, kind: OutboundKind, plan: &LaunchPlan, out: &mut Effects);

    /// A fresh run has a random tag supplied at construction. Older
    /// checkpoints need the host's identity instead.
    fn prompt_ledger(&self) -> String;

    /// Restart keeps the ledger, but each new launch prompt has a fresh ID.
    fn set_initial_id(&mut self, id: String);

    /// The host confirmed the whole message was written. Output up to
    /// `ignore_through` may predate the write (e.g. on adoption). While
    /// output is deferred the boundary stays unknown until replay starts.
    fn on_prompt_written(&mut self, id: &str, ignore_through: Option<u64>);

    /// Keep the compact's position beside the evidence the driver needs
    /// after its write leaves the journal. A position by itself proves
    /// no delivery. An unaccepted write can lose its position before
    /// replay or when a preceding write is withdrawn.
    fn compact_assigned(&mut self, _start: Option<u64>) {}

    /// Stop won the race with handoff. A driver that accepts Compact
    /// must settle it as stopped and publish the new metadata without
    /// sending an interrupt. The runtime withdraws the original write.
    /// After handoff only the ordinary Stop path can judge the outcome.
    fn on_compact_cancelled_before_handoff(&mut self, _out: &mut Effects) {}

    /// Date any writes acknowledged while output was deferred. The host
    /// sampled `end` after those writes, before we resumed reading.
    fn on_replay_start(&mut self, end: u64);

    /// Stop looking for a reply once delivery proved impossible.
    fn forget_prompt(&mut self, id: &str);

    /// Which open turn a stop naming this prompt would address. The
    /// prompt's echo may already have fallen out of the transcript.
    fn prompt_turn(&self, id: &str) -> Option<u64>;

    /// The original prompt behind an outbound request, including files
    /// the runtime must recheck before handoff. Drivers that require
    /// session uploads must supply this even for a text-only submission.
    fn pending_prompt(&self, _id: &str) -> Option<QueuedPrompt> {
        None
    }

    /// Nothing reached the agent, but stdin is still usable. Retire the
    /// request and any provisional turn that waited for it. As with
    /// [`Self::on_undelivered`], this can happen with output deferred and
    /// must send nothing. A driver that can release more prompts as a
    /// result must do so on a later admitted step.
    fn on_prompt_lost(&mut self, id: &str, _now_ms: u64, _out: &mut Effects) {
        self.forget_prompt(id);
    }

    /// Supply the runtime's identities to a restored driver. An older
    /// checkpoint had no IDs on the launch or on some queued prompts.
    /// Refuse conflicting IDs before the driver can send or retract
    /// somebody else's waiting prompt.
    fn restore_prompts(&mut self, restored: &mut super::checkpoint::Restored)
    -> Result<(), String>;

    /// The most any one step of this driver adds to the write-ahead record:
    /// [`Self::begin`] together with [`Self::settle_restored`],
    /// [`Self::on_line`], [`Self::on_input`], [`Self::on_gap`],
    /// [`Self::on_dropped`], or [`Self::on_deadline`], whatever state
    /// the driver is in ([`StepBound`]).
    /// A protocol's own figure, since only the driver knows how many
    /// messages one step of its protocol can send (held prompts let go at
    /// once, requests answered, the launch's opening).
    fn step_bound(&self) -> StepBound;
    /// The driver was just rebuilt from a checkpoint
    /// ([`super::restore_driver`]): settle what the saved state can no
    /// longer do, with notices, before anything else reaches it. Restores
    /// happen on every adoption, a reconnect within one supervisor
    /// included, so a step here must be one a second restore of the state
    /// it leaves repeats as nothing. Events only: nothing is sent from a
    /// restore, which no admission check covers.
    ///
    /// `format` is the checkpoint's. A driver that no longer trusts what
    /// older builds saved needs it, since the state doesn't say which build
    /// wrote it.
    ///
    /// `unrecorded_loss` says that the run may have lost output that the
    /// saved state does not account for, since its format could not
    /// (`Restored::unrecorded_loss`).
    ///
    /// `ended` says that the agent had already exited or closed its output
    /// when the state was saved. After an exit the older build has already
    /// run [`Self::on_end`] and nothing runs it again, so this is the last
    /// chance to drop what that build left behind.
    fn on_restored(&mut self, format: u16, unrecorded_loss: bool, ended: bool, out: &mut Effects);
    /// Whether replay still has a chance to withdraw a hidden request or
    /// confirm an older switch. Until settlement only stops confined to
    /// the queue are safe (R-PS4ZX).
    fn has_unsettled_restored(&self) -> bool;
    /// Settle requests and switches that survived replay and release prompts
    /// they alone held. Unlike [`Self::on_restored`], this can send messages,
    /// so it needs room for a step and must wait for the journal tail. The
    /// agent may already have withdrawn the request or ended there.
    fn settle_restored(&mut self, now_ms: u64, out: &mut Effects);
    /// Where the protocol session stands: [`DriverView::phase`] without
    /// building the rest of the view, for the runtime's per-line checks.
    fn phase(&self) -> DriverPhase;
    /// A driver can fail a previously usable session while its process
    /// is still running. Viewers must keep startup output hidden and
    /// mustn't tell the user the agent never took prompts. This answer
    /// has to survive adoption, including adoption after the failure.
    fn lost_session(&self) -> bool {
        false
    }
    /// The open turn and how many questions wait: the parts of
    /// [`DriverView`] that say what the agent has open, likewise without
    /// building the rest, for the runtime's per-line checks.
    fn open_work(&self) -> OpenWork;
    /// What the driver waits for with no turn open: a setting change of the
    /// user's or a clear (`CONTRACT.md`, R-ZE9PQ). Not in [`DriverView`],
    /// since it depends on the run's launch `plan` too (whether a clear can
    /// still be given up), and the runtime compares it after every step.
    fn pending_change(&self, plan: &LaunchPlan) -> Option<PendingChange>;
    /// Prompts still waiting for the agent, oldest first, each with its id
    /// (R-6A50T).
    ///
    /// A prompt joins on a viewer's or another agent's send, and leaves on
    /// delivery (`UserPrompt` and `TurnStarted`), on a failure that
    /// prevents delivery, or when a viewer takes it back. Every one of those changes emits a `QueueUpdated` holding
    /// this whole list, in the same step.
    ///
    /// A steer the agent accepted but hasn't added to its conversation
    /// leads the list ([`WaitsOn::CurrentStep`]). It can't be taken back,
    /// so [`Self::queued`] is false for it. The runtime adds every entry's
    /// time, and what it waits for from [`Self::prompt_wait`] where the
    /// driver didn't say.
    fn queued_prompts(&self) -> Vec<QueuedPrompt>;
    /// What a listed prompt waits for, or None when neither of
    /// [`WaitsOn`]'s words would be true. The runtime asks after every
    /// step, since a turn can begin or end without changing the list.
    fn prompt_wait(&self, prompt_id: &str) -> Option<WaitsOn>;
    /// What to say under a sent prompt the record still calls unread. A
    /// driver answers only whether and since when. The record alone
    /// holds the evidence of a read (R-ACCKR).
    fn unread_wait(&self, _prompt_id: &str) -> Option<UnreadWait> {
        None
    }
    /// Whether a stop of this prompt has to follow its waiting branch.
    /// The runtime checks under the same lock as delivery so it can
    /// accept a take-back even when a cancel could overflow the journal.
    fn queued(&self, prompt_id: &str) -> bool;
    /// A transcript boundary can overtake the host receipt for the
    /// one prompt or Clear already handed off. A driver that validates
    /// the original session at adoption can keep it with that position.
    fn retain_reset_write(&mut self, _position: Option<u64>) {}

    /// Can the agent have opened the current transcript independently of
    /// our clear? Only drivers that accept such resets need to remember it.
    fn unexpected_reset(&self) -> bool {
        false
    }

    /// A root the agent has opened but may not yet have persisted. Keep
    /// it out of `DriverView::conversation` until the agent acknowledges
    /// the first user turn. The runtime withdraws the previous Restart
    /// target before showing the new root, including on adoption.
    fn unconfirmed_conversation(&self) -> Option<&str> {
        None
    }

    fn view(&self) -> DriverView;
    /// This driver was just restored, by the runtime of a supervisor that
    /// started since the checkpoint was written, from a checkpoint an
    /// earlier supervisor stored: its first adoption of the host, or a
    /// reconnect before the host stored a checkpoint this runtime took.
    /// Run-scoped evidence a supervisor restart clears until a new definite
    /// sample (R-P951M's observed YOLO) is settled here against the sample
    /// the checkpoint records; it may only be cleared, never set. Not
    /// called for any other restore: a reconnect after that checkpoint, or
    /// a refused Restart's reopened runtime, continues the same run.
    /// Returns whether anything changed, so the next checkpoint records it.
    fn after_supervisor_restart(&mut self) -> bool;
    /// The driver's state for a checkpoint: a JSON value of its own frozen
    /// format, which [`super::restore_driver`] reads back.
    fn save(&self) -> serde_json::Value;
}
