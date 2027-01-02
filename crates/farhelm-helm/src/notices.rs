//! Shared notices keep conditions and finished events independently of a session.
//!
//! A successful forwarded trash read supplies evidence, rather than a new
//! observer. Stable condition keys retain read state across repeated failures;
//! only a capable listing's authoritative absence resolves them. Request gates
//! order different clients' observations without blocking session refreshes.

use crate::store::{HelmStore, HostId};
use crate::{AppState, http_error, manager};
use anyhow::Context;
use axum::extract::State;
use axum::response::IntoResponse;
use farhelm_proto::notices::{LateAction, LateOutcome, LateProblem};
use farhelm_proto::{CheckoutTrashListing, LIST_SESSIONS_CAP};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};

/// The original trash-only table, used by the schema 81 upgrade.
pub(crate) const TRASH_ONLY_SCHEMA: &str = "
    CREATE TABLE notices (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        host_id INTEGER NOT NULL REFERENCES hosts (id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (kind = 'stuck_trash'),
        condition_key TEXT NOT NULL,
        raised_at INTEGER NOT NULL,
        read INTEGER NOT NULL CHECK (read IN (0, 1)),
        resolved INTEGER NOT NULL CHECK (resolved IN (0, 1)),
        content TEXT NOT NULL,
        UNIQUE (host_id, kind, condition_key)
    ) STRICT;
";

/// The schema introduced for session ceilings, before desktop PATH notices.
/// The older upgrade must keep its historical shape as new kinds are added.
const SESSION_LIMIT_SCHEMA: &str = "
    CREATE TABLE notices (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        host_id INTEGER REFERENCES hosts (id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (
            (kind IN ('stuck_trash', 'host_session_limit') AND host_id IS NOT NULL)
            OR (kind = 'fleet_session_limit' AND host_id IS NULL)
        ),
        condition_key TEXT NOT NULL,
        raised_at INTEGER NOT NULL,
        read INTEGER NOT NULL CHECK (read IN (0, 1)),
        resolved INTEGER NOT NULL CHECK (resolved IN (0, 1)),
        content TEXT NOT NULL,
        UNIQUE (host_id, kind, condition_key)
    ) STRICT;
    CREATE UNIQUE INDEX notices_app_condition ON notices (kind, condition_key) WHERE host_id IS NULL;
";

/// The notices table as it stood before the late Delete notice kind. The upgrade step that added the desktop
/// login-path notice rebuilds to exactly this, so a database passing through that step matches what that release
/// created. The late Delete step then rebuilds to [`LATE_DELETE_SCHEMA`].
const DESKTOP_PATH_SCHEMA: &str = "
    CREATE TABLE notices (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        host_id INTEGER REFERENCES hosts (id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (
            (kind IN ('stuck_trash', 'host_session_limit') AND host_id IS NOT NULL)
            OR (kind IN ('fleet_session_limit', 'desktop_login_path_unavailable') AND host_id IS NULL)
        ),
        condition_key TEXT NOT NULL,
        raised_at INTEGER NOT NULL,
        read INTEGER NOT NULL CHECK (read IN (0, 1)),
        resolved INTEGER NOT NULL CHECK (resolved IN (0, 1)),
        content TEXT NOT NULL,
        UNIQUE (host_id, kind, condition_key)
    ) STRICT;
    CREATE UNIQUE INDEX notices_app_condition ON notices (kind, condition_key) WHERE host_id IS NULL;
";

/// The table added by the late Delete migration. Keep this constraint at its historical shape.
const LATE_DELETE_SCHEMA: &str = "
    CREATE TABLE notices (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        host_id INTEGER REFERENCES hosts (id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (
            (kind IN ('stuck_trash', 'host_session_limit', 'late_delete') AND host_id IS NOT NULL)
            OR (kind IN ('fleet_session_limit', 'desktop_login_path_unavailable') AND host_id IS NULL)
        ),
        condition_key TEXT NOT NULL,
        raised_at INTEGER NOT NULL,
        read INTEGER NOT NULL CHECK (read IN (0, 1)),
        resolved INTEGER NOT NULL CHECK (resolved IN (0, 1)),
        content TEXT NOT NULL,
        UNIQUE (host_id, kind, condition_key)
    ) STRICT;
    CREATE UNIQUE INDEX notices_app_condition ON notices (kind, condition_key) WHERE host_id IS NULL;
";

/// The table as the announcement notice migration left it, before blocked-agent notices. Keep it at its historical
/// shape: the announcement step rebuilds to exactly this.
const NEW_ANNOUNCEMENT_SCHEMA: &str = "
    CREATE TABLE notices (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        host_id INTEGER REFERENCES hosts (id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (
            (kind IN ('stuck_trash', 'host_session_limit', 'late_delete') AND host_id IS NOT NULL)
            OR (kind IN ('fleet_session_limit', 'desktop_login_path_unavailable', 'new_announcement') AND host_id IS NULL)
        ),
        condition_key TEXT NOT NULL,
        raised_at INTEGER NOT NULL,
        read INTEGER NOT NULL CHECK (read IN (0, 1)),
        resolved INTEGER NOT NULL CHECK (resolved IN (0, 1)),
        content TEXT NOT NULL,
        UNIQUE (host_id, kind, condition_key)
    ) STRICT;
    CREATE UNIQUE INDEX notices_app_condition ON notices (kind, condition_key) WHERE host_id IS NULL;
";

/// Schema 104 through 119. Upgrading an older database still needs the
/// original set of kinds before later migrations can act on its rows.
const AGENT_BLOCKED_SCHEMA: &str = "
    CREATE TABLE notices (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        host_id INTEGER REFERENCES hosts (id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (
            (kind IN ('stuck_trash', 'host_session_limit', 'late_delete', 'agent_blocked') AND host_id IS NOT NULL)
            OR (kind IN ('fleet_session_limit', 'desktop_login_path_unavailable', 'new_announcement') AND host_id IS NULL)
        ),
        condition_key TEXT NOT NULL,
        raised_at INTEGER NOT NULL,
        read INTEGER NOT NULL CHECK (read IN (0, 1)),
        resolved INTEGER NOT NULL CHECK (resolved IN (0, 1)),
        content TEXT NOT NULL,
        UNIQUE (host_id, kind, condition_key)
    ) STRICT;
    CREATE UNIQUE INDEX notices_app_condition ON notices (kind, condition_key) WHERE host_id IS NULL;
";

/// App-wide conditions have one identity per kind and key via the partial
/// index, since SQLite treats NULLs as distinct in the table constraint.
/// AUTOINCREMENT keeps a stale panel's IDs from naming later notices.
///
/// `agent_blocked` is a retired kind: schema 104 admitted it for `farhelm
/// agent notify`, and schema 105 moved that report onto the session itself
/// (`store::session_blocked`) and deleted its rows. Admit any leftovers
/// through the rebuild so [`read_notices`] can keep skipping them.
pub(crate) const SCHEMA: &str = "
    CREATE TABLE notices (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        host_id INTEGER REFERENCES hosts (id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (
            (kind IN ('stuck_trash', 'host_session_limit', 'late_delete', 'agent_blocked') AND host_id IS NOT NULL)
            OR (kind IN ('fleet_session_limit', 'desktop_login_path_unavailable', 'new_announcement',
                         'agent_environment_launch_failed') AND host_id IS NULL)
        ),
        condition_key TEXT NOT NULL,
        raised_at INTEGER NOT NULL,
        read INTEGER NOT NULL CHECK (read IN (0, 1)),
        resolved INTEGER NOT NULL CHECK (resolved IN (0, 1)),
        content TEXT NOT NULL,
        UNIQUE (host_id, kind, condition_key)
    ) STRICT;
    CREATE UNIQUE INDEX notices_app_condition ON notices (kind, condition_key) WHERE host_id IS NULL;
";

/// Preserve trash history and even IDs already cleared by a panel. Other
/// clients may still hold marks for them. Seed host notices from cut caches
/// so an unreachable host gets the same notice as one that just refreshed.
pub(crate) fn upgrade_session_limits(tx: &rusqlite::Transaction<'_>) -> anyhow::Result<()> {
    let needs_rebuild: bool = tx.query_row(
        "SELECT \"notnull\" FROM pragma_table_info('notices') WHERE name = 'host_id'",
        [],
        |row| row.get(0),
    )?;
    if needs_rebuild {
        rebuild_notices(tx, SESSION_LIMIT_SCHEMA)?;
    }
    let mut statement =
        tx.prepare("SELECT id FROM hosts WHERE cache_truncated AND host_identity IS NOT NULL")?;
    let hosts = statement.query_map([], |row| row.get(0))?;
    for host in hosts {
        reconcile_session_limit(tx, Some(host?), true)?;
    }
    Ok(())
}

/// Widen the set of app-wide notice kinds without changing stored history.
pub(crate) fn upgrade_desktop_login_path_notice(
    tx: &rusqlite::Transaction<'_>,
) -> anyhow::Result<()> {
    rebuild_notices(tx, DESKTOP_PATH_SCHEMA)
}

/// Add one-time cleanup notices for Deletes that finish after their reply.
pub(crate) fn upgrade_late_delete_notice(tx: &rusqlite::Transaction<'_>) -> anyhow::Result<()> {
    rebuild_notices(tx, LATE_DELETE_SCHEMA)
}

/// Widen the app-wide condition set while retaining existing notices and their IDs.
pub(crate) fn upgrade_new_announcement_notice(
    tx: &rusqlite::Transaction<'_>,
) -> anyhow::Result<()> {
    rebuild_notices(tx, NEW_ANNOUNCEMENT_SCHEMA)
}

/// Schema 104: admit host-scoped notices for agents that say they are blocked, keeping existing notices and their IDs.
/// The kind is retired since schema 105 (see [`SCHEMA`]); the step stays so older databases reach the current shape.
pub(crate) fn upgrade_agent_blocked_notice(tx: &rusqlite::Transaction<'_>) -> anyhow::Result<()> {
    rebuild_notices(tx, AGENT_BLOCKED_SCHEMA)
}

/// Schema 120 admits app-wide launch failures while preserving IDs still
/// held by open panels, even for notices cleared before this upgrade.
pub(crate) fn upgrade_agent_launch_notice(tx: &rusqlite::Transaction<'_>) -> anyhow::Result<()> {
    rebuild_notices(tx, SCHEMA)
}

/// Publish one unread reminder for the current batch in the enqueue transaction.
/// A new ID keeps an acknowledgement of an older bell frame from reading the new notice.
pub(crate) fn raise_new_announcement_notice(conn: &Connection) -> anyhow::Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
         VALUES (NULL, 'new_announcement', '', ?1, 0, 0, ?2)",
        rusqlite::params![
            raised_now(),
            serde_json::to_string(&NoticeContent::NewAnnouncement)?
        ],
    )?;
    Ok(())
}

/// Retire the reminder only after the last pending entry is recorded as shown.
/// The predicate shares the dismissal's transaction, so concurrent work cannot hide a new entry.
pub(crate) fn resolve_new_announcement_notice(conn: &Connection) -> anyhow::Result<()> {
    conn.execute(
        "UPDATE notices SET read = 1, resolved = 1
         WHERE host_id IS NULL AND kind = 'new_announcement' AND condition_key = ''
             AND resolved = 0 AND NOT EXISTS (SELECT 1 FROM announcements WHERE shown_at IS NULL)",
        [],
    )?;
    Ok(())
}

/// Rebuild a notice constraint with the same columns. Drop the old index
/// before creating its replacement, and carry the allocator high-water mark
/// so an acknowledgement for a cleared notice cannot name a future one.
fn rebuild_notices(tx: &rusqlite::Transaction<'_>, schema: &str) -> anyhow::Result<()> {
    tx.execute_batch(
        "DROP INDEX IF EXISTS notices_app_condition;
                      ALTER TABLE notices RENAME TO previous_notices;",
    )?;
    tx.execute_batch(schema)?;
    tx.execute_batch(
        "INSERT INTO notices SELECT * FROM previous_notices;
         DELETE FROM sqlite_sequence WHERE name = 'notices';
         INSERT INTO sqlite_sequence (name, seq)
             SELECT 'notices', seq FROM sqlite_sequence WHERE name = 'previous_notices';
         DROP TABLE previous_notices;",
    )?;
    Ok(())
}

// The notice shapes live in `farhelm-proto` so the GUI decodes the same types this module serves.
pub(crate) use farhelm_proto::notices::{Notice, NoticeContent};

/// Exact current panel snapshot, newest first, retained until explicit clear.
///
/// Only this wrapper stays here: the GUI decodes the [`Notice`] entries the UI channel splits out of it, never the
/// wrapper, so it is not part of the shared shape.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct Notices {
    pub(crate) notices: Vec<Notice>,
}

/// The gate exists only while a host has live or waiting trash requests.
/// Registry/cache locks cannot span these RPCs: older hosts may take minutes.
#[derive(Default)]
pub(crate) struct TrashRequests {
    gates: Mutex<HashMap<HostId, Weak<AsyncMutex<()>>>>,
    /// Retained between requests: dropping an idle gate must not erase news.
    epochs: Mutex<HashMap<HostId, u64>>,
}

impl TrashRequests {
    /// Serialize a host's reads and deletes across every caller of this helm.
    pub(crate) async fn lock(&self, host: HostId) -> OwnedMutexGuard<()> {
        let gate = {
            let mut gates = self.gates.lock().expect("trash request map poisoned");
            gates.retain(|_, gate| gate.strong_count() != 0);
            match gates.get(&host).and_then(Weak::upgrade) {
                Some(gate) => gate,
                None => {
                    let gate = Arc::new(AsyncMutex::new(()));
                    gates.insert(host, Arc::downgrade(&gate));
                    gate
                }
            }
        };
        gate.lock_owned().await
    }

    /// Compare only within this helm process; connection incarnations remount
    /// readers after restart. A status or acknowledgement changes no Trash.
    pub(crate) fn epoch(&self, host: HostId) -> u64 {
        self.epochs
            .lock()
            .expect("trash epochs poisoned")
            .get(&host)
            .copied()
            .unwrap_or(0)
    }

    /// Publish before the fleet wake, so its hosts read cannot miss this change.
    pub(crate) fn changed(&self, host: HostId) {
        let mut epochs = self.epochs.lock().expect("trash epochs poisoned");
        let epoch = epochs.entry(host).or_default();
        *epoch = epoch.wrapping_add(1);
    }
}

/// Read under one SQLite snapshot; content decoding failures are ordinary store
/// errors, never an empty panel that could acknowledge unseen conditions.
///
/// Rows of the retired `agent_blocked` kind are skipped, not decoded: no
/// [`NoticeContent`] variant reads them any more, so a row the schema 105 step
/// did not delete (a database whose version was rewound past it, say) would
/// otherwise be a decoding error that empties every client's panel.
fn read_notices(conn: &Connection, trash_host: Option<HostId>) -> anyhow::Result<Vec<Notice>> {
    let mut statement = conn.prepare(
        "SELECT id, host_id, raised_at, read, resolved, content FROM notices
         WHERE kind != 'agent_blocked' AND (?1 IS NULL OR (host_id = ?1 AND kind = 'stuck_trash'))
         ORDER BY raised_at DESC, id DESC",
    )?;
    let rows = statement.query_map([trash_host], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get::<_, bool>(3)?,
            row.get::<_, bool>(4)?,
            row.get::<_, String>(5)?,
        ))
    })?;
    rows.map(|row| {
        let (id, host, raised_at, read, resolved, content) = row?;
        Ok(Notice {
            id,
            host,
            raised_at,
            read: read || resolved,
            resolved,
            content: serde_json::from_str(&content).context("decoding shared notice")?,
        })
    })
    .collect()
}

/// Both ceiling notices follow the trash history rule. Reopening a retained
/// notice keeps the read mark set by resolution. Clearing it allows a future
/// occurrence to raise a new notice.
pub(crate) fn reconcile_session_limit(
    tx: &rusqlite::Transaction<'_>,
    host: Option<HostId>,
    reached: bool,
) -> anyhow::Result<bool> {
    let (kind, content) = match host {
        Some(_) => ("host_session_limit", NoticeContent::HostSessionLimit),
        None => ("fleet_session_limit", NoticeContent::FleetSessionLimit),
    };
    reconcile_condition(tx, host, kind, content, reached)
}

/// Keep one notice for a condition with no per-item key. Resolving marks
/// it read, so a recurrence reopens quietly unless history was cleared.
fn reconcile_condition(
    tx: &rusqlite::Transaction<'_>,
    host: Option<HostId>,
    kind: &str,
    content: NoticeContent,
    active: bool,
) -> anyhow::Result<bool> {
    let previous: Option<(i64, bool)> = tx
        .query_row(
            "SELECT id, resolved FROM notices WHERE host_id IS ?1 AND kind = ?2 AND condition_key = ''",
            rusqlite::params![host, kind],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    match previous {
        Some((id, resolved)) if resolved == active => {
            tx.execute(
                "UPDATE notices SET resolved = ?2, read = 1 WHERE id = ?1",
                rusqlite::params![id, !active],
            )?;
        }
        None if active => {
            tx.execute(
                "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                 VALUES (?1, ?2, '', ?3, 0, 0, ?4)",
                rusqlite::params![host, kind, raised_now(), serde_json::to_string(&content)?],
            )?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Bound a session title or failure reason for the bell. Never use this
/// for a copyable path (see [`clean_notice_paths`]).
/// Keep both ends. A failed Replace, for instance, names its two sessions
/// at the start and says what to do about them at the end.
pub(crate) fn bounded_late_text(text: &str) -> String {
    /// Kept at each end: ample for two session IDs and the words around them.
    const EDGE: usize = 1000;
    let length = text.chars().count();
    if length <= 2 * EDGE {
        return text.to_owned();
    }
    let head: String = text.chars().take(EDGE).collect();
    let tail: String = text.chars().skip(length - EDGE).collect();
    format!("{head} … {tail}")
}

/// First observation time for a new notice. Recurrences keep the existing date.
fn raised_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs().min(i64::MAX as u64) as i64)
}

/// Watch the same invalidations that drive the session collection. Every
/// published change to the fleet's membership has a wake here, including
/// live-only lists and host removal. A weak manager keeps this observer
/// from owning the connection lifetime while it waits.
pub(crate) fn watch_fleet_session_limit(
    manager: &Arc<manager::ConnectionManager>,
    store: &HelmStore,
) {
    let mut revisions = manager.events().subscribe();
    let manager = Arc::downgrade(manager);
    let store = store.clone();
    tokio::spawn(async move {
        loop {
            revisions.borrow_and_update();
            let Some(manager) = manager.upgrade() else {
                return;
            };
            if let Err(error) = observe_fleet_session_limit(manager, &store).await {
                tracing::warn!(%error, "could not record the app-wide session ceiling");
            }
            if revisions.changed().await.is_err() {
                return;
            }
        }
    });
}

/// Count the same decodable rows as the unfiltered merged list. Hold the store
/// transaction across the live scope and cache reads, so a durable write
/// cannot invalidate the count before we record the condition.
async fn observe_fleet_session_limit(
    manager: Arc<manager::ConnectionManager>,
    store: &HelmStore,
) -> anyhow::Result<()> {
    let events = Arc::clone(manager.events());
    let changed = store
        .conn()
        .call("app-wide session ceiling task panicked", move |conn| {
            let tx = conn.transaction()?;
            let Some((cache_hosts, live_count)) = manager.session_limit_scope() else {
                return Ok(false);
            };
            let cache = HelmStore::cached_slice_on_connection(&tx, &cache_hosts)?;
            let reached = cache.rows.len() + live_count > LIST_SESSIONS_CAP;
            let changed = reconcile_session_limit(&tx, None, reached)?;
            tx.commit()?;
            Ok(changed)
        })
        .await?;
    if changed {
        events.bump();
    }
    Ok(())
}

/// Record one ordered capable observation atomically. Issue IDs retain their
/// notice because a diagnostic is uncertainty, not evidence that files are gone.
fn record_trash(
    conn: &mut Connection,
    claim: &manager::SessionClaim,
    listing: &CheckoutTrashListing,
) -> anyhow::Result<bool> {
    if !listing.reports_retired {
        return Ok(false);
    }
    let tx = conn.transaction()?;
    let binding: Option<(String, Option<String>)> = tx
        .query_row(
            "SELECT entry_uuid, host_identity FROM hosts WHERE id = ?1",
            [claim.host],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if binding.as_ref() != Some(&(claim.entry_uuid.clone(), claim.identity.clone())) {
        return Ok(false);
    }
    let previous = read_notices(&tx, Some(claim.host))?
        .into_iter()
        .filter_map(|notice| {
            let NoticeContent::StuckTrash { checkout_id, .. } = &notice.content else {
                return None;
            };
            Some((checkout_id.clone(), notice))
        })
        .collect::<HashMap<_, _>>();
    let present: HashSet<&str> = listing
        .checkouts
        .iter()
        .map(|entry| entry.id.as_str())
        .chain(listing.issues.iter().map(|issue| issue.id.as_str()))
        .collect();
    let raised_at = raised_now();
    let mut changed = false;
    for entry in &listing.checkouts {
        let old = previous.get(&entry.id);
        let known_bytes = old.and_then(|notice| match &notice.content {
            NoticeContent::StuckTrash { bytes, .. } => *bytes,
            NoticeContent::HostSessionLimit
            | NoticeContent::FleetSessionLimit
            | NoticeContent::DesktopLoginPathUnavailable
            | NoticeContent::NewAnnouncement
            | NoticeContent::AgentEnvironmentLaunchFailed { .. }
            | NoticeContent::LateEnvironmentDeleteFailed { .. }
            | NoticeContent::LateDelete { .. } => None,
        });
        let content = match &entry.stuck {
            Some(stuck) => NoticeContent::StuckTrash {
                checkout_id: entry.id.clone(),
                name: entry.name.clone(),
                repository: entry.repository.clone(),
                bytes: entry.bytes.or(known_bytes),
                reason: stuck.reason.clone(),
                at: stuck.at,
            },
            None => {
                // A queued Retry temporarily has no failure. Preserve its last
                // explanation, while still learning a successful measurement.
                let Some(old) = old else {
                    continue;
                };
                let mut content = old.content.clone();
                let NoticeContent::StuckTrash { bytes, .. } = &mut content else {
                    continue;
                };
                *bytes = entry.bytes.or(*bytes);
                content
            }
        };
        if let Some(old) = old {
            let resolved = old.resolved && entry.stuck.is_none();
            if old.content != content || old.resolved != resolved {
                tx.execute(
                    "UPDATE notices SET content = ?1, resolved = ?2 WHERE id = ?3",
                    rusqlite::params![serde_json::to_string(&content)?, resolved, old.id],
                )?;
                changed = true;
            }
        } else {
            tx.execute("INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content) VALUES (?1, 'stuck_trash', ?2, ?3, 0, 0, ?4)",
                rusqlite::params![claim.host, entry.id, raised_at, serde_json::to_string(&content)?])?;
            changed = true;
        }
    }
    if !present.contains("") {
        for (key, notice) in &previous {
            if !notice.resolved && !present.contains(key.as_str()) {
                tx.execute(
                    "UPDATE notices SET resolved = 1, read = 1 WHERE id = ?1",
                    [notice.id],
                )?;
                changed = true;
            }
        }
    }
    tx.commit().context("committing shared trash notices")?;
    Ok(changed)
}

/// Finish an observation under the registry fence. Started blocking work owns
/// both guards and its invalidation even if the HTTP read is cancelled meanwhile.
pub(crate) async fn observe_trash(
    state: &Arc<AppState>,
    claim: manager::SessionClaim,
    listing: CheckoutTrashListing,
    request_guard: OwnedMutexGuard<()>,
) -> anyhow::Result<()> {
    let Some(registry_guard) = state.manager.host_write_lock(claim.host).await else {
        return Ok(());
    };
    let manager = Arc::clone(&state.manager);
    let trash_requests = Arc::clone(&state.trash_requests);
    state.store.conn().call("trash notice observation task panicked", move |conn| {
        let _guards = (request_guard, registry_guard);
        let current = manager.status(claim.host).is_some_and(|status| {
            status.entry_uuid == claim.entry_uuid && status.incarnation == claim.incarnation
                && status.client.is_some()
                && matches!(status.state, manager::HostState::Connected { identity, .. } if identity == claim.identity)
        });
        if !current { return Ok(()); }
        match record_trash(conn, &claim, &listing) {
            Ok(changed) => {
                if changed {
                    trash_requests.changed(claim.host);
                    manager.events().bump();
                }
                Ok(())
            }
            Err(error) => {
                tracing::warn!(host = claim.host, %error, "could not persist shared trash notices");
                Err(error)
            }
        }
    }).await
}

/// Keep the first 16 distinct folders in the supervisor's order (R-068V0).
/// Do this once before splitting the list between the reply and the bell.
/// Even trimming whitespace can change which folder a copied path names.
pub(crate) fn clean_notice_paths(paths: Vec<String>) -> Vec<String> {
    // Allow the full path on a Linux host, including any growth from moving
    // the checkout to the trash. The terminating NUL takes the last byte.
    const MAX_PATH_BYTES: usize = 4095;
    const MAX_PATHS: usize = 16;
    let mut kept = Vec::new();
    for path in paths {
        if path.is_empty() || path.len() > MAX_PATH_BYTES || kept.contains(&path) {
            continue;
        }
        kept.push(path);
        if kept.len() == MAX_PATHS {
            break;
        }
    }
    kept
}

/// Save a finished Delete's notice even when nobody is waiting for the reply.
/// Failure costs the bell its copy. The session is already gone, so the caller
/// still gets the successful result, full warning and paths from [`clean_notice_paths`].
pub(crate) async fn persist_cleanup_notice(
    state: &AppState,
    key: crate::store::SessionKey,
    detail: String,
    session_title: String,
    paths: Vec<String>,
) -> Option<i64> {
    state
        .store
        .record_late_delete(
            key,
            detail,
            session_title,
            paths,
            Arc::clone(state.manager.events()),
        )
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not save the Delete notice"))
        .ok()
}

/// Keep an existing legacy key only for its own notice. Older helms keyed
/// cleanup by bare session ID and problems by action plus ID. A bare ID can
/// itself be "delete-problem:x", so only the saved content tells them apart.
///
/// Never fill an empty legacy slot. Clearing a colliding old row must not
/// change where the next write finds its survivor. New keys begin with a
/// control character rejected by `farhelm_proto::bare_session_id_problem`.
/// Choose the key in the same serialized database call as the write.
fn session_notice_key(
    conn: &Connection,
    host: HostId,
    legacy: &str,
    problem: bool,
) -> rusqlite::Result<String> {
    let reuse: bool = conn.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM notices WHERE host_id = ?1 AND kind = 'late_delete'
             AND condition_key = ?2 AND (json_extract(content, '$.problem') IS NOT NULL) = ?3
         )",
        rusqlite::params![host, legacy, problem],
        |row| row.get(0),
    )?;
    Ok(if reuse {
        legacy.to_owned()
    } else {
        let class = if problem { 'p' } else { 'c' };
        format!("\x1f{class}{legacy}")
    })
}

impl HelmStore {
    /// The environment host is already gone. Key this event by launch so
    /// retries of the same recipe each have their own read mark (R-PWMJ4).
    pub(crate) async fn record_agent_launch_failure(
        &self,
        run_id: String,
        recipe: String,
        provider: farhelm_proto::ProviderKind,
        place_name: Option<String>,
        reason: String,
        events: Arc<manager::FleetEvents>,
    ) -> anyhow::Result<()> {
        self.conn()
            .call("agent launch notice task panicked", move |conn| {
                let content = serde_json::to_string(&NoticeContent::AgentEnvironmentLaunchFailed {
                    recipe,
                    provider,
                    place_name,
                    reason: bounded_late_text(&reason),
                })?;
                let changed = conn.execute(
                    "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                     VALUES (NULL, 'agent_environment_launch_failed', ?1, ?2, 0, 0, ?3)
                     ON CONFLICT(kind, condition_key) WHERE host_id IS NULL DO NOTHING",
                    rusqlite::params![run_id, raised_now(), content],
                )?;
                if changed != 0 {
                    events.bump();
                }
                Ok(())
            })
            .await
    }

    /// Save a finished Delete's cleanup details and return the notice's ID.
    /// Pass the title captured before deletion and the result of [`clean_notice_paths`].
    /// A second observation keeps the first ID, content and read state. Wake the
    /// feed after the write so its first read sees the new row. The historical
    /// kind name covers timely replies too.
    pub(crate) async fn record_late_delete(
        &self,
        key: crate::store::SessionKey,
        detail: String,
        session_title: String,
        paths: Vec<String>,
        events: Arc<manager::FleetEvents>,
    ) -> anyhow::Result<i64> {
        // The host's own failed deletion uses the empty condition key.
        anyhow::ensure!(
            !key.session_id.is_empty(),
            "missing session ID for cleanup notice"
        );
        self.conn()
            .call("cleanup notice task panicked", move |conn| {
                let condition = session_notice_key(conn, key.host, &key.session_id, false)?;
                let content = serde_json::to_string(&NoticeContent::LateDelete {
                    detail,
                    problem: None,
                    session_title: Some(bounded_late_text(&session_title)),
                    paths,
                })?;
                let changed = conn.execute(
                    "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                     VALUES (?1, 'late_delete', ?2, ?3, 0, 0, ?4)
                     ON CONFLICT(host_id, kind, condition_key) DO NOTHING",
                    rusqlite::params![key.host, condition, raised_now(), content],
                )?;
                if changed != 0 {
                    events.bump();
                    return Ok(conn.last_insert_rowid());
                }
                Ok(conn.query_row(
                    "SELECT id FROM notices WHERE host_id = ?1 AND kind = 'late_delete' AND condition_key = ?2",
                    rusqlite::params![key.host, condition],
                    |row| row.get(0),
                )?)
            })
            .await
    }

    /// Save a late problem or an agent's partial Replace and wake the feed (R-068V0).
    ///
    /// A newer problem for the same action on the same session replaces the older as a new row. Closing a panel
    /// that showed the old one marks the old ID read, which must not acknowledge the new one. Keep cleanup notices
    /// separate ([`Self::record_late_delete`]). A failed create may have no session at all, so only the host in
    /// `key` matters and each attempt gets its own notice. Two tabs can be closing at once, so each close
    /// needs its own slot within the session (R-W9PAV).
    pub(crate) async fn record_late_problem(
        &self,
        key: crate::store::SessionKey,
        detail: String,
        problem: LateProblem,
        events: Arc<manager::FleetEvents>,
    ) -> anyhow::Result<()> {
        let id = &key.session_id;
        let condition = match problem.action {
            LateAction::Delete => format!("delete-problem:{id}"),
            // Both writes can precede a single feed read. The agent's
            // warning must survive alongside the app's answer (R-068V0).
            LateAction::Replace if problem.agent_replace => format!("agent-replace-problem:{id}"),
            LateAction::Replace => format!("replace-problem:{id}"),
            LateAction::Stop => format!("stop-problem:{id}"),
            LateAction::Restart => format!("restart-problem:{id}"),
            LateAction::Rename => format!("rename-problem:{id}"),
            LateAction::Create => format!("create-problem:{}", uuid::Uuid::new_v4()),
            LateAction::OpenTab => format!("open-tab-problem:{id}"),
            LateAction::CloseTab => {
                let tab = problem
                    .tab_id
                    .as_deref()
                    .context("missing tab ID for late close")?;
                // Both IDs are opaque. The byte length keeps a colon in
                // either ID from moving the boundary between them.
                format!("close-tab-problem:{}:{id}:{tab}", id.len())
            }
        };
        // A partial Stop's text is about tabs it could not close or check. Keep every name. It is
        // saved whole, like the supervisor's cleanup text.
        let detail = match problem.outcome {
            LateOutcome::Partial => detail,
            LateOutcome::Failed | LateOutcome::Unconfirmed => bounded_late_text(&detail),
        };
        let content = NoticeContent::LateDelete {
            detail,
            session_title: None,
            paths: Vec::new(),
            problem: Some(LateProblem {
                session_title: bounded_late_text(&problem.session_title),
                ..problem
            }),
        };
        self.replace_late_problem(key.host, Some(condition), content, events)
            .await
    }

    /// Reserve the empty condition key for whole environments (R-3575J).
    /// A prefix could collide with a legal session ID containing a colon.
    /// Keep both ends of the error so a long explanation can't cut off
    /// the pointer to Hosts at the end.
    pub(crate) async fn record_late_environment_failure(
        &self,
        host: HostId,
        provider: farhelm_proto::ProviderKind,
        detail: String,
        events: Arc<manager::FleetEvents>,
    ) -> anyhow::Result<()> {
        self.replace_late_problem(
            host,
            None,
            NoticeContent::LateEnvironmentDeleteFailed {
                provider,
                detail: bounded_late_text(&detail),
            },
            events,
        )
        .await
    }

    /// Give each new failure its own ID even if the user hasn't read the
    /// last one. Another window can still have a mark for the old ID in flight.
    async fn replace_late_problem(
        &self,
        host: HostId,
        legacy_session_key: Option<String>,
        content: NoticeContent,
        events: Arc<manager::FleetEvents>,
    ) -> anyhow::Result<()> {
        self.conn()
            .call("late problem notice task panicked", move |conn| {
                // Only session problems can have a legacy key. Resolve it
                // here so no cleanup write can race the lookup.
                let condition = match legacy_session_key {
                    Some(legacy) => session_notice_key(conn, host, &legacy, true)?,
                    None => String::new(),
                };
                let content = serde_json::to_string(&content)?;
                conn.execute(
                    "INSERT OR REPLACE INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                     VALUES (?1, 'late_delete', ?2, ?3, 0, 0, ?4)",
                    rusqlite::params![host, condition, raised_now(), content],
                )?;
                events.bump();
                Ok(())
            })
            .await
    }

    /// Resolve history from an older desktop before the first client reads it.
    /// The fleet feed doesn't exist yet, so the opening snapshot sees the result.
    pub(crate) async fn resolve_desktop_login_path_notice(&self) -> anyhow::Result<()> {
        self.conn()
            .call("desktop login PATH notice task panicked", |conn| {
                let tx = conn.transaction()?;
                reconcile_condition(
                    &tx,
                    None,
                    "desktop_login_path_unavailable",
                    NoticeContent::DesktopLoginPathUnavailable,
                    false,
                )?;
                tx.commit()?;
                Ok(())
            })
            .await
    }

    /// Return current notices without consulting host reachability.
    pub(crate) async fn notices(&self) -> anyhow::Result<Notices> {
        self.conn()
            .call("notice read task panicked", |conn| {
                Ok(Notices {
                    notices: read_notices(conn, None)?,
                })
            })
            .await
    }
}

/// Shared acknowledgement accepts only the exact IDs displayed by a client.
/// Unknown fields cannot silently turn a misspelled selection into a broad mark.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Marks {
    action: MarkAction,
    ids: Vec<i64>,
}

/// There is deliberately no operation that makes a known problem unread again.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum MarkAction {
    Read,
    ClearResolved,
}

/// Ordinary authenticated read, including resolved history until cleared.
pub(crate) async fn get(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match state.store.notices().await {
        Ok(notices) => axum::Json(notices).into_response(),
        Err(error) => http_error(error),
    }
}

/// Persist exact acknowledgements under ordinary router mutation ownership.
/// The event bump belongs to the blocking commit, so cancellation cannot lose it.
pub(crate) async fn marks(
    State(state): State<Arc<AppState>>,
    axum::Json(body): axum::Json<Marks>,
) -> impl IntoResponse {
    let events = Arc::clone(state.manager.events());
    let result = state
        .store
        .conn()
        .call("notice mark task panicked", move |conn| {
            let tx = conn.transaction()?;
            let changed = {
                let sql = match body.action {
                    // A finished operation has no active condition left
                    // to resolve. Reading makes it available to Clear resolved.
                    MarkAction::Read => {
                        "UPDATE notices SET read = 1,
                        resolved = CASE WHEN kind IN ('late_delete', 'agent_environment_launch_failed')
                                        THEN 1 ELSE resolved END
                        WHERE id = ?1 AND read = 0"
                    }
                    MarkAction::ClearResolved => {
                        "DELETE FROM notices WHERE id = ?1 AND resolved = 1"
                    }
                };
                let mut statement = tx.prepare(sql)?;
                let mut changed = false;
                for id in body.ids {
                    changed |= statement.execute([id])? != 0;
                }
                changed
            };
            tx.commit()?;
            if changed {
                events.bump();
            }
            Ok(())
        })
        .await;
    match result {
        Ok(()) => axum::http::StatusCode::NO_CONTENT.into_response(),
        Err(error) => http_error(error),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::rest_harness::{self, FleetBuilder, HostScript};
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ArchivedCheckout, CheckoutTrashIssue, CheckoutTrashStuck, ControlMsg};
    use futures_util::FutureExt;
    use tower::ServiceExt;

    /// Seed the row as older desktops wrote it. Using the current serializer
    /// would hide a change that made existing notices unreadable.
    pub(crate) const INSERT_HISTORICAL_PATH_NOTICE: &str = r#"
        INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
        VALUES (NULL, 'desktop_login_path_unavailable', '', 1, 0, 0, '{"kind":"desktop_login_path_unavailable"}')
    "#;

    /// Supply real capable-listing evidence without requiring filesystem removal
    /// in storage tests; the supervisor owns and tests that safety boundary.
    pub(crate) fn stuck(id: &str) -> CheckoutTrashListing {
        CheckoutTrashListing {
            checkouts: vec![ArchivedCheckout {
                id: id.into(),
                name: format!("{id}-archive"),
                repository: "example/project".into(),
                path: format!("/checkouts/.farhelm-trash/{id}"),
                archived_at: Some(10),
                bytes: Some(4096),
                removing: false,
                stuck: Some(CheckoutTrashStuck {
                    reason: "permission denied".into(),
                    at: 20,
                }),
            }],
            reports_retired: true,
            ..Default::default()
        }
    }

    /// The reserved entry is enough for database behavior, including the
    /// identity-less host compatibility path.
    pub(crate) async fn claim(store: &HelmStore) -> manager::SessionClaim {
        let host = rest_harness::local_id(store).await;
        manager::SessionClaim {
            host,
            is_session_owned: false,
            entry_uuid: store.entry_uuid_of(host).await.unwrap().unwrap(),
            incarnation: 1,
            identity: None,
        }
    }

    /// Record through the exact production transaction, with a fixed fixture
    /// connection rather than mutating the process environment or a live helm.
    pub(crate) fn record(
        store: &HelmStore,
        claim: &manager::SessionClaim,
        listing: &CheckoutTrashListing,
    ) -> bool {
        record_trash(&mut store.connection_for_test().lock(), claim, listing).unwrap()
    }

    /// Exercise extraction/auth/mutation ownership through the same router as
    /// a real client. Bodies and response reads have ordinary finite bounds.
    fn request(method: &str, path: &str, body: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(path)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// Exact marks must stay safe when a displayed notice was removed meanwhile
    /// or a new failure arrives before an old panel closes.
    pub(crate) async fn mark(harness: &rest_harness::Harness, action: &str, ids: &[i64]) {
        let response = harness
            .router()
            .oneshot(request(
                "POST",
                "/api/notices/marks",
                serde_json::json!({"action":action,"ids":ids}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    /// Preserve the visible wire answer, including optional local persistence
    /// errors, instead of proving only a Rust store value.
    async fn json(response: axum::response::Response) -> serde_json::Value {
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 128 * 1024)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    /// Repeated failures update in place and a restart retains read state.
    /// Unknown sizes never erase a known snapshot, even after failed sizing.
    #[farhelm_testtrace::test]
    async fn repeated_failures_preserve_identity_read_state_and_known_size_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let claim = claim(&store).await;
        let mut listing = stuck("first");
        assert!(record(&store, &claim, &listing));
        let first = store.notices().await.unwrap().notices.remove(0);
        store
            .connection_for_test()
            .lock()
            .execute("UPDATE notices SET read = 1", [])
            .unwrap();
        listing.checkouts[0].stuck.as_mut().unwrap().at = 30;
        listing.checkouts[0].stuck.as_mut().unwrap().reason = "still denied".into();
        listing.checkouts[0].bytes = None;
        assert!(record(&store, &claim, &listing));
        assert!(!record(&store, &claim, &listing));
        listing.checkouts[0].bytes = Some(4096);
        assert!(!record(&store, &claim, &listing));
        drop(store);
        let store = HelmStore::open(&path).await.unwrap();
        let updated = store.notices().await.unwrap().notices.remove(0);
        assert_eq!((updated.id, updated.raised_at), (first.id, first.raised_at));
        assert!(updated.read && !updated.resolved);
        let NoticeContent::StuckTrash {
            bytes, at, reason, ..
        } = updated.content
        else {
            panic!("expected the retained trash notice");
        };
        assert_eq!(
            (bytes, at, reason.as_str()),
            (Some(4096), 30, "still denied")
        );
    }

    /// A retry's transient shape, diagnostic-only presence and an old peer's
    /// empty answer cannot establish that a known folder has been freed.
    #[farhelm_testtrace::test]
    async fn only_capable_authoritative_absence_resolves_and_reopens_without_realerting() {
        let dir = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let claim = claim(&store).await;
        let failure = stuck("first");
        assert!(record(&store, &claim, &failure));
        assert!(!record(&store, &claim, &CheckoutTrashListing::default()));
        let mut transient = failure.clone();
        transient.checkouts[0].stuck = None;
        transient.checkouts[0].removing = true;
        assert!(!record(&store, &claim, &transient));
        let mut uncertain = CheckoutTrashListing {
            reports_retired: true,
            issues: vec![CheckoutTrashIssue {
                id: "first".into(),
                path: "/trash/first".into(),
                message: "cannot inspect".into(),
            }],
            ..Default::default()
        };
        assert!(!record(&store, &claim, &uncertain));
        uncertain.issues[0].id.clear();
        assert!(!record(&store, &claim, &uncertain));
        let empty = CheckoutTrashListing {
            reports_retired: true,
            ..Default::default()
        };
        assert!(record(&store, &claim, &empty));
        let resolved = store.notices().await.unwrap().notices.remove(0);
        assert!(resolved.read && resolved.resolved);
        assert!(!record(&store, &claim, &empty));
        assert!(record(&store, &claim, &failure));
        let reopened = store.notices().await.unwrap().notices.remove(0);
        assert_eq!(reopened.id, resolved.id);
        assert!(reopened.read && !reopened.resolved);
    }

    /// A version-80 upgrade adds only notice storage and preserves existing
    /// entry identity and preferences. Its DDL must match fresh creation.
    #[farhelm_testtrace::test]
    async fn schema_81_upgrade_matches_fresh_and_preserves_registry_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("upgrade.db");
        let store = HelmStore::open(&path).await.unwrap();
        let before = claim(&store).await;
        store
            .update_preferences(crate::store::PreferencePatch {
                compact: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            store.preferences().await.unwrap().compact,
            Some(true),
            "fixture has an existing preference to preserve"
        );
        {
            let db = store.connection_for_test();
            let conn = db.lock();
            conn.execute_batch("DROP TABLE notices; PRAGMA user_version = 80;")
                .unwrap();
            let count: i64 = conn
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE name = 'notices'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(count, 0, "fixture starts without notice storage");
        }
        drop(store);
        let upgraded = HelmStore::open(&path).await.unwrap();
        assert_eq!(claim(&upgraded).await.entry_uuid, before.entry_uuid);
        assert_eq!(upgraded.preferences().await.unwrap().compact, Some(true));
        assert!(upgraded.notices().await.unwrap().notices.is_empty());
        let fresh = HelmStore::open(&dir.path().join("fresh.db")).await.unwrap();
        let schema = |store: &HelmStore| -> String {
            store
                .connection_for_test()
                .lock()
                .query_row(
                    "SELECT sql FROM sqlite_master WHERE name = 'notices'",
                    [],
                    |row| row.get(0),
                )
                .unwrap()
        };
        assert_eq!(schema(&upgraded), schema(&fresh));
    }

    /// Upgrading a cut, unreachable host raises its notice while preserving
    /// trash history and the IDs retired before the upgrade.
    #[farhelm_testtrace::test]
    async fn ceiling_migration_preserves_trash_and_backfills_a_cut_cache() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let host = rest_harness::local_id(&store).await;
        {
            let db = store.connection_for_test();
            let conn = db.lock();
            conn.execute_batch(&format!(
                "DROP TABLE notices; {TRASH_ONLY_SCHEMA} PRAGMA user_version = 87;"
            ))
            .unwrap();
            conn.execute(
                "UPDATE hosts SET host_identity = 'old-install', cache_truncated = 1 WHERE id = ?1",
                [host],
            )
            .unwrap();
        }
        let old_claim = manager::SessionClaim {
            identity: Some("old-install".into()),
            ..claim(&store).await
        };
        assert!(record(&store, &old_claim, &stuck("preserved")));
        assert!(record(
            &store,
            &old_claim,
            &CheckoutTrashListing {
                reports_retired: true,
                ..Default::default()
            }
        ));
        let original = store.notices().await.unwrap().notices.remove(0);
        assert!(original.read && original.resolved);
        store
            .connection_for_test()
            .lock()
            .execute(
                "UPDATE sqlite_sequence SET seq = 100 WHERE name = 'notices'",
                [],
            )
            .unwrap();
        drop(store);

        let store = HelmStore::open(&path).await.unwrap();
        let notices = store.notices().await.unwrap().notices;
        assert!(notices.contains(&original));
        let ceiling = notices
            .iter()
            .find(|notice| notice.content == NoticeContent::HostSessionLimit)
            .expect("the existing cache was already cut");
        assert_eq!(ceiling.host, Some(host));
        assert!(ceiling.id > 100 && !ceiling.read && !ceiling.resolved);
    }

    /// A version-91 database already has the notice index and may have
    /// cleared entries. The constraint change must carry the allocator
    /// and both host and app-wide history into the new schema.
    #[farhelm_testtrace::test]
    async fn desktop_path_migration_preserves_history_and_the_next_id() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let host = rest_harness::local_id(&store).await;
        {
            let db = store.connection_for_test();
            let mut conn = db.lock();
            conn.execute_batch(&format!(
                "DROP TABLE notices; {SESSION_LIMIT_SCHEMA} PRAGMA user_version = 91;"
            ))
            .unwrap();
            let tx = conn.transaction().unwrap();
            assert!(reconcile_session_limit(&tx, Some(host), true).unwrap());
            assert!(reconcile_session_limit(&tx, None, true).unwrap());
            assert!(reconcile_session_limit(&tx, None, false).unwrap());
            assert!(tx.execute(INSERT_HISTORICAL_PATH_NOTICE, []).is_err());
            tx.execute(
                "UPDATE sqlite_sequence SET seq = 100 WHERE name = 'notices'",
                [],
            )
            .unwrap();
            tx.commit().unwrap();
        }
        let old = store.notices().await.unwrap().notices;
        drop(store);

        let upgraded = HelmStore::open(&path).await.unwrap();
        assert_eq!(upgraded.notices().await.unwrap().notices, old);
        upgraded
            .connection_for_test()
            .lock()
            .execute(INSERT_HISTORICAL_PATH_NOTICE, [])
            .unwrap();
        let after = upgraded.notices().await.unwrap().notices;
        let added = after
            .iter()
            .find(|notice| notice.content == NoticeContent::DesktopLoginPathUnavailable)
            .unwrap();
        assert!(added.id > 100 && added.host.is_none());
        assert!(old.iter().all(|notice| after.contains(notice)));
        upgraded
            .record_late_delete(
                crate::store::SessionKey::new(host, "former-session"),
                "Checkout left at /work/left".into(),
                "Former session".into(),
                vec!["/work/left".into()],
                Arc::new(manager::FleetEvents::default()),
            )
            .await
            .unwrap();
        let notices = upgraded.notices().await.unwrap().notices;
        let late = notices
            .iter()
            .find(|notice| matches!(notice.content, NoticeContent::LateDelete { .. }))
            .unwrap();
        assert!(late.id > added.id);
        assert!(after.iter().all(|notice| notices.contains(notice)));
    }

    /// The announcement upgrade must retain a pre-existing notice and the
    /// allocator high-water mark of notices a client has already cleared.
    #[farhelm_testtrace::test]
    async fn announcement_migration_keeps_the_previous_table_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        {
            let db = store.connection_for_test();
            let mut conn = db.lock();
            conn.execute_batch(&format!(
                "DROP TABLE notices; {LATE_DELETE_SCHEMA}
                 -- Rewind the later preferences too so the migration restores column order.
                 ALTER TABLE preferences DROP COLUMN check_announcements;
                 ALTER TABLE preferences DROP COLUMN idle_auto_suspend_minutes;
                 ALTER TABLE preferences DROP COLUMN voice_shortcut;
                 ALTER TABLE preferences DROP COLUMN voice_preamble;
                 ALTER TABLE preferences DROP COLUMN voice_input_device_uid;
                 ALTER TABLE preferences DROP COLUMN allow_claude_direct;
                 ALTER TABLE preferences DROP COLUMN grok_trust_hint_dismissed;
                 PRAGMA user_version = 100;"
            ))
            .unwrap();
            let tx = conn.transaction().unwrap();
            assert!(reconcile_session_limit(&tx, None, true).unwrap());
            assert!(reconcile_session_limit(&tx, None, false).unwrap());
            assert!(raise_new_announcement_notice(&tx).is_err());
            tx.execute(
                "UPDATE sqlite_sequence SET seq = 100 WHERE name = 'notices'",
                [],
            )
            .unwrap();
            tx.commit().unwrap();
        }
        let old = store.notices().await.unwrap().notices;
        assert_eq!(old.len(), 1);
        assert!(old[0].read && old[0].resolved);
        drop(store);

        let migrated = HelmStore::open(&path).await.unwrap();
        assert_eq!(migrated.notices().await.unwrap().notices, old);
        assert_eq!(
            migrated.preferences().await.unwrap().check_announcements,
            None
        );
        migrated
            .connection_for_test()
            .lock()
            .execute_batch(
                "INSERT INTO announcements (id, title, body) VALUES ('one', 'Title', 'Body');",
            )
            .unwrap();
        raise_new_announcement_notice(&migrated.connection_for_test().lock()).unwrap();
        let notices = migrated.notices().await.unwrap().notices;
        assert!(notices.contains(&old[0]));
        let announcement = notices
            .iter()
            .find(|n| n.content == NoticeContent::NewAnnouncement)
            .unwrap();
        assert!(announcement.id > 100);
        assert!(announcement.host.is_none() && !announcement.read && !announcement.resolved);
    }

    /// Copy path must never give the user a shortened or trimmed folder name.
    /// Only distinct, nonempty paths within the byte limit count against the
    /// 16 slots, even when the first path fills its entire byte allowance.
    #[farhelm_testtrace::test]
    fn clean_notice_paths_keeps_whole_paths_in_order() {
        let longest = format!("/{}", "é".repeat(2047));
        assert_eq!(longest.len(), 4095);
        let mut paths = vec![
            String::new(),
            format!("/x{}", "é".repeat(2047)),
            longest.clone(),
            "/work/left ".into(),
            longest.clone(),
            "/work/left".into(),
        ];
        paths.extend((0..20).map(|i| format!("/work/{i}")));
        let mut expected = vec![longest, "/work/left ".into(), "/work/left".into()];
        expected.extend((0..13).map(|i| format!("/work/{i}")));
        assert_eq!(clean_notice_paths(paths), expected);
    }

    /// A completed Delete has no later condition read to resolve its notice.
    /// A read mark leaves it in history, resolved and clearable. Observing
    /// the cleanup again must return that same ID without re-alerting or
    /// changing the original bounded title and copyable paths.
    #[farhelm_testtrace::test]
    async fn a_late_checkout_notice_can_be_cleared_after_it_is_read() {
        let harness = FleetBuilder::new().await.start().await;
        let host = rest_harness::local_id(&harness.store).await;
        let title = format!("first {} last", "é".repeat(3000));
        let bounded = bounded_late_text(&title);
        assert!(bounded.len() < title.len());
        let paths = vec![
            "/work/left".to_owned(),
            "/work/.farhelm-trash/left".to_owned(),
        ];
        harness
            .store
            .record_late_delete(
                crate::store::SessionKey::new(host, "former-session"),
                "Checkout left at /work/left".into(),
                title,
                paths.clone(),
                Arc::clone(harness.manager.events()),
            )
            .await
            .unwrap();
        let notice = harness.store.notices().await.unwrap().notices.remove(0);
        assert_eq!(
            notice.content,
            NoticeContent::LateDelete {
                detail: "Checkout left at /work/left".into(),
                problem: None,
                session_title: Some(bounded),
                paths,
            }
        );
        let ids = [notice.id];
        assert!(!notice.read && !notice.resolved);
        mark(&harness, "clear_resolved", &ids).await;
        assert_eq!(harness.store.notices().await.unwrap().notices, [notice]);
        mark(&harness, "read", &ids).await;
        let saved = harness.store.notices().await.unwrap().notices;
        assert_eq!(saved.len(), 1);
        assert!(saved[0].resolved && saved[0].read);
        let again = persist_cleanup_notice(
            &harness.state,
            crate::store::SessionKey::new(host, "former-session"),
            "second observation".into(),
            "Later title".into(),
            Vec::new(),
        )
        .await;
        assert_eq!(again, Some(ids[0]));
        assert_eq!(harness.store.notices().await.unwrap().notices, saved);
        mark(&harness, "clear_resolved", &ids).await;
        assert!(harness.store.notices().await.unwrap().notices.is_empty());
    }

    /// Record that `action` on session `id` of `host` ended with `outcome`. The session is titled "Title of `id`".
    async fn record_problem(
        harness: &rest_harness::Harness,
        host: HostId,
        id: &str,
        (action, outcome): (LateAction, LateOutcome),
        detail: &str,
    ) {
        harness
            .store
            .record_late_problem(
                crate::store::SessionKey::new(host, id),
                detail.into(),
                LateProblem {
                    agent_replace: false,
                    action,
                    outcome,
                    session_id: None,
                    tab_id: None,
                    session_title: format!("Title of {id}"),
                },
                Arc::clone(harness.manager.events()),
            )
            .await
            .unwrap();
    }

    /// A second failure closing one tab must leave the other tab's explanation in the bell.
    /// Otherwise only one of the two waiting lines could settle (R-068V0).
    /// The same applies across sessions even when both pairs spell s:a:b.
    #[farhelm_testtrace::test]
    async fn late_closes_replace_only_the_same_tabs_problem() {
        let harness = FleetBuilder::new().await.start().await;
        let host = rest_harness::local_id(&harness.store).await;
        for (session, tab, reason) in [
            ("s", "a:b", "first"),
            ("s", "b", "second"),
            ("s:a", "b", "other session"),
            ("s", "a:b", "third"),
        ] {
            harness
                .store
                .record_late_problem(
                    crate::store::SessionKey::new(host, session),
                    reason.into(),
                    LateProblem {
                        agent_replace: false,
                        action: LateAction::CloseTab,
                        outcome: LateOutcome::Failed,
                        session_id: Some(session.into()),
                        tab_id: Some(tab.into()),
                        session_title: "Session".into(),
                    },
                    Arc::clone(harness.manager.events()),
                )
                .await
                .unwrap();
        }
        let mut reasons = harness
            .store
            .notices()
            .await
            .unwrap()
            .notices
            .into_iter()
            .map(|notice| {
                let NoticeContent::LateDelete {
                    detail,
                    problem: Some(problem),
                    ..
                } = notice.content
                else {
                    panic!("expected a late close");
                };
                (problem.session_id.unwrap(), problem.tab_id.unwrap(), detail)
            })
            .collect::<Vec<_>>();
        reasons.sort();
        assert_eq!(
            reasons,
            [
                ("s".into(), "a:b".into(), "third".into()),
                ("s".into(), "b".into(), "second".into()),
                ("s:a".into(), "b".into(), "other session".into()),
            ]
        );
    }

    /// The panel marks what it showed as read when it closes. If the same action on the same session failed again
    /// while the panel was open, that mark must not silence the new failure, which nobody has seen (R-068V0, R-T383X).
    ///
    /// Specified: a second problem of the same action on the same session replaces the first as an unread notice with a
    /// new, higher ID, whether the first was read before it or is marked read afterwards. Marking the second's own ID
    /// read also resolves it, so that Clear resolved can remove it.
    #[farhelm_testtrace::test]
    async fn a_mark_for_an_older_late_failure_leaves_a_newer_one_unread() {
        for (problem, read_before) in [
            ((LateAction::Delete, LateOutcome::Failed), false),
            ((LateAction::Stop, LateOutcome::Partial), true),
            ((LateAction::Rename, LateOutcome::Failed), true),
            ((LateAction::Restart, LateOutcome::Unconfirmed), false),
            ((LateAction::OpenTab, LateOutcome::Failed), true),
        ] {
            let harness = FleetBuilder::new().await.start().await;
            let host = rest_harness::local_id(&harness.store).await;
            record_problem(&harness, host, "s", problem, "first reason").await;
            let first = harness.store.notices().await.unwrap().notices.remove(0);
            if read_before {
                mark(&harness, "read", &[first.id]).await;
            }
            record_problem(&harness, host, "s", problem, "second reason").await;
            if !read_before {
                mark(&harness, "read", &[first.id]).await;
            }

            let notices = harness.store.notices().await.unwrap().notices;
            let [second] = notices.as_slice() else {
                panic!("the newer problem replaces the older: {notices:?}");
            };
            assert!(second.id > first.id, "{first:?} then {second:?}");
            assert!(!second.read && !second.resolved, "{second:?}");
            assert!(
                matches!(&second.content, NoticeContent::LateDelete { detail, .. } if detail == "second reason"),
                "{second:?}"
            );

            mark(&harness, "read", &[second.id]).await;
            let notices = harness.store.notices().await.unwrap().notices;
            assert!(notices[0].read && notices[0].resolved, "{notices:?}");
        }
    }

    /// An old panel's mark must not hide another failure on the same host.
    /// Even a session whose ID resembles a host key has its own cleanup
    /// notice. Only the empty ID is reserved, and cleanup must refuse it.
    #[farhelm_testtrace::test]
    async fn a_late_environment_failure_replaces_only_its_own_notice() {
        let h = FleetBuilder::new().await.start().await;
        let host = rest_harness::local_id(&h.store).await;
        let events = || Arc::clone(h.manager.events());
        let cleanup = |id: &str| {
            h.store.record_late_delete(
                crate::store::SessionKey::new(host, id),
                "Left checkout".into(),
                "Former session".into(),
                Vec::new(),
                events(),
            )
        };
        assert!(cleanup("").await.is_err());
        let provider = farhelm_proto::ProviderKind::Tensorlake;
        let failure = |reason: &str| {
            h.store
                .record_late_environment_failure(host, provider, reason.into(), events())
        };
        failure("first").await.unwrap();
        let first = h.store.notices().await.unwrap().notices.remove(0);
        assert!(!first.read && !first.resolved);
        cleanup("host:delete").await.unwrap();
        failure("second").await.unwrap();
        mark(&h, "read", &[first.id]).await;
        let notices = h.store.notices().await.unwrap().notices;
        let [second, cleanup] = notices.as_slice() else {
            panic!("{notices:?}")
        };
        assert!(matches!(
            cleanup.content,
            NoticeContent::LateDelete { problem: None, .. }
        ));
        assert_eq!(second.host, Some(host));
        assert!(second.id > first.id && !second.read && !second.resolved);
        assert_eq!(
            second.content,
            NoticeContent::LateEnvironmentDeleteFailed {
                provider,
                detail: "second".into()
            }
        );
        mark(&h, "read", &[second.id]).await;
        assert!(
            h.store
                .notices()
                .await
                .unwrap()
                .notices
                .iter()
                .any(|n| n.id == second.id && n.read && n.resolved)
        );
    }

    /// A Delete can fail, be sent again, and then succeed but leave a checkout behind. The notice that says where the
    /// checkout is must reach the user, even though the bell already holds one about the same session (R-068V0).
    ///
    /// Each action keeps its own problem alongside the cleanup notice in either order. A problem on a different
    /// session of the same host still names that other session. Give the
    /// cleanup its own title to distinguish it from each problem.
    #[farhelm_testtrace::test]
    async fn late_problems_and_cleanup_notices_never_hide_each_other() {
        for cleanup_first in [false, true] {
            let harness = FleetBuilder::new().await.start().await;
            let host = rest_harness::local_id(&harness.store).await;
            let record_cleanup = || {
                harness.store.record_late_delete(
                    crate::store::SessionKey::new(host, "one"),
                    "Checkout left at /work/left".into(),
                    "Cleanup of one".into(),
                    vec!["/work/left".into()],
                    Arc::clone(harness.manager.events()),
                )
            };
            if cleanup_first {
                record_cleanup().await.unwrap();
            }
            for (id, action, outcome) in [
                ("one", LateAction::Delete, LateOutcome::Failed),
                ("one", LateAction::Replace, LateOutcome::Unconfirmed),
                ("one", LateAction::Stop, LateOutcome::Partial),
                ("one", LateAction::Rename, LateOutcome::Unconfirmed),
                ("one", LateAction::Restart, LateOutcome::Failed),
                ("two", LateAction::Delete, LateOutcome::Failed),
            ] {
                record_problem(&harness, host, id, (action, outcome), "a reason").await;
            }
            // An intervening agent report must neither overwrite the
            // desktop failure nor leave duplicate agent warnings.
            for title in ["Earlier agent report", "Agent report"] {
                harness
                    .store
                    .record_late_problem(
                        crate::store::SessionKey::new(host, "one"),
                        "a reason".into(),
                        LateProblem {
                            action: LateAction::Replace,
                            agent_replace: true,
                            outcome: LateOutcome::Failed,
                            session_id: Some("one".into()),
                            tab_id: None,
                            session_title: title.into(),
                        },
                        Arc::clone(harness.manager.events()),
                    )
                    .await
                    .unwrap();
            }
            if !cleanup_first {
                record_cleanup().await.unwrap();
            }

            let mut titles: Vec<String> = harness
                .store
                .notices()
                .await
                .unwrap()
                .notices
                .into_iter()
                .map(|notice| notice.content.late_session_title().unwrap().to_owned())
                .collect();
            titles.sort();
            assert_eq!(
                titles,
                [
                    "Agent report",
                    "Cleanup of one",
                    "Title of one",
                    "Title of one",
                    "Title of one",
                    "Title of one",
                    "Title of one",
                    "Title of two"
                ],
                "cleanup first: {cleanup_first}"
            );
        }
    }

    /// Seed the old ambiguous key with either meaning, including a cleanup
    /// stored without a problem field. Neither writer may discard the other.
    fn seed_legacy_notice(harness: &rest_harness::Harness, host: HostId, cleanup: bool) -> i64 {
        let content = if cleanup {
            r#"{"kind":"late_delete","detail":"left behind"}"#
        } else {
            r#"{"kind":"late_delete","detail":"failed",
                "problem":{"action":"delete","outcome":"failed","session_title":"x"}}"#
        };
        harness.store.connection_for_test().lock().query_row(
            "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
             VALUES (?1, 'late_delete', 'delete-problem:x', 1, 0, 0, ?2) RETURNING id",
            rusqlite::params![host, content],
            |row| row.get(0),
        ).unwrap()
    }

    /// A bare session ID can spell the old key for a different session's late failure.
    /// Both notices must survive in either order. Dismissing the cleanup must never
    /// acknowledge the failure, even if a previous helm saved it. Replacing
    /// that failure must invalidate its old ID, and clearing one notice must
    /// leave the other findable by the next write. Only a cleanup seeded by
    /// the previous helm lacks a title, even after a repeat observation.
    #[farhelm_testtrace::test]
    async fn a_session_id_that_looks_like_a_problem_key_keeps_its_own_notice() {
        use LateAction::{Delete, Replace, Stop};
        use LateOutcome::{Failed, Partial, Unconfirmed};
        for (session, problem, cleanup_first, legacy) in [
            ("delete-problem:x", (Delete, Failed), true, false),
            ("delete-problem:x", (Delete, Failed), false, false),
            ("replace-problem:x", (Replace, Unconfirmed), true, false),
            ("replace-problem:x", (Replace, Unconfirmed), false, false),
            ("stop-problem:x", (Stop, Partial), true, false),
            ("stop-problem:x", (Stop, Partial), false, false),
            ("delete-problem:x", (Delete, Failed), false, true),
            ("delete-problem:x", (Delete, Failed), true, true),
        ] {
            assert_eq!(farhelm_proto::bare_session_id_problem(session), None);
            let harness = FleetBuilder::new().await.start().await;
            let host = rest_harness::local_id(&harness.store).await;
            let cleanup = || {
                persist_cleanup_notice(
                    &harness.state,
                    crate::store::SessionKey::new(host, session),
                    "left behind".into(),
                    "Former session".into(),
                    Vec::new(),
                )
            };
            let before = if legacy {
                Some(seed_legacy_notice(&harness, host, cleanup_first))
            } else if cleanup_first {
                Some(cleanup().await.expect("the first cleanup is saved"))
            } else {
                None
            };
            if cleanup_first || !legacy {
                record_problem(&harness, host, "x", problem, "failed").await;
            }
            let notices = harness.store.notices().await.unwrap().notices;
            let failure = notices
                .iter()
                .find(|n| match &n.content {
                    NoticeContent::LateDelete { problem, .. } => problem.is_some(),
                    _ => false,
                })
                .expect("the failure is saved");
            assert!(!failure.read && !failure.resolved);
            let id = cleanup().await.expect("the cleanup is saved");
            if cleanup_first {
                assert_eq!(
                    before,
                    Some(id),
                    "saving the problem must leave the original cleanup intact"
                );
            }
            mark(&harness, "read", &[id]).await;
            assert_eq!(cleanup().await, Some(id));
            let saved = harness.store.notices().await.unwrap().notices;
            assert_eq!(saved.len(), 2, "{saved:?}");
            assert!(
                saved.contains(failure),
                "the failure stays unread under its original ID"
            );
            let notice = saved.iter().find(|n| n.id == id).unwrap();
            assert!(notice.read && notice.resolved);
            assert_eq!(
                notice.content,
                NoticeContent::LateDelete {
                    detail: "left behind".into(),
                    problem: None,
                    session_title: (!(legacy && cleanup_first)).then(|| "Former session".into()),
                    paths: Vec::new(),
                }
            );

            // A stale panel might still hold the first problem's ID.
            record_problem(&harness, host, "x", problem, "again").await;
            mark(&harness, "read", &[failure.id]).await;
            let updated = harness.store.notices().await.unwrap().notices;
            assert_eq!(updated.len(), 2);
            assert!(updated.contains(notice));
            let newer = updated.iter().find(|n| n.id != id).unwrap();
            assert!(newer.id > failure.id && !newer.read && !newer.resolved);

            // Clear the first writer's row. The other writer must still find
            // its own notice even though the old key may now be vacant.
            if cleanup_first {
                mark(&harness, "clear_resolved", &[id]).await;
                record_problem(&harness, host, "x", problem, "last").await;
                let last = harness.store.notices().await.unwrap().notices;
                assert_eq!(last.len(), 1);
                assert!(last[0].id > newer.id);
            } else {
                mark(&harness, "read", &[newer.id]).await;
                mark(&harness, "clear_resolved", &[newer.id]).await;
                assert_eq!(cleanup().await, Some(id));
                assert_eq!(
                    harness.store.notices().await.unwrap().notices.as_slice(),
                    std::slice::from_ref(notice)
                );
            }
        }
    }

    /// A supervisor's reason can be arbitrarily long. On an unconfirmed Replace
    /// it sits between the outcome and the instruction about the original.
    /// The bell must keep both ends while bounding that reason (R-WBB7X).
    /// An ordinary reason stays whole, as does a long list of tabs left by
    /// Stop, where a cut in the middle could hide a running program (R-PHXYW).
    #[farhelm_testtrace::test]
    async fn a_long_late_failure_keeps_both_ends_of_its_text() {
        let harness = FleetBuilder::new().await.start().await;
        let host = rest_harness::local_id(&harness.store).await;
        let head = "The new session started, but Farhelm couldn't confirm that the original (older) session was removed (";
        let tail = "). If the original is still listed once the host is connected, delete it.";
        for (middle, whole) in [("é".repeat(100_000), false), ("a lost answer".into(), true)] {
            let detail = format!("{head}{middle}{tail}");
            let problem = (LateAction::Replace, LateOutcome::Unconfirmed);
            record_problem(&harness, host, "019a-old", problem, &detail).await;
            let notice = harness.store.notices().await.unwrap().notices.remove(0);
            let NoticeContent::LateDelete { detail: saved, .. } = notice.content else {
                panic!("{notice:?}");
            };
            assert!(saved.starts_with(head) && saved.ends_with(tail), "{saved}");
            assert!(saved.chars().count() < 3_000, "{}", saved.chars().count());
            assert_eq!(saved == detail, whole);
        }

        let tabs: Vec<_> = (0..200)
            .map(|tab| format!("terminal tab t{tab}: its saved record could not be read"))
            .collect();
        let tabs = tabs.join("; ");
        let problem = (LateAction::Stop, LateOutcome::Partial);
        record_problem(&harness, host, "019a-old", problem, &tabs).await;
        let notice = harness.store.notices().await.unwrap().notices.remove(0);
        assert!(
            matches!(&notice.content, NoticeContent::LateDelete { detail, .. } if *detail == tabs),
            "{notice:?}"
        );
    }

    /// The bell keeps notices across updates, and one row that does not decode empties every client's panel. A late
    /// Delete notice saved before notices could report a problem has no such field.
    ///
    /// Specified: a stored late Delete notice with only its kind and detail reads as the cleanup notice it was, with no
    /// problem, title or copyable paths. Never infer a path from the old text.
    #[farhelm_testtrace::test]
    async fn a_late_delete_notice_saved_without_a_problem_still_reads() {
        let dir = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = rest_harness::local_id(&store).await;
        store
            .connection_for_test()
            .lock()
            .execute(
                "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                 VALUES (?1, 'late_delete', 'former', 1, 0, 0,
                     '{\"kind\":\"late_delete\",\"detail\":\"Checkout left at /work/left\"}')",
                [host],
            )
            .unwrap();
        assert_eq!(
            store.notices().await.unwrap().notices[0].content,
            NoticeContent::LateDelete {
                detail: "Checkout left at /work/left".into(),
                problem: None,
                session_title: None,
                paths: Vec::new(),
            }
        );
    }

    /// Use the same recipe and error on every attempt. Only the run ID
    /// should distinguish these events, even across a read mark.
    async fn record_failed_agent_launch(store: &HelmStore, run: &str) {
        store
            .record_agent_launch_failure(
                run.into(),
                "dev".into(),
                farhelm_proto::ProviderKind::Tensorlake,
                None,
                format!("start{}end", "á".repeat(3000)),
                Arc::new(manager::FleetEvents::default()),
            )
            .await
            .unwrap();
    }

    /// A removed environment can never resolve its own notice. Reading
    /// resolves just that attempt and a second observation cannot reopen it.
    #[farhelm_testtrace::test]
    async fn failed_agent_launches_resolve_and_clear_by_run() {
        let h = FleetBuilder::new().await.start().await;
        record_failed_agent_launch(&h.store, "first").await;
        let first = h.store.notices().await.unwrap().notices.remove(0);
        let NoticeContent::AgentEnvironmentLaunchFailed { reason, .. } = &first.content else {
            panic!("wrong notice: {first:?}");
        };
        assert!(
            reason.starts_with("start") && reason.ends_with("end") && reason.chars().count() < 3000
        );
        mark(&h, "clear_resolved", &[first.id]).await;
        mark(&h, "read", &[first.id]).await;
        record_failed_agent_launch(&h.store, "first").await;
        record_failed_agent_launch(&h.store, "second").await;
        let notices = h.store.notices().await.unwrap().notices;
        assert_eq!(notices.len(), 2);
        assert!(
            notices
                .iter()
                .any(|n| n.id == first.id && n.read && n.resolved)
        );
        let other = notices.iter().find(|n| n.id != first.id).unwrap();
        assert!(!other.read && !other.resolved);
        mark(&h, "clear_resolved", &[first.id, other.id]).await;
        assert_eq!(
            h.store.notices().await.unwrap().notices,
            std::slice::from_ref(other)
        );
    }

    /// Schema 119 refuses launch notices. Widening that constraint must
    /// preserve even retired kinds and the high-water mark of cleared IDs,
    /// since another panel can still send marks for them.
    #[farhelm_testtrace::test]
    async fn agent_launch_migration_keeps_history_and_retired_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let host = rest_harness::local_id(&store).await;
        {
            let db = store.connection_for_test();
            let mut conn = db.lock();
            conn.execute_batch(&format!(
                "DROP TABLE notices; {AGENT_BLOCKED_SCHEMA} PRAGMA user_version = 119;"
            ))
            .unwrap();
            let tx = conn.transaction().unwrap();
            assert!(reconcile_session_limit(&tx, None, true).unwrap());
            assert!(reconcile_session_limit(&tx, None, false).unwrap());
            tx.execute(
                "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                 VALUES (?1, 'agent_blocked', 's', 0, 0, 0, '{}')", [host],
            ).unwrap();
            tx.execute(
                "UPDATE sqlite_sequence SET seq = 100 WHERE name = 'notices'",
                [],
            )
            .unwrap();
            tx.commit().unwrap();
        }
        assert!(
            store
                .record_agent_launch_failure(
                    "before".into(),
                    "dev".into(),
                    farhelm_proto::ProviderKind::Tensorlake,
                    None,
                    "failed".into(),
                    Arc::new(manager::FleetEvents::default()),
                )
                .await
                .is_err(),
            "the old schema must reject the new kind"
        );
        let old = store.notices().await.unwrap().notices;
        assert_eq!(old.len(), 1);
        assert!(old[0].read && old[0].resolved);
        drop(store);

        let migrated = HelmStore::open(&path).await.unwrap();
        assert_eq!(migrated.notices().await.unwrap().notices, old);
        assert_eq!(
            migrated
                .connection_for_test()
                .lock()
                .query_row(
                    "SELECT host_id FROM notices WHERE kind = 'agent_blocked'",
                    [],
                    |row| row.get::<_, HostId>(0),
                )
                .unwrap(),
            host
        );
        record_failed_agent_launch(&migrated, "after").await;
        let notices = migrated.notices().await.unwrap().notices;
        assert_eq!(notices.len(), 2);
        assert!(notices.iter().any(|n| n.id > 100
            && matches!(
                n.content,
                NoticeContent::AgentEnvironmentLaunchFailed { .. }
            )));
    }

    /// Helm schema 104 rebuilt the notices table to admit blocked-agent notices. Users' notices and read marks must
    /// survive it, and the id high-water mark too, or an acknowledgement a panel still holds could name a later notice.
    /// Specified: a database at 103 whose table cannot hold a blocked notice, holding one read and resolved notice with
    /// the id sequence at 100, keeps that notice unchanged across the upgrade, and a notice recorded after it gets an id
    /// above 100.
    #[farhelm_testtrace::test]
    async fn agent_blocked_migration_keeps_the_previous_table_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let host = rest_harness::local_id(&store).await;
        {
            let db = store.connection_for_test();
            let mut conn = db.lock();
            conn.execute_batch(&format!(
                "DROP TABLE notices; {NEW_ANNOUNCEMENT_SCHEMA}
                 DROP TABLE session_blocked;
                 PRAGMA user_version = 103;"
            ))
            .unwrap();
            let tx = conn.transaction().unwrap();
            assert!(reconcile_session_limit(&tx, None, true).unwrap());
            assert!(reconcile_session_limit(&tx, None, false).unwrap());
            assert!(
                tx.execute(
                    "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                     VALUES (?1, 'agent_blocked', 's', 0, 0, 0, '{}')",
                    [host],
                )
                .is_err(),
                "the premise: the old table refuses a blocked notice"
            );
            tx.execute(
                "UPDATE sqlite_sequence SET seq = 100 WHERE name = 'notices'",
                [],
            )
            .unwrap();
            tx.commit().unwrap();
        }
        let old = store.notices().await.unwrap().notices;
        assert_eq!(old.len(), 1);
        assert!(old[0].read && old[0].resolved);
        drop(store);

        let migrated = HelmStore::open(&path).await.unwrap();
        assert_eq!(migrated.notices().await.unwrap().notices, old);
        migrated
            .record_late_delete(
                crate::store::SessionKey::new(host, "s"),
                "Checkout left at /work/left".into(),
                "Former session".into(),
                vec!["/work/left".into()],
                Arc::new(manager::FleetEvents::default()),
            )
            .await
            .unwrap();
        let notices = migrated.notices().await.unwrap().notices;
        assert!(notices.contains(&old[0]));
        let late = notices
            .iter()
            .find(|notice| matches!(notice.content, NoticeContent::LateDelete { .. }))
            .expect("the late Delete notice");
        assert!(late.id > 100, "{late:?}");
    }

    /// No notice kind reads an `agent_blocked` row any more, and a single undecodable row would fail the whole read
    /// and leave every client's panel unavailable. The schema 105 step deletes such rows, but a database that kept one
    /// (its version rewound past that step, say) must still read. Specified: with one legacy `agent_blocked` row and
    /// one late Delete notice stored, the notice read succeeds and returns only the late Delete notice.
    #[farhelm_testtrace::test]
    async fn a_leftover_blocked_agent_notice_is_skipped_by_reads() {
        let dir = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = rest_harness::local_id(&store).await;
        store
            .record_late_delete(
                crate::store::SessionKey::new(host, "former"),
                "Checkout left at /work/left".into(),
                "Former session".into(),
                vec!["/work/left".into()],
                Arc::new(manager::FleetEvents::default()),
            )
            .await
            .unwrap();
        store
            .connection_for_test()
            .lock()
            .execute(
                "INSERT INTO notices (host_id, kind, condition_key, raised_at, read, resolved, content)
                 VALUES (?1, 'agent_blocked', 's', 0, 0, 0,
                     '{\"kind\":\"agent_blocked\",\"session_id\":\"s\",\"session_title\":\"t\",\"reason\":\"r\"}')",
                [host],
            )
            .expect("the premise: the current table still admits the retired kind");
        let notices = store
            .notices()
            .await
            .expect("the read tolerates the row")
            .notices;
        assert_eq!(notices.len(), 1, "{notices:?}");
        assert!(matches!(
            notices[0].content,
            NoticeContent::LateDelete { .. }
        ));
    }

    /// Wait for a particular state of a persisted ceiling notice. The
    /// observer publishes its own revision after saving it, even when the
    /// original session-list change was published earlier.
    async fn wait_for_limit(
        harness: &rest_harness::Harness,
        kind: NoticeContent,
        resolved: bool,
    ) -> Notice {
        let mut revisions = harness.manager.events().subscribe();
        tokio::time::timeout(std::time::Duration::from_secs(8), async {
            loop {
                if let Some(notice) = harness
                    .store
                    .notices()
                    .await
                    .unwrap()
                    .notices
                    .into_iter()
                    .find(|notice| notice.content == kind && notice.resolved == resolved)
                {
                    return notice;
                }
                revisions.changed().await.unwrap();
            }
        })
        .await
        .unwrap_or_else(|_| panic!("did not observe {kind:?} with resolved={resolved}"))
    }

    /// The app-wide condition includes live-only rows and can resolve while
    /// a host remains cut. A recurring condition keeps its identity and mark.
    #[farhelm_testtrace::test]
    async fn host_and_fleet_session_ceiling_notices_follow_independent_conditions() {
        let builder = FleetBuilder::new()
            .await
            .local(HostScript {
                sessions: vec![rest_harness::session("live-only", 1)],
                ..Default::default()
            })
            .await;
        let (builder, remote) = builder
            .ssh(
                "build.example.invalid",
                HostScript {
                    identity: Some("durable-install".into()),
                    sessions: (0..LIST_SESSIONS_CAP)
                        .map(|id| rest_harness::session(&format!("remote-{id}"), id as i64))
                        .collect(),
                    truncated: true,
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        harness.await_refreshed(remote).await;
        let listing = crate::aggregate::session_list(
            &harness.manager,
            &harness.store,
            &crate::store::SessionFilter::default(),
            crate::store::ListSort::Created,
        )
        .await
        .unwrap();
        assert_eq!(listing.total, LIST_SESSIONS_CAP as u64 + 1);
        let host = wait_for_limit(&harness, NoticeContent::HostSessionLimit, false).await;
        let fleet = wait_for_limit(&harness, NoticeContent::FleetSessionLimit, false).await;
        assert_eq!((host.host, fleet.host), (Some(remote), None));
        assert!(!host.read && !fleet.read);
        mark(&harness, "read", &[host.id, fleet.id]).await;
        harness.refresh_to_completion(remote).await;
        assert_eq!(
            wait_for_limit(&harness, NoticeContent::HostSessionLimit, false).await,
            Notice {
                read: true,
                ..host.clone()
            }
        );
        {
            let connection = harness.store.connection_for_test();
            let mut conn = connection.lock();
            let tx = conn.transaction().unwrap();
            assert!(
                !reconcile_session_limit(&tx, None, true).unwrap(),
                "another observation of the same fleet cut changes nothing"
            );
            tx.commit().unwrap();
        }

        let status = harness
            .manager
            .status(local)
            .expect("live-only host is connected");
        harness
            .manager
            .forget_session(
                &manager::SessionClaim {
                    host: local,
                    is_session_owned: false,
                    entry_uuid: status.entry_uuid,
                    incarnation: status.incarnation,
                    identity: None,
                },
                "live-only",
            )
            .await
            .unwrap();
        let resolved = wait_for_limit(&harness, NoticeContent::FleetSessionLimit, true).await;
        assert_eq!(resolved.id, fleet.id);
        assert!(resolved.read);
        assert_eq!(
            wait_for_limit(&harness, NoticeContent::HostSessionLimit, false)
                .await
                .id,
            host.id
        );

        harness
            .fleet
            .edit(remote, |script| script.truncated = false);
        harness.manager.refresh_now(remote);
        let resolved = wait_for_limit(&harness, NoticeContent::HostSessionLimit, true).await;
        assert_eq!(resolved.id, host.id);
        assert!(resolved.read);
        harness.fleet.edit(remote, |script| script.truncated = true);
        harness.manager.refresh_now(remote);
        let reopened = wait_for_limit(&harness, NoticeContent::HostSessionLimit, false).await;
        assert_eq!(reopened.id, host.id);
        assert!(reopened.read);

        harness.manager.refresh_now(local);
        let reopened = wait_for_limit(&harness, NoticeContent::FleetSessionLimit, false).await;
        assert_eq!(reopened.id, fleet.id);
        assert!(reopened.read);

        let reply = harness
            .router()
            .oneshot(request(
                "DELETE",
                &format!("/api/hosts/{remote}"),
                serde_json::json!({}),
            ))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::OK);
        assert_eq!(
            wait_for_limit(&harness, NoticeContent::FleetSessionLimit, true)
                .await
                .id,
            fleet.id
        );
        assert!(
            !harness
                .store
                .notices()
                .await
                .unwrap()
                .notices
                .iter()
                .any(|notice| notice.id == host.id)
        );
    }

    /// Exact IDs prevent a stale close from reading a newer notice, and clear
    /// never hides unresolved conditions. IDs remain retired across deletion.
    #[farhelm_testtrace::test]
    async fn marks_only_affect_supplied_ids_and_cleared_ids_are_never_reused() {
        let harness = FleetBuilder::new()
            .await
            .local(HostScript::default())
            .await
            .start()
            .await;
        let host = rest_harness::local_id(&harness.store).await;
        // A settled live peer removes connection-ladder invalidations from
        // the exact event-count comparison below.
        harness.await_refreshed(host).await;
        let claim = claim(&harness.store).await;
        record(&harness.store, &claim, &stuck("first"));
        let first = harness.store.notices().await.unwrap().notices[0].id;
        record(
            &harness.store,
            &claim,
            &CheckoutTrashListing {
                checkouts: vec![
                    stuck("first").checkouts.remove(0),
                    stuck("second").checkouts.remove(0),
                ],
                reports_retired: true,
                ..Default::default()
            },
        );
        let notices = harness.store.notices().await.unwrap().notices;
        let second = notices[0].id;
        assert!(second > first);
        let before = harness.manager.events().revision();
        mark(&harness, "read", &[first, first, -1]).await;
        assert_eq!(harness.manager.events().revision(), before + 1);
        assert!(!harness.store.notices().await.unwrap().notices[0].read);
        mark(&harness, "read", &[first]).await;
        assert_eq!(harness.manager.events().revision(), before + 1);
        mark(&harness, "clear_resolved", &[first, second]).await;
        assert_eq!(harness.store.notices().await.unwrap().notices.len(), 2);
        record(&harness.store, &claim, &stuck("second"));
        mark(&harness, "clear_resolved", &[first, second]).await;
        assert_eq!(harness.store.notices().await.unwrap().notices.len(), 1);
        record(&harness.store, &claim, &stuck("first"));
        assert!(harness.store.notices().await.unwrap().notices[0].id > second);
        mark(&harness, "read", &[first]).await;
        assert!(!harness.store.notices().await.unwrap().notices[0].read);
    }

    /// New routes inherit authentication and refuse incomplete/misspelled
    /// selectors rather than interpreting them as permission to mark all.
    #[farhelm_testtrace::test]
    async fn routes_authenticate_and_reject_ambiguous_mark_requests() {
        let harness = FleetBuilder::new().await.start().await;
        for (method, path, body) in [
            ("GET", "/api/notices", serde_json::Value::Null),
            (
                "POST",
                "/api/notices/marks",
                serde_json::json!({"action":"read","ids":[]}),
            ),
        ] {
            let response = harness
                .unauthenticated_router()
                .oneshot(request(method, path, body))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
        for body in [
            serde_json::json!({"action":"read"}),
            serde_json::json!({"action":"read","id":[]}),
            serde_json::json!({"action":"unread","ids":[]}),
            serde_json::json!({"action":"read","ids":[],"all":true}),
        ] {
            let response = harness
                .router()
                .oneshot(request("POST", "/api/notices/marks", body))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
        mark(&harness, "read", &[]).await;
        let value = json(
            harness
                .router()
                .oneshot(request("GET", "/api/notices", serde_json::Value::Null))
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(value, serde_json::json!({"notices":[]}));
    }

    /// Retarget/adoption must not file an old installation's failure beneath
    /// an entry that now belongs to another installation; removal cascades.
    #[farhelm_testtrace::test]
    async fn binding_checks_refuse_old_entries_and_host_removal_cascades() {
        let dir = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let mut claim = claim(&store).await;
        let original = claim.clone();
        claim.entry_uuid = "11111111-1111-4111-8111-111111111111".into();
        assert!(!record(&store, &claim, &stuck("first")));
        claim = original;
        claim.identity = Some("obsolete".into());
        assert!(!record(&store, &claim, &stuck("first")));
        claim.identity = None;
        assert!(record(&store, &claim, &stuck("first")));
        store
            .connection_for_test()
            .lock()
            .execute("DELETE FROM hosts WHERE id = ?1", [claim.host])
            .unwrap();
        assert!(store.notices().await.unwrap().notices.is_empty());
        assert!(!record(&store, &claim, &stuck("first")));
    }

    /// A cancelled HTTP read cannot release ordering while its already-started
    /// SQLite work is waiting for the connection. No scheduling sleep is needed:
    /// polling the future once hands the guards to Db::call synchronously.
    #[farhelm_testtrace::test]
    async fn cancelled_observation_keeps_request_and_registry_guards_until_database_completion() {
        let harness = FleetBuilder::new()
            .await
            .local(HostScript::default())
            .await
            .start()
            .await;
        let host = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(host).await;
        // No host-refresh wake may stand in for the cancelled observation.
        harness.refresh_to_completion(host).await;
        let before = harness.manager.events().revision();
        let (claim, _) = crate::sessions::host_client(&harness.state, host)
            .await
            .unwrap();
        let gate = harness.state.trash_requests.lock(host).await;
        let mut next = Box::pin(harness.state.trash_requests.lock(host));
        let mut registry = Box::pin(harness.manager.host_write_lock(host));
        {
            let db = harness.store.connection_for_test();
            let _held = db.lock();
            let mut observation =
                Box::pin(observe_trash(&harness.state, claim, stuck("first"), gate));
            assert!(observation.as_mut().now_or_never().is_none());
            drop(observation);
            assert!(
                next.as_mut().now_or_never().is_none(),
                "started DB work still owns trash ordering"
            );
            assert!(
                registry.as_mut().now_or_never().is_none(),
                "started DB work still owns registry fence"
            );
        }
        let _next = tokio::time::timeout(std::time::Duration::from_secs(10), next)
            .await
            .unwrap();
        let _registry = tokio::time::timeout(std::time::Duration::from_secs(10), registry)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(harness.store.notices().await.unwrap().notices.len(), 1);
        assert_eq!(
            harness.state.trash_requests.epoch(host),
            1,
            "cancellation cannot lose the committed Trash epoch"
        );
        assert!(
            harness.manager.events().revision() > before,
            "the committed revision must wake the rest of the fleet"
        );
    }

    /// A reply from a disconnected incarnation must not create shared evidence,
    /// even though the original caller may still receive its remote answer.
    #[farhelm_testtrace::test]
    async fn stale_incarnation_is_ignored_before_shared_observation() {
        let harness = FleetBuilder::new()
            .await
            .local(HostScript::default())
            .await
            .start()
            .await;
        let host = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(host).await;
        let (mut claim, _) = crate::sessions::host_client(&harness.state, host)
            .await
            .unwrap();
        claim.incarnation += 1;
        let gate = harness.state.trash_requests.lock(host).await;
        observe_trash(&harness.state, claim, stuck("first"), gate)
            .await
            .unwrap();
        assert!(harness.store.notices().await.unwrap().notices.is_empty());
        assert_eq!(harness.state.trash_requests.epoch(host), 0);
    }

    /// Different clients must pass through one host's ordering gate before
    /// routing, while another host's requests remain independent. An unreachable
    /// fixture makes bypass observable as an immediate routing error. Poll the
    /// handlers directly: auth's database read and mutation ownership's task
    /// handoff could otherwise explain a pending router future without a gate.
    /// The Delete hands its work to a task of its own (its reply is bounded),
    /// so the test lets that task run before checking it still waits.
    #[farhelm_testtrace::test]
    async fn trash_handlers_wait_for_their_host_gate_without_blocking_other_hosts() {
        let harness = FleetBuilder::new().await.start().await;
        let host = rest_harness::local_id(&harness.store).await;
        let guard = harness.state.trash_requests.lock(host).await;
        let mut list = Box::pin(crate::sessions::list_checkout_trash(
            State(Arc::clone(&harness.state)),
            axum::Json(serde_json::from_value(serde_json::json!({"host":host})).unwrap()),
        ));
        let mut delete = Box::pin(crate::sessions::delete_checkout_trash(
            State(Arc::clone(&harness.state)),
            axum::Json(
                serde_json::from_value(serde_json::json!({"host":host,"ids":["first"]})).unwrap(),
            ),
        ));
        assert!(
            list.as_mut().now_or_never().is_none(),
            "list waits before routing"
        );
        // The Delete's first poll only starts its work on a task of its own, which a bypass of the gate would let
        // finish (a routing error) as soon as it runs; give it every chance to, then check it is still waiting.
        let _ = delete.as_mut().now_or_never();
        for _ in 0..16 {
            tokio::task::yield_now().await;
        }
        assert!(
            delete.as_mut().now_or_never().is_none(),
            "Delete's own task waits for the gate too"
        );
        let unrelated = crate::sessions::list_checkout_trash(
            State(Arc::clone(&harness.state)),
            axum::Json(serde_json::from_value(serde_json::json!({"host":i64::MAX})).unwrap()),
        )
        .now_or_never()
        .expect("another host is never blocked by this host's gate")
        .into_response();
        assert_eq!(unrelated.status(), StatusCode::NOT_FOUND);
        drop(guard);
        assert_eq!(
            list.now_or_never()
                .expect("first queued caller owns the released gate")
                .into_response()
                .status(),
            StatusCode::CONFLICT
        );
        // The Delete's work runs on a task of its own (its reply is bounded while the cleanup goes on), so it takes the
        // released gate once that task runs rather than within one synchronous poll.
        assert_eq!(
            delete.await.into_response().status(),
            StatusCode::CONFLICT,
            "next caller proceeds after the first releases"
        );
    }

    /// The real HTTP/RPC seam records notices and wakes the window after an
    /// accepted Delete, with only that host's epoch changing. A storage failure
    /// preserves actual checkout evidence and carries a visible error instead
    /// of disguising it as an empty list.
    #[farhelm_testtrace::test]
    async fn forwarded_lists_and_delete_receipts_drive_changed_only_notices_and_errors() {
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (read, write) = tokio::io::split(peer);
            let mut reader = FrameReader::new(read);
            let mut writer = FrameWriter::new(write);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            for step in 0..6 {
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let reply = if step == 2 {
                    let ControlMsg::DeleteCheckoutTrash { req_id, ids } = request else {
                        panic!("expected Delete, got {request:?}");
                    };
                    assert_eq!(ids, ["first"]);
                    ControlMsg::CheckoutTrashDeleted {
                        req_id,
                        deleted: farhelm_proto::CheckoutTrashDeleted {
                            removed: ids,
                            issues: vec![],
                        },
                    }
                } else {
                    let ControlMsg::ListCheckoutTrash { req_id, .. } = request else {
                        panic!("expected List, got {request:?}");
                    };
                    let mut listing = stuck("first");
                    if step == 3 {
                        listing.checkouts[0].stuck = None;
                        listing.checkouts[0].removing = true;
                        listing.removing = true;
                    } else if step == 4 {
                        listing.checkouts.clear();
                    }
                    ControlMsg::CheckoutTrashListed { req_id, listing }
                };
                writer.write_control(&reply).await.unwrap();
            }
        });
        let harness = rest_harness::spliced_helm(client).await;
        let host = rest_harness::local_id(&harness.store).await;
        let mut id = None;
        for step in 0..6 {
            let before = harness.manager.events().revision();
            let epoch = harness.state.trash_requests.epoch(host);
            if step == 5 {
                harness
                    .store
                    .connection_for_test()
                    .lock()
                    .execute_batch("DROP TABLE notices;")
                    .unwrap();
            }
            let (path, body) = if step == 2 {
                (
                    "/api/checkout-trash/delete",
                    serde_json::json!({"host":host,"ids":["first"]}),
                )
            } else {
                ("/api/checkout-trash/list", serde_json::json!({"host":host}))
            };
            let value = json(
                harness
                    .router()
                    .oneshot(request("POST", path, body))
                    .await
                    .unwrap(),
            )
            .await;
            assert_eq!(
                harness.manager.events().revision(),
                before + u64::from(matches!(step, 0 | 2 | 4)),
                "step {step}"
            );
            let expected = epoch + u64::from(matches!(step, 0 | 2 | 4));
            let views = crate::hosts::host_views(&harness.state).await.unwrap();
            assert_eq!(
                views
                    .iter()
                    .find(|view| view.id == host)
                    .unwrap()
                    .trash_epoch,
                expected
            );
            assert_eq!(harness.state.trash_requests.epoch(i64::MAX), 0);
            if step == 0 {
                let notice = harness.store.notices().await.unwrap().notices.remove(0);
                let response = marks(
                    State(Arc::clone(&harness.state)),
                    axum::Json(Marks {
                        action: MarkAction::Read,
                        ids: vec![notice.id],
                    }),
                )
                .await
                .into_response();
                assert_eq!(response.status(), StatusCode::NO_CONTENT);
                assert_eq!(
                    harness.state.trash_requests.epoch(host),
                    expected,
                    "acknowledging a notice does not change Trash"
                );
            }
            if step == 5 {
                assert_eq!(value["checkouts"][0]["id"], "first");
                assert!(
                    value["notice_error"]
                        .as_str()
                        .unwrap()
                        .contains("Could not save")
                );
            } else {
                assert!(value.get("notice_error").is_none());
                let notice = harness.store.notices().await.unwrap().notices.remove(0);
                assert_eq!(*id.get_or_insert(notice.id), notice.id);
                assert_eq!(notice.resolved, step == 4);
                if step == 2 {
                    assert_eq!(value["removed"], serde_json::json!(["first"]));
                }
            }
        }
        peer.await.unwrap();
    }
}
