//! A write to the adapter and evidence that Claude consumed the prompt
//! can be separated by a supervisor restart. Keep the join keys until
//! pickup, independently of the open turn and of transcript trimming.

use super::super::driver::{Effects, OutboundKind};
use super::super::prompts::{
    MAX_JOINED, MAX_OPEN, MAX_UNREAD, PromptIntent, PromptQueue, PromptRecord, PromptState,
    QueuedPrompt, joined,
};
use super::super::transcript::fits_stream_id;
use super::wire::Command;
use farhelm_proto::direct_agent::DirectAgentOutput;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use uuid::Uuid;

const INVALID: &str =
    "Claude sent inconsistent prompt identifiers. Work may continue. Use Stop to end the session.";
const LOST: &str = "Claude's results arrived out of sequence. Some output may be missing. Work may continue. Use Stop to end the session.";

/// The most prompts one turn takes. Each keeps its ID until the turn ends, so
/// that a stop naming it still finds the turn. Later ones wait for the next.
pub(super) const MAX_TURN_PROMPTS: usize = 1024;

/// The most messages a reply can say it answers: a full turn's, and those
/// still unread from before it.
const MAX_NAMED: usize = MAX_TURN_PROMPTS + MAX_OPEN;

/// An unacknowledged dispatch. Retain no provider output, and a second copy
/// of the prompts only while they have no row in the transcript. Only the
/// SDK ID crosses the adapter boundary.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Dispatch {
    prompt: String,
    sdk: String,
    /// Format 21. The prompts after `prompt` in the same SDK message, which
    /// Claude can only read together.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "joined"
    )]
    joined: Vec<String>,
    /// Format 22. Set while this waits to join the open turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    handed: Option<Handed>,
}

/// Prompts sent while Claude worked that it hasn't shown to have read. Their
/// rows belong where Claude reads them, so until then viewers see them
/// waiting, and this holds the only copy. Claude Code keeps what it has even
/// across an interrupt. They can't be taken back.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Handed {
    prompts: Vec<QueuedPrompt>,
    /// The host wrote the message. If these prompts open the next turn, it
    /// takes this over (see `Submission::written`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    written: bool,
}

/// What opens the next turn when Claude finished without reading it.
pub(super) struct Successor {
    pub(super) prompts: Vec<QueuedPrompt>,
    pub(super) sdk: String,
    pub(super) written: bool,
}

impl Dispatch {
    fn prompts(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.prompt).chain(&self.joined)
    }
}

/// The result counter belongs to the process. A conversation reset
/// retires outstanding links but must leave the counter alone.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Inputs {
    unread: Vec<Dispatch>,
    next_result: u64,
    /// A prompt that viewers still see waiting is gone without a read. Its
    /// loss can settle in a call that can't emit events.
    #[serde(skip)]
    relist: bool,
}

impl Inputs {
    /// Results are numbered for the lifetime of the Query. Late results
    /// still advance that counter but can no longer acknowledge old text.
    pub(super) fn reset(&mut self) {
        self.unread.clear();
    }

    /// The two IDs are a pair. Checking membership separately could
    /// let a reply to another submission release the queue.
    pub(super) fn matches(&self, prompt: &str, sdk: &str) -> bool {
        self.unread
            .iter()
            .any(|d| d.sdk == sdk && d.prompts().any(|p| p == prompt))
    }

    /// Every prompt without evidence of a read, across all messages.
    fn prompts(&self) -> impl Iterator<Item = &String> {
        self.unread.iter().flat_map(Dispatch::prompts)
    }

    /// Whether a saved message carries several prompts, which only format
    /// 21 and later can hold.
    pub(super) fn has_joined(&self) -> bool {
        self.unread.iter().any(|link| !link.joined.is_empty())
    }

    /// The prompts that Claude has but hasn't shown to have read while it
    /// works on the open turn, oldest first.
    pub(super) fn handed(&self) -> impl Iterator<Item = &QueuedPrompt> {
        self.unread
            .iter()
            .filter_map(|link| link.handed.as_ref())
            .flat_map(|handed| &handed.prompts)
    }

    /// The prompt as sent, if Claude holds it without having read it.
    pub(super) fn handed_prompt(&self, id: &str) -> Option<&QueuedPrompt> {
        self.handed().find(|p| p.prompt_id.as_deref() == Some(id))
    }

    /// Whether the SDK message with this ID carries such prompts.
    pub(super) fn holds(&self, sdk: &str) -> bool {
        self.unread
            .iter()
            .any(|link| link.sdk == sdk && link.handed.is_some())
    }

    /// The host wrote the message with this prompt.
    pub(super) fn written(&mut self, id: &str) {
        for link in &mut self.unread {
            if link.prompts().any(|p| p == id)
                && let Some(handed) = &mut link.handed
            {
                handed.written = true;
            }
        }
    }

    /// The turn ended and Claude reads the first message it holds next. From
    /// here on that is an ordinary submission.
    pub(super) fn succeed(&mut self) -> Option<Successor> {
        let link = self.unread.iter_mut().find(|link| link.handed.is_some())?;
        let handed = link.handed.take().expect("just seen");
        Some(Successor {
            prompts: handed.prompts,
            sdk: link.sdk.clone(),
            written: handed.written,
        })
    }

    /// Give up on everything Claude holds. Whether it will read any of it is
    /// unknown.
    pub(super) fn abandon(&mut self) -> Vec<QueuedPrompt> {
        let mut abandoned = Vec::new();
        self.unread.retain_mut(|link| match link.handed.take() {
            Some(handed) => {
                abandoned.extend(handed.prompts);
                false
            }
            None => true,
        });
        abandoned
    }

    /// Whether the list of waiting prompts changed outside a step.
    pub(super) fn take_relist(&mut self) -> bool {
        std::mem::take(&mut self.relist)
    }

    /// Check the saved association in both directions before replay.
    /// The runtime's record also covers waiting prompts, which have no
    /// SDK identity yet. Only sent, unread entries participate here.
    pub(super) fn validate(&self, record: &PromptRecord) -> Result<(), &'static str> {
        // The last message below the admission limit may have carried a
        // whole queue, so the limit here is the record's own.
        let count = self.prompts().count();
        if count > MAX_OPEN || count != record.unread() {
            return Err(INVALID);
        }
        let mut seen = HashSet::new();
        if self.unread.iter().any(|link| {
            !super::setup::valid_uuid(&link.sdk)
                || !seen.insert(&link.sdk)
                || link.joined.len() > MAX_JOINED
        }) {
            return Err(INVALID);
        }
        let mut seen = HashSet::new();
        for prompt in self.prompts() {
            if !seen.insert(prompt)
                || !record
                    .get(prompt)
                    .is_some_and(|entry| !entry.read && entry.state == PromptState::Sent)
            {
                return Err(INVALID);
            }
        }
        if PromptQueue::check(self.handed()).is_err()
            || self.unread.iter().any(|link| {
                link.handed.as_ref().is_some_and(|handed| {
                    !link
                        .prompts()
                        .map(Some)
                        .eq(handed.prompts.iter().map(|p| p.prompt_id.as_ref()))
                })
            })
            || self.handed().any(|p| {
                p.synthetic
                    || p.intent != PromptIntent::Default
                    || p.steer_turn.is_some()
                    || !p.recordings.is_empty()
            })
        {
            return Err(INVALID);
        }
        Ok(())
    }

    /// Called only for a new turn. A refused dispatch must leave no
    /// echo, turn or write for the runtime to reconcile.
    pub(super) fn send(
        &mut self,
        version: u8,
        session: &str,
        prompts: &[QueuedPrompt],
        turn: u64,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<String, &'static str> {
        let sdk = self.write(version, session, prompts, out)?;
        for prompt in prompts {
            out.event(row(prompt));
        }
        out.event(DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms: now_ms,
        });
        Ok(sdk)
    }

    /// Send prompts into the open turn. They get their rows when Claude
    /// shows that it read them ([`Self::take_read`]).
    pub(super) fn hand_over(
        &mut self,
        version: u8,
        session: &str,
        prompts: Vec<QueuedPrompt>,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        self.write(version, session, &prompts, out)?;
        self.unread.last_mut().expect("just sent").handed = Some(Handed {
            prompts,
            written: false,
        });
        Ok(())
    }

    /// All of `prompts` become one SDK message. Given several messages
    /// while it is idle, Claude opens a turn with the first alone and
    /// keeps the rest for the next turn (observed in Claude Code 2.1.354).
    /// The caller passes prompts from a single kind of sender, since the
    /// message as a whole says whether a person wrote it.
    fn write(
        &mut self,
        version: u8,
        session: &str,
        prompts: &[QueuedPrompt],
        out: &mut Effects,
    ) -> Result<String, &'static str> {
        let synthetic = prompts.first().ok_or(INVALID)?.synthetic;
        let mut ids = Vec::with_capacity(prompts.len());
        for prompt in prompts {
            let id = prompt.prompt_id.as_deref().ok_or(INVALID)?;
            if !fits_stream_id(id)
                || ids.contains(&id)
                || self.prompts().any(|sent| sent == id)
                || prompt.synthetic != synthetic
            {
                return Err(INVALID);
            }
            if !prompt.recordings.is_empty() || prompt.steer_turn.is_some() {
                return Err(
                    "Claude (Farhelm) doesn't support voice recordings or sending prompts mid-turn.",
                );
            }
            ids.push(id);
        }
        if self.prompts().count() >= MAX_UNREAD {
            return Err("Claude hasn't confirmed reading earlier prompts.");
        }

        let text = prompts.iter().map(compose).collect::<Vec<_>>().join("\n\n");
        let sdk = Uuid::new_v4().to_string();
        Command::Send {
            session,
            id: &sdk,
            text: &text,
            synthetic,
        }
        .send(version, out, OutboundKind::Prompt)
        .map_err(|_| "The prompt is too large for Claude.")?;
        let message = out.outbound.last_mut().expect("just sent");
        message.carries(ids.iter().copied());
        message.client_user_message_id = Some(sdk.clone());
        self.unread.push(Dispatch {
            prompt: ids[0].to_owned(),
            sdk: sdk.clone(),
            joined: ids[1..].iter().map(|id| (*id).to_owned()).collect(),
            handed: None,
        });
        Ok(sdk)
    }

    /// An unwritten prompt loses its association even if another prompt
    /// with the same text is about to leave the queue. The runtime
    /// separately reports a lost write so Turns can retire its clock.
    /// A write is lost whole, so this drops everything sent with it.
    pub(super) fn forget(&mut self, id: &str) {
        let relist = &mut self.relist;
        self.unread.retain(|link| {
            let keep = link.prompts().all(|p| p != id);
            *relist |= !keep && link.handed.is_some();
            keep
        });
    }

    /// Check before attributing the result. Even a child or retired
    /// root shares the Query's sequence. Fatal startup failures can
    /// arrive before Claude starts numbering results.
    pub(super) fn count_result(&mut self, event: &Value) -> Result<(), &'static str> {
        if !event["startup_failure_reason"].is_null() && event.get("result_index").is_none() {
            return Ok(());
        }
        if event["result_index"].as_u64() != Some(self.next_result) {
            return Err(LOST);
        }
        self.next_result = self.next_result.checked_add(1).ok_or(LOST)?;
        Ok(())
    }

    /// The prompts in the open turn that this root event shows Claude read.
    /// Claude repeats such a message right when it reads it, and its next
    /// reply and the turn's result name it as well. It repeats the message
    /// that opened the turn too, but that says less than a reply does, so
    /// [`Self::observe`] settles that one. A hook that blocks the message
    /// has also dealt with it.
    pub(super) fn take_read(&mut self, event: &Value) -> Result<Vec<QueuedPrompt>, &'static str> {
        let ids = match event["type"].as_str() {
            Some("user") if event["isReplay"] == true => {
                event["uuid"].as_str().into_iter().collect()
            }
            Some("system") if super::blocked::steered_warning(event).is_some() => {
                event["user_message_uuid"].as_str().into_iter().collect()
            }
            _ => named(event)?,
        };
        let mut read = Vec::new();
        self.unread.retain_mut(|link| {
            if link.handed.is_none() || !ids.contains(&link.sdk.as_str()) {
                return true;
            }
            read.extend(link.handed.take().expect("just seen").prompts);
            false
        });
        Ok(read)
    }

    /// Only a reply from the bound root
    /// can settle a prompt. Return whether it names the active dispatch,
    /// even if an earlier stream event already proved pickup.
    pub(super) fn observe(
        &mut self,
        event: &Value,
        session: &str,
        active: Option<&str>,
        out: &mut Effects,
    ) -> Result<bool, &'static str> {
        if !super::root(event, session) {
            return Ok(false);
        }
        let ids = named(event)?;
        self.unread.retain(|link| {
            if !ids.contains(&link.sdk.as_str()) {
                return true;
            }
            out.read_prompts.extend(link.prompts().cloned());
            false
        });
        Ok(active.is_some_and(|id| ids.contains(&id)))
    }
}

/// The SDK messages that a reply says it answers, or nothing for any other
/// event. A batch carries all consumed IDs. Older replies may carry just the
/// last. An autonomous result may have neither.
fn named(event: &Value) -> Result<Vec<&str>, &'static str> {
    if !matches!(
        event["type"].as_str(),
        Some("result" | "assistant" | "stream_event")
    ) {
        return Ok(vec![]);
    }
    let last = match event.get("user_message_uuid") {
        None => None,
        Some(value) => Some(value.as_str().ok_or(INVALID)?),
    };
    let ids = match event.get("user_message_uuids") {
        None => last.into_iter().collect::<Vec<_>>(),
        Some(value) => {
            let list = value.as_array().ok_or(INVALID)?;
            if list.len() > MAX_NAMED {
                return Err(INVALID);
            }
            let ids = list
                .iter()
                .map(|v| v.as_str().ok_or(INVALID))
                .collect::<Result<Vec<_>, _>>()?;
            if last.is_some_and(|id| !ids.contains(&id)) {
                return Err(INVALID);
            }
            ids
        }
    };
    if ids.iter().any(|id| !super::setup::valid_uuid(id)) {
        return Err(INVALID);
    }
    Ok(ids)
}

/// A prompt's place in the conversation, as viewers get it.
pub(super) fn row(prompt: &QueuedPrompt) -> DirectAgentOutput {
    DirectAgentOutput::UserPrompt {
        synthetic: prompt.synthetic,
        text: prompt.text.clone(),
        attachments: prompt.attachments.clone(),
        recordings: vec![],
        prompt_id: prompt.prompt_id.clone(),
    }
}

/// One prompt as Claude reads it. Even a bare /compact here is a prompt.
/// Every adapter version sets client_composed to keep it literal. Quote
/// paths separately so a filename with spaces or quotes still has a clear
/// boundary, and keep them right after the text that refers to them.
fn compose(prompt: &QueuedPrompt) -> String {
    let mut text = prompt.text.clone();
    for path in &prompt.attachments {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str("Attached file path: ");
        text.push_str(&serde_json::to_string(path).expect("a string always encodes"));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_agent::prompts::PromptIntent;
    use serde_json::json;

    const SESSION: &str = "6c08236c-b8aa-4698-ad68-2a00a79d7025";

    /// Identical text can have different senders. Only the dispatch identifiers
    /// distinguish the results after the first prompt goes unanswered.
    fn prompt(id: &str) -> QueuedPrompt {
        QueuedPrompt {
            synthetic: false,
            text: "/clear".into(),
            attachments: vec!["/folder/a \"file\"".into()],
            recordings: vec![],
            prompt_id: Some(id.into()),
            intent: PromptIntent::Default,
            steer_turn: None,
        }
    }

    /// Adoption must recover the original mapping. A result can bind
    /// both sends even if only one was named on the first stream event.
    #[farhelm_testtrace::test]
    fn merged_inputs_survive_adoption() {
        let mut inputs = Inputs::default();
        let mut out = Effects::default();
        let mut record = PromptRecord::new("ledger".into());
        let mut ids = vec![];
        for (turn, id) in [(1, "private-one"), (2, "private-two")] {
            record.accept(id.into(), turn);
            record.change(id, PromptState::Sent, turn);
            let mut submission = prompt(id);
            submission.synthetic = turn == 1;
            let sdk = inputs
                .send(1, SESSION, &[submission.clone()], turn, 42, &mut out)
                .unwrap();
            let msg = out.outbound.pop().unwrap();
            assert_eq!(msg.kind, OutboundKind::Prompt);
            assert_eq!(msg.prompt_id.as_deref(), Some(id));
            assert_eq!(msg.client_user_message_id.as_ref(), Some(&sdk));
            let mut command = serde_json::from_slice::<Value>(&msg.bytes).unwrap();
            assert_eq!(
                command.as_object_mut().unwrap().remove("synthetic"),
                submission.synthetic.then_some(json!(true))
            );
            assert_eq!(
                command,
                json!({"v":1,"op":"send","id":sdk,"session":SESSION,"text":"/clear\nAttached file path: \"/folder/a \\\"file\\\"\""})
            );
            assert!(matches!(&out.events[..], [
                DirectAgentOutput::UserPrompt { prompt_id: Some(p), synthetic, .. },
                DirectAgentOutput::TurnStarted { turn: t, .. }
            ] if p == id && *t == turn && *synthetic == submission.synthetic));
            out.events.clear();
            ids.push(sdk);
        }
        assert_ne!(ids[0], ids[1]);
        let saved = serde_json::to_value(inputs).unwrap();
        let mut inputs: Inputs = serde_json::from_value(saved.clone()).unwrap();
        inputs.validate(&record).unwrap();
        let mut corrupt = saved;
        corrupt["unread"][0]["sdk"] = json!(ids[1]);
        assert!(
            serde_json::from_value::<Inputs>(corrupt)
                .unwrap()
                .validate(&record)
                .is_err()
        );

        let active = Some(ids[1].as_str());
        let stream = json!({"type":"stream_event","session_id":SESSION,"user_message_uuid":ids[0]});
        assert!(!inputs.observe(&stream, SESSION, active, &mut out).unwrap());
        assert_eq!(out.read_prompts, ["private-one"]);
        let result = json!({"type":"result","session_id":SESSION,"result_index":0,
            "user_message_uuids":ids,"user_message_uuid":ids[1]});
        assert!(inputs.observe(&result, SESSION, active, &mut out).unwrap());
        assert_eq!(out.read_prompts, ["private-one", "private-two"]);
        assert!(inputs.unread.is_empty());
        assert!(out.outbound.is_empty());
    }

    /// Neither an echo nor another root's or child's work establishes
    /// delivery. Even an empty autonomous result counts for detecting loss.
    #[farhelm_testtrace::test]
    fn only_root_evidence_counts() {
        let mut inputs = Inputs::default();
        let mut out = Effects::default();
        let sdk = inputs
            .send(1, SESSION, &[prompt("first")], 1, 42, &mut out)
            .unwrap();
        let active = Some(sdk.as_str());
        for e in [
            json!({"type":"user","session_id":SESSION,"user_message_uuid":sdk}),
            json!({"type":"assistant","session_id":"old","user_message_uuid":sdk}),
            json!({"type":"stream_event","session_id":SESSION,"parent_tool_use_id":"child","user_message_uuid":sdk}),
            json!({"type":"assistant","session_id":SESSION,"agent_id":"child","user_message_uuid":sdk}),
            json!({"type":"result","session_id":SESSION,"result_index":0}),
        ] {
            if e["type"] == "result" {
                inputs.count_result(&e).unwrap();
            }
            assert!(!inputs.observe(&e, SESSION, active, &mut out).unwrap());
        }
        assert_eq!(inputs.unread.len(), 1);
        let mut inputs: Inputs =
            serde_json::from_value(serde_json::to_value(inputs).unwrap()).unwrap();
        let gap =
            json!({"type":"result","session_id":SESSION,"result_index":2,"user_message_uuid":sdk});
        assert_eq!(inputs.count_result(&gap), Err(LOST));
        assert!(out.read_prompts.is_empty());
    }

    /// A damaged batch cannot settle even its well-formed prefix.
    /// Late evidence cannot revive a write the host discarded.
    #[farhelm_testtrace::test]
    fn pickup_is_atomic() {
        let mut inputs = Inputs::default();
        let mut out = Effects::default();
        let sdk = inputs
            .send(1, SESSION, &[prompt("first")], 1, 42, &mut out)
            .unwrap();
        for list in [
            json!([sdk, 4]),
            json!([sdk, "invalid"]),
            json!([SESSION]),
            json!(vec![&sdk; MAX_NAMED + 1]),
        ] {
            let e = json!({"type":"assistant","session_id":SESSION,"user_message_uuid":sdk,"user_message_uuids":list});
            assert_eq!(inputs.observe(&e, SESSION, None, &mut out), Err(INVALID));
        }
        assert_eq!(inputs.unread.len(), 1);
        inputs.forget("first");
        let late = json!({"type":"assistant","session_id":SESSION,"user_message_uuid":sdk});
        assert!(!inputs.observe(&late, SESSION, None, &mut out).unwrap());
        assert!(out.read_prompts.is_empty());
    }
}
