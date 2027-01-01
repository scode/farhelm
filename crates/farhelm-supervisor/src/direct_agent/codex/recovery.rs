//! Fill a hole in the current root's output, on the same app-server stream.
//!
//! History can repair a reply and prove delivery of a particular message. It
//! cannot restore an approval callback, establish the effective sandbox or
//! supply an observation time. Live traffic keeps going through the ordinary
//! handlers until both history and a fresh settings report check out.
//! Neither can extend the deadline. Nothing here replays an action.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    Call, CodexDriver, Effects, LaunchPlan, NoticeKind, fits_stream_id, projection, root_id,
};

// A single full turn page can require one item read per turn. Leave
// room for a second page of items, but cap even a looping cursor.
const MAX_PAGES: usize = 24;
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_TURNS: usize = 16;
const MAX_ITEMS: usize = 128;
const PAGE_SIZE: usize = 32;
const RECOVERY_MS: u64 = 15_000;
const LIMIT: &str = "Codex history exceeded the recovery limit. Some output is missing.";
const INVALID: &str = "Codex returned inconsistent history. Some output is missing.";
pub(super) const UNVERIFIED: &str =
    "Farhelm lost Codex output and could not verify the current permission settings.";

/// One read at a time, correlated by the driver's ordinary client RPC ID.
/// The last read checks current activity independently of saved history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Read {
    Turns,
    Items,
    Root,
}

impl Read {
    pub(super) fn method(self) -> &'static str {
        match self {
            Self::Turns => "thread/turns/list",
            Self::Items => "thread/items/list",
            Self::Root => "thread/read",
        }
    }
}

/// The last observation before the gap limits how far back we may go.
/// The open turn itself needs repair. A completed turn is just a marker.
/// Without either on a resumed thread, even yesterday's last turn might
/// never have been part of this run.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Boundary {
    Open(String),
    After(String),
    Fresh,
    Resumed,
    /// A start may have reached a resumed thread without either the
    /// reply or turn/started reaching us. Admit only that exact turn.
    Pending(String),
}

/// Keep progress and bounds across adoption. Pages can include
/// private reasoning and hidden text, so never put them in a checkpoint
/// or diagnostics. A read interrupted by adoption starts the history scan
/// over with the same deadline and the remaining page and byte budgets.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recovery {
    boundary: Boundary,
    deadline: u64,
    pages: usize,
    bytes: usize,
    live: BTreeSet<String>,
    pub(super) settings_verified: bool,
    /// Only set after reconciling history and current activity. A missing
    /// read alone doesn't prove that an adopted session got that far.
    #[serde(default)]
    history_checked: bool,
    #[serde(skip)]
    batch: Option<Batch>,
}

impl std::fmt::Debug for Recovery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Recovery")
            .field("pages", &self.pages)
            .field("bytes", &self.bytes)
            .finish_non_exhaustive()
    }
}

/// A read cycle's scratch space. Publish oldest first only once the
/// whole window is present, so a repeated item never creates a new row.
#[derive(Default)]
struct Batch {
    // Newest first, as are the items of each turn. Reverse both at commit.
    turns: Vec<Turn>,
    current: usize,
    items: usize,
}

/// A header and the detail items fetched specifically for this turn.
/// Header summaries omit tools, so never merge those into this list.
struct Turn {
    id: String,
    status: String,
    items: Vec<Value>,
}

/// A shortened ID could silently match another turn or another item.
fn id(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .filter(|s| fits_stream_id(s) && !s.trim().is_empty())
        .ok_or_else(|| INVALID.into())
}

/// Continue descending with the cursor for this exact list. The stable
/// Thread{Turns,Items}ListResponse schemas reserve backwardsCursor for
/// *reversing* direction. It cannot continue a descending scan.
fn cursor(page: &Value) -> Result<Option<&str>, String> {
    match page.get("nextCursor") {
        Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if !s.is_empty() && s.len() <= 4096 => Ok(Some(s)),
        _ => Err(INVALID.into()),
    }
}

impl Recovery {
    fn new(boundary: Boundary, now_ms: u64) -> Self {
        Self {
            boundary,
            deadline: now_ms.saturating_add(RECOVERY_MS),
            pages: 0,
            bytes: 0,
            live: BTreeSet::new(),
            settings_verified: false,
            history_checked: false,
            batch: Some(Batch::default()),
        }
    }

    /// After reconciliation no RPC owns the timer. Keep the original
    /// deadline even if the supervisor changes while we wait.
    pub(super) fn settings_deadline(&self) -> Option<u64> {
        self.history_checked.then_some(self.deadline)
    }

    /// Until the merge, the history can still show that Codex read an
    /// accepted steer. `batch` can't tell, since an adoption drops it in
    /// the middle of a scan.
    pub(super) fn awaiting_history(&self) -> bool {
        !self.history_checked
    }

    /// Expect exactly one read until the merge commits, then none.
    /// Both checks passing would already have released the queue.
    pub(super) fn validate(&self, read_deadline: Option<u64>) -> Result<(), String> {
        if self.pages > MAX_PAGES
            || self.bytes > MAX_BYTES
            || self.deadline == 0
            || read_deadline != (!self.history_checked).then_some(self.deadline)
            || self.history_checked
                && (self.settings_verified || self.pages == 0 || self.bytes == 0)
            || self.live.len() > MAX_ITEMS
            || self.live.iter().any(|key| !fits_stream_id(key))
            || matches!(&self.boundary, Boundary::Open(turn) | Boundary::After(turn) | Boundary::Pending(turn) if !fits_stream_id(turn))
        {
            return Err("Invalid Codex recovery checkpoint".into());
        }
        Ok(())
    }

    /// Called only for the selected root. A live delta can overtake a
    /// history read just as a completion can. Neither may be rolled back.
    pub(super) fn observe(&mut self, method: &str, params: &Value) -> Result<(), String> {
        if !self.history_checked
            && method.starts_with("item/")
            && let Some(turn) = params["turnId"].as_str()
            && let Some(item) = params["item"]["id"]
                .as_str()
                .or_else(|| params["itemId"].as_str())
        {
            self.live.insert(projection::key(turn, item));
            if self.live.len() > MAX_ITEMS {
                return Err(LIMIT.into());
            }
        }
        Ok(())
    }

    /// Account for the whole result, including fields we ignore. A scan
    /// never emits partial pages. In particular a bad anchor can't turn a
    /// repair into importing a previous app-server's conversation.
    fn page(
        &mut self,
        read: Read,
        result: &Value,
        now_ms: u64,
    ) -> Result<Option<(Read, Value)>, String> {
        self.bytes = self
            .bytes
            .saturating_add(serde_json::to_vec(result).map_err(|_| INVALID)?.len());
        if now_ms >= self.deadline || self.bytes > MAX_BYTES {
            return Err(LIMIT.into());
        }
        if read != Read::Root {
            if self.pages >= MAX_PAGES {
                return Err(LIMIT.into());
            }
            self.pages += 1;
        }
        let Some(batch) = &mut self.batch else {
            // We matched the outstanding ID from a checkpoint, but no
            // longer have the earlier pages this answer continues.
            self.batch = Some(Batch::default());
            return Ok(Some(turns(None)));
        };
        let data = || result["data"].as_array().ok_or(INVALID);
        let next_item = match read {
            Read::Turns => {
                if !batch.headers(data()?, &self.boundary)? {
                    let next = cursor(result)?;
                    if next.is_some() {
                        return Ok(Some(turns(next)));
                    }
                    if matches!(self.boundary, Boundary::After(_) | Boundary::Open(_)) {
                        return Err(INVALID.into());
                    }
                }
                None
            }
            Read::Items => {
                batch.add_items(data()?)?;
                let next = cursor(result)?;
                if next.is_none() {
                    batch.current += 1;
                }
                next
            }
            Read::Root => return Ok(None),
        };
        Ok(Some(match batch.turns.get(batch.current) {
            Some(turn) => (
                Read::Items,
                json!({
                    "turnId":turn.id, "limit":PAGE_SIZE, "sortDirection":"desc",
                    "cursor":next_item
                }),
            ),
            None => (Read::Root, json!({"includeTurns":false})),
        }))
    }
}

fn turns(cursor: Option<&str>) -> (Read, Value) {
    (
        Read::Turns,
        json!({"sortDirection":"desc","itemsView":"notLoaded","cursor":cursor,"limit":MAX_TURNS}),
    )
}

impl Batch {
    /// Stop at the first known boundary. Before the first observed turn
    /// of a resumed thread, require a running turn or evidence that we
    /// sent the message. Never append the history carried over Restart.
    fn headers(&mut self, data: &[Value], boundary: &Boundary) -> Result<bool, String> {
        for row in data {
            let turn = id(&row["id"])?;
            if matches!(boundary, Boundary::After(last) if last == turn) {
                return Ok(true);
            }
            let status = row["status"].as_str().ok_or(INVALID)?;
            if !matches!(
                status,
                "completed" | "interrupted" | "failed" | "inProgress"
            ) {
                return Err(INVALID.into());
            }
            if matches!(boundary, Boundary::Resumed) && status != "inProgress" {
                return Ok(true);
            }
            if let Some(prior) = self.turns.iter().find(|t| t.id == turn) {
                if prior.status != status {
                    return Err(INVALID.into());
                }
                continue;
            }
            if self.turns.len() == MAX_TURNS {
                return Err(LIMIT.into());
            }
            if status == "inProgress" && !self.turns.is_empty() {
                return Err(INVALID.into());
            }
            self.turns.push(Turn {
                id: turn.into(),
                status: status.into(),
                items: Vec::new(),
            });
            if matches!(boundary, Boundary::Open(active) if active == turn)
                || matches!(boundary, Boundary::Resumed | Boundary::Pending(_))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// An item page is scoped to exactly one turn. The same item ID in
    /// another turn is unrelated. Never let a repeated anchor undo a
    /// moderation withdrawal, even if the two snapshots disagree.
    fn add_items(&mut self, data: &[Value]) -> Result<(), String> {
        let turn = self.turns.get_mut(self.current).ok_or(INVALID)?;
        for entry in data {
            let item = &entry["item"];
            let key = id(&item["id"])?;
            if id(&entry["turnId"])? != turn.id || !item["type"].is_string() {
                return Err(INVALID.into());
            }
            if let Some(old) = turn.items.iter_mut().find(|old| old["id"] == key) {
                if old["type"] != item["type"] {
                    return Err(INVALID.into());
                }
                if withheld(item) {
                    *old = item.clone();
                }
                continue;
            }
            if self.items == MAX_ITEMS {
                return Err(LIMIT.into());
            }
            self.items += 1;
            let mut item = match item["type"].as_str() {
                Some("userMessage") => {
                    json!({"id":key,"type":"userMessage","clientId":item["clientId"]})
                }
                Some("reasoning") => {
                    json!({"id":key,"type":"reasoning","summary":item["summary"],"completedAtMs":item["completedAtMs"]})
                }
                _ => item.clone(),
            };
            // The entry also carries lifecycle timestamps in schemas
            // where they are absent from the nested item. Their presence
            // can close a snapshot but never date the observation.
            if entry["completedAtMs"].is_u64() {
                item["completedAtMs"] = entry["completedAtMs"].clone();
            }
            turn.items.push(item);
        }
        Ok(())
    }
}

fn withheld(item: &Value) -> bool {
    item["type"] == "agentMessage" && !projection::displayable(item)
}

impl Turn {
    /// A duplicate of the text, without the supervisor's own opaque
    /// client ID, cannot distinguish two otherwise identical submissions.
    fn contains_prompt(&self, client: &str) -> bool {
        self.items
            .iter()
            .any(|item| item["type"] == "userMessage" && item["clientId"].as_str() == Some(client))
    }

    /// Item status takes precedence over turn status. A command may still
    /// be running after interruption. History alone cannot confirm that
    /// process is alive, so leave unfinished tools to live notifications.
    ///
    /// One item at a time, since the caller puts a steer's row between
    /// the items that Codex had around it.
    fn project(
        &self,
        item: &Value,
        live: &BTreeSet<String>,
        projection: &mut projection::Projection,
        run: u64,
        out: &mut Effects,
    ) {
        let Some(key) = item["id"].as_str() else {
            return;
        };
        if item["type"] == "userMessage"
            || (live.contains(&projection::key(&self.id, key)) && !withheld(item))
        {
            return;
        }
        let done = match item["status"].as_str() {
            Some("inProgress") => return,
            Some("completed" | "failed" | "declined" | "interrupted") => true,
            _ if matches!(
                item["type"].as_str(),
                Some("reasoning" | "agentMessage" | "plan")
            ) =>
            {
                self.status != "inProgress" || item["completedAtMs"].is_u64()
            }
            _ if item["completedAtMs"].is_u64() => true,
            _ => return,
        };
        projection.snapshot(run, &self.id, item, done, out);
    }
}

impl CodexDriver {
    /// The caller has withdrawn pre-gap requests, retired tool clocks and
    /// fenced the queue. Keep the original prompt RPC outstanding: a live
    /// result can still beat the corresponding user item to this driver.
    pub(super) fn recover(
        &mut self,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if self.recovery.is_some() || self.root.is_none() {
            return Err(
                "Farhelm lost Codex output before it could verify the conversation.".into(),
            );
        }
        let boundary = if let Some(turn) = &self.active_turn {
            Boundary::Open(turn.clone())
        } else if let Some(turn) = &self.last_completed_turn {
            Boundary::After(turn.clone())
        } else if self.root == plan.conversation {
            match self.input.pending_client_id() {
                Some(id) => Boundary::Pending(id.into()),
                None => Boundary::Resumed,
            }
        } else {
            Boundary::Fresh
        };
        self.recovery = Some(Recovery::new(boundary, now_ms));
        out.notice(NoticeKind::Warning, "Farhelm lost some Codex output. Checking the conversation before sending more messages.".into());
        self.read_history(turns(None), now_ms, out)
    }

    /// Use a single absolute deadline even when pages come back promptly
    /// or an adoption loses the uncommitted batch.
    fn read_history(
        &mut self,
        (read, mut params): (Read, Value),
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let recovery = self.recovery.as_ref().ok_or(INVALID)?;
        if read != Read::Root && recovery.pages >= MAX_PAGES {
            return Err(LIMIT.into());
        }
        let deadline = recovery.deadline;
        params["threadId"] = json!(self.root.as_deref().ok_or(INVALID)?);
        self.request(Call::Recovery(read), params, now_ms, out)?;
        self.pending.last_mut().ok_or(INVALID)?.deadline_ms = deadline;
        Ok(())
    }

    /// Keep recovery installed during the entire merge. Both an accepted
    /// submission and a completed turn can otherwise release queued input
    /// before we have checked the root's current settings and waits.
    pub(super) fn history_reply(
        &mut self,
        read: Read,
        result: &Value,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let recovery = self.recovery.as_mut().ok_or(INVALID)?;
        if let Some(next) = recovery.page(read, result, now_ms)? {
            return self.read_history(next, now_ms, out);
        }
        let thread = &result["thread"];
        if Some(root_id(thread)?) != self.root.as_deref()
            || thread["cwd"] != plan.cwd.as_str()
            || thread["modelProvider"] != self.provider.as_str()
        {
            return Err(
                "Codex did not confirm the current conversation, folder and provider.".into(),
            );
        }
        let mut batch = recovery.batch.take().ok_or(INVALID)?;
        if let Boundary::Pending(client) = &recovery.boundary {
            batch.turns.retain(|turn| turn.contains_prompt(client));
        }
        let live = std::mem::take(&mut recovery.live);
        let verified = recovery.settings_verified;
        out.event_time = None;
        let mut recovered_item = false;
        for turn in batch.turns.iter_mut().rev() {
            // Never project the dedicated replacement as a tool row.
            // A gap can hide the entire turn. In that case suppress
            // only a standalone compact, leaving ordinary turns with
            // automatic compaction intact.
            if self.settings.compact.operation.is_some()
                && (!self.settings.compact.running() || self.settings.compact.covers_turn())
                && (self.active_turn.as_ref() == Some(&turn.id)
                    || self.last_completed_turn.as_ref() == Some(&turn.id)
                    || self.settings.compact.running()
                        && self.active_turn.is_none()
                        && turn.items.iter().all(|i| i["type"] == "contextCompaction"))
            {
                if self.active_turn.as_ref() == Some(&turn.id)
                    && turn.status == "inProgress"
                    && let [one] = turn.items.as_slice()
                    && let Some(id) = one["id"].as_str()
                    && !live.contains(&projection::key(&turn.id, id))
                {
                    recovered_item = self.settings.compact.recover_compact_item(one);
                }
                turn.items.retain(|i| i["type"] != "contextCompaction");
            }
            self.recover_turn(turn, &live, now_ms, out)?;
        }
        if let Some(latest) = batch.turns.first()
            && latest.status == "inProgress"
            && self.active_turn.is_none()
            && self.last_completed_turn.as_ref() != Some(&latest.id)
            && thread["status"]["type"] == "active"
        {
            // No observed start time survives the gap. The start makes
            // the confirmed running turn stoppable by its own ID,
            // including on a containment failure below.
            self.turn_started(&json!({"turn":{"id":latest.id}}), out)?;
        }
        if self.input.pending_client_id().is_some() {
            return Err("Codex did not confirm delivery. Check the conversation before sending that message again.".into());
        }
        let root = self.root.as_deref().ok_or(INVALID)?;
        check_activity(
            &thread["status"],
            self.active_turn.as_deref(),
            |turn, flag| self.requests.covers_wait(root, turn, flag),
        )?;
        // A live completion can overtake the item pages. Never use
        // them alone to dispatch an interrupt.
        if recovered_item {
            self.interrupt_compact(now_ms, out)?;
        }
        // No read-only history or metadata reply carries the effective
        // policy. A live settings report can follow the last read, too.
        if verified {
            self.finish_recovery(now_ms, out);
        } else {
            self.recovery.as_mut().ok_or(INVALID)?.history_checked = true;
        }
        Ok(())
    }

    /// Only a verified report for this root counts. Check time here as
    /// well as on the timer so a late line can't win a scheduling race.
    pub(super) fn recovery_settings(
        &mut self,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if let Some(scan) = &mut self.recovery {
            if now_ms >= scan.deadline {
                return Err(UNVERIFIED.into());
            }
            if scan.history_checked {
                self.finish_recovery(now_ms, out);
            } else {
                scan.settings_verified = true;
            }
        }
        Ok(())
    }

    /// The final read follows Compact on the same ordered stdin. By
    /// the time its reply and verified settings have both arrived,
    /// the earlier write has reached the peer even if its reply was
    /// lost. An idle root ends the wait but proves no outcome.
    fn finish_recovery(&mut self, now_ms: u64, out: &mut Effects) {
        self.recovery = None;
        if self.active_turn.is_none() && self.settings.compact.start.is_some() {
            self.finish_compact(super::CompactStatus::Uncertain, out);
        }
        self.release(now_ms, out);
    }

    /// Only an exact echoed client ID can settle a missing prompt result
    /// or show that Codex read an accepted steer. A start opens its turn,
    /// so settle it first. Each steer gets its row at its place in the
    /// history. One that history doesn't have keeps waiting.
    /// The prompt ledger already owns its text, attachments and identity.
    /// Neither legacy messages nor unrelated history get new prompt rows.
    fn recover_turn(
        &mut self,
        turn: &Turn,
        live: &BTreeSet<String>,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if self.input.starting() {
            self.recover_receipt(turn, None, now_ms, out)?;
        }
        for item in turn.items.iter().rev() {
            if item["type"] == "userMessage"
                && let Some(client) = item["clientId"].as_str()
            {
                self.recover_receipt(turn, Some(client), now_ms, out)?;
            }
            turn.project(item, live, &mut self.projection, self.run_tag, out);
        }
        if self.active_turn.as_ref() != Some(&turn.id) {
            return Ok(());
        }
        if turn.status != "inProgress" {
            // Live completions retire callbacks in notification(). A
            // recovered completion has the same effect for this turn
            // only. No history item can propose an edit for approval.
            let root = self.root.as_deref().ok_or(INVALID)?;
            self.requests
                .retain_active(|thread, id| thread != root || id != turn.id, out);
            // A live completion already said how the turn ended.
            if !self.finish_held() {
                self.turn_completed(
                    &json!({"turn":{"id":turn.id,"status":turn.status}}),
                    now_ms,
                    out,
                )?;
            }
        }
        // A completion held for this merge has waited long enough: every
        // steer the history shows has its row. The page can predate that
        // completion and still call the turn running. The scan always
        // covers a turn that was open at the gap, so none is left behind.
        self.end_finished(out);
        Ok(())
    }

    /// Settle the prompt that history shows. `steer` is the client ID of
    /// the message at hand, or None for a start found anywhere in the turn.
    fn recover_receipt(
        &mut self,
        turn: &Turn,
        steer: Option<&str>,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let current = self.active_turn.as_ref() == Some(&turn.id);
        if let Some(client) = steer
            && current
            && self.input.steer_read(client, out)
        {
            return Ok(());
        }
        let Some(pending) = self.input.pending_client_id() else {
            return Ok(());
        };
        if !match steer {
            Some(client) => client == pending,
            None => turn.contains_prompt(pending),
        } {
            return Ok(());
        }
        let index = self
            .pending
            .iter()
            .position(|p| matches!(p.call, Call::Steer | Call::TurnStart))
            .ok_or(INVALID)?;
        let call = self.pending.remove(index).call;
        if call == Call::Steer && !current {
            return Err(INVALID.into());
        }
        let evidence = json!({"turnId":turn.id,"turn":{"id":turn.id}});
        self.input_reply(call, Ok(&evidence), true, now_ms, out)
    }
}

/// The history endpoint doesn't authenticate an outstanding callback.
/// If Codex still waits but we have no matching live request, the user
/// has no way to answer it. Never manufacture an approval from history.
fn check_activity(
    status: &Value,
    active: Option<&str>,
    covers: impl Fn(&str, &str) -> bool,
) -> Result<(), String> {
    match (status["type"].as_str(), active) {
        (Some("idle"), None) => Ok(()),
        (Some("active"), Some(turn)) => {
            let flags = status["activeFlags"].as_array().ok_or(INVALID)?;
            for flag in flags {
                let flag = flag.as_str().ok_or(INVALID)?;
                if !matches!(flag, "waitingOnApproval" | "waitingOnUserInput")
                    || !covers(turn, flag)
                {
                    return Err("Codex is waiting for a decision Farhelm could not recover.".into());
                }
            }
            Ok(())
        }
        _ => Err("Farhelm could not verify which Codex turn is running.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::direct_agent::DirectAgentOutput as Event;

    /// Project a whole turn in the order recovery does.
    fn project(
        turn: &Turn,
        live: &BTreeSet<String>,
        projection: &mut projection::Projection,
        out: &mut Effects,
    ) {
        for item in turn.items.iter().rev() {
            turn.project(item, live, projection, 4, out);
        }
    }

    /// Both lists can repeat a boundary item. The cursor for one turn
    /// must never leak to the next one, nor a summary into the pane.
    #[test]
    fn descending_pages_stop_at_the_open_turn_and_merge_by_both_ids() {
        let mut recovery = Recovery::new(Boundary::Open("a".into()), 1);
        let mut page = |read, value: Value| recovery.page(read, &value, 2).unwrap().unwrap();
        let b = json!({"id":"b","status":"inProgress","items":[{"type":"agentMessage","text":"summary"}]});
        let a = json!({"id":"a","status":"completed"});
        assert_eq!(
            page(
                Read::Turns,
                json!({"data":[b],"nextCursor":"older","backwardsCursor":"newer"})
            ),
            turns(Some("older"))
        );
        let (read, params) = page(
            Read::Turns,
            json!({"data":[b,a,{"id":"before"}],"nextCursor":"ignored"}),
        );
        assert_eq!(read, Read::Items);
        assert_eq!(params["turnId"], "b");
        assert_eq!(params["sortDirection"], "desc");
        assert!(params["cursor"].is_null());

        let entry = |turn: &str, key: &str| json!({"turnId":turn,"item":{"id":key,"type":"agentMessage","text":format!("{turn}-{key}")}});
        let (read, params) = page(
            Read::Items,
            json!({"data":[entry("b","2")],"nextCursor":"more","backwardsCursor":"wrong"}),
        );
        assert_eq!(read, Read::Items);
        assert_eq!(params["cursor"], "more");
        let (read, params) = page(
            Read::Items,
            json!({"data":[entry("b","2"),entry("b","1")],"nextCursor":null}),
        );
        assert_eq!(read, Read::Items);
        assert_eq!(params["turnId"], "a");
        assert!(params["cursor"].is_null());
        assert_eq!(
            page(
                Read::Items,
                json!({"data":[entry("a","1")],"nextCursor":null})
            ),
            (Read::Root, json!({"includeTurns":false}))
        );

        let mut projection = projection::Projection::default();
        let mut out = Effects::default();
        for turn in recovery.batch.unwrap().turns.iter().rev() {
            project(turn, &recovery.live, &mut projection, &mut out);
        }
        let texts = out
            .events
            .iter()
            .map(|event| match event {
                Event::AssistantTextDelta {
                    text,
                    observed_at_ms: None,
                    ..
                } => text.as_str(),
                _ => panic!("unexpected history event: {event:?}"),
            })
            .collect::<Vec<_>>();
        assert_eq!(texts, ["a-1", "b-1", "b-2"]);
    }

    /// A second start after a gap can carry accumulated text. Preserve
    /// the original answer's key and don't roll back a newer live start.
    /// A hidden answer is an exception even on a repeated page boundary.
    #[test]
    fn live_snapshots_win_except_for_a_withdrawal() {
        let mut projection = projection::Projection::default();
        let mut out = Effects::default();
        let answer = |text: &str| json!({"id":"m","type":"agentMessage","text":text});
        projection.snapshot(4, "t", &answer("first"), false, &mut out);
        let [Event::AssistantTextDelta { item_id, .. }] = out.events.as_slice() else {
            panic!()
        };
        let key = item_id.clone();
        out.events.clear();
        projection.end(4, &mut out);
        let mut turn = Turn {
            id: "t".into(),
            status: "inProgress".into(),
            items: vec![answer("first part")],
        };
        project(&turn, &BTreeSet::new(), &mut projection, &mut out);
        assert!(
            matches!(out.events.as_slice(), [Event::AssistantTextDelta {item_id,replace:true,text,..}] if item_id == &key && text == "first part")
        );
        out.events.clear();
        let mut recovery = Recovery::new(Boundary::Open("t".into()), 1);
        let params = json!({"turnId":"t","item":answer("first part, continued")});
        recovery.observe("item/started", &params).unwrap();
        assert!(projection.notification(4, "item/started", &params, &mut out));
        assert_eq!(out.events.len(), 1);
        out.events.clear();
        project(&turn, &recovery.live, &mut projection, &mut out);
        assert!(out.events.is_empty());
        turn.items[0]["moderation"] = json!({"display":{"mode":"hide","version":1}});
        project(&turn, &recovery.live, &mut projection, &mut out);
        assert!(
            matches!(out.events.as_slice(), [Event::AssistantTextDelta {item_id,replace:true,text,..}] if item_id == &key && text.is_empty())
        );
    }

    /// The turn ending proves neither a command's exit nor its success.
    /// A real exit recovered without a start is still useful, undated.
    #[test]
    fn only_a_completed_command_gets_an_orphan_finish() {
        let mut projection = projection::Projection::default();
        let mut out = Effects::default();
        let turn = Turn {
            id: "t".into(),
            status: "interrupted".into(),
            items: vec![
                json!({"type":"commandExecution","id":"p","command":"false","exitCode":1,"status":"failed"}),
                json!({"type":"commandExecution","id":"q","command":"server","status":"inProgress"}),
            ],
        };
        project(&turn, &BTreeSet::new(), &mut projection, &mut out);
        assert!(matches!(out.events.as_slice(), [
            Event::ToolCallStarted {id,started_at_ms:None,..},
            Event::ToolCallFinished {id:end,finished_at_ms:None,exit_code:Some(1),..}
        ] if id == end));
    }

    /// An interrupted read may be repeated. A mutation and its evidence
    /// stay in the ordinary prompt ledger. Never save raw history pages.
    #[test]
    fn adoption_keeps_the_budget_and_discards_uncommitted_history() {
        let mut r = Recovery::new(Boundary::Fresh, 7);
        r.page(
            Read::Turns,
            &json!({"data":[{"id":"t","status":"completed"}],"nextCursor":null}),
            10,
        )
        .unwrap();
        let items = json!({"data":[{"turnId":"t","item":{"id":"r","type":"reasoning",
            "summary":["private summary"],"content":["private reasoning"]}}],"nextCursor":"older"});
        r.page(Read::Items, &items, 20).unwrap();
        let checkpoint = serde_json::to_string(&r).unwrap();
        assert!(!checkpoint.contains("private"));
        assert!(!format!("{r:?}").contains("private"));
        let mut adopted: Recovery = serde_json::from_str(&checkpoint).unwrap();
        adopted.validate(Some(7 + RECOVERY_MS)).unwrap();
        assert_eq!(
            adopted
                .page(Read::Items, &json!({"data":[],"nextCursor":null}), 21)
                .unwrap(),
            Some(turns(None))
        );
        assert_eq!(adopted.pages, 3);
        assert!(adopted.bytes > r.bytes);
        assert!(
            adopted
                .page(Read::Turns, &Value::Null, 7 + RECOVERY_MS)
                .is_err()
        );
    }

    /// Neither a cursor loop nor an unexpected turn may open an
    /// unbounded history import, especially after a named resume.
    #[test]
    fn a_missing_anchor_or_wrong_turn_cannot_extend_the_scan() {
        let mut r = Recovery::new(Boundary::After("a".into()), 1);
        let looping = json!({"data":[],"nextCursor":"again"});
        for _ in 0..MAX_PAGES {
            assert_eq!(
                r.page(Read::Turns, &looping, 2).unwrap(),
                Some(turns(Some("again")))
            );
        }
        assert!(r.page(Read::Turns, &looping, 2).is_err());
        let mut r = Recovery::new(Boundary::After("a".into()), 1);
        assert!(
            r.page(Read::Turns, &json!({"data":[],"nextCursor":null}), 2)
                .is_err()
        );
        let mut r = Recovery::new(Boundary::Resumed, 1);
        let done = json!({"data":[{"id":"old","status":"completed"}],"nextCursor":"older"});
        assert_eq!(
            r.page(Read::Turns, &done, 2).unwrap(),
            Some((Read::Root, json!({"includeTurns":false})))
        );
        assert!(r.batch.unwrap().turns.is_empty());
        let mut r = Recovery::new(Boundary::Fresh, 1);
        r.page(
            Read::Turns,
            &json!({"data":[{"id":"a","status":"inProgress"}],"nextCursor":null}),
            2,
        )
        .unwrap();
        let foreign = json!({"data":[{"turnId":"b","item":{"id":"1","type":"userMessage","clientId":"same"}}],"nextCursor":null});
        assert!(r.page(Read::Items, &foreign, 3).is_err());
        r.bytes = MAX_BYTES;
        assert!(
            r.page(Read::Items, &json!({"data":[],"nextCursor":null}), 4)
                .is_err()
        );
    }

    /// A new prompt can have the same contents as an earlier one. The
    /// app's ID and the server's item ID are both wrong for settlement.
    #[test]
    fn a_delivery_receipt_is_the_client_id_of_a_user_message() {
        let mut batch = Batch::default();
        let turn = json!({"id":"t","status":"completed"});
        assert!(
            batch
                .headers(&[turn], &Boundary::Pending("opaque".into()))
                .unwrap()
        );
        let messages = [
            json!({"turnId":"t","item":{"id":"opaque","clientId":"older","type":"userMessage","content":["same"]}}),
            json!({"turnId":"t","item":{"id":"b","clientId":"opaque","type":"agentMessage"}}),
        ];
        batch.add_items(&messages).unwrap();
        assert!(!batch.turns[0].contains_prompt("opaque"));
        let evidence = json!({"turnId":"t","item":{"id":"c","clientId":"opaque","type":"userMessage","content":["same"]}});
        batch.add_items(&[evidence]).unwrap();
        assert!(batch.turns[0].contains_prompt("opaque"));
        let mut out = Effects::default();
        project(
            &batch.turns[0],
            &BTreeSet::new(),
            &mut projection::Projection::default(),
            &mut out,
        );
        assert!(
            !out.events
                .iter()
                .any(|e| matches!(e, Event::UserPrompt { .. }))
        );
    }

    /// A status flag can confirm a live callback is needed but can never
    /// reconstruct it. A different kind of question cannot fill the hole.
    #[test]
    fn active_flags_require_a_live_decision_on_the_same_turn() {
        let status = json!({"type":"active","activeFlags":["waitingOnApproval"]});
        let covers = |turn: &str, flag: &str| turn == "t" && flag == "waitingOnApproval";
        assert!(check_activity(&status, Some("t"), covers).is_ok());
        assert!(check_activity(&status, Some("old"), covers).is_err());
        assert!(
            check_activity(
                &json!({"type":"active","activeFlags":["waitingOnUserInput"]}),
                Some("t"),
                covers
            )
            .is_err()
        );
        assert!(check_activity(&json!({"type":"idle"}), Some("t"), covers).is_err());
        assert!(check_activity(&json!({"type":"notLoaded"}), None, covers).is_err());
    }
}
