//! Root tool calls. A user message can carry results for several
//! calls. Only the tool ID joins them, never the order or the text.
//! These rows are for display. A permission decision needs its own
//! complete input even when the transcript still has the call.

use super::{Effects, INVALID, NoticeKind, valid};
use crate::direct_agent::transcript::{clamp_label, fit_body, wire_path};
use farhelm_proto::direct_agent::{
    DirectAgentOutput as Event, PatchKind, PatchStatus, ToolBody, ToolDiffTotals, ToolKind,
    ToolLocation, ToolOutcome,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};

const LIMIT: usize = 256;

/// How many tools one request can move to the background. Claude rarely
/// runs more at once. The limit keeps the request small.
pub(super) const MAX_MOVED: usize = 16;

/// A structured result can describe an edit that differs from the
/// input. Never reconstruct the file or fall back to the request.
/// Only the adapter saw the whole patch if it cut the result to fit.
fn file_change(change: &Value, status: PatchStatus) -> Option<(ToolBody, Option<ToolDiffTotals>)> {
    let path = wire_path(change["path"].as_str()?)?;
    let patch = change["patch"].as_str()?.to_owned();
    let kind = if change["create"].as_bool()? {
        PatchKind::Add
    } else {
        PatchKind::Update { move_path: None }
    };
    let truncated = change["truncated"].as_bool()?;
    let totals = if truncated {
        Some(ToolDiffTotals {
            added: change["added"].as_u64()?,
            removed: change["removed"].as_u64()?,
        })
    } else {
        None
    };
    Some((
        ToolBody::Patch {
            path,
            kind,
            patch,
            status,
            truncated,
        },
        totals,
    ))
}

/// Keep only what a later result needs. The command, paths and
/// output live in the transcript and can age out independently.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    sdk: String,
    /// An early approval can reserve the ID before the assistant
    /// message arrives. Only that message creates a transcript row
    /// and gives a fallback something to retract.
    owner: Option<String>,
    number: u64,
    name: String,
    /// Only a receipt from this root call establishes which task
    /// can finish it. Child calls can have the same tool use ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    task: Option<Receipt>,
}

/// Once two receipts disagree, a replay of either can't resolve
/// the ambiguity. Keep displaying the call until it ends otherwise.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Receipt {
    Task(String),
    Conflicting,
}

impl Call {
    /// A child can name an unrelated root tool. Only keep a pending
    /// match if that tool can actually return a task ID.
    fn accepts_receipt(&self) -> bool {
        self.owner.is_some() && matches!(self.name.as_str(), "Bash" | "Monitor" | "Agent" | "Task")
    }

    /// A receipt means that the work is in the background already.
    fn can_move(&self) -> bool {
        self.owner.is_some()
            && self.task.is_none()
            && matches!(self.name.as_str(), "Bash" | "Agent" | "Task")
    }

    /// A saved row can outlive this process and several later
    /// launches. Keep the run tag even when the SDK ID looks unique.
    fn id(&self, run: u64) -> String {
        call_id(run, self.number)
    }

    /// Losing track of a call doesn't tell us when the work ended.
    fn retire(self, run: u64, out: &mut Effects) {
        if self.owner.is_none() {
            return;
        }
        out.event(Event::ToolCallFinished {
            id: self.id(run),
            outcome: ToolOutcome::Cancelled,
            finished_at_ms: None,
            exit_code: None,
            body: None,
            diff_totals: None,
            omitted_parts: 0,
        });
    }
}

fn call_id(run: u64, number: u64) -> String {
    format!("c{run:016x}-{number}")
}

/// Claude may reuse an ID after a call finishes. Keep the run
/// counter even with nothing open, and remember recent result
/// envelopes so a replay can't finish the new call.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Tools {
    pub(super) last: u64,
    open: VecDeque<Call>,
    results: VecDeque<String>,
}

impl Tools {
    /// Charge the actual link against the approval budget before
    /// committing a reservation. A request alone can't evict a call.
    pub(super) fn approval_id(&self, run: u64, sdk: &str, name: &str) -> Option<String> {
        if let Some(call) = self.open.iter().find(|c| c.sdk == sdk) {
            return (call.name == name).then(|| call.id(run));
        }
        if self.open.len() == LIMIT {
            return None;
        }
        Some(call_id(run, self.last.checked_add(1)?))
    }

    /// Admission and reservation share one driver step. No start can
    /// consume the number between the budget check and this call.
    pub(super) fn commit_approval(
        &mut self,
        run: u64,
        sdk: &str,
        name: &str,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        self.reserve(run, sdk, name, out).map(|_| ())
    }

    /// Compare the minted ID. A replacement in the same assistant
    /// message can already have taken the previous call's SDK ID.
    pub(super) fn contains_id(&self, run: u64, id: &str) -> bool {
        let Some(number) = id.rsplit_once('-').and_then(|(_, n)| n.parse::<u64>().ok()) else {
            return false;
        };
        self.open
            .iter()
            .any(|c| c.number == number && c.id(run) == id)
    }

    /// A restored question must still belong to the built-in tool.
    /// A link to another open call can't establish that.
    pub(super) fn is_question(&self, run: u64, id: &str) -> bool {
        self.open
            .iter()
            .any(|c| c.name == "AskUserQuestion" && c.id(run) == id)
    }

    /// The calls Claude may be waiting for that can go on in the background:
    /// commands and subagents it hasn't already moved there. The newest come
    /// first, since an old one that never got a result is no longer running.
    pub(super) fn movable(&self) -> Vec<&str> {
        self.open
            .iter()
            .rev()
            .filter(|call| call.can_move())
            .take(MAX_MOVED)
            .map(|call| call.sdk.as_str())
            .collect()
    }

    /// Whether this is a call that [`Self::movable`] could name.
    pub(super) fn can_move(&self, sdk: &str) -> bool {
        self.open.iter().any(|c| c.sdk == sdk && c.can_move())
    }

    /// Only started work can outlive the root turn. A withdrawal
    /// alone may still be followed by the original assistant block.
    pub(super) fn forget_unstarted(&mut self) {
        self.open.retain(|c| c.owner.is_some());
    }

    /// Preserve the original format 15 fixtures until the first call.
    /// An empty list alone doesn't mean the counter is disposable.
    pub(super) fn is_empty(&self) -> bool {
        self.last == 0 && self.results.is_empty()
    }

    /// Both ends of the join must be unique on adoption. The oldest
    /// call comes first so eviction has the same result after a restart.
    pub(super) fn validate(&self) -> Result<(), &'static str> {
        let mut ids = HashSet::new();
        let mut previous = 0;
        if self.open.len() > LIMIT
            || self.results.len() > LIMIT
            || self.results.iter().any(|id| !valid(id))
        {
            return Err(INVALID);
        }
        for c in &self.open {
            if !valid(&c.sdk)
                || c.owner.as_deref().is_some_and(|id| !valid(id))
                || !valid(&c.name)
                || c.task.as_ref().is_some_and(|receipt| {
                    matches!(receipt, Receipt::Task(s) if !valid(s)) || !c.accepts_receipt()
                })
                || !ids.insert(&c.sdk)
                || c.number <= previous
                || c.number > self.last
            {
                return Err(INVALID);
            }
            previous = c.number;
        }
        Ok(())
    }

    /// The Query has already checked the session and excluded children.
    /// Partial input JSON and progress never establish a call.
    pub(super) fn observe(
        &mut self,
        run: u64,
        e: &Value,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        // A fallback has no blocks. Retire its calls before processing
        // any replacement, which can reuse the same tool IDs.
        let withdrawn = match e["type"].as_str() {
            Some("assistant") => e["supersedes"].as_array(),
            Some("system") if e["subtype"] == "model_refusal_fallback" => {
                e["retracted_message_uuids"].as_array()
            }
            _ => None,
        };
        if let Some(ids) = withdrawn {
            let ids: HashSet<_> = ids.iter().filter_map(Value::as_str).collect();
            for i in (0..self.open.len()).rev() {
                if self.open[i]
                    .owner
                    .as_deref()
                    .is_some_and(|id| ids.contains(id))
                {
                    self.open.remove(i).expect("in range").retire(run, out);
                }
            }
        }
        let Some(blocks) = e["blocks"].as_array() else {
            return Ok(());
        };
        if e["type"] == "assistant" && e["error"].is_null() {
            for b in blocks.iter().filter(|b| b["type"] == "tool_use") {
                self.start(run, e["uuid"].as_str().ok_or(INVALID)?, b, out)?;
            }
        } else if e["type"] == "user" && blocks.iter().any(|b| b["type"] == "tool_result") {
            if let Some(uuid) = e["uuid"].as_str() {
                if !valid(uuid) {
                    return Err(INVALID);
                }
                if self.results.iter().any(|id| id == uuid) {
                    return Ok(());
                }
                if self.results.len() == LIMIT {
                    self.results.pop_front();
                }
                self.results.push_back(uuid.into());
            }
            // The SDK supplies one set of flags for the whole message.
            let results = blocks.iter().filter(|b| b["type"] == "tool_result");
            let multiple = results.clone().nth(1).is_some();
            for b in results {
                self.result(run, b, multiple, out)?;
            }
        }
        Ok(())
    }

    /// A repeated start can't reset the clock or change the tool
    /// whose result fields we expect.
    fn start(
        &mut self,
        run: u64,
        owner: &str,
        b: &Value,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if !valid(owner) {
            return Err(INVALID);
        }
        let sdk = b["id"].as_str().filter(|s| valid(s)).ok_or(INVALID)?;
        let name = b["name"].as_str().filter(|s| valid(s)).ok_or(INVALID)?;
        let call = self.reserve(run, sdk, name, out)?;
        if call.owner.is_some() {
            return Ok(());
        }
        call.owner = Some(owner.into());
        let input = &b["input"];
        let (kind, detail) = match name {
            "Bash" => (ToolKind::Execute, "command"),
            "Read" => (ToolKind::Read, "file_path"),
            "Edit" | "Write" => (ToolKind::Edit, "file_path"),
            "Glob" | "Grep" => (ToolKind::Search, "pattern"),
            "WebSearch" => (ToolKind::Search, "query"),
            "WebFetch" => (ToolKind::Fetch, "url"),
            _ => (ToolKind::Other, ""),
        };
        let value = input[detail]
            .as_str()
            .filter(|s| !s.is_empty() && !detail.is_empty());
        let title = if b["omitted"] == true {
            format!("{name} (input omitted)")
        } else {
            clamp_label(value.unwrap_or(name))
        };
        let mut locations = vec![];
        if detail == "file_path"
            && let Some(path) = value.and_then(wire_path)
        {
            locations.push(ToolLocation { path, line: None });
        }
        out.event(Event::ToolCallStarted {
            id: call.id(run),
            started_at_ms: out.event_time,
            kind,
            title,
            locations,
            body: vec![],
            diff_totals: None,
            omitted_parts: 0,
        });
        Ok(())
    }

    /// Either a complete start or a permission request can be the
    /// first reference to a root call (R-5B6V2). They share the same
    /// retention limit even if the other half never arrives.
    fn reserve(
        &mut self,
        run: u64,
        sdk: &str,
        name: &str,
        out: &mut Effects,
    ) -> Result<&mut Call, &'static str> {
        if let Some(i) = self.open.iter().position(|c| c.sdk == sdk) {
            let call = &mut self.open[i];
            return if call.name == name {
                Ok(call)
            } else {
                Err(INVALID)
            };
        }
        self.last = self.last.checked_add(1).ok_or(INVALID)?;
        if self.open.len() == LIMIT {
            self.open.pop_front().unwrap().retire(run, out);
            out.notice(
                NoticeKind::Warning,
                "Farhelm lost track of an earlier Claude tool call. It may still be running."
                    .into(),
            );
        }
        self.open.push_back(Call {
            sdk: sdk.into(),
            owner: None,
            number: self.last,
            name: name.into(),
            task: None,
        });
        Ok(self.open.back_mut().expect("just inserted"))
    }

    /// A task launch can return before the work finishes. Only
    /// interpret the SDK's flags for tools that define them. An MCP
    /// server can return an object with the same field names.
    fn result(
        &mut self,
        run: u64,
        b: &Value,
        multiple: bool,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        let sdk = b["tool_use_id"]
            .as_str()
            .filter(|s| valid(s))
            .ok_or(INVALID)?;
        let Some(index) = self.open.iter().position(|c| c.sdk == sdk) else {
            return Ok(());
        };
        let c = &self.open[index];
        // If the result comes first, release the ID without
        // publishing a finish for a nonexistent row.
        if c.owner.is_none() {
            self.open.remove(index);
            return Ok(());
        }
        let failed = match b.get("is_error") {
            None => false,
            Some(v) => v.as_bool().ok_or(INVALID)?,
        };
        let interrupted = c.name == "Bash" && b["interrupted"] == true;
        // The adapter sees the structured result but only the open
        // call tells us whether it came from the Agent tool.
        let delegation = matches!(c.name.as_str(), "Agent" | "Task");
        let report = &b["agent_report"];
        let pending = match c.name.as_str() {
            // BashOutput always has an interrupted flag. Without it
            // we can't tell a foreground result from a launch receipt.
            "Bash" => multiple || b["background"] == true || !b["interrupted"].is_boolean(),
            "WebFetch" | "WebSearch" => multiple || b["detached"] == true,
            "Edit" | "Write" => multiple || b["staged"] == true,
            "Monitor" => true,
            "Agent" | "Task" => {
                multiple
                    || b["async_launched"] == true
                    || !report["agent_id"].as_str().is_some_and(valid)
            }
            _ => false,
        };
        let id = c.id(run);
        let mut parts = vec![];
        if failed || !delegation || !pending {
            let output = if delegation && !failed { report } else { b };
            if let Some(text) = output["content"].as_str().filter(|s| !s.is_empty()) {
                // Only a finished Bash call supplies command output here.
                // Keep pending receipts and other tools' text intact, even
                // when they look like progress updates (R-TVR0D).
                let text = if c.name == "Bash" && (!pending || failed) {
                    crate::direct_agent::ansi::output(text)
                } else {
                    text.into()
                };
                parts.push(ToolBody::Text { text });
            }
            if output["truncated"] == true || output["omitted"] == true {
                parts.push(ToolBody::Text {
                    text: "[some tool output omitted]".into(),
                });
            }
        }
        let mut whole_patch = None;
        if !multiple
            && matches!(c.name.as_str(), "Edit" | "Write")
            && (!failed || b.get("file_change").is_some())
        {
            let status = if failed {
                PatchStatus::Failed
            } else if pending {
                PatchStatus::Proposed
            } else {
                PatchStatus::Applied
            };
            // A plugin can strip the patch even on success. A failed
            // call normally has just an error and no change to show.
            if let Some((patch, totals)) = file_change(&b["file_change"], status) {
                parts.push(patch);
                whole_patch = totals;
            } else {
                parts.push(ToolBody::Text {
                    text: "[file changes unavailable]".into(),
                });
            }
        }
        let (body, diff_totals, omitted_parts) = fit_body(parts);
        // There is at most one patch. Counting its excerpt would
        // lose changes beyond the adapter's own cut.
        let diff_totals = whole_patch.or(diff_totals);
        if pending && !failed {
            if !multiple {
                let key = match c.name.as_str() {
                    "Bash" if b["background"] == true => &b["background_task_id"],
                    "Monitor" => &b["task_id"],
                    "Agent" | "Task" if b["async_launched"] == true => &b["async_agent_id"],
                    "Agent" | "Task" => &b["task_id"],
                    _ => &Value::Null,
                };
                if let Some(task) = key.as_str().filter(|s| valid(s)) {
                    match &c.task {
                        None => self.open[index].task = Some(Receipt::Task(task.into())),
                        Some(Receipt::Task(old)) if old != task => {
                            self.open[index].task = Some(Receipt::Conflicting);
                        }
                        _ => {}
                    }
                }
            }
            if !body.is_empty() {
                out.event(Event::ToolCallUpdated {
                    id,
                    title: None,
                    locations: None,
                    body: Some(body),
                    diff_totals,
                    omitted_parts,
                });
            }
            return Ok(());
        }
        self.open.remove(index);
        let outcome = if interrupted {
            ToolOutcome::Cancelled
        } else if failed {
            ToolOutcome::Failed
        } else {
            ToolOutcome::Completed
        };
        out.event(Event::ToolCallFinished {
            id,
            finished_at_ms: out.event_time,
            outcome,
            // BashOutput has a prose interpretation, no numeric status.
            exit_code: None,
            body: Some(body),
            diff_totals,
            omitted_parts,
        });
        Ok(())
    }

    /// Capture the local identity before an SDK tool ID can be reused.
    pub(super) fn notified_call(&self, event: &Value) -> Option<u64> {
        let sdk = event["tool_use_id"].as_str()?;
        self.open
            .iter()
            .find(|c| c.sdk == sdk && c.accepts_receipt())
            .map(|c| c.number)
    }

    /// Keep either half of an outstanding match through task eviction.
    /// An unrelated notification can share the tool ID until the receipt
    /// narrows it down to one task.
    pub(super) fn needs_task(&self, id: &str, call: Option<u64>) -> bool {
        self.open.iter().any(|c| match &c.task {
            Some(Receipt::Task(task)) => task == id,
            Some(Receipt::Conflicting) => false,
            None => Some(c.number) == call,
        })
    }

    /// The receipt and notification can arrive in either order.
    /// Keep any earlier output and the notification's observation time.
    pub(super) fn settle(&mut self, run: u64, tasks: &super::tasks::Tasks, out: &mut Effects) {
        self.open.retain(|c| {
            let Some(Receipt::Task(id)) = &c.task else {
                return true;
            };
            let Some((outcome, finished_at_ms)) = tasks.outcome(id, c.number) else {
                return true;
            };
            out.event(Event::ToolCallFinished {
                id: c.id(run),
                outcome,
                finished_at_ms,
                exit_code: None,
                body: None,
                diff_totals: None,
                omitted_parts: 0,
            });
            false
        });
    }

    /// A turn can finish before a background call. Loss of the
    /// Query itself ends all observations, even between turns.
    pub(super) fn end(&mut self, run: u64, out: &mut Effects) {
        for c in self.open.drain(..) {
            c.retire(run, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A request can precede its assistant block across adoption.
    /// Only the block starts the row, and a later request for the
    /// same running call must still point to that row.
    #[farhelm_testtrace::test]
    fn early_request_keeps_the_call_id() {
        let mut tools = Tools::default();
        let mut out = Effects::observed(10);
        let id = tools.reserve(7, "sdk", "Write", &mut out).unwrap().id(7);
        assert_ne!(id, "sdk");
        assert!(out.events.is_empty());
        let mut tools: Tools =
            serde_json::from_value(serde_json::to_value(tools).unwrap()).unwrap();
        tools.validate().unwrap();
        assert!(tools.reserve(7, "sdk", "Read", &mut out).is_err());
        let block = json!({"id":"sdk","name":"Write","input":{"file_path":"/work/a"}});
        for owner in ["first", "duplicate"] {
            tools.start(7, owner, &block, &mut out).unwrap();
        }
        assert_eq!(
            tools.reserve(7, "sdk", "Write", &mut out).unwrap().id(7),
            id
        );
        assert_eq!(tools.open[0].owner.as_deref(), Some("first"));
        assert!(
            matches!(out.events.as_slice(), [Event::ToolCallStarted { id: row, .. }] if row == &id)
        );
    }

    /// Neither task evidence nor a result can create a row in
    /// place of a missing start. After a result the same SDK ID
    /// names a new call, even if the first call never appeared.
    #[farhelm_testtrace::test]
    fn unstarted_call_has_no_transcript() {
        let mut tools = Tools::default();
        let mut out = Effects::default();
        let first = tools.reserve(1, "sdk", "Bash", &mut out).unwrap().id(1);
        let result = json!({"tool_use_id":"sdk","is_error":true});
        assert_eq!(tools.notified_call(&result), None);
        tools.result(1, &result, false, &mut out).unwrap();
        let next = tools.reserve(1, "sdk", "Write", &mut out).unwrap().id(1);
        assert_ne!(first, next);
        tools.end(1, &mut out);
        assert!(tools.open.is_empty() && out.events.is_empty());
    }

    /// A staged write never claims the file changed. Only the
    /// matching file tool gets a patch, and even a short excerpt
    /// retains the counts from before the adapter's cut.
    #[farhelm_testtrace::test]
    fn edit_results_keep_their_status_and_counts() {
        for (name, staged, failed, status) in [
            ("Write", true, false, Some(PatchStatus::Proposed)),
            ("Edit", false, false, Some(PatchStatus::Applied)),
            ("Edit", false, true, Some(PatchStatus::Failed)),
            ("mcp__server__Edit", false, false, None),
        ] {
            let mut tools = Tools::default();
            let mut out = Effects::default();
            tools
                .start(1, "a", &json!({"id":"e","name":name}), &mut out)
                .unwrap();
            tools
                .result(
                    1,
                    &json!({"tool_use_id":"e","staged":staged,"is_error":failed,
                "file_change":{"path":"/a","create":name=="Write","patch":"excerpt",
                "truncated":true,"added":12,"removed":0}}),
                    false,
                    &mut out,
                )
                .unwrap();
            let (body, totals) = match out.events.last().unwrap() {
                Event::ToolCallUpdated {
                    body: Some(body),
                    diff_totals,
                    ..
                } if staged => (body, diff_totals),
                Event::ToolCallFinished {
                    body: Some(body),
                    diff_totals,
                    ..
                } if !staged => (body, diff_totals),
                event => panic!("unexpected edit event {event:?}"),
            };
            assert_eq!(tools.open.len(), usize::from(staged));
            if let Some(expected) = status {
                assert_eq!(
                    *totals,
                    Some(ToolDiffTotals {
                        added: 12,
                        removed: 0
                    })
                );
                assert!(
                    matches!(body.as_slice(), [ToolBody::Patch { path, kind, patch, status, truncated:true }]
                    if *status == expected && path == "/a" && patch == "excerpt"
                        && matches!(kind, PatchKind::Add) == (name == "Write"))
                );
            } else {
                assert!(body.is_empty() && totals.is_none());
            }
        }
    }

    /// Report missing previews after a plugin rewrite. Neither a
    /// plain error nor an ambiguous result claims a file changed.
    #[farhelm_testtrace::test]
    fn unavailable_edit_preview() {
        let mut tools = Tools::default();
        let mut out = Effects::default();
        let patch = json!({"path":"/a","create":true,"patch":"new","truncated":false});
        for (id, extra) in [
            ("missing", json!({})),
            ("omitted", json!({"file_change":{"omitted":true}})),
            ("failed", json!({"is_error":true})),
            ("multiple", json!({"file_change":patch})),
            ("whole", json!({"file_change":patch})),
        ] {
            tools
                .start(1, "a", &json!({"id":id,"name":"Write"}), &mut out)
                .unwrap();
            let mut result = extra;
            result["tool_use_id"] = json!(id);
            tools
                .result(1, &result, id == "multiple", &mut out)
                .unwrap();
            if id == "multiple" {
                assert!(matches!(
                    out.events.last(),
                    Some(Event::ToolCallStarted { .. })
                ));
                continue;
            }
            let Some(Event::ToolCallFinished {
                body: Some(body),
                diff_totals: None,
                ..
            }) = out.events.last()
            else {
                panic!("expected a finish without totals for {id}");
            };
            match id {
                "whole" => assert!(matches!(
                    body.as_slice(),
                    [ToolBody::Patch {
                        truncated: false,
                        ..
                    }]
                )),
                "failed" => assert!(body.is_empty()),
                _ => assert!(
                    matches!(body.as_slice(), [ToolBody::Text { text }] if text == "[file changes unavailable]")
                ),
            }
        }
    }

    /// Ambiguous receipts affect one display row. Repeating the
    /// first receipt mustn't make it trustworthy again.
    #[farhelm_testtrace::test]
    fn conflicting_receipts_stay_unlinked() {
        let mut tools = Tools::default();
        let mut out = Effects::default();
        tools
            .start(1, "owner", &json!({"name":"Read","id":"read"}), &mut out)
            .unwrap();
        assert_eq!(tools.notified_call(&json!({"tool_use_id":"read"})), None);
        tools
            .start(1, "owner", &json!({"name":"Monitor","id":"tool"}), &mut out)
            .unwrap();
        for id in ["one", "two", "one"] {
            tools
                .result(
                    1,
                    &json!({"tool_use_id":"tool","task_id":id}),
                    false,
                    &mut out,
                )
                .unwrap();
        }
        assert!(matches!(tools.open[1].task, Some(Receipt::Conflicting)));
        tools.validate().unwrap();
    }

    /// A replay under a recycled ID mustn't end a later call. Keep
    /// the SDK's error flag even when the text looks like success.
    #[farhelm_testtrace::test]
    fn reused_call_after_adoption() {
        let mut tools = Tools::default();
        let mut out = Effects::observed(5);
        let start = json!({"id":"x","name":"Read","input":{"file_path":"/a"}});
        tools.start(1, "a", &start, &mut out).unwrap();
        tools.start(1, "a", &start, &mut out).unwrap();
        let result = json!({"type":"user","uuid":"one","blocks":[{
            "type":"tool_result","tool_use_id":"x","content":"success","is_error":true
        }]});
        tools.observe(1, &result, &mut out).unwrap();
        tools.start(1, "b", &start, &mut out).unwrap();
        let mut tools: Tools =
            serde_json::from_value(serde_json::to_value(tools).unwrap()).unwrap();
        tools.validate().unwrap();
        tools.observe(1, &result, &mut out).unwrap();
        tools.end(1, &mut out);
        assert!(matches!(out.events.as_slice(), [
            Event::ToolCallStarted { id: first, started_at_ms: Some(5), locations, .. },
            Event::ToolCallFinished { id: failed, outcome: ToolOutcome::Failed, finished_at_ms: Some(5), .. },
            Event::ToolCallStarted { id: next, .. },
            Event::ToolCallFinished { id: retired, outcome: ToolOutcome::Cancelled, finished_at_ms: None, .. },
        ] if first == failed && next == retired && first != next && locations[0].path == "/a"));
    }

    /// A terminal repaint can hide earlier text. Only strip it from
    /// finished command output, never a pending receipt or a lookalike tool.
    #[farhelm_testtrace::test]
    fn only_finished_bash_output_repaints() {
        let raw = "old\r\x1b[32mnew\x1b[0m";
        for (name, background, expected) in [
            ("Bash", false, "new"),
            ("Bash", true, raw),
            ("mcp__server__run", false, raw),
        ] {
            let mut tools = Tools::default();
            let mut out = Effects::default();
            tools
                .start(1, "a", &json!({"id":name,"name":name}), &mut out)
                .unwrap();
            tools
                .result(
                    1,
                    &json!({"tool_use_id":name,"background":background,
                "interrupted":false,"content":raw,"truncated":true}),
                    false,
                    &mut out,
                )
                .unwrap();
            let parts = match out.events.last().unwrap() {
                Event::ToolCallUpdated {
                    body: Some(parts), ..
                } if background => parts,
                Event::ToolCallFinished {
                    body: Some(parts), ..
                } if !background => parts,
                _ => panic!("unexpected result for {name}, background={background}"),
            };
            assert!(
                matches!(parts.as_slice(), [ToolBody::Text { text }, ToolBody::Text { text: note }]
                if text == expected && note.contains("omitted"))
            );
        }
    }

    /// An MCP server can return the same flags as Bash. Only Bash
    /// stays open here. A string that looks like a status isn't one.
    #[farhelm_testtrace::test]
    fn background_flags_belong_to_the_tool() {
        let mut tools = Tools::default();
        let mut out = Effects::default();
        for name in ["Bash", "mcp__server__run"] {
            tools
                .start(1, "a", &json!({"id":name,"name":name}), &mut out)
                .unwrap();
            tools
                .result(
                    1,
                    &json!({"tool_use_id":name,"background":true,
                "interrupted":true,"content":"exit 8","truncated":true}),
                    false,
                    &mut out,
                )
                .unwrap();
        }
        assert_eq!(tools.open.len(), 1);
        assert_eq!(tools.open[0].name, "Bash");
        assert!(matches!(out.events.as_slice(), [
            Event::ToolCallStarted { .. }, Event::ToolCallUpdated { .. },
            Event::ToolCallStarted { .. }, Event::ToolCallFinished {
                outcome: ToolOutcome::Completed, exit_code: None, body: Some(parts), ..
            }
        ] if matches!(parts.as_slice(), [ToolBody::Text { text }, ToolBody::Text { text: note }]
            if text == "exit 8" && note.contains("omitted"))));
    }

    /// Only the foreground delegation gets the structured report.
    /// A tool returning the same fields keeps its ordinary result,
    /// and the async launch remains open for a later notification.
    #[farhelm_testtrace::test]
    fn foreground_agent_report() {
        let mut tools = Tools::default();
        let mut out = Effects::observed(5);
        for name in ["Agent", "mcp__server__run", "Task"] {
            tools
                .start(1, "a", &json!({"id":name,"name":name}), &mut out)
                .unwrap();
            let mut result = json!({"tool_use_id":name,"content":"ordinary"});
            if name == "Task" {
                result["async_launched"] = json!(true);
            } else {
                result["agent_report"] =
                    json!({"agent_id":"child","content":"report","truncated":true});
            }
            tools.result(1, &result, false, &mut out).unwrap();
        }
        assert_eq!(tools.open.len(), 1);
        assert_eq!(tools.open[0].name, "Task");
        assert!(matches!(out.events.as_slice(), [
            Event::ToolCallStarted { .. },
            Event::ToolCallFinished { outcome: ToolOutcome::Completed, body: Some(agent), .. },
            Event::ToolCallStarted { .. },
            Event::ToolCallFinished { body: Some(other), .. },
            Event::ToolCallStarted { .. }
        ] if matches!(agent.as_slice(), [ToolBody::Text { text }, ToolBody::Text { text: note }]
            if text == "report" && note.contains("omitted"))
            && matches!(other.as_slice(), [ToolBody::Text { text }] if text == "ordinary")));
    }

    /// A receipt alone doesn't finish a delegation. Once the SDK
    /// confirms completion, missing text after a plugin rewrite
    /// must neither keep it running nor expose the ordinary trailer.
    #[farhelm_testtrace::test]
    fn agent_completion_without_text() {
        let mut tools = Tools::default();
        let mut out = Effects::observed(5);
        tools
            .start(1, "a", &json!({"id":"x","name":"Agent"}), &mut out)
            .unwrap();
        let mut result = json!({"tool_use_id":"x","content":"receipt"});
        tools.result(1, &result, false, &mut out).unwrap();
        assert_eq!(tools.open.len(), 1);
        assert!(matches!(
            out.events.as_slice(),
            [Event::ToolCallStarted { .. }]
        ));
        result["agent_report"] = json!({"agent_id":"child","omitted":true});
        tools.result(1, &result, false, &mut out).unwrap();
        assert!(tools.open.is_empty());
        assert!(matches!(out.events.last(), Some(Event::ToolCallFinished {
            outcome: ToolOutcome::Completed, body: Some(parts), ..
        }) if matches!(parts.as_slice(), [ToolBody::Text { text }] if text == "[some tool output omitted]")));
    }

    /// An explicit launch and a result without attributable flags
    /// both leave the outcome open. A refusal has a definite outcome
    /// and its explanation belongs on the failed call.
    #[farhelm_testtrace::test]
    fn ambiguous_results_and_refused_agent() {
        let mut tools = Tools::default();
        let mut out = Effects::observed(5);
        for name in ["Monitor", "Bash", "Write", "WebFetch", "Agent"] {
            tools
                .start(1, "a", &json!({"id":name,"name":name}), &mut out)
                .unwrap();
        }
        for name in ["Monitor", "Bash"] {
            tools
                .observe(
                    1,
                    &json!({"type":"user","blocks":[
                        {"type":"tool_result","tool_use_id":name,"content":"receipt"}
                    ]}),
                    &mut out,
                )
                .unwrap();
        }
        tools
            .observe(
                1,
                &json!({"type":"user","blocks":[
                    {"type":"tool_result","tool_use_id":"Write"},
                    {"type":"tool_result","tool_use_id":"WebFetch"},
                    {"type":"tool_result","tool_use_id":"Agent","is_error":true,"content":"refused"}
                ]}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tools.open.len(), 4);
        assert!(matches!(out.events.last(), Some(Event::ToolCallFinished {
            outcome: ToolOutcome::Failed, body: Some(parts), ..
        }) if matches!(parts.as_slice(), [ToolBody::Text { text }] if text == "refused")));
    }

    /// The same withdrawal can arrive twice. Even with tool ID
    /// reuse, neither carrier should retire the replacement.
    #[farhelm_testtrace::test]
    fn withdraw_open_calls_by_message() {
        let mut tools = Tools::default();
        let mut out = Effects::observed(5);
        for (uuid, id) in [("a", "x"), ("b", "y")] {
            tools
                .start(1, uuid, &json!({"id":id,"name":"Read"}), &mut out)
                .unwrap();
        }
        let mut tools: Tools =
            serde_json::from_value(serde_json::to_value(tools).unwrap()).unwrap();
        tools
            .observe(
                1,
                &json!({"type":"assistant","uuid":"c","supersedes":["a"],
            "blocks":[{"type":"tool_use","id":"x","name":"Read"}]}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tools.open[0].owner.as_deref(), Some("b"));
        assert_eq!(tools.open[1].owner.as_deref(), Some("c"));
        tools
            .observe(
                1,
                &json!({"type":"system","subtype":"model_refusal_fallback",
            "retracted_message_uuids":["a","b"]}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tools.open.len(), 1);
        assert_eq!(tools.open[0].owner.as_deref(), Some("c"));
        assert!(matches!(out.events.as_slice(), [
            Event::ToolCallStarted { id: a, .. }, Event::ToolCallStarted { id: b, .. },
            Event::ToolCallFinished { id: x, finished_at_ms: None, .. },
            Event::ToolCallStarted { id: c, .. },
            Event::ToolCallFinished { id: y, finished_at_ms: None, .. },
        ] if a == x && b == y && a != c));
    }

    /// Even with all calls running, retention stays bounded. A
    /// damaged checkpoint mustn't let a result pick between two rows.
    #[farhelm_testtrace::test]
    fn bounded_open_tools() {
        let mut tools = Tools::default();
        let mut out = Effects::observed(42);
        for i in 0..=LIMIT {
            tools
                .start(1, "a", &json!({"id":i.to_string(),"name":"Read"}), &mut out)
                .unwrap();
        }
        assert_eq!(tools.open.len(), LIMIT);
        assert_eq!(tools.open[0].number, 2);
        assert!(matches!(
            &out.events[LIMIT],
            Event::ToolCallFinished {
                outcome: ToolOutcome::Cancelled,
                finished_at_ms: None,
                ..
            }
        ));
        assert!(matches!(
            &out.events[LIMIT + 1],
            Event::Notice {
                kind: NoticeKind::Warning,
                ..
            }
        ));
        for i in 0..=LIMIT {
            tools
                .observe(
                    1,
                    &json!({"type":"user","uuid":i.to_string(),"blocks":[
                        {"type":"tool_result","tool_use_id":"unknown"}
                    ]}),
                    &mut out,
                )
                .unwrap();
        }
        assert_eq!(tools.results.len(), LIMIT);
        assert_eq!(tools.results[0], "1");
        tools.validate().unwrap();
        tools.open[0].owner = Some("a".repeat(257));
        assert!(tools.validate().is_err());
        tools.open[0].owner = Some("a".into());
        tools.open[0].sdk = tools.open[1].sdk.clone();
        assert!(tools.validate().is_err());
    }
}
