//! One prompt RPC at a time. A prompt can wait for the *next* turn
//! while several later messages go to the current one. All wait in
//! arrival order in the ordinary queue so Escape sees the same order
//! the viewer does. Only dispatch gives the current turn precedence.
//! Everything that waits for a new turn then starts it together, in a
//! single `turn/start`, so Codex answers the messages as one (R-ACCKR).
//!
//! A local turn number binds controls before turn/start answers. Never
//! interrupt a turn on the strength of turn/started alone in that window.
//! A goal can start a turn too. The reply or an echo of the opaque
//! clientUserMessageId tells us which turn got the user's message.

use std::path::Path;

use farhelm_proto::direct_agent::{
    self as wire, ActiveTurn, DirectAgentOutput as Event, IfWaiting, NoticeKind, StopReason,
    StopTarget,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::super::{
    driver::CompactActivity,
    prompts::{MAX_JOINED, PromptIntent, PromptQueue, PromptState, QueuedPrompt, joined},
    transcript::fits_stream_id,
};
use super::{Call, CodexDriver, Effects, LaunchPlan, Restored, rpc, settings::Reroute};

// Keep every accepted ID until the turn ends. Dropping older ones
// would turn a valid stop into a no-op. Count held and in-flight
// steers too. Stream IDs are bounded to 256 bytes.
const MAX_TURN_PROMPTS: usize = 1024;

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
    /// Format 18. Steers of the open turn that Codex accepted but hasn't
    /// added to the conversation, in acceptance order. They stay out of
    /// the queue so that taking back and releasing never see them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    accepted: Vec<Accepted>,
    /// A group of prompts is still arriving
    /// (`DirectAgentDriver::gather_prompts`).
    #[serde(skip)]
    pub(super) gathering: bool,
}

/// Codex holds an accepted steer until its next model step. Only a root
/// `userMessage` carrying this client ID shows that it got there.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Accepted {
    prompt: QueuedPrompt,
    client_id: String,
}

/// The corresponding peer ID lives in CodexDriver::active_turn. While
/// a start is unanswered that ID is a candidate only. No steer or stop
/// can reach it until we know it's the turn that took the prompt.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    number: u64,
    started_at_ms: u64,
    /// Keep the original start as part of the turn identity, even
    /// after a gap makes the elapsed time unknowable.
    #[serde(default)]
    uncertain: bool,
    prompts: Vec<String>,
    stopping: bool,
    /// A refusal or timeout allows another explicit stop. Keep the
    /// original stop in force for new steers and permission requests.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    retry_interrupt: bool,
    unsteerable: bool,
    /// Completion can beat a steer reply, or the history that shows
    /// whether Codex read an accepted steer. Keep the row inside the turn
    /// even in that order, and retain the actual completion observation.
    finish: Option<(StopReason, Option<u64>)>,
    /// A turn observed during a pending start may belong to a goal.
    /// If the start is rejected, the goal keeps the time we saw it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    candidate_at: Option<u64>,
    /// Codex can continue a goal before settling a request on the
    /// completed turn. Publish the reply inside that turn first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    successor: Option<ObservedTurn>,
}

impl Turn {
    /// A fresh press can retry a failed stop. A pending or acknowledged
    /// interrupt already covers this turn, including an unanswered steer.
    fn can_stop(&self) -> bool {
        !self.stopping || self.retry_interrupt
    }
}

/// Keep just the next root turn across the reply race. It has no
/// viewer controls until its predecessor's last prompt is settled.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservedTurn {
    id: String,
    started_at_ms: u64,
    finish: Option<(StopReason, Option<u64>)>,
    /// Media sent to a held turn must use the model serving that
    /// turn, even if Codex switched it before we could show it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reroute: Option<Reroute>,
}

/// A written prompt has no row yet. Keep the text and files for an
/// asynchronous refusal, an uncertain exit, or the eventual echo.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Submission {
    prompt: QueuedPrompt,
    client_id: String,
    /// A stop by prompt ID may arrive before the steer reply. It
    /// applies only if the steer actually joined the turn.
    stop_on_accept: bool,
    /// Format 21. The prompts after `prompt` in the same `turn/start`.
    /// Codex takes or refuses them together. A steer always goes alone.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "joined"
    )]
    joined: Vec<QueuedPrompt>,
}

impl Submission {
    fn prompts(&self) -> impl Iterator<Item = &QueuedPrompt> + Clone {
        std::iter::once(&self.prompt).chain(&self.joined)
    }
}

impl QueuedPrompt {
    /// Every Codex submission has the ID given it at intake, including
    /// across adoption. Only the older ACP formats can omit it.
    fn id(&self) -> &str {
        self.prompt_id.as_deref().expect("validated Codex prompt")
    }

    /// Check the same row during adoption that a successful submission
    /// would post after adoption, including any recording metadata.
    fn echo(&self) -> Event {
        Event::UserPrompt {
            synthetic: false,
            text: self.text.clone(),
            attachments: self.attachments.clone(),
            recordings: self.stream_recordings(),
            prompt_id: self.prompt_id.clone(),
        }
    }

    /// The runtime knows whether the sending attachment still exists.
    /// Give it the ID for a private refusal and the full contents in
    /// case it needs to record the loss instead (R-ACCKR).
    fn rejected(&self, out: &mut Effects) {
        out.refused_prompts.push(self.listing(self.id()));
    }

    /// The supervisor has verified upload ownership. Only send local
    /// paths as media for a supporting model. Ordinary documents have
    /// no file input variant. Quote each path separately so a newline
    /// in a filename cannot turn into another instruction.
    fn parts(&self, image: bool, audio: bool) -> Result<(Vec<Value>, bool), String> {
        let mut parts = Vec::new();
        let mut paths = false;
        let text = |s: &str| json!({"type":"text","text":s,"text_elements":[]});
        if !self.text.is_empty() {
            parts.push(text(&self.text));
        }
        for path in &self.attachments {
            let extension = Path::new(path)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            match extension.to_ascii_lowercase().as_str() {
                "png" | "jpg" | "jpeg" | "webp" if image => {
                    parts.push(json!({"type":"localImage","path":path}));
                }
                "wav" if audio => parts.push(json!({"type":"localAudio","path":path})),
                "wav" => return Err("This model has no confirmed audio support. Choose a model that accepts audio or remove the recording.".into()),
                _ => {
                    paths = true;
                    parts.push(text(&format!("Attached file path: {}", json!(path))));
                }
            }
        }
        Ok((parts, paths))
    }
}

/// The input of one `turn/start` or `turn/steer`. Codex shows the model
/// consecutive text parts with nothing between them, so a message after
/// another starts its text with a blank line.
fn input_parts(
    prompts: &[QueuedPrompt],
    image: bool,
    audio: bool,
) -> Result<(Vec<Value>, bool), String> {
    let mut parts = Vec::new();
    let mut paths = false;
    for prompt in prompts {
        let (mut own, has_paths) = prompt.parts(image, audio)?;
        if !parts.is_empty()
            && let Some(text) = own.first().and_then(|part| part["text"].as_str())
        {
            own[0]["text"] = json!(format!("\n\n{text}"));
        }
        parts.append(&mut own);
        paths |= has_paths;
    }
    Ok((parts, paths))
}

impl Input {
    /// Whether the saved submission needs format 21.
    pub(super) fn has_joined(&self) -> bool {
        self.submission
            .as_ref()
            .is_some_and(|s| !s.joined.is_empty())
    }

    /// The first driver kept the peer's ID only. It had no local
    /// controls, prompt submissions or measured times to reconstruct.
    pub(super) fn restore_unnumbered(&mut self) -> Result<(), String> {
        if self.last_turn != 0 || self.submission.is_some() {
            return Err("Codex lost the local turn identity".into());
        }
        self.last_turn = 1;
        self.turn = Some(Turn {
            number: 1,
            started_at_ms: 0,
            uncertain: true,
            prompts: vec![],
            stopping: false,
            retry_interrupt: false,
            unsteerable: false,
            finish: None,
            candidate_at: None,
            successor: None,
        });
        Ok(())
    }

    /// Containment targets the actual live root even when the viewer
    /// is waiting for a reply on the turn that just ended.
    pub(super) fn containment_turn<'a>(&'a self, active: Option<&'a str>) -> Option<&'a str> {
        if let Some(turn) = &self.turn
            && turn.finish.is_some()
        {
            return turn
                .successor
                .as_ref()
                .filter(|next| next.finish.is_none())
                .map(|next| next.id.as_str());
        }
        active
    }

    /// A finished successor still matters when deciding whether a
    /// delayed start reply names work we haven't accounted for yet.
    pub(super) fn successor_id(&self) -> Option<&str> {
        Some(&self.turn.as_ref()?.successor.as_ref()?.id)
    }

    /// Identify the last local turn even after its clock has retired.
    pub(super) fn last_turn(&self) -> u64 {
        self.last_turn
    }

    /// Completion can precede the last steer reply. The user prompt
    /// still needs its row inside this turn, but the settings read can
    /// already see the final defaults and its shorter wait can begin.
    pub(super) fn switch_completed(&self) -> bool {
        self.turn.as_ref().is_none_or(|t| t.finish.is_some())
    }

    pub(super) fn active(&self) -> Option<ActiveTurn> {
        self.turn.as_ref().map(|turn| ActiveTurn {
            turn: turn.number,
            started_at_ms: turn.started_at_ms,
            uncertain: turn.uncertain,
        })
    }

    /// Only the opaque supervisor ID can prove a read from root history.
    pub(super) fn pending_client_id(&self) -> Option<&str> {
        self.submission.as_ref().map(|s| s.client_id.as_str())
    }

    /// A gap is observable even if the transcript subsequently sheds
    /// the gap notice and another viewer attaches to the open turn.
    pub(super) fn lose_continuity(&mut self, out: &mut Effects) {
        if let Some(turn) = &mut self.turn
            && !turn.uncertain
        {
            turn.uncertain = true;
            out.event(Event::TurnUncertain { turn: turn.number });
        }
    }

    /// A pending start can race an autonomous turn. Don't attach a
    /// decision to the user's turn until its identity is established.
    pub(super) fn accepts_requests(&self) -> bool {
        !self.starting()
            && self
                .turn
                .as_ref()
                .is_some_and(|t| !t.stopping && t.finish.is_none())
    }

    /// The request table identifies the RPC. The driver's single
    /// outstanding submission owns its contents until settlement.
    pub(super) fn starting(&self) -> bool {
        self.submission
            .as_ref()
            .is_some_and(|s| s.prompt.steer_turn.is_none())
    }

    fn changed(&self, retracted: Option<String>, out: &mut Effects) {
        out.event(Event::QueueUpdated {
            prompts: self.listing(),
            retracted,
        });
    }

    /// Accepted steers come first, since they reach the conversation
    /// before anything Farhelm still holds.
    pub(super) fn listing(&self) -> Vec<wire::QueuedPrompt> {
        let mut listed: Vec<_> = self
            .accepted
            .iter()
            .map(|a| wire::QueuedPrompt {
                // Say this here. By the time the runtime fills in the
                // rest, a later event of the step can have settled it.
                wait: Some(wire::PromptWait {
                    on: wire::WaitsOn::CurrentStep,
                    since_ms: None,
                }),
                ..a.prompt.listing(a.prompt.id())
            })
            .collect();
        listed.extend(self.queue.listing());
        listed
    }

    /// Codex gives a queued prompt a turn of its own, so an open turn is
    /// what it waits for. A held steer waits for an answer or for an
    /// earlier request instead, which neither of the two words covers.
    pub(super) fn prompt_wait(&self, id: &str) -> Option<wire::WaitsOn> {
        if self.accepted.iter().any(|a| a.prompt.id() == id) {
            return Some(wire::WaitsOn::CurrentStep);
        }
        let queued = self
            .queue
            .iter()
            .find(|p| p.prompt_id.as_deref() == Some(id))?;
        (self.turn.is_some() && queued.steer_turn.is_none()).then_some(wire::WaitsOn::TurnEnd)
    }

    /// Steers outside the queue that still count toward its limits. An
    /// unanswered one counts too, so a burst can't pass the limit while
    /// its replies are on their way.
    fn outside_queue(&self) -> impl Iterator<Item = &QueuedPrompt> {
        let sending = self
            .submission
            .as_ref()
            .map(|s| &s.prompt)
            .filter(|p| p.steer_turn.is_some());
        self.accepted.iter().map(|a| &a.prompt).chain(sending)
    }

    /// Codex added this steer to the conversation. Return false for any
    /// other message, including the same one reported again as completed.
    pub(super) fn steer_read(&mut self, client: &str, out: &mut Effects) -> bool {
        let Some(index) = self.accepted.iter().position(|a| a.client_id == client) else {
            return false;
        };
        let prompt = self.accepted.remove(index).prompt;
        self.joined(&prompt, out);
        true
    }

    /// Put a steer that Codex read in the conversation, at this place.
    fn joined(&self, prompt: &QueuedPrompt, out: &mut Effects) {
        self.changed(None, out);
        out.read_prompts.push(prompt.id().to_owned());
        out.event(prompt.echo());
    }

    /// The turn is over, and nothing shows that Codex read these. It
    /// drops them on an interrupt (observed in 0.180.0) without saying so.
    fn abandon_accepted(&mut self, out: &mut Effects) {
        if self.accepted.is_empty() {
            return;
        }
        for steer in std::mem::take(&mut self.accepted) {
            out.abandoned_prompts
                .push(steer.prompt.listing(steer.prompt.id()));
        }
        self.changed(None, out);
    }

    fn take_back(&mut self, id: String, out: &mut Effects) {
        if self.queue.retract(&id) {
            out.taken_back = Some(id.clone());
            out.queue_removed = true;
            self.changed(Some(id), out);
        }
    }

    /// Turn-bound messages have no fallback destination. In particular
    /// never feed these into a queued start released by the same step.
    fn refuse_steers(&mut self, number: u64, out: &mut Effects) {
        let mut changed = false;
        while let Some(prompt) = self.queue.dequeue_steer(number) {
            changed = true;
            prompt.rejected(out);
        }
        if changed {
            self.changed(None, out);
        }
    }
}

impl CodexDriver {
    /// A blocking form prevents model and effort changes. A pending
    /// permission alone leaves those settings available.
    pub(super) fn blocking_question(&self) -> bool {
        self.requests
            .questions()
            .iter()
            .any(|question| question.blocking)
    }

    /// Rebuild the attachment's prompt-to-turn links even if the
    /// corresponding transcript rows have already been trimmed.
    pub(super) fn input_turn(&self, id: &str) -> Option<u64> {
        self.input
            .turn
            .as_ref()
            .filter(|t| t.prompts.iter().any(|p| p == id))
            .map(|t| t.number)
    }

    /// Recheck upload ownership at handoff and recover a written
    /// prompt from the same saved data. Neither depends on a live row.
    pub(super) fn input_pending(&self, id: &str) -> Option<wire::QueuedPrompt> {
        self.input
            .submission
            .iter()
            .flat_map(Submission::prompts)
            .chain(self.input.accepted.iter().map(|a| &a.prompt))
            .find(|p| p.id() == id)
            .map(|p| p.listing(id))
    }

    /// A lost write can only be the one still waiting for its reply.
    pub(super) fn unanswered(&self, id: &str) -> bool {
        self.input
            .submission
            .as_ref()
            .is_some_and(|s| s.prompts().any(|p| p.id() == id))
    }

    /// Treat an unbound send as a new turn, even if a turn began in
    /// transit. Inferring a steering target from the latest host state
    /// could send it to work the viewer has never seen.
    pub(super) fn submit(
        &mut self,
        prompt: QueuedPrompt,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if self.failed.is_some() {
            return Err("The Codex session is no longer open.".into());
        }
        // A long turn can outlast the prompt record's settled prefix.
        // Those older IDs still name the turn for Stop.
        if self.input_turn(prompt.id()).is_some() {
            return Err("This message already belongs to the running turn.".into());
        }
        if let Some(number) = prompt.steer_turn {
            let turn = self.input.turn.as_ref().filter(|t| {
                t.number == number
                    && !t.stopping
                    && !t.unsteerable
                    && (t.finish.is_none() || self.input.starting())
            });
            let Some(turn) = turn.filter(|_| prompt.intent == PromptIntent::Default) else {
                return Err(
                    "That turn can no longer take messages. Send this as a new turn.".into(),
                );
            };
            let waiting = self
                .input
                .queue
                .iter()
                .filter(|p| p.steer_turn.is_some())
                .count();
            let sending = usize::from(
                self.input
                    .submission
                    .as_ref()
                    .is_some_and(|s| s.prompt.steer_turn.is_some()),
            );
            if turn.prompts.len() + waiting + sending >= MAX_TURN_PROMPTS {
                return Err("This turn has too many messages. Queue this for a new turn.".into());
            }
        }
        if self.can_send(prompt.steer_turn)
            && !self
                .input
                .queue
                .iter()
                .any(|p| p.steer_turn == prompt.steer_turn)
        {
            // A steer counts from here until Codex adds it to the
            // conversation, even though it never joins the queue.
            if prompt.steer_turn.is_some() {
                self.input
                    .queue
                    .room_for(&prompt, self.input.outside_queue())?;
            }
            return self.dispatch(vec![prompt], now_ms, out);
        }
        self.input
            .queue
            .room_for(&prompt, self.input.outside_queue())?;
        self.input.queue.enqueue(prompt)?;
        self.arm_switch_deadline(now_ms);
        self.input.changed(None, out);
        Ok(())
    }

    /// Apply the same eligibility check at intake and release. A
    /// pending start can have a peer ID before we know who started it.
    /// The viewer keeps the draft once it sees a blocking form, but a
    /// prompt already on its way to us must wait here for the answer.
    fn can_send(&self, steer: Option<u64>) -> bool {
        !self.input.gathering
            && self.root.is_some()
            && self.failed.is_none()
            && self.clearing.is_none()
            && self.recovery.is_none()
            && !self.requests.holds_input()
            && self.input.submission.is_none()
            && match &self.input.turn {
                Some(t) => {
                    steer == Some(t.number) && !t.stopping && !t.unsteerable && t.finish.is_none()
                }
                None => steer.is_none() && !self.settings.awaiting_confirmation(),
            }
    }

    /// Steer the open turn with the messages held for it, or start a turn
    /// with everything else that waited.
    pub(super) fn release(&mut self, now_ms: u64, out: &mut Effects) {
        self.input.retry_ms = None;
        let target = self.input.turn.as_ref().map(|t| t.number);
        while self.can_send(target) {
            let batch = match target {
                Some(t) => self.input.queue.dequeue_steer(t).into_iter().collect(),
                None => self.input.queue.dequeue_together(vec![], |_, _| true),
            };
            if batch.is_empty() {
                break;
            }
            self.input.changed(None, out);
            if let Err((why, batch)) = self.send_waiting(batch, target, now_ms, out) {
                out.notice(NoticeKind::Warning, why);
                for prompt in &batch {
                    prompt.rejected(out);
                }
            }
        }
    }

    /// The runtime accepted these prompts when they joined the queue. Give
    /// it the complete contents of any that can't go, to settle by ID. One
    /// such prompt must not hold back or take along the others, so check
    /// each before they share a message. An error means that the message
    /// itself can't go, and returns the prompts that were to be in it.
    fn send_waiting(
        &mut self,
        mut batch: Vec<QueuedPrompt>,
        target: Option<u64>,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), (String, Vec<QueuedPrompt>)> {
        let steer = target.is_some();
        let (image, audio) = (
            self.settings.supports_image(steer),
            self.settings.supports_audio(steer),
        );
        batch.retain(|prompt| {
            if prompt.steer_turn == target {
                let Err(why) = prompt.parts(image, audio) else {
                    return true;
                };
                out.notice(NoticeKind::Warning, why);
            }
            prompt.rejected(out);
            false
        });
        if batch.is_empty() {
            return Ok(());
        }
        self.dispatch(batch.clone(), now_ms, out)
            .map_err(|why| (why, batch))
    }

    /// The launch prompt has a separate record entry until opening. What
    /// the user sent meanwhile starts the first turn along with it.
    /// If an autonomous turn delays it, it enters the ordinary queue
    /// with the same size limits and retraction rules as other prompts.
    pub(super) fn opened_input(
        &mut self,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if let Some(text) = &plan.initial_prompt {
            let prompt = QueuedPrompt {
                synthetic: false,
                text: text.clone(),
                attachments: vec![],
                recordings: vec![],
                prompt_id: Some(
                    self.initial_id
                        .clone()
                        .unwrap_or_else(|| format!("initial-{:016x}", self.run_tag)),
                ),
                intent: PromptIntent::Default,
                steer_turn: None,
            };
            if self.input.active().is_some() {
                // A goal started before the resume reply. The launch
                // prompt predates every queued prompt and cannot steer
                // that turn. Preserve all accepted entries on overflow.
                let mut queue = PromptQueue::default();
                let queued = queue.enqueue(prompt.clone()).and_then(|()| {
                    self.input
                        .queue
                        .iter()
                        .try_for_each(|p| queue.enqueue(p.clone()))
                });
                match queued {
                    Ok(()) => {
                        self.input.queue = queue;
                        self.input.changed(None, out);
                    }
                    Err(reason) => {
                        out.notice(NoticeKind::Warning, reason);
                        prompt.rejected(out);
                    }
                }
            } else if self.can_send(None) {
                let waiting = !self.input.queue.is_empty();
                let batch = self.input.queue.dequeue_together(vec![prompt], |_, _| true);
                if waiting {
                    self.input.changed(None, out);
                }
                // Failing to send the launch prompt fails the start, which
                // settles that prompt. Nobody else still has the others.
                if let Err((why, batch)) = self.send_waiting(batch, None, now_ms, out) {
                    for prompt in &batch[1..] {
                        prompt.rejected(out);
                    }
                    return Err(why);
                }
            } else {
                self.dispatch(vec![prompt], now_ms, out)?;
            }
        }
        self.release(now_ms, out);
        Ok(())
    }

    /// Commit the settings and local turn only once the RPC fits. A
    /// refusal returned to a viewer must have no side effects. Only a new
    /// turn can carry several prompts. Steers keep a request each, since
    /// Codex reports for each separately whether the turn took it.
    fn dispatch(
        &mut self,
        prompts: Vec<QueuedPrompt>,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let steer = prompts[0].steer_turn.is_some();
        debug_assert!(!steer || prompts.len() == 1, "a steer goes alone");
        let (parts, paths) = input_parts(
            &prompts,
            self.settings.supports_image(steer),
            self.settings.supports_audio(steer),
        )?;
        let client_id = client_id(self.run_tag, self.next_id, &prompts);
        let mut params =
            json!({"threadId":self.root,"clientUserMessageId":client_id,"input":parts});
        if steer {
            let peer = self
                .active_turn
                .as_deref()
                .ok_or("Codex has not identified the running turn.")?;
            params["expectedTurnId"] = json!(peer);
            self.request(Call::Steer, params, now_ms, out)?;
        } else {
            let mut settings = self.settings.clone();
            settings.start(&mut params);
            let mut permissions = self.permissions.clone();
            permissions.start(&mut params);
            self.request(Call::TurnStart, params, now_ms, out)?;
            self.permissions = permissions;
            self.settings = settings;
        }
        let message = out.outbound.last_mut().expect("request produced an intent");
        message.carries(prompts.iter().map(QueuedPrompt::id));
        message.client_user_message_id = Some(client_id.clone());
        if paths {
            out.notice(
                NoticeKind::Info,
                "This message includes a file path. Codex may not be able to read the file inside its sandbox.".into(),
            );
        }
        if !steer {
            // The viewer needs a Stop target immediately. Its outbox
            // needs the text and files until the peer accepts, so the
            // user rows follow TurnStarted and can be absent on refusal.
            let ids = prompts.iter().map(|p| p.id().to_owned()).collect();
            self.begin_turn(ids, now_ms, None, out);
        }
        let mut prompts = prompts.into_iter();
        self.input.submission = Some(Submission {
            prompt: prompts.next().expect("a dispatch has a prompt"),
            joined: prompts.collect(),
            client_id,
            stop_on_accept: false,
        });
        Ok(())
    }

    /// Unsolicited turns get controls and a clock too, without any
    /// suggestion that Codex has taken a queued prompt. A manual
    /// compact uses the same local ID for request ownership only.
    fn begin_turn(
        &mut self,
        prompts: Vec<String>,
        started_at_ms: u64,
        reroute: Option<Reroute>,
        out: &mut Effects,
    ) {
        self.input.last_turn += 1;
        let number = self.input.last_turn;
        self.input.turn = Some(Turn {
            number,
            started_at_ms,
            uncertain: false,
            prompts,
            stopping: false,
            retry_interrupt: false,
            unsteerable: false,
            finish: None,
            candidate_at: None,
            successor: None,
        });
        // A compact still has a real Codex turn (and can ask for
        // permissions). Its viewer lifecycle lives in SessionMeta.
        if self.settings.compact.covers_turn() {
            return;
        }
        // Keep a refusal produced by this very line. It belongs to the
        // current update even though the line opened an unrelated turn.
        if !self.settings.compact.running() && !out.compact_withdrawable {
            self.settings.compact.clear_result();
        }
        out.event(Event::TurnStarted {
            turn: number,
            started_at_ms,
        });
        if started_at_ms == 0 {
            self.input.lose_continuity(out);
        }
        if reroute.is_some() {
            self.settings.replace_reroute(reroute, out);
        } else {
            out.event(Event::SessionMetaUpdated(self.settings.meta(true)));
        }
    }

    /// A rejected request proves non-delivery only when Codex refused
    /// the request itself. A server failure could follow a successful
    /// write. Leave it open for the runtime's uncertain-loss handling.
    ///
    /// Accepting a start means Codex read it. An accepted steer only
    /// waits for the model's next step, unless `read` says that its
    /// `userMessage` is what stands in for the reply here.
    pub(super) fn input_reply(
        &mut self,
        call: Call,
        result: Result<&Value, &Value>,
        read: bool,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let Some(submission) = &self.input.submission else {
            return Err("Codex answered a prompt that is no longer pending.".into());
        };
        let steer = submission.prompt.steer_turn.is_some();
        let accepted = match result {
            Ok(result) => {
                let id = if steer {
                    &result["turnId"]
                } else {
                    &result["turn"]["id"]
                };
                let id = turn_id(id)?;
                if self.active_turn.as_deref().is_some_and(|known| known != id) {
                    // Only acceptance identifies the user's turn. A goal
                    // could have started and finished in the meantime.
                    // Keep the local clock, held steers and deferred Stop.
                    let turn = self.input.turn.as_mut().expect("a submission has a turn");
                    if steer
                        || turn.finish.is_none()
                        || turn.successor.as_ref().is_some_and(|next| next.id != id)
                    {
                        return Err("Codex reported a different turn for this message. Check the conversation before sending it again.".into());
                    }
                    let next = turn.successor.take();
                    turn.finish = next.as_ref().and_then(|next| next.finish);
                    // The reading could be the intervening goal's, even
                    // if both turns used the same model.
                    self.settings.context = None;
                    self.settings
                        .replace_reroute(next.and_then(|next| next.reroute), out);
                }
                self.active_turn = Some(id.to_owned());
                true
            }
            Err(error) => {
                if !refused(error) {
                    return Err(rpc::failure(call.method(), error));
                }
                if unsteerable(error)
                    && let Some(turn) = self.input.turn.as_mut()
                {
                    turn.unsteerable = true;
                }
                false
            }
        };
        if !steer {
            self.permissions.reply(accepted, out);
        }
        let submission = self.input.submission.take().expect("checked submission");
        if accepted {
            self.confirmed = true;
            if self.settings.compact.confirm() {
                self.settings.publish(true, out);
            }
            if steer {
                let prompt = submission.prompt;
                let client_id = submission.client_id;
                let turn = self.input.turn.as_mut().expect("steer has a turn");
                turn.prompts.push(prompt.id().to_owned());
                let finished = turn.finish.is_some();
                let stop = submission.stop_on_accept && turn.can_stop() && !finished;
                if read {
                    self.input.joined(&prompt, out);
                } else {
                    self.input.accepted.push(Accepted { prompt, client_id });
                    // A finished turn usually waited only for this reply.
                    // It abandons the steer in the same step, so there is
                    // no wait to list unless lost output keeps it open.
                    if !finished || self.awaits_history() {
                        self.input.changed(None, out);
                    }
                }
                if stop {
                    self.interrupt(now_ms, out)?;
                }
            } else {
                for prompt in submission.prompts() {
                    out.read_prompts.push(prompt.id().to_owned());
                    out.event(prompt.echo());
                }
                self.input
                    .turn
                    .as_mut()
                    .expect("a start has a turn")
                    .candidate_at = None;
                if self
                    .input
                    .turn
                    .as_ref()
                    .is_some_and(|t| t.stopping && t.finish.is_none())
                {
                    self.interrupt(now_ms, out)?;
                }
                // A deferred Stop has first claim on the remaining RPC
                // slots. Confirmation never prevents a live steer.
                self.accept_switch(now_ms, out);
            }
        } else {
            for prompt in submission.prompts() {
                prompt.rejected(out);
            }
            if !steer {
                self.reject_start(out);
            }
        }
        if let Some(turn) = self.input.turn.as_ref()
            && turn.unsteerable
            && turn.finish.is_none()
        {
            self.input.refuse_steers(turn.number, out);
        }
        Ok(())
    }

    /// Handle a reply, or the live item that stands in for it, and end a
    /// turn that waited only for that. Recovery calls `input_reply` on its
    /// own instead. It still has the rest of the turn's history to show,
    /// which belongs above the turn's end.
    pub(super) fn settle_input(
        &mut self,
        call: Call,
        result: Result<&Value, &Value>,
        read: bool,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        self.input_reply(call, result, read, now_ms, out)?;
        self.settle_finished(out);
        self.release(now_ms, out);
        Ok(())
    }

    /// The root filter runs before this handler. A userMessage's
    /// clientId proves that Codex read a start or a steer, before or
    /// after the reply. A steer also has to be in its own turn. Codex
    /// reports the item twice (started, completed) and the second finds
    /// nothing left to settle.
    pub(super) fn user_message(
        &mut self,
        params: &Value,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let client = params["item"]["clientId"].as_str();
        let turn = params["turnId"].as_str();
        if turn.is_some()
            && turn == self.active_turn.as_deref()
            && let Some(client) = client
        {
            if self.input.steer_read(client, out) {
                // This can be the last steer a finished turn waited for.
                self.settle_finished(out);
                return Ok(());
            }
            if !self.input.starting() && self.input.pending_client_id() == Some(client) {
                // The reply is still to come. It finds no pending call
                // then, like the reply of a start settled this way.
                self.pending.retain(|p| p.call != Call::Steer);
                let reply = json!({"turnId":turn});
                return self.settle_input(Call::Steer, Ok(&reply), true, now_ms, out);
            }
        }
        // The echo identifies the message but says nothing about a
        // permission override. Keep that RPC pending for its own reply.
        if !self.permissions.dispatched()
            && self.input.starting()
            && self
                .input
                .submission
                .as_ref()
                .is_some_and(|s| client == Some(s.client_id.as_str()))
        {
            self.pending.retain(|p| p.call != Call::TurnStart);
            let reply = json!({"turn":{"id":params["turnId"]}});
            self.settle_input(Call::TurnStart, Ok(&reply), true, now_ms, out)?;
        }
        Ok(())
    }

    /// Keep the reroute with the observed turn. Applying a successor's
    /// model to its predecessor could enable the wrong media uploads.
    pub(super) fn reroute_turn(&mut self, params: &Value, out: &mut Effects) {
        let Some(id) = params["turnId"].as_str() else {
            return;
        };
        // A completed turn can still own a pending reply. Only a
        // reroute of the live peer restores evidence for the meter.
        if self.input.containment_turn(self.active_turn.as_deref()) == Some(id) {
            self.settings.context_interrupted = false;
        }
        if self.active_turn.as_deref() == Some(id) {
            self.settings.rerouted(params, out);
        } else if let Some(next) = self
            .input
            .turn
            .as_mut()
            .and_then(|turn| turn.successor.as_mut())
            && next.id == id
        {
            next.reroute = Some(Reroute::reported(params));
        }
    }

    /// A notification can precede or follow the corresponding reply.
    /// It never proves the pending prompt arrived on its own.
    pub(super) fn turn_started(&mut self, params: &Value, out: &mut Effects) -> Result<(), String> {
        let peer = turn_id(&params["turn"]["id"])?;
        self.permissions.intervened(out);
        // The running turn needs its own Stop and requests. Don't hide it
        // behind a finished one that only waits for the history.
        if self.active_turn.as_deref() != Some(peer) {
            self.end_finished(out);
        }
        if let Some(active) = &self.active_turn {
            if active == peer {
                return Ok(());
            }
            if let Some(open) = self
                .input
                .turn
                .as_mut()
                .filter(|turn| turn.finish.is_some())
            {
                if let Some(next) = &open.successor {
                    if next.id == peer {
                        return Ok(());
                    }
                } else {
                    // The finished predecessor no longer accepts usage.
                    // Track continuity from here, not when the delayed
                    // reply finally lets us publish this successor.
                    self.settings.context_interrupted = self.recovery.is_some();
                    open.successor = Some(ObservedTurn {
                        id: peer.to_owned(),
                        started_at_ms: out.event_time.unwrap_or_default(),
                        finish: None,
                        reroute: None,
                    });
                    // If the start is still outstanding, this could
                    // itself be the user's turn. Acceptance decides.
                    if !self.input.starting() {
                        self.lose_switch(out);
                    }
                    return Ok(());
                }
            }
            return Err("Codex reported overlapping turns. Check the conversation before sending another message.".into());
        }
        self.active_turn = Some(peer.to_owned());
        if self.input.starting() {
            self.input
                .turn
                .as_mut()
                .expect("a start has a turn")
                .candidate_at = out.event_time;
        } else {
            self.lose_switch(out);
            // This is a newly observed peer start. Re-publishing an
            // earlier candidate in publish_observed must not do this:
            // its reroute could still have fallen in the gap.
            self.settings.context_interrupted = self.recovery.is_some();
            self.begin_turn(vec![], out.event_time.unwrap_or_default(), None, out);
        }
        Ok(())
    }

    /// Only completion ends the peer's work. An interrupt reply, an
    /// error that Codex will retry or a final text item doesn't.
    pub(super) fn turn_completed(
        &mut self,
        params: &Value,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let turn = &params["turn"];
        let id = turn_id(&turn["id"])?;
        let successor = self
            .input
            .turn
            .as_mut()
            .and_then(|open| open.successor.as_mut())
            .filter(|next| next.id == id);
        if self.active_turn.as_deref() != Some(id) && successor.is_none() {
            return Ok(());
        }
        let reason = match turn["status"].as_str() {
            Some("completed") => StopReason::EndTurn,
            Some("interrupted") => StopReason::Cancelled,
            Some("failed") if self.settings.compact.covers_turn() => StopReason::Error,
            Some("failed") => {
                out.notice(
                    NoticeKind::Error,
                    "Codex could not finish the turn. Check the session and try again.".into(),
                );
                StopReason::Error
            }
            _ => return Err("Codex did not report how the turn ended.".into()),
        };
        self.last_completed_turn = Some(id.to_owned());
        if let Some(next) = successor {
            next.finish = Some((reason, out.event_time));
        } else if self.input.submission.is_some() || self.awaits_history() {
            let open = self.input.turn.as_mut().expect("a sent prompt has a turn");
            open.finish = Some((reason, out.event_time));
            let number = open.number;
            // While a start is outstanding this completion might
            // belong to a goal. Only a steer has a known peer turn.
            if !self.input.starting() {
                self.input.refuse_steers(number, out);
                self.switch_completed(now_ms, out);
            }
        } else {
            self.end_turn(reason, out.event_time, out);
            // Recovery can prove completion too, but after a gap
            // the item evidence is necessarily incomplete.
            if let Some(status) = self.settings.compact.outcome(turn) {
                out.compact_activity = Some(CompactActivity::Finished);
                self.finish_compact(status, out);
            }
            self.switch_completed(now_ms, out);
            self.release(now_ms, out);
        }
        Ok(())
    }

    /// A rejected start never reached the model. Any peer turn we saw
    /// must have started independently. Give it its own clock and
    /// controls, whether the host or Codex refused the request.
    fn reject_start(&mut self, out: &mut Effects) {
        self.settings.rejected(out);
        let candidate = self.active_turn.take();
        if let Some(turn) = self.retire_turn(StopReason::Error, None, out) {
            if let Some(id) = candidate {
                self.publish_observed(
                    ObservedTurn {
                        id,
                        started_at_ms: turn.candidate_at.unwrap_or_default(),
                        finish: turn.finish,
                        // The candidate's reroute is already active.
                        reroute: None,
                    },
                    out,
                );
            }
            if let Some(next) = turn.successor {
                self.publish_observed(next, out);
            }
        }
    }

    /// A short goal turn may already have ended by the time it becomes
    /// visible. Report both boundaries before releasing the queue.
    fn publish_observed(&mut self, turn: ObservedTurn, out: &mut Effects) {
        self.active_turn = Some(turn.id);
        self.begin_turn(vec![], turn.started_at_ms, turn.reroute, out);
        if let Some((reason, at)) = turn.finish {
            self.end_turn(reason, at, out);
        }
    }

    /// Lost output can hide the item that shows Codex read a steer. The
    /// turn's end is no evidence against it until the recovery scan has
    /// merged the history, which can still hold that item. Once another
    /// turn has started, that one matters more, and the steer is given up
    /// as uncertain.
    fn awaits_history(&self) -> bool {
        !self.input.accepted.is_empty()
            && self.input.successor_id().is_none()
            && self
                .recovery
                .as_ref()
                .is_some_and(|scan| scan.awaiting_history())
    }

    /// End a turn held past its completion, unless the recovery scan can
    /// still settle one of its steers.
    fn settle_finished(&mut self, out: &mut Effects) {
        if !self.awaits_history() {
            self.end_finished(out);
        }
    }

    /// End a turn held past its completion once no steer reply is due.
    /// What Codex accepted and nothing showed as read is abandoned here.
    /// A turn that hasn't completed stays open.
    pub(super) fn end_finished(&mut self, out: &mut Effects) {
        if self.input.submission.is_none()
            && let Some((reason, at)) = self.input.turn.as_ref().and_then(|t| t.finish)
        {
            self.end_turn(reason, at, out);
        }
    }

    /// Whether the open turn completed and only waits for its steers.
    pub(super) fn finish_held(&self) -> bool {
        self.input.turn.as_ref().is_some_and(|t| t.finish.is_some())
    }

    /// A pending goal continuation gets the next turn ahead of any
    /// queued start. The old settings belong to the finished turn.
    fn end_turn(&mut self, reason: StopReason, finished_at_ms: Option<u64>, out: &mut Effects) {
        if let Some(turn) = self.retire_turn(reason, finished_at_ms, out) {
            self.settings.ended(out);
            if let Some(next) = turn.successor {
                self.publish_observed(next, out);
            }
        }
    }

    /// Discard controls bound to the old number even for a local start
    /// that never acquired a corresponding turn on the server.
    fn retire_turn(
        &mut self,
        reason: StopReason,
        finished_at_ms: Option<u64>,
        out: &mut Effects,
    ) -> Option<Turn> {
        // A late refusal must never make the next turn’s stop retryable.
        self.pending.retain(|p| p.call != Call::Interrupt);
        self.active_turn = None;
        let turn = self.input.turn.take()?;
        self.input.abandon_accepted(out);
        self.input.refuse_steers(turn.number, out);
        if self.settings.compact.covers_turn() {
            return Some(turn);
        }
        out.event(Event::TurnFinished {
            turn: turn.number,
            stop_reason: reason,
            finished_at_ms: if turn.uncertain { None } else { finished_at_ms },
        });
        Some(turn)
    }

    /// A stale target does nothing. In particular taking back a prompt
    /// already taken for delivery never turns into an interrupt.
    pub(super) fn stop_input(
        &mut self,
        target: StopTarget,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let number = match target {
            StopTarget::Queued { prompt_id } => {
                self.input.take_back(prompt_id, out);
                return Ok(());
            }
            StopTarget::Prompt {
                prompt_id,
                if_waiting,
            } if self.input.queue.contains(&prompt_id) => match if_waiting {
                Some(IfWaiting::TakeBack) => {
                    self.input.take_back(prompt_id, out);
                    return Ok(());
                }
                Some(IfWaiting::Turn(number)) => number,
                None => return Ok(()),
            },
            StopTarget::Prompt {
                prompt_id,
                if_waiting,
            } => {
                if let Some(s) = &mut self.input.submission
                    && s.prompt.id() == prompt_id
                    && let Some(turn) = s.prompt.steer_turn
                {
                    // Ctrl+C named the very turn this steer can join.
                    // Either answer means stop it. A prompt-only stop
                    // still depends on proof that the steer arrived.
                    if if_waiting != Some(IfWaiting::Turn(turn)) {
                        s.stop_on_accept = self.input.turn.as_ref().is_some_and(|t| {
                            t.number == turn && t.can_stop() && t.finish.is_none()
                        });
                        return Ok(());
                    }
                    turn
                } else {
                    let Some(number) = self.input_turn(&prompt_id) else {
                        return Ok(());
                    };
                    number
                }
            }
            StopTarget::Turn { turn } => turn,
            StopTarget::Request { .. } => {
                // With the root idle, Escape can address one child
                // permission. A stale click must never stop a new turn.
                if self.input.turn.is_none() && self.failed.is_none() {
                    let before = self.roster.snapshot();
                    self.requests
                        .answer(&wire::DirectAgentInput::Stop { target }, out)?;
                    self.publish_roster(before, out);
                }
                return Ok(());
            }
            // The driver routes clear and compact by operation ID.
            StopTarget::Pending { .. } | StopTarget::Compact { .. } => return Ok(()),
        };
        if self.input.turn.as_ref().is_none_or(|t| {
            t.number != number || !t.can_stop() || (t.finish.is_some() && !self.input.starting())
        }) {
            return Ok(());
        }
        if self.input.starting() {
            // Stop alone settles neither the prompt nor its override.
            // Keep the RPC until we know which turn to interrupt.
            self.input.turn.as_mut().expect("matching turn").stopping = true;
        } else {
            self.interrupt(now_ms, out)?;
        }
        Ok(())
    }

    /// Acknowledging turn/interrupt does not end the turn. The actual
    /// completion may still report success if it won the race.
    fn interrupt(&mut self, now_ms: u64, out: &mut Effects) -> Result<(), String> {
        let peer = self
            .active_turn
            .as_deref()
            .ok_or("Codex has not identified the turn to stop.")?;
        self.request(
            Call::Interrupt,
            json!({"threadId":self.root,"turnId":peer}),
            now_ms,
            out,
        )?;
        let turn = self.input.turn.as_mut().expect("matching turn");
        turn.stopping = true;
        turn.retry_interrupt = false;
        // This interrupt also spends any earlier stop by steer ID.
        // Its eventual acceptance must not retry a failed interrupt.
        if let Some(submission) = &mut self.input.submission {
            submission.stop_on_accept = false;
        }
        // This turn's callbacks need their own negative answers. A
        // child can keep running and waiting after the root stops.
        if let (Some(root), Some(peer)) = (&self.root, &self.active_turn) {
            self.requests.cancel_turn(root, peer, out);
        }
        Ok(())
    }

    /// A timeout is ambiguous. Only a new press can send another
    /// interrupt, and only while the same turn is still running.
    pub(super) fn interrupt_failed(&mut self, out: &mut Effects, notice: &str) {
        if let Some(turn) = &mut self.input.turn
            && turn.stopping
            && turn.finish.is_none()
        {
            turn.retry_interrupt = true;
            out.notice(NoticeKind::Warning, notice.into());
        }
    }

    /// A host refusing bytes is conclusive, unlike a missing RPC
    /// response. Local rejection can leave stdin usable. Schedule
    /// another admitted step in that case, never send on this one.
    pub(super) fn input_lost(&mut self, now: Option<u64>, out: &mut Effects) {
        let Some(submission) = self.input.submission.take() else {
            return;
        };
        self.pending
            .retain(|p| !matches!(p.call, Call::TurnStart | Call::Steer));
        if submission.prompt.steer_turn.is_none() {
            self.permissions.reply(false, out);
            self.reject_start(out);
        } else {
            self.settle_finished(out);
        }
        self.input.retry_ms = now;
    }

    /// An unanswered submission is still needed by the runtime when
    /// it settles the loss after on_end. Keep it out of the waiting
    /// queue so it cannot be mistaken for a retractable message.
    pub(super) fn end_input(&mut self, out: &mut Effects) {
        self.input.abandon_accepted(out);
        if !self.input.queue.is_empty() {
            let dropped = self
                .input
                .queue
                .drop_first(wire::DIRECT_AGENT_MAX_QUEUED_PROMPTS);
            out.dropped_prompts
                .extend(dropped.into_iter().map(|q| (q, "the session ended".into())));
            self.input.changed(None, out);
        }
        self.input.retry_ms = None;
        let starting = self.input.starting();
        // Compact can still be pending beside a turn that began before
        // its delivery. The viewer saw that turn start, so close it.
        if let Some(turn) = self.input.turn.take()
            && !self.settings.compact.covers_turn()
        {
            // The turn can have ended before, and only waited for a steer
            // or the history. While its start is unanswered, that end can
            // be a goal's.
            let (stop_reason, finished_at_ms) = turn
                .finish
                .filter(|_| !starting)
                .unwrap_or((StopReason::Cancelled, None));
            out.event(Event::TurnFinished {
                turn: turn.number,
                stop_reason,
                finished_at_ms: if turn.uncertain { None } else { finished_at_ms },
            });
        }
    }

    /// An adopted driver must preserve both sides of an in-flight
    /// submission. No inference from repeated text, release order or an
    /// intent's absence (the host may have acknowledged it already).
    pub(super) fn restore_input(
        &mut self,
        restored: &Restored,
        initial: Option<&str>,
    ) -> Result<(), String> {
        let awaits_history = self.awaits_history();
        let input = &mut self.input;
        let waiting =
            restored.record.entries.iter().filter(|p| {
                p.state == PromptState::Waiting && Some(p.prompt_id.as_str()) != initial
            });
        input
            .queue
            .bind(waiting.map(|p| p.prompt_id.clone()), false)?;
        let invalid = || "Inconsistent Codex prompt checkpoint".to_string();
        if input.last_turn >= i64::MAX as u64
            || input.turn.as_ref().is_some_and(|t| {
                t.number == 0
                    || t.number != input.last_turn
                    || t.prompts.len() > MAX_TURN_PROMPTS
                    || t.prompts.iter().any(|id| !fits_stream_id(id))
                    || t.candidate_at.is_some() && (!input.starting() || self.active_turn.is_none())
                    || t.finish.is_some()
                        && (input.submission.is_none() && !awaits_history
                            || self.active_turn.is_none())
                    || t.successor.as_ref().is_some_and(|next| {
                        t.finish.is_none()
                            || !fits_stream_id(&next.id)
                            || next.reroute.as_ref().is_some_and(|model| !model.valid())
                            || self.active_turn.as_ref() == Some(&next.id)
                    })
            })
        {
            return Err(invalid());
        }
        if input.queue.iter().any(|p| {
            p.prompt_id.is_none()
                || p.steer_turn.is_some_and(|n| {
                    p.intent != PromptIntent::Default
                        || input.turn.as_ref().is_none_or(|t| t.number != n)
                })
        }) {
            return Err(invalid());
        }
        // An accepted steer belongs to the open turn and to one unread
        // prompt in the record. Its RPC is over, so only the run's tag
        // can be checked in its client ID.
        let tag = format!("fh-{:016x}-", self.run_tag);
        let mut steers = std::collections::HashSet::new();
        if input.accepted.len() > wire::DIRECT_AGENT_MAX_QUEUED_PROMPTS + 1
            || input.accepted.iter().any(|a| {
                let prompt = &a.prompt;
                prompt.prompt_id.as_deref().is_none_or(|id| {
                    !fits_stream_id(id)
                        || !steers.insert(a.client_id.as_str())
                        || restored
                            .record
                            .get(id)
                            .is_none_or(|r| r.state != PromptState::Sent || r.read)
                        || input.turn.as_ref().is_none_or(|t| {
                            prompt.steer_turn != Some(t.number)
                                || !t.prompts.iter().any(|p| p == id)
                        })
                }) || !fits_stream_id(&a.client_id)
                    || !a.client_id.starts_with(&tag)
                    || prompt.intent != PromptIntent::Default
                    || prompt.synthetic
                    || prompt.echo().validate().is_err()
            })
        {
            return Err(invalid());
        }
        let mut calls = self
            .pending
            .iter()
            .filter(|p| matches!(p.call, Call::TurnStart | Call::Steer));
        let pending = calls.next();
        if calls.next().is_some() {
            return Err(invalid());
        }
        let Some(submission) = &input.submission else {
            if pending.is_some() || input.turn.is_some() != self.active_turn.is_some() {
                return Err(invalid());
            }
            return Ok(());
        };
        if submission.prompts().any(|p| p.prompt_id.is_none()) {
            return Err(invalid());
        }
        if pending.is_none()
            && input.turn.is_none()
            && submission
                .prompts()
                .all(|p| restored.record.get(p.id()).is_none_or(|r| !r.open()))
        {
            // A closed run may still hold a copy after final settlement,
            // even if enough newer records settled to evict this one.
            input.submission = None;
            return Ok(());
        }
        let pending = pending.ok_or_else(invalid)?;
        let turn = input.turn.as_ref().ok_or_else(invalid)?;
        let steer = submission.prompt.steer_turn;
        if steer.is_some() != (pending.call == Call::Steer)
            || submission.joined.len() > MAX_JOINED
            || steer.is_some() && !submission.joined.is_empty()
            || steer.is_some_and(|n| {
                n != turn.number
                    || self.active_turn.is_none()
                    || submission.prompt.intent != PromptIntent::Default
            })
            || submission.client_id != client_id(self.run_tag, pending.id, submission.prompts())
        {
            return Err(invalid());
        }
        // Each prompt is its own entry in the record, whatever it shared
        // a message with.
        let mut ids = std::collections::HashSet::new();
        for prompt in submission.prompts() {
            let id = prompt.id();
            let record = restored.record.get(id).ok_or_else(invalid)?;
            if !record.open()
                || record.state != PromptState::Sent
                || !ids.insert(id)
                || !fits_stream_id(id)
                || prompt.steer_turn != steer
                || prompt.echo().validate().is_err()
                || steer.is_none() && !turn.prompts.iter().any(|p| p == id)
                || restored.intents.iter().any(|i| {
                    i.prompt_id.iter().chain(&i.joined).any(|p| p == id)
                        && i.client_user_message_id.as_deref()
                            != Some(submission.client_id.as_str())
                })
            {
                return Err(invalid());
            }
        }
        Ok(())
    }
}

/// The host's random tag survives adoption. Every mutation on the
/// stream has a different RPC number. Even a viewer supplying the
/// resulting string as its ID must get a distinct client ID.
fn client_id<'a>(
    tag: u64,
    rpc: u64,
    prompts: impl IntoIterator<Item = &'a QueuedPrompt> + Clone,
) -> String {
    let mut id = format!("fh-{tag:016x}-{rpc:016x}");
    while prompts.clone().into_iter().any(|p| p.id() == id) {
        id.push('_');
    }
    id
}

/// Only a conclusive refusal can return a prompt or retire the last
/// interrupt owed after failure. An internal error leaves delivery open.
pub(super) fn refused(error: &Value) -> bool {
    matches!(error["code"].as_i64(), Some(-32602..=-32600)) || unsteerable(error)
}

/// The structured refusal also applies to later steers on this turn.
fn unsteerable(error: &Value) -> bool {
    error
        .pointer("/data/codexErrorInfo/activeTurnNotSteerable")
        .is_some()
}

fn turn_id(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .filter(|s| fits_stream_id(s))
        .ok_or_else(|| "Codex did not identify the turn.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exercise the checkpoint shape with both intent fields. An
    /// estimate ignoring either one lets a full queue overflow on disk.
    #[test]
    fn held_input_cost_includes_its_destination() {
        for (intent, steer_turn) in [
            (PromptIntent::Queue, None),
            (PromptIntent::Default, Some(u64::MAX)),
        ] {
            let prompt = QueuedPrompt {
                intent,
                steer_turn,
                prompt_id: Some("id".into()),
                synthetic: false,
                text: "quoted \"text\"".into(),
                attachments: vec!["/file".into()],
                recordings: vec![],
            };
            assert_eq!(prompt.bytes(), serde_json::to_vec(&prompt).unwrap().len());
        }
    }

    /// Missing audio support must keep the entire draft. When support
    /// is known, preserve part order and keep provenance out of Codex.
    #[test]
    fn unsupported_recording_never_sends_the_preamble_alone() {
        let prompt = QueuedPrompt {
            intent: PromptIntent::Default,
            steer_turn: None,
            prompt_id: Some("private".into()),
            synthetic: false,
            text: "transcribe".into(),
            attachments: vec![
                "/image.PNG".into(),
                "/voice.wav".into(),
                "/report.txt".into(),
            ],
            recordings: vec![
                wire::PromptRecording {
                    attachment: 1,
                    duration_ms: 500,
                    instruction: Some(0..10),
                }
                .into(),
            ],
        };
        assert!(prompt.parts(true, false).is_err());
        let (parts, paths) = prompt.parts(true, true).unwrap();
        assert!(paths);
        assert_eq!(
            json!(parts),
            json!([
                {"type":"text","text":"transcribe","text_elements":[]},
                {"type":"localImage","path":"/image.PNG"},
                {"type":"localAudio","path":"/voice.wav"},
                {"type":"text","text":"Attached file path: \"/report.txt\"","text_elements":[]}
            ])
        );
    }
}
