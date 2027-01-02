//! The supervisor end of the host's Claude SDK adapter.
mod blocked;
mod clear;
mod compact;
mod forms;
mod input;
pub(crate) mod probe;
mod queue;
mod replies;
mod requests;
mod runtime;
mod setup;
mod tasks;
mod tools;
mod turns;
mod wire;

/// Opaque SDK identifiers recur across hundreds of checkpoint entries.
/// Reject unusable keys rather than truncating two into the same string.
fn valid(id: &str) -> bool {
    !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)
}

/// Only the bound session's top-level replies can speak for a prompt.
/// Claude can attribute child output by tool call, agent, or both.
fn root(event: &serde_json::Value, session: &str) -> bool {
    event["session_id"] == session
        && event["parent_tool_use_id"].is_null()
        && event["agent_id"].is_null()
}

use super::driver::{Effects, OutboundKind};
use super::prompts::QueuedPrompt;
use farhelm_proto::direct_agent::NoticeKind;
use farhelm_proto::direct_agent::permissions::{PermissionEvidence, PermissionRisk};
use replies::Replies;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use setup::Setup;
use std::collections::BTreeSet;
use turns::Turns;
use wire::{Command, Decision, Frame};

const TIMEOUT: &str = "Claude didn't finish starting in time. Check Claude Code and the global Agent SDK installation on the session host.";
const INVALID: &str =
    "Claude sent an unexpected reply. Work may continue. Use Stop to end the session.";
const MISMATCH: &str = "Claude reported a different conversation or folder. Work may continue. Use Stop to end the session.";
const MODE: &str = "Claude no longer confirms auto mode. Farhelm won't send prompts or approvals. Work may continue. Use Stop to end the session.";
const MODEL: &str = "Claude started with a different model. Work may continue. Use Stop to end the session and check the model in the session launcher.";

/// The log is the only trace of an update that Farhelm doesn't know, so
/// keep a name for each kind. The limit stops an agent that invents names
/// from growing the record or the log without end.
const MAX_UNKNOWN_KINDS: usize = 64;

/// One running SDK Query. Adoption resumes the handshake at its
/// outstanding operation. Even the UUID for a fresh start has to
/// survive adoption before the first reply.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
    /// The adapter process stays put across supervisor upgrades.
    adapter_version: u8,
    run_tag: u64,
    cli: String,
    npm_root: String,
    session: String,
    /// A cold resume already has a saved target. Rebuild this from the
    /// launch plan on adoption so a failed startup cannot erase that target.
    #[serde(skip)]
    resuming: bool,
    setup: Setup,
    /// The first init can precede the catalog. Later turns can run
    /// on a fallback model, so retain only the launch observation.
    first_model: Option<String>,
    /// Nothing reads this any more. It said that the conversation already
    /// had its one notice about an unknown update, and every saved format
    /// with a Claude session requires the field.
    noticed_unknown: bool,
    /// Names of the unknown updates already logged. It isn't saved, so a
    /// Query restored from a checkpoint can log a name again.
    #[serde(skip)]
    logged_unknown: BTreeSet<String>,
    clear_available: bool,
    /// Viewers follow setup steps across transcript changes and supervisor
    /// replacement. The SDK command UUID only identifies one Clear.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clear_step: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clearing: Option<clear::Clear>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reset: Option<clear::Reset>,
    turns: Turns,
    #[serde(default, skip_serializing_if = "Replies::is_empty")]
    replies: Replies,
    #[serde(default, skip_serializing_if = "tools::Tools::is_empty")]
    tools: tools::Tools,
    #[serde(default, skip_serializing_if = "requests::Requests::is_empty")]
    requests: requests::Requests,
    #[serde(default, skip_serializing_if = "tasks::Tasks::is_empty")]
    tasks: tasks::Tasks,
    queue: super::prompts::PromptQueue,
    /// A group of prompts is still arriving
    /// (`DirectAgentDriver::gather_prompts`).
    #[serde(skip)]
    gathering: bool,
    /// The runtime reserves this ID before the handshake starts. Once
    /// released, the queue or the turn owns it across adoption.
    initial_id: Option<String>,
    /// A fresh UUID supplied to Open isn't evidence that Claude used it.
    /// Keep reporting the confirmed root across failure. The supervisor
    /// may not have had a tick to save it yet. A reset or a gap retires it.
    confirmed: bool,
    /// Missing output can hide a reset even on a cold resume. Keep the
    /// withdrawal through adoption independently of the first failure.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    lost_continuity: bool,
    yolo_latched: bool,
    /// Earlier checkpoints could set the legacy latch from a child.
    /// Only this separate record proves the root reported bypass.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    root_bypass: bool,
    /// Adoption keeps warnings, but needs fresh evidence to show green.
    #[serde(skip)]
    current_mode: (PermissionEvidence, PermissionRisk),
    failure: Option<String>,
    #[serde(default, skip_serializing_if = "compact::Context::is_empty")]
    context: compact::Context,
}

/// The format check sees field presence before serde fills defaults.
/// A surviving v1 adapter keeps exactly its original vocabulary. Each
/// later version needs the format of the first build that could run it.
pub(super) fn state_fits_format(format: u16, saved: &Value) -> Result<(), String> {
    use super::checkpoint::{FORMAT_V15, FORMAT_V17, FORMAT_V18, FORMAT_V19, FORMAT_V22};
    if format < FORMAT_V15 {
        return Err("Claude requires format 15".into());
    }
    if format < FORMAT_V17 && (saved["adapter_version"] != 1 || saved.get("context").is_some()) {
        return Err("Claude adapter v2 requires format 17".into());
    }
    if format < FORMAT_V18 && saved["adapter_version"].as_u64() > Some(2) {
        return Err("Claude adapter v3 requires format 18".into());
    }
    if format < FORMAT_V19 && saved["adapter_version"].as_u64() > Some(3) {
        return Err("Claude adapter v4 requires format 19".into());
    }
    if format < FORMAT_V22 && saved["adapter_version"].as_u64() > Some(4) {
        return Err("Claude adapter v5 requires format 22".into());
    }
    Ok(())
}

/// Shed counts alone. Even without them, adoption must keep the
/// command, its deadline and the evidence needed to finish it.
pub(super) fn omit_context(saved: &mut Value) -> bool {
    saved
        .get_mut("context")
        .and_then(Value::as_object_mut)
        .and_then(|state| state.remove("usage"))
        .is_some()
}

impl Query {
    /// The host has resolved these paths before handing the initial
    /// checkpoint to the runtime. Don't look them up again on adoption.
    pub(super) fn new(run_tag: u64, installation: probe::Installation) -> Self {
        Self {
            adapter_version: wire::VERSION,
            run_tag,
            cli: installation.cli,
            npm_root: installation.root,
            initial_id: None,
            queue: Default::default(),
            gathering: false,
            session: String::new(),
            resuming: false,
            setup: Setup::NotStarted,
            first_model: None,
            noticed_unknown: false,
            logged_unknown: BTreeSet::new(),
            clear_available: false,
            clear_step: None,
            clearing: None,
            reset: None,
            turns: Turns::default(),
            replies: Replies::default(),
            tools: tools::Tools::default(),
            requests: requests::Requests::default(),
            tasks: tasks::Tasks::default(),
            confirmed: false,
            lost_continuity: false,
            yolo_latched: false,
            root_bypass: false,
            current_mode: Default::default(),
            failure: None,
            context: Default::default(),
        }
    }

    /// Whether the conversation can take a new turn. A failed query
    /// stays closed to input even if a late reply completes setup.
    fn available(&self) -> bool {
        self.can_send() && !self.turns.busy()
    }

    /// Whether Claude can have a prompt at all, whatever it is working on.
    fn can_send(&self) -> bool {
        !self.gathering
            && self.failure.is_none()
            && matches!(self.setup, Setup::Ready { .. })
            && !self.context.running()
            && self.clearing.is_none()
            && !self.awaiting_root()
    }

    fn dispatch(
        &mut self,
        prompts: &[QueuedPrompt],
        now: u64,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if !self.available() {
            return Err("Claude isn't ready for a prompt.");
        }
        self.turns
            .dispatch(self.adapter_version, &self.session, prompts, now, out)?;
        self.context.new_turn();
        Ok(())
    }

    /// Setup and a missing compact result can close the Query. A missed
    /// display read has no such consequence. Waiting for Claude to pick
    /// up a prompt has no deadline at all.
    fn deadline(&self) -> Option<u64> {
        if self.failure.is_some() {
            return None;
        }
        match self.setup {
            Setup::NotStarted => None,
            Setup::Loading { deadline_ms }
            | Setup::Opening { deadline_ms }
            | Setup::CheckingAuto { deadline_ms, .. } => Some(deadline_ms),
            Setup::Ready { .. } if self.releasable() => Some(0),
            Setup::Ready { .. } => self
                .clearing
                .as_ref()
                .and_then(|c| c.deadline)
                .into_iter()
                .chain(self.context.deadline())
                .min(),
        }
    }

    fn expire(&mut self, now: u64, out: &mut Effects) {
        if self.deadline().is_some_and(|at| now >= at) {
            if matches!(self.setup, Setup::Ready { .. }) {
                self.expire_context(now, out);
                if let Some(clear) = &mut self.clearing
                    && clear.deadline.is_some_and(|at| at <= now)
                {
                    if clear.stage == clear::Stage::CheckingAuto {
                        self.close(MODE, true, out);
                        return;
                    }
                    // The SDK may have acted already. Keep the identity for
                    // a late reply and release no further prompts meanwhile.
                    clear.deadline = None;
                    out.withdraw_unsent = true;
                    self.drop_waiting(out);
                    out.notice(NoticeKind::Warning, "Claude hasn't confirmed Clear. Sending and Restart are paused. Work may continue. Use Stop to end the session.".into());
                }
                self.release_waiters(now, out);
            } else {
                self.fail(TIMEOUT, out);
            }
        }
    }

    /// Either journal loss or a skipped result could hide a reset.
    /// A failed startup can still retry its saved destination.
    fn lose_output(&mut self, reason: &'static str, out: &mut Effects) {
        if matches!(self.setup, Setup::Ready { .. }) {
            self.lost_continuity = true;
            self.confirmed = false;
        }
        self.fail(reason, out);
    }

    /// Keep the original error. Further output can still tell us
    /// about risk, but can't reauthorize the session.
    fn fail(&mut self, reason: &'static str, out: &mut Effects) {
        self.close(reason, false, out);
    }

    /// A Guarded conflict requires an interrupt even before a turn
    /// appears. Ordinary setup errors have no such target.
    fn close(&mut self, reason: &'static str, mode_conflict: bool, out: &mut Effects) {
        if self.failure.is_none() {
            self.failure = Some(reason.into());
            self.context.end();
            // Losing output cannot turn a pending Clear into a refusal.
            // Keep the withdrawal across failure and adoption.
            self.initial_id = None;
            self.drop_waiting(out);
            out.withdraw_unsent = true;
            self.replies.finish(out);
            self.tools.end(self.run_tag, out);
            if matches!(self.setup, Setup::Ready { .. }) || !self.tasks.is_empty() {
                self.tasks.lost(&self.requests, out);
            }
            self.requests.end(out);
            self.turns.fail(self.adapter_version, mode_conflict, out);
            out.notice(NoticeKind::Error, reason.into());
        }
    }

    /// Separate setup replies from notifications, which can arrive
    /// even while the SDK is applying the requested mode.
    fn line(&mut self, line: &[u8], plan: &super::driver::LaunchPlan, now: u64, out: &mut Effects) {
        let before = self.meta();
        let Some(frame) = wire::decode(self.adapter_version, line) else {
            self.lose_output(INVALID, out);
            self.publish_meta(before, out);
            return;
        };
        if let Err(reason) = self.accept(frame, plan, now, out) {
            self.fail(reason, out);
        } else if self.failure.is_none() && matches!(self.setup, Setup::Ready { .. }) {
            self.release(plan, now, out);
        }
        self.publish_meta(before, out);
    }

    /// A root report can arrive even after a protocol failure. Keep the
    /// warning then, without reopening the session or granting access.
    fn observe_mode(&mut self, mode: Option<&str>) {
        self.current_mode = match mode {
            Some("bypassPermissions") => {
                self.yolo_latched = true;
                self.root_bypass = true;
                (PermissionEvidence::Reported, PermissionRisk::Unrestricted)
            }
            Some("auto") => (PermissionEvidence::Reported, PermissionRisk::Restricted),
            _ => Default::default(),
        };
    }

    fn accept(
        &mut self,
        frame: Frame,
        plan: &super::driver::LaunchPlan,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if matches!(&frame, Frame::Mode { mode: Some(mode), .. } if mode == "bypassPermissions") {
            self.observe_mode(Some("bypassPermissions"));
        }
        match frame {
            Frame::Event { event } => self.observe(now, Value::from(event), plan, out),
            Frame::Request { id, fields } => self.request(id, fields, &plan.cwd, out),
            Frame::Interrupt { failed, queued } => {
                // A late Stop still has to release the interrupt hold,
                // but a warning that work may continue would be false.
                let missed = (failed || queued.is_none()) && self.context.interrupt_came_late();
                self.context.interrupt_settled(failed, queued.as_deref());
                if missed {
                    self.turns.receipt(false, Some(&[]), out)
                } else {
                    self.turns.receipt(failed, queued.as_deref(), out)
                }
            }
            _ if self.failure.is_some() => Ok(()),
            // No request is waiting for this. It can come between any two
            // setup replies and says nothing about them.
            Frame::Effort { model, level } => {
                self.context.effort(model, level);
                Ok(())
            }
            // An explicit conflict calls for containment before the first
            // turn too. A refusal without a report remains a setup error.
            Frame::Mode {
                mode: Some(mode), ..
            } if matches!(self.setup, Setup::CheckingAuto { .. }) && mode != "auto" => {
                self.close(MODE, true, out);
                Ok(())
            }
            Frame::Mode { mode, refused } if self.checking_auto() => {
                if refused || mode.as_deref() != Some("auto") {
                    self.close(MODE, true, out);
                } else {
                    self.clearing = None;
                    self.current_mode = (PermissionEvidence::Accepted, PermissionRisk::Restricted);
                }
                Ok(())
            }
            Frame::Loaded { .. }
            | Frame::LoadFailed { .. }
            | Frame::OpenFailed { .. }
            | Frame::Catalog { .. }
            | Frame::Mode { .. } => {
                if let Frame::Catalog {
                    clear,
                    active,
                    summary,
                    compact,
                    counts,
                    ..
                } = &frame
                {
                    // Reject before advance can stage an auto request.
                    if self.first_model.is_some() && &self.first_model != active {
                        return Err(MODEL);
                    }
                    self.clear_available = *clear;
                    if self.adapter_version >= 2 {
                        self.context
                            .catalog(*summary, *compact, active.as_deref(), counts);
                    }
                }
                let mode_receipt = matches!(frame, Frame::Mode { .. });
                self.setup = self.setup.clone().advance(
                    self.adapter_version,
                    frame,
                    plan,
                    &self.cli,
                    &self.session,
                    now,
                    out,
                )?;
                if mode_receipt {
                    self.current_mode = (PermissionEvidence::Accepted, PermissionRisk::Restricted);
                }
                Ok(())
            }
            Frame::Withdraw { id } => {
                if !setup::valid_uuid(&id) {
                    return Err(INVALID);
                }
                self.requests.withdraw(&id, &self.tasks, out);
                Ok(())
            }
            Frame::Reply {
                id,
                found,
                behavior,
            } => self.requests.receipt(&id, found, behavior.as_deref(), out),
            // The adapter closes on a collision. An ordinary refusal
            // affects just one callback and leaves the Query usable.
            Frame::Refused { reason, .. } if reason == "collision" => Err(
                "Claude reused a pending request ID. Farhelm stopped the conversation because it couldn't tell which request an answer would reach.",
            ),
            Frame::Refused { .. } => {
                out.notice(
                    NoticeKind::Warning,
                    "Claude couldn't forward a request for approval.".into(),
                );
                Ok(())
            }
            Frame::CompactRefused { id } => {
                self.context.refused(&id);
                Ok(())
            }
            Frame::CompactStarted { id } => self.context.started(&id),
            Frame::Summary { id, model, counts } => {
                self.context.answer(&id, model.as_deref(), &counts);
                Ok(())
            }
            Frame::ClearRefused { id } => {
                if !self.awaiting_root()
                    && self
                        .clearing
                        .as_ref()
                        .is_some_and(|c| c.id == id && c.stage == clear::Stage::Requested)
                {
                    self.clear_refused(out);
                }
                Ok(())
            }
        }
    }

    /// Check once both answers have arrived, in either order. Also
    /// check a saved pair before replaying a replacement supervisor's input.
    fn check_model(&self, first: &str) -> Result<(), &'static str> {
        if first.is_empty() || first.len() > 256 || first.chars().any(char::is_control) {
            return Err(MODEL);
        }
        match &self.setup {
            Setup::Opening { .. } => {}
            Setup::Ready { model } | Setup::CheckingAuto { model, .. } if model == first => {}
            _ => return Err(MODEL),
        }
        Ok(())
    }

    /// Init repeats on each turn. Check the launch choices on the
    /// first one and permissions throughout. A child can't confirm a root.
    fn observe(
        &mut self,
        now: u64,
        event: Value,
        plan: &super::driver::LaunchPlan,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        let kind = event["type"].as_str().ok_or(INVALID)?;
        if kind == "result"
            && let Err(reason) = self.turns.inputs.count_result(&event)
        {
            // An intact journal can still skip a Claude result. In that case
            // there's no journal gap notice, and close reports only the first
            // failure. Explain the loss of Restart once, even across adoption.
            if self.failure.is_some()
                && !self.lost_continuity
                && matches!(self.setup, Setup::Ready { .. })
            {
                out.notice(NoticeKind::Error, reason.into());
            }
            self.lose_output(reason, out);
            return Ok(());
        }
        let system = kind == "system";
        let mode = event.get("permissionMode");
        let child = !event["parent_tool_use_id"].is_null() || !event["agent_id"].is_null();
        // Mirror observeRoot in the adapter, from v2 on, before any filtering.
        // The stream position counts duplicates and spans resets.
        if self.adapter_version >= 2
            && !child
            && (kind == "assistant" || kind == "stream_event" && event["kind"] == "message_start")
        {
            self.context.reply_sequence =
                self.context.reply_sequence.checked_add(1).ok_or(INVALID)?;
        }
        // A late reset retires the old transcript and Restart target even
        // after failure. Keep the failure so no later init can resume input.
        if kind == "conversation_reset" {
            return self.reset_root(&event, now, out);
        }
        if self.failure.is_some() {
            // One adapter drains one Query. A gap can swallow the reset
            // that changed its session ID. A top-level bypass report
            // still warrants a warning for this run (R-FFRWB). It says
            // nothing about which session is safe to resume.
            if system
                && !child
                && mode.and_then(Value::as_str) == Some("bypassPermissions")
                && event["session_id"].as_str().is_some_and(setup::valid_uuid)
                && (event["session_id"] == self.session
                    || event["cwd"] == plan.cwd
                    || (event["subtype"] != "init" && event["cwd"].is_null()))
            {
                self.observe_mode(Some("bypassPermissions"));
            }
            return Ok(());
        }
        if system && mode.is_some() && !self.session.is_empty() && root(&event, &self.session) {
            self.observe_mode(mode.and_then(Value::as_str));
        }
        if kind == "result" && !event["startup_failure_reason"].is_null() {
            return self.turns.observe(&event, &self.session, out).map(|_| ());
        }
        if !child && self.after_reset(&event, plan, now, out)? {
            return Ok(());
        }
        if !child
            && event
                .get("session_id")
                .is_some_and(|v| v != self.session.as_str())
        {
            return Err(MISMATCH);
        }
        // A user envelope may omit the session, but then we can't
        // safely attribute any tool results it contains.
        let answers_tool = kind == "user"
            && event["blocks"]
                .as_array()
                .is_some_and(|blocks| blocks.iter().any(|b| b["type"] == "tool_result"));
        if !child
            && (system || answers_tool || matches!(kind, "result" | "assistant" | "stream_event"))
            && event["session_id"].is_null()
        {
            return Err(INVALID);
        }
        // Claude reports command_lifecycle for every prompt that carries a
        // UUID, and Farhelm's all do. The SDK forwards these last three
        // but leaves them out of its message union, so they don't show up
        // when comparing that with what the adapter handles.
        if kind == "unknown"
            && self.logged_unknown.len() < MAX_UNKNOWN_KINDS
            && !matches!(
                event["name"].as_str(),
                Some(
                    "rate_limit_event"
                        | "tool_use_summary"
                        | "auth_status"
                        | "prompt_suggestion"
                        | "command_lifecycle"
                        | "active_goal"
                        | "autocompact_state"
                )
            )
        {
            // Leave the conversation alone. Claude Code can start sending
            // a new kind at any time, the user can't act on it, and the
            // one notice known to have appeared was for bookkeeping. The
            // adapter forwards only a short lowercase identifier.
            let name = event["name"].as_str().unwrap_or("unknown");
            if self.logged_unknown.insert(name.into()) {
                tracing::warn!(name, "Unhandled Claude update");
            }
        }
        if system && root(&event, &self.session) {
            let init = event["subtype"] == "init";
            if plan.guarded
                && (init || mode.is_some())
                && mode.and_then(Value::as_str) != Some("auto")
            {
                self.close(MODE, true, out);
                return Ok(());
            }
            if init && self.first_model.is_none() {
                if event["cwd"] != plan.cwd {
                    return Err(MISMATCH);
                }
                let model = event["model"].as_str().ok_or(MODEL)?;
                self.check_model(model)?;
                self.first_model = Some(model.into());
            } else if event["subtype"] == "commands_changed" {
                self.clear_available = event["clear"].as_bool().ok_or(INVALID)?;
            }
            if self.adapter_version >= 2 {
                self.context.system(&event);
            }
        }
        // Claude can report a child's retry on the root tool call.
        // There's no run ID to tie it to a particular interval, and
        // the root may still be streaming an unrelated answer.
        if kind == "tool_progress"
            && event["session_id"] == self.session
            // A child notice with no usable ID can be dropped. Unlike
            // a root retry, it can't invalidate a partial answer.
            && event["uuid"].as_str().is_some_and(valid)
            && event["subagent_retry"]["agent_id"]
                .as_str()
                .is_some_and(valid)
        {
            if self.replies.remember(&event)? {
                out.notice(
                    NoticeKind::Info,
                    "A Claude subagent is retrying a request.".into(),
                );
            }
            return Ok(());
        }
        // A replayed assistant message after a result mustn't start
        // another autonomous turn. Emit new text after its turn clock.
        let root = root(&event, &self.session);
        if self.adapter_version >= 2 && root && self.compact_event(&event, now, out)? {
            return Ok(());
        }
        if root && !self.replies.accept(&event)? {
            return Ok(());
        }
        // Keep a warning about an unfinished preview inside its turn.
        if root && kind == "result" {
            self.replies.finish(out);
        }
        if root {
            self.note_reads(&event, out)?;
        }
        let was_idle = self.turns.active().is_none();
        let interrupted = self.turns.interrupted();
        let matched = self.turns.observe(&event, &self.session, out)?;
        self.confirmed |= matched;
        if was_idle && self.turns.active().is_some() {
            self.context.new_turn();
        }
        self.carry_on(out);
        // Claude can start a root turn itself. Only a result that
        // actually closed the root can refresh or retire its reading.
        if root && kind == "result" && !was_idle && self.turns.active().is_none() {
            self.after_root_result(&event, interrupted, now, out);
        }
        if root {
            if system {
                self.tasks
                    .observe_with_tools(&event, &self.tools, &self.requests, out)?;
                self.tool_can_move(&event, out);
            }
            self.replies.observe(self.run_tag, &event, out)?;
            self.tools.observe(self.run_tag, &event, out)?;
            if kind == "user" || (system && event["subtype"] == "task_notification") {
                self.tools.settle(self.run_tag, &self.tasks, out);
            }
            if matches!(kind, "assistant" | "system" | "user" | "result") {
                self.retire_requests(out);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::direct_agent::driver::DirectAgentDriver;
    use crate::direct_agent::{
        PROTOCOL_CLAUDE,
        checkpoint::{self, tests::fixture_plan},
        driver::{DriverPhase, LaunchPlan},
        runtime::Core,
    };
    use farhelm_proto::direct_agent::{DirectAgentInput as Input, IfWaiting, StopTarget};
    use serde_json::json;

    /// Identical text deliberately leaves the ID as the only way to
    /// distinguish these messages from each other and the launch prompt.
    pub(super) fn send(id: &str) -> Input {
        Input::SendPrompt {
            synthetic: false,
            text: "same".into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: id.into(),
            intent: Default::default(),
            steer_turn: None,
        }
    }

    /// Keep these paths stable across runs of the fixture writer.
    pub(in crate::direct_agent) fn installation() -> probe::Installation {
        probe::Installation {
            cli: "/bin/claude".into(),
            root: "/global".into(),
        }
    }

    /// The service's login wrapper can select different programs from
    /// the supervisor's PATH. Restore the runtime before Load and
    /// inspect both writes to catch a second lookup or swapped paths.
    pub(crate) fn check_probed_start(blob: &[u8], root: &str, cli: &str) {
        use crate::direct_agent::restore_driver;
        use farhelm_proto::AgentKind;
        let kind = AgentKind::ClaudeDirect;
        let saved = checkpoint::decode(blob).unwrap();
        let (driver, protocol) =
            restore_driver(kind, &saved.protocol, saved.driver.clone()).unwrap();
        let mut next = Core::restore(saved, 0, driver, protocol).unwrap();
        assert!(next.begin(10));
        assert!(next.assign(0));
        let (start, bytes) = next.next_unsent().unwrap();
        let load: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(load["op"], "load");
        assert_eq!(load["root"], root);
        next.mark_sent(start);
        checkpoint::tests::stdout(
            &mut next,
            b"{\"v\":5,\"type\":\"loaded\",\"version\":\"0.3.354\"}\n",
            20,
        );
        assert!(next.assign(bytes.len() as u64));
        let (_, bytes) = next.next_unsent().unwrap();
        let open: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(open["op"], "open");
        assert_eq!(open["cli"], cli);
    }

    /// A launch missing its probe must fail before spawning. A probe
    /// for another launch can't select Claude for a different agent.
    #[farhelm_testtrace::test]
    fn readiness_must_match_the_launch_kind() {
        use crate::direct_agent::initial_checkpoint;
        use farhelm_proto::AgentKind;
        assert!(
            initial_checkpoint(AgentKind::ClaudeDirect, None, fixture_plan(), vec![], 1).is_none()
        );
        for kind in [
            AgentKind::CodexDirect,
            AgentKind::AntigravityAcp,
            AgentKind::Claude,
        ] {
            assert!(
                initial_checkpoint(kind, Some(installation()), fixture_plan(), vec![], 1).is_none()
            );
        }
    }

    /// The initial checkpoint has no journal entry to cross-check.
    /// Neither path may point into a `node_modules` in the session's folder
    /// or a parent on adoption.
    #[farhelm_testtrace::test]
    fn adoption_checks_installation_before_load() {
        let mut core = launch_core(None, false);
        let saved = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        assert!(saved.intents.is_empty());
        Query::restore(saved.driver.clone())
            .unwrap()
            .restore_prompts(&mut saved.clone())
            .unwrap();
        for field in ["cli", "npm_root"] {
            let mut changed = saved.clone();
            changed.driver[field] = format!("{}/node_modules/tool", saved.plan.cwd).into();
            let mut driver = Query::restore(changed.driver.clone()).unwrap();
            assert!(driver.restore_prompts(&mut changed).is_err(), "{field}");
        }
    }

    /// A session in home or above it runs tools installed below its own
    /// folder. A supervisor update must take such a session over. Refusing
    /// those paths here would strand an agent that started normally.
    #[farhelm_testtrace::test]
    fn adoption_accepts_tools_below_home() {
        for cwd in ["/home/user", "/home", "/"] {
            let mut core = launch_core(None, false);
            let mut saved =
                checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
            saved.plan.cwd = cwd.into();
            saved.driver["cli"] = "/home/user/.local/bin/claude".into();
            saved.driver["npm_root"] = "/home/user/.npm-global/lib/node_modules".into();
            Query::restore(saved.driver.clone())
                .unwrap()
                .restore_prompts(&mut saved)
                .unwrap_or_else(|error| panic!("{cwd}: {error}"));
        }
    }

    /// A new conversation starts with a launch prompt. A resume
    /// must never replay one, even before the first checkpoint.
    fn launch_core(resume: Option<&str>, synthetic_prompt: bool) -> Core {
        let plan = LaunchPlan {
            synthetic_prompt,
            conversation: resume.map(String::from),
            restart: resume.is_some(),
            initial_prompt: resume.is_none().then(|| "fix the build".into()),
            ..fixture_plan()
        };
        let mut driver = Query::new(1, installation());
        // Keep exercising an adapter that predates Compact through the original fixtures.
        driver.adapter_version = 1;
        Core::fresh(plan, PROTOCOL_CLAUDE, Box::new(driver), vec![])
    }

    /// Pin both sides of session selection. A fresh start has no
    /// UUID yet. A resume has a stable target even in the pending
    /// write, so the fixture needs no substitution of random IDs.
    /// Continue that same resume into a turn with a root question
    /// and a child approval waiting at the same time.
    pub(in crate::direct_agent) fn fixtures() -> [(&'static str, Vec<u8>); 3] {
        let mut initial = launch_core(None, false);
        let session = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
        let (mut opening, offset, _) = assigned_open(Some(session));
        let opening_blob = checkpoint::encode(opening.checkpoint_body());
        [
            (
                "claude-initial",
                checkpoint::encode(initial.checkpoint_body()),
            ),
            ("claude-opening", opening_blob),
            ("claude-active", active_checkpoint(opening, offset, session)),
        ]
    }

    /// Adapters from v2 on report context and take Compact, so the frozen
    /// v1 states above can't hold either. From v4 on they report the effort
    /// too. Pin for each a ready session with its reading, then a command
    /// whose result the supervisor missed. The command's UUID is random.
    /// Substitute a fixed one everywhere the driver kept it, or the
    /// comparison could never pass.
    pub(in crate::direct_agent) fn compact_fixtures(version: u8) -> [Vec<u8>; 2] {
        use checkpoint::tests::stdout;
        let session = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
        let plan = LaunchPlan {
            conversation: Some(session.into()),
            restart: true,
            initial_prompt: None,
            ..fixture_plan()
        };
        let cwd = plan.cwd.clone();
        let mut driver = Query::new(1, installation());
        driver.adapter_version = version;
        let mut core = Core::fresh(plan, PROTOCOL_CLAUDE, Box::new(driver), vec![]);
        let mut offset = 0;
        let mut written = |core: &mut Core, op: &str| {
            assert!(core.assign(offset));
            let (start, bytes) = core.next_unsent().unwrap();
            offset = start + bytes.len() as u64;
            core.acknowledged(offset, agent_host::protocol::InputOutcome::Written);
            let sent: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!((&sent["v"], &sent["op"]), (&json!(version), &json!(op)));
            sent
        };
        let reply = |core: &mut Core, mut frame: Value, now: u64| {
            frame["v"] = json!(version);
            stdout(core, format!("{frame}\n").as_bytes(), now);
        };
        assert!(core.begin(10));
        written(&mut core, "load");
        let loaded = json!({"type":"loaded","version":"0.3.354","session":session,"cwd":cwd});
        reply(&mut core, loaded, 20);
        written(&mut core, "open");
        let mut offered = catalog();
        offered["compact"] = json!(true);
        offered["summary"] = json!(true);
        offered["totalTokens"] = json!(40877);
        offered["rawMaxTokens"] = json!(400000);
        reply(&mut core, offered, 20);
        if version >= 4 {
            reply(
                &mut core,
                json!({"type":"effort","model":"m","level":"high"}),
                20,
            );
        }
        written(&mut core, "auto");
        reply(
            &mut core,
            json!({"type":"mode","mode":"auto","refused":false}),
            20,
        );
        assert_eq!(core.status().phase, DriverPhase::Ready);
        let ready = checkpoint::encode(core.checkpoint_body());

        crate::direct_agent::runtime::tests::codex::request_fixture_compact(&mut core);
        let sent = written(&mut core, "compact");
        let id = sent["id"].as_str().unwrap();
        reply(&mut core, json!({"type":"compact_started","id":id}), 1100);
        reply(
            &mut core,
            json!({"type":"event","event":{"type":"system","session_id":session,
                "subtype":"compact_boundary","trigger":"manual",
                "uuid":"127a7038-8738-46c5-87fc-a4df0e4795c2"}}),
            1100,
        );
        let mut body = core.checkpoint_body();
        assert!(body.runtime.intents.is_empty());
        assert_eq!(body.driver["context"]["pending"]["boundary"], true);
        let fixed = "5f0c1c5e-6a51-4a0e-9d0b-2f6f0a4b7c31";
        let saved = body.driver.to_string().replace(id, fixed);
        body.driver = serde_json::from_str(&saved).unwrap();
        [ready, checkpoint::encode(body)]
    }

    /// Two messages in one unwritten command. Its random UUID gets a
    /// fixed stand-in of the same length everywhere, as in
    /// [`compact_fixtures`].
    pub(in crate::direct_agent) fn together_fixture() -> Vec<u8> {
        let [ready, _] = compact_fixtures(4);
        let saved = checkpoint::decode(&ready).unwrap();
        let (driver, protocol) = crate::direct_agent::restore_driver(
            farhelm_proto::AgentKind::ClaudeDirect,
            &saved.protocol,
            saved.driver.clone(),
        )
        .unwrap();
        let mut core = Core::restore(saved, 0, driver, protocol).unwrap();
        core.take_group([send("one"), send("two")], 1200);
        assert!(core.assign(4096));
        let mut body = core.checkpoint_body();
        let [intent] = body.runtime.intents.as_mut_slice() else {
            panic!("expected one message")
        };
        assert_eq!(intent.joined, ["two"]);
        let fixed = "5f0c1c5e-6a51-4a0e-9d0b-2f6f0a4b7c31";
        let id = intent.client_user_message_id.replace(fixed.into()).unwrap();
        let (_, bytes) = core.next_unsent().unwrap();
        let bytes = String::from_utf8(bytes).unwrap().replace(&id, fixed);
        intent.bytes = checkpoint::base64(bytes.as_bytes());
        let saved = body.driver.to_string().replace(&id, fixed);
        body.driver = serde_json::from_str(&saved).unwrap();
        checkpoint::encode(body)
    }

    /// A turn with a command running that Claude started for "one" and went
    /// on past to read "two". It hasn't read "three", and "four" waits for
    /// the next turn. Everything is written. The random UUIDs get fixed
    /// stand-ins as in [`compact_fixtures`].
    pub(in crate::direct_agent) fn steered_fixture() -> Vec<u8> {
        use checkpoint::tests::stdout;
        let [ready, _] = compact_fixtures(wire::STEERS);
        let saved = checkpoint::decode(&ready).unwrap();
        let (driver, protocol) = crate::direct_agent::restore_driver(
            farhelm_proto::AgentKind::ClaudeDirect,
            &saved.protocol,
            saved.driver.clone(),
        )
        .unwrap();
        let mut core = Core::restore(saved, 0, driver, protocol).unwrap();
        let mut offset = 4096;
        let mut messages = Vec::new();
        let mut write = |core: &mut Core| {
            core.assign(offset);
            while let Some((start, bytes)) = core.next_unsent() {
                core.mark_sent(start);
                offset = start + bytes.len() as u64;
                core.acknowledged(offset, agent_host::protocol::InputOutcome::Written);
                let sent: Value = serde_json::from_slice(&bytes).unwrap();
                if sent["op"] == "send" {
                    messages.push(sent["id"].as_str().unwrap().to_owned());
                }
            }
            messages.last().cloned()
        };
        let event = |core: &mut Core, mut event: Value| {
            event["session_id"] = "019435b7-ae5c-7be2-b081-dc2e37731aa7".into();
            let frame = json!({"v":wire::STEERS,"type":"event","event":event});
            stdout(core, format!("{frame}\n").as_bytes(), 1300);
        };
        core.on_input(send("one"), 1200).unwrap();
        let one = write(&mut core).unwrap();
        event(
            &mut core,
            json!({"type":"assistant","uuid":"a","message_id":"m","user_message_uuid":one,
                "blocks":[{"type":"tool_use","name":"Bash","id":"tool","input":{"command":"make"}}]}),
        );
        core.on_input(send("two"), 1310).unwrap();
        let two = write(&mut core).unwrap();
        event(
            &mut core,
            json!({"type":"user","uuid":two,"isReplay":true,"blocks":[]}),
        );
        core.on_input(send("three"), 1320).unwrap();
        write(&mut core);
        let mut four = send("four");
        let Input::SendPrompt { intent, .. } = &mut four else {
            unreachable!()
        };
        *intent = farhelm_proto::direct_agent::PromptIntent::Queue;
        core.on_input(four, 1330).unwrap();

        let mut body = core.checkpoint_body();
        assert!(body.runtime.intents.is_empty());
        let open = &body.driver["turns"]["open"];
        assert_eq!(open["steered"], json!(["two"]));
        assert_eq!(
            body.driver["turns"]["inputs"]["unread"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let mut saved = body.driver.to_string();
        for (n, id) in messages.iter().enumerate() {
            saved = saved.replace(id, &format!("5f0c1c5e-6a51-4a0e-9d0b-2f6f0a4b7c3{n}"));
        }
        body.driver = serde_json::from_str(&saved).unwrap();
        checkpoint::encode(body)
    }

    /// A replacement supervisor has to keep the live callbacks distinct
    /// even when a child uses the same tool ID as the root question.
    /// Use a spontaneous turn so no random prompt UUID enters the blob.
    fn active_checkpoint(mut core: Core, offset: u64, session: &str) -> Vec<u8> {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;

        core.on_input(
            Input::Stop {
                target: StopTarget::Queued {
                    prompt_id: "later".into(),
                },
            },
            20,
        )
        .unwrap();
        let end = finish_setup(&mut core, offset);
        core.acknowledged(end, agent_host::protocol::InputOutcome::Written);
        let ask = root_question(1);
        let event = |mut e: Value| {
            e["session_id"] = json!(session);
            json!({"v":1,"type":"event","event":e})
        };
        for frame in [
            event(
                json!({"type":"system","subtype":"task_started","task_type":"local_agent",
                "task_id":"child-2","run_id":"1"}),
            ),
            event(
                json!({"type":"stream_event","kind":"message_start","message_id":"m","uuid":"a"}),
            ),
            event(
                json!({"type":"stream_event","kind":"content_block_start","index":0,
                "text":"part","uuid":"b"}),
            ),
            event(json!({"type":"assistant","uuid":"c","message_id":"m",
                "blocks":[{"type":"tool_use","name":"AskUserQuestion","id":"same","input":ask["input"]}]})),
            ask,
            child_write(2),
        ] {
            checkpoint::tests::stdout(&mut core, format!("{frame}\n").as_bytes(), 30);
        }
        let Event::Snapshot(view) = core.snapshot() else {
            panic!("expected snapshot")
        };
        assert!(view.turn.is_some() && view.queued_prompts.is_empty());
        // The child still has a row, but its approval is holding up the work.
        assert_eq!(view.subagents.background_count, 0);
        assert_eq!(view.subagents.rows.len(), 1);
        assert_eq!(
            view.subagents.rows[0].state,
            farhelm_proto::direct_agent::SubagentState::Waiting
        );
        assert_eq!(view.pending_permissions.len(), 1);
        assert_eq!(view.pending_questions.len(), 1);
        assert!(view.pending_questions[0].tool_call.is_some());
        assert!(core.transcript_events().iter().any(|e| matches!(e,
            Event::AssistantTextDelta { text, .. } if text == "part")));
        checkpoint::encode(core.checkpoint_body())
    }

    /// Stop just before the adapter can create the Query. At this
    /// point the host already has a position for Load and the runtime
    /// has picked the exact session Open must use.
    fn assigned_open(resume: Option<&str>) -> (Core, u64, Vec<u8>) {
        assign_open(resume, false)
    }

    /// Start with the actual sender so the saved plan and every write
    /// agree on the source from the first checkpoint onwards.
    fn assign_open(resume: Option<&str>, synthetic_prompt: bool) -> (Core, u64, Vec<u8>) {
        use checkpoint::tests::stdout;
        let mut core = launch_core(resume, synthetic_prompt);
        let mut loaded = json!({"v":1,"type":"loaded","version":"0.3.354"});
        if let Some(id) = resume {
            loaded["session"] = json!(id);
            loaded["cwd"] = json!(fixture_plan().cwd);
        }
        assert!(core.begin(10));
        core.on_input(send("later"), 11).unwrap();
        assert!(core.assign(0));
        let (start, bytes) = core.next_unsent().unwrap();
        assert_eq!(start, 0);
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["op"],
            "load"
        );
        core.mark_sent(start);
        let offset = bytes.len() as u64;
        stdout(&mut core, format!("{loaded}\n").as_bytes(), 20);
        assert!(core.assign(offset));
        let (start, bytes) = core.next_unsent().unwrap();
        assert_eq!(start, offset);
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["op"],
            "open"
        );
        (core, start, bytes)
    }

    /// Stop with the launch prompt assigned and another prompt waiting.
    /// Keep the setup writes in the journal to exercise delayed receipts.
    fn assigned_launch() -> (Core, u64, Vec<u8>) {
        assigned_prompt(false)
    }

    /// Leave the second prompt human even when another agent started the session.
    fn assigned_prompt(synthetic: bool) -> (Core, u64, Vec<u8>) {
        let (mut core, offset, _) = assign_open(None, synthetic);
        let offset = finish_setup(&mut core, offset);
        assert!(core.assign(offset));
        let (_, bytes) = core.next_unsent().unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["op"],
            "send"
        );
        (core, offset, bytes)
    }

    /// Drive Open through Guarded setup. Leave the host receipts
    /// outstanding so the caller can choose the adoption boundary.
    fn finish_setup(core: &mut Core, mut offset: u64) -> u64 {
        use checkpoint::tests::stdout;
        for (expected, reply) in [
            (
                "open",
                json!({"v":1,"type":"catalog","version":"2.1.354","hooks":true,"clear":false,"active":"m",
                "models":[{"value":"pro","resolvedModel":"m","supportsAutoMode":true,"supportedEffortLevels":["high"]}]}),
            ),
            (
                "auto",
                json!({"v":1,"type":"mode","mode":"auto","refused":false}),
            ),
        ] {
            let (start, bytes) = core.next_unsent().unwrap();
            assert_eq!(start, offset);
            assert_eq!(
                serde_json::from_slice::<Value>(&bytes).unwrap()["op"],
                expected
            );
            core.mark_sent(start);
            offset += bytes.len() as u64;
            assert!(core.next_unsent().is_none());
            stdout(core, format!("{reply}\n").as_bytes(), 20);
            if expected == "open" {
                assert!(core.assign(offset));
            }
        }
        assert_eq!(core.status().phase, DriverPhase::Ready);
        offset
    }

    /// The viewer can write for the new transcript while Guarded setup
    /// finishes. Exercise the runtime's admission check as well as the
    /// driver queue. Adoption must keep both the destination and the wait.
    #[farhelm_testtrace::test]
    fn viewer_prompt_waits_across_clear_and_adoption() {
        use agent_host::protocol::InputOutcome::Written;
        use checkpoint::tests::stdout;
        use farhelm_proto::direct_agent::{DirectAgentOutput::Snapshot, PendingKind};

        let pending = |core: &Core, named: bool| {
            let Snapshot(view) = core.snapshot() else {
                panic!("expected snapshot")
            };
            let change = view.pending.unwrap();
            assert_eq!(
                change.kind,
                PendingKind::Clear {
                    named,
                    can_give_up: false
                }
            );
            change.id
        };
        let event = |core: &mut Core, event: Value| {
            let frame = json!({"v":1,"type":"event","event":event});
            stdout(core, format!("{frame}\n").as_bytes(), 30);
        };
        let old = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
        let new = uuid::Uuid::new_v4().to_string();
        let (mut core, offset, _) = assigned_open(Some(old));
        core.on_input(
            Input::Stop {
                target: StopTarget::Queued {
                    prompt_id: "later".into(),
                },
            },
            20,
        )
        .unwrap();
        let mut end = finish_setup(&mut core, offset);
        core.acknowledged(end, Written);
        event(
            &mut core,
            json!({"type":"system","subtype":"commands_changed","session_id":old,"clear":true}),
        );

        core.on_viewer_input(Input::NewConversation, 30).unwrap();
        let requested = pending(&core, false);
        assert!(core.on_viewer_input(send("early"), 30).is_err());
        assert!(core.assign(end));
        let (start, bytes) = core.next_unsent().unwrap();
        let clear = wire::saved_line(&bytes).unwrap();
        assert_eq!(clear["op"], "clear");
        core.mark_sent(start);
        end += bytes.len() as u64;
        core.acknowledged(end, Written);
        event(
            &mut core,
            json!({"type":"conversation_reset","session_id":old,
            "new_conversation_id":uuid::Uuid::new_v4().to_string(),"user_message_uuid":clear["id"]}),
        );
        let reset = pending(&core, true);
        assert!(reset > requested);
        event(
            &mut core,
            json!({"type":"system","subtype":"init","session_id":new,
            "cwd":fixture_plan().cwd,"model":"m","permissionMode":"auto"}),
        );
        let initialized = pending(&core, true);
        assert!(initialized > reset);
        core.on_viewer_input(send("next"), 30).unwrap();
        assert!(!core.waits_to_send());

        let saved = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        let driver = Query::restore(saved.driver.clone()).unwrap();
        let mut next =
            Core::restore(saved, core.offset(), Box::new(driver), PROTOCOL_CLAUDE).unwrap();
        assert_eq!(pending(&next, true), initialized);
        event(
            &mut next,
            json!({"type":"result","session_id":new,"result_index":0,
            "user_message_uuid":clear["id"],"subtype":"success","is_error":false}),
        );
        assert!(pending(&next, true) > initialized);
        assert!(next.assign(end));
        let (start, bytes) = next.next_unsent().unwrap();
        assert_eq!(wire::saved_line(&bytes).unwrap()["op"], "auto");
        next.mark_sent(start);
        end += bytes.len() as u64;
        next.acknowledged(end, Written);
        assert!(!next.waits_to_send());
        let mode = json!({"v":1,"type":"mode","mode":"auto","refused":false});
        stdout(&mut next, format!("{mode}\n").as_bytes(), 31);
        assert!(next.assign(end));
        let (start, bytes) = next.next_unsent().unwrap();
        let sent = wire::saved_line(&bytes).unwrap();
        assert_eq!(sent["op"], "send");
        assert_eq!(sent["session"], new);
        next.mark_sent(start);
        assert!(!next.waits_to_send());
        let Snapshot(view) = next.snapshot() else {
            panic!("expected snapshot")
        };
        assert!(view.pending.is_none() && view.queued_prompts.is_empty());
    }

    /// An accepted Open may already be running project hooks. Repeating
    /// it could run them twice, even before the first prompt goes out.
    #[farhelm_testtrace::test]
    fn adoption_preserves_the_assigned_open() {
        for resume in [None, Some("019435b7-ae5c-7be2-b081-dc2e37731aa7")] {
            let (core, start, bytes) = assigned_open(resume);
            // Only a fresh Open needs a withdrawal. A replacement that
            // finds a pending resume must preserve the saved target.
            assert_eq!(core.opening_unsaved(), resume.is_none());
            assert_eq!(core.carried_run().unconfirmed, resume.is_none());
            let open: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(open["resume"].as_str(), resume);
            if resume.is_none() {
                assert!(setup::valid_uuid(open["session"].as_str().unwrap()));
            } else {
                assert!(open.get("session").is_none());
            }
            check_assigned(core, start, bytes, DriverPhase::Starting);
        }
    }

    /// The initial prompt must retain its SDK input ID across a
    /// supervisor replacement, even with another prompt waiting.
    #[farhelm_testtrace::test]
    fn adoption_preserves_the_assigned_prompt() {
        for synthetic in [false, true] {
            let (core, start, bytes) = assigned_prompt(synthetic);
            let send: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                send.get("synthetic"),
                synthetic.then_some(json!(true)).as_ref()
            );
            check_assigned(core, start, bytes, DriverPhase::Ready);
        }
    }

    /// Why: Farhelm used to warn in the conversation when Claude hadn't
    /// started after a minute. Claude can be slow for good reasons, so the
    /// viewer now only says that it waits, for as long as it takes.
    ///
    /// Specified: the launch prompt and the one sent during startup went to
    /// Claude in one message, so both are unread from their turn's start. A
    /// prompt behind them waits for the turn from when the host took it.
    /// However long that lasts there is no deadline, notice or resend, also
    /// after an adoption. The first event naming the message's UUID ends it
    /// for both.
    #[farhelm_testtrace::test]
    fn a_slow_pickup_stays_a_quiet_wait() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, WaitsOn};
        let (mut core, start, bytes) = assigned_launch();
        core.mark_sent(start);
        core.acknowledged(
            start + bytes.len() as u64,
            agent_host::protocol::InputOutcome::Written,
        );
        let sent: Value = serde_json::from_slice(&bytes).unwrap();
        core.on_input(send("behind"), 40).unwrap();
        core.take_fresh();
        for adopt in [false, true] {
            if adopt {
                let saved =
                    checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
                let driver = Query::restore(saved.driver.clone()).unwrap();
                core =
                    Core::restore(saved, core.offset(), Box::new(driver), PROTOCOL_CLAUDE).unwrap();
            }
            let Event::Snapshot(view) = core.snapshot() else {
                panic!("expected a snapshot")
            };
            assert_eq!(view.unread_prompts.len(), 2);
            for unread in &view.unread_prompts {
                assert!(unread.reports_reads);
                assert_eq!(unread.since_ms, Some(view.turn.unwrap().started_at_ms));
            }
            let wait = view.queued_prompts[0].wait.unwrap();
            assert_eq!((wait.on, wait.since_ms), (WaitsOn::TurnEnd, Some(40)));
            assert_eq!(core.driver_deadline_ms(), None);
            core.settle_driver_deadline(3_600_000);
            assert!(
                !core
                    .take_fresh()
                    .iter()
                    .any(|e| matches!(e, Event::Notice { .. }))
            );
            assert!(core.next_unsent().is_none());
        }
        let session = sent["session"].as_str().expect("a session");
        let frame = json!({"v":1,"type":"event","event":{"type":"stream_event",
            "kind":"message_start","message_id":"m","uuid":"a","session_id":session,
            "parent_tool_use_id":null,"user_message_uuid":sent["id"]}});
        checkpoint::tests::stdout(&mut core, format!("{frame}\n").as_bytes(), 3_600_100);
        let Event::Snapshot(view) = core.snapshot() else {
            panic!("expected a snapshot")
        };
        assert!(view.unread_prompts.is_empty());
        assert!(
            core.take_fresh()
                .iter()
                .any(|e| matches!(e, Event::UnreadUpdated { prompts } if prompts.is_empty()))
        );
    }

    /// The line only helps where the user looks for it, right under the
    /// prompt that went nowhere, and a blocked prompt must not hold up the
    /// next one. Go through the runtime, since results pass several other
    /// checks before the turn ends.
    ///
    /// Specified: the conversation has the prompt, its turn, the warning
    /// and the blocked end in this order. Nothing is unread and no turn is
    /// open after it, unless a message waited. That one then starts.
    #[farhelm_testtrace::test]
    fn a_blocked_prompt_is_recorded_in_order_and_frees_the_queue() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, NoticeKind, StopReason};
        for follows in [false, true] {
            let mut core = ready_for_compact();
            core.on_viewer_input(send("one"), 30).unwrap();
            if follows {
                core.on_viewer_input(send("two"), 31).unwrap();
            }
            assert!(core.assign(1024));
            let (start, bytes) = core.next_unsent().unwrap();
            let written = start + bytes.len() as u64;
            core.mark_sent(start);
            core.acknowledged(written, agent_host::protocol::InputOutcome::Written);
            let sent: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                (&sent["v"], &sent["op"]),
                (&json!(wire::VERSION), &json!("send"))
            );
            let result = json!({"v":wire::VERSION,"type":"event","event":{"type":"result",
                "session_id":sent["session"],"uuid":"r","subtype":"success","is_error":false,
                "result_index":0,"queued_turn_count":0,"user_message_uuid":sent["id"],
                "hook_message":"Operation stopped by hook: Stopped by policy."}});
            checkpoint::tests::stdout(&mut core, format!("{result}\n").as_bytes(), 40);
            let Event::Snapshot(view) = core.snapshot() else {
                panic!("expected a snapshot")
            };
            let kinds: Vec<_> = view
                .transcript
                .iter()
                .map(|event| match event {
                    Event::UserPrompt { prompt_id, .. } => prompt_id.clone().unwrap(),
                    Event::TurnStarted { .. } => "start".into(),
                    Event::Notice {
                        kind: NoticeKind::Warning,
                        text,
                    } => text.clone(),
                    Event::TurnFinished {
                        stop_reason: StopReason::Blocked,
                        ..
                    } => "blocked".into(),
                    other => panic!("unexpected {other:?}"),
                })
                .collect();
            let line = "Blocked by a Claude hook: Stopped by policy.";
            let mut expected = vec!["one", "start", line, "blocked"];
            if follows {
                expected.extend(["two", "start"]);
            }
            assert_eq!(kinds, expected);
            let unread: Vec<_> = view.unread_prompts.iter().map(|p| &*p.prompt_id).collect();
            assert_eq!(unread, if follows { vec!["two"] } else { vec![] });
            assert_eq!(view.turn.is_some(), follows);
            assert!(view.queued_prompts.is_empty());
        }
    }

    /// The host's input positions decide whether the replacement sends
    /// the original bytes or waits for output. Neither path mints a UUID.
    pub(in crate::direct_agent) fn check_assigned(
        mut core: Core,
        start: u64,
        bytes: Vec<u8>,
        phase: DriverPhase,
    ) {
        use agent_host::protocol::StdinState;
        let blob = checkpoint::encode(core.checkpoint_body());
        let end = start + bytes.len() as u64;
        for (accepted, written) in [(start, start), (end, start), (end, end)] {
            let saved = checkpoint::decode(&blob).unwrap();
            let driver = Query::restore(saved.driver.clone()).unwrap();
            let mut next =
                Core::restore(saved, core.offset(), Box::new(driver), PROTOCOL_CLAUDE).unwrap();
            assert_eq!(
                next.carried_run().unconfirmed,
                core.carried_run().unconfirmed
            );
            let mut info = checkpoint::tests::info(accepted, written, StdinState::Open);
            info.end = core.offset();
            info.checkpoint_offset = info.end;
            next.reconcile(&info);
            // Only an accepted but unwritten command can still be
            // reported lost if the adapter's input pipe closes.
            assert_eq!(next.has_inherited(), accepted == end && written == start);
            assert!(next.begin(25));
            assert_eq!(next.assign(accepted), accepted == start);
            assert_eq!(
                next.next_unsent(),
                (accepted == start).then(|| (start, bytes.clone()))
            );
            if accepted == start {
                next.mark_sent(start);
            }
            assert!(!next.waits_to_send());
            assert_eq!(next.status().phase, phase);
        }
    }

    /// The old question's resolution contains its text. A reset must
    /// withdraw it and the child approval without copying either into
    /// the next transcript, even immediately after adoption.
    #[farhelm_testtrace::test]
    fn unexpected_reset_retires_callbacks_without_copying_history() {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let session = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
        let (opening, offset, _) = assigned_open(Some(session));
        let saved = checkpoint::decode(&active_checkpoint(opening, offset, session)).unwrap();
        let driver = Query::restore(saved.driver.clone()).unwrap();
        let mut core = Core::restore(saved, 0, Box::new(driver), PROTOCOL_CLAUDE).unwrap();
        let reset = json!({"v":1,"type":"event","event":{"type":"conversation_reset",
            "session_id":session,"new_conversation_id":uuid::Uuid::new_v4().to_string()}});
        checkpoint::tests::stdout(&mut core, format!("{reset}\n").as_bytes(), 40);
        let Event::Snapshot(view) = core.snapshot() else {
            panic!("expected snapshot")
        };
        assert!(view.turn.is_none());
        assert!(view.pending_permissions.is_empty() && view.pending_questions.is_empty());
        assert_eq!(view.subagents.rows.len(), 1);
        let events = core.transcript_events();
        assert!(events.iter().all(|e| matches!(e, Event::Notice { .. })));
        assert!(
            events
                .iter()
                .any(|e| matches!(e,Event::Notice{text,..} if text.contains("without confirming")))
        );
    }

    /// A reset can arrive without a Clear. Preserve both messages for
    /// recall, but flag only the one the host might already have sent.
    /// A replacement must never send either into the new conversation.
    #[farhelm_testtrace::test]
    fn unexpected_reset_settles_the_old_turn_and_queue() {
        use agent_host::protocol::StdinState;
        use checkpoint::tests::stdout;
        for handed_off in [false, true] {
            let (mut core, start, bytes) = assigned_prompt(true);
            let send: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(send["text"], "fix the build");
            let accepted = if handed_off {
                core.mark_sent(start);
                start + bytes.len() as u64
            } else {
                start
            };
            let session = uuid::Uuid::new_v4().to_string();
            let reset = json!({"v":1,"type":"event","event":{"type":"conversation_reset",
                "session_id":send["session"],"new_conversation_id":uuid::Uuid::new_v4().to_string()}});
            let init = json!({"v":1,"type":"event","event":{"type":"system","subtype":"init",
                "session_id":session,"cwd":fixture_plan().cwd,"model":"m","permissionMode":"auto"}});
            stdout(&mut core, format!("{reset}\n{init}\n").as_bytes(), 30);
            assert!(core.carried_run().unconfirmed);
            let blob = checkpoint::encode(core.checkpoint_body());
            let first_end = core.offset();
            // A second boundary before the mode receipt closes the Query.
            // Adoption must still account for the first session's input,
            // without resending it or issuing the retired mode request.
            let second = json!({"v":1,"type":"event","event":{"type":"conversation_reset",
                "session_id":session,"new_conversation_id":uuid::Uuid::new_v4().to_string()}});
            stdout(&mut core, format!("{second}\n").as_bytes(), 31);
            let twice = checkpoint::encode(core.checkpoint_body());
            let saved = checkpoint::decode(&twice).unwrap();
            let driver = Query::restore(saved.driver.clone()).unwrap();
            assert!(driver.unexpected_reset());
            let mut closed =
                Core::restore(saved, core.offset(), Box::new(driver), PROTOCOL_CLAUDE).unwrap();
            let mut info = checkpoint::tests::info(accepted, start, StdinState::Open);
            info.end = core.offset();
            info.checkpoint_offset = info.end;
            closed.reconcile(&info);
            assert!(!closed.waits_to_send());
            // The second transcript has its own recall list. The
            // durable prompt record still knows how the old write ended.
            use crate::direct_agent::prompts::PromptState;
            assert!(closed.undelivered.0.is_empty());
            assert_eq!(
                closed
                    .record
                    .get(&closed.record.initial_id())
                    .unwrap()
                    .state,
                if handed_off {
                    PromptState::Uncertain
                } else {
                    PromptState::Undelivered
                }
            );

            let saved = checkpoint::decode(&blob).unwrap();
            let driver = Query::restore(saved.driver.clone()).unwrap();
            let mut next =
                Core::restore(saved, first_end, Box::new(driver), PROTOCOL_CLAUDE).unwrap();
            let mut info = checkpoint::tests::info(accepted, start, StdinState::Open);
            info.end = first_end;
            info.checkpoint_offset = info.end;
            next.reconcile(&info);
            let [launch, later] = next.undelivered.0.as_slice() else {
                panic!("expected the launch and the waiting prompt for recall");
            };
            assert_eq!(launch.text.as_deref(), Some("fix the build"));
            assert!(launch.synthetic);
            assert!(!later.synthetic);
            assert_eq!(launch.uncertain, handed_off);
            assert_eq!(later.prompt_id, "later");
            assert_eq!(later.text.as_deref(), Some("same"));
            assert!(!later.uncertain);
            assert!(next.assign(accepted));
            let (position, command) = next.next_unsent().unwrap();
            assert_eq!(position, accepted);
            assert_eq!(
                serde_json::from_slice::<Value>(&command).unwrap()["op"],
                "auto"
            );
            next.mark_sent(position);
            stdout(
                &mut next,
                b"{\"v\":1,\"type\":\"mode\",\"mode\":\"auto\",\"refused\":false}\n",
                40,
            );
            assert!(!next.waits_to_send());
            next.on_input(self::send("new"), 50).unwrap();
            assert!(next.assign(position + command.len() as u64));
            let (_, bytes) = next.next_unsent().unwrap();
            let fresh: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(fresh["op"], "send");
            assert_eq!(fresh["session"], session);
        }
    }

    /// A child can share the root session ID or use its own. Neither
    /// attribution should falsify the warning or interrupt a Guarded run.
    #[farhelm_testtrace::test]
    fn only_root_reports_establish_bypass() {
        let (mut core, _, bytes) = assigned_launch();
        let session = wire::saved_line(&bytes).unwrap()["session"].clone();
        // The opening checkpoint must be durable before the listing
        // can vouch for the permissions of this conversation.
        core.recorded_through(core.input_mark());
        let before = core.status().permission_summary.unwrap();
        assert_eq!(before.source, PermissionEvidence::Accepted);
        assert!(before.guarded(false));
        for key in ["parent_tool_use_id", "agent_id"] {
            for id in [session.clone(), json!(uuid::Uuid::new_v4().to_string())] {
                let mut frame = json!({"v":1,"type":"event","event":{"type":"system",
                    "subtype":"status","session_id":id,"permissionMode":"bypassPermissions"}});
                frame["event"][key] = json!("child");
                checkpoint::tests::stdout(&mut core, format!("{frame}\n").as_bytes(), 30);
                let status = core.status();
                assert_eq!(status.phase, DriverPhase::Ready);
                assert!(!status.yolo_latched);
                assert_eq!(status.permission_summary, Some(before));
            }
        }
    }

    /// A YOLO launch alone proves nothing about the mode in use. A
    /// subsequent root report survives Clear and adoption even though
    /// neither the current mode nor a live permission menu carries over.
    #[farhelm_testtrace::test]
    fn bypass_report_survives_clear() {
        let plan = LaunchPlan {
            guarded: false,
            conversation: None,
            initial_prompt: None,
            ..fixture_plan()
        };
        let mut q = Query::new(1, installation());
        q.begin(&plan, &mut Effects::observed(10));
        step(&mut q, &plan, json!({"type":"loaded","version":"0.3.354"}));
        step(&mut q, &plan, catalog());
        assert!(q.available());
        assert_eq!(q.permission_evidence(&plan), None);
        let status = json!({"type":"event","event":{"type":"system","subtype":"status",
            "session_id":q.session,"permissionMode":"bypassPermissions"}});
        step(&mut q, &plan, status);
        assert!(q.available() && q.permission_offer(&plan).is_none());
        let evidence = q.permission_evidence(&plan).unwrap();
        assert!(evidence.observed_unrestricted);
        assert_eq!(evidence.risk, PermissionRisk::Unrestricted);
        let reset = json!({"type":"event","event":{"type":"conversation_reset",
            "session_id":q.session,"new_conversation_id":uuid::Uuid::new_v4().to_string()}});
        assert!(step(&mut q, &plan, reset).fresh_transcript);
        let evidence = restore(&q).permission_evidence(&plan).unwrap();
        assert!(evidence.observed_unrestricted);
        assert_eq!(evidence.source, PermissionEvidence::Unknown);
    }

    /// Failure settles a handed-off prompt before its write receipt.
    /// A replacement must still see the warning and send only the final
    /// interrupt, even if the host hasn't written the prompt yet.
    #[farhelm_testtrace::test]
    fn failure_with_an_outstanding_write_survives_adoption() {
        use crate::direct_agent::prompts::PromptState;
        use agent_host::protocol::StdinState;

        for bypass in [false, true] {
            let (mut core, start, bytes) = assigned_launch();
            let end = start + bytes.len() as u64;
            core.mark_sent(start);
            if bypass {
                let send: Value = serde_json::from_slice(&bytes).unwrap();
                let status = json!({"v":1,"type":"event","event":{"type":"system","subtype":"status",
                    "session_id":send["session"],"permissionMode":"bypassPermissions"}});
                checkpoint::tests::stdout(&mut core, format!("{status}\n").as_bytes(), 30);
            } else {
                core.on_gap(core.offset(), core.offset() + 10, 30);
            }
            let phase = core.status().phase;
            let DriverPhase::Failed(reason) = &phase else {
                panic!("expected a failed query, got {phase:?}");
            };
            if bypass {
                assert_eq!(reason, MODE);
            } else {
                assert!(reason.contains("lost output"), "{reason}");
            }
            let blob = checkpoint::encode(core.checkpoint_body());
            for written in [start, end] {
                let saved = checkpoint::decode(&blob).unwrap();
                let pending = saved
                    .intents
                    .iter()
                    .find(|i| i.kind == OutboundKind::Prompt)
                    .unwrap();
                assert_eq!(pending.start, Some(start));
                let id = pending.prompt_id.clone().unwrap();
                assert_eq!(saved.record.get(&id).unwrap().state, PromptState::Uncertain);
                let driver = Query::restore(saved.driver.clone()).unwrap();
                let mut next =
                    Core::restore(saved, core.offset(), Box::new(driver), PROTOCOL_CLAUDE).unwrap();
                let mut info = checkpoint::tests::info(end, written, StdinState::Open);
                info.end = core.offset();
                info.checkpoint_offset = info.end;
                next.reconcile(&info);
                assert_eq!(next.status().phase, phase);
                assert_eq!(next.status().yolo_latched, bypass);
                let summary = next.status().permission_summary;
                if bypass {
                    let warning = summary.expect("the root reported bypass before failure");
                    assert!(warning.observed_unrestricted);
                    assert_eq!(warning.source, PermissionEvidence::Unknown);
                } else {
                    // Lost output alone proves neither bypass nor protection.
                    assert_eq!(summary, None);
                }
                assert_eq!(next.record.get(&id).unwrap().state, PromptState::Uncertain);
                assert!(next.assign(end));
                let (position, command) = next.next_unsent().unwrap();
                assert_eq!(position, end);
                assert_eq!(
                    serde_json::from_slice::<Value>(&command).unwrap()["op"],
                    "interrupt"
                );
                next.mark_sent(position);
                assert!(!next.waits_to_send());
            }
        }
    }

    /// A supervisor must refuse an older header, unknown adapter or
    /// contradictory write before the host can see any replay.
    #[farhelm_testtrace::test]
    fn inconsistent_claude_checkpoint_is_refused() {
        let (mut core, _, _) = assigned_launch();
        let mut blob = checkpoint::encode(core.checkpoint_body());
        let saved = checkpoint::decode(&blob).unwrap();
        assert_eq!(saved.format, checkpoint::FORMAT_V22);
        for old in 1..checkpoint::FORMAT_V15 {
            blob[4..6].copy_from_slice(&old.to_be_bytes());
            assert!(checkpoint::decode(&blob).is_err());
            assert!(
                crate::direct_agent::driver_state_fits_format(old, PROTOCOL_CLAUDE, &saved.driver)
                    .is_err()
            );
        }
        let mut unknown = saved.driver.clone();
        unknown["adapter_version"] = (wire::VERSION + 1).into();
        assert!(Query::restore(unknown).is_err());
        let mut mismatched = saved.clone();
        let prompt = mismatched.intents.last_mut().unwrap();
        assert_eq!(prompt.kind, OutboundKind::Prompt);
        prompt.client_user_message_id = Some(uuid::Uuid::new_v4().to_string());
        let mut driver = Query::restore(saved.driver.clone()).unwrap();
        assert!(driver.restore_prompts(&mut mismatched).is_err());
        let mut injected = saved.clone();
        injected
            .intents
            .last_mut()
            .unwrap()
            .bytes
            .extend_from_slice(b"{}\n");
        let mut driver = Query::restore(saved.driver).unwrap();
        assert!(driver.restore_prompts(&mut injected).is_err());
    }

    /// Exercise the runtime's admission and write journal. A gap may
    /// hide a mode switch even when the next line looks like success.
    #[farhelm_testtrace::test]
    fn core_gap_withdraws_launch_and_preserves_waiter() {
        let (mut core, offset, _) = assigned_launch();
        core.on_gap(core.offset(), core.offset() + 10, 30);
        assert!(matches!(core.status().phase, DriverPhase::Failed(_)));
        assert!(core.status().conversation.is_none());
        core.assign(offset);
        let (_, bytes) = core.next_unsent().unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["op"],
            "interrupt"
        );
        assert!(core.transcript_events().iter().any(|e| matches!(e,
            farhelm_proto::direct_agent::DirectAgentOutput::Notice{text,..} if text.contains("same"))));
    }

    /// A replacement supervisor can see the mode reply and later the
    /// result. Neither is permission to resend an earlier message.
    /// An agent wrote the launch prompt, so the user's prompt behind it
    /// stays in the queue, where it can still be taken back.
    #[farhelm_testtrace::test]
    fn launch_precedes_waiters_and_retraction_is_exact() {
        let (mut plan, mut q) = start(Some("same".into()));
        plan.synthetic_prompt = true;
        for id in ["first", "second"] {
            let mut out = Effects::observed(20);
            let mut input = send(id);
            let Input::SendPrompt { synthetic, .. } = &mut input else {
                unreachable!()
            };
            *synthetic = id == "second";
            q.input(input, 20, &mut out).unwrap();
            assert!(out.outbound.is_empty());
        }
        let mut q = restore(&q);
        // Matching text must not transfer authorship between queue entries on adoption.
        assert_eq!(
            q.queue
                .listing()
                .iter()
                .map(|p| p.synthetic)
                .collect::<Vec<_>>(),
            [false, true]
        );
        let out = step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("launch"));
        assert_eq!(
            serde_json::from_slice::<Value>(&out.outbound[0].bytes).unwrap()["synthetic"],
            true
        );
        let sdk = out.outbound[0].client_user_message_id.clone().unwrap();
        let mut out = Effects::observed(31);
        q.input(
            Input::Stop {
                target: StopTarget::Prompt {
                    prompt_id: "first".into(),
                    if_waiting: Some(IfWaiting::TakeBack),
                },
            },
            31,
            &mut out,
        )
        .unwrap();
        assert!(out.queue_removed && out.outbound.is_empty());
        assert_eq!(out.taken_back.as_deref(), Some("first"));
        let mut q = restore(&q);
        assert_eq!(q.queue.listing().len(), 1);
        let session = q.session.clone();
        let result = json!({"type":"event","event":{"type":"result","session_id":session,"result_index":0,
            "queued_turn_count":0,"user_message_uuid":sdk,"subtype":"success","is_error":false}});
        let out = step(&mut q, &plan, result);
        assert_eq!(out.read_prompts, ["launch"]);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("second"));
        assert_eq!(
            serde_json::from_slice::<Value>(&out.outbound[0].bytes).unwrap()["synthetic"],
            true
        );
        assert_ne!(
            out.outbound[0].client_user_message_id.as_deref(),
            Some(sdk.as_str())
        );
        let mut out = Effects::observed(32);
        for target in [
            StopTarget::Queued {
                prompt_id: "second".into(),
            },
            StopTarget::Turn { turn: 1 },
        ] {
            q.input(Input::Stop { target }, 32, &mut out).unwrap();
        }
        assert!(out.is_empty());
        assert_eq!(q.turns.prompt_turn("second"), Some(2));
    }

    /// Why: R-ACCKR. Claude opens a turn with the first message it gets and
    /// keeps every later one for the turn after it. Sent one by one, what
    /// the user queued took a turn each, and Claude acted on the first
    /// without the corrections behind it. But Claude also learns who wrote
    /// a message from a flag on the whole of it, so an agent's prompt must
    /// not arrive as the user's, or the user's as an agent's.
    ///
    /// Specified: of a launch prompt, a prompt with a file, a prompt from an
    /// agent and another from the user, all sent before Claude was ready,
    /// the first two go in one message, the agent's in the next turn and
    /// the last in the one after that. The shared message separates the
    /// prompts with a blank line and keeps the file with its own prompt. The
    /// queue update comes first, then a row for each prompt, then the turn.
    /// Both prompts belong to that turn for a stop, and one result proves
    /// both read, also after an adoption.
    #[farhelm_testtrace::test]
    fn what_waited_goes_in_one_message_per_sender() {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let (plan, mut q) = start(Some("launch text".into()));
        for (id, by_agent) in [("second", false), ("agent", true), ("last", false)] {
            let mut input = send(id);
            let Input::SendPrompt {
                synthetic,
                text,
                attachments,
                ..
            } = &mut input
            else {
                unreachable!()
            };
            *synthetic = by_agent;
            *text = format!("{id} text");
            if id == "second" {
                *attachments = vec!["/a \"b\".txt".into()];
            }
            q.input(input, 20, &mut Effects::observed(20)).unwrap();
        }
        let out = step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let [message] = out.outbound.as_slice() else {
            panic!("expected one message")
        };
        assert_eq!(message.prompt_id.as_deref(), Some("launch"));
        assert_eq!(message.joined, ["second"]);
        let sent: Value = serde_json::from_slice(&message.bytes).unwrap();
        assert_eq!(
            sent["text"],
            "launch text\n\nsecond text\nAttached file path: \"/a \\\"b\\\".txt\""
        );
        assert!(sent.get("synthetic").is_none());
        let rows: Vec<_> = out
            .events
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::QueueUpdated { .. }
                        | Event::UserPrompt { .. }
                        | Event::TurnStarted { .. }
                )
            })
            .collect();
        let [
            Event::QueueUpdated { prompts, .. },
            Event::UserPrompt {
                prompt_id: first, ..
            },
            Event::UserPrompt {
                prompt_id: second,
                attachments,
                ..
            },
            Event::TurnStarted { turn: 1, .. },
        ] = rows.as_slice()
        else {
            panic!("{rows:?}")
        };
        assert_eq!(prompts.len(), 2, "the other sender's and what is behind it");
        assert_eq!(
            [first.as_deref(), second.as_deref()],
            [Some("launch"), Some("second")]
        );
        assert_eq!(attachments, &["/a \"b\".txt"]);

        let mut sdk = message.client_user_message_id.clone().unwrap();
        let mut q = restore(&q);
        for id in ["launch", "second"] {
            assert_eq!(q.turns.prompt_turn(id), Some(1), "{id}");
        }
        let session = q.session.clone();
        for (index, (read, next, by_agent)) in [
            (vec!["launch", "second"], "agent", true),
            (vec!["agent"], "last", false),
        ]
        .into_iter()
        .enumerate()
        {
            let result = json!({"type":"event","event":{"type":"result","session_id":session,
                "result_index":index,"queued_turn_count":0,"user_message_uuid":sdk,
                "subtype":"success","is_error":false}});
            let out = step(&mut q, &plan, result);
            assert_eq!(out.read_prompts, read);
            let [message] = out.outbound.as_slice() else {
                panic!("expected one message")
            };
            assert_eq!(message.prompt_id.as_deref(), Some(next));
            assert!(message.joined.is_empty());
            let sent: Value = serde_json::from_slice(&message.bytes).unwrap();
            assert_eq!(sent["text"], format!("{next} text"));
            assert_eq!(sent.get("synthetic").is_some(), by_agent);
            sdk = message.client_user_message_id.clone().unwrap();
        }
        assert!(q.queue.is_empty());
    }

    /// Why: R-ACCKR. The user can press Escape on any of the prompts that
    /// went out together. Naming a later one must still stop the work.
    ///
    /// Specified: a stop by the ID of the second prompt in a shared message
    /// sends one interrupt for the turn and takes nothing back.
    #[farhelm_testtrace::test]
    fn a_stop_by_any_shared_prompt_interrupts_the_turn() {
        let (plan, mut q) = start(Some("launch text".into()));
        q.input(send("second"), 20, &mut Effects::observed(20))
            .unwrap();
        let out = step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert_eq!(out.outbound[0].joined, ["second"], "premise");
        let mut out = Effects::observed(31);
        q.input(
            Input::Stop {
                target: StopTarget::Prompt {
                    prompt_id: "second".into(),
                    if_waiting: Some(IfWaiting::TakeBack),
                },
            },
            31,
            &mut out,
        )
        .unwrap();
        assert!(out.taken_back.is_none() && !out.queue_removed);
        let [message] = out.outbound.as_slice() else {
            panic!("expected one interrupt")
        };
        assert_eq!(message.kind, OutboundKind::Cancel);
    }

    /// A child can report a different session. Only a conflicting
    /// root should retire the queue, preserving the waiting text.
    #[farhelm_testtrace::test]
    fn mismatched_root_returns_waiters() {
        let (plan, mut q) = opening();
        q.input(send("one"), 20, &mut Effects::default()).unwrap();
        let mut event = json!({"type":"event","event":{"type":"assistant","session_id":"other","agent_id":"child"}});
        assert!(step(&mut q, &plan, event.clone()).outbound.is_empty());
        assert!(q.failure.is_none() && q.queue.contains("one") && !q.confirmed);
        event["event"]["agent_id"] = Value::Null;
        let out = step(&mut q, &plan, event);
        assert_eq!(q.failure.as_deref(), Some(MISMATCH));
        assert!(q.queue.is_empty() && out.outbound.is_empty());
        assert_eq!(out.dropped_prompts.len(), 1);
        assert_eq!(out.dropped_prompts[0].0.text, "same");
        assert_eq!(out.dropped_prompts[0].0.prompt_id, "one");
        let mut stale = Effects::default();
        q.input(
            Input::Stop {
                target: StopTarget::Queued {
                    prompt_id: "one".into(),
                },
            },
            31,
            &mut stale,
        )
        .unwrap();
        assert!(stale.is_empty());
    }

    /// Claude reports init per turn, including turns after a fallback.
    /// Only the first binds launch settings. Every turn still needs auto.
    #[farhelm_testtrace::test]
    fn first_init_can_precede_auto() {
        let (plan, mut q) = opening();
        let mut init = json!({"type":"event","event":{"type":"system","subtype":"init",
            "session_id":q.session,"cwd":plan.cwd,"model":"m","permissionMode":"auto"}});
        let mut wrong = restore(&q);
        let mut mismatch = init.clone();
        mismatch["event"]["model"] = json!("other");
        step(&mut wrong, &plan, mismatch);
        assert_eq!(wrong.failure.as_deref(), Some(MODEL));
        step(&mut q, &plan, init.clone());
        assert_eq!(q.first_model.as_deref(), Some("m"));
        let mut q = restore(&q);
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available());
        init["event"]["model"] = json!("fallback");
        step(&mut q, &plan, init.clone());
        assert!(q.available());
        init["event"]["permissionMode"] = json!("default");
        step(&mut q, &plan, init);
        assert_eq!(q.failure.as_deref(), Some(MODE));
    }

    /// Different children can use the same tool ID. Only the live
    /// callback can tell the adapter which invocation to settle.
    fn child_write(n: u64) -> Value {
        json!({"v":1,"type":"request","id":uuid::Uuid::from_u128(n.into()).to_string(),
            "name":"Write","input":{"file_path":"/work/a","content":"new"},
            "agentID":format!("child-{n}"),"toolUseID":"same","requestId":format!("sdk-{n}")})
    }

    /// Keep the same SDK tool ID as the child fixture to exercise
    /// collisions across scopes.
    pub(super) fn root_write(n: u64) -> Value {
        let mut ask = child_write(n);
        ask.as_object_mut().unwrap().remove("agentID");
        ask
    }

    /// The permission callback is independent of the assistant
    /// stream. A supervisor replacement between the two must leave
    /// both the link and the original action intact.
    #[farhelm_testtrace::test]
    fn root_approval_joins_the_start_in_either_order() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, ToolBody};
        for early in [true, false] {
            let (plan, mut q) = start(Some("first".into()));
            step(
                &mut q,
                &plan,
                json!({"type":"mode","mode":"auto","refused":false}),
            );
            assert_eq!(q.prompt_turn("launch"), Some(1));
            q.on_prompt_written("other", None);
            let denied = step(&mut q, &plan, root_write(1));
            assert!(
                matches!(denied.events.as_slice(), [Event::Notice{text,..}] if text.contains("active turn"))
            );
            assert_eq!(
                wire::saved_line(&denied.outbound[0].bytes).unwrap()["action"],
                "deny"
            );
            q.on_prompt_written("launch", None);
            let start = json!({"type":"event","event":{"type":"assistant","uuid":"a",
                "session_id":q.session,"blocks":[{"type":"tool_use","name":"Write","id":"same",
                "input":{"file_path":"/work/preview"}}]}});
            let ask = root_write(2);
            let (first, second) = if early { (ask, start) } else { (start, ask) };
            let mut events = step(&mut q, &plan, first).events;
            let mut q = restore(&q);
            q.validate_links().unwrap();
            events.extend(step(&mut q, &plan, second).events);
            let row = events
                .iter()
                .find_map(|e| match e {
                    Event::ToolCallStarted { id, .. } => Some(id),
                    _ => None,
                })
                .unwrap();
            assert_ne!(row, "same");
            let wait = q.view().pending_permissions.pop().unwrap();
            assert!(!wait.child);
            assert_eq!(wait.tool_call.as_ref(), Some(row));
            assert!(
                matches!(wait.body.as_slice(), [ToolBody::Text { text }] if text.contains("/work/a") && !text.contains("preview"))
            );
            let mut out = Effects::default();
            q.input(approve(&wait.request_id), 40, &mut out).unwrap();
            assert_eq!(
                wire::saved_line(&out.outbound[0].bytes),
                Some(json!({"v":1,"op":"reply","id":root_write(2)["id"],"action":"allow"}))
            );
            assert!(q.input(approve(&wait.request_id), 41, &mut out).is_err());
        }
    }

    /// The host's receipt opens the approval window. A replacement
    /// must require both halves of the link before exposing a decision.
    #[farhelm_testtrace::test]
    fn adoption_checks_root_approval() {
        use agent_host::protocol::InputOutcome;
        use farhelm_proto::direct_agent::DirectAgentOutput::Snapshot;
        let (mut core, start, bytes) = assigned_launch();
        core.mark_sent(start);
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
        let ask = root_write(1);
        checkpoint::tests::stdout(&mut core, format!("{ask}\n").as_bytes(), 30);
        let blob = checkpoint::encode(core.checkpoint_body());
        let saved = checkpoint::decode(&blob).unwrap();
        let adopt = |driver: Value| {
            let mut saved = saved.clone();
            saved.driver = driver;
            let driver = Query::restore(saved.driver.clone()).unwrap();
            Core::restore(saved, core.offset(), Box::new(driver), PROTOCOL_CLAUDE)
        };
        let next = adopt(saved.driver.clone()).unwrap();
        let Snapshot(view) = next.snapshot() else {
            panic!("expected snapshot")
        };
        assert_eq!(view.pending_permissions.len(), 1);
        assert!(view.pending_permissions[0].tool_call.is_some());
        let mut missing = saved.driver.clone();
        missing["tools"]["open"] = json!([]);
        assert!(adopt(missing).is_err());
        let mut stopped = saved.driver.clone();
        stopped["turns"]["open"]["interrupted"] = json!(true);
        assert!(adopt(stopped).is_err());
    }

    /// A permission request cannot displace an existing call, even
    /// if Claude reuses its ID for a different tool.
    #[farhelm_testtrace::test]
    fn root_request_cannot_replace_a_call() {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        for n in 1..=256 {
            let id = if n == 1 { "same".into() } else { n.to_string() };
            step(
                &mut q,
                &plan,
                json!({"type":"event","event":{"type":"assistant",
                "uuid":id,"session_id":session,"blocks":[{"type":"tool_use","id":id,"name":"Read"}]}}),
            );
            if n == 1 || n == 256 {
                assert_eq!(q.tools.last, n);
                let before = serde_json::to_value(&q.tools).unwrap();
                let mut ask = root_write(n);
                if n == 256 {
                    ask["toolUseID"] = json!("new");
                }
                let out = step(&mut q, &plan, ask);
                assert_eq!(
                    wire::saved_line(&out.outbound[0].bytes).unwrap()["action"],
                    "deny"
                );
                assert!(
                    matches!(out.events.as_slice(), [Event::Notice{text,..}] if text.contains("match"))
                );
                assert_eq!(serde_json::to_value(&q.tools).unwrap(), before);
                assert!(q.requests.is_empty() && q.failure.is_none());
            }
        }
    }

    /// The row can have a shorter preview. A decision must show the
    /// callback's entire action, including options that change its scope.
    #[farhelm_testtrace::test]
    fn approval_keeps_the_complete_input() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, ToolBody};
        for (name, input) in [
            (
                "Edit",
                json!({"file_path":"/work/a","old_string":"a\nb","new_string":"c","replace_all":true}),
            ),
            (
                "Read",
                json!({"file_path":"/work/a","offset":1,"limit":20,"allow_large":true}),
            ),
            ("Read", json!({"file_path":"/work/book.pdf","pages":"2-3"})),
            ("Glob", json!({"pattern":"**/*.rs"})),
            ("Glob", json!({"pattern":"*.rs","path":"/work/src"})),
            (
                "Grep",
                json!({"pattern":"a\nb","path":"../src","glob":"*.rs","type":"rust",
                "output_mode":"content","-A":1,"-B":2,"-i":true,"-o":false,"-n":false,
                "multiline":true,"head_limit":0,"offset":3}),
            ),
            ("Grep", json!({"pattern":"x","-C":0})),
            ("Grep", json!({"pattern":"x","context":2})),
            (
                "WebSearch",
                json!({"query":"a\nb","allowed_domains":["example.org/blog","example.net"],"blocked_domains":[]}),
            ),
            (
                "WebFetch",
                json!({"url":"https://example.org/é%20b?q=1#x","prompt":"Read\nthis","offset":12}),
            ),
            (
                "NotebookEdit",
                json!({"notebook_path":"/work/a.ipynb","edit_mode":"insert",
                "cell_type":"markdown","new_source":"# Title\nBody"}),
            ),
            (
                "NotebookEdit",
                json!({"notebook_path":"/work/a.ipynb","cell_id":"a","new_source":""}),
            ),
            (
                "Bash",
                json!({"command":"pwd\npwd","description":"First line only",
                "run_in_background":true,"timeout":700000,"dangerouslyDisableSandbox":false,
                "allowed_domains":[]}),
            ),
        ] {
            let (plan, mut q) = opening();
            step(
                &mut q,
                &plan,
                json!({"type":"mode","mode":"auto","refused":false}),
            );
            let session = q.session.clone();
            let start = step(
                &mut q,
                &plan,
                json!({"type":"event","event":{"type":"assistant",
                "uuid":"a","session_id":session,"blocks":[{"type":"tool_use","id":"same","name":name}]}}),
            );
            let row = start
                .events
                .iter()
                .find_map(|event| match event {
                    Event::ToolCallStarted { id, .. } => Some(id),
                    _ => None,
                })
                .unwrap();
            let mut ask = root_write(1);
            ask["name"] = json!(name);
            ask["input"] = input.clone();
            ask["autoModeUnchecked"] = json!(name == "Bash");
            assert!(step(&mut q, &plan, ask).outbound.is_empty());
            let wait = q.view().pending_permissions.pop().unwrap();
            assert_eq!(wait.tool_call.as_ref(), Some(row));
            assert_eq!(wait.title, format!("Tool: \"{name}\""));
            let [ToolBody::Text { text }] = wait.body.as_slice() else {
                panic!("expected exact input")
            };
            assert_eq!(
                text.contains("Claude's auto mode couldn't check"),
                name == "Bash"
            );
            assert_eq!(text.contains("may run this command"), name == "Bash");
            // A relative or missing search path doesn't establish that
            // the session folder shown above the input is the search root.
            assert_eq!(
                text.contains("Claude searches from its current folder"),
                matches!(name, "Glob" | "Grep") && input["path"] != "/work/src"
            );
            let shown = text
                .lines()
                .last()
                .unwrap()
                .strip_prefix("Input: ")
                .unwrap();
            assert_eq!(serde_json::from_str::<Value>(shown).unwrap(), input);
            let mut out = Effects::default();
            q.input(approve(&wait.request_id), 40, &mut out).unwrap();
            assert_eq!(
                wire::saved_line(&out.outbound[0].bytes),
                Some(json!({"v":1,"op":"reply","id":root_write(1)["id"],"action":"allow"}))
            );
        }
    }

    /// A root stop, retraction, eviction or result must deny only
    /// the stale root request. A child using the same ID still waits.
    #[farhelm_testtrace::test]
    fn retiring_root_approval_preserves_child() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        let assistant = |id: &str| {
            json!({"type":"event","event":{"type":"assistant",
            "uuid":id,"session_id":session,"blocks":[{"type":"tool_use","id":id,"name":"Write"}]}})
        };
        step(&mut q, &plan, assistant("same"));
        step(&mut q, &plan, root_write(1));
        step(&mut q, &plan, child_write(2));
        let waits = q.view().pending_permissions;
        assert_eq!(waits.len(), 2);
        assert!(waits[0].tool_call.is_some() && waits[1].child);
        for case in ["stop", "retract", "evict", "finish", "result"] {
            let mut q = restore(&q);
            let out = match case {
                "stop" => {
                    let mut out = Effects::default();
                    q.input(
                        Input::Stop {
                            target: StopTarget::Turn { turn: 1 },
                        },
                        40,
                        &mut out,
                    )
                    .unwrap();
                    assert_eq!(
                        wire::saved_line(&out.outbound[0].bytes).unwrap()["op"],
                        "interrupt"
                    );
                    let late = step(&mut q, &plan, root_write(3));
                    assert!(late.events.is_empty());
                    assert_eq!(
                        wire::saved_line(&late.outbound[0].bytes).unwrap()["action"],
                        "deny"
                    );
                    out
                }
                "retract" => step(
                    &mut q,
                    &plan,
                    json!({"type":"event","event":{"type":"system",
                    "session_id":session,"subtype":"model_refusal_fallback","retracted_message_uuids":["same"]}}),
                ),
                "evict" => {
                    for i in 1..256 {
                        step(&mut q, &plan, assistant(&i.to_string()));
                    }
                    assert_eq!(q.requests.len(), 2);
                    step(&mut q, &plan, assistant("last"))
                }
                "finish" => step(
                    &mut q,
                    &plan,
                    json!({"type":"event","event":{"type":"user",
                    "session_id":session,"blocks":[{"type":"tool_result","tool_use_id":"same","is_error":true}]}}),
                ),
                _ => step(
                    &mut q,
                    &plan,
                    json!({"type":"event","event":{"type":"result",
                    "session_id":session,"result_index":0,"queued_turn_count":0,"is_error":false,"subtype":"success"}}),
                ),
            };
            assert_eq!(
                wire::saved_line(&out.outbound.last().unwrap().bytes),
                Some(json!({"v":1,"op":"reply","id":root_write(1)["id"],"action":"deny"})),
                "{case}"
            );
            assert_eq!(q.view().pending_permissions, waits[1..], "{case}");
            assert!(
                q.input(approve(&waits[0].request_id), 50, &mut Effects::default())
                    .is_err()
            );
        }
    }

    /// Finishing a turn can require the full write budget. Settle
    /// each outstanding promise before sending the waiting prompt,
    /// without answering a callback the SDK already withdrew.
    #[farhelm_testtrace::test]
    fn root_denials_precede_the_next_prompt() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        step(
            &mut q,
            &plan,
            json!({"type":"event","event":{"type":"stream_event",
            "session_id":session,"kind":"message_start","message_id":"m","uuid":"a"}}),
        );
        step(&mut q, &plan, root_write(9));
        let withdrawn = q.view().pending_permissions.pop().unwrap();
        step(
            &mut q,
            &plan,
            json!({"type":"withdraw","id":root_write(9)["id"]}),
        );
        assert!(
            q.input(approve(&withdrawn.request_id), 31, &mut Effects::default())
                .is_err()
        );
        for i in 1..=8 {
            let mut ask = root_write(i);
            ask["toolUseID"] = json!(i.to_string());
            assert!(step(&mut q, &plan, ask).outbound.is_empty());
        }
        assert_eq!(q.requests.len(), 8);
        let before = q.tools.last;
        let mut excess = root_write(10);
        excess["toolUseID"] = json!("excess");
        let denied = step(&mut q, &plan, excess);
        assert_eq!(
            wire::saved_line(&denied.outbound[0].bytes).unwrap()["action"],
            "deny"
        );
        assert_eq!(q.tools.last, before);
        let mut q = restore(&q);
        q.requests.validate(q.run_tag).unwrap();
        q.validate_links().unwrap();
        q.input(send("next"), 32, &mut Effects::default()).unwrap();
        assert!(q.queue.contains("next"));
        let out = step(
            &mut q,
            &plan,
            json!({"type":"event","event":{"type":"result",
            "session_id":session,"result_index":0,"queued_turn_count":0,"is_error":false,"subtype":"success"}}),
        );
        assert_eq!(out.outbound.len(), 9);
        assert!(out.outbound.len() <= q.step_bound().messages);
        let (last, replies) = out.outbound.split_last().unwrap();
        assert_eq!(wire::saved_line(&last.bytes).unwrap()["op"], "send");
        for i in 1..=8 {
            let expected = json!({"v":1,"op":"reply","action":"deny","id":root_write(i)["id"]});
            assert!(
                replies
                    .iter()
                    .any(|r| wire::saved_line(&r.bytes).as_ref() == Some(&expected))
            );
        }
        assert!(q.requests.is_empty());
        assert_ne!(
            q.tools.approval_id(q.run_tag, "same", "Write"),
            withdrawn.tool_call
        );
    }

    /// Use a real viewer handle, including after adoption.
    pub(super) fn approve(id: &str) -> Input {
        Input::RespondPermission {
            request_id: id.into(),
            option_id: "allow".into(),
        }
    }

    /// Keep whitespace on both sides of the SDK mapping so changes
    /// to the viewer's choice handles can't silently trim either.
    fn root_question(n: u64) -> Value {
        let mut ask = root_write(n);
        ask["name"] = json!("AskUserQuestion");
        ask["input"] = json!({"questions":[{"header":"Style","question":" Which? ","multiSelect":false,
            "options":[{"label":"A","description":"First"},{"label":" B ","description":"Second"}]}]});
        ask
    }

    /// Use the viewer's field handle and a fresh submission ID even
    /// when another viewer already answered the same question.
    fn choose(form: &farhelm_proto::direct_agent::QuestionRequest, option: &str) -> Input {
        use farhelm_proto::direct_agent::{QuestionAction, QuestionAnswer, QuestionValue};
        Input::RespondQuestion {
            request_id: form.request_id.clone(),
            submission_id: uuid::Uuid::new_v4().to_string(),
            action: QuestionAction::Submit,
            content: vec![QuestionAnswer {
                field: form.fields[0].id.clone(),
                value: QuestionValue::Choice {
                    option: option.into(),
                },
            }],
        }
    }

    /// The unanswered form and, later, its assigned reply have to
    /// survive adoption independently. No approval or second viewer
    /// may answer the same callback after a successful submission.
    #[farhelm_testtrace::test]
    fn adoption_preserves_claude_question() {
        use agent_host::protocol::InputOutcome;
        use farhelm_proto::direct_agent::DirectAgentOutput::Snapshot;
        let (mut core, start, bytes) = assigned_launch();
        let end = start + bytes.len() as u64;
        core.mark_sent(start);
        core.acknowledged(end, InputOutcome::Written);
        let ask = root_question(3);
        checkpoint::tests::stdout(&mut core, format!("{ask}\n").as_bytes(), 30);
        let Snapshot(before) = core.snapshot() else {
            panic!("expected snapshot")
        };
        assert!(before.pending_permissions.is_empty());
        let [form] = before.pending_questions.as_slice() else {
            panic!("expected a form")
        };
        assert!(form.tool_call.is_some() && form.blocking);
        let saved = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        let mut wrong = saved.clone();
        wrong.driver["tools"]["open"][0]["name"] = json!("Write");
        let mut mismatched = Query::restore(wrong.driver.clone()).unwrap();
        assert!(mismatched.restore_prompts(&mut wrong).is_err());
        // A previous supervisor can have used different wording
        // and a narrower credential heuristic for the same shape.
        let mut older = saved.clone();
        let request = &mut older.driver["requests"]["forms"][0]["request"];
        request["message"] = json!("Input requested");
        request["fields"][0]["title"] = json!("Password");
        Query::restore(older.driver.clone())
            .unwrap()
            .restore_prompts(&mut older)
            .unwrap();
        let driver = Query::restore(saved.driver.clone()).unwrap();
        let mut next =
            Core::restore(saved, core.offset(), Box::new(driver), PROTOCOL_CLAUDE).unwrap();
        let Snapshot(after) = next.snapshot() else {
            panic!("expected snapshot")
        };
        assert_eq!(after.pending_questions, before.pending_questions);
        let submit = |option: &str| choose(form, option);
        assert!(next.on_input(approve(&form.request_id), 31).is_err());
        assert!(next.on_input(submit("unknown"), 32).is_err());
        next.on_input(submit("option-1"), 33).unwrap();
        assert!(next.on_input(submit("option-0"), 34).is_err());
        let Snapshot(answered) = next.snapshot() else {
            panic!("expected snapshot")
        };
        assert!(answered.pending_questions.is_empty());
        assert!(answered.transcript.iter().any(|event| matches!(event,
            farhelm_proto::direct_agent::DirectAgentOutput::QuestionResolved {
                request_id, outcome: farhelm_proto::direct_agent::QuestionOutcome::Answered { .. }, ..
            } if request_id == &form.request_id)));
        assert!(next.assign(end));
        let (position, bytes) = next.next_unsent().unwrap();
        assert_eq!(position, end);
        assert_eq!(
            wire::saved_line(&bytes),
            Some(json!({"v":1,"op":"reply","id":ask["id"],
            "action":"answer","answers":{" Which? ":" B "}}))
        );
        check_assigned(next, position, bytes, DriverPhase::Ready);
    }

    /// Identical forms can arrive together. Answer the second one
    /// first and inject a helper exit after the host reports both writes.
    /// Only a callback receipt settles delivery. The unanswered third
    /// form must disappear even if both submissions were confirmed.
    #[farhelm_testtrace::test]
    fn overlapping_questions_at_helper_exit() {
        use agent_host::protocol::{ChildExit, InputOutcome};
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, QuestionOutcome};
        for receipts in [&[2][..], &[1, 2], &[2, 1]] {
            let (mut core, start, bytes) = assigned_launch();
            let mut end = start + bytes.len() as u64;
            core.mark_sent(start);
            core.acknowledged(end, InputOutcome::Written);
            for n in 1..=3 {
                let mut ask = root_question(n);
                ask["toolUseID"] = json!(format!("call-{n}"));
                checkpoint::tests::stdout(&mut core, format!("{ask}\n").as_bytes(), 30);
            }
            let Event::Snapshot(view) = core.snapshot() else {
                panic!("expected snapshot")
            };
            let [first, second, last] = view.pending_questions.as_slice() else {
                panic!("expected three pending forms")
            };
            for (form, n, option, label) in
                [(second, 2, "option-1", " B "), (first, 1, "option-0", "A")]
            {
                core.on_input(choose(form, option), 33 - n).unwrap();
                assert!(core.assign(end));
                let (position, bytes) = core.next_unsent().unwrap();
                assert_eq!(position, end);
                let id = root_question(n)["id"].clone();
                assert_eq!(
                    wire::saved_line(&bytes),
                    Some(json!({"v":1,"op":"reply","id":id,
                        "action":"answer","answers":{" Which? ":label}}))
                );
                core.mark_sent(position);
                end += bytes.len() as u64;
                core.acknowledged(end, InputOutcome::Written);
            }
            // Leave both answers outstanding so a receipt that takes
            // the oldest or newest answer by position can't pass.
            assert!(core.delivered());
            for &n in receipts {
                let receipt = json!({"v":1,"type":"reply","id":root_question(n)["id"],"found":true,"behavior":"allow"});
                checkpoint::tests::stdout(&mut core, format!("{receipt}\n").as_bytes(), 32);
            }
            let Event::Snapshot(before) = core.snapshot() else {
                panic!("expected snapshot")
            };
            assert_eq!(
                before.pending_questions.as_slice(),
                std::slice::from_ref(last)
            );
            core.on_exited(ChildExit::Code(1), 33, false);
            let Event::Snapshot(after) = core.snapshot() else {
                panic!("expected snapshot")
            };
            assert!(after.pending_questions.is_empty());
            // assigned_open also queued a prompt. Its loss is definite,
            // even when the helper confirmed both answers.
            assert!(!after.transcript.iter().any(|e| matches!(e,
                Event::Notice { text, .. } if text.starts_with("An answer to a question was not delivered"))));
            assert!(
                after
                    .transcript
                    .iter()
                    .any(|e| matches!(e, Event::QuestionResolved {
                        request_id, outcome: QuestionOutcome::Withdrawn, ..
                    } if request_id == &last.request_id))
            );
            assert_eq!(
                after
                    .transcript
                    .iter()
                    .filter(|e| matches!(e, Event::Notice { text, .. }
                        if text.contains("couldn't confirm whether Claude received the answers")))
                    .count(),
                usize::from(receipts.len() < 2)
            );
            assert!(core.on_input(choose(last, "option-0"), 34).is_err());
            assert!(core.next_unsent().is_none());
        }
    }

    /// Only the built-in root callback can publish a question.
    /// Two individually valid forms can overflow the snapshot, and
    /// one waiting form leaves only seven slots for other decisions.
    #[farhelm_testtrace::test]
    fn claude_question_admission_limits() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, QuestionOutcome};
        let (plan, mut q) = start(Some("first".into()));
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        q.on_prompt_written("launch", None);
        for (id, key, value) in [
            (1, "agentID", json!("kid")),
            (2, "mcpServer", json!({"name":"server","source":"user"})),
            (3, "defaultToNo", json!(true)),
        ] {
            let mut ask = root_question(id);
            ask[key] = value;
            let denied = step(&mut q, &plan, ask.clone());
            assert_eq!(
                wire::saved_line(&denied.outbound[0].bytes),
                Some(json!({"v":1,"op":"reply","id":ask["id"],"action":"deny"}))
            );
            assert!(q.requests.is_empty());
        }
        let mut large = root_question(4);
        large["autoModeUnchecked"] = json!(true);
        large["input"]["questions"][0]["question"] = json!("x".repeat(32768));
        let mut another = root_question(5);
        another["input"] = large["input"].clone();
        another["toolUseID"] = json!("second");
        assert!(step(&mut q, &plan, large).outbound.is_empty());
        let forms = q.view().pending_questions;
        assert_eq!(forms.len(), 1);
        let denied = step(&mut q, &plan, another);
        assert_eq!(
            wire::saved_line(&denied.outbound[0].bytes).unwrap()["action"],
            "deny"
        );
        assert_eq!(q.view().pending_questions, forms);
        for n in 6..=12 {
            assert!(step(&mut q, &plan, child_write(n)).outbound.is_empty());
        }
        assert_eq!(q.open_work().waiting, 8);
        let denied = step(&mut q, &plan, child_write(13));
        assert_eq!(
            wire::saved_line(&denied.outbound[0].bytes).unwrap()["action"],
            "deny"
        );
        assert_eq!(q.view().pending_permissions.len(), 7);
        let mut out = Effects::observed(40);
        q.on_gap(&[], &plan, 40, &mut out);
        assert!(q.requests.is_empty());
        assert!(out.events.iter().any(|e| {
            matches!(e, Event::QuestionResolved {
                request_id, outcome: QuestionOutcome::Withdrawn, ..
            } if request_id == &forms[0].request_id)
        }));
    }

    /// A callback cancellation already settled the SDK promise.
    /// Stopping the turn or finishing the linked tool instead must
    /// send a denial to settle it.
    #[farhelm_testtrace::test]
    fn claude_question_withdrawal() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, QuestionOutcome};
        let (plan, mut q) = start(Some("first".into()));
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        q.on_prompt_written("launch", None);
        for case in ["withdraw", "finish", "stop"] {
            let mut q = restore(&q);
            let ask = root_question(1);
            let opened = step(&mut q, &plan, ask.clone());
            let [Event::QuestionRequested(form)] = opened.events.as_slice() else {
                panic!("expected question")
            };
            let out = if case == "withdraw" {
                step(&mut q, &plan, json!({"type":"withdraw","id":ask["id"]}))
            } else if case == "finish" {
                // A tool result can retire the question while its
                // turn is still open and other tools can still run.
                let session = q.session.clone();
                step(
                    &mut q,
                    &plan,
                    json!({"type":"event","event":{"type":"assistant",
                    "uuid":"ask","session_id":session,"blocks":[{"type":"tool_use","id":"same","name":"AskUserQuestion"}]}}),
                );
                assert_eq!(q.view().pending_questions.len(), 1);
                step(
                    &mut q,
                    &plan,
                    json!({"type":"event","event":{"type":"user",
                    "session_id":session,"blocks":[{"type":"tool_result","tool_use_id":"same","is_error":true}]}}),
                )
            } else {
                let mut out = Effects::observed(40);
                q.input(
                    Input::Stop {
                        target: StopTarget::Turn { turn: 1 },
                    },
                    40,
                    &mut out,
                )
                .unwrap();
                out
            };
            assert!(out.events.iter().any(|event| matches!(event, Event::QuestionResolved {
                request_id, outcome: QuestionOutcome::Withdrawn, .. } if request_id == &form.request_id)));
            assert!(q.view().pending_questions.is_empty());
            let replies: Vec<_> = out
                .outbound
                .iter()
                .filter_map(|w| wire::saved_line(&w.bytes))
                .filter(|line| line["op"] == "reply")
                .collect();
            if case == "withdraw" {
                assert!(out.outbound.is_empty());
            } else {
                assert_eq!(
                    replies,
                    [json!({"v":1,"op":"reply","id":ask["id"],"action":"deny"})]
                );
            }
        }
    }

    /// An assigned form reply can outlive its callback receipt, but
    /// an unassigned one can't. Use a synthetic intent to isolate
    /// malformed writes from the rest of a valid checkpoint.
    #[farhelm_testtrace::test]
    fn adoption_checks_question_writes() {
        let (mut core, start, prompt) = assigned_launch();
        let mut saved = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        let reply = json!({"v":1,"op":"reply","id":id,"action":"answer",
            "answers":{" Pick one? ":" A ", "Another?":"custom"}});
        saved.intents.push(checkpoint::RestoredIntent {
            prompt_id: None,
            joined: Vec::new(),
            client_user_message_id: None,
            start: None,
            kind: OutboundKind::QuestionResponse,
            bytes: format!("{reply}\n").into_bytes(),
        });
        let accepts = |r: &checkpoint::Restored| {
            Query::restore(r.driver.clone())
                .unwrap()
                .restore_prompts(&mut r.clone())
                .is_ok()
        };
        assert!(!accepts(&saved));
        saved.driver["requests"] = json!({"pending":[],"grants":[],"answers":[id]});
        assert!(accepts(&saved));
        let driver = Query::restore(saved.driver.clone()).unwrap();
        assert_eq!(driver.save()["requests"]["answers"], json!([id]));
        saved.intents.last_mut().unwrap().start = Some(start + prompt.len() as u64);
        assert!(accepts(&saved));
        saved.driver["requests"] = json!({"pending":[],"grants":[id]});
        assert!(!accepts(&saved));
        saved.driver.as_object_mut().unwrap().remove("requests");
        assert!(accepts(&saved));
        // An approval with this UUID would still be actionable.
        // Establish that the approval alone is a valid checkpoint.
        core.mark_sent(start);
        let mut ask = child_write(1);
        ask["id"] = json!(id);
        checkpoint::tests::stdout(&mut core, format!("{ask}\n").as_bytes(), 30);
        let mut pending = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        assert_eq!(pending.driver["requests"]["pending"][0]["callback"], id);
        assert!(accepts(&pending));
        let write = saved.intents.last().unwrap().clone();
        pending.intents.push(write.clone());
        assert!(!accepts(&pending));

        // Failure retires the callback but can't retract a write
        // already handed to the host. Only that case can survive.
        core.on_gap(core.offset(), core.offset() + 10, 40);
        assert!(matches!(core.status().phase, DriverPhase::Failed(_)));
        let mut failed = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        assert!(accepts(&failed));
        let after_prompt = failed
            .intents
            .iter()
            .position(|i| i.start == Some(start))
            .unwrap()
            + 1;
        failed.intents.insert(after_prompt, write);
        assert!(accepts(&failed));
        failed.intents[after_prompt].start = None;
        assert!(!accepts(&failed));

        // The question and custom answer have separate budgets.
        // Their combined map can exceed the viewer response limit.
        let mut large = reply.clone();
        large["answers"] = json!({("Q".repeat(63*1024)):"x".repeat(59*1024)});
        saved.intents.last_mut().unwrap().bytes = format!("{large}\n").into_bytes();
        assert!(accepts(&saved));
        for bad in [
            json!({}),
            json!({"Q":false}),
            json!({"Q":" "}),
            json!({" ":"A"}),
            json!({"Q":"A"," Q ":"B"}),
            json!({"Q":"x".repeat(128*1024)}),
            json!({"1":"A","2":"A","3":"A","4":"A","5":"A"}),
        ] {
            let mut changed = reply.clone();
            changed["answers"] = bad;
            saved.intents.last_mut().unwrap().bytes = format!("{changed}\n").into_bytes();
            assert!(!accepts(&saved));
        }
        let intent = saved.intents.last_mut().unwrap();
        intent.bytes = format!("{reply}\n").into_bytes();
        intent.kind = OutboundKind::PermissionAnswer;
        assert!(!accepts(&saved));
    }

    /// A corrupted journal mustn't answer a request that's still
    /// waiting for the user. Only an assigned Allow can outlive the
    /// adapter receipt that removed its grant from the checkpoint.
    #[farhelm_testtrace::test]
    fn adoption_checks_allow_writes() {
        let (mut core, start, prompt) = assigned_launch();
        core.mark_sent(start);
        let ask = child_write(1);
        checkpoint::tests::stdout(&mut core, format!("{ask}\n").as_bytes(), 30);
        let saved = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        let accepts = |r: &checkpoint::Restored| {
            Query::restore(r.driver.clone())
                .unwrap()
                .restore_prompts(&mut r.clone())
                .is_ok()
        };
        let id = &ask["id"];
        assert_eq!(&saved.driver["requests"]["pending"][0]["callback"], id);
        assert!(accepts(&saved));
        let reply = json!({"v":1,"op":"reply","id":id,"action":"allow"});
        for position in [None, Some(start + prompt.len() as u64)] {
            let mut attempt = saved.clone();
            attempt.intents.push(checkpoint::RestoredIntent {
                prompt_id: None,
                joined: Vec::new(),
                client_user_message_id: None,
                start: position,
                kind: OutboundKind::PermissionAnswer,
                bytes: format!("{reply}\n").into_bytes(),
            });
            assert!(!accepts(&attempt));
            attempt.driver["requests"] = json!({"pending":[],"grants":[],"answers":[id]});
            assert!(!accepts(&attempt));
            attempt.driver["requests"] = json!({"pending":[],"grants":[id]});
            assert!(accepts(&attempt));
            attempt.driver.as_object_mut().unwrap().remove("requests");
            assert_eq!(accepts(&attempt), position.is_some());
        }
    }

    /// A supervisor restart between a click and the host's receipt
    /// must never send the same decision a second time.
    #[farhelm_testtrace::test]
    fn adoption_preserves_the_assigned_approval() {
        use farhelm_proto::direct_agent::DirectAgentOutput::Snapshot;
        let (mut core, start, prompt) = assigned_launch();
        core.mark_sent(start);
        let ask = child_write(1);
        checkpoint::tests::stdout(&mut core, format!("{ask}\n").as_bytes(), 30);
        let Snapshot(view) = core.snapshot() else {
            panic!("expected snapshot")
        };
        let [wait] = view.pending_permissions.as_slice() else {
            panic!("expected one approval")
        };
        assert!(wait.child && wait.tool_call.is_none());
        core.on_input(approve(&wait.request_id), 31).unwrap();
        let offset = start + prompt.len() as u64;
        assert!(core.assign(offset));
        let (position, bytes) = core.next_unsent().unwrap();
        assert_eq!(position, offset);
        assert_eq!(
            wire::saved_line(&bytes),
            Some(json!({"v":1,"op":"reply","id":ask["id"],"action":"allow"}))
        );
        check_assigned(core, position, bytes, DriverPhase::Ready);
    }

    /// A waiting child takes priority over the visible runners. Its
    /// siblings still count, even the one displaced from the roster.
    /// Restoring the driver or answering just one of two requests
    /// mustn't make the child look busy again.
    #[farhelm_testtrace::test]
    fn waiting_child_preserves_sibling_activity() {
        use farhelm_proto::direct_agent::{DirectAgentOutput::SubagentsUpdated, SubagentState};
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        let start = |n, run: &str| {
            json!({"type":"event","event":{"type":"system",
            "session_id":session,"subtype":"task_started","task_type":"local_agent",
            "task_id":format!("child-{n}"),"run_id":run}})
        };
        for n in 1..=4 {
            step(&mut q, &plan, start(n, "1"));
        }
        let running = q.view().subagents;
        assert_eq!(running.background_count, 4);
        assert_eq!(running.overflow, 1);
        assert_eq!(running.rows[2].key, 3);
        let live = step(&mut q, &plan, child_write(4));
        let waiting = q.view().subagents;
        assert!(matches!(live.events.last(), Some(SubagentsUpdated(s)) if s == &waiting));
        assert_eq!(waiting.background_count, 3);
        assert_eq!(waiting.overflow, 1);
        assert_eq!(waiting.rows[2].key, 4);
        assert_eq!(waiting.rows[2].state, SubagentState::Waiting);
        assert_eq!(waiting.rows[2].started_at_ms, Some(30));
        let mut another = child_write(5);
        another["agentID"] = json!("child-4");
        step(&mut q, &plan, another);
        let mut q = restore(&q);
        q.requests.validate(q.run_tag).unwrap();
        assert_eq!(q.open_work().waiting, 2);
        assert_eq!(q.view().subagents, waiting);
        let withdraw = |n| json!({"type":"withdraw","id":child_write(n)["id"]});
        step(&mut q, &plan, withdraw(4));
        assert_eq!(q.view().subagents, waiting);
        let mut out = Effects::observed(40);
        let id = &q.view().pending_permissions[0].request_id;
        q.input(approve(id), 40, &mut out).unwrap();
        assert!(matches!(out.events.last(), Some(SubagentsUpdated(s)) if s == &running));
        assert_eq!(q.view().subagents, running);

        // A wait before the start can cover its first run only.
        step(&mut q, &plan, child_write(6));
        step(&mut q, &plan, start(6, "1"));
        assert_eq!(q.view().subagents.background_count, 4);
        step(&mut q, &plan, start(6, "2"));
        assert_eq!(q.view().subagents.background_count, 5);
        let mut current = child_write(7);
        current["agentID"] = json!("child-6");
        step(&mut q, &plan, current);
        assert_eq!(q.view().subagents.background_count, 4);
        let live = step(&mut q, &plan, withdraw(7));
        assert!(matches!(live.events.last(), Some(SubagentsUpdated(s)) if s.background_count == 5));
        assert_eq!(q.open_work().waiting, 1);
    }

    /// Callback delivery can overtake the event stream. Once the
    /// previous run has ended, even an orphan without an ID, a new
    /// request must follow the next run through adoption.
    #[farhelm_testtrace::test]
    fn approval_between_child_runs() {
        use farhelm_proto::direct_agent::SubagentState;
        for old in [None, Some("1")] {
            let (plan, mut q) = opening();
            step(
                &mut q,
                &plan,
                json!({"type":"mode","mode":"auto","refused":false}),
            );
            let session = q.session.clone();
            let event = |mut e: Value| {
                e["session_id"] = json!(session);
                e["type"] = json!("system");
                json!({"type":"event","event":e})
            };
            for n in 1..=3 {
                step(
                    &mut q,
                    &plan,
                    event(
                        json!({"subtype":"task_notification","task_id":format!("failed-{n}"),
                    "task_type":"local_agent","run_id":"1","status":"failed"}),
                    ),
                );
            }
            let mut ended = json!({"subtype":"task_notification","task_id":"child-4","task_type":"local_agent"});
            if let Some(id) = old {
                ended["run_id"] = json!(id);
                ended["status"] = json!("completed");
            } else {
                ended["status"] = json!("stopped");
                ended["reason"] = json!("unfinished_at_resume");
            }
            step(&mut q, &plan, event(ended));
            let view = q.view().subagents;
            assert_eq!(view.rows.len(), 3);
            assert!(view.rows.iter().all(|r| r.state == SubagentState::Failed));
            assert_eq!(view.background_count, 0);
            step(&mut q, &plan, child_write(4));
            assert_eq!(q.open_work().waiting, 1);
            let mut q = restore(&q);
            step(
                &mut q,
                &plan,
                event(json!({"subtype":"task_started","task_id":"child-4","run_id":"2"})),
            );
            let view = q.view().subagents;
            assert_eq!(view.rows[2].state, SubagentState::Waiting);
            assert_eq!(view.rows[2].key, 4);
            assert_eq!(view.overflow, 1);
            assert_eq!(view.background_count, 0);
        }
    }

    /// Losing the run number under pressure would let a stale wait
    /// suppress the only remaining evidence of background work.
    #[farhelm_testtrace::test]
    fn pending_approval_pins_task_identity() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        let start = |run: &str| {
            json!({"type":"event","event":{"type":"system","session_id":session,
            "subtype":"task_started","task_type":"local_agent","task_id":"child-1","run_id":run}})
        };
        step(&mut q, &plan, child_write(1));
        step(&mut q, &plan, start("1"));
        assert_eq!(q.open_work().waiting, 1);
        assert_eq!(q.view().subagents.background_count, 0);
        for n in 1..=257 {
            step(
                &mut q,
                &plan,
                json!({"type":"event","event":{"type":"system","session_id":session,
                "subtype":"task_notification","task_id":format!("child-{n}"),"run_id":"1","status":"completed"}}),
            );
        }
        assert!(q.view().subagents.rows.is_empty());
        step(&mut q, &plan, start("2"));
        let view = q.view().subagents;
        assert_eq!(view.rows[0].key, 1);
        assert_eq!(view.background_count, 1);
        assert!(!view.incomplete);
        assert_eq!(q.open_work().waiting, 1);
    }

    /// A child can ask between root turns. Withdrawing one ask must
    /// leave the other addressable, even across a driver checkpoint.
    #[farhelm_testtrace::test]
    fn independent_child_approvals() {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        for n in 1..=2 {
            let out = step(&mut q, &plan, child_write(n));
            assert!(out.outbound.is_empty());
            assert!(
                matches!(out.events.as_slice(),[Event::PermissionRequested(r)] if r.child && r.requested_at_ms == Some(30))
            );
        }
        assert!(q.available());
        assert_eq!(q.open_work().waiting, 2);
        let waits = q.view().pending_permissions;
        assert_ne!(waits[0].request_id, waits[1].request_id);
        let mut q = restore(&q);
        q.requests.validate(q.run_tag).unwrap();
        assert_eq!(q.view().pending_permissions, waits);
        let withdrawn = step(
            &mut q,
            &plan,
            json!({"type":"withdraw","id":child_write(1)["id"]}),
        );
        assert!(withdrawn.outbound.is_empty());
        assert!(
            matches!(withdrawn.events.as_slice(),[Event::PermissionResolved{request_id,..}] if request_id == &waits[0].request_id)
        );
        let mut out = Effects::observed(40);
        assert!(
            q.input(approve(&waits[0].request_id), 40, &mut out)
                .is_err()
        );
        let id = &waits[1].request_id;
        assert!(
            q.input(
                Input::RespondPermission {
                    request_id: id.clone(),
                    option_id: "always".into()
                },
                40,
                &mut out
            )
            .is_err()
        );
        assert_eq!(q.view().pending_permissions, waits[1..]);
        q.input(approve(id), 40, &mut out).unwrap();
        assert!(q.input(approve(id), 40, &mut out).is_err());
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].kind, OutboundKind::PermissionAnswer);
        assert_eq!(
            wire::saved_line(&out.outbound[0].bytes).unwrap()["id"],
            child_write(2)["id"]
        );
        assert_eq!(q.open_work().waiting, 0);
        let mut q = restore(&q);
        let refused = step(
            &mut q,
            &plan,
            json!({"type":"reply","id":child_write(2)["id"],"found":true,"behavior":"deny"}),
        );
        assert!(
            matches!(refused.events.as_slice(),[Event::Notice{kind:NoticeKind::Warning,text}] if text.contains("didn't accept"))
        );
        assert!(q.requests.is_empty() && q.available());
    }

    /// The same name can describe a server tool. Only the supported
    /// built-in shape may wait for a person, and Stop must deny that
    /// one call without interrupting another agent.
    #[farhelm_testtrace::test]
    fn child_write_requires_the_complete_action() {
        let (plan, mut q) = opening();
        let early = step(&mut q, &plan, child_write(20));
        assert_eq!(
            wire::saved_line(&early.outbound[0].bytes).unwrap()["action"],
            "deny"
        );
        assert!(q.requests.is_empty());
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available());
        let mut root = child_write(21);
        root.as_object_mut().unwrap().remove("agentID");
        let denied = step(&mut q, &plan, root);
        assert_eq!(
            wire::saved_line(&denied.outbound[0].bytes).unwrap()["action"],
            "deny"
        );
        assert!(q.requests.is_empty());
        for (i, change) in [
            json!({"name":"Edit"}),
            json!({"input":{"file_path":"/work/a"}}),
            json!({"input":{"file_path":"a","content":"new"}}),
            json!({"input":{"file_path":"/work/a","content":"new","extra":true}}),
            json!({"mcpServer":{"source":"project","name":"files"}}),
            json!({"defaultToNo":true}),
        ]
        .into_iter()
        .enumerate()
        {
            let mut ask = child_write(i as u64 + 2);
            ask.as_object_mut()
                .unwrap()
                .extend(change.as_object().unwrap().clone());
            let out = step(&mut q, &plan, ask.clone());
            assert_eq!(out.outbound.len(), 1);
            assert_eq!(
                wire::saved_line(&out.outbound[0].bytes),
                Some(json!({"v":1,"op":"reply","action":"deny","id":ask["id"]}))
            );
            assert!(q.requests.is_empty() && q.available());
        }
        step(&mut q, &plan, child_write(1));
        let wait = q.view().pending_permissions.pop().unwrap();
        let mut out = Effects::observed(40);
        q.input(
            Input::Stop {
                target: StopTarget::Request {
                    request_id: wait.request_id,
                },
            },
            40,
            &mut out,
        )
        .unwrap();
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(
            wire::saved_line(&out.outbound[0].bytes),
            Some(json!({"v":1,"op":"reply","action":"deny","id":child_write(1)["id"]}))
        );
        assert!(q.requests.is_empty() && q.available());
    }

    /// An outstanding grant still needs a receipt slot. Only the
    /// adapter's confirmation frees it for another request, which can
    /// then reuse the settled SDK ID with a new viewer handle.
    #[farhelm_testtrace::test]
    fn approval_receipt_releases_one_slot() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        for n in 1..=8 {
            assert!(step(&mut q, &plan, child_write(n)).outbound.is_empty());
        }
        assert_eq!(q.open_work().waiting, 8);
        let first = q.view().pending_permissions[0].request_id.clone();
        let mut out = Effects::observed(40);
        q.input(approve(&first), 40, &mut out).unwrap();
        assert_eq!(q.open_work().waiting, 7);
        let denied = step(&mut q, &plan, child_write(9));
        assert_eq!(
            wire::saved_line(&denied.outbound[0].bytes).unwrap()["action"],
            "deny"
        );
        let receipt = step(
            &mut q,
            &plan,
            json!({"type":"reply","id":child_write(1)["id"],"found":true,"behavior":"allow"}),
        );
        assert!(receipt.is_empty() && q.available());
        let mut next = child_write(10);
        next["requestId"] = child_write(1)["requestId"].clone();
        assert!(step(&mut q, &plan, next).outbound.is_empty());
        assert_eq!(q.open_work().waiting, 8);
        assert!(q.input(approve(&first), 41, &mut out).is_err());
        assert_eq!(out.outbound.len(), 1);

        // A second callback with the same live SDK ID cannot be
        // resolved by dropping the newest request for lack of space.
        let mut duplicate = child_write(11);
        duplicate["requestId"] = child_write(1)["requestId"].clone();
        assert!(step(&mut q, &plan, duplicate).outbound.is_empty());
        assert_eq!(q.failure.as_deref(), Some(INVALID));
        assert!(q.requests.is_empty());
    }

    /// Two actions can each fit and still overflow the snapshot.
    /// The first stays whole until a gap invalidates the promise.
    #[farhelm_testtrace::test]
    fn child_approval_budget_and_gap() {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        for n in 1..=2 {
            let mut ask = child_write(n);
            ask["input"]["content"] =
                json!("x".repeat(super::super::acp::MAX_PENDING_PERMISSION_BYTES / 2));
            let out = step(&mut q, &plan, ask);
            if n == 1 {
                assert!(out.outbound.is_empty());
            } else {
                assert_eq!(
                    wire::saved_line(&out.outbound[0].bytes).unwrap()["action"],
                    "deny"
                );
                assert!(
                    matches!(out.events.as_slice(),[Event::Notice{text,..}] if text.contains("too many"))
                );
            }
        }
        let waits = q.view().pending_permissions;
        assert_eq!(waits.len(), 1);
        let id = &waits[0].request_id;
        step(&mut q, &plan, child_write(3));
        let mut sent = Effects::observed(35);
        let second = q.view().pending_permissions[1].request_id.clone();
        q.input(approve(&second), 35, &mut sent).unwrap();
        assert_eq!(sent.outbound.len(), 1);
        let mut out = Effects::observed(40);
        q.on_gap(&[], &plan, 40, &mut out);
        assert!(
            out.events.iter().any(
                |e| matches!(e, Event::Notice { text, .. } if text.contains("couldn't confirm"))
            )
        );
        assert!(
            out.events
                .iter()
                .any(|e| matches!(e,Event::PermissionResolved{request_id,..} if request_id == id))
        );
        assert!(q.view().pending_permissions.is_empty());
        assert!(q.input(approve(id), 41, &mut out).is_err());
        q.input(
            Input::Stop {
                target: StopTarget::Request {
                    request_id: id.clone(),
                },
            },
            42,
            &mut out,
        )
        .unwrap();
        assert!(out.outbound.is_empty());
    }

    /// An unchecked call must reach a person or be declined. Explain
    /// both the sandbox refusal and missing check without copying the
    /// command into the warning.
    #[farhelm_testtrace::test]
    fn unchecked_call_is_denied_once() {
        use farhelm_proto::direct_agent::DirectAgentOutput;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available());
        let id = "f511e128-2428-4b38-bb6e-e49c6807a856";
        let out = step(
            &mut q,
            &plan,
            json!({
                "type":"request","id":id,"requestId":"sdk","toolUseID":"call",
                "name":"Bash","input":{"command":"private","dangerouslyDisableSandbox":true},
                "autoModeUnchecked":true
            }),
        );
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(
            wire::saved_line(&out.outbound[0].bytes),
            Some(json!({"v":1,"op":"reply","id":id,"action":"deny"}))
        );
        assert!(
            matches!(out.events.as_slice(), [DirectAgentOutput::Notice{kind:NoticeKind::Warning,text}]
            if text.contains("sandbox exception") && text.contains("auto mode") && !text.contains("private"))
        );
        assert!(q.available());
    }

    /// A duplicate request ID breaks the protocol even after setup.
    /// A later exit mustn't hide the reason from a returning viewer.
    #[farhelm_testtrace::test]
    fn callback_collision_survives_exit() {
        use crate::direct_agent::driver::SessionEnd;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        step(&mut q, &plan, json!({"type":"refused","reason":"size"}));
        assert!(q.available());
        let mut out = step(
            &mut q,
            &plan,
            json!({"type":"refused","reason":"collision"}),
        );
        assert!(out.withdraw_unsent);
        q.on_end(SessionEnd::AgentEnded, 40, &mut out);
        assert!(
            matches!(restore(&q).phase(), DriverPhase::Failed(reason) if reason.contains("pending request ID"))
        );
    }

    /// An adopted child counts independently of a root prompt.
    /// Loss withdraws the count, while exit removes uncertainty too.
    #[farhelm_testtrace::test]
    fn task_activity_across_adoption() {
        use farhelm_proto::direct_agent::DirectAgentOutput::SubagentsUpdated;
        let (plan, mut q) = opening();
        let event = json!({"type":"event","event":{"type":"system","session_id":q.session,
            "subtype":"task_started","task_id":"a","run_id":"1","task_type":"local_agent"}});
        let out = step(&mut q, &plan, event);
        let view = q.view();
        assert_eq!(view.subagents.background_count, 1);
        assert!(view.turn.is_none());
        assert!(matches!(&out.events[..], [SubagentsUpdated(s)] if s == &view.subagents));
        let mut q = restore(&q);
        assert_eq!(q.view().subagents, view.subagents);
        let mut out = Effects::default();
        q.on_gap(&[], &plan, 32, &mut out);
        assert!(q.view().subagents.incomplete);
        assert_eq!(q.view().subagents.background_count, 0);
        q.on_end(
            crate::direct_agent::driver::SessionEnd::AgentEnded,
            33,
            &mut out,
        );
        assert_eq!(q.view().subagents, Default::default());
    }

    /// A child retry is informational even without a parent tool ID.
    /// Don't use it to start a turn or interrupt the root's preview.
    #[farhelm_testtrace::test]
    fn child_retry_preserves_root_preview() {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        let retry = |id: &str, parent: Option<&str>| {
            json!({"type":"event","event":{
                "type":"tool_progress","session_id":session,"uuid":id,"tool_use_id":"tool",
                "parent_tool_use_id":parent,"subagent_retry":{"agent_id":"child","attempt":1,"max_retries":2}
            }})
        };
        let first = step(&mut q, &plan, retry("first", None));
        assert!(
            matches!(&first.events[..], [Event::Notice { kind: NoticeKind::Info, text }] if text.contains("subagent"))
        );
        assert!(q.view().turn.is_none());
        let stream = |id: &str, kind: &str| {
            json!({"type":"event","event":{
                "type":"stream_event","session_id":session,"uuid":id,"kind":kind,
                "message_id":"m","index":0,"text":"part"
            }})
        };
        step(&mut q, &plan, stream("a", "message_start"));
        let preview = step(&mut q, &plan, stream("b", "content_block_start"));
        assert!(matches!(
            &preview.events[..],
            [Event::AssistantTextDelta { .. }]
        ));
        assert!(step(&mut q, &plan, retry("", None)).is_empty());
        let child = retry("second", Some("parent"));
        let out = step(&mut q, &plan, child.clone());
        assert_eq!(out.events, first.events);
        let mut q = restore(&q);
        assert!(step(&mut q, &plan, child).is_empty());
        let next = step(&mut q, &plan, stream("c", "content_block_delta"));
        assert!(matches!(
            &next.events[..],
            [Event::AssistantTextDelta { .. }]
        ));
    }

    /// An update that Farhelm doesn't know must never put anything in the
    /// conversation. Claude Code can add one at any time, and one sent
    /// around every prompt put a useless notice in each new session (found
    /// in v0.49.0-rc.7). The log is then the only trace, so it names each
    /// kind once, up to a limit, even if another came first. It holds
    /// nothing else, since the event can carry private content. Kinds that
    /// Farhelm leaves out on purpose aren't logged either.
    #[farhelm_testtrace::test]
    fn unknown_updates_are_only_logged() {
        let capture = farhelm_testtrace::current_capture().unwrap();
        let before = capture.snapshot().unwrap().events().len();
        let logged = || {
            let logs = capture.snapshot().unwrap();
            logs.events()[before..]
                .iter()
                .map(|event| {
                    assert_eq!(event.fields.len(), 2);
                    assert_eq!(event.fields["message"], "Unhandled Claude update");
                    event.fields["name"].to_string()
                })
                .collect::<Vec<_>>()
        };
        let (plan, mut q) = opening();
        let update = |name: Option<&str>| json!({"type":"event","event":{"type":"unknown","name":name,"detail":"private"}});
        let heartbeat = json!({"type":"event","event":{
            "type":"tool_progress","tool_use_id":"t","parent_tool_use_id":null,
            "elapsed_time_seconds":31,"heartbeat":true,"task_id":"task"
        }});
        assert!(step(&mut q, &plan, heartbeat).is_empty());
        for name in [
            "rate_limit_event",
            "tool_use_summary",
            "auth_status",
            "prompt_suggestion",
            "command_lifecycle",
            "active_goal",
            "autocompact_state",
        ] {
            assert!(step(&mut q, &plan, update(Some(name))).is_empty(), "{name}");
        }
        assert!(logged().is_empty());

        for name in [Some("future"), Some("future"), Some("another"), None] {
            assert!(step(&mut q, &plan, update(name)).is_empty(), "{name:?}");
        }
        assert_eq!(logged(), ["future", "another", "unknown"]);
        assert!(step(&mut restore(&q), &plan, update(Some("future"))).is_empty());
        assert_eq!(logged().len(), 4);

        for n in 0..2 * MAX_UNKNOWN_KINDS {
            let name = format!("kind_{}", "x".repeat(n));
            assert!(step(&mut q, &plan, update(Some(&name))).is_empty());
        }
        // The restored copy logged one name of its own.
        assert_eq!(logged().len(), MAX_UNKNOWN_KINDS + 1);
    }

    /// A conflicting startup report must interrupt once before the first
    /// turn. An ordinary refusal without a reported mode has no such target.
    #[farhelm_testtrace::test]
    fn refused_mode_latches_bypass() {
        let (plan, mut q) = opening();
        let conflict = json!({"type":"mode","mode":"bypassPermissions","refused":false});
        let out = step(&mut q, &plan, conflict.clone());
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].kind, OutboundKind::Cancel);
        assert_eq!(q.failure.as_deref(), Some(MODE));
        let mut adopted = restore(&q);
        assert!(adopted.view().yolo_latched);
        assert!(step(&mut adopted, &plan, conflict).outbound.is_empty());

        let (plan, mut q) = opening();
        let refusal = step(&mut q, &plan, json!({"type":"mode","refused":true}));
        assert!(q.failure.is_some() && refusal.outbound.is_empty());
    }

    /// A .wav file is an ordinary attachment until the sender marks it
    /// as dictation. Admission builds a prompt with an empty recording
    /// list before deciding whether to send it now or queue it. A missed
    /// refusal would silently turn dictation into a file in either case.
    #[farhelm_testtrace::test]
    fn recordings_are_refused_before_dispatch_or_queueing() {
        use farhelm_proto::direct_agent::{DirectAgentOutput, PromptRecording};

        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let paths = vec![
            String::from("/folder/note.wav"),
            "/folder/a \"quote\".png".into(),
        ];
        let prompt = |id: &str, recordings| Input::SendPrompt {
            synthetic: false,
            text: String::new(),
            attachments: paths.clone(),
            recordings,
            prompt_id: id.into(),
            intent: Default::default(),
            steer_turn: None,
        };
        let refuse = |q: &mut Query, id: &str, now| {
            let recording = PromptRecording {
                attachment: 0,
                duration_ms: 1000,
                instruction: None,
            };
            let mut out = Effects::observed(now);
            let error = q
                .input(prompt(id, vec![recording]), now, &mut out)
                .unwrap_err();
            assert!(error.contains("recordings"), "{error}");
            assert!(out.events.is_empty() && out.outbound.is_empty() && q.queue.is_empty());
        };
        assert!(q.available());
        refuse(&mut q, "idle", 40);
        assert!(q.available());

        // With no typed text, the first path starts the message. The
        // echo still carries the original attachments and empty text.
        let mut out = Effects::observed(41);
        q.input(prompt("files", vec![]), 41, &mut out).unwrap();
        assert_eq!(out.outbound.len(), 1);
        let send: Value = serde_json::from_slice(&out.outbound[0].bytes).unwrap();
        assert_eq!(
            send["text"],
            r#"Attached file path: "/folder/note.wav"
Attached file path: "/folder/a \"quote\".png""#
        );
        let Some(DirectAgentOutput::UserPrompt {
            text,
            attachments,
            recordings,
            ..
        }) = out.events.first()
        else {
            panic!("expected the prompt echo before the turn started");
        };
        assert_eq!(attachments, &paths);
        assert!(text.is_empty() && recordings.is_empty());

        assert!(!q.available());
        refuse(&mut q, "busy", 42);
        assert!(!q.available());
    }

    /// A discarded interrupt has no future receipt. Keep the queue
    /// retractable until the turn ends and the next handoff is attempted.
    #[farhelm_testtrace::test]
    fn discarded_interrupt_does_not_strand_queue() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let mut out = Effects::observed(40);
        q.input(send("one"), 40, &mut out).unwrap();
        let sdk = out.outbound[0].client_user_message_id.clone().unwrap();
        q.input(send("two"), 41, &mut out).unwrap();
        q.input(
            Input::Stop {
                target: StopTarget::Turn { turn: 1 },
            },
            42,
            &mut out,
        )
        .unwrap();
        assert_eq!(out.outbound[1].kind, OutboundKind::Cancel);
        let mut lost = Effects::default();
        q.on_undelivered(OutboundKind::Cancel, &plan, &mut lost);
        assert!(lost.is_empty() && q.queued("two"));
        let result = json!({"type":"event","event":{"type":"result","session_id":q.session,"result_index":0,
            "queued_turn_count":0,"user_message_uuid":sdk,"subtype":"success","is_error":false}});
        let released = step(&mut q, &plan, result);
        assert_eq!(released.outbound[0].prompt_id.as_deref(), Some("two"));
    }

    /// Use actual framed replies and inspect every resulting write so
    /// a duplicate Open or a premature prompt fails the test.
    pub(super) fn step(query: &mut Query, plan: &LaunchPlan, mut frame: Value) -> Effects {
        frame["v"] = query.adapter_version.into();
        let mut out = Effects::observed(30);
        query.line(&serde_json::to_vec(&frame).unwrap(), plan, 30, &mut out);
        out
    }

    /// Stop just before Guarded is confirmed, with a live command
    /// catalog and one outstanding mode request.
    fn opening() -> (LaunchPlan, Query) {
        start(None)
    }

    /// Use a different ID from the session, as the prompt record does.
    fn start(text: Option<String>) -> (LaunchPlan, Query) {
        let (plan, mut q) = before_catalog(text);
        let out = step(&mut q, &plan, catalog());
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(
            serde_json::from_slice::<Value>(&out.outbound[0].bytes).unwrap()["op"],
            "auto"
        );
        assert!(q.clear_available && !q.available());
        (plan, q)
    }

    /// Stop after Open so tests can interleave a notification with
    /// the catalog reply that normally comes next.
    fn before_catalog(text: Option<String>) -> (LaunchPlan, Query) {
        before_catalog_on(text, 1)
    }

    /// Exercise each wire version through the same guarded handshake.
    pub(super) fn before_catalog_on(text: Option<String>, version: u8) -> (LaunchPlan, Query) {
        let plan = LaunchPlan {
            initial_prompt: text,
            conversation: None,
            ..fixture_plan()
        };
        let mut out = Effects::observed(10);
        let mut q = Query::new(1, installation());
        q.adapter_version = version;
        if plan.initial_prompt.is_some() {
            q.set_initial_id("launch".into());
        }
        q.begin(&plan, &mut out);
        assert_eq!(out.outbound.len(), 1);
        let out = step(&mut q, &plan, json!({"type":"loaded","version":"0.3.354"}));
        assert_eq!(out.outbound.len(), 1);
        let open: Value = serde_json::from_slice(&out.outbound[0].bytes).unwrap();
        assert_eq!(open["session"], q.session);
        (plan, q)
    }

    /// A compatible catalog that would normally trigger an auto request.
    pub(super) fn catalog() -> Value {
        json!({"type":"catalog","version":"2.1.354","hooks":true,"clear":true,
            "active":"m","models":[{"value":"pro","resolvedModel":"m","supportsAutoMode":true,"supportedEffortLevels":["high"]}]})
    }

    /// The host position tests need a ready query with an empty prompt
    /// ledger. Keep their handshake identical to the driver's compact tests.
    pub(in crate::direct_agent) fn ready_for_compact() -> Core {
        let (plan, q) = super::compact::tests::ready(super::wire::VERSION);
        Core::fresh(plan, PROTOCOL_CLAUDE, Box::new(q), vec![])
    }

    /// An early init must survive adoption. A catalog that disagrees
    /// must fail before even the next setup write.
    #[farhelm_testtrace::test]
    fn early_init_binds_catalog() {
        let (plan, mut q) = before_catalog(None);
        let init = json!({"type":"event","event":{"type":"system","subtype":"init",
            "session_id":q.session,"cwd":plan.cwd,"model":"other","permissionMode":"auto"}});
        assert!(step(&mut q, &plan, init).is_empty());
        assert_eq!(q.first_model.as_deref(), Some("other"));
        let mut q = restore(&q);
        assert!(step(&mut q, &plan, catalog()).outbound.is_empty());
        assert_eq!(q.failure.as_deref(), Some(MODEL));
    }

    /// Simulate just the driver portion of adoption, without a host.
    fn restore(q: &Query) -> Query {
        let mut saved: Query = serde_json::from_slice(&serde_json::to_vec(q).unwrap()).unwrap();
        saved.queue.restore().unwrap();
        saved
    }

    /// The catalog can change while authorization is outstanding.
    /// A later Mode reply must neither undo that change nor reopen the Query.
    #[farhelm_testtrace::test]
    fn adopt_during_setup_and_during_prompt() {
        let (plan, mut q) = opening();
        let session = q.session.clone();
        let change = json!({"type":"event","event":{"type":"system","subtype":"commands_changed","session_id":session,"clear":false}});
        assert!(step(&mut q, &plan, change).outbound.is_empty());
        let mut q = restore(&q);
        assert_eq!(q.deadline(), Some(60_030));
        let mode = json!({"type":"mode","mode":"auto","refused":false});
        assert!(step(&mut q, &plan, mode).outbound.is_empty());
        assert!(q.available() && !q.clear_available && !q.confirmed);
        let prompt = QueuedPrompt {
            prompt_id: Some("local".into()),
            synthetic: false,
            text: "hello".into(),
            attachments: vec![],
            recordings: vec![],
            intent: Default::default(),
            steer_turn: None,
        };
        let mut out = Effects::observed(40);
        q.dispatch(&[prompt], 40, &mut out).unwrap();
        assert_eq!(out.outbound.len(), 1);
        let send: Value = serde_json::from_slice(&out.outbound[0].bytes).unwrap();
        assert_eq!(send["session"], session);
        let mut q = restore(&q);
        assert!(!q.available() && !q.confirmed);
        assert_eq!(q.unconfirmed_conversation(), Some(session.as_str()));
        assert!(q.view().conversation.is_none());
        let result = json!({"type":"event","event":{"type":"result","session_id":session,"result_index":0,
            "queued_turn_count":0,"user_message_uuid":send["id"],"subtype":"success","is_error":false}});
        let out = step(&mut q, &plan, result);
        assert_eq!(out.read_prompts, ["local"]);
        assert!(out.outbound.is_empty() && q.confirmed && q.available());
        assert_eq!(q.unconfirmed_conversation(), None);
        assert_eq!(q.view().conversation, Some(session));
    }

    /// A command that never reached the SDK leaves the old conversation
    /// intact. Only a refusal naming that command can release a waiter.
    #[farhelm_testtrace::test]
    fn clear_refusal_restores_the_confirmed_target() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        q.confirmed = true;
        let session = q.session.clone();
        let mut out = Effects::observed(40);
        q.input(Input::NewConversation, 40, &mut out).unwrap();
        let id = q.clearing.as_ref().unwrap().id.clone();
        assert_eq!(out.outbound.len(), 1);
        q.input(send("wait"), 41, &mut out).unwrap();
        let mut q = restore(&q);
        let other = uuid::Uuid::new_v4().to_string();
        let refused = |id: &str| json!({"type":"clear_refused","id":id});
        assert!(step(&mut q, &plan, refused(&other)).outbound.is_empty());
        assert_eq!(q.unconfirmed_conversation(), Some(session.as_str()));
        assert!(q.view().conversation.is_none() && q.queued("wait"));
        let out = step(&mut q, &plan, refused(&id));
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("wait"));
        assert_eq!(q.view().conversation, Some(session));
        assert_eq!(q.unconfirmed_conversation(), None);
    }

    /// On cold Restart the saved ID has already passed preflight. A
    /// refused Clear before the first new prompt must restore that ID,
    /// even if the supervisor was replaced while awaiting the refusal.
    #[farhelm_testtrace::test]
    fn refused_clear_restores_a_cold_resume_after_adoption() {
        use crate::direct_agent::prompts::PromptRecord;
        let plan = LaunchPlan {
            conversation: Some(uuid::Uuid::new_v4().to_string()),
            restart: true,
            initial_prompt: None,
            ..fixture_plan()
        };
        let mut q = Query::new(1, installation());
        q.begin(&plan, &mut Effects::observed(10));
        // A resume needs independent confirmation of both the saved
        // session and its folder before the driver may send Open.
        let loaded = json!({"type":"loaded","version":"0.3.354",
            "session":plan.conversation,"cwd":plan.cwd});
        let open = step(&mut q, &plan, loaded);
        assert_eq!(open.outbound.len(), 1, "{:?}", q.failure);
        let command: Value = serde_json::from_slice(&open.outbound[0].bytes).unwrap();
        assert_eq!(command["op"], "open");
        assert_eq!(command["resume"], json!(plan.conversation));
        step(&mut q, &plan, catalog());
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available() && q.resuming && !q.confirmed);
        q.input(Input::NewConversation, 40, &mut Effects::observed(40))
            .unwrap();
        let id = q.clearing.as_ref().unwrap().id.clone();
        let mut q = restore(&q);
        q.validate(&plan, &PromptRecord::new("prior".into()))
            .unwrap();
        assert_eq!(q.unconfirmed_conversation(), plan.conversation.as_deref());
        // A host receipt can trail a journal gap across adoption. Even
        // proof that this command never ran cannot recover the missing output.
        let mut lost = restore(&q);
        lost.validate(&plan, &PromptRecord::new("prior".into()))
            .unwrap();
        lost.on_gap(&[], &plan, 41, &mut Effects::observed(41));
        assert!(lost.clearing.is_some() && lost.resuming);
        lost.on_undelivered(
            OutboundKind::NewConversation,
            &plan,
            &mut Effects::observed(42),
        );
        assert!(lost.clearing.is_none());
        let mut adopted = restore(&lost);
        adopted
            .validate(&plan, &PromptRecord::new("prior".into()))
            .unwrap();
        assert_eq!(
            adopted.unconfirmed_conversation(),
            plan.conversation.as_deref()
        );
        assert!(adopted.view().conversation.is_none());

        step(&mut q, &plan, json!({"type":"clear_refused","id":id}));
        assert_eq!(q.unconfirmed_conversation(), None);
        assert_eq!(q.view().conversation, plan.conversation);
    }

    /// An unanswered command may have reached Claude. Keep the old ID
    /// withdrawn and the waiting text recoverable even across adoption.
    #[farhelm_testtrace::test]
    fn late_clear_never_releases_waiters() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        q.confirmed = true;
        let mut out = Effects::observed(40);
        q.input(Input::NewConversation, 40, &mut out).unwrap();
        let reset = json!({"type":"event","event":{"type":"conversation_reset",
            "session_id":q.session,"new_conversation_id":uuid::Uuid::new_v4().to_string(),
            "user_message_uuid":q.clearing.as_ref().unwrap().id}});
        q.input(send("wait"), 41, &mut out).unwrap();
        for timeout in [false, true] {
            let mut q = restore(&q);
            let mut expired = Effects::observed(60_040);
            if timeout {
                q.expire(60_040, &mut expired);
                assert!(expired.withdraw_unsent && expired.outbound.is_empty());
                assert!(q.deadline().is_none() && q.view().conversation.is_none());
                assert!(q.input(send("late"), 60_041, &mut expired).is_err());
            }
            let mut q = restore(&q);
            let out = step(&mut q, &plan, reset.clone());
            assert!(out.fresh_transcript && out.outbound.is_empty());
            assert!(q.awaiting_root() && q.unconfirmed_conversation().is_some());
            assert_eq!(expired.dropped_prompts.len() + out.dropped_prompts.len(), 1);
            assert!(!q.queued("wait"));
        }
    }

    /// Reset always retires the old transcript. Only a matching command
    /// or an omitted trigger can release the viewer's held messages, even
    /// when the supervisor that observed the reset has been replaced.
    #[farhelm_testtrace::test]
    fn clear_retains_the_trigger_match_across_adoption() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        q.input(Input::NewConversation, 40, &mut Effects::observed(40))
            .unwrap();
        let id = q.clearing.as_ref().unwrap().id.clone();
        for (trigger, unexpected) in [
            (None, false),
            (Some(id), false),
            (Some(uuid::Uuid::new_v4().to_string()), true),
            (Some("invalid".into()), true),
        ] {
            let mut run = restore(&q);
            let mut event = json!({"type":"conversation_reset","session_id":q.session,
                "new_conversation_id":uuid::Uuid::new_v4().to_string()});
            if let Some(id) = trigger {
                event["user_message_uuid"] = json!(id);
            }
            let out = step(&mut run, &plan, json!({"type":"event","event":event}));
            assert!(out.fresh_transcript);
            assert_eq!(restore(&run).unexpected_reset(), unexpected);
        }
    }

    /// Late results can reveal a gap after a failure. Keep the resume
    /// target across contiguous results and explain its withdrawal on the
    /// first skip. Adoption must preserve both the original error and the
    /// fact that the user has already heard about the gap.
    #[farhelm_testtrace::test]
    fn a_skipped_result_retires_restart_even_after_failure() {
        use crate::direct_agent::prompts::PromptRecord;
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available());
        q.confirmed = true;
        let session = q.session.clone();
        let result = |index| {
            json!({"type":"event","event":{"type":"result","session_id":session,
            "result_index":index,"queued_turn_count":0,"subtype":"success","is_error":false}})
        };
        step(&mut q, &plan, result(0));
        assert!(q.failure.is_none());
        for already_failed in [false, true] {
            let mut run = restore(&q);
            if already_failed {
                run.fail(INVALID, &mut Effects::observed(30));
            }
            let mut run = restore(&run);
            step(&mut run, &plan, result(1));
            assert_eq!(run.view().conversation.as_ref(), Some(&session));
            let gap = step(&mut run, &plan, result(3));
            // The first failure also marks the task list incomplete.
            // Count the gap notice independently of that update.
            assert_eq!(
                gap.events.iter().filter(|event| matches!(
                    event,
                    Event::Notice { kind: NoticeKind::Error, text } if text.contains("out of sequence")
                )).count(),
                1,
                "already_failed={already_failed}, events={:?}", gap.events
            );
            let mut adopted = restore(&run);
            adopted
                .validate(&plan, &PromptRecord::new("prior".into()))
                .unwrap();
            assert!(adopted.failure.is_some() && adopted.view().conversation.is_none());
            assert_eq!(adopted.unconfirmed_conversation(), Some(session.as_str()));
            if already_failed {
                assert_eq!(adopted.failure.as_deref(), Some(INVALID));
            }
            assert!(step(&mut adopted, &plan, result(4)).events.is_empty());
        }
    }

    /// A gap can hide a reset even without a Clear request. Withdraw the
    /// saved target across adoption, but replace the transcript only when
    /// Claude actually reports the reset. Neither event reopens a failed run.
    #[farhelm_testtrace::test]
    fn a_gap_retires_even_a_confirmed_resume() {
        use crate::direct_agent::prompts::PromptRecord;
        let (mut plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        plan.restart = true;
        plan.conversation = Some(q.session.clone());
        q.resuming = true;
        q.confirmed = true;
        let reset = json!({"type":"event","event":{"type":"conversation_reset",
            "session_id":q.session,"new_conversation_id":uuid::Uuid::new_v4().to_string()}});
        for gap in [false, true] {
            let mut failed = restore(&q);
            failed.fail(INVALID, &mut Effects::observed(30));
            if gap {
                let mut out = Effects::observed(31);
                failed.on_gap(&[], &plan, 31, &mut out);
                assert!(!out.fresh_transcript);
            }
            let mut adopted = restore(&failed);
            adopted
                .validate(&plan, &PromptRecord::new("prior".into()))
                .unwrap();
            assert_eq!(adopted.unconfirmed_conversation().is_some(), gap);
            assert_eq!(adopted.view().conversation.is_none(), gap);
            let out = step(&mut adopted, &plan, reset.clone());
            assert!(out.fresh_transcript && out.outbound.is_empty());
            assert!(!adopted.available() && adopted.view().conversation.is_none());
            assert_eq!(
                adopted.unconfirmed_conversation(),
                plan.conversation.as_deref()
            );
        }
    }

    /// Clear can change the session ID while output is missing. Bypass
    /// on the same Query still warrants a warning, even if the supervisor
    /// never learned which session it would be safe to resume.
    #[farhelm_testtrace::test]
    fn failed_clear_keeps_late_root_warnings() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available());
        q.input(Input::NewConversation, 30, &mut Effects::observed(30))
            .unwrap();
        let session = uuid::Uuid::new_v4().to_string();
        let reset = json!({"type":"event","event":{"type":"conversation_reset",
            "session_id":q.session,"new_conversation_id":uuid::Uuid::new_v4().to_string(),
            "user_message_uuid":q.clearing.as_ref().unwrap().id}});
        let init = json!({"type":"event","event":{"type":"system","subtype":"init",
            "session_id":session,"cwd":plan.cwd,"model":"m","permissionMode":"auto"}});
        for before_reset in [true, false] {
            let mut failed = restore(&q);
            if !before_reset {
                assert!(step(&mut failed, &plan, reset.clone()).fresh_transcript);
            }
            failed.on_gap(&[], &plan, 30, &mut Effects::observed(30));
            let error = failed.failure.clone().unwrap();
            let mut report = init.clone();
            if before_reset {
                assert!(step(&mut failed, &plan, reset.clone()).fresh_transcript);
            } else {
                assert!(step(&mut failed, &plan, init.clone()).outbound.is_empty());
                report["event"]["subtype"] = json!("status");
                report["event"].as_object_mut().unwrap().remove("cwd");
            }
            let mut failed = restore(&failed);
            report["event"]["permissionMode"] = json!("bypassPermissions");
            for key in ["agent_id", "parent_tool_use_id"] {
                for id in [&session, &q.session] {
                    let mut child = report.clone();
                    child["event"]["session_id"] = json!(id);
                    child["event"][key] = json!("child");
                    step(&mut failed, &plan, child);
                }
            }
            let mut malformed = report.clone();
            malformed["event"]["session_id"] = json!("invalid");
            step(&mut failed, &plan, malformed);
            let mut elsewhere = report.clone();
            elsewhere["event"]["cwd"] = json!("/other");
            step(&mut failed, &plan, elsewhere.clone());
            assert!(!failed.root_bypass);

            // The folder helps identify an unbound root. An already
            // bound session can report another folder on a later turn.
            let mut bound = restore(&failed);
            elsewhere["event"]["session_id"] = json!(q.session);
            assert!(step(&mut bound, &plan, elsewhere).outbound.is_empty());
            assert!(bound.root_bypass);
            assert_eq!(bound.failure.as_ref(), Some(&error));
            assert!(step(&mut failed, &plan, report).outbound.is_empty());
            let failed = restore(&failed);
            assert_eq!(failed.failure.as_ref(), Some(&error));
            assert_eq!(failed.session, q.session);
            assert!(!failed.available() && failed.view().conversation.is_none());
            assert!(
                failed
                    .permission_evidence(&plan)
                    .unwrap()
                    .observed_unrestricted
            );
        }
    }

    /// A new root can report auto in init and still refuse the mode
    /// request. Only an explicit success may release a queued message,
    /// even when the supervisor changes while the reply is in flight.
    /// A gap before init closes the run but cannot hide a later bypass.
    /// Once Claude acknowledges the new prompt, a later failure must
    /// leave the confirmed capture alone across another adoption.
    #[farhelm_testtrace::test]
    fn guarded_reset_waits_for_a_fresh_mode_receipt() {
        let (plan, mut q) = opening();
        let auto = json!({"type":"mode","mode":"auto","refused":false});
        step(&mut q, &plan, auto.clone());
        assert!(q.available());
        q.input(Input::NewConversation, 30, &mut Effects::observed(30))
            .unwrap();
        let id = q.clearing.as_ref().unwrap().id.clone();
        let session = uuid::Uuid::new_v4().to_string();
        let reset = json!({"type":"event","event":{"type":"conversation_reset",
            "session_id":q.session,"new_conversation_id":uuid::Uuid::new_v4().to_string(),
            "user_message_uuid":id}});
        assert!(step(&mut q, &plan, reset).fresh_transcript);
        // A result between reset and init consumes its index without
        // establishing which session the new prompt belongs to.
        step(
            &mut q,
            &plan,
            json!({"type":"event","event":{"type":"result",
            "session_id":session,"result_index":0,"subtype":"success","is_error":false}}),
        );
        assert!(q.awaiting_root() && !q.confirmed);
        let init = json!({"type":"event","event":{"type":"system","subtype":"init",
            "session_id":session,"cwd":plan.cwd,"model":"m","permissionMode":"auto"}});
        // A conflicting new root never becomes a resume target, but its
        // init still establishes the risk for the rest of this run.
        let mut conflict = restore(&q);
        let mut bypass = init.clone();
        bypass["event"]["permissionMode"] = json!("bypassPermissions");
        // A gap closes the run, but a late init can still establish
        // bypass. Neither a child nor a different folder can do that.
        let mut failed = restore(&q);
        failed.on_gap(&[], &plan, 30, &mut Effects::observed(30));
        let error = failed.failure.clone().unwrap();
        for (key, value) in [("agent_id", "child"), ("cwd", "/other")] {
            let mut unrelated = bypass.clone();
            unrelated["event"][key] = json!(value);
            step(&mut failed, &plan, unrelated);
            assert!(!failed.root_bypass);
        }
        assert!(step(&mut failed, &plan, bypass.clone()).outbound.is_empty());
        assert!(
            failed
                .permission_evidence(&plan)
                .unwrap()
                .observed_unrestricted
        );
        assert_eq!(failed.failure.as_ref(), Some(&error));
        assert!(failed.awaiting_root() && !failed.available());
        // The wrong model must not mask a mode conflict before the first turn.
        bypass["event"]["model"] = json!("different");
        let stopped = step(&mut conflict, &plan, bypass.clone());
        assert_eq!(stopped.outbound.len(), 1);
        assert_eq!(
            serde_json::from_slice::<Value>(&stopped.outbound[0].bytes).unwrap()["op"],
            "interrupt"
        );
        assert!(step(&mut conflict, &plan, bypass).outbound.is_empty());
        assert_eq!(conflict.failure.as_deref(), Some(MODE));
        assert!(
            conflict
                .permission_evidence(&plan)
                .unwrap()
                .observed_unrestricted
        );
        assert!(step(&mut q, &plan, init).outbound.is_empty());
        assert_eq!(q.session, session);
        let result = json!({"type":"event","event":{"type":"result","session_id":session,
            "result_index":1,"user_message_uuid":id,"subtype":"success","is_error":false}});
        // Restoring the mode and draining the SDK queue are independent.
        // Adoption between them must retain both holds.
        let mut busy = restore(&q);
        let mut queued = result.clone();
        queued["event"]["queued_turn_count"] = json!(1);
        assert_eq!(step(&mut busy, &plan, queued).outbound.len(), 1);
        busy.input(send("next"), 31, &mut Effects::observed(31))
            .unwrap();
        let mut busy = restore(&busy);
        assert!(step(&mut busy, &plan, auto.clone()).outbound.is_empty());
        assert!(busy.queued("next") && !busy.confirmed);
        let drained = json!({"type":"event","event":{"type":"result","session_id":session,
            "result_index":2,"queued_turn_count":0,"subtype":"success","is_error":false}});
        let released = step(&mut busy, &plan, drained);
        assert_eq!(released.outbound.len(), 1);
        assert_eq!(released.outbound[0].prompt_id.as_deref(), Some("next"));
        assert!(!busy.confirmed);

        let out = step(&mut q, &plan, result);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(
            serde_json::from_slice::<Value>(&out.outbound[0].bytes).unwrap()["op"],
            "auto"
        );
        q.input(send("next"), 31, &mut Effects::observed(31))
            .unwrap();
        let mut q = restore(&q);
        assert!(
            step(&mut q, &plan, json!({"type":"clear_refused","id":id}))
                .outbound
                .is_empty()
        );
        assert!(q.checking_auto() && q.queued("next"));
        // Another reset changes the transcript even after timeout. The
        // first reset's receipt can never release a prompt into the second.
        for expired in [false, true] {
            let mut interrupted = restore(&q);
            if expired {
                interrupted.expire(60_030, &mut Effects::observed(60_030));
            }
            let another = json!({"type":"event","event":{"type":"conversation_reset",
                "session_id":session,"new_conversation_id":uuid::Uuid::new_v4().to_string()}});
            let switched = step(&mut interrupted, &plan, another);
            assert!(switched.fresh_transcript && switched.withdraw_unsent);
            let mut adopted = restore(&interrupted);
            assert!(adopted.valid_clear() && adopted.unexpected_reset());
            assert_eq!(
                adopted.failure.as_deref(),
                Some(if expired { MODE } else { MISMATCH })
            );
            assert!(step(&mut adopted, &plan, auto.clone()).outbound.is_empty());
            assert!(!adopted.available() && !adopted.queued("next"));
        }
        for timeout in [false, true] {
            let mut failed = restore(&q);
            if timeout {
                failed.expire(60_030, &mut Effects::observed(60_030));
            } else {
                step(
                    &mut failed,
                    &plan,
                    json!({"type":"mode","mode":"auto","refused":true}),
                );
            }
            assert_eq!(failed.failure.as_deref(), Some(MODE));
            assert!(step(&mut failed, &plan, auto.clone()).outbound.is_empty());
            assert!(!failed.available() && failed.view().conversation.is_none());
        }
        let out = step(&mut q, &plan, auto);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("next"));
        let sent: Value = serde_json::from_slice(&out.outbound[0].bytes).unwrap();
        assert_eq!(sent["session"], session);
        let result = json!({"type":"event","event":{"type":"result","session_id":session,
            "result_index":2,"queued_turn_count":0,"user_message_uuid":sent["id"],"subtype":"success","is_error":false}});
        assert_eq!(step(&mut q, &plan, result).read_prompts, ["next"]);
        assert_eq!(q.view().conversation.as_deref(), Some(session.as_str()));
        q.fail(INVALID, &mut Effects::observed(50));
        assert!(!q.available());
        assert_eq!(q.view().conversation.as_deref(), Some(session.as_str()));
        assert_eq!(q.unconfirmed_conversation(), None);
        let mut adopted = restore(&q);
        adopted
            .validate(
                &plan,
                &crate::direct_agent::prompts::PromptRecord::new("prior".into()),
            )
            .unwrap();
        assert_eq!(adopted.unconfirmed_conversation(), None);
        assert_eq!(adopted.view().conversation, Some(session));
    }

    /// A delayed success can't authorize input after expiry, including
    /// when the replacement supervisor receives it.
    #[farhelm_testtrace::test]
    fn timeout_is_terminal() {
        let (plan, mut q) = opening();
        q.expire(60_030, &mut Effects::default());
        let mut q = restore(&q);
        let out = step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(out.outbound.is_empty() && !q.available());
        assert_eq!(q.failure.as_deref(), Some(TIMEOUT));
        assert_eq!(q.deadline(), None);
    }

    /// A replacement supervisor must refuse a different resume
    /// target or a prompt paired with the wrong SDK input.
    #[farhelm_testtrace::test]
    fn restore_checks_session_and_prompt_links() {
        use crate::direct_agent::prompts::{PromptRecord, PromptState};
        let (mut plan, mut q) = start(Some("first".into()));
        let mut record = PromptRecord::new("prior".into());
        record.accept("launch".into(), 0);
        record.accept("next".into(), 1);
        q.input(send("next"), 20, &mut Effects::default()).unwrap();
        q.validate(&plan, &record).unwrap();
        let mut reversed = record.clone();
        reversed.entries.reverse();
        assert!(restore(&q).validate(&plan, &reversed).is_err());
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        for id in ["launch", "next"] {
            assert_eq!(q.prompt_turn(id), Some(1), "{id}");
            record.change(id, PromptState::Sent, 2);
        }
        restore(&q).validate(&plan, &record).unwrap();
        let mut saved = q.save();
        saved["turns"]["open"]["submission"]["sdk"] = uuid::Uuid::new_v4().to_string().into();
        let mut wrong: Query = serde_json::from_value(saved).unwrap();
        assert!(wrong.validate(&plan, &record).is_err());
        plan.restart = true;
        plan.conversation = Some(uuid::Uuid::new_v4().to_string());
        assert!(q.validate(&plan, &record).is_err());
    }

    /// A mode change can arrive before Claude emits output for a turn.
    /// Waiting for that output could leave work running without a check.
    #[farhelm_testtrace::test]
    fn conflict_before_first_turn() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        assert!(q.available());
        let status = json!({"type":"event","event":{"type":"system","subtype":"status","session_id":q.session,"permissionMode":"default"}});
        let out = step(&mut q, &plan, status.clone());
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].kind, OutboundKind::Cancel);
        assert!(step(&mut q, &plan, status).outbound.is_empty());
        assert!(!q.yolo_latched && !q.available());
    }

    /// A result without a final block leaves a preview behind. Its
    /// warning belongs to this turn, before the clock closes.
    #[farhelm_testtrace::test]
    fn unfinished_reply_precedes_turn_end() {
        use farhelm_proto::direct_agent::DirectAgentOutput as Event;
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        let mut observe = |event: Value| {
            let mut frame = json!({"type":"event","event":event});
            frame["event"]["session_id"] = json!(session);
            step(&mut q, &plan, frame).events
        };
        let start = observe(
            json!({"type":"stream_event","kind":"message_start","message_id":"m","uuid":"a"}),
        );
        assert!(matches!(start.as_slice(), [Event::TurnStarted { .. }]));
        let preview = observe(
            json!({"type":"stream_event","kind":"content_block_start","index":0,"text":"part","uuid":"b"}),
        );
        assert!(matches!(
            preview.as_slice(),
            [Event::AssistantTextDelta { .. }]
        ));
        let end = observe(
            json!({"type":"result","result_index":0,"queued_turn_count":0,"is_error":false,"subtype":"success"}),
        );
        assert!(matches!(
            end.as_slice(),
            [
                Event::Notice {
                    kind: NoticeKind::Warning,
                    ..
                },
                Event::TurnFinished { .. }
            ]
        ));
    }

    /// Without a sign-in Claude answers with an error of its own and a
    /// result that only says the model request failed. Found on a Mac,
    /// where a remote host can't see a sign-in made at the Mac itself. The
    /// advice ends with Restart, so this failed first turn must also leave
    /// a conversation to restart. The events match what Claude Code 2.1.358
    /// sent for a real prompt, after the adapter drops its error text.
    ///
    /// Specified: the error names the sign-in command before the turn
    /// fails. The prompt is read, the conversation is confirmed and the
    /// next prompt isn't held up.
    #[farhelm_testtrace::test]
    fn a_failed_sign_in_says_how_to_fix_it() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, StopReason};
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        let mut out = Effects::observed(40);
        q.input(send("one"), 40, &mut out).unwrap();
        let sent: Value = serde_json::from_slice(&out.outbound[0].bytes).unwrap();
        assert!(q.view().conversation.is_none());

        let refused = step(
            &mut q,
            &plan,
            json!({"type":"event","event":{"type":"assistant","session_id":session,"uuid":"a",
                "message_id":"m","user_message_uuid":sent["id"],
                "error":"authentication_failed","blocks":[]}}),
        );
        assert!(
            matches!(
                refused.events.as_slice(),
                [Event::Notice { kind: NoticeKind::Error, text }]
                    if text.contains("claude auth login") && text.contains("API key")
            ),
            "{:?}",
            refused.events
        );
        let ended = step(
            &mut q,
            &plan,
            json!({"type":"event","event":{"type":"result","session_id":session,"uuid":"r",
                "result_index":0,"queued_turn_count":0,"user_message_uuid":sent["id"],
                "is_error":true,"subtype":"success","terminal_reason":"api_error"}}),
        );
        assert!(
            matches!(
                ended.events.last(),
                Some(Event::TurnFinished {
                    stop_reason: StopReason::Error,
                    ..
                })
            ),
            "{:?}",
            ended.events
        );
        assert_eq!([refused.read_prompts, ended.read_prompts].concat(), ["one"]);
        assert_eq!(q.view().conversation, Some(session));
        assert!(q.available());
    }

    /// A child can report the same tool use ID. Only a notification
    /// for the task on the root receipt finishes the row, even when
    /// the supervisor changes between those two observations.
    #[farhelm_testtrace::test]
    fn background_receipt_across_adoption() {
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, ToolOutcome};
        for (name, flags, status, expected) in [
            (
                "Bash",
                json!({"background":true,"background_task_id":"work"}),
                "failed",
                ToolOutcome::Failed,
            ),
            (
                "Agent",
                json!({"async_launched":true,"async_agent_id":"work"}),
                "completed",
                ToolOutcome::Completed,
            ),
            (
                "Monitor",
                json!({"task_id":"work"}),
                "stopped",
                ToolOutcome::Cancelled,
            ),
        ] {
            for early in [false, true] {
                let (plan, mut q) = opening();
                step(
                    &mut q,
                    &plan,
                    json!({"type":"mode","mode":"auto","refused":false}),
                );
                let session = q.session.clone();
                let start = step(
                    &mut q,
                    &plan,
                    json!({"type":"event","event":{
                    "type":"assistant","session_id":session,"uuid":"a","blocks":[
                        {"type":"tool_use","id":"tool","name":name}
                    ]}}),
                );
                let Some(Event::ToolCallStarted { id, .. }) = start.events.last() else {
                    panic!("expected an open root call");
                };
                let mut block = flags.clone();
                block["type"] = json!("tool_result");
                block["tool_use_id"] = json!("tool");
                let receipt = json!({"type":"user","session_id":session,"blocks":[block]});
                let notice = json!({"type":"system","session_id":session,"subtype":"task_notification",
                    "task_id":"work","run_id":"1","tool_use_id":"tool","status":status,"uuid":"n"});
                let mut other = notice.clone();
                other["task_id"] = json!("child");
                other["uuid"] = json!("other");
                let (first, second) = if early {
                    (&notice, &receipt)
                } else {
                    (&receipt, &notice)
                };
                let mut before = Effects::observed(40);
                q.observe(40, other, &plan, &mut before).unwrap();
                q.observe(40, json!({"type":"system","session_id":session,"subtype":"background_tasks_changed",
                    "tasks":[{"task_id":"work","run_id":"1","task_type":"local_agent"}]}), &plan, &mut before).unwrap();
                q.observe(40, first.clone(), &plan, &mut before).unwrap();
                q.observe(40, json!({"type":"system","session_id":session,"subtype":"background_tasks_changed",
                    "tasks":[]}), &plan, &mut before).unwrap();
                // The original notification may still be in transit
                // when the next run starts on the same task.
                q.observe(
                    40,
                    json!({"type":"system","session_id":session,"subtype":"task_started",
                    "task_id":"work","run_id":"2","task_type":"local_agent"}),
                    &plan,
                    &mut before,
                )
                .unwrap();
                assert!(
                    !before
                        .events
                        .iter()
                        .any(|e| matches!(e, Event::ToolCallFinished { .. }))
                );
                let mut adopted = restore(&q);
                adopted.tasks.validate(adopted.tools.last).unwrap();
                if early {
                    assert!(adopted.tasks.validate(0).is_err());
                }
                adopted.tools.validate().unwrap();
                let mut after = Effects::observed(50);
                adopted
                    .observe(40, second.clone(), &plan, &mut after)
                    .unwrap();
                adopted.observe(40, notice, &plan, &mut after).unwrap();
                assert_eq!(adopted.tasks.snapshot().background_count, 1);
                let mut ends = after
                    .events
                    .iter()
                    .filter(|e| matches!(e, Event::ToolCallFinished { .. }));
                assert!(matches!(ends.next(), Some(Event::ToolCallFinished {
                    id: finished, outcome, finished_at_ms: Some(at), exit_code: None, ..
                }) if finished == id && *outcome == expected && *at == (if early {40} else {50})));
                assert!(ends.next().is_none());
            }
        }
    }

    /// Neither a child's result nor a missing session can settle a
    /// root call. After adoption, losing the stream or the whole
    /// Query retires the row exactly once, without guessing when it ended.
    #[farhelm_testtrace::test]
    fn root_tool_survives_until_gap_or_exit() {
        use crate::direct_agent::driver::SessionEnd;
        use farhelm_proto::direct_agent::{DirectAgentOutput as Event, ToolOutcome};
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        let start = step(
            &mut q,
            &plan,
            json!({"type":"event","event":{
            "type":"assistant","session_id":session,"uuid":"a","blocks":[
                {"type":"tool_use","id":"r","name":"Read","input":{"file_path":"/a"}}
            ]}}),
        );
        let Some(Event::ToolCallStarted { id, .. }) = start.events.last() else {
            panic!("expected an open root call");
        };
        let mut result = json!({"type":"user","blocks":[{"type":"tool_result","tool_use_id":"r"}]});
        let mut out = Effects::observed(30);
        assert_eq!(q.observe(40, result.clone(), &plan, &mut out), Err(INVALID));
        result["session_id"] = json!(session);
        result["agent_id"] = json!("child");
        q.observe(40, result, &plan, &mut out).unwrap();
        assert!(out.events.is_empty());
        for gap in [false, true] {
            let mut adopted = restore(&q);
            let mut out = Effects::observed(40);
            if gap {
                adopted.on_gap(&[], &plan, 40, &mut out);
                assert!(
                    out.events
                        .iter()
                        .any(|e| matches!(e, Event::ToolCallFinished { .. }))
                );
            }
            adopted.on_end(SessionEnd::AgentEnded, 40, &mut out);
            let mut finishes = out
                .events
                .iter()
                .filter(|e| matches!(e, Event::ToolCallFinished { .. }));
            assert!(matches!(finishes.next(), Some(Event::ToolCallFinished {
                id: retired, outcome: ToolOutcome::Cancelled, finished_at_ms: None, ..
            }) if retired == id));
            assert!(finishes.next().is_none());
        }
    }

    /// An actual switch to bypass must survive the error and
    /// adoption. Repeated status messages can't send two interrupts.
    #[farhelm_testtrace::test]
    fn guarded_conflict_interrupts_once() {
        let (plan, mut q) = opening();
        step(
            &mut q,
            &plan,
            json!({"type":"mode","mode":"auto","refused":false}),
        );
        let session = q.session.clone();
        step(
            &mut q,
            &plan,
            json!({"type":"event","event":{"type":"assistant","session_id":session,
                "uuid":"621137dd-094c-4234-82b2-ab1b768baf2a","blocks":[]}}),
        );
        assert!(q.turns.active().is_some());
        let status = json!({"type":"event","event":{"type":"system","subtype":"status","session_id":session,"permissionMode":"bypassPermissions"}});
        let out = step(&mut q, &plan, status.clone());
        assert!(out.withdraw_unsent);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].kind, OutboundKind::Cancel);
        let mut q = restore(&q);
        assert!(step(&mut q, &plan, status).outbound.is_empty());
        assert_eq!(q.failure.as_deref(), Some(MODE));
        assert!(q.yolo_latched && !q.available());
    }
}
