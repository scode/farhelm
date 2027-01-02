//! A write to the adapter and evidence that Claude consumed the prompt
//! can be separated by a supervisor restart. Keep the join keys until
//! pickup, independently of the open turn and of transcript trimming.

use super::super::driver::{Effects, OutboundKind};
use super::super::prompts::{
    MAX_JOINED, MAX_OPEN, MAX_UNREAD, PromptRecord, PromptState, QueuedPrompt, joined,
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

/// An unacknowledged dispatch. Retain neither a second copy of the prompt
/// nor any provider output. Only the SDK ID crosses the adapter boundary.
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
        Ok(())
    }

    /// Called only for a new turn. A refused dispatch must leave no
    /// echo, turn or write for the runtime to reconcile.
    ///
    /// All of `prompts` become one SDK message. Given several messages
    /// while it is idle, Claude opens a turn with the first alone and
    /// keeps the rest for the next turn (observed in Claude Code 2.1.354).
    /// The caller passes prompts from a single kind of sender, since the
    /// message as a whole says whether a person wrote it.
    pub(super) fn send(
        &mut self,
        version: u8,
        session: &str,
        prompts: &[QueuedPrompt],
        turn: u64,
        now_ms: u64,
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
        });
        for prompt in prompts {
            out.event(DirectAgentOutput::UserPrompt {
                synthetic,
                text: prompt.text.clone(),
                attachments: prompt.attachments.clone(),
                recordings: vec![],
                prompt_id: prompt.prompt_id.clone(),
            });
        }
        out.event(DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms: now_ms,
        });
        Ok(sdk)
    }

    /// An unwritten prompt loses its association even if another prompt
    /// with the same text is about to leave the queue. The runtime
    /// separately reports a lost write so Turns can retire its clock.
    /// A write is lost whole, so this drops everything sent with it.
    pub(super) fn forget(&mut self, id: &str) {
        self.unread.retain(|link| link.prompts().all(|p| p != id));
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
        match event["type"].as_str() {
            Some("result" | "assistant" | "stream_event") => {}
            _ => return Ok(false),
        }
        if !super::root(event, session) {
            return Ok(false);
        }
        // A batch carries all consumed IDs. Older replies may carry
        // just the last. An autonomous result may have neither.
        let last = match event.get("user_message_uuid") {
            None => None,
            Some(value) => Some(value.as_str().ok_or(INVALID)?),
        };
        let ids = match event.get("user_message_uuids") {
            None => last.into_iter().collect::<Vec<_>>(),
            Some(value) => {
                let list = value.as_array().ok_or(INVALID)?;
                if list.len() > 64 {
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
            json!(vec![&sdk; 65]),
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
