//! Claude always waits for the root. The viewer can take back anything
//! still in the queue. A prompt already handed to the SDK needs a
//! turn-specific interrupt instead.

use super::super::{driver::LaunchPlan, prompts::PromptQueue};
use super::{Effects, Query, QueuedPrompt};
use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_QUEUED_PROMPTS, DirectAgentInput as Input, DirectAgentOutput as Event,
    IfWaiting, QuestionAction, StopTarget, question_response_fits,
};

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
                if !recordings.is_empty() || steer_turn.is_some() {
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
                } else {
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

    /// Send everything that waited as one turn. A local handoff failure can
    /// free a turn outside an admitted step. The runtime's next deadline
    /// then drains the same queue.
    pub(super) fn release_waiters(&mut self, now: u64, out: &mut Effects) {
        while self.available() && !self.queue.is_empty() {
            self.release_with(vec![], now, out);
        }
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
            out.dropped_prompts.extend(batch.iter().map(|prompt| {
                let id = prompt.prompt_id.as_deref().expect("queue binds IDs");
                (prompt.listing(id), reason.into())
            }));
        }
    }

    /// Queue IDs belong to the shared record. Publish the entire list
    /// even after removing its last entry.
    fn changed(&self, retracted: Option<String>, out: &mut Effects) {
        out.event(Event::QueueUpdated {
            prompts: self.queue.listing(),
            retracted,
        });
    }

    /// Return the only remaining copy of each waiting prompt to
    /// the runtime for recovery. It already holds the launch text.
    pub(super) fn drop_waiting(&mut self, out: &mut Effects) {
        if !self.queue.is_empty() {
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
