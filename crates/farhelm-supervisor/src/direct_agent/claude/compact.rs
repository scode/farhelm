//! A manual command isn't a prompt turn. Claude can emit a boundary and
//! a result without an assistant message. The boundary identifies the
//! replacement, the result identifies our input, and only a separate
//! summary on the live Query measures the resulting context.

use super::{
    Command, Effects, INVALID, OutboundKind, Query, Setup, setup::valid_uuid, valid, wire::Counts,
};
use crate::direct_agent::driver::CompactActivity;
use farhelm_proto::direct_agent::{
    CompactOperation, CompactStatus, ConfigCategory, ConfigOption, ContextSource, ContextUsage,
    DirectAgentOutput, MidTurnBehavior, NoticeKind, SessionMeta,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// Claude can wait for rate limits and retry the summarization call.
// Interrupt delivery and the passive read have much shorter limits.
const COMMAND_MS: u64 = 30 * 60_000;
const INTERRUPT_MS: u64 = 60_000;
const SUMMARY_MS: u64 = 5_000;
const UNCERTAIN: &str = "Claude didn't confirm whether compaction finished. It may still be running. Use Stop to end the session or Replace to start a new one.";

/// The Query is the run boundary. A reset retires the model, effort,
/// sample and operation together, but leaves the Query's command catalog
/// intact.
#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Context {
    /// A Compact can only start if the adapter hasn't observed another
    /// possible root turn since the supervisor admitted the command.
    pub(super) reply_sequence: u64,
    summary: bool,
    command: bool,
    model: Option<String>,
    /// Claude's own last word on the level it uses, on [`Self::model`].
    /// Only adapters from v4 on report one. None covers a model without
    /// levels as well as an answer we don't have. Viewers see neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    usage: Option<ContextUsage>,
    operation: Option<CompactOperation>,
    pending: Option<Pending>,
    read: Option<Read>,
    /// The last handoff can still await a host receipt even after Claude
    /// finished or reset the conversation. Only that position can recur.
    dispatch: Option<(u64, String)>,
    /// An abort result can precede the interrupt receipt. Bound the
    /// existing interrupt hold even if the command has already settled.
    interrupt_deadline: Option<u64>,
}

/// Keep only the evidence needed by a replacement supervisor. A boundary
/// UUID belongs to the event, never to the command. The SDK input UUID
/// stays private even when the viewer supplied a UUID for its request.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pending {
    sdk: String,
    /// Only output following the adapter's handoff marker can belong
    /// to this command. A host write alone doesn't establish that.
    started: bool,
    deadline: u64,
    boundary: bool,
    ambiguous: bool,
    /// An earlier boundary can already have made the outcome uncertain
    /// before any text arrived. Keep the warning separate across adoption.
    warned: bool,
    /// A model change or Stop rules out the estimate even if the
    /// replacement succeeds, including when Stop loses the race.
    skip_read: bool,
    stopping: bool,
}

/// Each request gets a new identity even if two consecutive turns ran
/// on the same model. Forgetting it invalidates any answer still in flight.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Read {
    id: String,
    deadline: u64,
}

impl Counts {
    /// Both numbers come from this summary. The SDK represents them
    /// as JavaScript numbers, so reject integers it can't report exactly.
    fn estimate(&self) -> Option<ContextUsage> {
        use super::super::json::Json::Number;
        let (Number(used), Number(size)) = (self.used.as_ref()?, self.size.as_ref()?) else {
            return None;
        };
        estimate(used.as_u64()?, size.as_u64()?)
    }
}

/// Apply the same range and provenance checks to live and saved counts.
fn estimate(used: u64, size: u64) -> Option<ContextUsage> {
    let mut usage = ContextUsage::new(used, size)?;
    usage.source = ContextSource::ClaudeEstimate;
    (size < 1 << 53).then_some(usage)
}

/// The same process also reports background work and continued turns
/// from a resume. Neither can confirm our command.
fn current_input(event: &Value) -> bool {
    event.get("origin").is_none_or(|v| v == "human")
        && event.get("isReplay").is_none_or(|v| v == false)
        && event["resume_reason"].is_null()
}

/// The SDK can report a truncated or failed turn in a success envelope.
/// Require the same evidence before measuring either kind of result.
pub(super) fn succeeded(event: &Value) -> bool {
    event["subtype"] == "success"
        && event["is_error"] == false
        && event
            .get("terminal_reason")
            .is_none_or(|v| v == "completed")
        && !matches!(
            event["stop_reason"].as_str(),
            Some("max_tokens" | "refusal")
        )
}

impl Context {
    /// The first adapter never serialized a context field. Preserve
    /// that distinction when checkpointing it under newer headers.
    pub(super) fn is_empty(&self) -> bool {
        self.reply_sequence == 0
            && !self.summary
            && !self.command
            && self.model.is_none()
            && self.effort.is_none()
            && self.operation.is_none()
            && self.pending.is_none()
            && self.read.is_none()
            && self.dispatch.is_none()
            && self.interrupt_deadline.is_none()
            && self.usage.is_none()
    }

    /// A running operation without an outstanding command has already
    /// succeeded. Only its optional summary still holds the editor.
    pub(super) fn running(&self) -> bool {
        self.operation
            .as_ref()
            .is_some_and(|op| op.status == CompactStatus::Running)
    }

    /// The command and summary are consecutive. The interrupt receipt
    /// has an independent deadline and can outlive the command result.
    pub(super) fn deadline(&self) -> Option<u64> {
        self.pending
            .as_ref()
            .map(|p| p.deadline)
            .or_else(|| self.read.as_ref().map(|r| r.deadline))
            .into_iter()
            .chain(self.interrupt_deadline)
            .min()
    }

    /// A receipt resolves the delivery hold, never the action itself.
    /// If the interrupt missed, a later explicit Stop can try again.
    pub(super) fn interrupt_settled(&mut self, failed: bool, queued: Option<&[String]>) {
        self.interrupt_deadline = None;
        if let Some(p) = &mut self.pending
            && (failed || queued.is_none_or(|ids| ids.contains(&p.sdk)))
        {
            p.stopping = false;
        }
    }

    /// The command can finish before the adapter reads its interrupt.
    /// The adapter then has nothing to interrupt and can't confirm it.
    /// The viewer already has the outcome, so that receipt says nothing.
    pub(super) fn interrupt_came_late(&self) -> bool {
        self.interrupt_deadline.is_some() && self.pending.is_none()
    }

    /// A checkpoint can outlive a command's receipt. Check every
    /// still-active command against the UUID the viewer operation owns.
    pub(super) fn command_id(&self) -> Option<&str> {
        self.pending.as_ref().map(|p| p.sdk.as_str())
    }

    /// Assignment precedes the first possible write. The runtime keeps
    /// a new Compact out of the FIFO until the previous write retires.
    pub(super) fn assigned(&mut self, position: Option<u64>) {
        self.dispatch = position.zip(self.command_id().map(str::to_owned));
    }

    /// Once assigned, neither a reset nor a late receipt can retarget
    /// those bytes. Before assignment the pending UUID is authoritative.
    pub(super) fn owns_write(&self, id: &str, position: Option<u64>) -> bool {
        match position {
            None => self.dispatch.is_none() && self.command_id() == Some(id),
            Some(start) => self.dispatch.as_ref().is_some_and(|(at, sdk)| {
                *at == start && sdk == id && self.command_id().is_none_or(|pending| pending == id)
            }),
        }
    }

    /// A Stop can still await delivery after the command result or a
    /// reset. The dispatch survives both. An older assigned interrupt
    /// can await its host receipt across a later command, in which
    /// case the new dispatch says nothing about those earlier bytes.
    pub(super) fn check_interrupt(&self, target: Option<&str>, position: Option<u64>) -> bool {
        let Some((start, sdk)) = &self.dispatch else {
            return target.is_none() || position.is_some();
        };
        if position.is_some_and(|at| at < *start) {
            return true;
        }
        match target {
            Some(id) => id == sdk,
            None => self.interrupt_deadline.is_none(),
        }
    }

    /// The command's only possible home before assignment is the FIFO.
    /// Once it has a position, its receipt may already have retired it.
    pub(super) fn expects_write(&self) -> bool {
        self.pending.is_some() && self.dispatch.is_none()
    }

    /// Output replayed before the host could have written our command
    /// can't attest to a boundary for this command.
    pub(super) fn before_dispatch(&mut self) {
        if let Some(p) = &mut self.pending {
            p.boundary = false;
        }
    }

    /// Protocol state remains strict. Optional display data can be
    /// discarded without sacrificing the conversation or a pending action.
    pub(super) fn validate(&mut self, ready: bool) -> Result<(), &'static str> {
        if self.reply_sequence >= 1 << 53
            || self.model.as_deref().is_some_and(|id| !valid(id))
            || self.effort.as_deref().is_some_and(|level| !valid(level))
            || self.dispatch.as_ref().is_some_and(|(_, id)| {
                !valid_uuid(id) || self.command_id().is_some_and(|pending| pending != id)
            })
            || self
                .operation
                .as_ref()
                .is_some_and(|op| op.request_id.is_empty() || op.request_id.len() > 64)
            || self.pending.as_ref().is_some_and(|p| {
                !valid_uuid(&p.sdk)
                    || !self.running()
                    || self.read.is_some()
                    || p.started && self.dispatch.is_none()
                    || p.boundary && !p.started
            })
            || self
                .read
                .as_ref()
                .is_some_and(|r| !valid_uuid(&r.id) || self.model.is_none())
            || self.running() && self.pending.is_none() && self.read.is_none()
            || (self.pending.is_some() || self.read.is_some()) && (!ready || !self.summary)
        {
            return Err(INVALID);
        }
        self.usage = self.usage.filter(|u| {
            self.summary
                && self.model.is_some()
                && !self.running()
                && estimate(u.used, u.size) == Some(*u)
        });
        Ok(())
    }

    /// The startup summary supplied the resolved model that setup checks.
    /// Do not expose its counts until the mode check has also passed.
    pub(super) fn catalog(
        &mut self,
        summary: bool,
        command: bool,
        active: Option<&str>,
        counts: &Counts,
    ) {
        self.summary = summary;
        self.command = command;
        self.model = active.filter(|m| valid(m)).map(str::to_owned);
        if summary && self.model.is_some() {
            self.usage = counts.estimate();
        }
    }

    /// Follow every report at once, including one that takes the level
    /// away. Keeping the old one would show an effort Claude may no longer
    /// use. The adapter already left out subagents and superseded answers.
    ///
    /// The level belongs to the model beside it. Take both, so that the
    /// strip can't pair it with another one. Unlike a switch announced in
    /// the stream, this leaves a context reading under way alone. The one
    /// after a turn is asked for at the same time and names its own model.
    pub(super) fn effort(&mut self, model: Option<String>, level: Option<String>) {
        let model = model.filter(|m| valid(m));
        self.effort = level.filter(|level| model.is_some() && valid(level));
        if model.is_some() && model != self.model {
            self.model = model;
            self.usage = None;
            if let Some(p) = &mut self.pending {
                p.skip_read = true;
            }
        }
    }

    /// A summary answer has no conversation identifier. Its single-use
    /// UUID must still be current when we receive it, even after replay.
    /// Any model change we hear of retires the question, so a current answer
    /// that names another model is the news that it changed. When an
    /// overloaded model comes back after one turn, nothing else says so
    /// before the next turn starts.
    pub(super) fn answer(&mut self, id: &str, model: Option<&str>, counts: &Counts) {
        if self.read.as_ref().is_some_and(|r| r.id == id) {
            let model = model.filter(|m| valid(m));
            self.usage = counts.estimate().filter(|_| model.is_some());
            if model.is_some() && model != self.model.as_deref() {
                self.model = model.map(str::to_owned);
                self.effort = None;
            }
            self.drop_read();
        }
    }

    /// Losing the sample after a verified command doesn't undo the
    /// replacement or turn it into an uncertain outcome.
    pub(super) fn drop_read(&mut self) {
        if self.read.take().is_some() && self.running() {
            self.finish(CompactStatus::Succeeded);
        }
    }

    /// Keep the terminal outcome available to a viewer that missed the
    /// entire operation. Only a new command, turn or reset replaces it.
    pub(super) fn finish(&mut self, status: CompactStatus) {
        self.pending = None;
        if let Some(op) = &mut self.operation {
            op.status = status;
        }
    }

    pub(super) fn refused(&mut self, id: &str) {
        if self.command_id() == Some(id) {
            self.finish(CompactStatus::Failed);
        }
    }

    /// Only a matching marker can switch from ordinary root processing
    /// to suppressing the SDK's intermediate summarization messages.
    pub(super) fn started(&mut self, id: &str) -> Result<(), &'static str> {
        let p = self.pending.as_mut().ok_or(INVALID)?;
        if p.sdk != id || p.started || self.dispatch.is_none() {
            return Err(INVALID);
        }
        p.started = true;
        Ok(())
    }

    /// A fresh transcript has its own identity, even if Claude next
    /// reports the same model. Keep version and command support.
    pub(super) fn reset(&mut self) {
        self.operation = None;
        self.pending = None;
        self.read = None;
        self.usage = None;
        self.model = None;
        self.effort = None;
    }

    /// A lost Query can't supply a current count even when Claude
    /// already confirmed compaction before the loss.
    pub(super) fn end(&mut self) {
        self.drop_read();
        self.interrupt_deadline = None;
        self.command = false;
        self.usage = None;
        if self.running() {
            self.finish(CompactStatus::Uncertain);
        }
    }

    /// Retire an earlier outcome, but keep one settled by this very
    /// turn. A new reply can supersede the read after a proven success
    /// before the viewer has seen anything except Running.
    pub(super) fn new_turn(&mut self) {
        if self.pending.is_some() {
            // Before compact_started an autonomous turn is ordinary
            // output. Its new sequence guarantees that the adapter
            // will refuse the in-flight command even after adoption.
            self.finish(CompactStatus::Failed);
        } else if !self.running() {
            self.operation = None;
        }
        self.drop_read();
    }

    /// A fallback can be temporary. A later init can reestablish the
    /// original model, but can't make an older summary current again.
    /// A local fallback answered one subagent or side question. It says
    /// nothing about the root's model. Older CLIs leave the scope out and
    /// the SDK says to read that as the whole session.
    ///
    /// `model_fallback` announces the switch away from an overloaded model.
    /// It isn't in the SDK's types, but Claude Code 2.1.354 sends it and every
    /// adapter passes it on. It carries no scope. A subagent's doesn't reach
    /// the root's stream.
    pub(super) fn system(&mut self, event: &Value) {
        let model = match event["subtype"].as_str() {
            Some("commands_changed") => {
                self.command = event["compact"] == true;
                return;
            }
            Some("init") => &event["model"],
            Some("model_refusal_fallback" | "model_fallback") if event["scope"] != "local" => {
                &event["fallback_model"]
            }
            _ => return,
        };
        let model = model.as_str().filter(|m| valid(m));
        if model != self.model.as_deref() {
            self.drop_read();
            self.model = model.map(str::to_owned);
            // The other model can lack the level or have a cap of its own.
            self.effort = None;
            self.usage = None;
            if let Some(p) = &mut self.pending {
                p.skip_read = true;
            }
        }
    }
}

impl Query {
    /// The attachment snapshot and every live transition derive from
    /// one projection, including the instant the estimate becomes usable.
    pub(super) fn meta(&self) -> SessionMeta {
        let ready = matches!(self.setup, Setup::Ready { .. }) && self.failure.is_none();
        SessionMeta {
            // Open allocates a session ID even before the first prompt.
            // Only pickup or a checked resume establishes a conversation.
            compact_supported: ready
                && (self.confirmed || self.resuming)
                && self.context.command
                && self.context.summary
                && self.context.model.is_some(),
            compact: self.context.operation.clone(),
            context: self
                .context
                .usage
                .filter(|_| ready && !self.context.running()),
            config_options: self.settings(),
            // The running adapter decides, so a session from before an
            // update keeps holding prompts until its next restart.
            mid_turn_behavior: if self.adapter_version >= super::wire::STEERS {
                MidTurnBehavior::Steer
            } else {
                MidTurnBehavior::Wait
            },
            ..Default::default()
        }
    }

    /// The model and effort Claude last reported, for display only. Without
    /// choices the viewer offers no live change and points to Restart with…
    /// instead.
    ///
    /// The user has to be able to trust both, so name only a report and never
    /// what the launch asked for. In particular the effort can differ from
    /// the launch's (see `observeEffort` in claude-v5.mjs). A new transcript
    /// has neither until its first init. Adapter v1 state keeps no model,
    /// since it couldn't record a fallback, and the effort starts with v4.
    /// After a failure the last report may be out of date: lost output can
    /// hide a fallback, and Claude may have just named a model we refused.
    fn settings(&self) -> Vec<ConfigOption> {
        let (Setup::Ready { .. }, None, Some(model)) =
            (&self.setup, &self.failure, &self.context.model)
        else {
            return vec![];
        };
        let option = |id: &str, name: &str, category, current: &String| ConfigOption {
            id: id.into(),
            name: name.into(),
            category,
            current: current.clone(),
            pending: None,
            choices: vec![],
        };
        let effort = self.context.effort.as_ref();
        std::iter::once(option("model", "Model", ConfigCategory::Model, model))
            .chain(effort.map(|level| option("effort", "Effort", ConfigCategory::Effort, level)))
            .collect()
    }

    /// Compare the entire projection. The counts can stay the same
    /// even though the visible operation or live support changed.
    pub(super) fn publish_meta(&self, before: SessionMeta, out: &mut Effects) {
        let meta = self.meta();
        if before != meta {
            out.event(DirectAgentOutput::SessionMetaUpdated(meta));
        }
    }

    /// Admission uses the latest catalog and task state. An old menu
    /// pick must never reach a custom command that took over the name.
    pub(super) fn start_compact(
        &mut self,
        request_id: String,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let tasks = self.tasks.project(&self.requests);
        if !self.meta().compact_supported {
            return Err(
                "Claude's built-in /compact command is unavailable. Check the slash menu again."
                    .into(),
            );
        }
        if !self.available()
            || self.initial_id.is_some()
            || !self.queue.is_empty()
            || !self.requests.is_empty()
            || tasks.background_count > 0
            || tasks.incomplete
        {
            return Err(
                "Answer any pending requests and wait for Claude to finish before compacting."
                    .into(),
            );
        }
        if request_id.is_empty()
            || request_id.len() > 64
            || self
                .context
                .operation
                .as_ref()
                .is_some_and(|op| op.request_id == request_id)
        {
            return Err(
                "This compaction request is no longer valid. Choose /compact again.".into(),
            );
        }
        let sdk = Uuid::new_v4().to_string();
        Command::Compact {
            session: &self.session,
            id: &sdk,
            reply_sequence: self.context.reply_sequence,
        }
        .send(self.adapter_version, out, OutboundKind::Compact)
        .map_err(|_| INVALID)?;
        self.context.read = None;
        self.context.usage = None;
        self.context.dispatch = None;
        self.context.operation = Some(CompactOperation {
            request_id,
            status: CompactStatus::Running,
        });
        self.context.pending = Some(Pending {
            sdk,
            started: false,
            deadline: now.saturating_add(COMMAND_MS),
            boundary: false,
            ambiguous: false,
            warned: false,
            skip_read: false,
            stopping: false,
        });
        Ok(())
    }

    /// Never interrupt an unrelated turn on a delayed Escape. If the
    /// replacement already finished, only the display read can be stopped.
    pub(super) fn stop_compact(
        &mut self,
        request_id: &str,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if !self.context.running()
            || self
                .context
                .operation
                .as_ref()
                .is_none_or(|op| op.request_id != request_id)
        {
            return Ok(());
        }
        if let Some(p) = &mut self.context.pending {
            if !p.stopping {
                self.turns
                    .interrupt_command(self.adapter_version, Some(&p.sdk), out)?;
                p.stopping = true;
                p.skip_read = true;
                self.context.interrupt_deadline = Some(now.saturating_add(INTERRUPT_MS));
            }
        } else {
            self.context.drop_read();
        }
        Ok(())
    }

    /// Bound an unanswered command independently of the summary. Idle
    /// doesn't prove the SDK can safely accept the next prompt.
    pub(super) fn expire_context(&mut self, now: u64, out: &mut Effects) {
        if self
            .context
            .pending
            .as_ref()
            .is_some_and(|p| p.deadline <= now)
        {
            self.fail(UNCERTAIN, out);
        } else if self
            .context
            .interrupt_deadline
            .is_some_and(|deadline| deadline <= now)
        {
            self.fail("Claude didn't confirm the interrupt. Work may continue. Use Stop to end the session or Replace to start a new one.",out);
        } else if self
            .context
            .read
            .as_ref()
            .is_some_and(|r| r.deadline <= now)
        {
            self.context.usage = None;
            self.context.drop_read();
        }
    }

    /// Autonomous replies can also change the effective context. Don't
    /// keep the previous turn's sample after a failed or interrupted one.
    /// Normally that needs no new sample either. But if the turn ended on
    /// another model than the session opened with, Claude may be back on the
    /// first one by now, and the sample is what names it.
    pub(super) fn after_root_result(
        &mut self,
        event: &Value,
        interrupted: bool,
        now: u64,
        out: &mut Effects,
    ) {
        let ordinary =
            event.get("isReplay").is_none_or(|v| v == false) && event["local_command"].is_null();
        let complete = !interrupted && succeeded(event);
        if !(ordinary && complete) {
            self.context.usage = None;
        }
        let moved = matches!(&self.setup, Setup::Ready { model }
            if self.context.model.as_ref().is_some_and(|now| now != model));
        if ordinary && (complete || moved) {
            self.refresh(now, out);
        }
    }

    /// Only one ordinary result can own a read at a time. A waiting
    /// prompt takes the same outbound slot and supersedes this sample.
    fn refresh(&mut self, now: u64, out: &mut Effects) {
        if !self.context.summary
            || !matches!(self.setup, Setup::Ready { .. })
            || self.clearing.is_some()
        {
            return;
        }
        // Keep the last sample while a passive refresh is outstanding
        // or superseded by a new turn. Compact invalidates it at admission.
        self.context.read = None;
        let id = Uuid::new_v4().to_string();
        if self.context.model.is_some()
            && self.queue.is_empty()
            && self.initial_id.is_none()
            && (Command::Summary { id: &id })
                .send(self.adapter_version, out, OutboundKind::Protocol)
                .is_ok()
        {
            self.context.read = Some(Read {
                id,
                deadline: now.saturating_add(SUMMARY_MS),
            });
        } else if self.context.running() {
            self.context.finish(CompactStatus::Succeeded);
        }
    }

    /// The caller already checked the session, result sequence and mode.
    /// A boundary alone can't settle the command, and a result for a
    /// different input can't speak for it. Keep ordinary turn accounting
    /// out of this path, including for partial SDK messages.
    pub(super) fn compact_event(
        &mut self,
        event: &Value,
        now: u64,
        out: &mut Effects,
    ) -> Result<bool, &'static str> {
        if event["type"] == "system" && event["subtype"] == "compact_boundary" {
            self.context.drop_read();
            self.context.usage = None;
            let fresh =
                event["uuid"].as_str().is_some_and(valid_uuid) && self.replies.remember(event)?;
            if let Some(p) = self.context.pending.as_mut().filter(|p| p.started) {
                p.ambiguous |= !fresh
                    || p.boundary
                    || event["trigger"] != "manual"
                    || event.get("isReplay").is_some_and(|v| v != false);
                p.boundary = true;
                if !p.ambiguous {
                    out.compact_activity = Some(CompactActivity::Progress);
                }
            }
            return Ok(true);
        }
        let Some(p) = self.context.pending.as_mut().filter(|p| p.started) else {
            return Ok(false);
        };
        match event["type"].as_str() {
            Some("assistant" | "stream_event") => {
                // A partial answer can be internal to summarization. It
                // cannot safely start a turn or authorize a root tool.
                if !p.warned {
                    p.warned = true;
                    out.notice(NoticeKind::Warning,
                        "Claude sent other output during compaction. Farhelm couldn't tell which turn it belonged to, so some output isn't shown.".into());
                }
                p.ambiguous = true;
                return Ok(true);
            }
            Some("result") => {}
            _ => return Ok(false),
        }
        if event.get("queued_turn_count").is_some() {
            self.turns.observe_queue(event)?;
        }
        // The SDK can supply the last ID, the batch or both. A batch
        // that consumed another input too isn't an exclusive match.
        let single = event.get("user_message_uuid");
        let batch = event.get("user_message_uuids");
        let identifies = single.is_some() || batch.is_some();
        let matched = identifies
            && single.is_none_or(|id| id.as_str() == Some(p.sdk.as_str()))
            && batch.is_none_or(|ids| {
                ids.as_array()
                    .is_some_and(|ids| ids.len() == 1 && ids[0] == p.sdk)
            });
        if !matched || !current_input(event) {
            p.ambiguous = true;
            return Ok(true);
        }
        // The summary can take seconds or never answer. The command
        // itself ended here even if the editor is still waiting.
        out.compact_activity = Some(CompactActivity::Finished);
        let success = succeeded(event) && event["local_command"] == "compact";
        if success && p.boundary && !p.ambiguous {
            if p.skip_read || self.turns.busy() {
                self.context.finish(CompactStatus::Succeeded);
            } else {
                self.context.pending = None;
                self.refresh(now, out);
            }
        } else if p.stopping {
            let aborted = matches!(
                event["terminal_reason"].as_str(),
                Some("aborted_streaming" | "aborted_tools")
            );
            // A post-compact hook can abort after history changed.
            let stopped = aborted && !p.boundary && !p.ambiguous;
            self.context.finish(if stopped {
                CompactStatus::Stopped
            } else {
                CompactStatus::Uncertain
            });
        } else if event["is_error"] == true && !p.boundary && !p.ambiguous {
            // The status can't carry a reason. At a usage limit the
            // advice to carry on without compacting would fail too.
            if let Some(reason) = super::turns::failure_reason(event) {
                out.notice(NoticeKind::Error, reason.into());
            }
            self.context.finish(CompactStatus::Failed);
        } else {
            self.context.finish(CompactStatus::Uncertain);
        }
        Ok(true)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::direct_agent::{
        claude::{
            tests::{before_catalog_on, catalog, send, step},
            wire::saved_line,
        },
        driver::{DirectAgentDriver, LaunchPlan},
        prompts::PromptRecord,
    };
    use farhelm_proto::{
        FailedRun,
        direct_agent::{DirectAgentInput as Input, StopTarget},
    };
    use serde_json::json;

    /// Use the same catalog on every version. A field from an unknown
    /// extension mustn't opt a surviving v1 process into new commands.
    /// No version can compact a fresh, unconfirmed root.
    pub(in crate::direct_agent::claude) fn ready(version: u8) -> (LaunchPlan, Query) {
        let (plan, mut q) = before_catalog_on(None, version);
        let mut reply = catalog();
        reply["compact"] = true.into();
        reply["summary"] = true.into();
        reply["totalTokens"] = 40877.into();
        reply["rawMaxTokens"] = 400000.into();
        step(&mut q, &plan, reply);
        let mid_turn_behavior = if version >= 5 {
            MidTurnBehavior::Steer
        } else {
            MidTurnBehavior::Wait
        };
        assert_eq!(
            q.meta(),
            SessionMeta {
                mid_turn_behavior,
                ..Default::default()
            }
        );
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available(), "{:?}", q.failure);
        assert!(!q.confirmed && !q.resuming && !q.meta().compact_supported);
        let mut out = Effects::default();
        assert!(q.input(compact(), 30, &mut out).is_err());
        assert!(out.is_empty());
        // Stand in for an earlier confirmed conversation so the first
        // result in each fixture can still have index zero.
        q.confirmed = true;
        assert_eq!(q.meta().compact_supported, version >= 2);
        (plan, q)
    }

    /// Recovery must validate the handoff without a prompt record.
    fn adopt(plan: &LaunchPlan, q: &Query) -> Query {
        adopt_with(plan, q, &PromptRecord::new(q.prompt_ledger()))
    }

    /// [`adopt`] for a run that has prompts on record.
    pub(in crate::direct_agent::claude) fn adopt_with(
        plan: &LaunchPlan,
        q: &Query,
        record: &PromptRecord,
    ) -> Query {
        let mut restored = Query::restore(q.save()).unwrap();
        restored.validate(plan, record).unwrap();
        assert_eq!(q.meta(), restored.meta());
        assert_eq!(q.deadline(), restored.deadline());
        restored
    }

    fn compact() -> Input {
        Input::Compact {
            request_id: "choice".into(),
            run: FailedRun::Id([1; 16]),
            conversation: 0,
        }
    }

    /// The adapter version and command evidence are mandatory from v2 on.
    /// Omitting an optional estimate must not change the active operation
    /// or grant a v1 Query a way to send an executable slash command.
    #[farhelm_testtrace::test]
    fn compact_checkpoint_rejects_version_and_identity_skew() {
        use crate::direct_agent::{
            checkpoint::{FORMAT_V16, FORMAT_V17, FORMAT_V18, FORMAT_V19},
            claude::{omit_context, state_fits_format},
        };
        let (plan, q) = ready(2);
        let mut saved = q.save();
        assert!(state_fits_format(FORMAT_V16, &saved).is_err());
        assert!(state_fits_format(FORMAT_V17, &saved).is_ok());
        let current = ready(3).1.save();
        assert!(state_fits_format(FORMAT_V17, &current).is_err());
        assert!(state_fits_format(FORMAT_V18, &current).is_ok());
        let current = ready(4).1.save();
        assert!(state_fits_format(FORMAT_V18, &current).is_err());
        assert!(state_fits_format(FORMAT_V19, &current).is_ok());
        assert!(omit_context(&mut saved));
        let restored = Query::restore(saved.clone()).unwrap();
        assert!(restored.meta().compact_supported && restored.meta().context.is_none());
        saved["adapter_version"] = 1.into();
        assert!(Query::restore(saved).is_err());
        let (_, q, id) = begin();
        let mut saved = q.save();
        assert!(!omit_context(&mut saved));
        assert!(q.context.owns_write(&id, Some(1024)));
        assert!(!q.context.owns_write(&id, Some(1025)));
        assert!(
            !q.context
                .owns_write(&Uuid::new_v4().to_string(), Some(1024))
        );
        saved["context"]["pending"] = Value::Null;
        let mut restored = Query::restore(saved).unwrap();
        assert!(
            restored
                .validate(&plan, &PromptRecord::new(q.prompt_ledger()))
                .is_err()
        );
    }

    /// The viewer ID follows the visible operation. Claude receives a
    /// separate private input ID and never any text from the draft.
    fn admitted() -> (LaunchPlan, Query, String) {
        let (plan, mut q) = ready(2);
        assert_eq!(q.meta().context, estimate(40877, 400000));
        let mut out = Effects::observed(30);
        q.input(compact(), 30, &mut out).unwrap();
        let sdk = q.context.command_id().unwrap().to_owned();
        assert!(valid_uuid(&sdk));
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(
            saved_line(&out.outbound[0].bytes).unwrap(),
            json!({"v":2,"op":"compact","session":q.session,"id":sdk,"reply_sequence":0})
        );
        assert_eq!(
            out.events,
            vec![DirectAgentOutput::SessionMetaUpdated(q.meta())]
        );
        assert!(q.meta().compacting() && q.meta().context.is_none());
        assert!(q.turns.active().is_none());
        q.compact_assigned(Some(1024));
        (plan, q, sdk)
    }

    /// The host has now delivered the request and the adapter has
    /// handed it to Claude. Later output can belong to compaction.
    fn begin() -> (LaunchPlan, Query, String) {
        let (plan, mut q, sdk) = admitted();
        step(&mut q, &plan, json!({"type":"compact_started","id":sdk}));
        assert!(q.context.pending.as_ref().unwrap().started);
        (plan, q, sdk)
    }

    /// The SDK assigns a UUID to the boundary itself. In particular,
    /// matching this to the input would reject every real replacement.
    fn boundary(q: &Query) -> Value {
        json!({"type":"event","event":{"type":"system","session_id":q.session,
            "subtype":"compact_boundary","trigger":"manual","uuid":"127a7038-8738-46c5-87fc-a4df0e4795c2"}})
    }

    fn result(q: &Query, id: &str) -> Value {
        json!({"type":"event","event":{"type":"result","session_id":q.session,
            "subtype":"success","is_error":false,"result_index":0,"queued_turn_count":0,
            "local_command":"compact","user_message_uuid":id,"user_message_uuids":[id]}})
    }

    /// A result can arrive without any assistant output. Its only
    /// follow-up is one passive read, and we still have no turn.
    fn reading() -> (LaunchPlan, Query, Value) {
        let (plan, q, id) = begin();
        let mut q = adopt(&plan, &q);
        let event = boundary(&q);
        assert!(step(&mut q, &plan, event).is_empty());
        let mut q = adopt(&plan, &q);
        let event = result(&q, &id);
        let out = step(&mut q, &plan, event);
        assert!(out.events.is_empty() && q.meta().compacting());
        assert_eq!(out.outbound.len(), 1);
        let read = saved_line(&out.outbound[0].bytes).unwrap();
        assert_eq!(read, json!({"v":2,"op":"summary","id":read["id"]}));
        assert_ne!(read["id"], id);
        let q = adopt(&plan, &q);
        (
            plan,
            q,
            json!({"type":"summary","id":read["id"],"model":"m","totalTokens":8743,"rawMaxTokens":400000}),
        )
    }

    /// The measured sample and completion must arrive together. Another
    /// result must use the next index even without an intervening turn.
    #[farhelm_testtrace::test]
    fn compact_summary_and_literal_followup() {
        let (plan, mut q, answer) = reading();
        let out = step(&mut q, &plan, answer.clone());
        assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Succeeded);
        let usage = q.meta().context.unwrap();
        assert_eq!(
            (usage.used, usage.size, usage.source),
            (8743, 400000, ContextSource::ClaudeEstimate)
        );
        assert_eq!(
            out.events,
            vec![DirectAgentOutput::SessionMetaUpdated(q.meta())]
        );
        assert!(out.outbound.is_empty() && q.available() && q.confirmed);
        let mut q = adopt(&plan, &q);
        let mut literal = send("literal");
        let Input::SendPrompt { text, .. } = &mut literal else {
            unreachable!()
        };
        *text = "/compact".into();
        let mut out = Effects::observed(31);
        q.input(literal, 31, &mut out).unwrap();
        assert!(q.meta().compact.is_none());
        let prompt = saved_line(&out.outbound[0].bytes).unwrap();
        assert_eq!(prompt["op"], "send");
        assert_eq!(prompt["text"], "/compact");
        let ordinary = json!({"type":"event","event":{"type":"result","session_id":q.session,
            "subtype":"success","result_index":1,"queued_turn_count":0,"is_error":false,
            "user_message_uuid":prompt["id"]}});
        let out = step(&mut q, &plan, ordinary);
        assert!(q.confirmed && q.available(), "{:?}", q.failure);
        assert_eq!(out.outbound.len(), 1);
        let read = saved_line(&out.outbound[0].bytes).unwrap();
        assert_eq!(read["op"], "summary");
        assert!(step(&mut q, &plan, answer).is_empty());
        assert_eq!(q.meta().context, Some(usage));
        let mut expired = Query::restore(q.save()).unwrap();
        expired.on_deadline(expired.deadline().unwrap(), &mut Effects::default());
        assert!(expired.available() && expired.meta().context.is_none());
        let reply = json!({"type":"summary","id":read["id"],"model":"m","totalTokens":9900,"rawMaxTokens":400000});
        let mut superseded = Query::restore(q.save()).unwrap();
        superseded
            .input(send("new"), 32, &mut Effects::observed(32))
            .unwrap();
        assert!(step(&mut superseded, &plan, reply.clone()).is_empty());
        assert_eq!(superseded.meta().context, Some(usage));
        step(&mut q, &plan, reply);
        assert_eq!(q.meta().context, estimate(9900, 400000));
    }

    /// A failed measurement must release the editor without guessing
    /// from the previous sample. Neither a late reply nor adoption can
    /// make this sample valid again.
    #[farhelm_testtrace::test]
    fn compact_without_a_current_summary() {
        let (plan, q, answer) = reading();
        for bad in [
            json!({"model":null}),
            json!({"model":""}),
            json!({"totalTokens":-1}),
            json!({"totalTokens":1.5}),
            json!({"totalTokens":400001}),
            json!({"rawMaxTokens":0}),
            json!({"rawMaxTokens":null}),
            json!({"rawMaxTokens":9007199254740992_u64}),
        ] {
            let mut q = adopt(&plan, &q);
            let mut invalid = answer.clone();
            invalid
                .as_object_mut()
                .unwrap()
                .extend(bad.as_object().unwrap().clone());
            step(&mut q, &plan, invalid);
            assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Succeeded);
            assert!(q.available() && q.meta().context.is_none());
        }
        for changed in [true, false] {
            let mut q = adopt(&plan, &q);
            if changed {
                let fallback = json!({"type":"event","event":{"type":"system","session_id":q.session,
                    "subtype":"model_refusal_fallback","fallback_model":"alternate"}});
                step(&mut q, &plan, fallback);
            } else {
                q.on_deadline(q.deadline().unwrap(), &mut Effects::default());
            }
            let mut q = adopt(&plan, &q);
            assert!(step(&mut q, &plan, answer.clone()).is_empty());
            assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Succeeded);
            assert!(q.available() && q.meta().context.is_none());
        }
    }

    /// An autonomous turn can overtake the measurement. The viewer
    /// must learn that history changed, even if the reading never lands.
    #[farhelm_testtrace::test]
    fn autonomous_reply_supersedes_only_the_compact_reading() {
        let (plan, mut q, answer) = reading();
        let stream = json!({"type":"event","event":{"type":"stream_event","session_id":q.session,
            "kind":"message_start","message_id":"reply","uuid":"first"}});
        let out = step(&mut q, &plan, stream);
        let meta = q.meta();
        let op = meta.compact.as_ref().unwrap();
        assert_eq!(op.request_id, "choice");
        assert_eq!(op.status, CompactStatus::Succeeded);
        assert!(meta.context.is_none() && q.turns.active().is_some());
        assert!(
            out.events
                .contains(&DirectAgentOutput::SessionMetaUpdated(meta.clone()))
        );
        let mut q = adopt(&plan, &q);
        assert!(step(&mut q, &plan, answer).is_empty());
        assert_eq!(q.meta(), meta);
    }

    /// Say why Claude gave up when it told us. Otherwise a user at a
    /// limit reads that they can carry on, and the next prompt fails too.
    /// An unknown cause gets no invented one.
    #[farhelm_testtrace::test]
    fn a_failed_compaction_names_the_reason_claude_gave() {
        for (terminal, expected) in [
            (
                "five_hour_line_reached",
                Some("Claude reached a usage limit."),
            ),
            ("hook_stopped", Some("A hook stopped Claude.")),
            ("completed", None),
        ] {
            let (plan, mut q, id) = begin();
            let mut reply = result(&q, &id);
            reply["event"]["is_error"] = true.into();
            reply["event"]["terminal_reason"] = terminal.into();
            let out = step(&mut q, &plan, reply);
            assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Failed);
            let notices: Vec<_> = out
                .events
                .iter()
                .filter_map(|e| match e {
                    DirectAgentOutput::Notice { kind, text } => Some((*kind, text.as_str())),
                    _ => None,
                })
                .collect();
            let expected: Vec<_> = expected
                .map(|t| (NoticeKind::Error, t))
                .into_iter()
                .collect();
            assert_eq!(notices, expected);
        }
    }

    /// A valid-looking result is insufficient without one fresh root
    /// boundary attributable to this operation.
    #[farhelm_testtrace::test]
    fn compact_rejects_unrelated_evidence() {
        let (plan, q, id) = begin();
        for changes in [
            json!({"parent_tool_use_id":"child"}),
            json!({"agent_id":"child"}),
            json!({"isReplay":true}),
            json!({"trigger":"auto"}),
            json!({"uuid":null}),
            json!({"type":"stream_event"}),
            json!({"type":"assistant"}),
        ] {
            let mut q = adopt(&plan, &q);
            let mut frame = boundary(&q);
            frame["event"]
                .as_object_mut()
                .unwrap()
                .extend(changes.as_object().unwrap().clone());
            step(&mut q, &plan, frame);
            let reply = result(&q, &id);
            let out = step(&mut q, &plan, reply);
            assert!(out.outbound.is_empty() && q.turns.active().is_none());
            assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Uncertain);
        }
        for changes in [
            json!({"local_command":"clear"}),
            json!({"origin":"task-notification"}),
            json!({"is_error":true}),
            json!({"subtype":"error_during_execution"}),
            json!({"user_message_uuids":[id,"extra"]}),
            json!({"user_message_uuid":"old"}),
            json!({"isReplay":true}),
            json!({"resume_reason":"resume"}),
        ] {
            let mut q = adopt(&plan, &q);
            let frame = boundary(&q);
            step(&mut q, &plan, frame);
            let mut reply = result(&q, &id);
            reply["event"]
                .as_object_mut()
                .unwrap()
                .extend(changes.as_object().unwrap().clone());
            assert!(step(&mut q, &plan, reply).outbound.is_empty());
            if q.meta().compacting() {
                q.on_deadline(q.deadline().unwrap(), &mut Effects::default());
                assert!(q.failure.is_some());
            }
            assert!(q.meta().context.is_none());
            assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Uncertain);
        }
    }

    /// Replaying the host journal can reveal a complete boundary that
    /// started before the host accepted our write. Even the right root,
    /// trigger and next result don't make it evidence for this command.
    #[farhelm_testtrace::test]
    fn compact_requires_a_single_boundary_after_dispatch() {
        let (plan, q, id) = admitted();
        for before in [true, false] {
            let mut q = adopt(&plan, &q);
            let mut frame = boundary(&q);
            frame["v"] = 2.into();
            if before {
                q.on_line(
                    &serde_json::to_vec(&frame).unwrap(),
                    Some(&[OutboundKind::Compact]),
                    &plan,
                    40,
                    &mut Effects::default(),
                    300,
                );
            }
            step(&mut q, &plan, json!({"type":"compact_started","id":id}));
            if !before {
                step(&mut q, &plan, frame.clone());
                step(&mut q, &plan, frame);
            }
            let mut q = adopt(&plan, &q);
            let reply = result(&q, &id);
            assert!(step(&mut q, &plan, reply).outbound.is_empty());
            assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Uncertain);
        }
    }

    /// A reset can come from outside Farhelm. Neither the old reading
    /// nor its outcome belongs to the new transcript, even on adoption.
    #[farhelm_testtrace::test]
    fn reset_invalidates_the_pending_compact_summary() {
        let (plan, mut q, reply) = reading();
        let reset = json!({"type":"event","event":{"type":"conversation_reset","session_id":q.session,
            "new_conversation_id":Uuid::new_v4().to_string()}});
        assert!(step(&mut q, &plan, reset).fresh_transcript);
        let mut q = adopt(&plan, &q);
        assert!(step(&mut q, &plan, reply).is_empty());
        assert!(q.meta().context.is_none() && q.meta().compact.is_none());
        assert!(!q.meta().compact_supported && q.awaiting_root());
    }

    /// What the strip would name, in its order. Neither part may look like
    /// a live choice.
    fn strip(q: &Query) -> Vec<(ConfigCategory, String)> {
        let options = q.meta().config_options;
        for option in &options {
            assert!(option.choices.is_empty() && option.pending.is_none());
        }
        options
            .into_iter()
            .map(|option| (option.category, option.current))
            .collect()
    }

    /// The model alone, for a session that has no report of an effort.
    fn shown(q: &Query) -> Option<String> {
        let mut options = strip(q);
        assert!(options.len() < 2, "{options:?}");
        let (category, current) = options.pop()?;
        assert!(category == ConfigCategory::Model);
        Some(current)
    }

    /// The user must be able to trust the effort at any moment. Show it as
    /// soon as Claude names one, follow every later report at once, and show
    /// nothing when the last one no longer has to hold: on another model, in
    /// a new conversation, or after losing output. Adoption changes nothing.
    #[farhelm_testtrace::test]
    fn the_strip_follows_every_effort_report() {
        let (plan, mut q) = ready(crate::direct_agent::claude::wire::VERSION);
        let both = |effort: &str| {
            vec![
                (ConfigCategory::Model, "m".to_owned()),
                (ConfigCategory::Effort, effort.to_owned()),
            ]
        };
        let on =
            |model: &str, level: Option<&str>| json!({"type":"effort","model":model,"level":level});
        let report = |level: Option<&str>| on("m", level);
        assert_eq!(shown(&q).as_deref(), Some("m"), "nothing reported yet");
        for level in ["high", "low"] {
            let out = step(&mut q, &plan, report(Some(level)));
            assert_eq!(strip(&q), both(level));
            assert_eq!(
                out.events,
                vec![DirectAgentOutput::SessionMetaUpdated(q.meta())]
            );
            assert!(out.outbound.is_empty());
            q = adopt(&plan, &q);
            assert!(step(&mut q, &plan, report(Some(level))).is_empty());
        }
        for unusable in [None, Some(""), Some("lo\nw")] {
            step(&mut q, &plan, report(Some("low")));
            step(&mut q, &plan, report(unusable));
            assert_eq!(shown(&q).as_deref(), Some("m"), "{unusable:?}");
        }
        step(&mut q, &plan, report(Some("low")));
        step(&mut q, &plan, json!({"type":"effort","level":"high"}));
        assert_eq!(shown(&q).as_deref(), Some("m"), "a level without its model");
        step(&mut q, &plan, report(Some("low")));
        let fallback = json!({"type":"event","event":{"type":"system","session_id":q.session,
            "subtype":"model_refusal_fallback","fallback_model":"alternate"}});
        step(&mut q, &plan, fallback);
        assert_eq!(shown(&q).as_deref(), Some("alternate"));
        step(&mut q, &plan, on("alternate", Some("medium")));
        assert_eq!(
            strip(&q)[0],
            (ConfigCategory::Model, "alternate".to_owned())
        );
        assert_eq!(strip(&q)[1], (ConfigCategory::Effort, "medium".to_owned()));

        let mut lost = adopt(&plan, &q);
        lost.lose_output("lost", &mut Effects::default());
        assert!(strip(&lost).is_empty());
        step(&mut lost, &plan, report(Some("high")));
        assert!(strip(&lost).is_empty());

        // The report can be the first to name another model. Both change at
        // once, and the reading taken on the old one goes with it.
        let (plan, mut moved) = ready(crate::direct_agent::claude::wire::VERSION);
        assert!(moved.meta().context.is_some());
        let out = step(&mut moved, &plan, on("spare", Some("low")));
        assert_eq!(
            strip(&moved)[0],
            (ConfigCategory::Model, "spare".to_owned())
        );
        assert_eq!(strip(&moved)[1], (ConfigCategory::Effort, "low".to_owned()));
        assert!(moved.meta().context.is_none());
        assert_eq!(out.events.len(), 1, "never one without the other");

        let reset = json!({"type":"event","event":{"type":"conversation_reset","session_id":q.session,
            "new_conversation_id":Uuid::new_v4().to_string()}});
        step(&mut q, &plan, reset);
        assert!(strip(&q).is_empty());
    }

    /// The adapter can answer while auto mode still has to be confirmed. The
    /// report must neither count as that confirmation nor get lost, because
    /// the user is about to see the strip for the first time.
    #[farhelm_testtrace::test]
    fn an_effort_reported_during_setup_shows_once_ready() {
        let (plan, mut q) = before_catalog_on(None, crate::direct_agent::claude::wire::VERSION);
        step(&mut q, &plan, catalog());
        step(
            &mut q,
            &plan,
            json!({"type":"effort","model":"m","level":"high"}),
        );
        assert!(!q.available() && strip(&q).is_empty());
        let mut q = adopt(&plan, &q);
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available());
        assert_eq!(strip(&q)[1], (ConfigCategory::Effort, "high".to_owned()));
    }

    /// An older adapter never reports an effort, so saved state that has one
    /// didn't come from it. Show nothing made up, even after an upgrade.
    #[farhelm_testtrace::test]
    fn saved_effort_requires_the_adapter_that_reports_it() {
        for version in [2, 3, 4] {
            let mut saved = ready(version).1.save();
            assert!(saved["context"].get("effort").is_none());
            saved["context"]["effort"] = "high".into();
            let restored = Query::restore(saved);
            assert_eq!(restored.is_ok(), version == 4);
        }
    }

    /// The strip was blank for Claude although every turn names its model.
    /// Follow those reports from the moment the session is ready, through a
    /// fallback, a new transcript and adoption. A subagent's fallback isn't
    /// the session's.
    #[farhelm_testtrace::test]
    fn the_strip_names_the_model_claude_reports() {
        let (plan, q) = ready(crate::direct_agent::claude::wire::VERSION);
        assert_eq!(shown(&q).as_deref(), Some("m"));
        let mut q = adopt(&plan, &q);
        let event = |q: &Query, mut event: Value| {
            event["type"] = "system".into();
            event["session_id"] = q.session.clone().into();
            json!({"type":"event","event":event})
        };
        let fallback = |scope: Value| json!({"subtype":"model_refusal_fallback","fallback_model":"alternate","scope":scope});
        let local = event(&q, fallback("local".into()));
        step(&mut q, &plan, local);
        assert_eq!(shown(&q).as_deref(), Some("m"), "a subagent fell back");
        for scope in [Value::Null, "session".into()] {
            let fell_back = event(&q, fallback(scope));
            let out = step(&mut q, &plan, fell_back);
            assert_eq!(shown(&q).as_deref(), Some("alternate"));
            assert!(
                out.events
                    .contains(&DirectAgentOutput::SessionMetaUpdated(q.meta()))
            );
            q = adopt(&plan, &q);
            assert_eq!(shown(&q).as_deref(), Some("alternate"));
            let init = event(
                &q,
                json!({"subtype":"init","cwd":plan.cwd,"model":"m","permissionMode":"auto"}),
            );
            step(&mut q, &plan, init);
            assert_eq!(shown(&q).as_deref(), Some("m"));
        }
        let reset = json!({"type":"event","event":{"type":"conversation_reset","session_id":q.session,
            "new_conversation_id":Uuid::new_v4().to_string()}});
        step(&mut q, &plan, reset);
        assert!(q.awaiting_root());
        assert_eq!(shown(&q), None, "the new conversation has yet to report");
    }

    /// Claude moves a turn to another model when the first is overloaded and
    /// goes back for the next one. Showing either too long would name a model
    /// that isn't in use. Nothing announces the way back, so take it from the
    /// context reading after the turn, whose counts belong to that model. A
    /// turn that failed or was stopped needs it as much, since the session
    /// can then sit idle under the wrong name for hours.
    #[farhelm_testtrace::test]
    fn the_strip_follows_an_overload_fallback_both_ways() {
        let versions = 2..=crate::direct_agent::claude::wire::VERSION;
        for (version, ending) in
            versions.flat_map(|v| ["finished", "failed", "stopped"].map(|ending| (v, ending)))
        {
            let (plan, mut q) = ready(version);
            let start = json!({"type":"event","event":{"type":"stream_event","session_id":q.session,
                "kind":"message_start","message_id":"reply","uuid":"first"}});
            step(&mut q, &plan, start);
            let switched = json!({"type":"event","event":{"type":"system","session_id":q.session,
                "subtype":"model_fallback","original_model":"m","fallback_model":"spare"}});
            step(&mut q, &plan, switched);
            assert_eq!(shown(&q).as_deref(), Some("spare"));
            assert!(q.meta().context.is_none(), "the old model's reading");
            if ending == "stopped" {
                let turn = q.turns.active().unwrap().turn;
                let stop = Input::Stop {
                    target: StopTarget::Turn { turn },
                };
                q.input(stop, 31, &mut Effects::default()).unwrap();
                let receipt = json!({"type":"interrupt","failed":false,"queued":[]});
                step(&mut q, &plan, receipt);
            }
            let result = json!({"type":"event","event":{"type":"result","session_id":q.session,
                "subtype":"success","is_error":ending == "failed","result_index":0,"queued_turn_count":0}});
            let out = step(&mut q, &plan, result);
            assert_eq!(shown(&q).as_deref(), Some("spare"), "not known to be over");
            assert_eq!(out.outbound.len(), 1, "v{version} {ending}");
            let read = saved_line(&out.outbound[0].bytes).unwrap();
            assert_eq!(read["op"], "summary");
            let mut q = adopt(&plan, &q);
            let answer = json!({"type":"summary","id":read["id"],"model":"m","totalTokens":9900,"rawMaxTokens":400000});
            let effort = json!({"type":"effort","model":"m","level":"high"});
            // The adapter asks Claude for both, so either can come first.
            if version >= 4 {
                let mut q = adopt(&plan, &q);
                step(&mut q, &plan, answer.clone());
                step(&mut q, &plan, effort.clone());
                assert_eq!(strip(&q)[1], (ConfigCategory::Effort, "high".to_owned()));
                assert_eq!(q.meta().context, estimate(9900, 400000));
            }
            if version >= 4 {
                step(&mut q, &plan, effort);
            }
            step(&mut q, &plan, answer);
            assert_eq!(strip(&q)[0], (ConfigCategory::Model, "m".to_owned()));
            assert_eq!(strip(&q).len(), if version >= 4 { 2 } else { 1 });
            assert_eq!(q.meta().context, estimate(9900, 400000));
        }
    }

    /// A v1 session can't notice a fallback, and after a failure the last
    /// report may be wrong by now. Leave out what Farhelm can't stand behind.
    #[farhelm_testtrace::test]
    fn an_unreliable_model_stays_off_the_strip() {
        assert_eq!(shown(&ready(1).1), None);
        let mut q = ready(2).1;
        assert_eq!(shown(&q).as_deref(), Some("m"));
        q.lose_output("lost", &mut Effects::default());
        assert_eq!(shown(&q), None);
    }

    /// Preflight leaves the sample alone. An adapter refusal comes
    /// after acceptance and must resolve only its own SDK command.
    #[farhelm_testtrace::test]
    fn compact_checks_live_support_and_refusal() {
        for version in [1, 2, 3, 4] {
            let (plan, mut q) = ready(version);
            let event = json!({"type":"event","event":{"type":"system","subtype":"commands_changed",
                "session_id":q.session,"compact":version==1,"clear":true}});
            step(&mut q, &plan, event);
            let mut q = adopt(&plan, &q);
            let before = q.meta();
            assert!(!before.compact_supported);
            let mut out = Effects::default();
            assert!(q.input(compact(), 31, &mut out).is_err());
            assert!(out.is_empty());
            assert_eq!(q.meta(), before);
        }
        let (plan, mut q, id) = admitted();
        for input in [compact(), send("blocked"), Input::NewConversation] {
            let mut out = Effects::default();
            assert!(q.input(input, 32, &mut out).is_err());
            assert!(out.is_empty());
        }
        step(
            &mut q,
            &plan,
            json!({"type":"compact_refused","id":"previous"}),
        );
        assert!(q.meta().compacting());
        step(&mut q, &plan, json!({"type":"compact_refused","id":id}));
        assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Failed);
        assert!(q.available() && q.meta().context.is_none());
    }

    /// A streamed root reply can overtake the command on its way to
    /// the adapter. Only its real result releases a waiting prompt.
    #[farhelm_testtrace::test]
    fn a_compact_refusal_cannot_release_a_prompt_mid_reply() {
        let (plan, q, id) = admitted();
        let mut q = adopt(&plan, &q);
        let stream = json!({"type":"event","event":{"type":"stream_event","session_id":q.session,
            "kind":"message_start","message_id":"reply","uuid":"first"}});
        step(&mut q, &plan, stream);
        let turn = q.turns.active().unwrap().turn;
        let mut q = adopt(&plan, &q);
        step(&mut q, &plan, json!({"type":"compact_refused","id":id}));
        assert_eq!(q.turns.active().unwrap().turn, turn);
        assert!(!q.available());
        let mut out = Effects::default();
        q.input(send("later"), 40, &mut out).unwrap();
        assert!(out.outbound.is_empty() && q.queued("later"));
        let result = json!({"type":"event","event":{"type":"result","session_id":q.session,
            "subtype":"success","is_error":false,"result_index":0,"queued_turn_count":0,
            "origin":"task-notification"}});
        let out = step(&mut q, &plan, result);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(saved_line(&out.outbound[0].bytes).unwrap()["op"], "send");
        assert_ne!(q.turns.active().unwrap().turn, turn);
    }

    /// Duplicated assistant messages count for stream position even
    /// though they don't start another turn. Late deltas count for neither.
    #[farhelm_testtrace::test]
    fn compact_uses_the_observed_reply_sequence_after_adoption() {
        let (plan, mut q) = ready(2);
        let assistant = json!({"type":"event","event":{"type":"assistant","session_id":q.session,
            "uuid":"first","message_id":"reply","blocks":[]}});
        step(&mut q, &plan, assistant.clone());
        assert!(q.turns.active().is_some());
        let result = json!({"type":"event","event":{"type":"result","session_id":q.session,
            "subtype":"success","is_error":false,"result_index":0,"queued_turn_count":0}});
        step(&mut q, &plan, result);
        assert!(step(&mut q, &plan, assistant).is_empty());
        let stop = json!({"type":"event","event":{"type":"stream_event","session_id":q.session,
            "kind":"message_stop","uuid":"late"}});
        assert!(step(&mut q, &plan, stop).is_empty());
        let mut q = adopt(&plan, &q);
        assert!(q.available());
        let mut out = Effects::default();
        q.input(compact(), 40, &mut out).unwrap();
        let request = saved_line(&out.outbound[0].bytes).unwrap();
        assert_eq!(request["reply_sequence"], 2);
    }

    /// A background task can open an autonomous root turn. A successful
    /// result should measure its effect, while an interrupted, truncated
    /// or failed one must not leave the previous count on display.
    #[farhelm_testtrace::test]
    fn autonomous_root_turns_refresh_or_retire_the_previous_sample() {
        let (plan, mut q) = ready(2);
        let start = json!({"type":"event","event":{"type":"stream_event","session_id":q.session,
            "kind":"message_start","message_id":"reply","uuid":"first"}});
        step(&mut q, &plan, start);
        assert!(q.turns.active().is_some());
        let finish = json!({"type":"event","event":{"type":"result","session_id":q.session,
            "subtype":"success","is_error":false,"result_index":0,"queued_turn_count":0,
            "origin":"task-notification"}});
        // A result can look successful even after the user interrupted
        // the turn. Its callback must not authorize a passive refresh.
        let mut interrupted = adopt(&plan, &q);
        let turn = interrupted.turns.active().unwrap().turn;
        interrupted
            .input(
                Input::Stop {
                    target: StopTarget::Turn { turn },
                },
                31,
                &mut Effects::default(),
            )
            .unwrap();
        step(
            &mut interrupted,
            &plan,
            json!({"type":"interrupt","failed":false,"queued":[]}),
        );
        assert!(
            step(&mut interrupted, &plan, finish.clone())
                .outbound
                .is_empty()
        );
        assert!(interrupted.available() && interrupted.meta().context.is_none());
        for (field, value) in [
            ("is_error", json!(true)),
            ("stop_reason", json!("max_tokens")),
            ("terminal_reason", json!("aborted_tools")),
        ] {
            let mut q = adopt(&plan, &q);
            let mut failed = finish.clone();
            failed["event"][field] = value;
            let out = step(&mut q, &plan, failed);
            assert!(out.outbound.is_empty() && q.available());
            assert_eq!(q.meta().context, None);
        }
        // A queued prompt gets the outbound slot, so keep the last
        // valid count until the next turn has a chance to replace it.
        let previous = q.meta().context.unwrap();
        let mut queued = adopt(&plan, &q);
        queued
            .input(send("next"), 31, &mut Effects::default())
            .unwrap();
        let out = step(&mut queued, &plan, finish.clone());
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(saved_line(&out.outbound[0].bytes).unwrap()["op"], "send");
        assert_eq!(queued.meta().context, Some(previous));
        let out = step(&mut q, &plan, finish);
        assert!(q.available());
        assert_eq!(out.outbound.len(), 1);
        let read = saved_line(&out.outbound[0].bytes).unwrap();
        assert_eq!(read["op"], "summary");
        assert_eq!(q.meta().context, Some(previous));
        step(
            &mut q,
            &plan,
            json!({"type":"summary","id":read["id"],"model":"m",
            "totalTokens":52000,"rawMaxTokens":400000}),
        );
        assert_eq!(q.meta().context, estimate(52000, 400000));
    }

    /// Suppressed root output should never disappear silently or start
    /// a phantom turn. Warn once even when a new supervisor takes over.
    #[farhelm_testtrace::test]
    fn ambiguous_compact_output_warns_once_across_adoption() {
        let (plan, mut q, id) = begin();
        let stream = json!({"type":"event","event":{"type":"stream_event","session_id":q.session,
            "kind":"message_start","message_id":"reply","uuid":"first"}});
        let out = step(&mut q, &plan, stream.clone());
        assert!(matches!(
            &out.events[..],
            [DirectAgentOutput::Notice {
                kind: farhelm_proto::direct_agent::NoticeKind::Warning,
                ..
            }]
        ));
        let mut q = adopt(&plan, &q);
        assert!(step(&mut q, &plan, stream).is_empty());
        assert!(q.turns.active().is_none());
        let frame = boundary(&q);
        step(&mut q, &plan, frame);
        let reply = result(&q, &id);
        assert!(step(&mut q, &plan, reply).outbound.is_empty());
        assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Uncertain);
    }

    /// Address the operation created by begin(), never a turn number.
    fn stop_choice() -> Input {
        Input::Stop {
            target: StopTarget::Compact {
                request_id: "choice".into(),
            },
        }
    }

    /// The SDK can finish before the host acknowledges the interrupt.
    /// A replacement must still require the original UUID and replay
    /// only the exact targeted write, never a Query-wide interrupt.
    #[farhelm_testtrace::test]
    fn adoption_preserves_the_compact_interrupt_target() {
        use crate::direct_agent::{
            PROTOCOL_CLAUDE, checkpoint, claude::tests::check_assigned, driver::DriverPhase,
            runtime::Core,
        };
        let (plan, q, id) = admitted();
        let mut core = Core::fresh(plan, PROTOCOL_CLAUDE, Box::new(q), vec![]);
        core.on_viewer_input(stop_choice(), 40).unwrap();
        let refused = json!({"v":2,"type":"compact_refused","id":id});
        checkpoint::tests::stdout(&mut core, format!("{refused}\n").as_bytes(), 41);
        assert!(core.assign(2048));
        let (start, bytes) = core.next_unsent().unwrap();
        assert_eq!(
            saved_line(&bytes).unwrap(),
            json!({"v":2,"op":"compact_interrupt","id":id})
        );
        let mut saved = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        assert_eq!(saved.driver["context"]["operation"]["status"], "failed");
        for wrong in [
            json!({"v":2,"op":"interrupt"}),
            json!({"v":2,"op":"compact_interrupt","id":Uuid::new_v4().to_string()}),
        ] {
            saved.intents[0].bytes = format!("{wrong}\n").into_bytes();
            let mut driver = Query::restore(saved.driver.clone()).unwrap();
            assert!(driver.restore_prompts(&mut saved).is_err());
        }
        check_assigned(core, start, bytes, DriverPhase::Ready);
    }

    /// A missed interrupt cannot silently replace the command deadline
    /// with the receipt deadline. Only an explicit second Stop retries it.
    #[farhelm_testtrace::test]
    fn missed_compact_interrupt_preserves_the_command_deadline() {
        let (plan, mut q, id) = begin();
        let deadline = q.deadline();
        assert_eq!(deadline, Some(30 + 30 * 60_000));
        q.input(stop_choice(), 40, &mut Effects::default()).unwrap();
        let receipt_deadline = 40 + INTERRUPT_MS;
        assert_eq!(q.deadline(), Some(receipt_deadline));
        for receipt in [
            Some(json!({"type":"interrupt","failed":true})),
            Some(json!({"type":"interrupt","failed":false,"queued":[id]})),
            None,
        ] {
            let mut q = adopt(&plan, &q);
            if let Some(frame) = receipt {
                assert!(step(&mut q, &plan, frame).outbound.is_empty());
            } else {
                q.on_undelivered(OutboundKind::Cancel, &plan, &mut Effects::default());
            }
            let mut q = adopt(&plan, &q);
            assert_eq!(q.deadline(), deadline);
            let mut out = Effects::default();
            q.on_deadline(receipt_deadline, &mut out);
            assert!(out.is_empty() && q.meta().compacting() && q.failure.is_none());
            let mut retry = adopt(&plan, &q);
            retry
                .input(stop_choice(), receipt_deadline + 1, &mut out)
                .unwrap();
            assert_eq!(out.outbound.len(), 1);
            assert_eq!(
                saved_line(&out.outbound[0].bytes).unwrap(),
                json!({"v":2,"op":"compact_interrupt","id":id})
            );
            let event = boundary(&q);
            step(&mut q, &plan, event);
            let reply = result(&q, &id);
            assert!(step(&mut q, &plan, reply).outbound.is_empty());
            assert!(q.available() && q.meta().context.is_none());
            assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Succeeded);
        }
    }

    /// Stop can reach the adapter after the command is over. The viewer
    /// already has the outcome, so a warning that work may continue would
    /// be false. The same receipt still warns while the command runs.
    #[farhelm_testtrace::test]
    fn a_stop_after_the_result_adds_no_warning() {
        let (plan, q, id) = begin();
        for receipt in [
            json!({"type":"interrupt","failed":true}),
            json!({"type":"interrupt","failed":false}),
        ] {
            for finished in [true, false] {
                let mut q = adopt(&plan, &q);
                q.input(stop_choice(), 40, &mut Effects::default()).unwrap();
                if finished {
                    let frame = boundary(&q);
                    step(&mut q, &plan, frame);
                    let reply = result(&q, &id);
                    step(&mut q, &plan, reply);
                    assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Succeeded);
                }
                let mut q = adopt(&plan, &q);
                let out = step(&mut q, &plan, receipt.clone());
                let warned = out
                    .events
                    .iter()
                    .any(|e| matches!(e, DirectAgentOutput::Notice { .. }));
                assert_eq!(warned, !finished);
                assert_eq!(q.available(), finished);
            }
        }
    }

    /// The interrupt receipt alone says nothing about history. A later
    /// abort can no longer rule out replacement after a manual boundary.
    #[farhelm_testtrace::test]
    fn compact_stop_reconciles_replacement_before_and_after_receipt() {
        let (plan, q, id) = begin();
        let receipt = json!({"type":"interrupt","failed":false,"queued":[]});
        for receipt_first in [true, false] {
            for (replaced, aborted, status) in [
                (false, true, CompactStatus::Stopped),
                (true, true, CompactStatus::Uncertain),
                (true, false, CompactStatus::Succeeded),
            ] {
                let mut q = adopt(&plan, &q);
                if replaced {
                    let frame = boundary(&q);
                    step(&mut q, &plan, frame);
                }
                q.input(stop_choice(), 40, &mut Effects::default()).unwrap();
                if receipt_first {
                    step(&mut q, &plan, receipt.clone());
                    assert!(q.meta().compacting());
                }
                let mut q = adopt(&plan, &q);
                let mut reply = result(&q, &id);
                if aborted {
                    reply["event"]["terminal_reason"] = "aborted_streaming".into();
                    reply["event"]["is_error"] = true.into();
                }
                assert!(step(&mut q, &plan, reply).outbound.is_empty());
                assert_eq!(q.meta().compact.unwrap().status, status);
                assert_eq!(q.available(), receipt_first);
                if !receipt_first {
                    step(&mut q, &plan, receipt.clone());
                }
                assert!(q.available() && q.meta().context.is_none() && q.deadline().is_none());
            }
        }
    }

    /// Stop can race both result and receipt. Neither Stop nor a gap
    /// may retry the command or restore the stale meter.
    #[farhelm_testtrace::test]
    fn compact_stop_and_gap() {
        let (plan, mut q, id) = begin();
        let stop = |request_id: &str| Input::Stop {
            target: StopTarget::Compact {
                request_id: request_id.into(),
            },
        };
        let mut out = Effects::observed(40);
        q.input(stop("old"), 40, &mut out).unwrap();
        assert!(out.is_empty());
        q.input(stop("choice"), 40, &mut out).unwrap();
        q.input(stop("choice"), 40, &mut out).unwrap();
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(
            saved_line(&out.outbound[0].bytes).unwrap(),
            json!({"v":2,"op":"compact_interrupt","id":id})
        );
        let mut lost = adopt(&plan, &q);
        lost.on_gap(&[], &plan, 41, &mut Effects::default());
        let lost = adopt(&plan, &lost);
        assert!(lost.lost_continuity && lost.failure.is_some());
        assert_eq!(
            lost.meta().compact.unwrap().status,
            CompactStatus::Uncertain
        );
        let mut reply = result(&q, &id);
        reply["event"]["terminal_reason"] = "aborted_tools".into();
        reply["event"]["is_error"] = true.into();
        assert!(step(&mut q, &plan, reply).outbound.is_empty());
        assert_eq!(q.meta().compact.unwrap().status, CompactStatus::Stopped);
        let mut stalled = adopt(&plan, &q);
        stalled.on_deadline(stalled.deadline().unwrap(), &mut Effects::default());
        assert!(stalled.failure.is_some() && stalled.deadline().is_none());
        step(
            &mut q,
            &plan,
            json!({"type":"interrupt","failed":false,"queued":[]}),
        );
        assert!(q.available() && q.meta().context.is_none());
    }
}
