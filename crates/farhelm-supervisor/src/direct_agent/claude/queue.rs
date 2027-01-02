//! What goes to Claude when (R-S4ME6). A prompt that arrives while Claude
//! works goes out at once, and Claude reads it at its next step. A prompt
//! that asked for a new turn, and one from another agent, waits in the queue
//! until the turn ends. So does everything on an adapter from before v5.
//!
//! The viewer can take back anything still in the queue. A prompt already
//! handed to the SDK needs a turn-specific interrupt instead.

use super::super::{
    driver::{LaunchPlan, OutboundKind},
    prompts::{PromptIntent, PromptQueue},
};
use super::{Command, Effects, Query, QueuedPrompt, wire::STEERS};
use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_QUEUED_PROMPTS, DirectAgentInput as Input, DirectAgentOutput as Event,
    IfWaiting, NoticeKind, PromptWait, QuestionAction, StopTarget, WaitsOn, question_response_fits,
};
use serde_json::Value;

#[cfg(test)]
mod tests;

/// Whether a prompt is meant for the turn that is open when it arrives. Only
/// the user's own are. One that another agent sent says so on the whole
/// message, so it opens a turn of its own (R-ACCKR).
fn for_open_turn(prompt: &QueuedPrompt) -> bool {
    !prompt.synthetic && prompt.intent == PromptIntent::Default
}

fn listed(prompt: &QueuedPrompt) -> farhelm_proto::direct_agent::QueuedPrompt {
    prompt.listing(prompt.prompt_id.as_deref().expect("every prompt has an ID"))
}

impl Query {
    /// Validate capabilities before admission, even if dispatch would
    /// be deferred. A refusal leaves the sender's draft intact.
    /// During Compact keep answering genuine requests, but don't
    /// leave any new input in the queue for automatic delivery.
    pub(super) fn input(
        &mut self,
        input: Input,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if self.failure.is_some() {
            // Failure returned the queue and withdrew every request.
            // A Stop naming one of those targets has nothing left to do.
            if matches!(
                input,
                Input::Stop {
                    target: StopTarget::Queued { .. } | StopTarget::Request { .. }
                }
            ) {
                return Ok(());
            }
            return Err("The Claude session is no longer open.".into());
        }
        if self.context.running()
            && matches!(
                input,
                Input::SendPrompt { .. }
                    | Input::NewConversation
                    | Input::SetMode { .. }
                    | Input::SetConfigOption { .. }
                    | Input::Compact { .. }
            )
        {
            return Err("Wait for Claude to finish compacting the conversation.".into());
        }
        let before = self.meta();
        let result = match input {
            Input::Compact { request_id, .. } => self.start_compact(request_id, now, out),
            Input::SendPrompt {
                synthetic,
                text,
                attachments,
                recordings,
                prompt_id,
                intent,
                steer_turn,
            } => {
                if self.clearing.as_ref().is_some_and(|c| c.deadline.is_none()) {
                    return Err(
                        "Wait for Claude to confirm Clear before sending another message.".into(),
                    );
                }
                // A viewer names the turn it saw. If that has ended, the
                // prompt is still what the user wants said next, so nothing
                // here depends on which turn it was.
                if !recordings.is_empty() || steer_turn.is_some() && self.adapter_version < STEERS {
                    return Err(
                        "Claude (Farhelm) doesn't support voice recordings or sending prompts mid-turn.".into(),
                    );
                }
                let prompt = QueuedPrompt {
                    synthetic,
                    text,
                    attachments,
                    recordings: vec![],
                    prompt_id: Some(prompt_id),
                    intent: intent.into(),
                    steer_turn: None,
                };
                if self.available() && self.queue.is_empty() {
                    self.dispatch(&[prompt], now, out)?;
                } else if self.can_hand_over()
                    && for_open_turn(&prompt)
                    // An earlier one still in the queue has to go first.
                    && !self.queue.iter().any(for_open_turn)
                {
                    self.queue.room_for(&prompt, self.turns.inputs.handed())?;
                    self.hand_over(vec![prompt], out)?;
                } else {
                    self.queue.room_for(&prompt, self.turns.inputs.handed())?;
                    self.queue.enqueue(prompt)?;
                    self.changed(None, out);
                }
                Ok(())
            }
            Input::HoldPrompt { .. } => Err(super::super::driver::UNGROUPED.into()),
            Input::RespondPermission {
                request_id,
                option_id,
            } => self.requests.answer(
                self.adapter_version,
                &request_id,
                Some(option_id),
                &self.tasks,
                out,
            ),
            Input::Stop {
                target: StopTarget::Compact { request_id },
            } => self.stop_compact(&request_id, now, out),
            Input::Stop { target } => self.stop(target, out),
            Input::SetMode { .. } | Input::SetConfigOption { .. } => {
                Err("Use Restart with… to change Claude's launch settings.".into())
            }
            Input::RespondQuestion {
                request_id,
                submission_id,
                action,
                content,
            } => {
                if action != QuestionAction::Submit {
                    return Err("Claude only accepts submitted answers to this question.".into());
                }
                if !question_response_fits(&request_id, &submission_id, &content) {
                    return Err("The answers are too large to send.".into());
                }
                self.requests
                    .submit(self.adapter_version, &request_id, &content, out)
            }
            Input::NewConversation => self.start_clear(now, out),
        };
        self.publish_meta(before, out);
        result
    }

    /// The launch prompt predates everything sent during setup and goes
    /// out with it. If Claude started work on its own, try adding it at
    /// the front without evicting any already accepted prompt on overflow.
    pub(super) fn release(&mut self, plan: &LaunchPlan, now: u64, out: &mut Effects) {
        if let Some(id) = self.initial_id.take() {
            let prompt = QueuedPrompt {
                prompt_id: Some(id.clone()),
                synthetic: plan.synthetic_prompt,
                text: plan.initial_prompt.clone().expect("checked at launch"),
                recordings: vec![],
                attachments: vec![],
                intent: Default::default(),
                steer_turn: None,
            };
            if self.available() {
                self.release_with(vec![prompt], now, out);
            } else {
                let mut queued = PromptQueue::default();
                let result = queued.enqueue(prompt.clone()).and_then(|()| {
                    self.queue
                        .iter()
                        .try_for_each(|p| queued.enqueue(p.clone()))
                });
                match result {
                    Ok(()) => {
                        self.queue = queued;
                        self.changed(None, out);
                    }
                    Err(reason) => out.dropped_prompts.push((prompt.listing(&id), reason)),
                }
            }
        }
        self.release_waiters(now, out);
    }

    /// Whether this prompt goes to Claude before the open turn ends.
    pub(super) fn joins_turn(&self, prompt: &QueuedPrompt) -> bool {
        self.adapter_version >= STEERS && for_open_turn(prompt) && self.turns.takes_prompts()
    }

    /// Whether Claude can have a prompt for the open turn right now. While
    /// it waits for the user's answer it reads nothing, so keep the prompt
    /// where the user can still take it back.
    fn can_hand_over(&self) -> bool {
        self.adapter_version >= STEERS
            && self.can_send()
            && self.turns.takes_prompts()
            && !self.requests.root_waiting()
    }

    /// Whether anything in the queue can go out now.
    pub(super) fn releasable(&self) -> bool {
        !self.queue.is_empty() && self.available()
            || self.can_hand_over() && self.queue.iter().any(for_open_turn)
    }

    /// Send everything that waited as one turn, or as one message to the
    /// open turn. A local handoff failure can free a turn outside an admitted
    /// step, and so can an answer to a permission request. The runtime's next
    /// deadline then drains the same queue.
    pub(super) fn release_waiters(&mut self, now: u64, out: &mut Effects) {
        while self.releasable() {
            if self.available() {
                self.release_with(vec![], now, out);
                continue;
            }
            let batch = self.queue.take_matching(for_open_turn);
            let lost: Vec<_> = batch.iter().map(listed).collect();
            if let Err(reason) = self.hand_over(batch, out) {
                self.changed(None, out);
                out.dropped_prompts
                    .extend(lost.into_iter().map(|prompt| (prompt, reason.into())));
            }
        }
    }

    /// Give Claude prompts for the open turn. Whatever it waits for that can
    /// go on in the background makes way, so it reads them within moments
    /// instead of when a long command ends. The user can count on that with
    /// every agent that takes prompts mid-turn (R-S4ME6).
    fn hand_over(
        &mut self,
        prompts: Vec<QueuedPrompt>,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        self.turns
            .inputs
            .hand_over(self.adapter_version, &self.session, prompts, out)?;
        self.changed(None, out);
        self.make_way(&self.tools.movable(), out);
        Ok(())
    }

    /// Ask only after the prompts are on their way. A tool that moves first
    /// would send Claude on without them. Failing to ask costs time alone.
    fn make_way(&self, tools: &[&str], out: &mut Effects) {
        if !tools.is_empty() {
            let _ = Command::Background { ids: tools }.send(
                self.adapter_version,
                out,
                OutboundKind::Protocol,
            );
        }
    }

    /// Claude refuses to move a command in its first seconds (observed in
    /// 2.1.354). It announces when it could, so ask again then. This also
    /// covers a tool that started after the prompt went out. A subagent's own
    /// tool is no business of the turn, and can have the same ID as one that
    /// is.
    pub(super) fn tool_can_move(&self, event: &Value, out: &mut Effects) {
        if event["subtype"] == "task_started"
            && event["parent_task_id"].is_null()
            && let Some(tool) = event["tool_use_id"].as_str()
            && self.tools.can_move(tool)
            && self.turns.inputs.handed().next().is_some()
        {
            self.make_way(&[tool], out);
        }
    }

    /// Put the prompts that Claude just read where it read them. Before its
    /// next reply and before the end of a turn it finished with them.
    pub(super) fn note_reads(
        &mut self,
        event: &Value,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        let read = self.turns.inputs.take_read(event)?;
        if read.is_empty() {
            return Ok(());
        }
        self.turns.joined(&read);
        self.confirmed = true;
        self.changed(None, out);
        for prompt in &read {
            out.read_prompts.extend(prompt.prompt_id.clone());
            out.event(super::input::row(prompt));
        }
        if let Some(line) = super::blocked::steered_warning(event) {
            out.notice(NoticeKind::Warning, line);
        }
        Ok(())
    }

    /// After anything that can end a turn: open the next one for the prompts
    /// that Claude still has to read ([`super::turns::Turns::carry_on`]).
    pub(super) fn carry_on(&mut self, out: &mut Effects) {
        let started_at_ms = out.event_time.unwrap_or_default();
        let Some(prompts) = self.turns.carry_on(started_at_ms) else {
            if self.turns.inputs.take_relist() {
                self.changed(None, out);
            }
            return;
        };
        self.turns.inputs.take_relist();
        self.context.new_turn();
        self.changed(None, out);
        for prompt in &prompts {
            out.event(super::input::row(prompt));
        }
        let turn = self.turns.active().expect("just opened").turn;
        out.event(Event::TurnStarted {
            turn,
            started_at_ms,
        });
    }

    /// `first` holds a prompt that comes ahead of the queue, or nothing.
    /// The queue joins it as far as one message can carry. Claude learns
    /// who wrote a message from a flag on the whole of it, so a prompt an
    /// agent sent never shares one with the user's. The other sender's
    /// prompts wait for the next turn rather than arrive under the wrong
    /// name (R-ACCKR).
    fn release_with(&mut self, first: Vec<QueuedPrompt>, now: u64, out: &mut Effects) {
        let ahead = first.len();
        let batch = self
            .queue
            .dequeue_together(first, |first, next| first.synthetic == next.synthetic);
        if batch.len() > ahead {
            self.changed(None, out);
        }
        if let Err(reason) = self.dispatch(&batch, now, out) {
            out.dropped_prompts
                .extend(batch.iter().map(|prompt| (listed(prompt), reason.into())));
        }
    }

    /// Queue IDs belong to the shared record. Publish the entire list
    /// even after removing its last entry.
    fn changed(&self, retracted: Option<String>, out: &mut Effects) {
        out.event(Event::QueueUpdated {
            prompts: self.listing(),
            retracted,
        });
    }

    /// Everything without a place in the conversation yet. What Claude
    /// already has comes first, since it reads that before anything here.
    pub(super) fn listing(&self) -> Vec<farhelm_proto::direct_agent::QueuedPrompt> {
        let handed =
            self.turns
                .inputs
                .handed()
                .map(|prompt| farhelm_proto::direct_agent::QueuedPrompt {
                    // Say this here. By the time the runtime fills in the rest, a
                    // later event of the step can have settled it.
                    wait: Some(PromptWait {
                        on: WaitsOn::CurrentStep,
                        since_ms: None,
                    }),
                    ..listed(prompt)
                });
        handed.chain(self.queue.listing()).collect()
    }

    /// Return the only remaining copy of each waiting prompt to
    /// the runtime for recovery. It already holds the launch text. Claude
    /// may still read what it was given, so that isn't a certain loss.
    pub(super) fn drop_waiting(&mut self, out: &mut Effects) {
        let handed = self.turns.inputs.abandon();
        if !handed.is_empty() || !self.queue.is_empty() {
            out.abandoned_prompts.extend(handed.iter().map(listed));
            out.dropped_prompts.extend(
                self.queue
                    .drop_first(DIRECT_AGENT_MAX_QUEUED_PROMPTS)
                    .into_iter()
                    .map(|prompt| (prompt, "Claude couldn't take this message".into())),
            );
            self.changed(None, out);
        }
    }

    /// A viewer may have seen a queued prompt just before it went
    /// out. A take-back alone never interrupts the new turn.
    fn retract(&mut self, id: String, out: &mut Effects) {
        if self.queue.retract(&id) {
            out.queue_removed = true;
            out.taken_back = Some(id.clone());
            self.changed(Some(id), out);
        }
    }

    /// Resolve both halves of a conditional stop against one state.
    /// Leave a later turn alone if the target already finished.
    fn stop(&mut self, target: StopTarget, out: &mut Effects) -> Result<(), String> {
        let number = match target {
            StopTarget::Queued { prompt_id } => {
                self.retract(prompt_id, out);
                None
            }
            StopTarget::Prompt {
                prompt_id,
                if_waiting,
            } if self.queue.contains(&prompt_id) => match if_waiting {
                Some(IfWaiting::Turn(turn)) => Some(turn),
                Some(IfWaiting::TakeBack) => {
                    self.retract(prompt_id, out);
                    None
                }
                None => None,
            },
            StopTarget::Prompt { prompt_id, .. } => self.turns.prompt_turn(&prompt_id),
            StopTarget::Turn { turn } => Some(turn),
            StopTarget::Request { request_id } => {
                return self.requests.answer(
                    self.adapter_version,
                    &request_id,
                    None,
                    &self.tasks,
                    out,
                );
            }
            StopTarget::Pending { .. } | StopTarget::Compact { .. } => None,
        };
        if self
            .turns
            .active()
            .is_some_and(|turn| Some(turn.turn) == number)
        {
            self.turns.interrupt(self.adapter_version, out)?;
            self.retire_requests(out);
        }
        Ok(())
    }
}
