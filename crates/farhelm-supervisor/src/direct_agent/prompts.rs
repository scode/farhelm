//! What a run still owes the user. The queue owns waiting prompts, the
//! transcript holds the echoes, and the record says which of them the
//! agent can be shown to have read. A transcript trim must never settle
//! a prompt. All three are checkpointed together.
//!
//! The record dates from checkpoint format 10 and the queue from
//! format 1. Format 11 adds steering and refusal (R-AE47K).

use std::collections::{HashSet, VecDeque};

use farhelm_proto::direct_agent::{
    self as wire, DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES as MAX_QUEUED_PROMPT_BYTES,
    DIRECT_AGENT_MAX_QUEUED_PROMPTS as MAX_QUEUED_PROMPTS, DirectAgentOutput, PromptRecording,
    queued_prompt_bytes_with_intent,
};
use serde::{Deserialize, Serialize};

use super::transcript::fits_stream_id;

/// Stop taking new prompts once this many are out without evidence of
/// a read. Prompts the driver already took may still leave the queue.
pub(crate) const MAX_UNREAD: usize = 64;
pub(crate) const MAX_OPEN: usize = MAX_UNREAD + MAX_QUEUED_PROMPTS;
/// The most prompts one message can carry after its first. A launch's
/// prompt comes ahead of a full queue, and nothing else can add to it.
pub(crate) const MAX_JOINED: usize = MAX_QUEUED_PROMPTS;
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
    /// The protocol rejected a write, or its target turn ended before
    /// release. Both are conclusive even after the agent host took bytes.
    Refused,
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
    /// Format 18. When the host took the prompt, in Unix milliseconds,
    /// so a wait keeps its age across adoption. Absent for a prompt
    /// from an older checkpoint. The queue's own entries leave it out,
    /// since their encoded size is the budget the desktop app computes.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub(crate) taken_at_ms: Option<u64>,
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

/// A null is no time this build ever wrote. Refuse it, so that an older
/// format can be checked for the field by its value alone.
fn present<'de, D: serde::Deserializer<'de>>(decoder: D) -> Result<Option<u64>, D::Error> {
    u64::deserialize(decoder).map(Some)
}

/// Read a `joined` list of format 21. Only a message with several prompts
/// has one, so an empty list is no state any build wrote. Refusing it lets
/// a check for an older format look at the value alone.
pub(crate) fn joined<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    decoder: D,
) -> Result<Vec<T>, D::Error> {
    let list = Vec::<T>::deserialize(decoder)?;
    if list.is_empty() {
        return Err(serde::de::Error::custom("an empty list of joined prompts"));
    }
    Ok(list)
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
            taken_at_ms: None,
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

    /// Change every open disposition even when only the newest ones
    /// will still fit the record. The list keeps its own longer window.
    pub(crate) fn finish(&mut self, losses: &[Undelivered], seq: u64) {
        for p in losses {
            let state = if p.uncertain {
                PromptState::Uncertain
            } else {
                PromptState::Undelivered
            };
            self.change(&p.prompt_id, state, seq);
        }
    }

    /// The old core accepted these after the host's last checkpoint.
    /// Input goes out only after a checkpoint, so the missing prompts
    /// can never have reached the agent. A second adoption of the same
    /// checkpoint must still add each prompt only once.
    pub(crate) fn recover(
        &mut self,
        list: &mut UndeliveredList,
        mut missing: Vec<Undelivered>,
        seq: u64,
    ) -> ListUpdate {
        missing.retain(|p| self.get(&p.prompt_id).is_none() && !list.contains(&p.prompt_id));
        for prompt in &mut missing {
            prompt.uncertain = false;
            self.accept(prompt.prompt_id.clone(), seq);
            self.change(&prompt.prompt_id, PromptState::Undelivered, seq);
        }
        list.add(&missing, &[])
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
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) synthetic: bool,
}

impl Undelivered {
    /// Count the original attachments, including any whose paths were lost.
    fn file_count(&self) -> usize {
        self.attachments.len() + usize::from(self.missing_files)
    }

    /// Quote only a short, escaped start. Count the original files
    /// without assuming how many the viewer can restore. It may still
    /// have the paths even when this list has only a count.
    pub(crate) fn warning(&self, queued_reason: Option<&str>) -> DirectAgentOutput {
        let files = self.file_count();
        let label = match &self.text {
            Some(text) => super::driver::held_prompt_label(text, files),
            None => match files {
                0 => "text no longer available".into(),
                1 => "text no longer available, 1 attachment".into(),
                n => format!("text no longer available, {n} attachments"),
            },
        };
        let mut text = if let Some(why) = queued_reason {
            format!(
                "A queued prompt was not delivered ({label}): {}.",
                why.trim_end_matches('.')
            )
        } else if self.uncertain {
            format!("A prompt may not have been delivered ({label}).")
        } else {
            format!("A prompt was not delivered ({label}).")
        };
        match files {
            0 => {}
            1 => text.push_str(" If you recall this prompt, re-attach the file if it's missing."),
            _ => text.push_str(" If you recall this prompt, re-attach any missing files."),
        }
        warning(text)
    }

    /// Keep space for the wire envelope as well as the prompt. A
    /// launch prompt can be larger than one sent from the editor.
    pub(crate) fn fit(mut self) -> Self {
        if wire::prompt_additions(&"x".repeat(64), i64::MAX as u64, vec![(&self).into()]).is_err() {
            self.text = None;
        }
        self
    }
}

fn warning(text: String) -> DirectAgentOutput {
    DirectAgentOutput::Notice {
        kind: wire::NoticeKind::Warning,
        text,
    }
}

/// Restart and Replace can discover losses in several steps of the host read.
/// Count them as they happen. By the end some may have fallen off the
/// list, and the list can also contain losses from a previous run.
#[derive(Default, Debug)]
pub(crate) struct LossWarnings {
    notices: Vec<DirectAgentOutput>,
    prompts: usize,
    files: usize,
    /// Preserve evidence of overflow even when replay trims the warning.
    pub(crate) evicted: bool,
}

impl LossWarnings {
    pub(crate) fn record(
        &mut self,
        losses: &[Undelivered],
        queued: &[(wire::QueuedPrompt, String)],
    ) {
        for p in losses {
            let reason = queued
                .iter()
                .find(|(q, _)| q.prompt_id == p.prompt_id)
                .map(|(_, why)| why.as_str());
            self.notices.push(p.warning(reason));
            self.prompts += 1;
            self.files += p.file_count();
        }
    }

    /// List eviction is worth reporting but never counts as a lost prompt.
    pub(crate) fn eviction(&mut self, notice: Option<DirectAgentOutput>) {
        self.evicted |= notice.is_some();
        self.notices.extend(notice);
    }

    pub(crate) fn finish(mut self) -> Vec<DirectAgentOutput> {
        if self.prompts > 1 {
            let attachments = match self.files {
                0 => String::new(),
                1 => " with 1 file".to_owned(),
                n => format!(" with {n} files"),
            };
            self.notices.push(warning(format!(
                "{} prompts{attachments} may need resending.",
                self.prompts
            )));
        }
        self.notices
    }
}

/// Replace rebuilds warnings from the surviving list. An eviction is
/// the one warning that can't be reconstructed from what's left.
#[derive(Default)]
pub(crate) struct ListUpdate {
    pub(crate) warnings: Vec<DirectAgentOutput>,
    pub(crate) evicted: bool,
}

/// Kept separately from the transcript so output alone cannot evict the
/// only copy of a message.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct UndeliveredList(pub(crate) Vec<Undelivered>);

impl UndeliveredList {
    pub(crate) fn contains(&self, id: &str) -> bool {
        self.0.iter().any(|p| p.prompt_id == id)
    }

    /// Report each newly settled prompt and, for a batch, the total the user needs to check.
    pub(crate) fn add(
        &mut self,
        losses: &[Undelivered],
        queued: &[(wire::QueuedPrompt, String)],
    ) -> ListUpdate {
        if losses.is_empty() {
            return ListUpdate::default();
        }
        let mut warnings = Self::warnings(losses, queued);
        let eviction = self.append(losses);
        let evicted = eviction.is_some();
        warnings.extend(eviction);
        ListUpdate { warnings, evicted }
    }

    /// A retired host leaves no transcript. Rebuild just the prompt warnings from the list,
    /// without importing unrelated warnings from the lost conversation.
    pub(crate) fn warnings(
        losses: &[Undelivered],
        queued: &[(wire::QueuedPrompt, String)],
    ) -> Vec<DirectAgentOutput> {
        let mut warnings = LossWarnings::default();
        warnings.record(losses, queued);
        warnings.finish()
    }

    /// Joining two lists at close can evict entries even if neither list filled up on its own.
    /// Only that eviction needs a new warning. Measure each entry once, including commas and
    /// brackets, since a migration can settle thousands at once.
    pub(crate) fn append(&mut self, losses: &[Undelivered]) -> Option<DirectAgentOutput> {
        self.0.extend_from_slice(losses);
        let mut bytes = 2;
        let mut keep = 0;
        for entry in self.0.iter().rev().take(wire::DIRECT_AGENT_MAX_UNDELIVERED) {
            bytes += serde_json::to_vec(entry).expect("serializable entry").len()
                + usize::from(keep != 0);
            if bytes > wire::DIRECT_AGENT_MAX_UNDELIVERED_BYTES {
                break;
            }
            keep += 1;
        }
        if self.0.len() > keep {
            self.0.drain(..self.0.len() - keep);
            return Some(Self::eviction_warning());
        }
        None
    }

    /// Shared by the original append and the warning rebuilt on Replace.
    pub(crate) fn eviction_warning() -> DirectAgentOutput {
        warning(
            "Farhelm ran out of room for undelivered prompts and dropped the oldest ones.".into(),
        )
    }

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
                synthetic: p.synthetic,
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
                PromptState::Refused => wire::PromptState::Refused,
            },
            read: entry.read,
            saved: entry.saved,
            turn: None,
        }
    }
}

impl From<&Undelivered> for wire::Undelivered {
    fn from(entry: &Undelivered) -> Self {
        Self {
            synthetic: entry.synthetic,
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
        turn_for: impl Fn(&str) -> Option<u64>,
    ) -> Result<Vec<DirectAgentOutput>, wire::DirectAgentError> {
        wire::prompt_messages(
            &self.ledger,
            self.accepted,
            // The driver alone knows which prompts joined the open
            // turn. The transcript can have lost every one of them.
            self.entries
                .iter()
                .map(|entry| wire::PromptEntry {
                    turn: turn_for(&entry.prompt_id),
                    ..entry.into()
                })
                .collect(),
            list.0.iter().map(Into::into).collect(),
        )
    }

    /// Take this from the checkpoint being sent. The live record can
    /// already contain a later send or take-back by the time the host
    /// replies. Include changed dispositions as well as new prompts.
    /// The runtime adds losses trimmed from this record but still in
    /// the list. A later change waits for its own checkpoint.
    pub(crate) fn acknowledgement(&self) -> Option<DirectAgentOutput> {
        let prompt_ids: Vec<_> = self
            .entries
            .iter()
            .filter(|p| !p.saved)
            .map(|p| p.prompt_id.clone())
            .collect();
        (!prompt_ids.is_empty()).then_some(DirectAgentOutput::PromptsSaved {
            prompt_ids,
            accepted: self.accepted,
        })
    }
}

// ---- Waiting prompts --------------------------------------------------------

/// Format 11 keeps an explicit request to wait for a new turn across
/// adoption. Absent on older queues, which use the driver's default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PromptIntent {
    #[default]
    Default,
    Queue,
}

impl PromptIntent {
    fn is_default(&self) -> bool {
        *self == Self::Default
    }
}

impl From<wire::PromptIntent> for PromptIntent {
    fn from(intent: wire::PromptIntent) -> Self {
        match intent {
            wire::PromptIntent::Default => Self::Default,
            wire::PromptIntent::Queue => Self::Queue,
        }
    }
}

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
    /// queued. It never enters an agent message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) prompt_id: Option<String>,
    #[serde(default, skip_serializing_if = "PromptIntent::is_default")]
    pub(crate) intent: PromptIntent,
    /// The only turn a held steer may join. Never release it as a new turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) steer_turn: Option<u64>,
    /// Format 15. A launch prompt can wait behind autonomous work across adoption.
    /// Append fields here because ACP also reads old positional entries.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) synthetic: bool,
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
        queued_prompt_bytes_with_intent(
            &self.text,
            &self.attachments,
            &self.stream_recordings(),
            self.prompt_id.as_deref(),
            match self.intent {
                PromptIntent::Default => wire::PromptIntent::Default,
                PromptIntent::Queue => wire::PromptIntent::Queue,
            },
            self.steer_turn,
            self.synthetic,
        )
    }

    /// A prompt sent straight away can still be refused asynchronously.
    /// Give the runtime the same recovery data as for a held prompt.
    pub(crate) fn listing(&self, id: &str) -> wire::QueuedPrompt {
        wire::QueuedPrompt {
            checkpoint_bytes: self.bytes(),
            synthetic: self.synthetic,
            text: self.text.clone(),
            attachments: self.attachments.clone(),
            recordings: self.stream_recordings(),
            prompt_id: id.to_owned(),
            // Only the runtime has both the driver's answer and the time.
            wait: None,
        }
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
    /// Whether these saved prompts are within the limits of a queue. They
    /// wait like queued ones, but the agent already has them, so a driver
    /// keeps them apart from its queue.
    pub(crate) fn check<'a>(prompts: impl Iterator<Item = &'a QueuedPrompt>) -> Result<(), String> {
        Self {
            held: prompts.cloned().collect(),
            ids: VecDeque::new(),
        }
        .restore()
    }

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
                synthetic: prompt.synthetic,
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

    /// Whether one more prompt fits. `beside` are prompts that count
    /// toward the same limits without being in the queue, such as steers
    /// Codex took but hasn't added to the conversation (R-ACCKR).
    pub(crate) fn room_for<'a>(
        &self,
        prompt: &QueuedPrompt,
        beside: impl Iterator<Item = &'a QueuedPrompt>,
    ) -> Result<(), String> {
        let (count, bytes) = beside.fold(
            (self.held.len(), self.bytes()),
            |(count, bytes), outside| (count + 1, bytes.saturating_add(outside.bytes())),
        );
        if count >= MAX_QUEUED_PROMPTS {
            return Err("too many prompts are waiting for the agent".to_string());
        }
        if bytes.saturating_add(prompt.bytes()) > MAX_QUEUED_PROMPT_BYTES {
            return Err(
                "the prompts waiting for the agent are too large; send it when the turn ends"
                    .to_string(),
            );
        }
        Ok(())
    }

    /// Refuse before changing either the listing or the IDs.
    pub(crate) fn enqueue(&mut self, prompt: QueuedPrompt) -> Result<(), String> {
        self.room_for(&prompt, std::iter::empty())?;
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

    /// Take everything that can go out as one turn, oldest first. `batch`
    /// can already hold a prompt that comes ahead of the queue. `fits`
    /// sees the first prompt of the batch and the next one waiting, and
    /// says whether a single message can carry both. The first prompt that
    /// doesn't fit stays, with all behind it, so the order never changes.
    ///
    /// Sending one prompt per turn looks the same with a single prompt
    /// waiting, but with several the agent acts on the oldest without
    /// seeing the corrections after it, and the user waits a whole turn
    /// for each (R-ACCKR).
    pub(crate) fn dequeue_together(
        &mut self,
        mut batch: Vec<QueuedPrompt>,
        fits: impl Fn(&QueuedPrompt, &QueuedPrompt) -> bool,
    ) -> Vec<QueuedPrompt> {
        while let Some(next) = self.held.front() {
            if batch.first().is_some_and(|first| !fits(first, next)) {
                break;
            }
            batch.push(self.dequeue().expect("just seen"));
        }
        batch
    }

    /// A steer can pass an earlier request for a *new* turn. Leave
    /// both kinds in arrival order for the viewer and for Escape.
    pub(crate) fn dequeue_steer(&mut self, turn: u64) -> Option<QueuedPrompt> {
        let index = self.held.iter().position(|p| p.steer_turn == Some(turn))?;
        let mut prompt = self.held.remove(index)?;
        prompt.prompt_id = self.ids.remove(index);
        Some(prompt)
    }

    /// Take every prompt that `wanted` picks, oldest first, and leave the
    /// rest in order. Like a steer, these can pass an earlier request for a
    /// new turn.
    pub(crate) fn take_matching(
        &mut self,
        wanted: impl Fn(&QueuedPrompt) -> bool,
    ) -> Vec<QueuedPrompt> {
        let mut taken = Vec::new();
        let mut index = 0;
        while let Some(prompt) = self.held.get(index) {
            if !wanted(prompt) {
                index += 1;
                continue;
            }
            let mut prompt = self.held.remove(index).expect("just seen");
            prompt.prompt_id = self.ids.remove(index);
            taken.push(prompt);
        }
        taken
    }

    /// A pre-10 queue can have a prefix intended only for a new
    /// conversation. Drain just that prefix if the opening fails.
    pub(crate) fn drop_first(&mut self, count: usize) -> Vec<wire::QueuedPrompt> {
        let mut dropped = self.listing();
        dropped.truncate(count);
        for _ in &dropped {
            self.dequeue();
        }
        dropped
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
            .map(|(prompt, id)| prompt.listing(id))
            .collect()
    }
}
