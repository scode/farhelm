//! The frozen checkpoint reserves the entire set of accepted prompt IDs
//! because Stop can name any message that joined a turn. Until the driver
//! accepts input, only an empty record can belong to this host.

use farhelm_proto::direct_agent::StopReason;
use serde::{Deserialize, Serialize};

use super::super::prompts::{PromptQueue, QueuedPrompt};

/// The queue can outlive a turn, and the turn number can outlive a
/// conversation. Neither counter nor queue resets when the UI detaches.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    last_turn: u64,
    turn: Option<Turn>,
    pub(super) queue: PromptQueue,
    submission: Option<Submission>,
    /// A local upload refusal can retire an RPC outside step admission.
    /// The runtime can send again only at a fresh, admitted step.
    pub(super) retry_ms: Option<u64>,
}

/// The corresponding peer ID lives in CodexDriver::active_turn. While
/// a start is unanswered that ID is a candidate only. No steer or stop
/// can reach it until we know it's the turn that took the prompt.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    number: u64,
    started_at_ms: u64,
    prompts: Vec<String>,
    stopping: bool,
    unsteerable: bool,
    /// Completion can beat a steer reply. Keep the row inside the turn
    /// even in that order, and retain the actual completion observation.
    finish: Option<(StopReason, Option<u64>)>,
}

/// A written steer has no row yet. Keep the text and files for an
/// asynchronous refusal, an uncertain exit, or the eventual echo.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Submission {
    prompt: QueuedPrompt,
    client_id: String,
    /// A stop by prompt ID may arrive before the steer reply. It
    /// applies only if the steer actually joined the turn.
    stop_on_accept: bool,
}

impl Input {
    /// Refuse a checkpoint that would need input replay we cannot perform.
    pub(super) fn empty(&self) -> bool {
        self.last_turn == 0
            && self.turn.is_none()
            && self.queue == PromptQueue::default()
            && self.submission.is_none()
            && self.retry_ms.is_none()
    }
}
