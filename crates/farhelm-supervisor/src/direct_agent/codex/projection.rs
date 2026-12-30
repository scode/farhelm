//! Turn Codex's root-thread items into the events the shared pane knows.
//!
//! The caller selects the root and settles prompt echoes. Don't filter
//! by the currently open turn here. An asynchronous answer can arrive
//! between turns, and a command can finish well into the next turn.
//! `item/completed` carries a snapshot, even after a run of deltas.
//! It can correct the preview or withdraw it altogether.

use std::collections::{BTreeSet, VecDeque};

use farhelm_proto::direct_agent::{
    DirectAgentOutput as Event, NoticeKind, PatchKind, PatchStatus, PlanEntry, PlanStatus,
    ToolBody, ToolOutcome,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::direct_agent::driver::Effects;
use crate::direct_agent::transcript::{MAX_KEPT_LABEL, MAX_KEPT_LIST, clamp_label, wire_path};

#[cfg(test)]
mod tests;
mod tools;

/// Keep completed identities while there is room, so a repeated anchor
/// in recovered history doesn't produce another row. Open items come
/// first. The drawer's output tails have a separate, shared byte limit.
const MAX_ITEMS: usize = 256;
const MAX_OUTPUT: usize = 64 * 1024;
// One 4 MiB input can split into many smaller stream events. Leave
// room for each piece to have a revision of its own.
const REVISION_STEP: u64 = 256;

/// One run's name allocator and the state needed to continue projecting
/// a partially observed conversation after supervisor adoption.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Projection {
    next: u64,
    items: VecDeque<Item>,
    answers: Answers,
    pub(super) plan: Vec<PlanEntry>,
    unknown_item: bool,
}

/// A viewer can retain an answer long after its Item falls out of the
/// table. A later restriction still has to reach that row, and stale
/// history mustn't bring it back after another eviction or adoption.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Answers {
    thread: u64,
    revision: u64,
    withheld: BTreeSet<String>,
    saturated: bool,
}

impl Answers {
    /// Reconstruct the same opaque ID even after eviction. One counter
    /// for all answers puts a withdrawal above every earlier fragment
    /// without keeping a counter for every item ever seen.
    fn emit(&mut self, run_tag: u64, key: &str, text: String, replace: bool, out: &mut Effects) {
        self.revision += REVISION_STEP;
        out.event(Event::AssistantTextDelta {
            item_id: format!("a{run_tag:016x}-{:x}-{key}", self.thread),
            revision: self.revision,
            replace,
            text,
            observed_at_ms: out.event_time,
        });
    }

    /// Once the set fills, forgetting any restriction would let history
    /// replay that answer. Continue sending withdrawals even then.
    fn withhold(&mut self, run_tag: u64, key: String, out: &mut Effects) {
        if self.revision != 0 {
            self.emit(run_tag, &key, String::new(), true, out);
        }
        if self.withheld.len() < MAX_ITEMS {
            self.withheld.insert(key);
        } else if !self.saturated && !self.withheld.contains(&key) {
            self.saturated = true;
            out.notice(
                NoticeKind::Warning,
                "Farhelm can no longer track every answer Codex hid. Further replies in this conversation will stay hidden.".into(),
            );
        }
    }
}

/// Keep enough of a preview to recognize an unchanged completion. The
/// retained transcript owns the visible answer. A withheld answer leaves
/// no second copy here. Tool output shares the preview budget.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Item {
    key: String,
    number: u64,
    kind: Kind,
    revision: u64,
    /// One bit per visible reasoning summary, indexed by summaryIndex.
    parts: u64,
    preview_cut: bool,
    closed: bool,
    started_at_ms: Option<u64>,
    /// A body update replaces the entire drawer, including any
    /// command too long for the title. Charge both strings together.
    #[serde(default)]
    command: String,
    /// The omission marker must survive adoption even when the
    /// shared output budget had no room for a single byte.
    #[serde(default)]
    output_cut: bool,
    output: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Kind {
    Answer,
    Plan,
    Reasoning,
    Command,
    File,
    Mcp,
    Tool,
    User,
}

/// Codex IDs are local to a turn. Length-prefixing keeps a separator in
/// either ID unambiguous. Only the digest goes into the answer ID.
pub(super) fn key(turn: &str, item: &str) -> String {
    let digest = Sha256::new()
        .chain_update((turn.len() as u64).to_be_bytes())
        .chain_update(turn)
        .chain_update(item)
        .finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Checkpoint keys must round-trip exactly as the digest above. Even
/// with two full-width counters the resulting stream ID fits in 99 bytes.
fn valid_key(key: &str) -> bool {
    key.len() == 64 && key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl Projection {
    /// Formats 11 and 12 could publish a held successor after a gap
    /// with its original start time but no indication of the gap on
    /// that turn. Every writer that could recover skipped at least
    /// this many item IDs and answer revisions in end(). A committed
    /// clear resets the answer counter. Neither counter dates the loss,
    /// so this can rule a gap out, never prove which turn it affected.
    pub(super) fn legacy_gap_possible(&self) -> bool {
        const SKIP: u64 = 1 << 32;
        self.next >= SKIP && self.answers.revision >= SKIP
    }

    /// A fresh format 11 checkpoint predates the first item. Keep its
    /// original encoding, but never elide an eviction or a withdrawal.
    pub(super) fn is_default(&self) -> bool {
        self.next == 0
            && self.items.is_empty()
            && self.answers == Answers::default()
            && self.plan.is_empty()
            && !self.unknown_item
    }

    /// Reject a checkpoint that would defeat the item bound, exhaust
    /// the minting counter or let two items revise one another's text.
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.items.len() > MAX_ITEMS
            || self.next > u64::MAX / 2
            || self.answers.thread > u64::MAX / 2
            || self.answers.revision > u64::MAX / 2
            || self.answers.withheld.len() > MAX_ITEMS
            || self.answers.withheld.iter().any(|k| !valid_key(k))
            || (self.answers.saturated && self.answers.withheld.len() != MAX_ITEMS)
            || self.plan.len() > MAX_KEPT_LIST
            || self
                .plan
                .iter()
                .any(|step| step.content.len() > MAX_KEPT_LABEL)
            || self.items.iter().map(Item::retained_bytes).sum::<usize>() > MAX_OUTPUT
        {
            return Err("Codex transcript state exceeds its limits".into());
        }
        for (n, item) in self.items.iter().enumerate() {
            if !valid_key(&item.key)
                || item.command.len() > tools::MAX_COMMAND
                || (!item.command.is_empty() && item.kind != Kind::Command)
                || (item.kind == Kind::Answer
                    && (item.revision > self.answers.revision
                        || self.answers.saturated
                        || self.answers.withheld.contains(&item.key)))
                || item.number >= self.next
                || item.revision > u64::MAX / 2
                || self
                    .items
                    .iter()
                    .take(n)
                    .any(|other| other.key == item.key || other.number == item.number)
            {
                return Err("Invalid Codex transcript identity".into());
            }
        }
        Ok(())
    }

    /// Only a committed thread switch discards the correlation table.
    /// A viewer may still remember a fold from the previous thread.
    pub(super) fn clear(&mut self) {
        *self = Self {
            next: self.next,
            answers: Answers {
                thread: self.answers.thread + 1,
                ..Answers::default()
            },
            ..Self::default()
        };
    }

    /// A lost stream can't supply an observed finish. Keep the keys of
    /// replies so a recovered snapshot can still replace a preview.
    pub(super) fn end(&mut self, run_tag: u64, out: &mut Effects) {
        self.items.retain_mut(|item| {
            // A completion after a gap must be able to create an
            // undated orphan. It cannot finish the cancelled row.
            if !item.closed && item.kind.is_tool() {
                item.cancel_tool(run_tag, out);
                return false;
            }
            // Open plans and summaries keep their row IDs. A viewer
            // can have seen revisions beyond the last checkpoint for
            // those rows too. Answers use the shared counter below.
            if !item.closed && matches!(item.kind, Kind::Plan | Kind::Reasoning) {
                item.revision = item.revision.saturating_add(1 << 32);
            }
            true
        });
        // Like ACP, skip numbers that uncheckpointed output could have
        // used before the gap. A new process has a new run tag as well.
        self.next = self.next.saturating_add(1 << 32);
        self.answers.revision = self.answers.revision.saturating_add(1 << 32);
    }

    /// A replacement can reclaim this item's previous share. The whole
    /// table stays within one budget even for many interleaved commands.
    fn room_for(&self, key: &str) -> usize {
        MAX_OUTPUT
            - self
                .items
                .iter()
                .filter(|i| i.key != key)
                .map(Item::retained_bytes)
                .sum::<usize>()
    }

    /// Consume one notification for the selected thread. Returning false
    /// leaves it to another part of the driver (including unknown-method
    /// reporting). Raw reasoning and cumulative diffs are deliberate skips.
    pub(super) fn notification(
        &mut self,
        run_tag: u64,
        method: &str,
        params: &Value,
        out: &mut Effects,
    ) -> bool {
        match method {
            "turn/plan/updated" => self.update_plan(&params["plan"], out),
            "turn/diff/updated"
            | "item/reasoning/textDelta"
            | "item/reasoning/summaryPartAdded"
            | "turn/moderationMetadata"
            | "rawResponseItem/completed" => {}
            "item/autoApprovalReview/started" => out.notice(
                NoticeKind::Info,
                "Codex started an automatic review.".into(),
            ),
            "item/autoApprovalReview/completed" => {
                let status = params["review"]["status"].as_str().unwrap_or("unknown");
                out.notice(
                    NoticeKind::Info,
                    format!("Codex automatic review finished ({}).", clamp_label(status)),
                );
            }
            "item/started" | "item/completed" => {
                if params["item"]["type"] == "userMessage" {
                    return true;
                }
                let Some(turn) = params["turnId"].as_str().filter(|s| !s.is_empty()) else {
                    return false;
                };
                self.snapshot(
                    run_tag,
                    turn,
                    &params["item"],
                    method == "item/completed",
                    out,
                );
            }
            "item/agentMessage/delta"
            | "item/plan/delta"
            | "item/reasoning/summaryTextDelta"
            | "item/commandExecution/outputDelta"
            | "item/commandExecution/terminalInteraction"
            | "item/fileChange/outputDelta"
            | "item/fileChange/patchUpdated"
            | "item/mcpToolCall/progress" => {
                let (Some(turn), Some(id)) = (params["turnId"].as_str(), params["itemId"].as_str())
                else {
                    return false;
                };
                let key = key(turn, id);
                let room = self.room_for(&key);
                // Never let a delta alone reopen a completed, evicted
                // or withheld item. Completion still works on its own.
                if let Some(item) = self.items.iter_mut().find(|i| i.key == key && !i.closed) {
                    item.delta(run_tag, method, params, room, &mut self.answers, out);
                }
            }
            _ => return false,
        }
        true
    }

    /// A structured checklist replaces the entire previous one. Prose
    /// from a plan item is ordinary streamed text, never step evidence.
    fn update_plan(&mut self, plan: &Value, out: &mut Effects) {
        let Some(steps) = plan.as_array() else { return };
        self.plan = steps
            .iter()
            .take(MAX_KEPT_LIST)
            .filter_map(|step| {
                Some(PlanEntry {
                    content: clamp_label(step["step"].as_str()?),
                    status: match step["status"].as_str()? {
                        "pending" => PlanStatus::Pending,
                        "inProgress" => PlanStatus::InProgress,
                        "completed" => PlanStatus::Completed,
                        _ => return None,
                    },
                })
            })
            .collect();
        out.event(Event::PlanUpdated {
            entries: self.plan.clone(),
        });
    }

    /// Apply a live snapshot or a recovered thread item. History callers
    /// supply undated effects and skip user messages already accounted for
    /// in the prompt ledger. Repeated starts preserve a tool's first time.
    pub(super) fn snapshot(
        &mut self,
        run_tag: u64,
        turn: &str,
        item: &Value,
        done: bool,
        out: &mut Effects,
    ) {
        let Some(id) = item["id"].as_str().filter(|s| !s.is_empty()) else {
            return;
        };
        let kind = match item["type"].as_str() {
            Some("agentMessage") => Kind::Answer,
            Some("reasoning") => Kind::Reasoning,
            Some("plan") => Kind::Plan,
            Some("userMessage") => Kind::User,
            Some("commandExecution") => Kind::Command,
            Some("fileChange") => Kind::File,
            Some("mcpToolCall") => Kind::Mcp,
            Some(
                "dynamicToolCall"
                | "webSearch"
                | "imageView"
                | "imageGeneration"
                | "collabAgentToolCall"
                | "subAgentActivity"
                | "contextCompaction"
                | "sleep"
                | "enteredReviewMode"
                | "exitedReviewMode"
                | "hookPrompt",
            ) => Kind::Tool,
            Some("functionCallOutput") => return,
            _ => {
                if !self.unknown_item {
                    self.unknown_item = true;
                    out.notice(
                        NoticeKind::Info,
                        "Codex sent an item this version of Farhelm doesn't display.".into(),
                    );
                }
                return;
            }
        };
        let key = key(turn, id);
        // A second completion can restrict even an evicted answer.
        // Check before reading text or questions or admitting a new
        // item. Dropping the preview also cuts off late deltas.
        if kind == Kind::Answer {
            if !displayable(item) {
                self.answers.withhold(run_tag, key, out);
                self.items.retain(|i| {
                    i.kind != Kind::Answer
                        || (!self.answers.saturated && !self.answers.withheld.contains(&i.key))
                });
                return;
            }
            if self.answers.saturated || self.answers.withheld.contains(&key) {
                return;
            }
        }
        let room = self.room_for(&key);
        let mut previous = self.items.iter().position(|i| i.key == key);
        // A new tool start can reuse an ended tool's ID. The stream
        // must still get a new row with an independent duration.
        if !done
            && kind.is_tool()
            && let Some(index) = previous
            && self.items[index].closed
            && self.items[index].kind.is_tool()
        {
            self.items.remove(index);
            previous = None;
        }
        let new = previous.is_none();
        let state = if let Some(index) = previous {
            &mut self.items[index]
        } else {
            if self.items.len() == MAX_ITEMS {
                let index = self.items.iter().position(|i| i.closed).unwrap_or(0);
                if let Some(mut old) = self.items.remove(index)
                    && !old.closed
                {
                    old.cancel_tool(run_tag, out);
                    if old.kind == Kind::Answer && old.revision != 0 {
                        old.text(run_tag, String::new(), true, &mut self.answers, out);
                    }
                    out.notice(
                        NoticeKind::Warning,
                        "Codex has too many open items. Farhelm stopped tracking the oldest one."
                            .into(),
                    );
                }
            }
            self.items.push_back(Item {
                key,
                number: self.next,
                kind,
                revision: 0,
                parts: 0,
                preview_cut: false,
                closed: false,
                started_at_ms: if done { None } else { out.event_time },
                command: String::new(),
                output_cut: false,
                output: String::new(),
            });
            self.next += 1;
            self.items.back_mut().expect("just inserted")
        };
        if kind != state.kind {
            return;
        }
        if state.closed {
            return;
        }
        match kind {
            Kind::Answer | Kind::Plan => {
                let mut text = item["text"].as_str().unwrap_or_default().to_owned();
                if let Some(questions) = item["questions"].as_array() {
                    for question in questions {
                        if let Some(title) = question["title"].as_str() {
                            text.push_str("\n\n");
                            text.push_str(title);
                            if let Some(options) = question["options"].as_array() {
                                for option in options.iter().filter_map(Value::as_str) {
                                    text.push_str("\n- ");
                                    text.push_str(option);
                                }
                            }
                        }
                    }
                }
                if state.revision == 0 || state.preview_cut || text != state.output {
                    state.preview(&text, room, true);
                    state.text(run_tag, text, true, &mut self.answers, out);
                }
            }
            Kind::Reasoning => state.summary(run_tag, &item["summary"], out),
            Kind::User => {
                if new {
                    user_message(item, out);
                }
            }
            Kind::Command | Kind::File | Kind::Mcp | Kind::Tool => {
                state.tool(run_tag, item, new, done, room, out)
            }
        }
        state.closed = done;
        if done {
            state.command = String::new();
            state.output_cut = false;
            state.output = String::new();
        }
    }
}

/// The display directive belongs to the whole answer. A future directive
/// we don't understand mustn't turn a withheld answer back into visible
/// text. Older items may have no moderation metadata at all.
pub(super) fn displayable(item: &Value) -> bool {
    let moderation = &item["moderation"];
    let display = &moderation["display"];
    moderation.is_null()
        || (display.is_null() && moderation["moderated"] == false)
        || (display["mode"] == "show" && display["version"] == 1)
}

/// Only used for unmatched messages during history recovery. Paths from
/// history are descriptive text. They prove neither a session upload nor
/// the origin of a recording, and a remote URL can contain the image itself.
fn user_message(item: &Value, out: &mut Effects) {
    let Some(parts) = item["content"].as_array() else {
        return;
    };
    let text = parts
        .iter()
        .filter_map(|part| match part["type"].as_str()? {
            "text" => part["text"].as_str(),
            "localImage" | "localAudio" => part["path"].as_str(),
            "image" => Some("[image]"),
            "audio" => Some("[audio]"),
            "skill" | "mention" => part["name"].as_str(),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    if !text.is_empty() {
        out.event(Event::UserPrompt {
            synthetic: false,
            text,
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        });
    }
}

impl Kind {
    /// Only calls get a synthetic finish when the protocol stream ends.
    fn is_tool(self) -> bool {
        matches!(self, Self::Command | Self::File | Self::Mcp | Self::Tool)
    }
}

impl Item {
    /// A long command competes for the same checkpoint space as
    /// output tails and the previews of replies still streaming.
    fn retained_bytes(&self) -> usize {
        self.command.len() + self.output.len()
    }

    /// Plans and summaries keep their revision for the life of the row.
    fn revision(&mut self) -> u64 {
        self.revision += REVISION_STEP;
        self.revision
    }

    /// Keep only a complete preview. For a longer answer the runtime
    /// can still compare the full snapshot against retained appends.
    fn preview(&mut self, text: &str, room: usize, replace: bool) {
        if replace {
            self.output = String::new();
            self.preview_cut = false;
        }
        if self.output.len() + text.len() > room {
            self.output = String::new();
            self.preview_cut = true;
        } else if !self.preview_cut {
            self.output.push_str(text);
        }
    }

    /// An empty start has no display position until the first delta. An
    /// empty replacement of visible text withdraws the entire old row.
    fn text(
        &mut self,
        run_tag: u64,
        text: String,
        replace: bool,
        answers: &mut Answers,
        out: &mut Effects,
    ) {
        if text.is_empty() && (!replace || self.revision == 0) {
            return;
        }
        if self.kind == Kind::Answer {
            answers.emit(run_tag, &self.key, text, replace, out);
            self.revision = answers.revision;
            return;
        }
        out.event(Event::AssistantTextDelta {
            item_id: format!("i{run_tag:016x}-{}", self.number),
            revision: self.revision(),
            replace,
            text,
            observed_at_ms: out.event_time,
        });
    }

    /// Each summary index is its own stream. Codex can interleave them,
    /// and a final snapshot can have fewer summaries than the preview.
    fn thought(&mut self, run_tag: u64, index: u64, text: &str, replace: bool, out: &mut Effects) {
        if index >= u64::from(u64::BITS) {
            return;
        }
        let bit = 1_u64 << index;
        if text.is_empty() {
            if !replace || self.parts & bit == 0 {
                return;
            }
            self.parts &= !bit;
        } else {
            if !replace && self.parts & bit == 0 {
                out.first_append = Some(out.events.len());
            }
            self.parts |= bit;
        }
        out.event(Event::ThoughtDelta {
            item_id: format!("i{run_tag:016x}-{}-{index}", self.number),
            revision: self.revision(),
            replace,
            text: text.into(),
        });
    }

    /// Visit empty slots too. An index omitted from the full summary
    /// withdraws what a viewer may have seen for it while streaming.
    fn summary(&mut self, run_tag: u64, summary: &Value, out: &mut Effects) {
        let Some(parts) = summary.as_array() else {
            return;
        };
        for index in 0..u64::BITS {
            let text = parts
                .get(index as usize)
                .and_then(Value::as_str)
                .unwrap_or_default();
            self.thought(run_tag, u64::from(index), text, true, out);
        }
        if parts.len() > u64::BITS as usize {
            out.notice(
                NoticeKind::Info,
                "Only the first 64 reasoning summaries are shown.".into(),
            );
        }
    }

    /// Match the kind as well as the ID. A plan or tool delta must never
    /// become part of an answer, even with a faulty sender.
    fn delta(
        &mut self,
        run_tag: u64,
        method: &str,
        params: &Value,
        room: usize,
        answers: &mut Answers,
        out: &mut Effects,
    ) {
        let delta = params["delta"].as_str().unwrap_or_default();
        match (self.kind, method) {
            (Kind::Answer, "item/agentMessage/delta") | (Kind::Plan, "item/plan/delta") => {
                // A gap can advance the revision even before any text
                // arrived. A cut preview, unlike an empty one, has a prefix.
                if !delta.is_empty() && self.output.is_empty() && !self.preview_cut {
                    out.first_append = Some(out.events.len());
                }
                self.preview(delta, room, false);
                self.text(run_tag, delta.into(), false, answers, out);
            }
            (Kind::Reasoning, "item/reasoning/summaryTextDelta") => {
                if let Some(index) = params["summaryIndex"].as_u64() {
                    self.thought(run_tag, index, delta, false, out);
                }
            }
            _ => self.tool_delta(run_tag, method, params, room, out),
        }
    }

    /// A synthetic cancellation is never evidence of when a command
    /// finished, or even that the underlying process stopped.
    fn cancel_tool(&mut self, run_tag: u64, out: &mut Effects) {
        if !self.closed && self.kind.is_tool() {
            out.event(Event::ToolCallFinished {
                id: self.call_id(run_tag),
                outcome: ToolOutcome::Cancelled,
                finished_at_ms: None,
                exit_code: None,
                body: None,
                diff_totals: None,
                omitted_parts: 0,
            });
            self.closed = true;
            self.output = String::new();
        }
    }
}

/// Decode a whole file action before the drawer fits it to the wire.
/// Approval code needs the same operation and paths, and must refuse
/// rather than dropping even one unrepresentable change.
pub(super) fn patches(changes: &Value, status: PatchStatus) -> Option<Vec<ToolBody>> {
    changes
        .as_array()?
        .iter()
        .map(|change| {
            let kind = &change["kind"];
            let kind = match kind["type"].as_str()? {
                "add" => PatchKind::Add,
                "delete" => PatchKind::Delete,
                "update" => PatchKind::Update {
                    move_path: match kind.get("move_path")? {
                        Value::Null => None,
                        path => Some(wire_path(path.as_str()?)?),
                    },
                },
                _ => return None,
            };
            Some(ToolBody::Patch {
                path: wire_path(change["path"].as_str()?)?,
                kind,
                patch: change["diff"].as_str()?.into(),
                status,
                truncated: false,
            })
        })
        .collect()
}
