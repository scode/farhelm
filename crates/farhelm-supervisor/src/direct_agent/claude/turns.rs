//! An SDK result is the end of a unit of work, which needn't be
//! the user's. In particular, Claude can react to a task notification
//! between the dispatch of a prompt and the first reply naming it.

use super::super::driver::{Effects, OutboundKind};
use super::super::prompts::{MAX_JOINED, PromptRecord, PromptState, QueuedPrompt, joined};
use super::super::transcript::fits_stream_id;
use super::input::{Inputs, MAX_TURN_PROMPTS};
use super::wire::{Command, STEERS};
use farhelm_proto::direct_agent::{ActiveTurn, DirectAgentOutput as Event, NoticeKind, StopReason};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const INVALID: &str =
    "Claude didn't report how the turn ended. Work may continue. Use Stop to end the session.";

/// Keep the SDK identity after pickup so a repeated stamp on the result
/// still closes the right turn. A turn Claude started has no submission.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Submission {
    prompt: String,
    sdk: String,
    /// Format 21. The prompts that went out with `prompt`. They share its
    /// turn, so a stop naming any of them stops all.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "joined"
    )]
    joined: Vec<String>,
    /// A provisional dispatch can still be rejected locally outside
    /// a step that could send denials. Wait for the host write before
    /// attaching root decisions. This says nothing about SDK pickup.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    written: bool,
    /// Formats 15 through 17 saved when to warn that Claude hadn't
    /// started. There is no such warning any more. Accept and drop it.
    #[serde(default, rename = "pickup_deadline", skip_serializing)]
    _pickup_deadline: Option<u64>,
}

impl Submission {
    fn prompts(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.prompt).chain(&self.joined)
    }
}

/// An interrupt is a request. Keep the clock and stop target until
/// Claude supplies the outcome, even after receiving the receipt.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    active: ActiveTurn,
    submission: Option<Submission>,
    interrupted: bool,
    /// Format 22. The prompts Claude read during this turn, by ID. A stop
    /// naming one of them stops the turn it joined.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    steered: Vec<String>,
}

impl Turn {
    /// Every prompt whose row is in this turn.
    fn prompts(&self) -> impl Iterator<Item = &String> {
        self.submission
            .iter()
            .flat_map(Submission::prompts)
            .chain(&self.steered)
    }
}

/// Root work can still hold the queue after its visible clock stops.
/// Save both so adoption cannot release a waiting prompt too soon.
#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Turns {
    pub(super) inputs: Inputs,
    last: u64,
    open: Option<Turn>,
    /// A result can precede the interrupt receipt. The next prompt
    /// mustn't become the target of an interrupt still in transit.
    interrupt_pending: bool,
    sdk_queued: bool,
}

impl Turns {
    /// The record can trim a read prompt while its turn is still
    /// running. An unread one must retain both halves of its identity.
    pub(super) fn validate(&self, version: u8, record: &PromptRecord) -> Result<(), &'static str> {
        self.inputs.validate(record)?;
        let handed = self.inputs.handed().next().is_some();
        let Some(turn) = &self.open else {
            // A turn that ends with prompts still unread hands over to one
            // that reads them, so they never outlive the last turn.
            return if handed { Err(INVALID) } else { Ok(()) };
        };
        if version < STEERS && (handed || !turn.steered.is_empty())
            || turn.steered.len() > MAX_TURN_PROMPTS
            || turn.steered.iter().any(|prompt| {
                !fits_stream_id(prompt)
                    || record
                        .get(prompt)
                        .is_some_and(|e| e.state != PromptState::Sent || !e.read)
            })
        {
            return Err(INVALID);
        }
        if self.last == 0 || self.last != turn.active.turn {
            return Err(INVALID);
        }
        if let Some(s) = &turn.submission {
            if !super::setup::valid_uuid(&s.sdk) || s.joined.len() > MAX_JOINED {
                return Err(INVALID);
            }
            for prompt in s.prompts() {
                let entry = record.get(prompt);
                let unread = entry.is_some_and(|e| !e.read);
                if !fits_stream_id(prompt)
                    || entry.is_some_and(|e| e.state != PromptState::Sent)
                    || (unread && !self.inputs.matches(prompt, &s.sdk))
                {
                    return Err(INVALID);
                }
            }
        }
        Ok(())
    }

    /// Whether any saved state here needs format 21.
    pub(super) fn has_joined(&self) -> bool {
        self.inputs.has_joined()
            || self
                .open
                .as_ref()
                .and_then(|turn| turn.submission.as_ref())
                .is_some_and(|s| !s.joined.is_empty())
    }

    /// Output can continue after stdin closes. Retire only the
    /// discarded submission and keep the process-wide result index. If the
    /// host wrote that one, the loss is of a prompt sent during its turn,
    /// which goes on.
    pub(super) fn discarded(&mut self, out: &mut Effects) {
        if self
            .open
            .as_ref()
            .and_then(|t| t.submission.as_ref())
            .is_some_and(|s| !s.written)
        {
            self.finish(StopReason::Error, None, out);
        }
    }

    /// Release the receipt hold without inferring that the turn ended.
    pub(super) fn interrupt_discarded(&mut self) {
        self.interrupt_pending = false;
    }

    /// A mode conflict can precede the first visible turn. Interrupt
    /// even then, unless Escape already requested it.
    pub(super) fn fail(&mut self, version: u8, mode_conflict: bool, out: &mut Effects) {
        // A pending receipt can belong to an earlier turn. No new
        // turn will follow this failure, so we needn't wait for it.
        if mode_conflict && !self.open.as_ref().is_some_and(|turn| turn.interrupted) {
            let _ = Command::Interrupt.send(version, out, OutboundKind::Cancel);
        } else {
            let _ = self.interrupt(version, out);
        }
        self.end(StopReason::Error, out);
    }

    /// The old clock disappeared with its transcript. Keep the turn
    /// counter and any interrupt in flight so it cannot hit a new turn.
    pub(super) fn reset(&mut self) {
        self.open = None;
        self.inputs.reset();
        self.sdk_queued = false;
    }

    /// Close the visible clock without inventing a completion time
    /// or inferring that Claude read the prompt.
    pub(super) fn end(&mut self, reason: StopReason, out: &mut Effects) {
        self.finish(reason, None, out);
        // A failure can precede the last results in the journal.
        // Keep their sequence even though pickup can no longer settle.
        self.inputs.reset();
        self.interrupt_pending = false;
        self.sdk_queued = false;
    }

    /// The runtime uses this same identity for the live stop button
    /// and the one shown after adoption.
    pub(super) fn active(&self) -> Option<ActiveTurn> {
        self.open.as_ref().map(|turn| turn.active)
    }

    /// An interrupted root keeps its clock while the result is in
    /// flight, but can't obtain any more approvals.
    pub(super) fn accepts_approvals(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|t| !t.interrupted && t.submission.as_ref().is_none_or(|s| s.written))
    }

    /// A pending interrupt receipt alone can refer to an earlier turn.
    pub(super) fn interrupted(&self) -> bool {
        self.open.as_ref().is_some_and(|turn| turn.interrupted)
    }

    /// A late receipt mustn't authorize a different provisional turn.
    pub(super) fn written(&mut self, id: &str) {
        self.inputs.written(id);
        if let Some(s) = self.open.as_mut().and_then(|t| t.submission.as_mut())
            && s.prompts().any(|p| p == id)
        {
            s.written = true;
        }
    }

    /// Clear consumes its own result without picking up a user prompt.
    /// Its queue count still describes work waiting in the new root.
    pub(super) fn observe_queue(&mut self, event: &Value) -> Result<(), &'static str> {
        self.sdk_queued = event["queued_turn_count"].as_u64().ok_or(INVALID)? > 0;
        Ok(())
    }

    /// The shared queue may have other holds (setup, approvals or a
    /// clear). This answers only whether the root can take new work.
    pub(super) fn busy(&self) -> bool {
        self.open.is_some() || self.sdk_queued || self.interrupt_pending
    }

    /// Whether the open turn can take another prompt. Claude reads nothing
    /// more in an interrupted one. Until the receipt for an interrupt comes,
    /// a new prompt could also end up in its way.
    pub(super) fn takes_prompts(&self) -> bool {
        !self.interrupt_pending
            && self.open.as_ref().is_some_and(|turn| {
                !turn.interrupted
                    && turn.prompts().count() + self.inputs.handed().count() < MAX_TURN_PROMPTS
            })
    }

    /// Claude read these during the open turn.
    pub(super) fn joined(&mut self, prompts: &[QueuedPrompt]) {
        if let Some(turn) = &mut self.open {
            turn.steered
                .extend(prompts.iter().filter_map(|p| p.prompt_id.clone()));
        }
    }

    /// Claude ended the turn without reading every prompt it was given, and
    /// starts on them by itself. Open that turn now with the first message.
    /// The rest join when Claude shows that it read them. Waiting for its
    /// first output instead would leave nothing to stop and no clock, while
    /// other prompts could pass these. Returns the prompts that opened it.
    pub(super) fn carry_on(&mut self, started_at_ms: u64) -> Option<Vec<QueuedPrompt>> {
        if self.open.is_some() {
            return None;
        }
        let turn = self.last.checked_add(1)?;
        let next = self.inputs.succeed()?;
        let mut ids = next
            .prompts
            .iter()
            .map(|p| p.prompt_id.clone().expect("checked at handover"));
        self.last = turn;
        self.open = Some(Turn {
            active: ActiveTurn {
                turn,
                started_at_ms,
                uncertain: false,
            },
            submission: Some(Submission {
                written: next.written,
                prompt: ids.next().expect("checked at handover"),
                joined: ids.collect(),
                sdk: next.sdk,
                _pickup_deadline: None,
            }),
            interrupted: false,
            steered: vec![],
        });
        Some(next.prompts)
    }

    /// A stop addressed to an old prompt must never interrupt its successor.
    /// A prompt that Claude holds belongs to the open turn, even if Claude
    /// may end up reading it in the next.
    pub(super) fn prompt_turn(&self, prompt: &str) -> Option<u64> {
        let turn = self.open.as_ref()?;
        (turn.prompts().any(|p| p == prompt) || self.inputs.handed_prompt(prompt).is_some())
            .then_some(turn.active.turn)
    }

    /// Allocate a clock only at dispatch, never when the prompt joins
    /// the queue. Its echo and start both precede any SDK output. All of
    /// `prompts` share the one clock and the one outcome.
    pub(super) fn dispatch(
        &mut self,
        version: u8,
        session: &str,
        prompts: &[QueuedPrompt],
        now: u64,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if self.busy() {
            return Err("Claude is still working.");
        }
        let turn = self.last.checked_add(1).ok_or("Too many turns.")?;
        let sdk = self
            .inputs
            .send(version, session, prompts, turn, now, out)?;
        let mut ids = prompts
            .iter()
            .map(|p| p.prompt_id.clone().expect("checked at dispatch"));
        self.last = turn;
        self.open = Some(Turn {
            active: ActiveTurn {
                turn,
                started_at_ms: now,
                uncertain: false,
            },
            submission: Some(Submission {
                written: false,
                prompt: ids.next().expect("checked at dispatch"),
                joined: ids.collect(),
                sdk,
                _pickup_deadline: None,
            }),
            interrupted: false,
            steered: vec![],
        });
        Ok(())
    }

    /// Observe the first actual output of an autonomous turn. A session
    /// state update alone can just be bookkeeping for an earlier result.
    fn autonomous(&mut self, out: &mut Effects) -> Result<(), &'static str> {
        self.last = self.last.checked_add(1).ok_or("Too many turns.")?;
        let started_at_ms = out.event_time.unwrap_or_default();
        self.open = Some(Turn {
            active: ActiveTurn {
                turn: self.last,
                started_at_ms,
                uncertain: false,
            },
            submission: None,
            interrupted: false,
            steered: vec![],
        });
        out.event(Event::TurnStarted {
            turn: self.last,
            started_at_ms,
        });
        Ok(())
    }

    /// When the wait for this prompt's pickup began. Farhelm never gives
    /// up on it, resends it or warns. A viewer only says how long it has
    /// been (R-S4ME6). A prompt sent during a turn is listed as waiting until
    /// Claude reads it, so it has no such wait.
    pub(super) fn handed_over(&self, prompt: &str) -> Option<u64> {
        let turn = self.open.as_ref()?;
        turn.submission
            .as_ref()?
            .prompts()
            .any(|p| p == prompt)
            .then_some(turn.active.started_at_ms)
    }

    /// Escape and a policy failure can race. Send at most one interrupt
    /// for a turn even if its receipt reports failure.
    pub(super) fn interrupt(&mut self, version: u8, out: &mut Effects) -> Result<(), &'static str> {
        let turn = self.open.as_ref().ok_or("Claude has no open turn.")?;
        if turn.interrupted {
            return Err(
                "Farhelm already asked Claude to interrupt this turn. Use Stop to end the session.",
            );
        }
        self.interrupt_command(version, None, out)?;
        self.open
            .as_mut()
            .expect("open turn checked above")
            .interrupted = true;
        Ok(())
    }

    /// Interrupts are Query-wide. Hold a later prompt behind the
    /// receipt even when the target command has no visible turn.
    pub(super) fn interrupt_command(
        &mut self,
        version: u8,
        compact: Option<&str>,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if self.interrupt_pending {
            return Err(
                "Claude is still handling the previous interrupt. Try again when it finishes.",
            );
        }
        compact
            .map_or(Command::Interrupt, |id| Command::CompactInterrupt { id })
            .send(version, out, OutboundKind::Cancel)
            .map_err(|_| INVALID)?;
        self.interrupt_pending = true;
        Ok(())
    }

    /// A local refusal leaves stdin usable. The runtime records the
    /// loss and defers any further dispatch to an admitted step.
    pub(super) fn lost(&mut self, id: &str, out: &mut Effects) {
        self.inputs.forget(id);
        // Losing one prompt of a write loses them all. The first one named
        // ends the turn, so the rest find nothing to end.
        if self.handed_over(id).is_some() {
            out.notice(NoticeKind::Error, "The prompt didn't reach Claude.".into());
            self.finish(StopReason::Error, None, out);
        }
    }

    /// Even a successful receipt doesn't say whether the turn stopped.
    /// The SDK can explicitly report that inputs remain queued. That is no
    /// surprise for prompts sent during the turn. Claude goes on with them
    /// next, which viewers can see. It may have started already if the
    /// receipt comes after the interrupted turn's result.
    pub(super) fn receipt(
        &mut self,
        failed: bool,
        queued: Option<&[String]>,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if !std::mem::take(&mut self.interrupt_pending) {
            return Err(
                "Claude sent an unexpected interrupt response. Work may continue. Use Stop to end the session.",
            );
        }
        if failed || queued.is_none() {
            out.notice(
                NoticeKind::Warning,
                "Claude didn't confirm the interrupt. Work may continue.".into(),
            );
        } else if let Some(ids) = queued {
            let open = self.open.as_ref();
            let submitted = |id: &String| {
                open.and_then(|turn| turn.submission.as_ref())
                    .is_some_and(|s| *id == s.sdk)
            };
            // Even a listed prompt can be subject to the SDK's
            // first-command abort latch. Don't retry the interrupt.
            let stopped = open.is_some_and(|turn| turn.interrupted);
            let text = if stopped && ids.iter().any(submitted) {
                "Claude still had this prompt queued at the interrupt. It may run. Use Stop to end the session."
            } else if ids
                .iter()
                .any(|id| !submitted(id) && !self.inputs.holds(id))
            {
                "Claude still has queued input. Work may continue."
            } else {
                return Ok(());
            };
            out.notice(NoticeKind::Warning, text.into());
        }
        Ok(())
    }

    /// Process all SDK events in order. The caller handles session
    /// transitions and checks policy before releasing any waiting input.
    /// Return true only for evidence naming the current user submission.
    pub(super) fn observe(
        &mut self,
        event: &Value,
        session: &str,
        out: &mut Effects,
    ) -> Result<bool, &'static str> {
        // A fatal startup result can omit both counters. The adapter
        // deliberately withholds the associated raw error text.
        if event["type"] == "result" && !event["startup_failure_reason"].is_null() {
            return Err(match event["startup_failure_reason"].as_str() {
                Some("config_file_invalid") => {
                    "Claude couldn't read its configuration. Check Claude Code on the session host."
                }
                Some("org_signin_ended" | "gateway_signin_required") => {
                    "Sign in to Claude Code on the session host and try again."
                }
                Some("resume_target_not_found") => {
                    "Claude couldn't find the saved conversation on the session host."
                }
                _ => "Claude couldn't start. Check Claude Code on the session host.",
            });
        }
        let active = self
            .open
            .as_ref()
            .and_then(|turn| turn.submission.as_ref())
            .map(|s| s.sdk.as_str());
        let matched = self.inputs.observe(event, session, active, out)?;
        if !super::root(event, session) {
            return Ok(false);
        }
        match event["type"].as_str() {
            Some("stream_event" | "assistant") if self.open.is_none() => self.autonomous(out)?,
            Some("result") => {
                self.observe_queue(event)?;
                let closing = self
                    .open
                    .as_ref()
                    .filter(|t| t.submission.is_none() || matched);
                let interrupted =
                    self.interrupt_pending || self.open.as_ref().is_some_and(|t| t.interrupted);
                let ours = closing.is_some_and(|t| t.submission.is_some());
                let closes = closing.is_some();
                let mut reason = outcome(event, interrupted, out)?;
                if !closes {
                    return Ok(false);
                }
                // A hook that keeps a prompt from Claude leaves a result
                // that otherwise reads as an empty reply. The line has to
                // come inside the turn, right under its prompt.
                if ours
                    && reason == StopReason::EndTurn
                    && let Some(line) = super::blocked::warning(event)
                {
                    out.notice(NoticeKind::Warning, line);
                    reason = StopReason::Blocked;
                }
                self.finish(reason, out.event_time, out);
            }
            _ => {}
        }
        Ok(matched)
    }

    /// A synthetic close has no reliable finish time. A real result
    /// observed during journal replay is likewise undated.
    fn finish(&mut self, stop_reason: StopReason, at: Option<u64>, out: &mut Effects) {
        if let Some(turn) = self.open.take() {
            out.event(Event::TurnFinished {
                turn: turn.active.turn,
                stop_reason,
                finished_at_ms: at.filter(|_| !turn.active.uncertain),
            });
        }
    }
}

/// A hook can deny a call without an interactive request. Use the
/// result's own report, without assigning it to a particular row.
/// The SDK supplies no agent ID on a denial and children can reuse
/// root tool IDs. Keep the notice bounded even for a long list.
fn denial_notice(event: &Value) -> Option<(String, bool)> {
    let calls = event["permission_denials"].as_array()?;
    let omitted = event["denials_omitted"].as_u64().unwrap_or_default();
    if calls.is_empty() && omitted == 0 {
        return None;
    }
    let mut text = String::from("Claude reported that one or more tool calls were denied.");
    let mut unchecked = event["unchecked_omitted"] == true;
    let mut session = false;
    let mut missing = false;
    let mut nobody = false;
    for reason in calls
        .iter()
        .filter_map(|call| call.get("auto_mode_unchecked"))
    {
        unchecked = true;
        match reason.as_str() {
            Some("no_check_in_session") => session = true,
            Some("no_verdict") => missing = true,
            Some("nobody_to_ask") => nobody = true,
            _ => {}
        }
    }
    if unchecked && !(session || missing || nobody) {
        text.push_str(" At least one call was refused without a safety verdict.");
    }
    if session {
        text.push_str(" Claude's automatic safety check was unavailable for this session.");
    }
    if missing {
        text.push_str(" The safety check returned no verdict.");
    }
    if nobody {
        text.push_str(" Claude couldn't ask anyone for approval.");
    }
    if omitted > 0 {
        text.push_str(" Some details were omitted.");
    }
    Some((text, unchecked))
}

/// Name the failure where the SDK's result does. A turn and a manual
/// compaction fail for the same reasons, so these words fit both. None
/// leaves the caller to say only that its own operation didn't finish.
pub(super) fn failure_reason(event: &Value) -> Option<&'static str> {
    Some(match event["terminal_reason"].as_str() {
        Some("hook_stopped" | "stop_hook_prevented") => "A hook stopped Claude.",
        Some("budget_exhausted") => "Claude reached its spending limit.",
        Some("five_hour_line_reached") => "Claude reached a usage limit.",
        Some("blocking_limit" | "rapid_refill_breaker") => "Claude reached a limit and stopped.",
        Some("prompt_too_long") => "The conversation exceeded Claude's context window.",
        Some("api_error" | "model_error") => "Claude couldn't get a reply from the model.",
        // This has a stop reason of its own, whatever the subtype says.
        Some("max_turns") => return None,
        _ if event["subtype"] == "error_max_budget_usd" => "Claude reached its spending limit.",
        _ => return None,
    })
}

/// A successful SDK envelope can still describe a failed model call.
/// Never quote raw errors or claim an execution failure was the user's stop.
fn outcome(
    event: &Value,
    interrupted: bool,
    out: &mut Effects,
) -> Result<StopReason, &'static str> {
    let error = event["is_error"].as_bool().ok_or(INVALID)?;
    let subtype = event["subtype"].as_str().ok_or(INVALID)?;
    let terminal = event["terminal_reason"].as_str();
    let reply = subtype == "success"
        && matches!(
            terminal,
            Some("completed" | "background_requested" | "conversation_ended") | None
        );
    let mut unchecked_error = false;
    if let Some((text, unchecked)) = denial_notice(event) {
        // A denial can be the viewer's own choice. Only a missing
        // safety verdict warrants a warning on its own.
        unchecked_error = unchecked && error && reply;
        let kind = if unchecked_error {
            NoticeKind::Error
        } else if unchecked {
            NoticeKind::Warning
        } else {
            NoticeKind::Info
        };
        out.notice(kind, text);
    }
    // A reply can carry is_error solely because of a missing verdict.
    // Keep any independent evidence that the reply was cut short.
    if reply && (!error || unchecked_error) {
        return Ok(match event["stop_reason"].as_str() {
            Some("max_tokens") => StopReason::MaxTokens,
            Some("refusal") => StopReason::Refusal,
            _ if unchecked_error => StopReason::Error,
            _ => StopReason::EndTurn,
        });
    }
    if interrupted && matches!(terminal, Some("aborted_streaming" | "aborted_tools")) {
        return Ok(StopReason::Cancelled);
    }
    let reason = failure_reason(event);
    if reason.is_none() && (terminal == Some("max_turns") || subtype == "error_max_turns") {
        return Ok(StopReason::MaxTurnRequests);
    }
    let message = reason.unwrap_or(if error && terminal == Some("completed") {
        "Claude finished the turn with an error."
    } else {
        "Claude couldn't finish the turn."
    });
    out.notice(NoticeKind::Error, message.into());
    Ok(StopReason::Error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SESSION: &str = "407d5934-84d9-4802-b662-d78a1e80c30e";

    /// Take the UUID from the actual write. The private ID is used only
    /// to check the stop target and the read notification.
    fn started() -> (Turns, String) {
        let mut turns = Turns::default();
        let mut out = Effects::observed(10);
        let prompt = QueuedPrompt {
            prompt_id: Some("one".into()),
            synthetic: false,
            text: "hello".into(),
            attachments: vec![],
            recordings: vec![],
            intent: Default::default(),
            steer_turn: None,
        };
        turns.dispatch(1, SESSION, &[prompt], 10, &mut out).unwrap();
        assert_eq!(turns.prompt_turn("one"), Some(1));
        assert_eq!(out.outbound.len(), 1);
        let command: Value = serde_json::from_slice(&out.outbound[0].bytes).unwrap();
        (turns, command["id"].as_str().unwrap().into())
    }

    /// An autonomous result carries no submission ID. Give it the
    /// same result counter as every other message ending a turn.
    fn result(index: u64) -> Value {
        json!({"type":"result","result_index":index,"session_id":SESSION,"subtype":"success",
            "is_error":false,"queued_turn_count":0,"terminal_reason":"completed","stop_reason":"end_turn"})
    }

    /// A running host can hold a turn whose older supervisor was going to
    /// warn about it. The deadline must neither refuse the checkpoint nor
    /// bring the warning back, and this build no longer writes it.
    #[farhelm_testtrace::test]
    fn an_old_pickup_deadline_is_read_and_dropped() {
        let (turns, _) = started();
        let saved = serde_json::to_value(&turns).unwrap();
        let submission = "/open/submission/pickup_deadline";
        assert_eq!(saved.pointer(submission), None);
        for old in [json!(60_010), Value::Null] {
            let mut older = saved.clone();
            older["open"]["submission"]["pickup_deadline"] = old;
            let restored: Turns = serde_json::from_value(older).unwrap();
            assert_eq!(restored.handed_over("one"), Some(10));
            assert_eq!(serde_json::to_value(&restored).unwrap(), saved);
        }
    }

    /// What the v3 adapter forwards when a hook keeps the prompt `sdk`
    /// from Claude. There was no model request, so there is no reason the
    /// reply stopped either.
    fn blocked(index: u64, sdk: &str) -> Value {
        let mut event = result(index);
        event["user_message_uuid"] = json!(sdk);
        event["terminal_reason"] = Value::Null;
        event["stop_reason"] = Value::Null;
        event["hook_message"] = json!(
            "UserPromptSubmit operation blocked by hook:\nNot today.\n\nOriginal prompt: hello"
        );
        event
    }

    /// Without this the prompt goes nowhere and the turn just ends. The
    /// line belongs to the prompt, so it has to precede the turn's end. The
    /// result also proves that Claude handled the prompt, which settles it
    /// and lets the next one go. Interrupting first changes nothing.
    #[farhelm_testtrace::test]
    fn a_blocked_prompt_says_why_inside_its_turn() {
        for interrupted in [false, true] {
            let (mut turns, sdk) = started();
            let mut out = Effects::observed(20);
            if interrupted {
                turns.interrupt(3, &mut out).unwrap();
                turns.receipt(false, Some(&[]), &mut out).unwrap();
            }
            assert!(turns.observe(&blocked(0, &sdk), SESSION, &mut out).unwrap());
            assert!(
                matches!(
                    &out.events[..],
                    [
                        Event::Notice { kind: NoticeKind::Warning, text },
                        Event::TurnFinished {
                            turn: 1,
                            stop_reason: StopReason::Blocked,
                            finished_at_ms: Some(20),
                        },
                    ] if text == "Blocked by a Claude hook: Not today."
                ),
                "{:?}",
                out.events
            );
            assert_eq!(out.read_prompts, ["one"]);
            assert!(!turns.busy());
        }
    }

    /// A hook can only have blocked the open turn's own prompt. A turn that
    /// Claude started, another prompt's result and a result without the
    /// documented shape must all end, or not end, as they did before.
    #[farhelm_testtrace::test]
    fn only_the_open_prompts_own_block_ends_a_turn_as_blocked() {
        let (mut turns, _) = started();
        let mut out = Effects::observed(20);
        let other = blocked(0, "7b6a8c2e-6b0f-4b43-9d5c-3f1f6f3c8a10");
        assert!(!turns.observe(&other, SESSION, &mut out).unwrap());
        assert!(out.is_empty());
        assert!(turns.busy(), "the prompt still waits for its own result");

        let mut turns = Turns::default();
        let reply = json!({"type":"assistant","session_id":SESSION});
        turns.observe(&reply, SESSION, &mut out).unwrap();
        let mut own = blocked(0, "");
        own.as_object_mut().unwrap().remove("user_message_uuid");
        turns.observe(&own, SESSION, &mut out).unwrap();
        assert!(matches!(
            &out.events[..],
            [
                Event::TurnStarted { .. },
                Event::TurnFinished {
                    stop_reason: StopReason::EndTurn,
                    ..
                }
            ]
        ));

        // What an older adapter forwards, and a stop with a reason of its own.
        for (field, value, reason) in [
            ("hook_message", Value::Null, StopReason::EndTurn),
            ("stop_reason", json!("refusal"), StopReason::Refusal),
            ("local_command", json!("context"), StopReason::EndTurn),
        ] {
            let (mut turns, sdk) = started();
            let mut out = Effects::observed(20);
            let mut event = blocked(0, &sdk);
            event[field] = value;
            turns.observe(&event, SESSION, &mut out).unwrap();
            assert!(
                matches!(&out.events[..], [Event::TurnFinished { stop_reason, .. }] if *stop_reason == reason),
                "{field}: {:?}",
                out.events
            );
        }
    }

    /// Host refusal of a write doesn't restart Claude. A subsequent
    /// autonomous result must still follow the previous one.
    #[farhelm_testtrace::test]
    fn discard_preserves_result_sequence() {
        let (mut turns, _) = started();
        let mut out = Effects::observed(20);
        turns.inputs.count_result(&result(0)).unwrap();
        turns.observe(&result(0), SESSION, &mut out).unwrap();
        assert_eq!(turns.prompt_turn("one"), Some(1));
        turns.inputs.forget("one");
        turns.discarded(&mut out);
        assert!(turns.active().is_none());
        turns.inputs.count_result(&result(1)).unwrap();
        turns.observe(&result(1), SESSION, &mut out).unwrap();
    }

    /// Idle can arrive after the next dispatch. Even an unrelated result
    /// after a long silence mustn't release the next waiting prompt, and
    /// the silence itself leaves nothing in the conversation.
    #[farhelm_testtrace::test]
    fn late_receipt_after_silence() {
        let (mut turns, sdk) = started();
        let mut out = Effects::observed(70_000);
        for event in [
            result(0),
            json!({"type":"system","subtype":"session_state_changed","state":"idle","session_id":SESSION}),
            json!({"type":"assistant","parent_tool_use_id":"child","session_id":SESSION,"user_message_uuid":sdk}),
        ] {
            assert!(!turns.observe(&event, SESSION, &mut out).unwrap());
        }
        assert!(out.is_empty());
        assert_eq!(turns.handed_over("one"), Some(10));
        assert_eq!(turns.handed_over("another"), None);
        assert!(turns.busy());
        let mut reply = result(1);
        reply["user_message_uuid"] = json!(sdk);
        assert!(turns.observe(&reply, SESSION, &mut out).unwrap());
        assert_eq!(out.read_prompts, ["one"]);
        assert!(!turns.busy());
        assert!(matches!(
            out.events.last(),
            Some(Event::TurnFinished {
                turn: 1,
                stop_reason: StopReason::EndTurn,
                finished_at_ms: Some(70_000)
            })
        ));
    }

    /// Whichever arrives first, an interrupt and a result must both
    /// settle before the next dispatch. Adoption mustn't repeat Escape.
    #[farhelm_testtrace::test]
    fn interrupt_and_result_in_either_order() {
        for receipt_first in [true, false] {
            let (mut turns, sdk) = started();
            let mut out = Effects::default();
            turns.interrupt(1, &mut out).unwrap();
            let mut turns: Turns =
                serde_json::from_value(serde_json::to_value(turns).unwrap()).unwrap();
            assert!(turns.interrupt(1, &mut out).is_err());
            assert_eq!(out.outbound.len(), 1);
            assert_eq!(out.outbound[0].kind, OutboundKind::Cancel);
            if receipt_first {
                turns.receipt(false, Some(&[]), &mut out).unwrap();
                assert!(turns.busy());
                assert_eq!(turns.prompt_turn("one"), Some(1));
            }
            let mut reply = result(0);
            reply["user_message_uuid"] = json!(sdk);
            reply["terminal_reason"] = json!("aborted_tools");
            turns.observe(&reply, SESSION, &mut out).unwrap();
            assert_eq!(turns.prompt_turn("one"), None);
            assert!(matches!(
                &out.events[..],
                [Event::TurnFinished {
                    turn: 1,
                    stop_reason: StopReason::Cancelled,
                    finished_at_ms: None
                }]
            ));
            if !receipt_first {
                assert!(turns.busy());
                turns.receipt(false, Some(&[]), &mut out).unwrap();
            }
            assert!(!turns.busy());
        }
    }

    /// Escape can hit notification work before the prompt starts.
    /// Warn about that exact prompt, without treating the notification's
    /// abort as a failure or claiming a second interrupt went out.
    #[farhelm_testtrace::test]
    fn interrupt_misses_the_queued_prompt() {
        let (mut turns, sdk) = started();
        let mut out = Effects::default();
        turns.interrupt(1, &mut out).unwrap();
        turns
            .receipt(false, Some(std::slice::from_ref(&sdk)), &mut out)
            .unwrap();
        let mut abort = result(0);
        abort["terminal_reason"] = json!("aborted_streaming");
        turns.observe(&abort, SESSION, &mut out).unwrap();
        assert!(
            matches!(&out.events[..], [Event::Notice{kind: NoticeKind::Warning, text}] if text.contains("this prompt"))
        );
        assert_eq!(turns.prompt_turn("one"), Some(1));
        assert!(turns.interrupt(1, &mut out).unwrap_err().contains("Stop"));
        assert_eq!(out.outbound.len(), 1);
        let mut reply = result(1);
        reply["user_message_uuid"] = json!(sdk);
        turns.observe(&reply, SESSION, &mut out).unwrap();
        assert!(matches!(
            out.events.last(),
            Some(Event::TurnFinished {
                stop_reason: StopReason::EndTurn,
                ..
            })
        ));
    }

    /// Claude can start its own work before the receipt for an earlier
    /// turn. Refuse Escape until it can address that new turn.
    #[farhelm_testtrace::test]
    fn interrupt_during_an_older_receipt() {
        let (mut turns, sdk) = started();
        let mut out = Effects::observed(100);
        turns.interrupt(1, &mut out).unwrap();
        let mut reply = result(0);
        reply["user_message_uuid"] = json!(sdk);
        turns.observe(&reply, SESSION, &mut out).unwrap();
        turns
            .observe(
                &json!({"type":"assistant","session_id":SESSION}),
                SESSION,
                &mut out,
            )
            .unwrap();
        assert_eq!(turns.active().unwrap().turn, 2);
        assert!(
            turns
                .interrupt(1, &mut out)
                .unwrap_err()
                .contains("previous")
        );
        assert_eq!(out.outbound.len(), 1);
        // A mandatory containment interrupt on that second turn
        // cannot wait for the older receipt.
        let mut conflict: Turns =
            serde_json::from_value(serde_json::to_value(&turns).unwrap()).unwrap();
        let mut stop = Effects::default();
        conflict.fail(1, true, &mut stop);
        assert_eq!(stop.outbound.len(), 1);
        assert_eq!(stop.outbound[0].kind, OutboundKind::Cancel);
        turns.receipt(false, Some(&[]), &mut out).unwrap();
        turns.interrupt(1, &mut out).unwrap();
        assert_eq!(out.outbound.len(), 2);
    }

    /// A local loss can only close its provisional turn, with no
    /// duration and no input sent while the runtime settles the loss.
    #[farhelm_testtrace::test]
    fn unwritten_prompt_retires_its_clock() {
        let (mut turns, _) = started();
        let mut out = Effects::observed(100);
        turns.lost("other", &mut out);
        assert!(turns.busy());
        assert!(out.is_empty());
        turns.lost("one", &mut out);
        assert!(!turns.busy());
        assert!(out.outbound.is_empty());
        assert!(matches!(
            out.events.last(),
            Some(Event::TurnFinished {
                turn: 1,
                stop_reason: StopReason::Error,
                finished_at_ms: None
            })
        ));
    }

    /// Fatal startup results don't have normal counters. Keep the
    /// actionable diagnosis without forwarding configuration contents.
    #[farhelm_testtrace::test]
    fn startup_failure_precedes_sequence_checks() {
        let mut turns = Turns::default();
        let mut out = Effects::default();
        let event = json!({"type":"result","startup_failure_reason":"config_file_invalid","errors":["private"]});
        let message = turns.observe(&event, SESSION, &mut out).unwrap_err();
        assert!(message.contains("configuration"));
        assert!(!message.contains("private"));
        assert!(out.is_empty());
    }

    /// A missing safety verdict can be the only evidence behind a
    /// successful reply's error flag. Never identify a tool by an
    /// ambiguous ID or repeat a provider's unknown reason.
    #[farhelm_testtrace::test]
    fn unchecked_refusals_explain_result_errors() {
        for (reason, detail) in [
            ("no_check_in_session", "unavailable for this session"),
            ("no_verdict", "returned no verdict"),
            ("nobody_to_ask", "ask anyone"),
            ("private", "without a safety verdict"),
        ] {
            let mut event = result(0);
            event["is_error"] = json!(true);
            event["permission_denials"] =
                json!([{"tool_use_id":"private","auto_mode_unchecked":reason}]);
            let mut out = Effects::default();
            assert_eq!(outcome(&event, false, &mut out), Ok(StopReason::Error));
            assert!(
                matches!(&out.events[..], [Event::Notice { kind: NoticeKind::Error, text }]
                if text.contains(detail) && !text.contains("private"))
            );
        }
    }

    /// Denials can accompany either a normal end or an unrelated
    /// failure. Even a truncated list must preserve that distinction.
    #[farhelm_testtrace::test]
    fn denial_results_preserve_terminal_cause() {
        let mut event = result(0);
        event["permission_denials"] = json!([]);
        assert_eq!(denial_notice(&event), None);
        event["permission_denials"] = json!([{}]);
        let mut out = Effects::default();
        assert_eq!(outcome(&event, false, &mut out), Ok(StopReason::EndTurn));
        assert!(
            matches!(&out.events[..], [Event::Notice { kind: NoticeKind::Info, text }]
            if text.contains("denied") && !text.contains("safety"))
        );
        event["terminal_reason"] = json!("aborted_tools");
        let mut out = Effects::default();
        assert_eq!(outcome(&event, true, &mut out), Ok(StopReason::Cancelled));
        assert!(matches!(
            &out.events[..],
            [Event::Notice {
                kind: NoticeKind::Info,
                ..
            }]
        ));
        event["denials_omitted"] = json!(1);
        event["unchecked_omitted"] = json!(true);
        event["is_error"] = json!(true);
        for (terminal, stop, expected) in [
            ("background_requested", "end_turn", StopReason::Error),
            ("conversation_ended", "end_turn", StopReason::Error),
            ("completed", "max_tokens", StopReason::MaxTokens),
            ("completed", "refusal", StopReason::Refusal),
        ] {
            event["terminal_reason"] = json!(terminal);
            event["stop_reason"] = json!(stop);
            let mut out = Effects::default();
            assert_eq!(outcome(&event, false, &mut out), Ok(expected));
            assert!(
                matches!(&out.events[..], [Event::Notice { kind: NoticeKind::Error, text }]
                if text.contains("without a safety verdict"))
            );
        }
        event["terminal_reason"] = json!("api_error");
        let mut out = Effects::default();
        assert_eq!(outcome(&event, false, &mut out), Ok(StopReason::Error));
        assert!(matches!(&out.events[..], [
            Event::Notice { kind: NoticeKind::Warning, text },
            Event::Notice { kind: NoticeKind::Error, text: error }
        ] if text.contains("without a safety verdict") && text.contains("omitted") && error.contains("model")));
    }

    /// The success subtype alone can't distinguish a clean end from
    /// a hook or provider failure. Don't guess which limit was reached.
    #[farhelm_testtrace::test]
    fn distinguish_terminal_reasons() {
        for (reason, error, expected, detail) in [
            ("rapid_refill_breaker", true, StopReason::Error, "a limit"),
            ("blocking_limit", true, StopReason::Error, "a limit"),
            (
                "five_hour_line_reached",
                true,
                StopReason::Error,
                "usage limit",
            ),
            ("hook_stopped", false, StopReason::Error, "hook"),
            ("completed", true, StopReason::Error, "with an error"),
            ("background_requested", false, StopReason::EndTurn, ""),
            ("conversation_ended", false, StopReason::EndTurn, ""),
            ("max_turns", true, StopReason::MaxTurnRequests, ""),
        ] {
            let mut event = result(0);
            event["terminal_reason"] = json!(reason);
            event["is_error"] = json!(error);
            let mut out = Effects::default();
            assert_eq!(outcome(&event, false, &mut out), Ok(expected), "{reason}");
            if detail.is_empty() {
                assert!(out.is_empty());
            } else {
                assert!(
                    matches!(&out.events[..], [Event::Notice{kind:NoticeKind::Error,text}] if text.contains(detail))
                );
            }
        }
    }

    /// Start the autonomous clock on the first reply. A success
    /// envelope can carry an API failure. Preserve the error
    /// without copying diagnostics. Queued work still holds the next send.
    #[farhelm_testtrace::test]
    fn autonomous_turn_has_its_own_clock() {
        let mut turns = Turns::default();
        let mut out = Effects::observed(123);
        let event = json!({"type":"assistant","session_id":SESSION});
        turns.observe(&event, SESSION, &mut out).unwrap();
        assert_eq!(turns.active().unwrap().started_at_ms, 123);
        let mut reply = result(0);
        reply["terminal_reason"] = json!("api_error");
        reply["queued_turn_count"] = json!(1);
        reply["errors"] = json!(["private"]);
        turns.observe(&reply, SESSION, &mut out).unwrap();
        assert!(matches!(&out.events[..], [
            Event::TurnStarted{turn:1,..},
            Event::Notice{kind:NoticeKind::Error,text},
            Event::TurnFinished{turn:1,stop_reason:StopReason::Error,..}
        ] if !text.contains("private")));
        assert!(turns.active().is_none());
        assert!(turns.busy());
        turns.observe(&result(1), SESSION, &mut out).unwrap();
        assert!(!turns.busy());
        assert!(out.read_prompts.is_empty());
        assert_eq!(out.events.len(), 3);
    }
}
