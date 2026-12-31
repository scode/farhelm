//! A manual compaction can spend tokens. Keep the draft until the stream
//! identifies this viewer's request, including on a replacement snapshot.
//! After acceptance the shared metadata alone owns activity and outcome.

use super::*;
use farhelm_proto::direct_agent::{CompactStatus, SelectionPhase};

pub(super) const WAIT: &str = "Wait for compaction to finish. You can keep editing your draft.";
const UNCERTAIN: &str = "The conversation may have compacted. Review it before continuing, and don’t run /compact again to check.";

/// Edits revoke permission to consume the command, even if the user
/// eventually types the same thing again. They never cancel the request.
pub(super) struct Submission {
    request_id: String,
    draft: Option<Kept>,
}

impl DirectAgentView {
    /// An operation accepted from another viewer can win the race with our
    /// own submission. Stop should address the work the agent actually has.
    pub(super) fn compact_target(&self) -> Option<&str> {
        let meta = self.transcript.meta();
        if meta.compacting() {
            return meta.compact.as_ref().map(|op| op.request_id.as_str());
        }
        self.compact_request
            .as_ref()
            .map(|req| req.request_id.as_str())
    }

    /// Close the send path immediately, including the trip to the supervisor.
    pub(super) fn compacting(&self) -> bool {
        self.compact_target().is_some()
    }

    /// A shortcut can still arrive on a frame drawn before the operation.
    pub(super) fn refuse_while_compacting(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.compacting() {
            return false;
        }
        self.refusal = Some(ViewRefusal::Static(WAIT));
        cx.notify();
        true
    }

    /// A minimized question still needs an answer. A staged choice still
    /// belongs to the next prompt. Neither shows up as an open turn.
    fn compact_obstacle(&self, cx: &Context<Self>) -> Option<&'static str> {
        let meta = self.transcript.meta();
        if !self.conversation_uncovered() || self.hidden {
            return Some(NOT_CONNECTED_TEXT);
        }
        if !self.conversation_shown() {
            return Some(NOT_SHOWN_TEXT);
        }
        if !meta.compact_supported {
            return Some(PICK_WITHDRAWN_TEXT);
        }
        if !self.ready() || self.closed().is_some() {
            return Some(NOT_READY_TEXT);
        }
        if !self.chips.is_empty()
            || !self.recordings.is_empty()
            || self.attachments.read(cx).outstanding() != 0
            || crate::voice::controller::recording_for(cx.entity_id(), cx)
            || crate::voice::recordings::kept(&self.target.session, cx).is_some()
        {
            return Some(
                "Finish uploads and send or remove files and recordings before compacting.",
            );
        }
        if self.answering.is_some()
            || self.transcript.ask().is_some()
            || !self.transcript.questions().is_empty()
            || self.answer_on_its_way()
        {
            return Some("Answer the outstanding requests before compacting.");
        }
        let permission = meta.permissions.as_ref().and_then(|o| o.pending.as_ref());
        if meta.selection_phase == Some(SelectionPhase::NextStart)
            || permission.is_some_and(|pending| !pending.dispatched)
        {
            return Some(
                "Send a message in a new turn to apply the pending settings before compacting.",
            );
        }
        if self.permission_request.is_some()
            || self.actions.borrow().awaiting_setting()
            || meta.selection_phase.is_some()
            || meta.config_options.iter().any(|o| o.pending.is_some())
            || permission.is_some()
        {
            return Some("Wait for the agent to confirm the change before compacting.");
        }
        // Once checking ends there may be no other reply to wait for.
        if meta.unverified.is_some() {
            return Some(
                "The model settings couldn’t be confirmed. Choose the model again and start a new turn before compacting.",
            );
        }
        let agents = &self.transcript.subagents;
        if agents.background_count != 0
            || agents.incomplete
            || self.clear_obstacle().is_some()
            || self.outbox.borrow().entries.iter().any(|e| e.unsettled())
        {
            return Some("Wait for the agent and any background work to finish before compacting.");
        }
        None
    }

    /// Only a visible menu choice reaches here. Leave the command editable
    /// while waiting for acceptance and leave the reader's scroll position alone.
    pub(super) fn request_compact(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(reason) = self.compact_obstacle(cx) {
            self.refusal = Some(ViewRefusal::Static(reason));
            cx.notify();
            return;
        }
        let (Some(handle), Some(attachment), Some(run @ FailedRun::Id(_))) =
            (&self.handle, self.attachment, self.run)
        else {
            self.refusal = Some(ViewRefusal::Static(NOT_CONNECTED_TEXT));
            cx.notify();
            return;
        };
        let request_id = uuid::Uuid::new_v4().to_string();
        self.compact_request = Some(Submission {
            request_id: request_id.clone(),
            draft: Some(self.slash.draft.clone()),
        });
        self.actions.borrow_mut().acted(self.chat());
        handle.input(
            attachment,
            vec![DirectAgentInput::Compact {
                request_id,
                run,
                conversation: self.conversation,
            }],
        );
        self.slash.close(window, cx);
        self.clear_voice_note();
        self.refusal = None;
        self.clear_refusal = None;
        self.compact_refusal = None;
        self.voice_generation = self.voice_generation.wrapping_add(1);
        cx.notify();
    }

    /// Undo can restore identical bytes before the acknowledgement arrives.
    pub(super) fn forget_compact_draft(&mut self) {
        if let Some(request) = &mut self.compact_request {
            request.draft = None;
        }
    }

    /// A refusal can only settle the initiating viewer's unaccepted request.
    pub(super) fn compact_refused(&mut self, request_id: &str, text: &str) {
        if self
            .compact_request
            .take_if(|r| r.request_id == request_id)
            .is_some()
        {
            self.actions.borrow_mut().compact_refused(request_id);
            self.compact_refusal = Some(HostText::from_host(text));
            if !self.compacting() {
                self.compact_ended();
            }
        }
    }

    /// An upload that began during the operation can finish later. Retire
    /// its permission to send automatically on the way out as well as in.
    pub(super) fn compact_ended(&mut self) {
        self.stopped_compact = None;
        self.voice_generation = self.voice_generation.wrapping_add(1);
        if self.refusal == Some(ViewRefusal::Static(WAIT)) {
            self.refusal = None;
        }
    }

    /// Process each update before the next one, so a single delivery can
    /// both accept and finish a request. A new attachment can't deliver the
    /// old viewer's refusal. Keep its draft if the snapshot lacks evidence.
    pub(super) fn follow_compact(
        &mut self,
        snapshot: bool,
        was_compacting: bool,
        cx: &mut Context<Self>,
    ) {
        let meta = self.transcript.meta();
        if !was_compacting && meta.compacting() {
            self.voice_generation = self.voice_generation.wrapping_add(1);
            self.compact_refusal = None;
        } else if self.transcript.turn().is_some() {
            self.compact_refusal = None;
        }
        if let Some(request) = &self.compact_request {
            if meta
                .compact
                .as_ref()
                .is_some_and(|op| op.request_id == request.request_id)
            {
                if let Some(draft) = self.compact_request.take().and_then(|req| req.draft)
                    && draft == self.slash.draft
                    && let Some(composer) = &self.composer
                    && !composer.state.holds_marked_text(cx)
                    && composer.state.text(cx).as_ref() == draft.text
                    && composer
                        .window
                        .update(cx, |_, window, cx| {
                            composer.state.set_text("", window, cx);
                        })
                        .is_ok()
                {
                    self.end_history_walk(HistoryExit::Setting, cx);
                }
            } else if snapshot || self.closed().is_some() {
                self.compact_request = None;
                self.compact_refusal = Some(HostText::from_host(UNCERTAIN));
            }
        }
        if was_compacting && !self.compacting() {
            self.compact_ended();
        }
    }

    /// Keep one result in the editor area, even when the transcript is
    /// scrolled up. A refusal here takes precedence over an earlier result.
    pub(super) fn compact_note(&self) -> Option<HostSentence> {
        let line =
            HostSentence::new("direct-agent-compact-note").announced(gpui::accesskit::Live::Polite);
        if let Some(reason) = &self.compact_refusal {
            return Some(line.host(reason));
        }
        if self.compacting() {
            return None;
        }
        let meta = self.transcript.meta();
        Some(line.text(match meta.compact.as_ref()?.status {
            CompactStatus::Running => return None,
            CompactStatus::Succeeded if meta.context.is_none() => "Conversation compacted. Context usage unavailable.",
            CompactStatus::Succeeded => "Conversation compacted.",
            CompactStatus::Stopped => "Compaction stopped.",
            CompactStatus::Failed if !meta.compact_supported => "Compaction failed. /compact is unavailable in this session. You can continue without it.",
            CompactStatus::Failed => "Compaction failed. You can continue without compacting or start a new conversation to free context.",
            CompactStatus::Uncertain => UNCERTAIN,
        }))
    }
}
