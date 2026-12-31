//! Claude reports both individual task changes and a complete list of
//! background tasks. A list says nothing about the foreground. Neither
//! signal settles the root turn. A notification can finish a tool
//! call only when its receipt independently identifies the task.

use super::{Effects, INVALID, NoticeKind, valid};
use super::{requests::Requests, tools::Tools};
use crate::direct_agent::transcript::clamp_text;
use farhelm_proto::direct_agent::{
    DIRECT_AGENT_SUBAGENT_ROWS, DirectAgentOutput, Subagent, SubagentState, Subagents, ToolOutcome,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};

const LIMIT: usize = 256;
const LABEL: usize = 256;

/// One Query's observations, retained across supervisor adoption.
/// A new Claude process starts with no background membership.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Tasks {
    last: u64,
    /// Keep settled entries while space permits. A delayed start or
    /// progress event mustn't resurrect a run we've already seen end.
    entries: VecDeque<Task>,
    /// Replaying a membership list can remove work started since
    /// that list, even when every task has an unambiguous run ID.
    recent: VecDeque<String>,
    incomplete: bool,
}

/// The viewer key stays with a task. The clock and status belong
/// only to its newest run, including when it resumes after a pause.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    key: u64,
    id: String,
    run: Option<String>,
    /// Zero for the original run. Claude orders runs by ID but doesn't
    /// supply the next ID to callbacks that overtake their start.
    resumes: u64,
    /// Only needed after a resume. Claude can still be delivering
    /// the original notification while the new run makes progress.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    original: Option<String>,
    agent: bool,
    ambient: bool,
    background: bool,
    state: State,
    started: Option<u64>,
    role: Option<String>,
    description: Option<String>,
    /// A background membership list can repeat the assignment long
    /// after the last progress report. Keep the two independent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    progress: Option<String>,
    /// The notification may arrive before the tool's launch receipt.
    /// Tie it to the local call number while the SDK ID still names
    /// that call. A later call can reuse the SDK ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    finish: Option<Finish>,
}

/// The original notification has its own outcome and timestamp.
/// Neither can be recovered from the latest task status.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Finish {
    call: u64,
    outcome: ToolOutcome,
    at: Option<u64>,
}

/// Removal only says that a task left the background list. The
/// process may still report a foreground transition or an outcome.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum State {
    Unknown,
    Running,
    Paused,
    Removed,
    Completed,
    Failed,
    Interrupted,
}

impl State {
    /// Paused tasks can resume and won't necessarily send another
    /// start. Keep them ahead of historical rows on eviction.
    fn settled(&self) -> bool {
        matches!(
            self,
            Self::Removed | Self::Completed | Self::Failed | Self::Interrupted
        )
    }
}

impl Task {
    /// Only call for the original run. An orphan notification
    /// describes cleanup by a different process.
    fn record_notification(&mut self, kind: &str, e: &Value, at: Option<u64>, tools: &Tools) {
        if kind != "task_notification" || !e["reason"].is_null() || self.finish.is_some() {
            return;
        }
        let Some(call) = tools.notified_call(e) else {
            return;
        };
        let outcome = match e["status"].as_str() {
            Some("completed") => ToolOutcome::Completed,
            Some("failed") => ToolOutcome::Failed,
            Some("stopped") => ToolOutcome::Cancelled,
            _ => return,
        };
        self.finish = Some(Finish { call, at, outcome });
    }

    /// An update can precede the start. Until it carries activity
    /// evidence, neither a clock nor a running count is justified.
    fn new(key: u64, id: &str, run: Option<&str>) -> Self {
        Self {
            key,
            id: id.into(),
            run: run.map(str::to_owned),
            resumes: 0,
            original: None,
            agent: false,
            ambient: false,
            background: false,
            state: State::Unknown,
            started: None,
            role: None,
            description: None,
            progress: None,
            finish: None,
        }
    }

    /// Only a progress report describes recent activity. The last
    /// tool may have finished, and the assignment may still be ahead.
    fn progress_line(&self, e: &Value) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(n) = e["tool_uses"].as_u64() {
            parts.push(if n == 1 {
                "1 tool call".to_owned()
            } else {
                format!("{n} tool calls")
            });
        }
        if let Some(name) = e["last_tool_name"].as_str().filter(|s| !s.is_empty()) {
            parts.push(format!("Last tool: {name}"));
        }
        if let Some(text) = e["description"].as_str().filter(|s| !s.is_empty())
            && self.description.as_deref() != Some(text)
        {
            parts.push(text.to_owned());
        }
        if let Some(summary) = e["summary"].as_str().filter(|s| !s.is_empty())
            && e["description"].as_str() != Some(summary)
        {
            parts.push(summary.to_owned());
        }
        (!parts.is_empty()).then(|| clamp_text(&parts.join(" · "), LABEL))
    }

    /// A late start can fill in the label after the task has already
    /// moved to the background. Its launch flags are then historical.
    fn merge(&mut self, kind: &str, e: &Value, now: Option<u64>) {
        let level = kind == "background_tasks_changed";
        let start = kind == "task_started";
        if let Some(name) = e["task_type"].as_str() {
            self.agent = name == "local_agent";
        }
        if let Some(role) = e["subagent_type"].as_str() {
            self.role = Some(clamp_text(role, LABEL));
        }
        // A progress report has its own description. It can describe
        // one step of the work, even when the assignment hasn't changed.
        if kind != "task_progress"
            && let Some(text) = e["description"].as_str()
            && (!start || self.description.is_none())
        {
            self.description = Some(clamp_text(text, LABEL));
        }
        if level {
            self.background = true;
            self.ambient = e["ambient"] == true;
        } else if !start || self.state == State::Unknown {
            if let Some(value) = e["ambient"].as_bool() {
                self.ambient = value;
            }
            if let Some(value) = e["is_backgrounded"].as_bool() {
                self.background = value;
            }
        }
        // Claude reports the pause before it drops the task from the
        // list. A sibling's update can still include the paused task.
        let status = e["status"].as_str();
        let foreground = kind == "task_updated" && e["is_backgrounded"] == false;
        match self.state {
            State::Completed | State::Failed | State::Interrupted => return,
            State::Paused if status.is_none() => return,
            State::Removed if !level && status.is_none() && !foreground => return,
            _ => {}
        }
        let first = matches!(self.state, State::Unknown | State::Paused | State::Removed);
        self.state = match status {
            Some("completed") => State::Completed,
            Some("failed") => State::Failed,
            Some("stopped" | "killed") => State::Interrupted,
            Some("paused") => State::Paused,
            Some("running" | "pending") => State::Running,
            Some(_) => State::Unknown,
            None if level
                || kind == "task_progress"
                || (start && self.state == State::Unknown)
                || (self.state == State::Removed && foreground) =>
            {
                State::Running
            }
            None => return,
        };
        // A replay has no observation time. A later heartbeat mustn't
        // give that same interval a fresh clock.
        if first && self.state == State::Running {
            self.started = now;
        }
        if kind == "task_progress" && self.state == State::Running {
            self.progress = self.progress_line(e);
        }
    }
}

impl Tasks {
    /// A request after a terminal outcome can precede the new start,
    /// including after orphan cleanup. Removal from the background
    /// list alone can mean the same run moved to the foreground.
    pub(super) fn request_run(&self, agent: &str) -> Result<u64, &'static str> {
        let Some(t) = self.entries.iter().find(|t| t.id == agent) else {
            return Ok(0);
        };
        match t.state {
            State::Completed | State::Failed | State::Interrupted => {
                t.resumes.checked_add(1).ok_or(INVALID)
            }
            _ => Ok(t.resumes),
        }
    }

    /// Omit untouched state so old format 15 fixtures keep their shape.
    pub(super) fn is_empty(&self) -> bool {
        self.last == 0 && self.recent.is_empty() && !self.incomplete
    }

    /// Reject aliases before a journal entry can settle the wrong task.
    pub(super) fn validate(&self, last_call: u64) -> Result<(), &'static str> {
        let mut seen = HashSet::new();
        let mut previous = 0;
        if self.entries.len() > LIMIT
            || self.recent.len() > LIMIT
            || self.recent.iter().any(|id| !valid(id))
        {
            return Err(INVALID);
        }
        for t in &self.entries {
            if !valid(&t.id)
                || !seen.insert(&t.id)
                || t.key <= previous
                || t.key > self.last
                || t.run.as_ref().is_some_and(|s| !valid(s))
                || t.resumes != 0 && t.run.is_none()
                || t.original.as_ref().is_some_and(|s| {
                    t.resumes == 0
                        || !valid(s)
                        || !t
                            .run
                            .as_ref()
                            .is_some_and(|r| s.encode_utf16().lt(r.encode_utf16()))
                })
                || t.finish
                    .as_ref()
                    .is_some_and(|f| f.call == 0 || f.call > last_call)
                || [&t.role, &t.description, &t.progress]
                    .into_iter()
                    .flatten()
                    .any(|s| s.len() > LABEL)
            {
                return Err(INVALID);
            }
            previous = t.key;
        }
        Ok(())
    }

    /// The SDK orders run IDs as strings within one task. Use UTF-16
    /// ordering to agree with JavaScript even for non-ASCII identifiers.
    fn merge(
        &mut self,
        kind: &str,
        e: &Value,
        now: Option<u64>,
        tools: &Tools,
        requests: &Requests,
    ) -> Result<(), &'static str> {
        let id = e["task_id"].as_str().filter(|s| valid(s)).ok_or(INVALID)?;
        let run = match &e["run_id"] {
            Value::Null => None,
            Value::String(s) if valid(s) => Some(s.as_str()),
            _ => return Err(INVALID),
        };
        let t = if let Some(t) = self.entries.iter_mut().find(|t| t.id == id) {
            let new_run = match (t.run.as_deref(), run) {
                (Some(old), Some(new)) if old != new => {
                    if old.encode_utf16().gt(new.encode_utf16()) {
                        if t.original.as_deref() == Some(new) {
                            t.record_notification(kind, e, now, tools);
                        }
                        return Ok(());
                    }
                    true
                }
                (Some(_), None) if t.resumes != 0 => {
                    self.incomplete = true;
                    return Ok(());
                }
                // A resumed process can close an orphan before it
                // registers a new run for the same task.
                (None, Some(_)) if t.state.settled() => true,
                (None, Some(new)) => {
                    t.run = Some(new.into());
                    false
                }
                _ => false,
            };
            if new_run {
                *t = Task {
                    agent: t.agent,
                    role: t.role.take(),
                    resumes: t.resumes.checked_add(1).ok_or(INVALID)?,
                    original: if t.resumes != 0 {
                        t.original.take()
                    } else {
                        t.run.take()
                    },
                    finish: t.finish.take(),
                    ..Task::new(t.key, id, run)
                };
            }
            t
        } else {
            if self.entries.len() == LIMIT {
                if let Some(i) = self.entries.iter().position(|t| {
                    t.state.settled()
                        && !requests.tracks(&t.id)
                        && !tools.needs_task(&t.id, t.finish.as_ref().map(|f| f.call))
                }) {
                    self.entries.remove(i);
                } else {
                    self.incomplete = true;
                    return Ok(());
                }
            }
            self.last = self.last.checked_add(1).ok_or(INVALID)?;
            self.entries.push_back(Task::new(self.last, id, run));
            self.entries.back_mut().unwrap()
        };
        t.merge(kind, e, now);
        if t.resumes == 0 {
            t.record_notification(kind, e, now, tools);
        }
        Ok(())
    }

    /// A status patch or removal alone doesn't tell us that the SDK
    /// delivered a result for this specific tool use.
    pub(super) fn outcome(&self, id: &str, call: u64) -> Option<(ToolOutcome, Option<u64>)> {
        let t = self.entries.iter().find(|t| t.id == id)?;
        let finish = t.finish.as_ref().filter(|f| f.call == call)?;
        Some((finish.outcome, finish.at))
    }

    #[cfg(test)]
    fn observe(&mut self, e: &Value, out: &mut Effects) -> Result<(), &'static str> {
        self.observe_with_tools(e, &Tools::default(), &Requests::default(), out)
    }

    /// Replace only background membership. A paused task also leaves
    /// the list, but its later running patch still belongs to it.
    pub(super) fn observe_with_tools(
        &mut self,
        e: &Value,
        tools: &Tools,
        requests: &Requests,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        let Some(
            kind @ ("task_started"
            | "task_updated"
            | "task_notification"
            | "task_progress"
            | "background_tasks_changed"),
        ) = e["subtype"].as_str()
        else {
            return Ok(());
        };
        if let Some(uuid) = e.get("uuid") {
            let id = uuid.as_str().filter(|s| valid(s)).ok_or(INVALID)?;
            if self.recent.iter().any(|v| v == id) {
                return Ok(());
            }
            if self.recent.len() == LIMIT {
                self.recent.pop_front();
            }
            self.recent.push_back(id.into());
        }
        let was_incomplete = self.incomplete;
        let before = self.project(requests);
        if kind == "background_tasks_changed" {
            let rows = e["tasks"].as_array().ok_or(INVALID)?;
            let ids: HashSet<_> = rows
                .iter()
                .filter_map(|row| row["task_id"].as_str())
                .collect();
            for t in &mut self.entries {
                if t.background
                    && !ids.contains(t.id.as_str())
                    && matches!(t.state, State::Running | State::Unknown)
                {
                    t.state = State::Removed;
                }
            }
            for row in rows {
                self.merge(kind, row, out.event_time, tools, requests)?;
            }
        } else {
            self.merge(kind, e, out.event_time, tools, requests)?;
        }
        if !was_incomplete && self.incomplete {
            out.notice(
                NoticeKind::Warning,
                "Farhelm lost track of some Claude tasks. Use Stop to end all work.".into(),
            );
        }
        self.publish(before, requests, out);
        Ok(())
    }

    /// The Query can still be running after the supervisor loses
    /// protocol continuity. None of its earlier counts are current.
    pub(super) fn lost(&mut self, requests: &Requests, out: &mut Effects) {
        let before = self.project(requests);
        self.entries.clear();
        self.incomplete = true;
        self.publish(before, requests, out);
    }

    /// Once the host reports exit there's no remaining activity.
    pub(super) fn end(&mut self, requests: &Requests, out: &mut Effects) {
        let before = self.project(requests);
        *self = Self::default();
        self.publish(before, requests, out);
    }

    /// Live viewers see the same projection as a new attachment.
    pub(super) fn publish(&self, before: Subagents, requests: &Requests, out: &mut Effects) {
        let after = self.project(requests);
        if after != before {
            out.event(DirectAgentOutput::SubagentsUpdated(after));
        }
    }

    /// Task-only fixtures have no permission callbacks. Driver tests
    /// that exercise both sources use the full viewer snapshot.
    #[cfg(test)]
    pub(super) fn snapshot(&self) -> Subagents {
        self.project(&Requests::default())
    }

    /// A shell command contributes to activity without getting an
    /// agent row. Row overflow is independent of tracking overflow.
    /// A wait changes the count and pin priority without overwriting
    /// the task's own state or restarting its clock.
    pub(super) fn project(&self, requests: &Requests) -> Subagents {
        let mut view = Subagents {
            incomplete: self.incomplete,
            ..Default::default()
        };
        let mut pins = Vec::new();
        for t in self.entries.iter().filter(|t| !t.ambient) {
            let state = match t.state {
                State::Running if t.agent && requests.waiting(&t.id, t.resumes) => {
                    SubagentState::Waiting
                }
                State::Running => {
                    if t.agent || t.background {
                        view.background_count += 1;
                    }
                    SubagentState::Running
                }
                State::Failed => SubagentState::Failed,
                State::Interrupted => SubagentState::Interrupted,
                State::Unknown => {
                    view.incomplete = true;
                    SubagentState::Unknown
                }
                _ => continue,
            };
            if t.agent {
                pins.push((t, state));
            }
        }
        view.overflow = pins.len().saturating_sub(DIRECT_AGENT_SUBAGENT_ROWS) as u32;
        pins.sort_by_key(|(_, state)| match state {
            SubagentState::Waiting => 0,
            SubagentState::Failed => 1,
            SubagentState::Running => 2,
            _ => 3,
        });
        pins.truncate(DIRECT_AGENT_SUBAGENT_ROWS);
        pins.sort_by_key(|(t, _)| t.key);
        view.rows = pins
            .into_iter()
            .map(|(t, state)| Subagent {
                key: t.key,
                label: t
                    .role
                    .clone()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Agent".into()),
                assignment: match (
                    t.progress
                        .as_ref()
                        .filter(|_| state == SubagentState::Running),
                    t.description.as_ref().filter(|s| !s.is_empty()),
                ) {
                    // A narrow row cuts off the right end. Keep the
                    // assignment visible when two agents share a role.
                    (Some(progress), Some(task)) => Some(format!("{task} · {progress}")),
                    (progress, task) => progress.or(task).cloned(),
                },
                state,
                started_at_ms: t.started,
            })
            .collect();
        view
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Keep the original receipt through eviction pressure. A resumed
    /// agent can reuse the link, but only run 1 can finish this call.
    #[farhelm_testtrace::test]
    fn task_links_are_run_scoped() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(10);
        let mut tools = Tools::default();
        tools
            .observe(
                1,
                &json!({"type":"assistant","uuid":"root","blocks":[
            {"type":"tool_use","name":"Agent","id":"tool"}]}),
                &mut out,
            )
            .unwrap();
        tools.observe(1, &json!({"type":"user","blocks":[
            {"type":"tool_result","tool_use_id":"tool","async_launched":true,"async_agent_id":"a"}]}), &mut out).unwrap();
        tasks
            .observe_with_tools(
                &json!({"subtype":"task_notification","task_id":"a",
            "tool_use_id":"tool","status":"stopped","reason":"worker_restart","run_id":"1"}),
                &tools,
                &Requests::default(),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.outcome("a", 1), None);
        for i in 0..LIMIT {
            tasks
                .observe_with_tools(
                    &json!({"subtype":"task_updated","task_id":i.to_string(),
                "status":"completed"}),
                    &tools,
                    &Requests::default(),
                    &mut out,
                )
                .unwrap();
        }
        assert_eq!(tasks.entries.len(), LIMIT);
        // The patch below could recreate the entry if we evicted it.
        assert!(
            tasks
                .entries
                .iter()
                .any(|t| t.id == "a" && t.run.as_deref() == Some("1"))
        );
        for (kind, run, status) in [
            ("task_updated", "1", "completed"),
            ("task_started", "2", "running"),
            ("task_notification", "0", "completed"),
            ("task_notification", "2", "failed"),
        ] {
            tasks
                .observe_with_tools(
                    &json!({"subtype":kind,"task_id":"a","run_id":run,"status":status,"tool_use_id":"tool"}),
                    &tools,
                    &Requests::default(),
                    &mut out,
                )
                .unwrap();
            assert_eq!(tasks.outcome("a", 1), None);
        }
        tasks
            .observe_with_tools(
                &json!({"subtype":"task_notification","task_id":"a","run_id":"1","tool_use_id":"tool","status":"completed"}),
                &tools,
                &Requests::default(),
                &mut out,
            )
            .unwrap();
        assert_eq!(
            tasks.outcome("a", 1),
            Some((ToolOutcome::Completed, Some(10)))
        );
        assert_eq!(tasks.outcome("a", 2), None);
    }

    /// A snapshot can precede a start. Neither that start nor the
    /// next snapshot gets to erase an unrelated foreground worker.
    #[farhelm_testtrace::test]
    fn background_is_a_level() {
        let mut tasks = Tasks::default();
        let mut out = Effects::default();
        let level = json!({"subtype":"background_tasks_changed","tasks":[
            {"task_id":"b","run_id":"1","task_type":"local_agent","subagent_type":"reader","description":"review"},
            {"task_id":"shell","task_type":"local_bash"},
            {"task_id":"watch","task_type":"local_agent","ambient":true}
        ]});
        tasks.observe(&level, &mut out).unwrap();
        let first = tasks.snapshot();
        assert_eq!(first.background_count, 2);
        assert_eq!(first.rows.len(), 1);
        assert_eq!(first.rows[0].label, "reader");
        assert_eq!(first.rows[0].assignment.as_deref(), Some("review"));
        let mut out = Effects::observed(40);
        tasks.observe(&json!({"subtype":"task_started","task_id":"b","run_id":"1","is_backgrounded":false}), &mut out).unwrap();
        assert_eq!(first, tasks.snapshot());
        assert!(out.events.is_empty());
        tasks
            .observe(
                &json!({"subtype":"task_started","task_id":"a","task_type":"local_agent"}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot().background_count, 3);
        tasks
            .observe(
                &json!({"subtype":"background_tasks_changed","tasks":[]}),
                &mut out,
            )
            .unwrap();
        let only = tasks.snapshot();
        assert_eq!(only.background_count, 1);
        assert_eq!(only.rows.len(), 1);
        assert_eq!(only.rows[0].started_at_ms, Some(40));
        assert_ne!(only.rows[0].key, first.rows[0].key);
    }

    /// The resume scan can close an orphan that this process never
    /// registered. Its first registered run must still protect Restart.
    #[farhelm_testtrace::test]
    fn registered_after_orphan() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(10);
        tasks
            .observe(
                &json!({"subtype":"task_notification","task_id":"a","task_type":"local_agent",
            "status":"stopped","reason":"unfinished_at_resume"}),
                &mut out,
            )
            .unwrap();
        let old = tasks.snapshot();
        assert_eq!(old.rows[0].state, SubagentState::Interrupted);
        let mut tasks: Tasks =
            serde_json::from_value(serde_json::to_value(tasks).unwrap()).unwrap();
        tasks.validate(0).unwrap();
        tasks
            .observe(
                &json!({"subtype":"task_started","task_id":"a","run_id":"1",
            "subagent_type":"reader"}),
                &mut Effects::observed(20),
            )
            .unwrap();
        let new = tasks.snapshot();
        assert_eq!(new.background_count, 1);
        assert_eq!(new.rows[0].key, old.rows[0].key);
        assert_eq!(new.rows[0].started_at_ms, Some(20));
        tasks
            .observe(
                &json!({"subtype":"task_updated","task_id":"a","run_id":"2",
            "status":"running"}),
                &mut Effects::observed(30),
            )
            .unwrap();
        assert_eq!(tasks.snapshot().rows[0].label, "reader");
        assert_eq!(tasks.snapshot().rows[0].started_at_ms, Some(30));
    }

    /// Pause and removal arrive separately. Neither the intervening
    /// list nor a duplicate pause may hide a later foreground resume.
    #[farhelm_testtrace::test]
    fn pause_before_removal() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(1);
        let list = json!({"subtype":"background_tasks_changed","tasks":[
            {"task_id":"a","task_type":"local_agent"}
        ]});
        let empty = json!({"subtype":"background_tasks_changed","tasks":[],"uuid":"empty"});
        let pause =
            json!({"subtype":"task_updated","task_id":"a","status":"paused","uuid":"pause"});
        tasks.observe(&list, &mut out).unwrap();
        assert_eq!(tasks.snapshot().background_count, 1);
        tasks.observe(&pause, &mut out).unwrap();
        tasks.observe(&list, &mut out).unwrap();
        assert_eq!(tasks.snapshot(), Subagents::default());
        tasks.observe(&empty, &mut out).unwrap();
        tasks
            .observe(
                &json!({"subtype":"task_updated","task_id":"a","status":"running",
            "is_backgrounded":false}),
                &mut Effects::observed(2),
            )
            .unwrap();
        tasks.observe(&pause, &mut out).unwrap();
        assert_eq!(tasks.snapshot().rows[0].started_at_ms, Some(2));
        tasks
            .observe(
                &json!({"subtype":"task_updated","task_id":"a","is_backgrounded":true}),
                &mut out,
            )
            .unwrap();
        tasks.observe(&empty, &mut out).unwrap();
        assert_eq!(tasks.snapshot().background_count, 1);
        tasks
            .observe(
                &json!({"subtype":"background_tasks_changed","tasks":[]}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot().background_count, 0);
        tasks
            .observe(
                &json!({"subtype":"task_updated","task_id":"a","status":"running"}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot().background_count, 1);
        tasks
            .observe(
                &json!({"subtype":"background_tasks_changed","tasks":[]}),
                &mut out,
            )
            .unwrap();
        tasks
            .observe(
                &json!({"subtype":"task_notification","task_id":"a","status":"failed"}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot().rows[0].state, SubagentState::Failed);
    }

    /// Pending background commands count as work, even without a
    /// child row. A changed ambient flag replaces the previous value.
    #[farhelm_testtrace::test]
    fn pending_background_work() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(1);
        tasks
            .observe(
                &json!({"subtype":"task_started","task_id":"s","task_type":"local_bash",
            "is_backgrounded":false}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot().background_count, 0);
        tasks
            .observe(
                &json!({"subtype":"task_updated","task_id":"s","status":"pending",
            "is_backgrounded":true}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot().background_count, 1);
        assert!(!tasks.snapshot().incomplete);
        for ambient in [true, false] {
            tasks
                .observe(
                    &json!({"subtype":"background_tasks_changed",
                "tasks":[{"task_id":"s","task_type":"local_bash","ambient":ambient}]}),
                    &mut out,
                )
                .unwrap();
            assert_eq!(tasks.snapshot().background_count, u32::from(!ambient));
            assert!(tasks.snapshot().rows.is_empty());
        }
    }

    /// Progress can be the only clue to what a child is doing. Keep it
    /// visible when the start description is empty.
    #[farhelm_testtrace::test]
    fn progress_without_an_assignment() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(10);
        let start = json!({"subtype":"task_started","task_id":"a","run_id":"1",
            "task_type":"local_agent","description":""});
        tasks.observe(&start, &mut out).unwrap();
        assert_eq!(tasks.snapshot().rows[0].assignment, None);

        let progress = json!({"subtype":"task_progress","task_id":"a","run_id":"1",
            "description":"Checking links","tool_uses":1,"duration_ms":10});
        let mut out = Effects::observed(20);
        tasks.observe(&progress, &mut out).unwrap();
        let view = tasks.snapshot();
        assert_eq!(
            view.rows[0].assignment.as_deref(),
            Some("1 tool call · Checking links")
        );
        assert!(
            matches!(out.events.last(), Some(DirectAgentOutput::SubagentsUpdated(v)) if *v == view)
        );
    }

    /// The last reported tool isn't necessarily still running. Keep
    /// its attribution through adoption, but never across a new run.
    #[farhelm_testtrace::test]
    fn progress_belongs_to_one_run() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(10);
        let mut start = json!({"subtype":"task_started","task_id":"a","run_id":"1",
            "task_type":"local_agent","description":"review"});
        tasks.observe(&start, &mut out).unwrap();
        let mut progress = json!({"subtype":"task_progress","task_id":"a","run_id":"1",
            "tool_uses":1,"last_tool_name":"Read","description":"Reading guide","summary":"Checking docs"});
        let mut out = Effects::observed(20);
        tasks.observe(&progress, &mut out).unwrap();
        let view = tasks.snapshot();
        assert_eq!(
            view.rows[0].assignment.as_deref(),
            Some("review · 1 tool call · Last tool: Read · Reading guide · Checking docs")
        );
        assert_eq!(view.rows[0].started_at_ms, Some(10));
        assert!(
            matches!(out.events.last(), Some(DirectAgentOutput::SubagentsUpdated(v)) if *v == view)
        );
        let mut tasks: Tasks =
            serde_json::from_value(serde_json::to_value(tasks).unwrap()).unwrap();
        tasks.validate(0).unwrap();
        tasks
            .observe(
                &json!({"subtype":"task_updated","task_id":"a","run_id":"1",
            "is_backgrounded":true}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot(), view);
        tasks
            .observe(
                &json!({"subtype":"background_tasks_changed","tasks":[
                    {"task_id":"a","run_id":"1","task_type":"local_agent","description":"review"}
                ]}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot(), view);
        progress["tool_uses"] = json!(2);
        progress["description"] = json!("review");
        progress["summary"] = json!("🌲".repeat(LABEL));
        tasks.observe(&progress, &mut out).unwrap();
        let cut = tasks.snapshot();
        let detail = cut.rows[0].assignment.as_deref().unwrap();
        assert!(detail.starts_with("review · 2 tool calls · Last tool: Read · 🌲"));
        assert!(detail.ends_with("bytes cut]"));
        tasks.validate(0).unwrap();
        start["run_id"] = json!("2");
        tasks.observe(&start, &mut out).unwrap();
        tasks.observe(&progress, &mut out).unwrap();
        assert_eq!(
            tasks.snapshot().rows[0].assignment.as_deref(),
            Some("review")
        );
        progress["run_id"] = json!("2");
        progress["description"] = json!("Checking links");
        tasks.observe(&progress, &mut out).unwrap();
        assert!(
            tasks.snapshot().rows[0]
                .assignment
                .as_deref()
                .unwrap()
                .contains("Checking links")
        );
        tasks
            .observe(
                &json!({"subtype":"task_notification","task_id":"a","run_id":"2",
            "status":"failed"}),
                &mut out,
            )
            .unwrap();
        let failed = tasks.snapshot();
        assert_eq!(failed.rows[0].state, SubagentState::Failed);
        assert_eq!(failed.rows[0].assignment.as_deref(), Some("review"));
    }

    /// Reusing a task ID preserves its viewer identity. The old
    /// completion can't end the resumed run even after adoption.
    #[farhelm_testtrace::test]
    fn resumed_child_rejects_late_completion() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(1);
        let mut start = json!({"subtype":"task_started","task_id":"a","run_id":"1","task_type":"local_agent","description":"old"});
        tasks.observe(&start, &mut out).unwrap();
        let key = tasks.snapshot().rows[0].key;
        start["run_id"] = json!("2");
        start["description"] = json!("new");
        let mut out = Effects::observed(2);
        tasks.observe(&start, &mut out).unwrap();
        let mut tasks: Tasks =
            serde_json::from_value(serde_json::to_value(tasks).unwrap()).unwrap();
        tasks.validate(0).unwrap();
        let mut end =
            json!({"subtype":"task_notification","task_id":"a","run_id":"1","status":"completed"});
        tasks.observe(&end, &mut out).unwrap();
        let next = tasks.snapshot();
        assert_eq!(next.background_count, 1);
        assert_eq!(next.rows[0].key, key);
        assert_eq!(next.rows[0].started_at_ms, Some(2));
        assert_eq!(next.rows[0].assignment.as_deref(), Some("new"));
        end["run_id"] = Value::Null;
        tasks.observe(&end, &mut out).unwrap();
        assert!(tasks.snapshot().incomplete);
        assert_eq!(tasks.snapshot().background_count, 1);
        end["run_id"] = json!("2");
        tasks.observe(&end, &mut out).unwrap();
        tasks.observe(&start, &mut out).unwrap();
        assert!(tasks.snapshot().rows.is_empty());
    }

    /// The display limit can't hide work from Restart. Even the
    /// tracking limit must preserve known workers and signal loss.
    #[farhelm_testtrace::test]
    fn bounded_task_activity() {
        let mut tasks = Tasks::default();
        let mut out = Effects::observed(1);
        let rows: Vec<_> = (0..LIMIT)
            .map(|i| json!({"task_id":i.to_string(),"task_type":"local_agent"}))
            .collect();
        tasks
            .observe(
                &json!({"subtype":"background_tasks_changed","tasks":rows}),
                &mut out,
            )
            .unwrap();
        let full = tasks.snapshot();
        assert_eq!(full.rows.len(), 3);
        assert_eq!(full.overflow as usize, LIMIT - 3);
        assert!(!full.incomplete);
        tasks
            .observe(
                &json!({"subtype":"task_updated","task_id":"8","status":"failed"}),
                &mut out,
            )
            .unwrap();
        assert_eq!(tasks.snapshot().rows[2].state, SubagentState::Failed);
        for id in ["next", "excess", "another"] {
            tasks
                .observe(
                    &json!({"subtype":"task_started","task_type":"local_agent","task_id":id}),
                    &mut out,
                )
                .unwrap();
        }
        assert_eq!(tasks.snapshot().background_count as usize, LIMIT);
        assert!(tasks.snapshot().incomplete);
        assert_eq!(
            out.events
                .iter()
                .filter(|e| matches!(
                    e,
                    DirectAgentOutput::Notice {
                        kind: NoticeKind::Warning,
                        ..
                    }
                ))
                .count(),
            1
        );
        tasks.validate(0).unwrap();
        tasks.entries[1].id = tasks.entries[0].id.clone();
        assert!(tasks.validate(0).is_err());
    }
}
