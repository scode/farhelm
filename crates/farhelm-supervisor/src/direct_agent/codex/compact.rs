//! A manual compact is a standalone Codex turn without a prompt. The
//! [RPC](https://developers.openai.com/codex/app-server/#trigger-thread-compaction)
//! doesn't return its turn ID. Require an idle root, the empty acceptance,
//! and a dedicated turn with one matching item before claiming success.
//! Keep the item evidence separate from the transcript and ordinary usage.

use super::*;
use crate::direct_agent::driver::CompactActivity;
use farhelm_proto::direct_agent::{CompactOperation, CompactStatus, ContextSource, ContextUsage};

/// One idle stream timeout in Codex 0.180.0 can take five minutes,
/// and Codex can retry. Give it room for several attempts while still
/// bounding a lost completion. Expiry uses normal failure containment.
/// Releasing the editor alone could overlap work still in progress.
const COMPLETE_MS: u64 = 30 * 60_000;

/// The public RPC and the meaning of a display estimate have different
/// evidence requirements. Keep both across supervisor replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Peer {
    Stable,
    /// At least 0.180.0. Keep the spelling saved in format 17.
    V180,
}

/// Only the estimate depends on this floor. A prerelease of a later
/// minor version already sorts above it, unlike a 0.180.0 prerelease.
fn supports_estimate(version: &str) -> bool {
    semver::Version::parse(version).is_ok_and(|v| v >= semver::Version::new(0, 180, 0))
}

/// Keep the responder evidence across clears. Goal evidence belongs to
/// one root, and must be established afresh on resume.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    pub(super) peer: Option<Peer>,
    confirmed: bool,
    goal_inactive: bool,
    pub(super) operation: Option<CompactOperation>,
    // The host may still owe a byte acknowledgement after the
    // application reply. Keep the RPC ID through that window.
    rpc: Option<u64>,
    pub(super) start: Option<u64>,
    pending: Option<Progress>,
}

/// The host owns the dispatch position. The RPC ID joins the write
/// and its acceptance. The driver's active turn supplies the peer ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Progress {
    /// The current turn began before the host could deliver our write.
    /// Its completion can arrive long after delivery, even after adoption.
    #[serde(default)]
    foreign_turn: bool,
    deadline_ms: u64,
    accepted: bool,
    item: Option<String>,
    completed: bool,
    ambiguous: bool,
    /// A gap can lose item/started after we observed a dedicated
    /// turn. Only then can history supply a missing Stop target.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    recover_item: bool,
    stop: bool,
    eligible: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "settings::saved_context"
    )]
    sample: Option<ContextUsage>,
}

impl State {
    pub(super) fn empty(&self) -> bool {
        self == &Self::default()
    }

    /// This stable RPC predates the mandatory gateway handshake. Compare
    /// ClientRequest.ts at rust-v0.100.0 and rust-v0.180.0. Also require
    /// the public InitializeResponse shape on this very connection.
    /// Only the display exception (R-K9N6P) relies on the version of
    /// the first product in userAgent. The client's own version is in
    /// the suffix. See OpenAI's rust-v0.180.0 codex-rs/login/src/auth/
    /// default_client.rs::get_codex_user_agent.
    pub(super) fn initialize(&mut self, result: &Value) {
        let Some(agent) = result["userAgent"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
        else {
            return;
        };
        if result["platformFamily"] != "unix" || !result["platformOs"].is_string() {
            return;
        }
        self.peer = Some(
            if agent
                .split_ascii_whitespace()
                .next()
                .and_then(|token| token.strip_prefix("farhelm/"))
                .is_some_and(supports_estimate)
            {
                Peer::V180
            } else {
                Peer::Stable
            },
        );
    }

    /// A resumed thread's cliVersion identifies its creator, which
    /// can be a different program from the responder on this stream.
    pub(super) fn opened(&mut self, thread: &Value, resume: bool) {
        self.clear_result();
        self.confirmed = false;
        self.goal_inactive = false;
        if self.peer.is_some() {
            self.confirmed = resume;
            self.goal_inactive = !resume;
            if !resume && let Some(version) = thread.get("cliVersion") {
                self.peer = Some(if version.as_str().is_some_and(supports_estimate) {
                    Peer::V180
                } else {
                    Peer::Stable
                });
            }
        }
    }

    pub(super) fn supported(&self) -> bool {
        self.peer.is_some() && self.confirmed && self.goal_inactive
    }

    /// A fresh root becomes resumable on its first accepted prompt.
    pub(super) fn confirm(&mut self) -> bool {
        self.peer.is_some() && !std::mem::replace(&mut self.confirmed, true)
    }

    /// A terminal result stays available on reattach until a new
    /// turn or conversation replaces it.
    pub(super) fn clear_result(&mut self) {
        self.operation = None;
        self.rpc = None;
        self.start = None;
    }

    /// Only the dedicated turn can confirm a successful replacement.
    /// The empty result proves dispatch alone.
    pub(super) fn outcome(&mut self, turn: &Value) -> Option<CompactStatus> {
        let p = self.pending.as_mut()?;
        if std::mem::take(&mut p.foreign_turn) {
            return None;
        }
        let dedicated = turn["items"]
            .as_array()
            .is_some_and(|items| match items.as_slice() {
                [] => true,
                [one] => {
                    one["type"] == "contextCompaction" && one["id"].as_str() == p.item.as_deref()
                }
                _ => false,
            });
        Some(match turn["status"].as_str() {
            _ if p.ambiguous || !p.accepted => CompactStatus::Uncertain,
            // Codex can abort in a hook after installing the new
            // history. A later error doesn't undo that installation.
            Some("failed") if !p.completed => CompactStatus::Failed,
            Some("interrupted") if !p.completed => CompactStatus::Stopped,
            Some("completed")
                if p.completed
                    && dedicated
                    && turn["error"].is_null()
                    && turn["clientTurnId"].is_null()
                    && (turn["rootTurnId"].is_null() || turn["rootTurnId"] == turn["id"]) =>
            {
                CompactStatus::Succeeded
            }
            _ => CompactStatus::Uncertain,
        })
    }

    pub(super) fn running(&self) -> bool {
        self.pending.is_some()
    }

    /// Only a possible manual turn belongs behind the activity line.
    /// Other turns retain their normal transcript and permissions.
    pub(super) fn covers_turn(&self) -> bool {
        self.pending.as_ref().is_some_and(|p| !p.foreign_turn)
    }

    pub(super) fn deadline(&self) -> Option<u64> {
        self.pending.as_ref().map(|p| p.deadline_ms)
    }

    /// A second report, even a duplicate, leaves no unique sample.
    /// Clearing the candidate never makes a later report eligible.
    pub(super) fn invalidate(&mut self) {
        if let Some(p) = &mut self.pending {
            p.eligible = false;
            p.sample = None;
        }
    }

    /// Loss of attribution also makes the success signal unreliable.
    /// Keep the operation open for a terminal event or its deadline.
    pub(super) fn ambiguous(&mut self) {
        self.invalidate();
        if let Some(p) = &mut self.pending {
            p.ambiguous = true;
        }
    }

    /// Remember whether a turn was already attributable before the
    /// gap. An unsolicited turn discovered by the scan isn't evidence
    /// that a Stop aimed at Compact should interrupt it.
    pub(super) fn gap(&mut self, active: bool) {
        if let Some(p) = &mut self.pending {
            p.recover_item =
                !p.foreign_turn && active && p.accepted && p.item.is_none() && !p.ambiguous;
        }
        self.ambiguous();
    }

    /// Recover ownership for Stop only. History can't restore the
    /// missing order of usage reports or prove success after a gap.
    pub(super) fn recover_compact_item(&mut self, item: &Value) -> bool {
        let Some(p) = &mut self.pending else {
            return false;
        };
        if p.foreign_turn
            || !p.recover_item
            || item["type"] != "contextCompaction"
            || !item["completedAtMs"].is_null()
            || !(item["status"].is_null() || item["status"] == "inProgress")
        {
            return false;
        }
        p.recover_item = false;
        p.item = item["id"]
            .as_str()
            .filter(|id| fits_stream_id(id))
            .map(str::to_owned);
        p.item.is_some()
    }

    /// A lost report or a goal change can invalidate the reading and
    /// outcome without changing which turn owns a matched item.
    fn can_interrupt(&self) -> bool {
        self.pending.as_ref().is_some_and(|p| {
            !p.foreign_turn && p.accepted && p.stop && p.item.is_some() && !p.completed
        })
    }
}

/// Remote V2 can report a single recomputation after installation
/// (rust-v0.180.0, compact_remote_v2_installation.rs). Local compaction
/// in core/src/compact.rs also reports the summary call. That makes
/// the item ineligible even if recomputation follows. A failed attempt
/// can synthesize a delta below capacity. TokenUsageInfo::fill_to_context_window sets
/// the cumulative count to the window in that case. Use it only to
/// disqualify a sample, never as a reading (R-GB1W8).
fn estimate(usage: &Value) -> Option<ContextUsage> {
    let last = &usage["last"];
    let used = last["totalTokens"].as_i64()?;
    let size = usage["modelContextWindow"].as_i64()?;
    let cumulative = usage["total"]["totalTokens"].as_i64()?;
    if used <= 0
        || used > size
        || cumulative < 0
        || cumulative == size
        || [
            "inputTokens",
            "cachedInputTokens",
            "outputTokens",
            "reasoningOutputTokens",
        ]
        .iter()
        .any(|key| last[*key].as_i64() != Some(0))
        || last
            .get("cacheWriteInputTokens")
            .is_some_and(|n| n.as_i64() != Some(0))
    {
        return None;
    }
    let mut sample = ContextUsage::new(used as u64, size as u64)?;
    sample.source = ContextSource::CodexEstimate;
    Some(sample)
}

impl CodexDriver {
    /// An active or unknown goal can issue turns independently of us.
    /// A live change supersedes an unanswered lookup on the same root.
    pub(super) fn compact_goal(&mut self, inactive: bool, out: &mut Effects) {
        let inactive = inactive && !self.roster.lost_coverage();
        self.pending.retain(|p| p.call != Call::CompactGoal);
        let state = &mut self.settings.compact;
        if state.peer.is_some() && state.goal_inactive != inactive {
            state.goal_inactive = inactive;
            state.ambiguous();
            self.settings.publish(self.input.active().is_some(), out);
        }
    }

    /// Admission and the write-ahead effect share one runtime step.
    /// In particular, never consume the next user turn's staged choices.
    pub(super) fn start_compact(
        &mut self,
        request_id: String,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if !self.settings.compact.supported() || !self.confirmed {
            return Err(
                "/compact needs an existing Codex conversation where Farhelm can confirm that no goal is active."
                    .into(),
            );
        }
        if self
            .settings
            .compact
            .operation
            .as_ref()
            .is_some_and(|op| op.request_id == request_id)
        {
            return Err("This compaction request was already accepted. Check its result.".into());
        }
        if self.settings.has_choice() || self.permissions.has_choice() {
            return Err(
                "Send a message in a new turn to apply the pending settings before compacting."
                    .into(),
            );
        }
        if self.clear_refusal().is_some()
            || !self.requests.questions().is_empty()
            || self.roster.background_count() != 0
            || self.roster.incomplete()
            || !self.context_ready()
        {
            return Err(
                "Wait for Codex to finish and confirm the session settings before compacting."
                    .into(),
            );
        }
        let rpc = self.next_id;
        self.request(Call::Compact, json!({"threadId":self.root}), now, out)?;
        let state = &mut self.settings.compact;
        state.operation = Some(CompactOperation {
            request_id,
            status: CompactStatus::Running,
        });
        state.rpc = Some(rpc);
        state.start = None;
        state.pending = Some(Progress {
            foreign_turn: false,
            deadline_ms: now.saturating_add(COMPLETE_MS),
            accepted: false,
            item: None,
            completed: false,
            ambiguous: false,
            recover_item: false,
            stop: false,
            eligible: state.peer == Some(Peer::V180),
            sample: None,
        });
        self.settings.context = None;
        self.settings.publish(false, out);
        Ok(())
    }

    /// A line can predate the compact without the supervisor still
    /// owning its bytes. Never turn that timing into permission to retry.
    pub(super) fn compact_conflict(&mut self, turn: bool, out: &mut Effects) {
        if out.compact_withdrawable {
            self.finish_compact(CompactStatus::Failed, out);
        } else {
            let state = &mut self.settings.compact;
            state.ambiguous();
            if let Some(p) = &mut state.pending {
                p.foreign_turn |= turn;
            }
        }
    }

    /// A timeout or a lost reply doesn't authorize repeating the call.
    /// The editor gets the outcome and the final meter together.
    pub(super) fn finish_compact(&mut self, status: CompactStatus, out: &mut Effects) {
        let known = self.context_ready();
        let state = &mut self.settings.compact;
        let Some(p) = state.pending.take() else {
            return;
        };
        self.pending.retain(|p| p.call != Call::Compact);
        if let Some(op) = &mut state.operation {
            op.status = status;
        }
        self.settings.context =
            if status == CompactStatus::Succeeded && known && !p.stop && !p.ambiguous {
                p.sample
            } else {
                None
            };
        // An earlier turn can outlive a refused compaction.
        self.settings.publish(self.input.active().is_some(), out);
    }

    /// A missing method withdraws support until the next connection.
    /// An internal server error might follow a dispatched mutation.
    /// A refusal while the compaction's own turn runs contradicts that
    /// turn, so the outcome is unknown. An earlier turn is no evidence
    /// either way and has to survive the refusal.
    pub(super) fn compact_reply(
        &mut self,
        result: Result<&Value, &Value>,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        match result {
            Ok(value) if value.as_object().is_some_and(|m| m.is_empty()) => {
                if let Some(p) = &mut self.settings.compact.pending {
                    p.accepted = true;
                }
                self.interrupt_compact(now, out)
            }
            Err(error)
                if input::refused(error)
                    && (self.active_turn.is_none() || !self.settings.compact.covers_turn()) =>
            {
                if error["code"] == -32601 {
                    self.settings.compact.peer = None;
                }
                self.finish_compact(CompactStatus::Failed, out);
                Ok(())
            }
            _ => Err("Codex didn't confirm the compaction request. The conversation may have been compacted.".into())
        }
    }

    /// Stop applies to exactly one request, even if the call is
    /// still waiting for a turn ID when the viewer presses Escape.
    pub(super) fn stop_compact(
        &mut self,
        id: &str,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let state = &mut self.settings.compact;
        if state
            .operation
            .as_ref()
            .is_some_and(|op| op.request_id == id)
            && let Some(p) = &mut state.pending
        {
            p.stop = true;
            state.invalidate();
            self.interrupt_compact(now, out)?;
        }
        Ok(())
    }

    /// Reuse the normal Stop path once the item proves ownership.
    /// This keeps permission withdrawal and interrupt retries tied
    /// to the same local turn as other Codex work.
    pub(super) fn interrupt_compact(&mut self, now: u64, out: &mut Effects) -> Result<(), String> {
        if self.settings.compact.can_interrupt()
            && let Some(turn) = self.input.active()
        {
            self.stop_input(
                farhelm_proto::direct_agent::StopTarget::Turn { turn: turn.turn },
                now,
                out,
            )?;
        }
        Ok(())
    }

    /// Track the normal Codex turn internally so request admission,
    /// permission containment and Stop still see the correct owner.
    /// No transcript boundaries belong to the compact itself.
    pub(super) fn compact_event(
        &mut self,
        method: &str,
        params: &Value,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let peer = self.active_turn.as_deref();
        let state = &mut self.settings.compact;
        let Some(p) = &mut state.pending else {
            return Ok(());
        };
        let turn = &params["turn"];
        let matching = peer.is_some() && params["turnId"].as_str() == peer;
        let item = &params["item"];
        let item_id = item["id"].as_str().filter(|id| fits_stream_id(id));
        match method {
            "turn/started" => {
                // The session task can announce the turn before the
                // RPC handler acknowledges queueing it. Keep provisional
                // evidence, but still require acceptance for Stop and success.
                if peer.is_some()
                    || turn["id"].as_str() == self.last_completed_turn.as_deref()
                    || turn["status"] != "inProgress"
                    || !turn["clientTurnId"].is_null()
                    || (!turn["rootTurnId"].is_null() && turn["rootTurnId"] != turn["id"])
                    || !turn["error"].is_null()
                    || !turn["items"].as_array().is_some_and(Vec::is_empty)
                {
                    state.ambiguous();
                } else {
                    out.compact_activity = Some(CompactActivity::Progress);
                }
            }
            "item/started"
                if matching
                    && !p.ambiguous
                    && item["type"] == "contextCompaction"
                    && item_id.is_some()
                    && p.item.is_none() =>
            {
                p.item = item_id.map(str::to_owned);
                out.compact_activity = Some(CompactActivity::Progress);
                self.interrupt_compact(now, out)?;
            }
            "item/completed"
                if matching
                    && item["type"] == "contextCompaction"
                    && item_id.is_some()
                    && item_id == p.item.as_deref()
                    && !p.completed =>
            {
                p.completed = true;
                out.compact_activity = Some(CompactActivity::Progress);
            }
            // A prepared prefix followed by a foreground compaction can
            // yield two real items. We only recognize one replacement
            // and conservatively withhold both success and the estimate.
            "item/started" | "item/completed" => state.ambiguous(),
            "thread/tokenUsage/updated" => {
                if p.eligible && matching && p.item.is_some() && !p.completed {
                    p.sample = estimate(&params["tokenUsage"]);
                    p.eligible = false;
                } else {
                    state.invalidate();
                }
            }
            "model/rerouted" | "error" => state.invalidate(),
            "turn/completed" if peer.is_none() || turn["id"].as_str() != peer => state.ambiguous(),
            _ => {}
        }
        Ok(())
    }

    /// Validate saved RPC ownership and bounds before allowing the
    /// runtime to replay either the journal or the unwritten suffix.
    pub(super) fn validate_compact(&self) -> Result<(), String> {
        let state = &self.settings.compact;
        let mut calls = self.pending.iter().filter(|c| c.call == Call::Compact);
        let call = calls.next();
        let goals = self
            .pending
            .iter()
            .filter(|p| p.call == Call::CompactGoal)
            .count();
        if calls.next().is_some()
            || goals > 1
            || goals == 1
                && (state.peer.is_none()
                    || !state.confirmed
                    || state.goal_inactive
                    || state.running())
            || state
                .operation
                .as_ref()
                .is_some_and(|op| op.request_id.is_empty() || op.request_id.len() > 64)
            || state.running()
                != state
                    .operation
                    .as_ref()
                    .is_some_and(|op| op.status == CompactStatus::Running)
            || state.operation.is_some() != state.rpc.is_some()
            || state.start.is_some() && state.rpc.is_none()
            || state.rpc.is_some_and(|rpc| rpc == 0 || rpc >= self.next_id)
            || state.confirmed && !self.confirmed
            || call.map(|c| c.id)
                != state
                    .pending
                    .as_ref()
                    .filter(|p| !p.accepted)
                    .and(state.rpc)
            || state.pending.as_ref().is_some_and(|p| {
                !state.confirmed
                    || self.phase() != DriverPhase::Ready
                    || self.recovery.is_some() && !p.ambiguous
                    || self.clearing.is_some()
                    || self.input.starting()
                    || !self.input.queue.is_empty()
                    || self.settings.has_choice()
                    || p.deadline_ms == 0
                    || p.foreign_turn
                        && (p.recover_item
                            || !p.ambiguous
                            || self.active_turn.is_none()
                            || p.item.is_some())
                    || self.settings.context.is_some()
                    || state.peer.is_none()
                    || (p.accepted || self.active_turn.is_some()) && state.start.is_none()
                    || !state.goal_inactive && !p.ambiguous
                    || p.item
                        .as_ref()
                        .is_some_and(|id| !fits_stream_id(id) || self.active_turn.is_none())
                    || p.completed && p.item.is_none()
                    || p.recover_item
                        && (!p.ambiguous
                            || !p.accepted
                            || p.item.is_some()
                            || self.active_turn.is_none())
                    || p.eligible && (p.ambiguous || p.stop || state.peer != Some(Peer::V180))
                    || p.sample.is_some_and(|s| {
                        s.source != ContextSource::CodexEstimate
                            || p.eligible
                            || p.item.is_none()
                            || p.ambiguous
                            || p.stop
                            || state.peer != Some(Peer::V180)
                    })
            })
        {
            return Err("Inconsistent Codex compaction checkpoint.".into());
        }
        Ok(())
    }

    /// Verify the complete line, including the delimiter, so an
    /// inherited intent can't supply a second request or a prompt.
    pub(super) fn validate_compact_write(&self, restored: &Restored) -> Result<(), String> {
        let mut writes = restored
            .intents
            .iter()
            .filter(|w| w.kind == OutboundKind::Compact);
        let state = &self.settings.compact;
        let Some(write) = writes.next() else {
            return if state.running() && state.start.is_none() {
                Err("Missing Codex compaction request.".into())
            } else {
                Ok(())
            };
        };
        let mut expected = Effects::default();
        expected.send(
            OutboundKind::Compact,
            &json!({
                "id":state.rpc,"method":"thread/compact/start","params":{"threadId":self.root}
            }),
        );
        if writes.next().is_some()
            || write.prompt_id.is_some()
            || write.client_user_message_id.is_some()
            || state.rpc.is_none()
            || state.start != write.start
            || expected.outbound[0].bytes != write.bytes
            || write.start.is_none()
                && state
                    .pending
                    .as_ref()
                    .is_none_or(|p| p.accepted || p.item.is_some())
        {
            return Err("Invalid saved Codex compaction request.".into());
        }
        Ok(())
    }
}
