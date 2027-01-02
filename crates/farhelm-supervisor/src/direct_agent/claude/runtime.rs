//! Bind the SDK state to the same journal and prompt record as the
//! other drivers. Only an admitted step may write to the adapter.

use super::super::{
    checkpoint::{FORMAT_V21, Restored},
    driver::{
        DirectAgentDriver, DriverPhase, DriverView, Effects, LaunchPlan, OpenWork, OutboundKind,
        SessionEnd, StepBound, UnreadWait,
    },
    prompts::{PromptRecord, PromptState},
    runtime::ENDED_BEFORE_OPENING,
};
use super::{INVALID, Query, Setup};
use crate::store::DirectConfigOverrides;
use farhelm_proto::direct_agent::permissions::PermissionSummary;
use farhelm_proto::direct_agent::{DirectAgentInput, PendingChange, QueuedPrompt, WaitsOn};
use serde_json::Value;

impl DirectAgentDriver for Query {
    fn replay_partial_stdout(&self) -> bool {
        true
    }

    // No live model or effort changes. Keep the original launch choices.
    fn settled_config_overrides(&self) -> Option<DirectConfigOverrides> {
        None
    }
    fn prior_choices(&self) -> Option<DirectConfigOverrides> {
        None
    }
    fn config_accepted_at(&self) -> u64 {
        0
    }

    /// A resume targets only the session in the saved plan. Never
    /// synthesize an ID to replace a missing resume target.
    fn begin(&mut self, plan: &LaunchPlan, out: &mut Effects) {
        if self.phase() != DriverPhase::NotStarted {
            return;
        }
        if plan.initial_prompt.is_some() && self.initial_id.is_none() {
            self.initial_id = Some(PromptRecord::new(self.prompt_ledger()).initial_id());
        }
        match Setup::begin(
            self.adapter_version,
            plan,
            &self.npm_root,
            out.event_time.unwrap_or_default(),
            out,
        ) {
            Ok(setup) => {
                self.setup = setup;
                self.resuming = plan.restart;
                self.session = plan
                    .conversation
                    .clone()
                    .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            }
            Err(reason) => self.fail(reason, out),
        }
    }

    fn next_deadline_ms(&self) -> Option<u64> {
        self.deadline()
    }
    fn on_deadline(&mut self, now: u64, out: &mut Effects) {
        let before = self.meta();
        self.expire(now, out);
        self.publish_meta(before, out);
    }

    fn on_line(
        &mut self,
        line: &[u8],
        unsent: Option<&[OutboundKind]>,
        plan: &LaunchPlan,
        now: u64,
        out: &mut Effects,
        _end: u64,
    ) {
        if unsent.is_none() && super::wire::decode(self.adapter_version, line).is_none() {
            return;
        }
        self.line(line, plan, now, out);
        if unsent.is_some_and(|writes| writes.contains(&OutboundKind::Compact)) {
            self.context.before_dispatch();
        }
    }

    fn on_input(
        &mut self,
        input: DirectAgentInput,
        _plan: &LaunchPlan,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        self.input(input, now, out)
    }

    fn gather_prompts(&mut self, on: bool) {
        self.gathering = on;
    }

    fn release_prompts(&mut self, now: u64, out: &mut Effects) {
        self.release_waiters(now, out);
    }

    /// Even if no request is outstanding, a gap can hide a reset or
    /// a permission change. No transcript can establish either one.
    fn on_gap(
        &mut self,
        _unsent: &[OutboundKind],
        _plan: &LaunchPlan,
        _now: u64,
        out: &mut Effects,
    ) {
        if self.setup != Setup::NotStarted {
            let before = self.meta();
            self.lose_output(
                "Farhelm lost output from Claude. Work may continue. Use Stop to end the session or Replace to start a new one.",
                out,
            );
            self.publish_meta(before, out);
        }
    }

    fn on_dropped(
        &mut self,
        _head: &[u8],
        unsent: &[OutboundKind],
        plan: &LaunchPlan,
        now: u64,
        out: &mut Effects,
    ) {
        self.on_gap(unsent, plan, now, out);
    }

    fn on_end(&mut self, why: SessionEnd, _now: u64, out: &mut Effects) {
        let before = self.meta();
        self.context.end();
        self.publish_meta(before, out);
        if matches!(
            self.phase(),
            DriverPhase::NotStarted | DriverPhase::Starting
        ) {
            self.failure = Some(ENDED_BEFORE_OPENING.into());
        }
        self.initial_id = None;
        self.drop_waiting(out);
        self.replies.finish(out);
        self.tools.end(self.run_tag, out);
        match why {
            SessionEnd::AgentEnded => self.tasks.end(&self.requests, out),
            SessionEnd::ProtocolBroken => self.tasks.lost(&self.requests, out),
        }
        self.requests.end(out);
        self.turns
            .end(farhelm_proto::direct_agent::StopReason::Cancelled, out);
    }

    /// Keep waiting prompts retractable until their own handoff fails.
    /// A discarded interrupt can no longer get a receipt.
    fn on_undelivered(&mut self, kind: OutboundKind, _plan: &LaunchPlan, out: &mut Effects) {
        if kind == OutboundKind::Prompt {
            self.turns.discarded(out);
            self.carry_on(out);
        } else if kind == OutboundKind::Cancel {
            self.context.interrupt_settled(true, None);
            self.turns.interrupt_discarded();
        } else if kind == OutboundKind::NewConversation {
            self.clear_refused(out);
        } else if kind == OutboundKind::Compact && self.context.command_id().is_some() {
            let before = self.meta();
            self.context
                .finish(farhelm_proto::direct_agent::CompactStatus::Failed);
            self.publish_meta(before, out);
        }
    }

    fn prompt_ledger(&self) -> String {
        format!("{:016x}", self.run_tag)
    }
    fn set_initial_id(&mut self, id: String) {
        self.initial_id = Some(id);
    }

    // The write rules out a local handoff failure. Only the input
    // UUID in a root reply confirms pickup.
    fn on_prompt_written(&mut self, id: &str, _through: Option<u64>) {
        self.turns.written(id);
    }
    fn on_replay_start(&mut self, _end: u64) {}
    fn forget_prompt(&mut self, id: &str) {
        self.turns.inputs.forget(id);
    }
    fn prompt_turn(&self, id: &str) -> Option<u64> {
        self.turns.prompt_turn(id)
    }
    fn on_prompt_lost(&mut self, id: &str, _now: u64, out: &mut Effects) {
        self.turns.lost(id, out);
        self.carry_on(out);
    }
    /// A prompt sent during a turn has no row until Claude reads it, so this
    /// has the only copy of its text and files.
    fn pending_prompt(&self, id: &str) -> Option<QueuedPrompt> {
        self.turns
            .inputs
            .handed_prompt(id)
            .map(|prompt| prompt.listing(id))
    }

    /// Match the saved FIFO and outstanding SDK IDs against the
    /// runtime's independently stored prompt dispositions.
    fn restore_prompts(&mut self, r: &mut Restored) -> Result<(), String> {
        self.validate(&r.plan, &r.record)?;
        if r.format < FORMAT_V21 && self.turns.has_joined() {
            return Err("a turn with several prompts requires format 21".into());
        }
        let commands = r
            .intents
            .iter()
            .filter(|i| i.kind == OutboundKind::Compact)
            .count();
        if commands > 1 || commands == 0 && self.context.expects_write() {
            return Err(INVALID.into());
        }
        for intent in &r.intents {
            self.check_write(r, intent)?;
        }
        Ok(())
    }

    /// One result can retire all eight requests and release a prompt
    /// or ask for a summary. A queued prompt supersedes the read.
    /// Each denial names just a canonical UUID and fits in 128 bytes.
    /// A prompt for the open turn can also move tools to the background.
    /// Their IDs are bounded in number and length, and can at most double
    /// when encoded.
    fn step_bound(&self) -> StepBound {
        StepBound {
            messages: 2 + super::super::acp::MAX_PENDING_PERMISSIONS,
            bytes: agent_host::protocol::MAX_INPUT + 1024 + super::tools::MAX_MOVED * 1024,
        }
    }
    fn on_restored(&mut self, _format: u16, _loss: bool, _ended: bool, _out: &mut Effects) {}
    fn has_unsettled_restored(&self) -> bool {
        false
    }
    fn settle_restored(&mut self, _now: u64, _out: &mut Effects) {}

    fn phase(&self) -> DriverPhase {
        if let Some(reason) = &self.failure {
            return DriverPhase::Failed(reason.clone());
        }
        match self.setup {
            Setup::NotStarted => DriverPhase::NotStarted,
            Setup::Ready { .. } => DriverPhase::Ready,
            _ => DriverPhase::Starting,
        }
    }
    fn lost_session(&self) -> bool {
        self.failure.is_some() && matches!(self.setup, Setup::Ready { .. })
    }
    fn open_work(&self) -> OpenWork {
        OpenWork {
            turn: self.turns.active().map(|t| t.turn),
            waiting: self.requests.len(),
        }
    }
    /// Farhelm requests Claude's mode at launch. The listing can
    /// explain it without offering a live switch. While setting up a new
    /// root even a reported auto mode still needs a successful receipt.
    fn permission_evidence(&self, _plan: &LaunchPlan) -> Option<PermissionSummary> {
        let (source, risk) = if self.failure.is_none()
            && matches!(self.setup, Setup::Ready { .. })
            && self.clearing.is_none()
        {
            self.current_mode
        } else {
            Default::default()
        };
        // A restored run with no warning and no fresh report has no
        // evidence. Preserve the absent field on existing checkpoints.
        let summary = PermissionSummary {
            source,
            risk,
            observed_unrestricted: self.root_bypass,
            possible_bypass: self.yolo_latched && !self.root_bypass,
            ..Default::default()
        };
        (summary != PermissionSummary::default()).then_some(summary)
    }

    fn pending_change(&self, _plan: &LaunchPlan) -> Option<PendingChange> {
        self.pending_clear()
    }
    fn queued_prompts(&self) -> Vec<QueuedPrompt> {
        self.listing()
    }
    fn queued(&self, id: &str) -> bool {
        self.queue.contains(id)
    }
    // A prompt in the queue for the open turn waits for the user's answer
    // to a request, which neither of the two words covers. Without an open
    // turn the queue waits for something else, such as setup or an
    // interrupt's receipt.
    fn prompt_wait(&self, id: &str) -> Option<WaitsOn> {
        if self.turns.inputs.handed_prompt(id).is_some() {
            return Some(WaitsOn::CurrentStep);
        }
        let queued = self
            .queue
            .iter()
            .find(|p| p.prompt_id.as_deref() == Some(id))?;
        (self.turns.active().is_some() && !self.joins_turn(queued)).then_some(WaitsOn::TurnEnd)
    }
    fn unread_wait(&self, id: &str) -> Option<UnreadWait> {
        // Zero marks a start nobody saw.
        let started = self.turns.handed_over(id)?;
        Some(UnreadWait::SinceTurn(Some(started).filter(|at| *at > 0)))
    }

    fn on_compact_cancelled_before_handoff(&mut self, out: &mut Effects) {
        let before = self.meta();
        self.context
            .finish(farhelm_proto::direct_agent::CompactStatus::Stopped);
        self.publish_meta(before, out);
    }

    fn compact_assigned(&mut self, position: Option<u64>) {
        self.context.assigned(position);
    }

    fn retain_reset_write(&mut self, position: Option<u64>) {
        if let Some(reset) = &mut self.reset {
            reset.pending_write = position.map(|start| {
                reset
                    .pending_write
                    .take()
                    .filter(|(saved, _)| *saved == start)
                    .unwrap_or_else(|| (start, reset.previous.clone()))
            });
        }
    }

    fn unexpected_reset(&self) -> bool {
        self.reset.as_ref().is_some_and(|reset| !reset.requested)
    }

    /// The UUID in Open selects a destination. Only Claude's report
    /// for a real user submission can make a fresh destination resumable.
    fn unconfirmed_conversation(&self) -> Option<&str> {
        // The host must withdraw the old capture before it writes Clear.
        // A pending command can already have reset the SDK by the time
        // the supervisor sees a disconnect.
        (self.lost_continuity
            || self.clearing.is_some()
            || !self.resuming
                && !self.confirmed
                && !self.session.is_empty()
                && (self.failure.is_none() || self.reset.is_some()))
        .then_some(self.session.as_str())
    }

    fn view(&self) -> DriverView {
        DriverView {
            phase: self.phase(),
            turn: self.turns.active(),
            pending_permissions: self.requests.snapshot(),
            pending_questions: self.requests.questions(),
            meta: self.meta(),
            plan: vec![],
            subagents: self.tasks.project(&self.requests),
            yolo_latched: self.yolo_latched,
            conversation: (self.confirmed && self.clearing.is_none()).then(|| self.session.clone()),
            continues_no_conversation: false,
        }
    }

    /// An observed bypass remains relevant for this entire process.
    fn after_supervisor_restart(&mut self) -> bool {
        false
    }
    fn save(&self) -> Value {
        serde_json::to_value(self).expect("Claude state always encodes")
    }
}

impl Query {
    /// Keep malformed checkpoint data out of diagnostics. Core::restore
    /// binds the decoded driver to its independent record before replay.
    pub(in crate::direct_agent) fn restore(mut saved: Value) -> Result<Self, String> {
        if !saved.is_object() || !matches!(saved["adapter_version"].as_u64(), Some(1..=5)) {
            return Err("Unsupported Claude adapter checkpoint".into());
        }
        if saved["adapter_version"] == 1 && saved.get("context").is_some() {
            return Err("Unexpected Claude adapter context".into());
        }
        if saved["adapter_version"].as_u64() < Some(4) && !saved["context"]["effort"].is_null() {
            return Err("Unexpected Claude adapter effort".into());
        }
        if let Some(usage) = saved.get_mut("context").and_then(|c| c.get_mut("usage"))
            && serde_json::from_value::<farhelm_proto::direct_agent::ContextUsage>(usage.clone())
                .is_err()
        {
            *usage = Value::Null;
        }
        serde_json::from_value(saved).map_err(|_| "Invalid Claude query checkpoint".into())
    }

    /// Check a pending write against the launch and its journal identity.
    /// An acknowledgment can lag behind output, so the turn itself may
    /// have ended and its record may already have aged out.
    fn check_write(
        &self,
        r: &Restored,
        intent: &crate::direct_agent::checkpoint::RestoredIntent,
    ) -> Result<(), &'static str> {
        use super::wire::{Command, Decision, saved_line};
        let line = saved_line(&intent.bytes).ok_or(INVALID)?;
        let id = || {
            line["id"]
                .as_str()
                .filter(|id| super::setup::valid_uuid(id))
                .ok_or(INVALID)
        };
        // Earlier checkpoints remember only the immediately preceding
        // session. A later reset can still owe the first one's receipt.
        let retired = |session: &str| {
            self.reset.as_ref().is_some_and(|reset| {
                reset
                    .pending_write
                    .as_ref()
                    .map_or(reset.previous == session, |(start, id)| {
                        intent.start == Some(*start) && id == session
                    })
            })
        };
        let answers;
        let tools;
        let expected = match (intent.kind, line["op"].as_str()) {
            (OutboundKind::Prompt, Some("send")) => {
                let sdk = id()?;
                let prompt = intent.prompt_id.as_deref().ok_or(INVALID)?;
                let session = line["session"].as_str().ok_or(INVALID)?;
                // The old host write may still await its receipt after
                // init names the new session. Never retarget those bytes.
                let previous = retired(session);
                if session != self.session && (!previous || intent.start.is_none()) {
                    return Err(INVALID);
                }
                let mut prompts = std::iter::once(prompt)
                    .chain(intent.joined.iter().map(String::as_str))
                    .filter_map(|id| r.record.get(id));
                if intent.client_user_message_id.as_deref() != Some(sdk)
                    || prompts.any(|p| match p.state {
                        PromptState::Sent => {
                            !p.read && (previous || !self.turns.inputs.matches(&p.prompt_id, sdk))
                        }
                        // Failure and reset settle unread prompts immediately. The
                        // host may still own the write until its receipt.
                        PromptState::Uncertain => {
                            (self.failure.is_none() && !previous) || intent.start.is_none()
                        }
                        PromptState::Waiting
                        | PromptState::TakenBack
                        | PromptState::Undelivered
                        | PromptState::Refused => true,
                    })
                {
                    return Err(INVALID);
                }
                Command::Send {
                    session,
                    id: sdk,
                    text: line["text"].as_str().ok_or(INVALID)?,
                    synthetic: line
                        .get("synthetic")
                        .map_or(Ok(false), |v| v.as_bool().ok_or(INVALID))?,
                }
            }
            (OutboundKind::Compact, Some("compact")) => {
                let id = id()?;
                let session = line["session"].as_str().ok_or(INVALID)?;
                if !self.context.owns_write(id, intent.start)
                    || session != self.session && (intent.start.is_none() || !retired(session))
                {
                    return Err(INVALID);
                }
                // The saved request names the prefix at admission.
                // Advancing it on replay would bypass the adapter's
                // check for a concurrent autonomous turn.
                let reply_sequence = line["reply_sequence"].as_u64().ok_or(INVALID)?;
                if reply_sequence > self.context.reply_sequence {
                    return Err(INVALID);
                }
                Command::Compact {
                    session,
                    id,
                    reply_sequence,
                }
            }
            // A later turn can invalidate the read before its host
            // receipt. Its response will no longer match a live UUID.
            (OutboundKind::Protocol, Some("summary")) => Command::Summary { id: id()? },
            (OutboundKind::NewConversation, Some("clear")) => {
                let id = id()?;
                let session = line["session"].as_str().ok_or(INVALID)?;
                if intent.start.is_none()
                    && (self.clearing.as_ref().is_none_or(|c| c.id != id)
                        || session != self.session)
                    || session != self.session && !retired(session)
                {
                    return Err(INVALID);
                }
                Command::Clear { session, id }
            }
            (OutboundKind::Cancel, Some("interrupt"))
                if self.context.check_interrupt(None, intent.start) =>
            {
                Command::Interrupt
            }
            (OutboundKind::Cancel, Some("compact_interrupt")) => {
                let id = id()?;
                if !self.context.check_interrupt(Some(id), intent.start) {
                    return Err(INVALID);
                }
                Command::CompactInterrupt { id }
            }
            (OutboundKind::Protocol, Some("load")) => Command::Load {
                root: &self.npm_root,
                cwd: &r.plan.cwd,
                resume: r.plan.conversation.as_deref(),
            },
            (OutboundKind::Protocol, Some("open")) => {
                // A reset proves the Query already opened. An unassigned
                // Open at this point would start it a second time.
                let opened = match &self.reset {
                    Some(_) if intent.start.is_none() => return Err(INVALID),
                    Some(reset) => &reset.opened,
                    None => &self.session,
                };
                super::setup::open(&r.plan, &self.cli, opened)?
            }
            // A tool can have ended since. Claude then has nothing to move.
            (OutboundKind::Protocol, Some("background")) => {
                tools = line["ids"]
                    .as_array()
                    .ok_or(INVALID)?
                    .iter()
                    .map(|id| id.as_str().filter(|id| super::valid(id)).ok_or(INVALID))
                    .collect::<Result<Vec<_>, _>>()?;
                if tools.is_empty() || tools.len() > super::tools::MAX_MOVED {
                    return Err(INVALID);
                }
                Command::Background { ids: &tools }
            }
            (OutboundKind::Protocol, Some("auto")) if r.plan.guarded => Command::Auto,
            (OutboundKind::QuestionResponse, Some("reply")) => {
                let id = id()?;
                if !self
                    .requests
                    .permits_answer_replay(id, intent.start.is_some())
                {
                    return Err(INVALID);
                }
                answers = super::forms::saved_answers(&line["answers"]).ok_or(INVALID)?;
                Command::Reply {
                    id,
                    decision: Decision::Answer { answers: &answers },
                }
            }
            (OutboundKind::PermissionAnswer, Some("reply")) => {
                let id = id()?;
                let decision = match line["action"].as_str() {
                    Some("allow")
                        if self
                            .requests
                            .permits_grant_replay(id, intent.start.is_some()) =>
                    {
                        Decision::Allow
                    }
                    Some("deny") => Decision::Deny,
                    _ => return Err(INVALID),
                };
                Command::Reply { id, decision }
            }
            (OutboundKind::Protocol, Some("reply")) => Command::Reply {
                id: id()?,
                decision: Decision::Deny,
            },
            _ => return Err(INVALID),
        };
        if expected.value(self.adapter_version).map_err(|_| INVALID)? != line {
            return Err(INVALID);
        }
        Ok(())
    }

    /// The launch plan and prompt record are independent of the driver
    /// blob. Reject disagreement before replay can release any input.
    pub(super) fn validate(
        &mut self,
        plan: &LaunchPlan,
        record: &PromptRecord,
    ) -> Result<(), String> {
        self.resuming = plan.restart && self.reset.is_none();
        let valid_session = match self.setup {
            Setup::NotStarted => self.session.is_empty(),
            _ => {
                super::setup::valid_uuid(&self.session)
                    && plan.restart == plan.conversation.is_some()
                    && plan.conversation.as_ref().is_none_or(|id| {
                        id == self.reset.as_ref().map_or(&self.session, |r| &r.opened)
                    })
            }
        };
        if !super::probe::valid_path(&plan.cwd, &self.cli)
            || !super::probe::valid_path(&plan.cwd, &self.npm_root)
            || !valid_session
            || !self.valid_clear()
            || self.checking_auto()
                && (!plan.guarded
                    || self.reset.is_none()
                    || self.awaiting_root()
                    || self.deadline().is_none() && self.failure.is_none())
            || self
                .failure
                .as_ref()
                .is_some_and(|s| s.is_empty() || s.len() > 1024)
            || self.confirmed && !matches!(self.setup, Setup::Ready { .. })
            || self.lost_continuity
                && (self.failure.is_none()
                    || self.confirmed
                    || !matches!(self.setup, Setup::Ready { .. }))
            || matches!(self.setup, Setup::CheckingAuto { .. }) && !plan.guarded
            || matches!(&self.setup, Setup::CheckingAuto { model, .. } | Setup::Ready { model }
                if model.is_empty() || model.len() > 256 || model.chars().any(char::is_control))
        {
            return Err(INVALID.into());
        }
        if let Some(first) = &self.first_model {
            self.check_model(first)?;
        }
        self.queue.restore()?;
        if self
            .queue
            .iter()
            .any(|p| p.prompt_id.is_none() || p.steer_turn.is_some() || !p.recordings.is_empty())
        {
            return Err(INVALID.into());
        }
        let starting = matches!(
            self.phase(),
            DriverPhase::Starting | DriverPhase::NotStarted
        );
        let mut waiting = record
            .entries
            .iter()
            .filter(|p| p.state == PromptState::Waiting);
        if starting && plan.initial_prompt.is_some() {
            // Restart can carry an older ledger. The first waiting
            // entry still belongs to the launch, even in that case.
            let first = waiting.next().ok_or(INVALID)?;
            if self.initial_id.is_none() && self.setup == Setup::NotStarted {
                self.initial_id = Some(PromptRecord::new(self.prompt_ledger()).initial_id());
            }
            if self.initial_id.as_ref() != Some(&first.prompt_id) {
                return Err(INVALID.into());
            }
        } else if self.initial_id.is_some() {
            return Err(INVALID.into());
        }
        self.queue
            .bind(waiting.map(|p| p.prompt_id.clone()), false)?;
        self.context.validate(
            self.failure.is_none()
                && matches!(self.setup, Setup::Ready { .. })
                && self.clearing.is_none(),
        )?;
        if self.context.running() && (!self.queue.is_empty() || self.turns.active().is_some()) {
            return Err(INVALID.into());
        }
        self.turns.validate(self.adapter_version, record)?;
        self.replies.validate()?;
        self.tools.validate()?;
        if !self.requests.is_empty() && self.phase() != DriverPhase::Ready {
            return Err(INVALID.into());
        }
        self.requests.validate(self.run_tag)?;
        self.validate_links()?;
        self.tasks.validate(self.tools.last)?;
        Ok(())
    }
}
