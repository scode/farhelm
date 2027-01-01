//! A delegation call, a child thread and one turn on that thread have different lifetimes.
//! Observe notifications before filtering the transcript to the root. Only an explicit spawn
//! from a known parent admits a child. A shared session ID, fork, wait or message cannot.
//!
//! The roster belongs to one app-server process. A supervisor adopting that process needs the
//! links and clocks back. A Restart gets an empty roster, even when it resumes the same root.

use crate::direct_agent::transcript::fits_stream_id;
use farhelm_proto::direct_agent::{DIRECT_AGENT_SUBAGENT_ROWS, Subagent, SubagentState, Subagents};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Bound the frozen driver state independently of the transcript. Unattributed early statuses
// share this budget but always yield to confirmed children. No previews, messages or output.
const MAX_CHILDREN: usize = 64;
const MAX_COMMANDS: usize = 64;
const TEXT_BYTES: usize = 256;

/// Process-local relationships and evidence for the pinned rows and session lifecycle guards.
/// Losing a display row to the three-row cap must never weaken either guard.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Roster {
    next_key: u64,
    children: Vec<Child>,
    commands: Vec<Command>,
    lost: bool,
}

/// A missing parent means provisional evidence. Until linkage, the thread earns neither a row
/// nor the ability to originate a decision, even if it has a known running turn.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Child {
    key: u64,
    thread: String,
    parent: Option<String>,
    retired: bool,
    label: String,
    assignment: Option<String>,
    turn: Option<String>,
    state: Activity,
    decision_waiting: bool,
    started_at_ms: Option<u64>,
    read: Read,
}

/// An early activity item justifies one metadata lookup. The lookup can establish parentage,
/// but its status must yield to a live observation made while it was in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Read {
    None,
    Needed,
    Sent,
    Superseded,
    /// The parent could not be established. Repeated observations of
    /// the same activity are no reason to poll the server.
    Unavailable,
}

/// Keep the checkpoint independent of the stream's vocabulary. A finished child retains a
/// reusable identity and no pinned row. Idle says nothing about the outcome of its assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Activity {
    Running,
    Waiting,
    Unknown,
    Interrupted,
    Failed,
    Finished,
}

impl Activity {
    /// An interval can end without the thread going away. A later assignment may reuse it.
    fn ended(self) -> bool {
        matches!(self, Self::Finished | Self::Interrupted | Self::Failed)
    }
}

/// A command counts separately only once its own turn ends. Keep its original identity for
/// late completions, including after a new root has taken over the conversation.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Command {
    thread: String,
    turn: String,
    item: String,
    label: String,
    background: bool,
}

/// Never shorten an identity. A prefix can name another thread, turn or action.
fn valid_id(id: &str) -> bool {
    fits_stream_id(id) && !id.trim().is_empty()
}

fn id(value: &Value) -> Option<&str> {
    value.as_str().filter(|id| valid_id(id))
}

/// Labels are display text only. Keep a short UTF-8 prefix here and leave escaping to HostText.
fn label(value: &Value) -> Option<String> {
    bounded(value.as_str()?)
}

/// Codex names a child by its place under the root agent. Drop that shared prefix and keep the
/// rest, since two nested tasks can end in the same word. The result is display text, never a
/// file path or an identity. The root's own path names no child.
fn task_name(path: &Value) -> Option<String> {
    let path = path.as_str().filter(|path| *path != "/root")?;
    bounded(path.strip_prefix("/root/").unwrap_or(path))
}

/// Blank text is no name at all, so a caller can fall back to another source.
fn bounded(text: &str) -> Option<String> {
    if text.trim().is_empty() {
        return None;
    }
    Some(if text.len() <= TEXT_BYTES {
        text.to_owned()
    } else {
        format!(
            "{}…",
            &text[..text.floor_char_boundary(TEXT_BYTES - '…'.len_utf8())]
        )
    })
}

/// The name of a child until Codex supplies a better one.
fn numbered(key: u64) -> String {
    format!("Subagent {key}")
}

impl Child {
    /// The parent chose the task path, while the nickname is random. A path therefore replaces any
    /// earlier name, and the latest path wins. The nickname and role only fill in for the number,
    /// so a late reply without a path can't take away a task name.
    fn name(&mut self, path: &Value, nickname: &Value, role: &Value) {
        if let Some(name) = task_name(path) {
            self.label = name;
        } else if self.label == numbered(self.key) {
            match (label(nickname), label(role)) {
                (Some(name), Some(role)) if name.len() + role.len() + 3 <= TEXT_BYTES => {
                    self.label = format!("{name} ({role})");
                }
                (Some(name), _) | (_, Some(name)) => self.label = name,
                (None, None) => {}
            }
        }
    }

    /// Turn and thread notifications can both announce the same interval. A repeated start,
    /// including a dated one after an undated replay, never starts that clock again.
    fn set(&mut self, state: Activity, at: Option<u64>) {
        if self.read == Read::Sent {
            self.read = Read::Superseded;
        }
        if matches!(state, Activity::Running | Activity::Waiting) {
            if !matches!(self.state, Activity::Running | Activity::Waiting) {
                // A failed or interrupted row keeps its assignment until the next interval.
                // The active status may open that interval before turn/started arrives.
                if matches!(self.state, Activity::Failed | Activity::Interrupted) {
                    self.assignment = None;
                }
                self.started_at_ms = at.filter(|t| *t != 0);
            }
        } else {
            // A new child may report idle before its first turn. Retire the prompt only
            // when we saw work end or lost track of an assignment already in progress.
            if (state == Activity::Finished
                && matches!(self.state, Activity::Running | Activity::Waiting))
                || (state == Activity::Unknown && self.state != Activity::Unknown)
            {
                self.assignment = None;
            }
            self.started_at_ms = None;
            self.turn = None;
        }
        self.state = state;
    }

    /// Thread flags describe a wait even though the protocol still calls the thread active.
    fn status(&mut self, status: &Value, at: Option<u64>) {
        let state = match status["type"].as_str() {
            Some("active") => match status["activeFlags"].as_array() {
                Some(flags) if flags.is_empty() => Activity::Running,
                Some(flags)
                    if flags.iter().any(|flag| {
                        flag == "waitingOnApproval" || flag == "waitingOnUserInput"
                    }) =>
                {
                    Activity::Waiting
                }
                _ => Activity::Unknown,
            },
            Some("idle") => match self.state {
                Activity::Interrupted | Activity::Failed => return,
                _ => Activity::Finished,
            },
            Some("systemError") => Activity::Failed,
            // An unloaded thread says nothing about how the assignment ended. Preserve
            // a witnessed outcome. Without one, leave billed suspension fenced, but
            // withdraw the turn's authority and any claim of confirmed work.
            Some("notLoaded") if self.state.ended() => return,
            _ => Activity::Unknown,
        };
        self.set(state, at);
    }

    /// A callback can precede the corresponding status change and vice versa. Either is enough
    /// to withhold a claim that this child is still doing work.
    fn activity(&self) -> Activity {
        if self.state == Activity::Running && self.decision_waiting {
            Activity::Waiting
        } else {
            self.state
        }
    }

    /// Never expose an unlinked or retired thread as a possible decision origin.
    fn current(&self) -> bool {
        self.parent.is_some() && !self.retired
    }
}

impl Roster {
    /// Omit the initial state from format 11. A gap or a spent
    /// identifier matters even when no children remain visible.
    pub(super) fn is_default(&self) -> bool {
        self.next_key == 0 && self.children.is_empty() && self.commands.is_empty() && !self.lost
    }

    /// Refuse an oversized or ambiguous checkpoint before routing a single child decision.
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.children.len() > MAX_CHILDREN
            || self.commands.len() > MAX_COMMANDS
            || self.next_key == u64::MAX
            || self.children.iter().enumerate().any(|(index, c)| {
                c.key == 0
                    || c.key > self.next_key
                    || !valid_id(&c.thread)
                    || c.parent
                        .as_ref()
                        .is_some_and(|p| !valid_id(p) || p == &c.thread)
                    || c.turn.as_ref().is_some_and(|t| !valid_id(t))
                    || c.label.len() > TEXT_BYTES
                    || c.assignment.as_ref().is_some_and(|s| s.len() > TEXT_BYTES)
                    || self.children[..index]
                        .iter()
                        .any(|other| other.key == c.key || other.thread == c.thread)
            })
            || self.commands.iter().enumerate().any(|(i, c)| {
                !valid_id(&c.thread)
                    || !valid_id(&c.turn)
                    || !valid_id(&c.item)
                    || c.label.len() > TEXT_BYTES
                    || self.commands[..i].iter().any(|other| {
                        other.thread == c.thread && other.item == c.item && other.turn == c.turn
                    })
            })
        {
            return Err("Invalid Codex child or command tracking state.".into());
        }
        Ok(())
    }

    /// Check every decision origin against this generation's root. Follow at most one
    /// roster's worth of edges so neither a cycle nor an invented parent can authorize
    /// a grant after adoption. At most one metadata lookup can be in flight.
    pub(super) fn validate_requests(
        &self,
        root: Option<&str>,
        reading: Option<&str>,
    ) -> Result<(), String> {
        self.validate()?;
        let invalid = || "Invalid Codex child ownership or metadata request.".to_owned();
        let Some(root) = root else {
            return if self.children.is_empty() && self.commands.is_empty() && reading.is_none() {
                Ok(())
            } else {
                Err(invalid())
            };
        };
        let mut sent = self
            .children
            .iter()
            .filter(|c| matches!(c.read, Read::Sent | Read::Superseded));
        if sent.next().map(|c| c.thread.as_str()) != reading || sent.next().is_some() {
            return Err(invalid());
        }
        for child in &self.children {
            if child.thread == root {
                return Err(invalid());
            }
            if !child.current() {
                continue;
            }
            let mut parent = child.parent.as_deref();
            for _ in 0..self.children.len() {
                if parent == Some(root) {
                    break;
                }
                parent = self
                    .children
                    .iter()
                    .find(|c| c.current() && Some(c.thread.as_str()) == parent)
                    .and_then(|c| c.parent.as_deref());
            }
            if parent != Some(root) {
                return Err(invalid());
            }
        }
        Ok(())
    }

    /// A turn ID from another child, the root, or a previous interval gives no authority here.
    pub(super) fn child(&self, thread: &str, turn: &str) -> Option<&str> {
        self.children
            .iter()
            .find(|c| {
                c.current()
                    && c.thread == thread
                    && c.turn.as_deref() == Some(turn)
                    && matches!(c.state, Activity::Running | Activity::Waiting)
            })
            .map(|c| c.label.as_str())
    }

    /// Apply after the request registry settles, including on a user's answer between turns.
    /// A count of outstanding decisions alone cannot tell which sibling is still working.
    pub(super) fn sync_waits(&mut self, waiting: impl Fn(&str) -> bool) {
        for child in &mut self.children {
            child.decision_waiting = child.current() && waiting(&child.thread);
        }
    }

    /// Only this root and its confirmed descendants can supply another delegation.
    fn known(&self, root: &str, thread: &str) -> bool {
        thread == root
            || self
                .children
                .iter()
                .any(|c| c.thread == thread && c.current())
    }

    /// Prefer evicting a provisional entry to losing a live worker. The small number of finished
    /// identities kept for follow-ups can also give way. Never evict a child with a pending wait.
    fn entry(&mut self, thread: &str, linked: bool, parent: Option<&str>) -> Option<&mut Child> {
        if let Some(i) = self.children.iter().position(|c| c.thread == thread) {
            return self.children.get_mut(i);
        }
        if self.children.len() == MAX_CHILDREN {
            let victim = self
                .children
                .iter()
                .position(|c| {
                    c.parent.is_none() && matches!(c.read, Read::None | Read::Unavailable)
                })
                .or_else(|| {
                    self.children.iter().position(|c| {
                        // Preserve the chain justifying a descendant's decisions,
                        // including the parent of the child we're adding now.
                        linked
                            && c.read == Read::None
                            && !c.decision_waiting
                            && Some(c.thread.as_str()) != parent
                            && !self
                                .children
                                .iter()
                                .any(|other| other.parent.as_ref() == Some(&c.thread))
                            && c.state.ended()
                    })
                });
            let Some(i) = victim else {
                self.lost |= linked;
                return None;
            };
            self.children.remove(i);
        }
        if self.next_key >= u64::MAX - 1 {
            self.lost = true;
            return None;
        }
        self.next_key += 1;
        self.children.push(Child {
            key: self.next_key,
            thread: thread.into(),
            parent: None,
            retired: false,
            label: numbered(self.next_key),
            assignment: None,
            turn: None,
            state: Activity::Unknown,
            decision_waiting: false,
            started_at_ms: None,
            read: Read::None,
        });
        self.children.last_mut()
    }

    /// Process only state evidence. In particular, child messages, reasoning and tool output
    /// never enter the checkpoint via this path.
    pub(super) fn observe(&mut self, root: &str, method: &str, params: &Value, at: Option<u64>) {
        if method == "thread/started" {
            self.thread(root, &params["thread"], at, false);
            return;
        }
        let Some(thread) = id(&params["threadId"]) else {
            return;
        };
        if matches!(method, "item/started" | "item/completed") {
            let item = &params["item"];
            let known = self.known(root, thread);
            match item["type"].as_str() {
                Some("collabAgentToolCall") if known => self.collab(root, thread, item, at),
                Some("subAgentActivity") if known => self.activity(root, item, at),
                Some("commandExecution") => self.command(root, thread, params, known),
                _ => {}
            }
            return;
        }
        if method == "turn/completed"
            && let Some(turn) = id(&params["turn"]["id"])
        {
            for command in &mut self.commands {
                if command.thread == thread && command.turn == turn {
                    command.background = true;
                }
            }
        }
        if thread == root
            || !matches!(
                method,
                "thread/status/changed" | "turn/started" | "turn/completed" | "thread/closed"
            )
        {
            return;
        }
        let Some(c) = self.entry(thread, false, None) else {
            return;
        };
        match method {
            "thread/status/changed" => c.status(&params["status"], at),
            "thread/closed" if matches!(c.state, Activity::Running | Activity::Waiting) => {
                c.set(Activity::Unknown, None);
            }
            "turn/started" => {
                let Some(turn) = id(&params["turn"]["id"]) else {
                    return;
                };
                if c.turn.as_deref().is_some_and(|old| old != turn) {
                    c.set(Activity::Finished, None);
                }
                c.turn = Some(turn.into());
                if c.state != Activity::Waiting {
                    c.set(Activity::Running, at);
                }
            }
            "turn/completed" => {
                let Some(turn) = id(&params["turn"]["id"]) else {
                    return;
                };
                if c.turn.as_deref().is_some_and(|live| live != turn) {
                    return;
                }
                let state = match params["turn"]["status"].as_str() {
                    Some("failed") => Activity::Failed,
                    Some("interrupted") => Activity::Interrupted,
                    Some("completed") => Activity::Finished,
                    _ => Activity::Unknown,
                };
                c.set(state, None);
            }
            _ => {}
        }
    }

    /// Metadata must identify a real spawn from a parent already linked to this root. A fork
    /// or an internal worker (review, compaction, memory) is insufficient.
    fn thread(&mut self, root: &str, thread: &Value, at: Option<u64>, read: bool) {
        let (Some(child), Some(parent)) = (id(&thread["id"]), id(&thread["parentThreadId"])) else {
            return;
        };
        if child == root
            || child == parent
            || !self.known(root, parent)
            || id(&thread["source"]["subAgent"]["thread_spawn"]["parent_thread_id"]) != Some(parent)
        {
            return;
        }
        let Some(c) = self.entry(child, true, Some(parent)) else {
            return;
        };
        if c.retired || c.parent.as_deref().is_some_and(|old| old != parent) {
            return;
        }
        c.parent = Some(parent.into());
        if c.read == Read::Unavailable {
            c.read = Read::None;
        }
        // A newer live report makes only this reply's status stale. Its name is still good.
        c.name(
            &thread["source"]["subAgent"]["thread_spawn"]["agent_path"],
            &thread["agentNickname"],
            &thread["agentRole"],
        );
        if c.read != Read::Superseded && (read || c.state == Activity::Unknown) {
            c.status(&thread["status"], at);
        }
    }

    /// A send result can still describe the previous turn. Only a spawn supplies a new link,
    /// and no collaboration snapshot ends a newer live turn or overwrites a waiting flag.
    fn collab(&mut self, root: &str, sender: &str, item: &Value, at: Option<u64>) {
        if id(&item["senderThreadId"]) != Some(sender) {
            return;
        }
        let Some(receivers) = item["receiverThreadIds"].as_array() else {
            return;
        };
        let spawn = item["tool"] == "spawnAgent";
        if !spawn && item["tool"] != "wait" && item["tool"] != "listAgents" {
            return;
        }
        if receivers.len() > MAX_CHILDREN {
            self.lost = true;
        }
        for receiver in receivers.iter().take(MAX_CHILDREN).filter_map(id) {
            if receiver == root || receiver == sender || (!spawn && !self.known(root, receiver)) {
                continue;
            }
            let Some(c) = self.entry(receiver, true, Some(sender)) else {
                continue;
            };
            if c.retired || c.parent.as_deref().is_some_and(|p| p != sender) {
                continue;
            }
            if spawn {
                c.parent = Some(sender.into());
                if c.read == Read::Unavailable {
                    c.read = Read::None;
                }
                if receivers.len() == 1
                    && sender == root
                    && let Some(prompt) = label(&item["prompt"])
                {
                    c.assignment = Some(prompt);
                }
            }
            if c.turn.is_some()
                || c.state == Activity::Waiting
                || (spawn && c.state != Activity::Unknown)
            {
                continue;
            }
            match item["agentsStates"][receiver]["status"].as_str() {
                Some("running") => c.set(Activity::Running, at),
                Some("interrupted") => c.set(Activity::Interrupted, None),
                Some("errored") => c.set(Activity::Failed, None),
                Some("completed" | "shutdown") => c.set(Activity::Finished, None),
                _ => {}
            }
        }
    }

    /// The activity item can complete while its target keeps working. It names a lookup target,
    /// but carries no parent ID. Never infer immediate ancestry from the path or reporting thread.
    fn activity(&mut self, root: &str, item: &Value, at: Option<u64>) {
        let Some(child) = id(&item["agentThreadId"]) else {
            return;
        };
        if child == root {
            return;
        }
        let Some(c) = self.entry(child, true, None) else {
            return;
        };
        if c.retired {
            return;
        }
        if c.parent.is_none() && c.read == Read::None {
            c.read = Read::Needed;
        }
        c.name(&item["agentPath"], &Value::Null, &Value::Null);
        match item["kind"].as_str() {
            Some("started") if c.state == Activity::Unknown => c.set(Activity::Running, at),
            Some("completed") if c.turn.is_none() && c.state == Activity::Running => {
                c.set(Activity::Finished, None)
            }
            Some("interrupted") if c.turn.is_none() => c.set(Activity::Interrupted, None),
            _ => {}
        }
    }

    /// Completion can arrive after interruption, a different root turn, or a clear. Retire only
    /// the matching command. An orphan completion says nothing about any other process.
    fn command(&mut self, root: &str, thread: &str, params: &Value, known: bool) {
        let item = &params["item"];
        let (Some(turn), Some(key)) = (id(&params["turnId"]), id(&item["id"])) else {
            self.lost |= known;
            return;
        };
        let existing = self
            .commands
            .iter()
            .position(|c| c.thread == thread && c.turn == turn && c.item == key);
        match item["status"].as_str() {
            Some("completed" | "failed" | "declined") => {
                if let Some(i) = existing {
                    self.commands.remove(i);
                }
            }
            Some("inProgress") if known && existing.is_none() => {
                if self.commands.len() == MAX_COMMANDS {
                    self.lost = true;
                    return;
                }
                self.commands.push(Command {
                    thread: thread.into(),
                    turn: turn.into(),
                    item: key.into(),
                    // The clear warning may name a command from the root conversation. No
                    // child command line enters that conversation or its checkpoint.
                    label: if thread == root {
                        label(&item["command"]).unwrap_or_else(|| "Command".into())
                    } else {
                        "Subagent command".into()
                    },
                    background: false,
                });
            }
            _ => {}
        }
    }

    /// Schedule at most one metadata-only thread/read per child on this recovery. The driver
    /// supplies request IDs, deadlines and backpressure, as for any other client RPC.
    pub(super) fn take_read(&mut self) -> Option<String> {
        let child = self.children.iter_mut().find(|c| c.read == Read::Needed)?;
        child.read = Read::Sent;
        Some(child.thread.clone())
    }

    /// A read never supplies elapsed time. Pass null on refusal or timeout. A read from an
    /// earlier root or recovery must already have been fenced by its caller.
    pub(super) fn metadata(&mut self, root: &str, expected: &str, thread: &Value) {
        if !self
            .children
            .iter()
            .any(|c| c.thread == expected && matches!(c.read, Read::Sent | Read::Superseded))
        {
            return;
        }
        if id(&thread["id"]) == Some(expected) {
            self.thread(root, thread, None, true);
        }
        if let Some(c) = self.children.iter_mut().find(|c| c.thread == expected) {
            c.read = Read::None;
            if c.parent.is_none() {
                self.lost = true;
                c.read = Read::Unavailable;
            }
        }
    }

    /// The missing output may contain the final event of any interval, or an entire spawn.
    /// A root history page cannot prove it covered every child. Preserve uncertainty separately
    /// from confirmed work so a lost observation alone never prompts for Restart.
    pub(super) fn gap(&mut self) {
        self.lost = true;
        self.commands.clear();
        self.children.retain(|c| c.parent.is_some());
        for child in &mut self.children {
            // Even a pending spawn could have finished and received another assignment.
            child.assignment = None;
            child.set(Activity::Unknown, None);
            child.read = if child.retired {
                Read::None
            } else {
                Read::Needed
            };
        }
    }

    /// A new root must not inherit the identity of a worker still in the
    /// roster, even if the opening reply claims it has no parent. The
    /// worker can outlive the clear and keep sending updates on this stream.
    pub(super) fn linked(&self, thread: &str) -> bool {
        self.children
            .iter()
            .any(|c| c.thread == thread && c.parent.is_some())
    }

    /// Retire the old conversation's decision origins and rows at clear commit. Keep observing
    /// work it left running until an explicit terminal event or the end of this process.
    pub(super) fn clear(&mut self) -> Vec<String> {
        self.children.retain(|c| {
            c.parent.is_some()
                && matches!(
                    c.state,
                    Activity::Running | Activity::Waiting | Activity::Unknown
                )
        });
        for child in &mut self.children {
            child.retired = true;
            child.decision_waiting = false;
            child.read = Read::None;
            child.assignment = None;
        }
        self.children
            .iter()
            .filter(|c| c.state == Activity::Running)
            .map(|c| c.label.clone())
            .chain(
                self.commands
                    .iter()
                    .filter(|c| c.background)
                    .map(|c| c.label.clone()),
            )
            .collect()
    }

    /// A waiting child alone must not prompt on Restart. Running siblings and outliving
    /// commands still count, even while an unrelated decision puts the session in Waiting.
    pub(super) fn background_count(&self) -> u32 {
        let workers = self
            .children
            .iter()
            .filter(|c| c.parent.is_some() && c.activity() == Activity::Running)
            .count();
        let commands = self.commands.iter().filter(|c| c.background).count();
        (workers + commands) as u32
    }

    /// Unlike a pending child read, a lost spawn cannot be ruled out
    /// on this stream. Even a Clear leaves older workers running.
    pub(super) fn lost_coverage(&self) -> bool {
        self.lost
    }

    /// Incomplete observation blocks automatic suspension without claiming a worker is running.
    pub(super) fn incomplete(&self) -> bool {
        self.lost
            || self.children.iter().any(|c| {
                c.read != Read::None || (c.parent.is_some() && c.state == Activity::Unknown)
            })
    }

    /// Choose waiting and failed children first, then preserve the established order of the
    /// selected rows. The activity count covers hidden children too.
    pub(super) fn snapshot(&self) -> Subagents {
        let mut pinned: Vec<_> = self
            .children
            .iter()
            .filter(|c| c.current() && c.state != Activity::Finished)
            .collect();
        let overflow = pinned.len().saturating_sub(DIRECT_AGENT_SUBAGENT_ROWS) as u32;
        pinned.sort_by_key(|c| match c.activity() {
            Activity::Waiting => 0,
            Activity::Failed => 1,
            Activity::Running => 2,
            _ => 3,
        });
        pinned.truncate(DIRECT_AGENT_SUBAGENT_ROWS);
        pinned.sort_by_key(|c| c.key);
        let rows = pinned
            .into_iter()
            .map(|c| Subagent {
                key: c.key,
                label: c.label.clone(),
                assignment: c.assignment.clone(),
                state: match c.activity() {
                    Activity::Running => SubagentState::Running,
                    Activity::Waiting => SubagentState::Waiting,
                    Activity::Failed => SubagentState::Failed,
                    Activity::Interrupted => SubagentState::Interrupted,
                    Activity::Unknown | Activity::Finished => SubagentState::Unknown,
                },
                started_at_ms: c.started_at_ms,
            })
            .collect();
        Subagents {
            rows,
            overflow,
            background_count: self.background_count(),
            incomplete: self.incomplete(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The same session ID also occurs on unrelated work. Supply the two explicit parent
    /// fields required to distinguish spawns from forks and internal workers.
    fn thread(child: &str, parent: &str) -> Value {
        json!({
            "id":child,"sessionId":"shared","parentThreadId":parent,"agentNickname":child,
            "source":{"subAgent":{"thread_spawn":{"parent_thread_id":parent}}},
            "status":{"type":"active","activeFlags":[]},"preview":"private preview",
        })
    }

    /// The result of a delegation carries the receiver's last known state, which can be
    /// older than the notifications already received for that child.
    fn delegation(tool: &str, status: &str) -> Value {
        json!({"threadId":"root","turnId":"parent-turn","item":{
            "type":"collabAgentToolCall","senderThreadId":"root","receiverThreadIds":["worker"],
            "tool":tool,"status":"completed","prompt":"Check the release",
            "agentsStates":{"worker":{"status":status,"message":"private result"}}
        }})
    }

    /// Spawn metadata that also carries the task path.
    fn at_path(child: &str, parent: &str, path: Value) -> Value {
        let mut thread = thread(child, parent);
        thread["source"]["subAgent"]["thread_spawn"]["agent_path"] = path;
        thread
    }

    /// An activity item naming `child`, seen on the thread `on`.
    fn activity_on(on: &str, child: &str, path: Value) -> Value {
        json!({"threadId":on,"item":{
            "type":"subAgentActivity","agentThreadId":child,"agentPath":path,"kind":"started"
        }})
    }

    fn labels(roster: &Roster) -> Vec<String> {
        let rows = roster.snapshot().rows;
        rows.into_iter().map(|row| row.label).collect()
    }

    /// The parent's own name for a task says what the child does, while the nickname is random.
    /// Metadata and activity arrive in either order, so the name can't depend on which was first
    /// (R-ZE9PQ).
    ///
    /// Spec: a path names the row whether it comes from metadata or an activity item, before or
    /// after linkage. A later reply without one never takes it away. Of two different paths the
    /// latest wins. A nickname replaces only the number, never an earlier nickname.
    #[test]
    fn a_task_path_names_a_child_in_either_order() {
        let started = |roster: &mut Roster, thread: Value| {
            roster.observe("root", "thread/started", &json!({"thread":thread}), Some(1));
        };
        let activity = |roster: &mut Roster, path: Value| {
            let item = activity_on("root", "worker", path);
            roster.observe("root", "item/started", &item, Some(1));
        };
        let mut late = Roster::default();
        started(&mut late, thread("worker", "root"));
        assert_eq!(labels(&late), ["worker"]);
        let mut renamed = thread("worker", "root");
        renamed["agentNickname"] = json!("Other");
        started(&mut late, renamed.clone());
        assert_eq!(labels(&late), ["worker"]);
        activity(&mut late, json!("/root/review"));
        assert_eq!(labels(&late), ["review"]);

        let mut early = Roster::default();
        activity(&mut early, json!("/root/review"));
        assert!(early.snapshot().rows.is_empty(), "not linked yet");
        assert_eq!(early.take_read().as_deref(), Some("worker"));
        early.metadata("root", "worker", &at_path("worker", "root", Value::Null));
        assert_eq!(labels(&early), ["review"]);

        for mut roster in [late, early] {
            started(&mut roster, renamed.clone());
            assert_eq!(labels(&roster), ["review"]);
            started(
                &mut roster,
                at_path("worker", "root", json!("/root/ui/review")),
            );
            assert_eq!(labels(&roster), ["ui/review"]);
            activity(&mut roster, json!("/root/host/review"));
            assert_eq!(labels(&roster), ["host/review"]);
            let key = roster.snapshot().rows[0].key;
            assert_eq!(key, 1, "a name never makes a new row");
        }
    }

    /// The path is host text with one prefix Farhelm knows. Cutting more, or guessing at an odd
    /// one, could give two tasks the same name or blank out a name the user already has (R-ZE9PQ).
    ///
    /// Spec: exactly one leading `/root/` goes, before the byte limit applies. Nested names,
    /// controls and other shapes stay as supplied. A missing, mistyped or blank path, the root's
    /// own and `/root/` followed by nothing or spaces all leave the nickname.
    #[test]
    fn only_one_root_prefix_leaves_a_task_path() {
        let long = "é".repeat(TEXT_BYTES);
        let fits = "a".repeat(TEXT_BYTES);
        let cut = format!("{}…", "é".repeat((TEXT_BYTES - 3) / 2));
        for (path, expected) in [
            (json!("/root/review"), "review"),
            (json!("/root/ui/review"), "ui/review"),
            (json!("/root/fb1"), "fb1"),
            (json!("/root/root/x"), "root/x"),
            (json!("/root//root/x"), "/root/x"),
            (json!("/rooted/x"), "/rooted/x"),
            (json!("review"), "review"),
            (json!("/root/a\u{202e}\n\u{1b}[2J"), "a\u{202e}\n\u{1b}[2J"),
            (json!(format!("/root/{fits}")), fits.as_str()),
            (json!(format!("/root/{long}")), cut.as_str()),
            (Value::Null, "worker"),
            (json!(7), "worker"),
            (json!(["/root/x"]), "worker"),
            (json!(""), "worker"),
            (json!("  "), "worker"),
            (json!("/root"), "worker"),
            (json!("/root/"), "worker"),
            (json!("/root/ \t"), "worker"),
        ] {
            let mut from_metadata = Roster::default();
            from_metadata.observe(
                "root",
                "thread/started",
                &json!({"thread":at_path("worker", "root", path.clone())}),
                Some(1),
            );
            let mut from_activity = Roster::default();
            from_activity.observe(
                "root",
                "thread/started",
                &json!({"thread":thread("worker", "root")}),
                Some(1),
            );
            let item = activity_on("root", "worker", path.clone());
            from_activity.observe("root", "item/started", &item, Some(2));
            for roster in [from_metadata, from_activity] {
                assert_eq!(labels(&roster), [expected], "{path}");
                roster.validate().unwrap();
            }
        }
        let mut nameless = at_path("worker", "root", json!("/root/ "));
        nameless["agentNickname"] = Value::Null;
        let mut roster = Roster::default();
        roster.observe(
            "root",
            "thread/started",
            &json!({"thread":nameless}),
            Some(1),
        );
        assert_eq!(labels(&roster), ["Subagent 1"]);
    }

    /// Two helpers can share a short name, and a child reports on helpers of its own. A name on the
    /// wrong row would have the user approve one task's request for another (R-ZE9PQ).
    ///
    /// Spec: an item on a child's thread renames only the subagent it identifies, not the child.
    /// Equal names keep separate rows. Metadata without proof of parentage, and an item on an
    /// unrelated thread, rename nothing even for a known child.
    #[test]
    fn a_task_path_renames_only_the_child_it_identifies() {
        let mut roster = Roster::default();
        for (child, parent) in [("a", "root"), ("b", "a")] {
            roster.observe(
                "root",
                "thread/started",
                &json!({"thread":thread(child, parent)}),
                Some(1),
            );
        }
        roster.observe(
            "root",
            "item/started",
            &activity_on("a", "b", json!("/root/a/review")),
            Some(2),
        );
        assert_eq!(labels(&roster), ["a", "a/review"]);
        roster.observe(
            "root",
            "item/started",
            &activity_on("elsewhere", "a", json!("/root/wrong")),
            Some(3),
        );
        let mut fork = at_path("a", "root", json!("/root/wrong"));
        fork["source"]["subAgent"]["thread_spawn"]["parent_thread_id"] = json!("elsewhere");
        roster.observe("root", "thread/started", &json!({"thread":fork}), Some(3));
        assert_eq!(labels(&roster), ["a", "a/review"]);
        roster.observe(
            "root",
            "item/started",
            &activity_on("root", "a", json!("/root/a/review")),
            Some(4),
        );
        let rows = roster.snapshot().rows;
        assert_eq!(labels(&roster), ["a/review", "a/review"]);
        assert_ne!(rows[0].key, rows[1].key);
    }

    /// A lookup's status can be older than a report that came while it ran, but a name doesn't age
    /// like that. Throwing the whole reply away would leave the row with a number (R-ZE9PQ).
    ///
    /// Spec: a superseded reply carrying the only path links and names the row, and leaves the
    /// newer state and its clock alone.
    #[test]
    fn a_superseded_lookup_still_names_the_child() {
        let mut roster = Roster::default();
        let item = activity_on("root", "worker", Value::Null);
        roster.observe("root", "item/started", &item, Some(10));
        assert_eq!(roster.take_read().as_deref(), Some("worker"));
        roster.observe(
            "root",
            "thread/status/changed",
            &json!({"threadId":"worker","status":{
                "type":"active","activeFlags":["waitingOnApproval"]}}),
            Some(12),
        );
        let mut reply = at_path("worker", "root", json!("/root/review"));
        reply["agentNickname"] = Value::Null;
        reply["status"] = json!({"type":"idle"});
        roster.metadata("root", "worker", &reply);
        let rows = roster.snapshot().rows;
        assert_eq!(rows[0].label, "review");
        assert_eq!(rows[0].state, SubagentState::Waiting);
        assert_eq!(rows[0].started_at_ms, Some(10));
    }

    /// Status can arrive before the parent supplies the link. Waits survive the parent's
    /// completion and adoption, but give the root and other turns no right to answer.
    #[test]
    fn a_wait_belongs_to_one_linked_turn() {
        let mut roster = Roster::default();
        roster.observe(
            "root",
            "turn/started",
            &json!({"threadId":"worker","turn":{"id":"first"}}),
            Some(10),
        );
        roster.observe(
            "root",
            "thread/status/changed",
            &json!({
                "threadId":"worker","status":{"type":"active","activeFlags":["waitingOnApproval"]}
            }),
            Some(11),
        );
        roster.observe(
            "root",
            "item/completed",
            &delegation("wait", "running"),
            Some(12),
        );
        assert_eq!(roster.snapshot(), Subagents::default());
        assert!(roster.child("worker", "first").is_none());

        roster.observe(
            "root",
            "item/completed",
            &delegation("spawnAgent", "pendingInit"),
            Some(13),
        );
        roster.observe(
            "root",
            "turn/completed",
            &json!({"threadId":"root","turn":{"id":"parent-turn","status":"completed"}}),
            Some(14),
        );
        roster.observe(
            "root",
            "item/started",
            &json!({"threadId":"worker","item":{"type":"agentMessage","text":"private reply"}}),
            Some(15),
        );
        let saved = serde_json::to_string(&roster).unwrap();
        assert!(!saved.contains("private"));
        let mut roster: Roster = serde_json::from_str(&saved).unwrap();
        roster.validate().unwrap();
        let wait = roster.snapshot();
        assert_eq!(wait.rows.len(), 1);
        assert_eq!(wait.rows[0].state, SubagentState::Waiting);
        assert_eq!(
            wait.rows[0].assignment.as_deref(),
            Some("Check the release")
        );
        assert_eq!(wait.rows[0].started_at_ms, Some(10));
        assert_eq!(wait.background_count, 0);
        assert!(roster.child("worker", "first").is_some());
        assert!(roster.child("root", "first").is_none());
        assert!(roster.child("worker", "second").is_none());

        roster.observe(
            "root",
            "turn/completed",
            &json!({"threadId":"worker","turn":{"id":"first","status":"completed"}}),
            Some(16),
        );
        assert!(roster.snapshot().rows.is_empty());
        assert!(roster.child("worker", "first").is_none());
        roster.observe(
            "root",
            "turn/started",
            &json!({"threadId":"worker","turn":{"id":"second"}}),
            Some(20),
        );
        roster.observe(
            "root",
            "item/completed",
            &delegation("sendInput", "completed"),
            Some(21),
        );
        roster.observe(
            "root",
            "turn/completed",
            &json!({"threadId":"worker","turn":{"id":"first","status":"completed"}}),
            Some(22),
        );
        let next = roster.snapshot();
        assert_eq!(next.rows[0].key, wait.rows[0].key);
        assert_eq!(next.rows[0].assignment, None);
        assert_eq!(next.rows[0].started_at_ms, Some(20));
        assert_eq!(next.background_count, 1);
        assert!(roster.child("worker", "second").is_some());
        // This time the callback arrived first, before the status acquired a waiting flag.
        roster.sync_waits(|thread| thread == "worker");
        assert_eq!(roster.snapshot().rows[0].state, SubagentState::Waiting);
        assert_eq!(roster.background_count(), 0);
        roster.sync_waits(|_| false);
        assert_eq!(roster.snapshot(), next);
    }

    /// A follow-up on the same child can first appear as an active status, even a wait.
    /// Keep the row and the new interval's clock. Showing the spawn prompt beside a
    /// different turn's approval would tell the user the wrong task needs their answer.
    #[test]
    fn a_status_can_open_the_next_assignment_before_the_turn() {
        for flags in [json!([]), json!(["waitingOnApproval"])] {
            let mut roster = Roster::default();
            roster.observe(
                "root",
                "item/completed",
                &delegation("spawnAgent", "pendingInit"),
                Some(1),
            );
            let status =
                json!({"threadId":"worker","status":{"type":"active","activeFlags":flags}});
            let idle = json!({"threadId":"worker","status":{"type":"idle"}});
            roster.observe("root", "thread/status/changed", &idle, Some(1));
            assert!(roster.snapshot().rows.is_empty());
            roster.observe(
                "root",
                "turn/started",
                &json!({"threadId":"worker","turn":{"id":"first"}}),
                Some(2),
            );
            let first = roster.snapshot();
            assert_eq!(
                first.rows[0].assignment.as_deref(),
                Some("Check the release")
            );
            roster.observe("root", "thread/status/changed", &idle, Some(3));
            assert!(roster.snapshot().rows.is_empty());

            roster.observe("root", "thread/status/changed", &status, Some(4));
            let next = roster.snapshot();
            assert_eq!(next.rows[0].key, first.rows[0].key);
            assert_eq!(next.rows[0].started_at_ms, Some(4));
            assert_eq!(next.rows[0].assignment, None);
            assert!(roster.child("worker", "next").is_none());
            roster.observe(
                "root",
                "turn/started",
                &json!({"threadId":"worker","turn":{"id":"next"}}),
                Some(5),
            );
            assert_eq!(roster.snapshot(), next);
            assert!(roster.child("worker", "next").is_some());
        }
    }

    /// Unloading a thread after a turn ends mustn't bring a completed row back or
    /// erase a failure. Without that ending, a cold read cannot establish either
    /// safety to suspend the sandbox or ongoing work requiring Restart consent.
    #[test]
    fn an_unloaded_child_supplies_no_outcome() {
        let mut roster = Roster::default();
        roster.observe(
            "root",
            "item/completed",
            &delegation("spawnAgent", "running"),
            Some(1),
        );
        roster.observe(
            "root",
            "turn/started",
            &json!({"threadId":"worker","turn":{"id":"t"}}),
            Some(2),
        );
        assert_eq!(roster.background_count(), 1);
        assert!(roster.child("worker", "t").is_some());
        let unloaded = json!({"threadId":"worker","status":{"type":"notLoaded"}});
        for status in ["completed", "failed", "interrupted"] {
            let mut ended = roster.clone();
            ended.observe(
                "root",
                "turn/completed",
                &json!({"threadId":"worker","turn":{"id":"t","status":status}}),
                Some(3),
            );
            let before = ended.snapshot();
            assert_eq!(before.background_count, 0);
            assert!(!before.incomplete);
            ended.observe("root", "thread/status/changed", &unloaded, Some(4));
            assert_eq!(ended.snapshot(), before);
        }

        roster.observe("root", "thread/status/changed", &unloaded, Some(3));
        assert_eq!(roster.background_count(), 0);
        assert!(roster.incomplete());
        assert!(roster.child("worker", "t").is_none());
        roster.gap();
        assert_eq!(roster.take_read().as_deref(), Some("worker"));
        let mut cold = thread("worker", "root");
        cold["status"] = unloaded["status"].clone();
        roster.metadata("root", "worker", &cold);
        let recovered = roster.snapshot();
        assert!(recovered.incomplete);
        assert_eq!(recovered.background_count, 0);
        assert_eq!(recovered.rows[0].state, SubagentState::Unknown);
        assert_eq!(recovered.rows[0].assignment, None);
        assert!(roster.child("worker", "t").is_none());
    }

    /// An activity item isn't a child subscription. A correlated metadata read can establish
    /// ancestry, but its stale idle state must lose to a turn observed while the read waited.
    #[test]
    fn early_activity_requires_ancestry_and_keeps_the_first_clock() {
        let mut roster = Roster::default();
        let activity = json!({"threadId":"root","item":{
            "type":"subAgentActivity","agentThreadId":"worker","agentPath":"worker","kind":"started"
        }});
        roster.observe("root", "item/started", &activity, Some(10));
        roster.observe("root", "item/completed", &activity, Some(11));
        assert!(roster.snapshot().rows.is_empty());
        assert_eq!(roster.background_count(), 0);
        assert_eq!(roster.take_read().as_deref(), Some("worker"));
        assert!(roster.take_read().is_none());
        roster.observe(
            "root",
            "turn/started",
            &json!({"threadId":"worker","turn":{"id":"first"}}),
            Some(12),
        );
        let mut stale = thread("worker", "root");
        stale["status"] = json!({"type":"idle"});
        roster.metadata("root", "worker", &stale);
        assert_eq!(roster.background_count(), 1);
        assert_eq!(roster.snapshot().rows[0].started_at_ms, Some(10));
        assert!(!serde_json::to_string(&roster).unwrap().contains("private"));
        assert!(roster.child("worker", "first").is_some());
        assert!(!roster.incomplete());

        roster.gap();
        assert_eq!(roster.background_count(), 0);
        assert!(roster.incomplete());
        assert!(roster.child("worker", "first").is_none());
        assert_eq!(roster.snapshot().rows[0].state, SubagentState::Unknown);
        assert_eq!(roster.take_read().as_deref(), Some("worker"));
        roster.metadata("root", "worker", &thread("worker", "root"));
        assert_eq!(roster.background_count(), 1);
        assert_eq!(roster.snapshot().rows[0].started_at_ms, None);
        assert!(roster.take_read().is_none());
    }

    /// The row cap is a presentation limit. Hidden workers still count. A later wait or failure
    /// displaces a running row without moving the surviving rows relative to each other.
    #[test]
    fn only_linked_children_compete_for_pins() {
        let mut roster = Roster::default();
        let mut unrelated = thread("review", "root");
        unrelated["source"] = json!({"subAgent":"review"});
        let mut mismatch = thread("fork", "root");
        mismatch["parentThreadId"] = json!("other");
        for metadata in [unrelated, mismatch, thread("unrelated", "other")] {
            roster.observe(
                "root",
                "thread/started",
                &json!({"thread":metadata}),
                Some(1),
            );
        }
        assert_eq!(roster.snapshot(), Subagents::default());
        for child in ["a", "b", "c", "d", "e"] {
            let parent = if child == "e" { "b" } else { "root" };
            roster.observe(
                "root",
                "thread/started",
                &json!({"thread":thread(child,parent)}),
                Some(2),
            );
        }
        assert_eq!(roster.background_count(), 5);
        roster.observe(
            "root",
            "thread/status/changed",
            &json!({
                "threadId":"e","status":{"type":"active","activeFlags":["waitingOnUserInput"]}
            }),
            Some(3),
        );
        roster.observe(
            "root",
            "turn/completed",
            &json!({"threadId":"d","turn":{"id":"failed","status":"failed"}}),
            Some(4),
        );
        let pins = roster.snapshot();
        assert_eq!(
            pins.rows
                .iter()
                .map(|r| r.label.as_str())
                .collect::<Vec<_>>(),
            ["a", "d", "e"]
        );
        assert_eq!(pins.overflow, 2);
        assert_eq!(pins.background_count, 3);
        assert_eq!(pins.rows[1].state, SubagentState::Failed);
        assert_eq!(pins.rows[2].state, SubagentState::Waiting);
    }

    /// A turn interrupt and a clear both leave an already running command alone. Only a final
    /// event from the original thread and turn can retire it, independent of reused item IDs.
    #[test]
    fn a_command_outlives_its_turn_and_the_root_switch() {
        let mut roster = Roster::default();
        let mut command = json!({"threadId":"root","turnId":"t","item":{
            "id":"job","type":"commandExecution","command":"serve","status":"inProgress"
        }});
        roster.observe("root", "item/started", &command, Some(1));
        roster.observe("root", "item/started", &command, Some(2));
        assert_eq!(roster.background_count(), 0);
        roster.observe(
            "root",
            "turn/completed",
            &json!({"threadId":"root","turn":{"id":"t","status":"interrupted"}}),
            Some(3),
        );
        assert_eq!(roster.background_count(), 1);
        roster.observe(
            "root",
            "thread/started",
            &json!({"thread":thread("helper","root")}),
            Some(4),
        );
        roster.observe(
            "root",
            "turn/started",
            &json!({"threadId":"helper","turn":{"id":"child"}}),
            Some(5),
        );
        assert_eq!(roster.clear(), ["helper", "serve"]);
        assert!(roster.snapshot().rows.is_empty());
        assert!(roster.child("helper", "child").is_none());
        assert_eq!(roster.background_count(), 2);
        command["item"]["status"] = json!("completed");
        command["threadId"] = json!("new");
        roster.observe("new", "item/completed", &command, Some(6));
        assert_eq!(roster.background_count(), 2);
        command["threadId"] = json!("root");
        roster.observe("new", "item/completed", &command, Some(7));
        assert_eq!(roster.background_count(), 1);
        roster.observe(
            "new",
            "turn/completed",
            &json!({"threadId":"helper","turn":{"id":"child","status":"completed"}}),
            Some(8),
        );
        assert_eq!(roster.snapshot(), Subagents::default());
    }

    /// A flood of early statuses cannot displace a confirmed child. Lost coverage is separate
    /// from the count. A forged checkpoint must not lift the bounds or alias two decisions.
    #[test]
    fn tracking_limits_preserve_confirmed_work() {
        let mut roster = Roster::default();
        for i in 0..MAX_CHILDREN * 2 {
            roster.observe(
                "root",
                "turn/started",
                &json!({"threadId":format!("provisional-{i}"),"turn":{"id":"a"}}),
                Some(1),
            );
        }
        assert_eq!(roster.snapshot(), Subagents::default());
        for i in 0..=MAX_CHILDREN {
            roster.observe(
                "root",
                "thread/started",
                &json!({"thread":thread(&format!("worker-{i}"),"root")}),
                Some(2),
            );
        }
        assert_eq!(roster.background_count() as usize, MAX_CHILDREN);
        assert!(roster.incomplete());
        roster.validate().unwrap();
        roster.children[1].thread = roster.children[0].thread.clone();
        assert!(roster.validate().is_err());
    }
}
