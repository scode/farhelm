//! Claude keeps the Query alive across a clear. The reset names the
//! new transcript, but the next init names the resumable SDK session.
//! Neither one proves that Claude has saved a user turn.

use super::{
    Command, Effects, INVALID, MISMATCH, NoticeKind, OutboundKind, Query, Setup, root,
    setup::valid_uuid,
};
use farhelm_proto::direct_agent::{PendingChange, PendingKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Keep the command's identity through adoption. Only a matching
/// refusal may release the queue without a transcript switch.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Clear {
    pub(super) id: String,
    #[serde(default)]
    pub(super) stage: Stage,
    /// None means the deadline passed without a definite answer.
    pub(super) deadline: Option<u64>,
}

/// A refusal is conclusive only until we see the transcript change.
/// Keep this distinction when a supervisor takes over between frames.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Stage {
    #[default]
    Requested,
    Reset,
    CheckingAuto,
}

/// The previous locator can still carry background task notifications.
/// Never use the transcript ID as an argument to resume.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Reset {
    conversation: String,
    /// Open belongs to the Query. Its host receipt can lag behind
    /// a transcript switch. Only use this ID to verify that write.
    pub(super) opened: String,
    pub(super) previous: String,
    /// The host can still owe a receipt from two or more resets ago.
    /// Only that exact input position may name its original session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) pending_write: Option<(u64, String)>,
    trigger: Option<String>,
    /// The command disappears at setup completion. Retain the match for
    /// later attachments, including across adoption. Missing proof cannot
    /// authorize sending an earlier viewer's prompts.
    #[serde(default)]
    pub(super) requested: bool,
}

impl Query {
    pub(super) fn awaiting_root(&self) -> bool {
        self.reset
            .as_ref()
            .is_some_and(|r| r.previous == self.session)
    }

    /// A replacement supervisor must continue counting even after the
    /// previous Clear has finished and its command ID is gone.
    fn advance_clear(&mut self) -> Result<(), &'static str> {
        self.clear_step = Some(
            self.clear_step
                .unwrap_or_default()
                .checked_add(1)
                .ok_or(INVALID)?,
        );
        Ok(())
    }

    /// A hit on Escape cannot undo a command Claude may have read.
    /// Reset names the transcript. Init and the mode check only control
    /// when prompts queued for that transcript can leave Farhelm.
    pub(super) fn pending_clear(&self) -> Option<PendingChange> {
        if self.failure.is_some() {
            return None;
        }
        let clear = self.clearing.as_ref()?;
        Some(PendingChange {
            id: self.clear_step.unwrap_or_default(),
            kind: PendingKind::Clear {
                can_give_up: false,
                named: clear.stage != Stage::Requested,
            },
        })
    }

    /// Only an explicit action may ask the adapter to interpret a command.
    /// Prompt text always takes the literal Send path.
    pub(super) fn start_clear(&mut self, now: u64, out: &mut Effects) -> Result<(), String> {
        if !self.queue.is_empty() {
            return Err("Take back queued prompts before clearing the conversation.".into());
        }
        if self.requests.needs_answer() {
            return Err("Answer or dismiss Claude's pending requests before clearing.".into());
        }
        if !self.available() {
            return Err("Wait for Claude to finish before clearing the conversation.".into());
        }
        if !self.clear_available {
            return Err("Claude's built-in /clear command is unavailable in this session. Start a new session instead.".into());
        }
        self.advance_clear()?;
        let id = Uuid::new_v4().to_string();
        Command::Clear {
            session: &self.session,
            id: &id,
        }
        .send(self.adapter_version, out, OutboundKind::NewConversation)
        .map_err(|_| INVALID)?;
        // An answer to the previous turn can race the reset. Leave a
        // settled reading alone until the conversation actually changes.
        self.context.drop_read();
        self.clearing = Some(Clear {
            id,
            stage: Stage::Requested,
            deadline: Some(now.saturating_add(60_000)),
        });
        Ok(())
    }

    pub(super) fn clear_refused(&mut self, out: &mut Effects) {
        if self
            .clearing
            .take_if(|c| c.stage == Stage::Requested)
            .is_some()
        {
            // A cold Restart verified the target before the first prompt.
            // A discarded write rules out this Clear, but a gap could
            // still have hidden an independent reset.
            self.confirmed |= self.resuming && !self.lost_continuity;
            out.notice(NoticeKind::Warning, "Claude didn't confirm clearing the conversation. Check the conversation before sending another prompt.".into());
        }
    }

    /// A reset from another source is still a transcript boundary. Retire
    /// old callbacks, including on adoption, without resetting run counters.
    pub(super) fn reset_root(
        &mut self,
        event: &Value,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        let conversation = event["new_conversation_id"]
            .as_str()
            .filter(|s| valid_uuid(s))
            .ok_or(INVALID)?;
        if !root(event, &self.session) || !matches!(self.setup, Setup::Ready { .. }) {
            return Err(MISMATCH);
        }
        if self
            .reset
            .as_ref()
            .is_some_and(|r| r.conversation == conversation)
        {
            return Ok(());
        }
        // Mode receipts carry no session ID. A second switch makes the
        // outstanding receipt ambiguous, but the new transcript is real
        // even when we must close the query or it has already timed out.
        let ambiguous_receipt = self.checking_auto();
        self.advance_clear()?;
        let trigger = event["user_message_uuid"]
            .as_str()
            .filter(|id| valid_uuid(id));
        let matched = self.clearing.as_ref().is_some_and(|c| {
            // A malformed UUID isn't the same as an omitted trigger.
            c.stage == Stage::Requested
                && (event.get("user_message_uuid").is_none() || trigger == Some(c.id.as_str()))
        });
        if matched {
            self.clearing.as_mut().unwrap().stage = Stage::Reset;
        } else {
            self.clearing = Some(Clear {
                id: trigger.unwrap_or(conversation).into(),
                stage: Stage::Reset,
                deadline: Some(now.saturating_add(60_000)),
            });
            out.notice(
                NoticeKind::Warning,
                "Claude started a new conversation without confirming a /clear request from Farhelm."
                    .into(),
            );
        }
        self.reset = Some(Reset {
            opened: self
                .reset
                .as_ref()
                .map_or(&self.session, |r| &r.opened)
                .clone(),
            previous: self.session.clone(),
            pending_write: self.reset.as_ref().and_then(|r| r.pending_write.clone()),
            conversation: conversation.into(),
            trigger: trigger.map(str::to_owned),
            requested: matched,
        });
        self.resuming = false;
        self.context.reset();
        self.confirmed = false;
        self.current_mode = Default::default();
        out.fresh_transcript = true;
        out.withdraw_unsent = true;
        self.turns.reset();
        // These messages were written against the old transcript. Let the
        // viewer recall them and decide which still make sense.
        self.drop_waiting(out);
        // Resolving a question copies its text into history. The viewer
        // will attach to a fresh snapshot, so carry only the warnings.
        let mut retired = Effects::default();
        self.requests.end(&mut retired);
        self.replies.finish(&mut retired);
        self.tools.end(self.run_tag, &mut retired);
        for event in retired.events {
            if matches!(
                event,
                farhelm_proto::direct_agent::DirectAgentOutput::Notice { .. }
            ) {
                out.event(event);
            }
        }
        let work = self.tasks.project(&self.requests);
        if work.background_count > 0 || work.incomplete {
            out.notice(NoticeKind::Warning, "Background work from the previous conversation may still be running. Use Stop to end it, or Restart when available.".into());
        }
        if ambiguous_receipt {
            return Err(MISMATCH);
        }
        Ok(())
    }

    /// Old text and decisions cannot enter the new conversation. Keep
    /// consuming result sequence numbers and task updates for the Query.
    pub(super) fn after_reset(
        &mut self,
        event: &Value,
        plan: &super::super::driver::LaunchPlan,
        now: u64,
        out: &mut Effects,
    ) -> Result<bool, &'static str> {
        let Some(reset) = &self.reset else {
            return Ok(false);
        };
        if root(event, &reset.previous) {
            if event["type"] == "system"
                && event["subtype"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("task_"))
            {
                self.tasks
                    .observe_with_tools(event, &self.tools, &self.requests, out)?;
            }
            return Ok(true);
        }
        if self.awaiting_root() {
            if event["type"] != "system" || event["subtype"] != "init" {
                return Ok(true);
            }
            let id = event["session_id"]
                .as_str()
                .filter(|s| valid_uuid(s))
                .ok_or(INVALID)?;
            if event["cwd"] != plan.cwd
                || id == reset.conversation
                || plan.conversation.as_deref() == Some(id)
            {
                return Err(MISMATCH);
            }
            // This init identifies the new root even if its mode makes
            // Guarded fail before we can install the resume target.
            let needs_result = reset.trigger.is_some();
            self.observe_mode(event["permissionMode"].as_str());
            if plan.guarded {
                // A model mismatch alone closes without interrupting an
                // idle turn. A conflicting mode always needs the interrupt.
                if event["permissionMode"] != "auto" {
                    self.close(super::MODE, true, out);
                    return Ok(true);
                }
                self.check_model(event["model"].as_str().ok_or(super::MODEL)?)?;
            }
            self.advance_clear()?;
            self.session = id.into();
            if !needs_result {
                self.finish_reset(plan.guarded, now, out)?;
            }
            return Ok(false);
        }
        if event["type"] == "result"
            && root(event, &self.session)
            && reset.trigger.is_some()
            && event["user_message_uuid"].as_str() == reset.trigger.as_deref()
        {
            self.turns.inputs.observe(event, &self.session, None, out)?;
            if event.get("queued_turn_count").is_some() {
                self.turns.observe_queue(event)?;
            }
            self.finish_reset(plan.guarded, now, out)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn checking_auto(&self) -> bool {
        self.clearing
            .as_ref()
            .is_some_and(|c| c.stage == Stage::CheckingAuto)
    }

    /// Init identifies the model we checked against the catalog. The SDK
    /// must also accept auto again before any queued input can go out.
    fn finish_reset(
        &mut self,
        guarded: bool,
        now: u64,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        let clear = self
            .clearing
            .as_mut()
            .filter(|c| c.stage == Stage::Reset)
            .ok_or(INVALID)?;
        if guarded {
            Command::Auto
                .send(self.adapter_version, out, OutboundKind::Protocol)
                .map_err(|_| INVALID)?;
            clear.stage = Stage::CheckingAuto;
            clear.deadline = Some(now.saturating_add(60_000));
            self.advance_clear()?;
        } else {
            self.clearing = None;
        }
        Ok(())
    }

    /// Checkpoint IDs can later feed a command. Reject malformed ones
    /// before the host journal can release another write.
    pub(super) fn valid_clear(&self) -> bool {
        self.clearing.as_ref().is_none_or(|c| valid_uuid(&c.id))
            && self.reset.as_ref().is_none_or(|r| {
                valid_uuid(&r.opened)
                    && valid_uuid(&r.previous)
                    && r.pending_write
                        .as_ref()
                        .is_none_or(|(_, id)| valid_uuid(id))
                    && valid_uuid(&r.conversation)
                    && r.trigger.as_deref().is_none_or(valid_uuid)
                    && (!self.awaiting_root() || !self.confirmed)
            })
    }
}
