//! What a run still owes the user. The queue owns waiting prompts, the
//! transcript holds the echoes, and the record says which of them the
//! agent can be shown to have read. A transcript trim must never settle
//! a prompt. All three are checkpointed together.
//!
//! The types serialized here belong to checkpoint format 10, except for
//! the queue whose encoding goes back to format 1 (R-AE47K).

use std::collections::{HashSet, VecDeque};

use farhelm_proto::direct_agent::{
    self as wire, DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES as MAX_QUEUED_PROMPT_BYTES,
    DIRECT_AGENT_MAX_QUEUED_PROMPTS as MAX_QUEUED_PROMPTS, DirectAgentOutput, PromptRecording,
    queued_prompt_bytes,
};
use serde::{Deserialize, Serialize};

use super::transcript::fits_stream_id;

/// Stop taking new prompts once this many are out without evidence of
/// a read. Prompts the driver already took may still leave the queue.
pub(crate) const MAX_UNREAD: usize = 64;
const MAX_OPEN: usize = MAX_UNREAD + MAX_QUEUED_PROMPTS;
/// Older senders could fill the entire write-ahead record mid-turn.
/// They may drain those promises, but cannot admit more past MAX_UNREAD.
pub(crate) const MAX_MIGRATED_OPEN: usize = super::checkpoint::MAX_INTENTS + MAX_QUEUED_PROMPTS;
const MAX_SETTLED: usize = 64;

/// A sent prompt stays open until the driver sees evidence of a read.
/// A local turn end (e.g. a second prompt mid-turn) says nothing about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum PromptState {
    Waiting,
    Sent,
    TakenBack,
    Undelivered,
    Uncertain,
}

/// One send, including when two prompts have identical contents. A
/// checkpoint implies that all the entries it contains are saved, so
/// only the live core needs the input mark of an outstanding change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PromptEntry {
    pub(crate) prompt_id: String,
    pub(crate) state: PromptState,
    pub(crate) read: bool,
    /// A pre-10 write may still have an echo but no usable ID on it.
    /// Keep its turn number even after the host acknowledges the bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) legacy_turn: Option<u64>,
    /// Older viewers sent while a clear was still opening. These
    /// prompts were intended for the new conversation alone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) legacy_clear: bool,
    /// The warning still owes a count after the echo and its paths are gone.
    #[serde(default, skip_serializing_if = "no_files")]
    pub(crate) missing_files: u8,
    #[serde(skip, default = "saved")]
    pub(crate) saved: bool,
    #[serde(skip)]
    seq: u64,
}

fn no_files(files: &u8) -> bool {
    *files == 0
}

fn saved() -> bool {
    true
}

impl PromptEntry {
    /// Open entries stay even when hundreds of newer ones have settled.
    pub(crate) fn open(&self) -> bool {
        self.state == PromptState::Waiting || (self.state == PromptState::Sent && !self.read)
    }
}

/// The 64 most recently *accepted* settled prompts are evidence for a
/// viewer that lost its connection. An older prompt settling late must
/// never evict a newer one (R-ACCKR).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PromptRecord {
    pub(crate) ledger: String,
    pub(crate) accepted: u64,
    pub(crate) entries: Vec<PromptEntry>,
}

impl PromptRecord {
    pub(crate) fn new(ledger: String) -> Self {
        Self {
            ledger,
            accepted: 0,
            entries: Vec::new(),
        }
    }

    /// Unique within this run even for a launch that spends its entire
    /// life waiting for the agent to start.
    pub(crate) fn initial_id(&self) -> String {
        format!("initial-{}", self.ledger)
    }

    /// Old intents didn't name their prompt. Use their position in this
    /// run's last old-format checkpoint, independent of adoption order.
    pub(crate) fn legacy_id(&self, index: usize) -> String {
        format!("legacy-{}-{index}", self.ledger)
    }

    pub(crate) fn get(&self, id: &str) -> Option<&PromptEntry> {
        self.entries.iter().find(|p| p.prompt_id == id)
    }

    pub(crate) fn unread(&self) -> usize {
        self.entries
            .iter()
            .filter(|p| p.state == PromptState::Sent && !p.read)
            .count()
    }

    /// The caller has checked admission. A queued prompt changes state
    /// when it goes out, without taking a second place in the record.
    pub(crate) fn accept(&mut self, prompt_id: String, seq: u64) -> &mut PromptEntry {
        self.accepted += 1;
        self.entries.push(PromptEntry {
            prompt_id,
            state: PromptState::Waiting,
            read: false,
            legacy_turn: None,
            legacy_clear: false,
            missing_files: 0,
            saved: false,
            seq,
        });
        self.entries.last_mut().expect("just accepted")
    }

    /// A live trim and a checkpoint shedding its oldest events have
    /// the same obligation. Keep just the count, never another copy of
    /// the paths. Older idless sends get their count from the ACP intent.
    pub(crate) fn losing_echo(&mut self, event: &DirectAgentOutput) {
        if let DirectAgentOutput::UserPrompt {
            prompt_id: Some(id),
            attachments,
            ..
        } = event
            && !attachments.is_empty()
            && let Some(entry) = self
                .entries
                .iter_mut()
                .find(|p| p.open() && p.prompt_id == *id)
        {
            entry.missing_files = attachments.len() as u8;
        }
    }

    /// Delivery does not undo a saved acceptance. Taking a prompt back
    /// or reporting it lost does need a new checkpoint before a viewer
    /// can rely on the new disposition.
    pub(crate) fn change(&mut self, id: &str, state: PromptState, seq: u64) {
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|p| p.prompt_id == id && p.open())
        {
            entry.state = state;
            entry.legacy_clear = false;
            if state != PromptState::Sent {
                entry.saved = false;
                entry.seq = seq;
                self.trim();
            }
        }
    }

    /// Evidence comes from the driver. A stale answer must never revive
    /// a discarded prompt.
    pub(crate) fn read(&mut self, id: &str) {
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|p| p.prompt_id == id && p.state == PromptState::Sent)
        {
            entry.read = true;
            self.trim();
        }
    }

    /// At the end of a run, the write-ahead record can prove non-delivery
    /// only for a message never handed over. An absent intent can already
    /// have been written without the agent reading it.
    pub(crate) fn settle(&mut self, unsent: &HashSet<&str>, seq: u64) {
        for entry in self.entries.iter_mut().filter(|p| p.open()) {
            entry.state = if entry.state == PromptState::Waiting
                || unsent.contains(entry.prompt_id.as_str())
            {
                PromptState::Undelivered
            } else {
                PromptState::Uncertain
            };
            entry.saved = false;
            entry.seq = seq;
            entry.legacy_clear = false;
        }
        self.trim();
    }

    /// Trim only after a transition out of the open set. The vector's
    /// order always remains acceptance order.
    fn trim(&mut self) {
        let mut drop = self
            .entries
            .iter()
            .filter(|p| !p.open())
            .count()
            .saturating_sub(MAX_SETTLED);
        self.entries.retain(|p| {
            if drop == 0 || p.open() {
                return true;
            }
            drop -= 1;
            false
        });
    }

    /// An acknowledgement covers the state frozen at the mark. The user
    /// may have taken another prompt back during the checkpoint write.
    pub(crate) fn recorded_through(&mut self, mark: u64) {
        for p in &mut self.entries {
            if p.seq < mark {
                p.saved = true;
            }
        }
    }

    /// Refuse forged or unbounded state before it can become evidence
    /// that a missing prompt was never accepted.
    pub(crate) fn validate(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        let open = self.entries.iter().filter(|p| p.open()).count();
        let prefix = format!("legacy-{}-", self.ledger);
        let old = self
            .entries
            .iter()
            .filter(|p| {
                p.state == PromptState::Sent
                    && !p.read
                    && p.prompt_id.strip_prefix(&prefix).is_some_and(|n| {
                        n.parse::<usize>()
                            .is_ok_and(|i| i < super::checkpoint::MAX_INTENTS)
                    })
            })
            .count();
        if self.ledger.len() > 64
            || !fits_stream_id(&self.ledger)
            || self.accepted > i64::MAX as u64
            || self.accepted < self.entries.len() as u64
            || open > MAX_MIGRATED_OPEN
            || open - old > MAX_OPEN
            || self.entries.len() - open > MAX_SETTLED
            || self.entries.iter().any(|p| {
                !fits_stream_id(&p.prompt_id)
                    || usize::from(p.missing_files)
                        > farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ATTACHMENTS
                    || !ids.insert(&p.prompt_id)
                    || (p.read && p.state != PromptState::Sent)
                    || (p.legacy_clear && p.state != PromptState::Waiting)
                    || (p.legacy_turn.is_some() && p.state == PromptState::Waiting)
            })
        {
            return Err("invalid prompt record".into());
        }
        Ok(())
    }
}

/// Where Up should insert an undelivered message. Rows replayed by the
/// agent and old checkpoints have no prompt ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum After {
    First,
    LastWithoutId,
    Prompt(String),
}

/// A missing text means the whole text could not be kept. An empty one
/// is meaningful for a prompt that consisted entirely of attachments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Undelivered {
    pub(crate) prompt_id: String,
    pub(crate) text: Option<String>,
    pub(crate) attachments: Vec<String>,
    /// Once the record forgets the prompt, only this list can restore
    /// the warning for an echo that had already fallen off the transcript.
    #[serde(default, skip_serializing_if = "no_files")]
    pub(crate) missing_files: u8,
    pub(crate) uncertain: bool,
    pub(crate) after: After,
}

/// Kept separately from the transcript so output alone cannot evict the
/// only copy of a message.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct UndeliveredList(pub(crate) Vec<Undelivered>);

impl UndeliveredList {
    /// Measure escaped text and paths as stored. Restore must impose
    /// the same bounds even on a blob from an untrusted process.
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.0.len() > 128 || serde_json::to_vec(self).map_or(true, |s| s.len() > 1024 * 1024) {
            return Err("undelivered prompts over their bound".into());
        }
        let mut ids = HashSet::new();
        for p in &self.0 {
            if p.missing_files != 0
                && (p.text.is_some()
                    || !p.attachments.is_empty()
                    || usize::from(p.missing_files)
                        > farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ATTACHMENTS)
            {
                return Err("invalid missing file count for undelivered prompt".into());
            }
            if !ids.insert(&p.prompt_id)
                || matches!(&p.after, After::Prompt(id) if !fits_stream_id(id))
            {
                return Err("invalid undelivered prompt ID".into());
            }
            DirectAgentOutput::UserPrompt {
                text: p.text.clone().unwrap_or_default(),
                attachments: p.attachments.clone(),
                recordings: vec![],
                prompt_id: Some(p.prompt_id.clone()),
            }
            .validate()
            .map_err(|error| format!("an undelivered prompt: {error}"))?;
        }
        Ok(())
    }
}

// ---- What a viewer sees -----------------------------------------------------

/// Checkpoint types are frozen. Map them explicitly so a wire change
/// cannot change what a later supervisor reads from a running agent.
impl From<&PromptEntry> for wire::PromptEntry {
    fn from(entry: &PromptEntry) -> Self {
        Self {
            prompt_id: entry.prompt_id.clone(),
            state: match entry.state {
                PromptState::Waiting => wire::PromptState::Waiting,
                PromptState::Sent => wire::PromptState::Sent,
                PromptState::TakenBack => wire::PromptState::TakenBack,
                PromptState::Undelivered => wire::PromptState::Undelivered,
                PromptState::Uncertain => wire::PromptState::Uncertain,
            },
            read: entry.read,
            saved: entry.saved,
        }
    }
}

impl From<&Undelivered> for wire::Undelivered {
    fn from(entry: &Undelivered) -> Self {
        Self {
            prompt_id: entry.prompt_id.clone(),
            text: entry.text.clone(),
            attachments: entry.attachments.clone(),
            missing_files: entry.missing_files,
            uncertain: entry.uncertain,
            after: match &entry.after {
                After::First => wire::After::First,
                After::LastWithoutId => wire::After::LastWithoutId,
                After::Prompt(id) => wire::After::Prompt(id.clone()),
            },
        }
    }
}

impl PromptRecord {
    /// Take these parts with the snapshot, even for an empty record.
    /// The viewer can conclude an ID is missing only after the last one.
    pub(crate) fn messages(
        &self,
        list: &UndeliveredList,
    ) -> Result<Vec<DirectAgentOutput>, wire::DirectAgentError> {
        wire::prompt_messages(
            &self.ledger,
            self.accepted,
            self.entries.iter().map(Into::into).collect(),
            list.0.iter().map(Into::into).collect(),
        )
    }

    /// Take this from the checkpoint being sent. The live record can
    /// already contain a later send or take-back by the time the host
    /// replies. A take-back has its own saved signal (QueueUpdated).
    /// A terminal loss has no text here to acknowledge. A viewer that
    /// still holds the only copy needs to keep it when the run ends.
    pub(crate) fn acknowledgement(&self) -> Option<DirectAgentOutput> {
        let prompt_ids: Vec<_> = self
            .entries
            .iter()
            .filter(|p| !p.saved && matches!(p.state, PromptState::Waiting | PromptState::Sent))
            .map(|p| p.prompt_id.clone())
            .collect();
        (!prompt_ids.is_empty()).then_some(DirectAgentOutput::PromptsSaved {
            prompt_ids,
            accepted: self.accepted,
        })
    }
}

// ---- Waiting prompts --------------------------------------------------------

/// Everything the driver needs to send a waiting prompt and echo it to
/// viewers after a supervisor restart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QueuedPrompt {
    pub(crate) text: String,
    pub(crate) attachments: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) recordings: Vec<QueuedRecording>,
    /// Format 7. The ID its sender gave it, which the queue listing and
    /// the `UserPrompt` return, so a viewer recognizes its prompt even
    /// after a supervisor restart. None for a prompt an older build
    /// queued. It never enters an ACP message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) prompt_id: Option<String>,
}

/// Format 6 freezes this shape even if the viewer protocol later changes
/// `PromptRecording`. An older checkpoint has no record of dictation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QueuedRecording {
    attachment: usize,
    duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    instruction: Option<std::ops::Range<usize>>,
}

impl From<PromptRecording> for QueuedRecording {
    fn from(recording: PromptRecording) -> Self {
        Self {
            attachment: recording.attachment,
            duration_ms: recording.duration_ms,
            instruction: recording.instruction,
        }
    }
}

impl QueuedPrompt {
    /// Use the same projection for the viewer, the queue budget and
    /// validation on restore. A recording never enters an ACP message.
    pub(crate) fn stream_recordings(&self) -> Vec<PromptRecording> {
        self.recordings
            .iter()
            .map(|recording| PromptRecording {
                attachment: recording.attachment,
                duration_ms: recording.duration_ms,
                instruction: recording.instruction.clone(),
            })
            .collect()
    }

    /// What it counts against [`MAX_QUEUED_PROMPT_BYTES`]: its encoded
    /// size, since escaping can multiply a prompt's length. The protocol
    /// crate's measure writes the same fields this entry's checkpoint
    /// encoding does, so the desktop app's estimate agrees with this count
    /// (`a_queue_entry_measures_as_the_protocol_measures_it` pins that).
    pub(crate) fn bytes(&self) -> usize {
        queued_prompt_bytes(
            &self.text,
            &self.attachments,
            &self.stream_recordings(),
            self.prompt_id.as_deref(),
        )
    }
}

/// The record supplies the ID for each slot, even if an older checkpoint
/// omitted one or reused one. Keep derived IDs out of the saved slots so
/// a queue that filled its budget before an upgrade still fits after it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct PromptQueue {
    held: VecDeque<QueuedPrompt>,
    #[serde(skip)]
    ids: VecDeque<String>,
}

impl PromptQueue {
    pub(crate) fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// Check what a snapshot will show before installing a saved queue.
    pub(crate) fn restore(&mut self) -> Result<(), String> {
        if self.held.len() > MAX_QUEUED_PROMPTS || self.bytes() > MAX_QUEUED_PROMPT_BYTES {
            return Err("queued prompts over their bound".into());
        }
        for prompt in &self.held {
            DirectAgentOutput::UserPrompt {
                text: prompt.text.clone(),
                attachments: prompt.attachments.clone(),
                recordings: prompt.stream_recordings(),
                prompt_id: prompt.prompt_id.clone(),
            }
            .validate()
            .map_err(|error| format!("a queued prompt: {error}"))?;
        }
        // The core binds migrated IDs before exposing the queue. A driver
        // restored on its own can already use a modern slot's saved ID.
        self.ids = self
            .held
            .iter()
            .map(|q| q.prompt_id.clone().unwrap_or_default())
            .collect();
        Ok(())
    }

    fn bytes(&self) -> usize {
        self.held
            .iter()
            .map(QueuedPrompt::bytes)
            .fold(0, usize::saturating_add)
    }

    /// Refuse before changing either the listing or the IDs.
    pub(crate) fn enqueue(&mut self, prompt: QueuedPrompt) -> Result<(), String> {
        if self.held.len() >= MAX_QUEUED_PROMPTS {
            return Err("too many prompts are waiting for the agent".to_string());
        }
        if self.bytes().saturating_add(prompt.bytes()) > MAX_QUEUED_PROMPT_BYTES {
            return Err(
                "the prompts waiting for the agent are too large; send it when the turn ends"
                    .to_string(),
            );
        }
        self.ids
            .push_back(prompt.prompt_id.clone().expect("new prompts have IDs"));
        self.held.push_back(prompt);
        Ok(())
    }

    pub(crate) fn dequeue(&mut self) -> Option<QueuedPrompt> {
        let mut held = self.held.pop_front()?;
        held.prompt_id = self.ids.pop_front();
        Some(held)
    }

    pub(crate) fn take_all(&mut self) -> VecDeque<QueuedPrompt> {
        std::iter::from_fn(|| self.dequeue()).collect()
    }

    /// A stop naming a prompt may affect an older turn only while this
    /// prompt is still behind it.
    pub(crate) fn contains(&self, id: &str) -> bool {
        self.ids.iter().any(|queued| queued == id)
    }

    /// Removing a prompt never releases its neighbors or sends agent input.
    pub(crate) fn retract(&mut self, id: &str) -> bool {
        let Some(index) = self.ids.iter().position(|queued| queued == id) else {
            return false;
        };
        self.held.remove(index);
        self.ids.remove(index);
        true
    }

    /// Pair by FIFO order. A format 6 queue may occupy exactly 128 KiB
    /// without IDs. Its derived IDs live only in the record on disk so
    /// adopting it can't put it over the byte limit.
    pub(crate) fn bind(
        &mut self,
        mut waiting: impl Iterator<Item = String>,
        legacy: bool,
    ) -> Result<(), String> {
        let conflict = || "a waiting prompt disagrees with the prompt record".to_string();
        for (held, slot) in self.held.iter_mut().zip(&mut self.ids) {
            let id = waiting.next().ok_or_else(conflict)?;
            if held.prompt_id.as_ref().is_some_and(|saved| saved != &id) {
                if !legacy {
                    return Err(conflict());
                }
                // Older writers accepted duplicate IDs. The record alone
                // carries the replacement, as for a prompt without an ID.
                held.prompt_id = None;
            }
            *slot = id;
        }
        if waiting.next().is_some() {
            return Err(conflict());
        }
        Ok(())
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &QueuedPrompt> {
        self.held.iter()
    }

    pub(crate) fn listing(&self) -> Vec<farhelm_proto::direct_agent::QueuedPrompt> {
        debug_assert_eq!(self.ids.len(), self.held.len());
        self.held
            .iter()
            .zip(&self.ids)
            .map(|(prompt, id)| farhelm_proto::direct_agent::QueuedPrompt {
                checkpoint_bytes: prompt.bytes(),
                text: prompt.text.clone(),
                attachments: prompt.attachments.clone(),
                recordings: prompt.stream_recordings(),
                prompt_id: id.clone(),
            })
            .collect()
    }
}
