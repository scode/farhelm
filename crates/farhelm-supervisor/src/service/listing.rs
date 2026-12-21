//! `ListSessions`'s answer: the supervisor's whole session set in one
//! reply, ordered, cut at [`LIST_SESSIONS_CAP`], and described live.
//!
//! There is no page walk here, by contract. R-H5R6G and R-BC26T fix the
//! fleet this product is for at tens of sessions and say the
//! list is served WHOLE up to a fixed cap at every layer — no cursors, no
//! page sizes, no byte budgets. What this module owns is therefore small:
//! the order that decides WHICH rows survive the cap ([`list_order_key`]),
//! the cut itself ([`order_and_cut`]), and the live description of every
//! row that made it ([`list_all`]).
//!
//! [`list_all`] is the seam `handle_list_sessions` sits behind. It does the
//! whole of what a list request DOES — snapshot, order, cut, and describe
//! live and cached state — and none of how it answers:
//! no reply channel, no transport, no `req_id`. That is what lets the
//! listing be reasoned about, and tested, without a socket in sight.

use super::core::{SessionEntry, Supervisor, find_host_tab};
use super::status::entry_info;
use crate::procs::{self, ProcessState, ProcessTable, TerminalAnchor};
use farhelm_proto::{LIST_SESSIONS_CAP, SessionInfo};
use std::sync::Arc;

/// The order a `SessionList` reply is in, and the order that decides
/// which rows survive the cap: creation time descending, with session id
/// ASCENDING as the tiebreak. Newest first, so a fleet past
/// [`LIST_SESSIONS_CAP`] loses its OLDEST sessions from view rather than
/// an arbitrary slice — the sessions a person is least likely to be
/// looking for.
///
/// The tiebreak DIRECTION is pinned by the protocol contract, not a free
/// choice of this build: `ControlMsg::SessionList`'s own docs
/// (`farhelm-proto`) specify "session id ascending as the tiebreak", so
/// this function's ordering must match that wording exactly, not merely
/// produce SOME fixed relative order for same-second creations.
///
/// `std::cmp::Reverse` on `created_at` is what turns "descending time,
/// ascending id" into a single ordinary ascending comparison other code
/// can sort by directly, rather than writing a hand-rolled
/// `Ordering::then_with` at every call site.
fn list_order_key(info: &SessionInfo) -> (std::cmp::Reverse<i64>, &str) {
    (std::cmp::Reverse(info.created_at), info.id.as_str())
}

/// Sort `items` into [`list_order_key`] order and keep the first
/// [`LIST_SESSIONS_CAP`]; the flag says whether anything was cut.
///
/// Generic over the item so the cut can be pinned on bare `SessionInfo`s
/// in tests while production runs it over `Arc<SessionEntry>`s; `info`
/// is how an item exposes the record the order reads. The flag is true
/// only when rows were actually dropped — a fleet that lands exactly on
/// the cap is complete, and saying otherwise would make every client
/// show a "could not read to the end" notice over a list it did read to
/// the end.
fn order_and_cut<T>(mut items: Vec<T>, info: impl Fn(&T) -> &SessionInfo) -> (Vec<T>, bool) {
    items.sort_by(|a, b| list_order_key(info(a)).cmp(&list_order_key(info(b))));
    let truncated = items.len() > LIST_SESSIONS_CAP;
    items.truncate(LIST_SESSIONS_CAP);
    (items, truncated)
}

/// One row of a listing before it is described: a session on the map, whose
/// row this pass computes, or a session mid-restart, whose row the restart
/// path already holds (see [`list_all`]).
enum Listed {
    Live(Arc<SessionEntry>),
    /// Boxed: a row is several hundred bytes, the live variant one pointer.
    Held(Box<SessionInfo>),
}

impl Listed {
    /// The row the listing orders by: the entry's own, or the held one.
    fn info(&self) -> &SessionInfo {
        match self {
            Listed::Live(entry) => &entry.info,
            Listed::Held(row) => row.as_ref(),
        }
    }
}

/// What one `ListSessions` answers with, before it is put in a frame: the
/// rows that survived the cap, freshly described, and whether the cap
/// dropped any.
pub(crate) struct ListReply {
    pub(crate) sessions: Vec<SessionInfo>,
    pub(crate) truncated: bool,
}

/// Answer from the last reconciliation, with each host's current exit and tab state.
///
/// Lists never sample screens, apply reports, read launch artifacts or commit
/// outcomes. Resume readiness, launch-error classification and notification
/// resolution may therefore lag by one nominal two-second tick. A launch
/// artifact read failure leaves lists available; the ticker logs and retries it.
pub(crate) async fn list_all(sup: &Supervisor) -> anyhow::Result<ListReply> {
    // The lock's own critical section is just the snapshot — clone every
    // `Arc<SessionEntry>` — nothing more: sorting and cutting the clone
    // happen AFTER the guard drops, so a request never holds
    // `sup.sessions` (and therefore blocks every OTHER connection's
    // create/list/stop/delete) for longer than the clone. No index over
    // the map, deliberately: the fleet is small enough that sorting a
    // snapshot per request is cheaper than the bookkeeping an index would
    // cost on every create and delete, and R-BC26T asks for none.
    //
    // The cut happens BEFORE any entry is status-annotated: the per-entry
    // reply construction below is not free, and past the cap it would be work
    // for rows the reply cannot carry.
    //
    // Sessions mid-restart are off the map but still listed, from the rows
    // the restart path holds for them (`Supervisor::restarting_rows`, read
    // under the same lock that keeps it in step with the map). A held row
    // keeps its status, with its tabs treated as busy. No exit observation runs on
    // it, because its terminal is being replaced and anything read from it
    // now would describe the run being replaced as having just ended.
    let (snapshot, held): (Vec<Arc<SessionEntry>>, Vec<SessionInfo>) = {
        let sessions = sup.sessions.lock().await;
        let held = sup
            .restarting_rows
            .lock()
            .expect("restarting-rows mutex poisoned")
            .iter()
            .filter(|(id, _)| !sessions.contains_key(*id))
            .map(|(_, row)| row.clone())
            .collect();
        (sessions.values().cloned().collect(), held)
    };
    let listed: Vec<Listed> = snapshot
        .into_iter()
        .map(Listed::Live)
        .chain(held.into_iter().map(|row| Listed::Held(Box::new(row))))
        .collect();
    let (listed, truncated) = order_and_cut(listed, Listed::info);
    let mut sessions: Vec<SessionInfo> = listed
        .iter()
        .map(|row| match row {
            Listed::Live(entry) => entry_info(entry),
            Listed::Held(held) => held.as_ref().clone(),
        })
        .collect();
    sample_tabs(&listed, &mut sessions).await;
    let sessions = sup.store.project_checkout_metadata(sessions).await?;
    *sup.last_listed.lock().expect("last-listed mutex poisoned") = sessions
        .iter()
        .map(|row| (row.id.clone(), row.clone()))
        .collect();
    Ok(ListReply {
        sessions,
        truncated,
    })
}

/// Start every listed tab busy and clear only those we could verify. A held
/// row might still have the previous listing's idle result. A live row may
/// have lost a tab between entry_info and the lookup by id.
async fn sample_tabs(listed: &[Listed], sessions: &mut [SessionInfo]) {
    let mut anchors = Vec::new();
    for (row, (source, session)) in listed.iter().zip(sessions.iter_mut()).enumerate() {
        for (index, tab) in session.tabs.iter_mut().enumerate() {
            tab.has_running_children = true;
            if let Listed::Live(entry) = source
                && let Some(host_tab) = find_host_tab(&entry.session.host_tabs, &tab.id)
                && !host_tab.end_failed
                && let Some(anchor) = host_tab.host.status().anchor()
            {
                anchors.push((row, index, anchor));
            }
        }
    }
    if anchors.is_empty() {
        return;
    }

    // Keep both the walk and individual child reads off the runtime. A
    // skipped process could be any tab's child, so even a partial failure
    // leaves the whole sample busy.
    let idle = tokio::task::spawn_blocking(move || {
        let Ok((table, errors)) =
            procs::tab_snapshot(anchors.iter().map(|(_, _, anchor)| anchor.pid))
        else {
            return Vec::new();
        };
        if !errors.is_empty() {
            return Vec::new();
        }
        anchors.retain(|&(_, _, anchor)| {
            shell_idle(anchor, &table, procs::tab_child)
                && procs::tab_children_accounted_for(anchor.pid, &table)
        });
        anchors
    })
    .await;
    for (row, index, _) in idle.unwrap_or_default() {
        sessions[row].tabs[index].has_running_children = false;
    }
}

/// Check the children visible in the snapshot. The table lacks state, so
/// only a second read of the same child can excuse it as a zombie. Before
/// reporting idle the caller also checks for children outside this table.
pub(super) fn shell_idle(
    anchor: TerminalAnchor,
    table: &ProcessTable,
    read: impl Fn(u32) -> Result<Option<(u32, u64, ProcessState)>, String>,
) -> bool {
    let Some(start) = anchor.start else {
        return false;
    };
    if !matches!(table.get(&anchor.pid), Some((_, token)) if *token == start) {
        return false;
    }
    table.iter().all(|(&pid, &(parent, token))| {
        parent != anchor.pid
            || matches!(read(pid), Ok(Some((ppid, actual, ProcessState::Zombie)))
                if ppid == parent && actual == token)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::{RestartOffer, SessionStatus};

    /// A recycled shell pid or an unreadable child must never look idle.
    /// A confirmed zombie cannot run again, even if the shell delays reaping it.
    #[farhelm_testtrace::test]
    fn only_verified_zombies_are_ignored() {
        let shell = TerminalAnchor {
            pid: 3,
            start: Some(9),
        };
        let mut table = ProcessTable::from([(3, (2, 9)), (4, (2, 11))]);
        assert!(shell_idle(shell, &table, |_| unreachable!()));
        for start in [None, Some(8)] {
            assert!(!shell_idle(
                TerminalAnchor { start, ..shell },
                &table,
                |_| unreachable!()
            ));
        }
        table.insert(5, (3, 12));
        assert!(shell_idle(shell, &table, |pid| {
            assert_eq!(pid, 5);
            Ok(Some((3, 12, ProcessState::Zombie)))
        }));
        for reading in [
            Err("unreadable".into()),
            Ok(None),
            Ok(Some((3, 13, ProcessState::Zombie))),
            Ok(Some((3, 12, ProcessState::Running))),
        ] {
            assert!(!shell_idle(shell, &table, |_| reading.clone()));
        }
    }

    /// A restart can hold a previously idle listing across process changes.
    /// A held tab cannot provide a fresh negative sample.
    #[farhelm_testtrace::test]
    async fn held_tabs_are_busy() {
        let mut row = fake_session("s", 1);
        row.tabs.push(farhelm_proto::TabInfo {
            id: "t".into(),
            has_running_children: false,
        });
        let mut rows = [row.clone()];
        sample_tabs(&[Listed::Held(Box::new(row))], &mut rows).await;
        assert!(rows[0].tabs[0].has_running_children);
    }

    /// A minimal, distinct `SessionInfo` for the cut's own tests — distinct
    /// ids so a cut that drops the wrong entries (rather than merely the
    /// wrong COUNT) would still be caught.
    fn fake_session(id: &str, created_at: i64) -> SessionInfo {
        SessionInfo {
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            screen_yolo: false,
            claude_trust_prompt: false,
            workspace_trust_prompt: false,
            agent_kind: farhelm_proto::AgentKind::Generic,
            parent: None,
            id: id.to_string(),
            title: "x".to_string(),
            created_at,
            last_activity_at: created_at,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/tmp".to_string(),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: SessionStatus::Running,
            annotation: None,
            restart_offer: RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        }
    }

    /// The reply's order is the protocol's: creation time descending, id
    /// ascending on ties. Pinned on the pure cut rather than through the
    /// handler because the same order decides what the cap drops, so a
    /// wrong tiebreak here would silently change WHICH sessions a fleet
    /// past the cap loses.
    #[farhelm_testtrace::test]
    fn the_order_is_newest_first_with_ids_ascending_on_ties() {
        let items = vec![
            fake_session("b", 10),
            fake_session("a", 10),
            fake_session("c", 30),
            fake_session("d", 20),
        ];
        let (ordered, truncated) = order_and_cut(items, |s| s);
        let ids: Vec<&str> = ordered.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["c", "d", "a", "b"]);
        assert!(!truncated, "nothing near the cap was cut");
    }

    /// The cap keeps the NEWEST rows and says so; a fleet that lands
    /// exactly on the cap is complete. Both halves matter to what a client
    /// shows: the flag is the only thing behind R-39S32's "could not read
    /// to the end" notice, so a false positive at the boundary would put
    /// that notice over a list the client did read to the end, and a cut
    /// that kept the oldest rows would hide exactly the sessions a person
    /// is looking for.
    #[farhelm_testtrace::test]
    fn the_cap_keeps_the_newest_rows_and_flags_only_a_real_cut() {
        let at_cap: Vec<SessionInfo> = (0..LIST_SESSIONS_CAP)
            .map(|i| fake_session(&format!("s{i:04}"), i as i64))
            .collect();
        let (kept, truncated) = order_and_cut(at_cap, |s| s);
        assert_eq!(kept.len(), LIST_SESSIONS_CAP);
        assert!(!truncated, "landing exactly on the cap is not a cut");

        let past_cap: Vec<SessionInfo> = (0..=LIST_SESSIONS_CAP)
            .map(|i| fake_session(&format!("s{i:04}"), i as i64))
            .collect();
        let (kept, truncated) = order_and_cut(past_cap, |s| s);
        assert!(truncated, "one row past the cap is a cut");
        assert_eq!(kept.len(), LIST_SESSIONS_CAP);
        assert_eq!(
            kept.first().map(|s| s.created_at),
            Some(LIST_SESSIONS_CAP as i64),
            "the newest row survives"
        );
        assert!(
            kept.iter().all(|s| s.created_at > 0),
            "the oldest row is the one dropped"
        );
    }
}
