//! The merged, multi-host session list the REST edge serves: every host's
//! rows, held and sorted in memory, handed to a client as one array.
//!
//! ## Where the rows come from
//!
//! Not from the hosts. Every connected host's actor drains its supervisor's
//! whole list into helm.db's session cache ([`crate::manager`]), and this
//! module merges what is in that cache — live hosts' latest refresh and down
//! hosts' last-known entries alike — into one order. Connection controls
//! the `stale` flag. Current permissions also need a successful refresh
//! on that connection. Neither changes where the rows are read from.
//! That is what keeps a flapping or slow host off the request path:
//! a list read is a local read, and its latency is the store's.
//!
//! One host does not fit that rule and cannot be made to: a supervisor that
//! reports NO identity, against a registry row that has none on record
//! either, has nothing for the cache's identity-bound write to bind to, so
//! its refreshes are never persisted. Its sessions come from the list its
//! actor holds in memory ([`HostSnapshot::live_sessions`]) and are merged in
//! here. They serve exactly while it is connected and vanish when it is not
//! — there is no durable copy, so there is nothing honest to show once the
//! connection is gone. Such a host is excluded from the PERSISTED scope in
//! the same snapshot the merge is built from, so one that reconnects with
//! an identity mid-request cannot appear on both sides at once.
//!
//! (A row that HAS a recorded identity meeting an identity-less hello is a
//! different situation entirely: it freezes rather than serving — see
//! [`crate::manager::HostState::IdentityUnverified`].)
//!
//! ## Whole, in memory, by contract
//!
//! R-H5R6G and R-BC26T fix the scale this list is built for
//! (tens of sessions on a few hosts) and says outright that no layer
//! paginates, cursors, streams, or indexes it: the whole fleet is read,
//! sorted, counted and served per request, and the one bound is the cap
//! ([`farhelm_proto::LIST_SESSIONS_CAP`]) every supervisor already applies
//! to its own reply. A read here therefore decodes every cached row in
//! scope — up to the cap PER HOST, so the input work grows with the number
//! of cache-serving hosts while only the merged OUTPUT is cut back to one
//! cap — and sorts them in Rust. At the scale R-H5R6G fixes that input is
//! a few hundred small JSON payloads. An earlier shape paged this list with keyset cursors over
//! per-order indexes; the cursor-drift edge cases that came with sorting
//! by mutable keys under pagination (a row crossing the cursor between two
//! pages) do not exist for a reply that is a snapshot, which is the whole
//! reason the simpler shape is the wanted one.
//!
//! ## The order, and the three of them
//!
//! Creation time descending, session id ascending, host id ascending — the
//! wire's own order (`farhelm-supervisor`'s `list_order_key`) with one extra
//! component, so a merged list reads as one list rather than as
//! concatenated per-host ones. A caller may ask for recent activity or for
//! title instead ([`store::ListSort`]); each of those leads with its own
//! component and ends in that creation-order tail, so every order is total
//! and two reads of an unchanged fleet come back identical. The activity
//! order's leading component is itself two parts: connected Running and
//! Waiting rows first, everything else after, with the work-start key
//! ordering inside both groups. "Waiting" there, and in the status filter,
//! counts a session whose agent said it is blocked
//! (`SessionRow::effectively_waiting`). What changes with the sort is the sequence;
//! nothing about WHICH rows the view holds, so neither count moves —
//! although past the cap the sequence decides which rows survive at all.
//! Hosts go on reporting their sessions in whatever order they like: the
//! sort is a property of this merged view and of nothing underneath it.
//!
//! Title order lowercases each whole title once with `str::to_lowercase`.
//! `NaturalKey` compares the result by code point except where both
//! titles have ASCII digits. There it compares the numbers, so the names
//! Farhelm gives unnamed checkouts sort as `repo-9`, `repo-10` (R-S8RR8).
//!
//! ## Filtering, and why it happens HERE
//!
//! The session list (`CONTRACT/session-list.md`) filters by host, directory, status and
//! title, and every one of those predicates is applied in this merged view
//! — not in the drains, and not in the client.
//!
//! Not in the DRAINS: a filtered drain would cache a partial list, and the
//! cache's whole job is to be the complete last-known state of a host that
//! may be gone by the time anyone asks. Host filters, identity-less
//! sessions, and stale retained rows only exist merged anyway.
//!
//! Not in the CLIENT: the count has to be a claim about the whole view,
//! and the client only ever holds what it was sent. Applied here, "N
//! matching of M" is computed from the same array the rows come out of.
//!
//! So both sources are narrowed by one predicate ([`store::SessionFilter`]),
//! and a FILTERED reply carries TWO counts: how many matched, and how many
//! the VIEW holds. An UNFILTERED reply carries only that total
//! and makes no matching claim at all (see [`SessionListBody::matching`]).
//!
//! ## One snapshot, one answer
//!
//! The rows, both counts and the `truncated` flag are all computed from
//! one in-memory array built from one store read and one manager
//! snapshot, so "the count and these rows describe one moment" is true by
//! construction. There is no count cache: a count is a pass over an array
//! the request is already holding, and the arrangement this replaced — a
//! cache keyed by a store generation, with a long argument about which
//! keys were unsafe — existed only because counting per PAGE made a walk
//! quadratic. With no pages there is nothing to amortize.

use crate::manager::{ConnectionManager, HostSnapshot};
use crate::store::{self, HelmStore, HostId, HostKind};
use farhelm_proto::notices::LateAction;
use farhelm_proto::{LIST_SESSIONS_CAP, SessionInfo, SessionStatus};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;

impl HostSnapshot {
    /// Session rows and agent replies name the host as it was when we took
    /// the snapshot, even if an alias edit has since reached the registry.
    pub(crate) fn display_name(&self) -> String {
        host_display_name(
            self.kind,
            self.destination.as_deref(),
            self.alias.as_deref(),
            self.environment_name.as_deref(),
        )
    }
}

/// The registry name used for display, alias collision checks and agent resolution (R-M0J81).
/// An environment's destination can be a transport coordinate, so the name comes from its binding.
pub(crate) fn host_display_name(
    kind: HostKind,
    destination: Option<&str>,
    alias: Option<&str>,
    environment_name: Option<&str>,
) -> String {
    if let Some(alias) = alias {
        return alias.to_owned();
    }
    match kind {
        // The local row is reserved for the machine running the helm (R-FMHRZ).
        // Using its hostname here would give it a second, changeable identity.
        HostKind::Local => "this machine",
        HostKind::Ssh => destination.unwrap_or_default(),
        HostKind::Podman | HostKind::Tensorlake => environment_name.unwrap_or_default(),
    }
    .to_owned()
}

pub(crate) use farhelm_proto::ui_channel::SessionRow;

/// A session's notification marks as the row builder needs them: read
/// through, cleared through. `(0, 0)` for a session nobody has read or
/// cleared anything of.
pub(crate) type NotificationMarks = (u64, u64);

/// Apply `marks` to a session's notifications: drop the cleared ones, keep
/// at most the [`farhelm_proto::SESSION_NOTIFICATION_CAP`] newest, newest
/// first, and return the read mark for the row. Shared by the listing and
/// the single-session read so both answer with the same shape.
///
/// The cap is enforced here as well as in the supervisor because the list
/// is peer data: a supervisor that sent more, or out of order, must not
/// grow the UI's popover past what R-KPMHA promises.
pub(crate) fn apply_notification_marks(info: &mut SessionInfo, marks: NotificationMarks) -> u64 {
    let (read_through, cleared_through) = marks;
    // A sequence number SQLite cannot store could never be marked, which
    // would leave its bell loud for good; a real supervisor cannot produce
    // one, since its own numbers live in SQLite too.
    info.notifications.retain(|notification| {
        notification.seq > cleared_through && i64::try_from(notification.seq).is_ok()
    });
    info.notifications
        .sort_by_key(|notification| std::cmp::Reverse(notification.seq));
    // One entry per sequence number, for the same reason as the cap.
    info.notifications
        .dedup_by_key(|notification| notification.seq);
    info.notifications
        .truncate(farhelm_proto::SESSION_NOTIFICATION_CAP);
    read_through
}

pub(crate) use farhelm_proto::ui_channel::SessionList as SessionListBody;

/// A late Restart can leave every session field unchanged. Keep the
/// comparison numbers in memory only (R-CN3XF).
#[derive(Default)]
pub(crate) struct LateSuccesses(Mutex<SuccessState>);

/// Allocate and publish under one lock so concurrent completions cannot
/// publish out of order. Keep the sequence even when the last row goes
/// away. A window can still hold the previous number for that session.
#[derive(Default)]
struct SuccessState {
    sequence: u64,
    rows: HashMap<store::SessionKey, BTreeMap<LateAction, u64>>,
}

impl LateSuccesses {
    /// Only hold this lock over in-memory work. Host removal can take it
    /// with the actor map locked, so never call the manager under it.
    fn state(&self) -> std::sync::MutexGuard<'_, SuccessState> {
        self.0.lock().expect("late successes mutex poisoned")
    }

    /// Capture this completion's place in the sequence before sampling the
    /// listing for cleanup. Numbers start at one so readers can use zero
    /// for a row that has never reported a late success.
    pub(crate) fn record(&self, key: &store::SessionKey, action: LateAction) -> u64 {
        let mut state = self.state();
        state.sequence += 1;
        let number = state.sequence;
        state
            .rows
            .entry(key.clone())
            .or_default()
            .insert(action, number);
        number
    }

    /// The listing can predate concurrent completions. Neither they nor
    /// the completion that triggered this read can be pruned by it, even
    /// if a cache write failed or the host cut its list at the cap.
    pub(crate) fn prune(&self, host: HostId, listed: &[SessionInfo], before: u64) {
        let ids: HashSet<_> = listed.iter().map(|info| info.id.as_str()).collect();
        self.state().rows.retain(|key, values| {
            key.host != host
                || ids.contains(key.session_id.as_str())
                || values.values().any(|&value| value >= before)
        });
    }

    /// Both branches of the detail read carry the same values as the list.
    pub(crate) fn get(&self, key: &store::SessionKey) -> BTreeMap<LateAction, u64> {
        self.state().rows.get(key).cloned().unwrap_or_default()
    }

    /// A confirmed Delete (including Replace's source) ends the row's lifetime.
    pub(crate) fn forget(&self, key: &store::SessionKey) {
        self.state().rows.remove(key);
    }

    /// Removal and adoption both discard the old installation's sessions.
    pub(crate) fn forget_host(&self, host: HostId) {
        self.state().rows.retain(|key, _| key.host != host);
    }
}

/// Helm-owned state joined to a row by its registry entry and session ID.
/// Keep them together so a row builder cannot pair the observations from one
/// session with another session's viewer state.
#[derive(Default)]
struct ViewerState {
    late_successes: BTreeMap<LateAction, u64>,
    seen: Option<store::SeenRecord>,
    placement: store::SessionPlacement,
    marks: NotificationMarks,
    mute: Option<store::MuteEntry>,
    /// The agent's `farhelm agent notify` mark (`store::session_blocked`).
    blocked: bool,
}

/// A connection makes a row live for ordering, but only a successful
/// listing can vouch for current permissions (R-QJB3P). Keep run-long
/// warnings and leave the underlying cache intact across reconnect.
fn project_permissions(state: &crate::manager::HostState, info: &mut SessionInfo) {
    use crate::manager::{HostState, RefreshHealth};
    if !matches!(
        state,
        HostState::Connected {
            last_refresh: RefreshHealth::Ok { .. },
            ..
        }
    ) && let Some(summary) = &mut info.permission_summary
    {
        summary.source = Default::default();
        summary.risk = Default::default();
    }
}

/// Tag one host's session with that host, for the merged list.
///
/// `identity` is the registry's recorded install identity for the host —
/// passed alongside the snapshot rather than read from it because the
/// snapshot cannot carry a fresh one: first contact writes the identity to
/// helm.db without the actor being reconciled, so a snapshot-side copy
/// would sit at `NULL` for most hosts most of the time (the same reasoning
/// `hosts`' module doc gives for joining the two reads in `host_views`).
fn row_of(
    host: &HostSnapshot,
    identity: Option<&str>,
    mut info: SessionInfo,
    viewer: ViewerState,
) -> SessionRow {
    project_permissions(&host.state, &mut info);
    let notifications_read_through = apply_notification_marks(&mut info, viewer.marks);
    let activity_order_hold = viewer
        .mute
        .and_then(|mute| mute.order_hold(info.effective_work_started_at()));
    SessionRow {
        info,
        late_successes: viewer.late_successes,
        notifications_read_through,
        host: host.id,
        entry_uuid: host.entry_uuid.clone(),
        host_identity: identity.map(str::to_string),
        host_name: host.display_name(),
        seen_activity_at: viewer.seen.map(|seen| seen.activity_at),
        seen_marked_at: viewer.seen.and_then(|seen| seen.marked_at),
        pinned: viewer.placement.pin_position.is_some(),
        pin_position: viewer.placement.pin_position,
        group: viewer.placement.group,
        mute: viewer.mute.and_then(store::MuteEntry::active),
        activity_order_hold,
        stale: !host.state.is_connected(),
        blocked: viewer.blocked,
    }
}

// ---- Ordering ---------------------------------------------------------

/// The creation-order tail every sort ends in: `created_at` descending,
/// session id ascending, host id ascending. Total on its own, which is what
/// makes every order total.
fn creation_tail(row: &SessionRow) -> (std::cmp::Reverse<i64>, &str, HostId) {
    (
        std::cmp::Reverse(row.info.created_at),
        row.info.id.as_str(),
        row.host,
    )
}

/// Whether a row belongs to the Activity order's first group: a connected
/// Waiting report or a connected Running report whose order is free to move.
/// Waiting is the effective status ([`SessionRow::effectively_waiting`]), so a
/// session whose agent said it is blocked joins the group whatever the
/// supervisor reports, as a detected question does.
///
/// "Connected" is the whole of the freshness claim — `stale` is set from
/// `HostState::is_connected` alone, so a connected host's old cached Running
/// report sorts here too, before any new observation has landed. That is the
/// approved contract, not a verdict that work is happening right now. Idle,
/// Unknown, every ended state, and any stale row sort in the second group,
/// however new their work-start key is.
fn is_active(row: &SessionRow) -> bool {
    !row.stale
        && (row.effectively_waiting()
            || (row.info.status == SessionStatus::Running && row.activity_order_hold.is_none()))
}

/// While a mute holds the order, use the previous burst's key. A connected
/// Waiting report, or a connected blocked session, breaks through in both
/// group and key until the wait or the mark clears.
fn activity_order_key(row: &SessionRow) -> i64 {
    let live_key = row.info.effective_work_started_at();
    if !row.stale && row.effectively_waiting() {
        live_key
    } else {
        row.activity_order_hold.unwrap_or(live_key)
    }
}

/// A lowercased title whose numbers compare equal regardless of padding.
/// Even a trailing `02` ties with `2`, leaving the creation tail to decide.
/// Deriving `PartialEq` would make those same keys unequal.
struct NaturalKey(String);

/// Take the leading ASCII digit run and return just its significant digits.
/// Comparing length first makes lexical order work for numbers of any
/// size. Every spelling of zero gives the empty slice.
fn take_number<'a>(title: &mut &'a str) -> &'a str {
    let len = title.bytes().take_while(u8::is_ascii_digit).count();
    let (digits, rest) = title.split_at(len);
    *title = rest;
    digits.trim_start_matches('0')
}

impl Ord for NaturalKey {
    fn cmp(&self, other: &Self) -> Ordering {
        let (mut left, mut right) = (self.0.as_str(), other.0.as_str());
        loop {
            let order = match (left.chars().next(), right.chars().next()) {
                (Some(a), Some(b)) if a.is_ascii_digit() && b.is_ascii_digit() => {
                    let a = take_number(&mut left);
                    let b = take_number(&mut right);
                    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
                }
                (Some(a), Some(b)) => {
                    left = &left[a.len_utf8()..];
                    right = &right[b.len_utf8()..];
                    a.cmp(&b)
                }
                (a, b) => return a.cmp(&b),
            };
            if order != Ordering::Equal {
                return order;
            }
        }
    }
}

impl PartialOrd for NaturalKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for NaturalKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for NaturalKey {}

/// Sort `rows` into `sort`'s order, in place.
///
/// One function for all three orders so the tail is shared by
/// construction rather than by three copies agreeing. The title key is
/// computed once per row (`sort_by_cached_key`) because lowercasing a title
/// per comparison would allocate `n log n` strings for a sort that runs on
/// every refresh.
///
/// The Activity order leads with the active-first grouping ([`is_active`])
/// and keeps the work-start comparison inside both groups, so a status or
/// connectivity change can move a row without touching its key: a connected
/// Running report after a restart restores first-group membership on the
/// preserved key, while completion into an ended state leaves that group
/// without advancing the key.
pub(crate) fn sort_rows(rows: &mut [SessionRow], sort: store::ListSort) {
    match sort {
        store::ListSort::Created => rows.sort_by(|a, b| creation_tail(a).cmp(&creation_tail(b))),
        store::ListSort::Activity => rows.sort_by(|a, b| {
            // `false < true`, so the grouping comparison is reversed to put
            // the active rows first. Inside each group the held or live
            // work-start key comes before the stable creation-order tail.
            is_active(b)
                .cmp(&is_active(a))
                .then_with(|| activity_order_key(b).cmp(&activity_order_key(a)))
                .then_with(|| creation_tail(a).cmp(&creation_tail(b)))
        }),
        store::ListSort::Title => rows.sort_by_cached_key(|row| {
            // The cached key has to own the id while the rows move.
            let (created, id, host) = creation_tail(row);
            (
                NaturalKey(row.info.title.to_lowercase()),
                created,
                id.to_owned(),
                host,
            )
        }),
    }
}

// ---- Assembly ---------------------------------------------------------

/// Build the reply from the merged view: filter, count, sort, cap.
///
/// The pure core of [`session_list`], separated so the merge/sort/cap/count
/// rules can be pinned without a fleet. `view` is every decodable fleet row;
/// a cached row that no longer decodes is not in it and not
/// counted — see `store::CachedRow`); `hosts_truncated` says whether any
/// host's own list was cut at the wire's cap.
///
/// Order of operations is a contract, not an accident: the filter is
/// applied before the cap, so `matching` describes the whole view and the
/// cap cuts a SORTED array — a fleet past the cap loses the suffix of the
/// complete order, which under `created` is the oldest rows and under
/// `title` is the end of the alphabet. Under `activity` the inactive rows
/// go first, but the cut is not confined to them: when the active group
/// alone exceeds the cap, active rows are omitted too. That is what the
/// cut-list notice (R-39S32) means to the client that sees the flag.
fn assemble(
    view: Vec<SessionRow>,
    filter: &store::SessionFilter,
    sort: store::ListSort,
    hosts_truncated: bool,
) -> SessionListBody {
    let total = view.len() as u64;
    let mut sessions: Vec<SessionRow> = view
        .into_iter()
        .filter(|row| filter.matches(row.host, &row.info, row.blocked))
        .collect();
    let matching = (!filter.is_empty()).then_some(sessions.len() as u64);
    sort_rows(&mut sessions, sort);
    let capped = sessions.len() > LIST_SESSIONS_CAP;
    sessions.truncate(LIST_SESSIONS_CAP);
    SessionListBody {
        sessions,
        groups: Vec::new(),
        total,
        matching,
        truncated: hosts_truncated || capped,
    }
}

/// The whole merged list, filtered and ordered as asked.
///
/// Reads the persisted cache for every host that serves from it, the
/// in-memory list of every host that does not, and hands the union to
/// [`assemble`]. See the module docs for why the whole fleet is read per
/// request and why that is the wanted shape.
pub(crate) async fn session_list(
    manager: &ConnectionManager,
    store: &HelmStore,
    filter: &store::SessionFilter,
    sort: store::ListSort,
) -> anyhow::Result<SessionListBody> {
    session_list_staged(
        manager,
        store,
        filter,
        sort,
        std::future::ready(()),
        std::future::ready(()),
    )
    .await
}

/// [`session_list`], with seams where a test can stage a concurrent fleet
/// mutation.
///
/// `staged` is awaited BEFORE anything about the fleet is sampled, which
/// makes it the barrier the coherence property is stated against: whatever
/// happens inside it is entirely in this request's past, so every number
/// the reply carries must describe the world after it. Production passes a
/// ready future, so the seam costs a poll.
///
/// `staged_between_reads` is awaited between the registry-identity read and
/// the fleet snapshot — the window where a retarget skews the identity join.
/// The read order makes that skew fail SAFE (see the comment at the identity
/// join), and the test standing on this seam is what keeps a refactor from
/// quietly swapping the reads back into the dangerous order.
async fn session_list_staged(
    manager: &ConnectionManager,
    store: &HelmStore,
    filter: &store::SessionFilter,
    sort: store::ListSort,
    staged: impl std::future::Future<Output = ()>,
    staged_between_reads: impl std::future::Future<Output = ()>,
) -> anyhow::Result<SessionListBody> {
    staged.await;
    // The registry-identity join for `SessionRow::host_identity` — a second
    // read beside the snapshot, on the same two-reads-joined terms as
    // `hosts::host_views` and for the same reason (see `row_of`): helm.db is
    // the authority for recorded identity, and the snapshot cannot carry a
    // fresh copy.
    //
    // ORDER MATTERS: identities are read BEFORE the snapshot, and that is a
    // correctness invariant, not style. The two reads can straddle a
    // retarget, and the direction of the skew decides who gets hurt. Read
    // this way, a retarget landing between them yields the PREDECESSOR's
    // identity on the SUCCESSOR's sessions — the create default's install
    // check sees a mismatch and falls back to the local row, the safe
    // direction. Read the other way (snapshot first), the same window
    // labels the predecessor's sessions with the successor's identity — a
    // false MATCH that defaults a create onto the wrong machine, which is
    // precisely the bug `host_identity` exists to close.
    // `a_retarget_between_the_identity_read_and_the_snapshot_fails_safe`
    // stands on the seam below to keep the order honest.
    let registry = store.list_hosts().await?;
    let identities: std::collections::HashMap<HostId, Option<String>> = registry
        .iter()
        .map(|row| (row.id, row.host_identity.clone()))
        .collect();
    staged_between_reads.await;
    // Sample successes before either source of session data. A Rename
    // updates its row first. Reading the other way around could pair its
    // new number with the old title and clear the row's waiting line too early.
    let mut successes = manager.late_successes.state().rows.clone();
    // ONE snapshot for the scope, the live rows and the live per-host cap
    // flags alike, so the counts and the rows are one answer.
    let snapshots = manager.snapshots();
    let by_id: std::collections::HashMap<HostId, &HostSnapshot> = snapshots
        .iter()
        .map(|snapshot| (snapshot.id, snapshot))
        .collect();

    // A host serving from MEMORY is excluded from the persisted scope, in
    // this same snapshot. Both halves of that matter: an identity-less host
    // writes no cache, so including it costs nothing — until it reconnects
    // WITH an identity mid-request, at which point the snapshot still shows
    // its in-memory list while the cache already holds the same sessions,
    // and every one of them appears twice in the list and twice in the
    // total. Scoping from the one snapshot the merge is built on makes the
    // two views disjoint by construction rather than by timing.
    let scope: Vec<HostId> = snapshots
        .iter()
        .filter(|snapshot| snapshot.live_sessions.is_none())
        .map(|snapshot| snapshot.id)
        .collect();
    // Deliberately NOT narrowed to the host filter's host: `total` is the
    // size of the whole view whatever the filter says (the "M" the UI
    // prints "N matching of M" against), and a host filter is a filter
    // like any other. Reading only the named host's rows would make the
    // denominator follow the filter — exactly the comparison of a number
    // against itself that `SessionListBody::total` rules out.

    let mut view: Vec<SessionRow> = Vec::new();
    // Rows and per-host cap flags in ONE store read (`cached_slice`), so
    // the flag always describes exactly these rows: a refresh replaces both
    // in one transaction, and two separate reads could pair a newly capped
    // cache's rows with its pre-cap "complete" flag.
    let slice = store.cached_slice(&scope).await?;
    // The seen-state join for `SessionRow::seen_activity_at`: one read of
    // every id this reply could possibly carry — cache-served rows and
    // identity-less hosts' in-memory ones alike — gathered before either
    // build loop below rather than looked up per row, so a fleet-sized
    // listing reads bounded batches instead of one query per session. Pair
    // each ID with the host from this same row/snapshot; viewer state must
    // never follow a bare ID onto a different entry.
    // Unlike the identity join above, there is no read-ordering hazard here
    // to document: a `mark_seen`/`clear_seen` racing this read merely shows
    // up on the next poll instead of this one, the same staleness every
    // other field in this reply already tolerates.
    let mut seen_ids: Vec<store::SessionKey> = slice
        .rows
        .iter()
        .map(|cached| store::SessionKey::new(cached.host, &cached.info().id))
        .collect();
    for snapshot in &snapshots {
        if let Some(live) = &snapshot.live_sessions {
            seen_ids.extend(
                live.iter()
                    .map(|info| store::SessionKey::new(snapshot.id, &info.id)),
            );
        }
    }
    // Unmuting and marking seen commit together. Read the mute first so a
    // just-unmuted row cannot pick up a stale pre-unmute seen stamp.
    let mutes = store.session_mutes(&seen_ids).await?;
    let seen = store.seen_records(&seen_ids).await?;
    let groups = store.session_group_projection(&seen_ids).await?;
    // The notification marks, joined the same way and for the same reason.
    let notification_marks = store.notification_marks(&seen_ids).await?;
    // Join each mark to the agent that set it. The mark can get ahead of the listing or outlive its agent.
    let blocked = store.blocked_agents(&seen_ids).await?;
    let mut viewer_state = |key: &store::SessionKey, agent: &Option<String>| ViewerState {
        late_successes: successes.remove(key).unwrap_or_default(),
        seen: seen.get(key).copied(),
        placement: groups.placements.get(key).copied().unwrap_or_default(),
        marks: notification_marks.get(key).copied().unwrap_or_default(),
        mute: mutes.get(key).copied(),
        blocked: blocked.get(key) == Some(agent),
    };
    for cached in slice.rows {
        let Some(host) = by_id.get(&cached.host) else {
            // A host the registry knows but the manager has no actor for
            // is a window during removal; its rows have nowhere to hang.
            continue;
        };
        let key = store::SessionKey::new(cached.host, &cached.info().id);
        let viewer = viewer_state(&key, &cached.info().agent_instance);
        view.push(row_of(
            host,
            identities.get(&cached.host).and_then(Option::as_deref),
            cached.into_info(),
            viewer,
        ));
    }
    // A cache-serving host's cap flag comes from the CACHE (the same
    // `cached_slice` read as its rows): the flag describes the rows being
    // served, and those rows are served in every non-connected state and
    // across a helm restart. Gating it on the connection would present a
    // capped host's stale list as the whole one — the case R-39S32
    // forbids. The one host without a cache
    // (identity-less, serving from the actor's memory) carries its flag on
    // the snapshot beside its rows.
    //
    // A HOST filter scopes the notice, on both paths: a request for one
    // host's sessions cannot be missing rows another host's cap cut, so an
    // unrelated capped host must not mark it incomplete. Only the host
    // dimension gets this, a one-session read included, since its key names
    // its host (`SessionFilter::host_scope`) — for every other filter
    // (title, status, directory) an omitted row COULD have matched,
    // so any capped host keeps the conservative any-host rule.
    let counts_toward_notice =
        |host: HostId| filter.host_scope().is_none_or(|scoped| scoped == host);
    let mut hosts_truncated = slice
        .truncated_hosts
        .iter()
        .any(|host| counts_toward_notice(*host));
    for snapshot in &snapshots {
        let Some(live) = &snapshot.live_sessions else {
            continue;
        };
        if snapshot.list_truncated && counts_toward_notice(snapshot.id) {
            hosts_truncated = true;
        }
        let identity = identities.get(&snapshot.id).and_then(Option::as_deref);
        // Equal suffixes on other entries are independent sessions. Duplicate
        // IDs within this entry were already refused by the shared drain.
        for info in live.iter() {
            let key = store::SessionKey::new(snapshot.id, &info.id);
            view.push(row_of(
                snapshot,
                identity,
                info.clone(),
                viewer_state(&key, &info.agent_instance),
            ));
        }
    }
    let mut body = assemble(view, filter, sort, hosts_truncated);
    body.groups = groups.roster;
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::{RestartOffer, SessionStatus};

    /// Reconnecting can expose an old green shield before the first list
    /// or after a failed refresh. Downgrade that reading without clearing
    /// earlier bypass evidence. A fresh list can establish access again.
    #[test]
    fn only_a_successful_refresh_supplies_current_permissions() {
        use crate::manager::{HostState, RefreshHealth};
        use farhelm_proto::direct_agent::permissions::{
            PermissionEvidence, PermissionRisk, PermissionSummary,
        };
        for (refresh, current) in [
            (RefreshHealth::Pending, false),
            (
                RefreshHealth::Failed {
                    error: "read failed".into(),
                },
                false,
            ),
            (RefreshHealth::Ok { sessions: 1 }, true),
        ] {
            let state = HostState::Connected {
                last_refresh: refresh,
                identity: Some("host".into()),
                build_version: "1".into(),
            };
            for observed in [false, true] {
                let mut info = row("a", 1, 1).info;
                info.permission_summary = Some(PermissionSummary {
                    source: PermissionEvidence::Reported,
                    risk: PermissionRisk::Restricted,
                    observed_unrestricted: observed,
                    ..Default::default()
                });
                project_permissions(&state, &mut info);
                let summary = info.permission_summary.unwrap();
                assert_eq!(summary.guarded(false), current && !observed);
                assert_eq!(summary.observed_unrestricted, observed);
                assert_eq!(summary.source == PermissionEvidence::Unknown, !current);
            }
        }
    }

    /// A row with only the fields this module's ordering and counting care
    /// about; everything else is filler.
    fn row(id: &str, created_at: i64, host: HostId) -> SessionRow {
        SessionRow {
            info: SessionInfo {
                persistent_hook_setup: Default::default(),
                tracking_skip: None,
                terminal_missing: false,
                unsaved_conversation: None,
                launch_order: Default::default(),
                screen_yolo: false,
                permission_summary: None,
                claude_trust_prompt: false,
                unknown_authoritative: false,
                workspace_trust_prompt: false,
                agent_instance: None,
                restart_settling: false,
                has_background_work: false,
                background_work_unknown: false,
                agent_kind: farhelm_proto::AgentKind::Generic,
                id: id.to_string(),
                title: id.to_string(),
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
            },
            host,
            entry_uuid: format!("00000000-0000-4000-8000-{host:012x}"),
            host_identity: None,
            host_name: "this machine".to_string(),
            seen_activity_at: None,
            seen_marked_at: None,
            pinned: false,
            pin_position: None,
            group: None,
            mute: None,
            activity_order_hold: None,
            notifications_read_through: 0,
            stale: false,
            blocked: false,
            late_successes: Default::default(),
        }
    }

    fn ids(rows: &[SessionRow]) -> Vec<&str> {
        rows.iter().map(|row| row.info.id.as_str()).collect()
    }

    /// The creation order is time descending, then session id, then host —
    /// total down to the third component, so two reads of an unchanged
    /// fleet come back identical and the cap always cuts the same rows.
    #[farhelm_testtrace::test]
    fn the_order_is_time_descending_then_id_then_host() {
        let mut rows = vec![
            row("a", 100, 2),
            row("b", 100, 1),
            row("a", 100, 1),
            row("b", 200, 1),
        ];
        sort_rows(&mut rows, store::ListSort::Created);
        let keyed: Vec<(&str, HostId)> = rows
            .iter()
            .map(|row| (row.info.id.as_str(), row.host))
            .collect();
        assert_eq!(
            keyed,
            [("b", 1), ("a", 1), ("a", 2), ("b", 1)],
            "newest first; equal times by session id, not by host; the host id is the final \
             tiebreak so the order is total even where two hosts claim one session id"
        );
    }

    /// Each of the other two orders leads with its own component and then
    /// falls into the SAME creation-order tail, and the title order is
    /// case-insensitive across Unicode. The tail is the property worth
    /// pinning: a sort whose leading component ties has to break that tie
    /// identically to every other sort, or the same fleet could come back
    /// in two different sequences on two reads.
    #[farhelm_testtrace::test]
    fn the_other_orders_lead_with_their_own_component_and_share_the_tail() {
        let keyed = |id: &str, created_at: i64, work_start: i64, title: &str| {
            let mut row = row(id, created_at, 1);
            row.info.last_work_started_at = work_start;
            row.info.title = title.to_string();
            row
        };

        let mut rows = vec![
            keyed("quiet", 800, 200_000, "aaa"),
            keyed("busy", 100, 900_000, "zzz"),
            keyed("tie-old", 200, 500_000, "aaa"),
            keyed("tie-new", 300, 500_000, "zzz"),
            keyed("unknown", 250, 0, "mmm"),
        ];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["busy", "tie-new", "tie-old", "unknown", "quiet"],
            "recent work outranks a later creation time; equal starts fall through to creation \
             time descending; an unknown key sorts by creation rather than at the epoch"
        );

        let mut rows = vec![
            keyed("banana", 900, 900_000, "banana"),
            keyed("apple", 100, 100_000, "Apple"),
            keyed("same-old", 200, 900_000, "same"),
            keyed("same-new", 300, 100_000, "Same"),
            keyed("istanbul", 400, 400_000, "İstanbul"),
        ];
        sort_rows(&mut rows, store::ListSort::Title);
        assert_eq!(
            ids(&rows),
            ["apple", "banana", "istanbul", "same-new", "same-old"],
            "the title order is case-insensitive (Apple precedes banana, İ folds), and titles \
             that differ only by case tie and break by creation time"
        );
    }

    /// Numbered checkouts should stay in sequence past nine. Padding must
    /// leave later differences, including another number, free to decide.
    /// Give the later titles newer timestamps so a premature tie fails too.
    #[farhelm_testtrace::test]
    fn title_order_compares_ascii_digit_runs_by_value() {
        let cases: &[&[&str]] = &[
            &[
                "repo-1", "repo-2", "repo-3", "repo-4", "repo-5", "repo-6", "repo-7", "repo-8",
                "repo-9", "repo-10", "repo-11", "repo-12", "repo1",
            ],
            &["repo-02-a", "repo-2-b"],
            &["repo-2-a", "repo-02-b"],
            &["É0-2", "é000-10"],
            // Fullwidth digits still sort by code point.
            &["repo-１０", "repo-２"],
            &[
                "repo-9999999999999999999999999999999999999999",
                "repo-10000000000000000000000000000000000000000",
                "repo-10000000000000000000000000000000000000001",
            ],
        ];
        for &expected in cases {
            let mut rows: Vec<_> = expected
                .iter()
                .enumerate()
                .rev()
                .map(|(i, title)| row(title, i as i64, 1))
                .collect();
            sort_rows(&mut rows, store::ListSort::Title);
            assert_eq!(ids(&rows), expected);
        }
    }

    /// Neither spelling gets priority when only leading zeros differ.
    /// Both must reach the same creation tail, down to the host when two
    /// hosts list the same session id at the same time.
    #[farhelm_testtrace::test]
    fn title_order_breaks_numeric_ties_by_creation_then_id_then_host() {
        for (a, b) in [("repo-02", "repo-2"), ("repo-2", "repo-02")] {
            let mut rows = [
                row("0", 1, 1),
                row("b", 2, 1),
                row("a", 2, 2),
                row("a", 2, 1),
            ];
            for (row, title) in rows.iter_mut().zip([a, b, a, b]) {
                row.info.title = title.to_owned();
            }
            sort_rows(&mut rows, store::ListSort::Title);
            assert_eq!(
                rows.each_ref()
                    .map(|r| (r.info.id.as_str(), r.host, r.info.created_at)),
                [("a", 1, 2), ("a", 2, 2), ("b", 1, 2), ("0", 1, 1)]
            );
        }
    }

    /// The held key and the inactive group are independent parts of the
    /// order. A connected wait breaks through both, while a stale wait or
    /// running row uses both the old key and the inactive group.
    #[farhelm_testtrace::test]
    fn mute_order_is_held_except_while_connected_and_waiting() {
        let mut muted = row("muted", 100, 1);
        muted.info.status = SessionStatus::Running;
        muted.info.last_work_started_at = 700_000;
        muted.activity_order_hold = Some(200_000);
        let mut idle = row("idle", 400, 1);
        idle.info.status = SessionStatus::Idle;
        let mut running = row("running", 600, 1);
        running.info.status = SessionStatus::Running;

        let order = |mut rows: [SessionRow; 3]| {
            sort_rows(&mut rows, store::ListSort::Activity);
            rows.map(|row| row.info.id)
        };
        assert_eq!(
            order([muted.clone(), idle.clone(), running.clone()]),
            ["running", "idle", "muted"]
        );
        muted.info.status = SessionStatus::Waiting;
        assert_eq!(
            order([muted.clone(), idle.clone(), running.clone()]),
            ["muted", "running", "idle"]
        );
        muted.stale = true;
        assert_eq!(order([muted, idle, running]), ["running", "idle", "muted"]);
    }

    /// A session whose agent said it is blocked needs the user exactly as a detected question does, so it must rise
    /// into the active group and break through a mute's order hold the same way, and only while its host is
    /// connected. Specified: an Idle row that is muted and blocked sorts above a Running row on its live key; the same
    /// row unblocked sorts below an Idle row with a newer key, on its held key; blocked but stale, it sorts with the
    /// inactive rows on its held key; and a blocked row that has ended is not active.
    #[farhelm_testtrace::test]
    fn a_blocked_row_sorts_as_waiting_and_breaks_through_a_mute() {
        let mut blocked = row("blocked", 100, 1);
        blocked.info.status = SessionStatus::Idle;
        blocked.info.last_work_started_at = 700_000;
        blocked.activity_order_hold = Some(200_000);
        blocked.blocked = true;
        let mut idle = row("idle", 400, 1);
        idle.info.status = SessionStatus::Idle;
        idle.info.last_work_started_at = 300_000;
        let mut running = row("running", 600, 1);
        running.info.status = SessionStatus::Running;
        running.info.last_work_started_at = 500_000;

        let order = |rows: [&SessionRow; 3]| {
            let mut rows = rows.map(SessionRow::clone);
            sort_rows(&mut rows, store::ListSort::Activity);
            rows.map(|row| row.info.id)
        };
        assert_eq!(
            order([&idle, &running, &blocked]),
            ["blocked", "running", "idle"],
            "blocked joins the active group on its live key, ahead of the older running burst"
        );
        let mut unblocked = blocked.clone();
        unblocked.blocked = false;
        assert_eq!(
            order([&idle, &running, &unblocked]),
            ["running", "idle", "blocked"],
            "without the mark the mute's held key and group apply again"
        );
        let mut stale = blocked.clone();
        stale.stale = true;
        assert_eq!(
            order([&idle, &running, &stale]),
            ["running", "idle", "blocked"],
            "a blocked report from an unreachable host is last-known, not a live request"
        );
        let mut ended = blocked;
        ended.info.status = SessionStatus::Exited { exit_code: Some(0) };
        assert!(
            !is_active(&ended),
            "an ended session asks nothing, blocked or not"
        );
    }

    /// The activity order moves for two reasons only: a later burst key, or a
    /// crossing between the active and inactive groups. Ordinary output
    /// advances age without moving anything; completion and restart move a
    /// row by changing its group while leaving its key alone.
    ///
    /// Every step below sets the status it means rather than inheriting the
    /// fixture's: the grouping predicate reads status and staleness, so a
    /// test that left those implicit would pin nothing about it.
    #[farhelm_testtrace::test]
    fn activity_order_moves_for_a_new_burst_or_a_group_change_only() {
        let mut a = row("a", 100, 1);
        a.info.status = SessionStatus::Running;
        a.info.last_work_started_at = 3_000;
        a.info.last_activity_at = 30;
        let mut b = row("b", 200, 1);
        b.info.status = SessionStatus::Running;
        b.info.last_work_started_at = 2_000;
        b.info.last_activity_at = 20;

        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(ids(&rows), ["a", "b"], "A's later burst begins above B");

        // Continued output inside A's burst: age advances, status and key do
        // not, and the order stands.
        a.info.last_activity_at = 9_999;
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["a", "b"],
            "more output inside a burst leaves the established order stable"
        );

        // Completion demotes WITHOUT advancing the key: A still holds the
        // newer burst, but an ended row is not active.
        a.info.status = SessionStatus::Exited { exit_code: Some(0) };
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["b", "a"],
            "completing drops A below a still-running B despite A's newer key"
        );
        assert_eq!(
            a.info.last_work_started_at, 3_000,
            "the demotion changed position, not the key"
        );

        // B completing too puts both rows in the inactive group, where the
        // keys decide again — the earlier order restored, with no new
        // observation behind it.
        b.info.status = SessionStatus::Exited { exit_code: Some(0) };
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["a", "b"],
            "with both rows inactive, the newer key is back on top"
        );

        // A fresh Running report promotes A onto that same unchanged key: a
        // restart restores first-group membership without allocating a burst.
        a.info.status = SessionStatus::Running;
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["a", "b"],
            "returning to Running promotes on the preserved key"
        );

        // And a genuine later burst still promotes within the group.
        b.info.status = SessionStatus::Running;
        b.info.last_work_started_at = 4_000;
        let mut rows = vec![a, b];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["b", "a"],
            "B promotes when its later work actually begins"
        );
    }

    /// One row with every field the activity grouping and its within-group
    /// order read: explicit status, staleness, and host, since all three
    /// enter the comparison.
    fn grouped(
        id: &str,
        created_at: i64,
        work_start: i64,
        status: SessionStatus,
        stale: bool,
        host: HostId,
    ) -> SessionRow {
        let mut row = row(id, created_at, host);
        row.info.last_work_started_at = work_start;
        row.info.status = status;
        row.stale = stale;
        row
    }

    /// The activity order is active-first: a connected Running or Waiting
    /// row sorts above every other row no matter what the keys say.
    ///
    /// The fixture inverts the keys deliberately — the first group's rows
    /// carry the OLDEST keys and the second group's the NEWEST — so an
    /// implementation that compared keys before groups would come out
    /// backwards. The Idle row also carries brand-new output age and no seen
    /// stamp (an unread row by the client's rule) to pin that output recency
    /// neither promotes nor matters to the comparator at all.
    #[farhelm_testtrace::test]
    fn activity_sorts_connected_running_and_waiting_first_regardless_of_key() {
        let mut unread_idle = grouped("idle", 500, 9_000_000, SessionStatus::Idle, false, 1);
        unread_idle.info.last_activity_at = 99_999_999;
        unread_idle.seen_activity_at = None;
        let mut rows = vec![
            unread_idle,
            grouped("unknown", 400, 8_000_000, SessionStatus::Unknown, false, 1),
            grouped(
                "exited",
                300,
                7_000_000,
                SessionStatus::Exited { exit_code: Some(0) },
                false,
                1,
            ),
            grouped(
                "error",
                250,
                6_000_000,
                SessionStatus::Error {
                    detail: "exec failed".to_string(),
                    failed_run: None,
                    agent_ended: false,
                },
                false,
                1,
            ),
            grouped(
                "interrupted",
                200,
                5_000_000,
                SessionStatus::Interrupted,
                false,
                1,
            ),
            grouped(
                "stale-running",
                150,
                4_000_000,
                SessionStatus::Running,
                true,
                1,
            ),
            grouped(
                "stale-waiting",
                120,
                3_000_000,
                SessionStatus::Waiting,
                true,
                1,
            ),
            grouped("running", 100, 2_000_000, SessionStatus::Running, false, 1),
            grouped("waiting", 90, 1_000_000, SessionStatus::Waiting, false, 1),
        ];
        // The exited row's stop annotation must not change its group either:
        // ended is ended, however it got there.
        rows[2].info.annotation = Some("stopped by user".to_string());
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            [
                "running",
                "waiting",
                "idle",
                "unknown",
                "exited",
                "error",
                "interrupted",
                "stale-running",
                "stale-waiting",
            ],
            "the two connected live rows lead on their older keys, in key order; every other \
             row follows in ITS key order, including unread, unknown, every ended state, and \
             stale live reports"
        );
    }

    /// Inside each activity group the old order survives whole: work-start
    /// descending, creation descending, session id ascending, host id
    /// ascending — with the legacy zero key falling back to creation time.
    ///
    /// Both groups carry the same tie chain so a within-group regression
    /// cannot hide in one of them: a legacy row, a shared-key pair split by
    /// creation, an id split, and a cross-host id collision split by host.
    /// The input is deliberately scrambled across groups and tie orders —
    /// an already-sorted input would pass under a stable sort even with the
    /// creation tail missing, proving nothing about it.
    #[farhelm_testtrace::test]
    fn activity_keeps_the_work_start_order_and_tiebreaks_inside_each_group() {
        let mut rows = vec![
            grouped("g2-legacy", 50, 0, SessionStatus::Idle, false, 1),
            grouped("g1-mid", 100, 500_000, SessionStatus::Running, false, 2),
            grouped("g2-mid", 100, 500_000, SessionStatus::Running, true, 2),
            grouped("g1-aaa", 100, 500_000, SessionStatus::Waiting, false, 1),
            grouped("g2-new", 300, 500_000, SessionStatus::Idle, false, 1),
            grouped("g1-legacy", 900, 0, SessionStatus::Running, false, 1),
            grouped("g2-aaa", 100, 500_000, SessionStatus::Idle, false, 1),
            grouped("g1-mid", 100, 500_000, SessionStatus::Running, false, 1),
            grouped("g1-new", 300, 500_000, SessionStatus::Running, false, 1),
            grouped("g2-mid", 100, 500_000, SessionStatus::Idle, false, 1),
        ];
        sort_rows(&mut rows, store::ListSort::Activity);
        let keyed: Vec<(&str, HostId)> = rows
            .iter()
            .map(|row| (row.info.id.as_str(), row.host))
            .collect();
        assert_eq!(
            keyed,
            [
                ("g1-legacy", 1),
                ("g1-new", 1),
                ("g1-aaa", 1),
                ("g1-mid", 1),
                ("g1-mid", 2),
                ("g2-new", 1),
                ("g2-aaa", 1),
                ("g2-mid", 1),
                ("g2-mid", 2),
                ("g2-legacy", 1),
            ],
            "a zero key sorts by creation time inside its group (first in group one, last in \
             group two); equal keys fall through to creation, then id, then host in BOTH groups \
             — and the second group's stale Running row ties with its Idle twin on the tail \
             rather than joining the first group"
        );
    }

    /// A status or connectivity change moves a row between the activity
    /// groups with its key untouched. Grouping reads the row's current
    /// report, not a timestamp — so a stale flip and an idle flip both
    /// demote, Waiting promotes like Running, and idling the other row
    /// restores key order without any new observation.
    #[farhelm_testtrace::test]
    fn status_and_staleness_flips_move_rows_between_groups_with_unchanged_keys() {
        let mut a = grouped("a", 100, 1_000, SessionStatus::Running, false, 1);
        let mut b = grouped("b", 200, 2_000, SessionStatus::Idle, false, 1);

        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["a", "b"],
            "the active row leads on its older key"
        );

        a.stale = true;
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["b", "a"],
            "a stale Running report is not proof of present work"
        );

        a.stale = false;
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["a", "b"],
            "reconnection restores membership on the same key"
        );

        a.info.status = SessionStatus::Idle;
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["b", "a"],
            "idling demotes; within the shared group the newer key leads"
        );

        a.info.status = SessionStatus::Waiting;
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["a", "b"],
            "Waiting needs attention, so it sorts with Running"
        );

        b.info.status = SessionStatus::Running;
        let mut rows = vec![a.clone(), b.clone()];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["b", "a"],
            "with both rows active, the newer key leads again"
        );

        b.info.status = SessionStatus::Idle;
        let mut rows = vec![a, b];
        sort_rows(&mut rows, store::ListSort::Activity);
        assert_eq!(
            ids(&rows),
            ["a", "b"],
            "idling B leaves A active and ahead — the position follows the groups, never the keys alone"
        );
        for row in &rows {
            assert!(
                row.info.last_work_started_at == 1_000 || row.info.last_work_started_at == 2_000,
                "no step above may have touched a key: {}",
                row.info.id
            );
        }
    }

    /// Creation and title orders never consult status or staleness: the
    /// grouping predicate belongs to the activity order alone.
    #[farhelm_testtrace::test]
    fn creation_and_title_ignore_status_and_staleness() {
        let mut rows = vec![
            grouped(
                "old-running",
                100,
                9_000_000,
                SessionStatus::Running,
                false,
                1,
            ),
            grouped("mid-idle", 200, 1_000, SessionStatus::Idle, false, 1),
            grouped(
                "new-stale-exited",
                300,
                5_000_000,
                SessionStatus::Exited { exit_code: None },
                true,
                2,
            ),
        ];
        rows[0].info.title = "zzz".to_string();
        rows[1].info.title = "mmm".to_string();
        rows[2].info.title = "aaa".to_string();

        let mut created = rows.clone();
        sort_rows(&mut created, store::ListSort::Created);
        assert_eq!(
            ids(&created),
            ["new-stale-exited", "mid-idle", "old-running"],
            "creation order follows creation time across statuses, staleness, and hosts"
        );

        let mut titled = rows.clone();
        sort_rows(&mut titled, store::ListSort::Title);
        assert_eq!(
            ids(&titled),
            ["new-stale-exited", "mid-idle", "old-running"],
            "title order follows titles across statuses, staleness, and keys"
        );
    }

    /// `total` is the view and `matching` is the filter, and the array
    /// holds exactly the matches. Pinned on the pure core because this is
    /// the arithmetic the UI's "N matching of M sessions" banner prints,
    /// and the one place a count could disagree with the rows beside it.
    #[farhelm_testtrace::test]
    fn counts_describe_the_view_and_the_filter_from_one_array() {
        let mut keep = row("keep", 300, 1);
        keep.info.title = "keep me".to_string();
        let mut drop = row("drop", 200, 1);
        drop.info.title = "other".to_string();
        let view = vec![keep, drop];

        let unfiltered = assemble(
            view.clone(),
            &store::SessionFilter::default(),
            store::ListSort::Created,
            false,
        );
        assert_eq!(unfiltered.total, 2);
        assert_eq!(
            unfiltered.matching, None,
            "an unfiltered listing makes no matching claim"
        );
        assert_eq!(ids(&unfiltered.sessions), ["keep", "drop"]);
        assert!(!unfiltered.truncated);

        let filtered = assemble(
            view,
            &store::SessionFilter::default().title("KEEP"),
            store::ListSort::Created,
            false,
        );
        assert_eq!(
            filtered.total, 2,
            "the denominator does not move with the filter"
        );
        assert_eq!(filtered.matching, Some(1));
        assert_eq!(ids(&filtered.sessions), ["keep"]);
    }

    /// The merged view hands each row's blocked mark to the filter, or the Waiting filter would miss the sessions
    /// whose agents said they are blocked while still listing them under Running. Specified: of a blocked Running row
    /// and an unblocked Running row, `?status=waiting` returns only the blocked one and `?status=running` only the
    /// other, against an unchanged total.
    #[farhelm_testtrace::test]
    fn the_status_filter_sees_each_rows_blocked_mark() {
        let mut blocked = row("blocked", 200, 1);
        blocked.blocked = true;
        let view = vec![blocked, row("running", 100, 1)];
        for (word, expected) in [("waiting", "blocked"), ("running", "running")] {
            let body = assemble(
                view.clone(),
                &store::SessionFilter::default().status(word),
                store::ListSort::Created,
                false,
            );
            assert_eq!(ids(&body.sessions), [expected], "{word}");
            assert_eq!((body.matching, body.total), (Some(1), 2), "{word}");
        }
    }

    /// The default view is unfiltered and therefore makes no matching claim.
    #[farhelm_testtrace::test]
    fn the_default_view_reports_only_the_total_count() {
        let body = assemble(
            vec![row("a", 1, 1)],
            &store::SessionFilter::default(),
            store::ListSort::Created,
            false,
        );
        assert_eq!(body.matching, None);
    }

    /// The cap cuts a SORTED, FILTERED array and says so; a host's own cap
    /// flag carries through; landing exactly on the cap is not a cut.
    /// These are the whole of what the cut-list notice (R-39S32) means, so
    /// each half is pinned: the filter applies before the
    /// cap (or `matching` would describe rows the client cannot see), the
    /// cut keeps what sorts FIRST in the requested order, and the flag is
    /// never raised over a list the client did read to the end.
    #[farhelm_testtrace::test]
    fn the_cap_cuts_the_sorted_filtered_array_and_flags_it() {
        let view: Vec<SessionRow> = (0..=LIST_SESSIONS_CAP)
            .map(|i| row(&format!("s{i:04}"), i as i64, 1))
            .collect();
        let body = assemble(
            view.clone(),
            &store::SessionFilter::default(),
            store::ListSort::Created,
            false,
        );
        assert!(body.truncated);
        assert_eq!(body.sessions.len(), LIST_SESSIONS_CAP);
        assert_eq!(body.total, LIST_SESSIONS_CAP as u64 + 1);
        assert_eq!(
            body.sessions.first().map(|row| row.info.created_at),
            Some(LIST_SESSIONS_CAP as i64),
            "the newest row is kept under the creation order"
        );
        assert!(
            body.sessions.iter().all(|row| row.info.created_at > 0),
            "the oldest row is the one cut"
        );

        let filtered = assemble(
            view.clone(),
            &store::SessionFilter::default().title("s000"),
            store::ListSort::Created,
            false,
        );
        assert!(
            !filtered.truncated,
            "the filter applies before the cap: ten matches do not hit it"
        );
        assert_eq!(filtered.matching, Some(10));
        assert_eq!(filtered.sessions.len(), 10);

        let at_cap = assemble(
            view.into_iter().skip(1).collect(),
            &store::SessionFilter::default(),
            store::ListSort::Created,
            false,
        );
        assert!(!at_cap.truncated, "landing exactly on the cap is not a cut");
        assert_eq!(at_cap.sessions.len(), LIST_SESSIONS_CAP);

        let host_capped = assemble(
            vec![row("a", 1, 1)],
            &store::SessionFilter::default(),
            store::ListSort::Created,
            true,
        );
        assert!(
            host_capped.truncated,
            "a host whose own reply hit the wire's cap makes the merged list incomplete"
        );
    }

    /// The cap cuts MEMBERSHIP in the requested order, not in creation
    /// order: under `title` and `activity` the row that survives is the one
    /// those orders put first, however old its creation time.
    ///
    /// The fixture makes every wrong rule visible: the survivor is the
    /// OLDEST-created row in the view, so an implementation that first kept
    /// the newest-created cap's worth and only then re-sorted the survivors
    /// would drop it and pass every creation-order test. Under `activity`
    /// the survivor wins on its group alone — it is the one active row, with
    /// the oldest key in the view — so grouping, not key order, decides
    /// which rows a capped reply reaches.
    #[farhelm_testtrace::test]
    fn the_cap_selects_membership_in_the_requested_order() {
        // `LIST_SESSIONS_CAP` filler rows created after the special row,
        // with titles that sort AFTER it — and, for the activity leg,
        // newer keys but inactive statuses, so only the grouping saves the
        // survivor.
        let mut view: Vec<SessionRow> = (0..LIST_SESSIONS_CAP)
            .map(|i| {
                let mut row = row(&format!("m{i:04}"), 1_000 + i as i64, 1);
                row.info.title = format!("mmm-{i:04}");
                row.info.last_work_started_at = 1_000_000 + i as i64;
                row.info.status = SessionStatus::Idle;
                row
            })
            .collect();
        let mut special = row("survivor", 1, 1);
        special.info.title = "aaa-first".to_string();
        special.info.status = SessionStatus::Running;
        special.info.last_work_started_at = 0;
        view.push(special);

        for sort in [store::ListSort::Title, store::ListSort::Activity] {
            let body = assemble(view.clone(), &store::SessionFilter::default(), sort, false);
            assert!(body.truncated);
            assert_eq!(body.sessions.len(), LIST_SESSIONS_CAP);
            assert_eq!(
                body.sessions.first().map(|row| row.info.id.as_str()),
                Some("survivor"),
                "{sort:?} must keep the row it sorts first, not the newest-created one"
            );
        }

        // And under `created` the same survivor is the row the cap cuts: it
        // is the oldest-created row in the view, and neither its title nor
        // its group counts there.
        let created = assemble(
            view,
            &store::SessionFilter::default(),
            store::ListSort::Created,
            false,
        );
        assert!(created.truncated);
        assert!(
            created.sessions.iter().all(|row| row.info.id != "survivor"),
            "creation order cuts the oldest row even when it is the active one"
        );
    }

    /// A change to an identity-less host's in-memory sessions, landing in a
    /// request's PAST, is counted by the very reply that returns those rows.
    ///
    /// Spec: a reply whose live rows changed before the request sampled
    /// anything reports a `matching` and a `total` that agree with the rows
    /// it carries.
    ///
    /// The shape this replaced cached a matching count keyed by the fleet
    /// revision, and the revision is bumped only after the new list is
    /// published (`manager`'s `HostActor::publish_refresh`), so a request
    /// could carry three rows beside "2 matching" with nothing able to
    /// detect it. The cache is gone; this test is what keeps a future one
    /// from coming back with the same hole, by staging the mutation through
    /// [`session_list_staged`]'s seam so the barrier stands over the code.
    #[farhelm_testtrace::test]
    async fn a_live_change_before_the_snapshot_is_counted_by_the_reply_that_returns_it() {
        use crate::rest_harness;

        let (builder, _cached) = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                // No identity: this host caches nothing, so its rows and its
                // share of the count come from the manager's memory.
                identity: None,
                sessions: vec![rest_harness::session("live-keep-1", 300)],
                ..rest_harness::HostScript::default()
            })
            .await
            .ssh(
                "user@cached",
                rest_harness::HostScript {
                    identity: Some("identity-cached".to_string()),
                    sessions: vec![rest_harness::session("cached-keep-1", 400)],
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        harness.await_refreshed(_cached).await;

        let filter = store::SessionFilter::default().title("keep");
        let first = session_list(
            &harness.manager,
            &harness.store,
            &filter,
            store::ListSort::Created,
        )
        .await
        .expect("the first list reads");
        assert_eq!(first.sessions.len(), 2);
        assert_eq!(first.matching, Some(2));

        let second = session_list_staged(
            &harness.manager,
            &harness.store,
            &filter,
            store::ListSort::Created,
            async {
                harness.fleet.edit(local, |script| {
                    script
                        .sessions
                        .push(rest_harness::session("live-keep-2", 200));
                });
                harness.manager.refresh_now(local);
                harness
                    .await_state(local, |state| {
                        matches!(
                            state,
                            crate::manager::HostState::Connected {
                                last_refresh: crate::manager::RefreshHealth::Ok { sessions: 2 },
                                ..
                            }
                        )
                    })
                    .await;
            },
            std::future::ready(()),
        )
        .await
        .expect("the second list reads");

        assert_eq!(
            second.sessions.len(),
            3,
            "the new in-memory session is in the list"
        );
        assert_eq!(
            second.matching,
            Some(second.sessions.len() as u64),
            "and the matching count describes the rows it is reported beside"
        );
        assert_eq!(
            second.total, 3,
            "the fleet total counts the same three sessions"
        );
    }

    /// A retarget landing between the registry-identity read and the fleet
    /// snapshot must skew toward MISMATCH, never toward a false match.
    ///
    /// Why this matters: the two reads cannot be atomic (helm.db vs the
    /// manager's memory), so the read ORDER is the entire correctness
    /// argument — identities first means a mid-request identity change
    /// labels rows with the OLD identity, which the create default treats
    /// as "fall back to the local row". Swapped reads would label the
    /// predecessor's sessions with the successor's identity: a false match
    /// that re-opens the wrong-machine create this field exists to close.
    ///
    /// What is tested: an identity-less host's registry row gains an
    /// identity inside the between-reads seam; the list built around that
    /// write must still carry the pre-write `host_identity` (null) on the
    /// host's rows. An implementation that samples identities after the
    /// seam returns the new identity instead and fails here.
    #[farhelm_testtrace::test]
    async fn a_retarget_between_the_identity_read_and_the_snapshot_fails_safe() {
        use crate::rest_harness;

        let builder = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                // Identity-less on purpose: its rows serve from memory and
                // its registry row is free to gain an identity mid-request.
                identity: None,
                sessions: vec![rest_harness::session("live-1", 300)],
                ..rest_harness::HostScript::default()
            })
            .await;
        let harness = builder.start().await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;

        let list = session_list_staged(
            &harness.manager,
            &harness.store,
            &store::SessionFilter::default(),
            store::ListSort::Created,
            std::future::ready(()),
            async {
                let rows = harness.store.list_hosts().await.expect("hosts list");
                let row = rows
                    .iter()
                    .find(|row| row.id == local)
                    .expect("the local row exists");
                let outcome = harness
                    .store
                    .record_first_contact(local, &store::DialedAs::of(row), "install-late")
                    .await
                    .expect("the identity write runs");
                assert!(
                    matches!(outcome, store::FirstContactOutcome::Recorded),
                    "the staged identity write must actually land for the \
                     race to be exercised"
                );
            },
        )
        .await
        .expect("the list reads");

        assert_eq!(list.sessions.len(), 1);
        assert_eq!(
            list.sessions[0].host_identity, None,
            "a mid-request identity write must not be attributed to rows \
             sampled beside it — stale identity mismatches safely, a fresh \
             one would falsely match"
        );
    }

    /// The row builder itself keeps only R-KPMHA's "10 newest notifications",
    /// one per sequence number and newest first (the order R-ACM8Z's list
    /// shows), because the list arrives from a supervisor as peer data; it
    /// also drops every entry at or below the cleared mark so a cleared bell
    /// stays cleared.
    #[test]
    fn notification_marks_drop_cleared_entries_and_cap_the_rest() {
        let mut info = crate::rest_harness::session("s", 1);
        // Out of order and over the cap, as a misbehaving supervisor might
        // send them.
        info.notifications = [3u64, 1, 14, 2, 9, 4, 13, 5, 12, 6, 11, 7, 10, 8]
            .into_iter()
            .map(|seq| farhelm_proto::SessionNotification {
                seq,
                at: 0,
                text: format!("n{seq}"),
                dropped_conversation_id: None,
                podman_container_ids: vec![],
                resolved: false,
            })
            .collect();

        let read_through = apply_notification_marks(&mut info, (9, 3));

        assert_eq!(read_through, 9);
        let seqs: Vec<u64> = info.notifications.iter().map(|n| n.seq).collect();
        assert_eq!(seqs, vec![14, 13, 12, 11, 10, 9, 8, 7, 6, 5]);

        // Duplicates and numbers SQLite cannot hold (which could never be
        // marked) are dropped too.
        let mut odd = crate::rest_harness::session("t", 1);
        odd.notifications = [2u64, u64::MAX, 2, 1]
            .into_iter()
            .map(|seq| farhelm_proto::SessionNotification {
                seq,
                at: 0,
                text: String::new(),
                dropped_conversation_id: None,
                podman_container_ids: vec![],
                resolved: false,
            })
            .collect();
        apply_notification_marks(&mut odd, (0, 0));
        let seqs: Vec<u64> = odd.notifications.iter().map(|n| n.seq).collect();
        assert_eq!(seqs, vec![2, 1]);

        apply_notification_marks(&mut info, (14, 14));
        assert!(
            info.notifications.is_empty(),
            "clearing through the newest leaves nothing, so the row shows no bell"
        );
    }

    /// Pin membership must join both listing sources without changing the
    /// served sort: otherwise one class of host loses pins, or quick-switcher
    /// order silently follows a sidebar-only preference. Viewer metadata for
    /// another entry with the same bare ID must not decorate either source.
    #[farhelm_testtrace::test]
    async fn pins_join_cached_and_identityless_rows_without_changing_sort() {
        use crate::rest_harness;
        let builder = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                identity: None,
                sessions: vec![rest_harness::session("live-pin", 100)],
                ..rest_harness::HostScript::default()
            })
            .await;
        let (builder, cached) = builder
            .ssh(
                "user@pin-cache",
                rest_harness::HostScript {
                    identity: Some("pin-cache".into()),
                    sessions: vec![rest_harness::session("cached-pin", 200)],
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        let live = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(live).await;
        harness.await_refreshed(cached).await;
        for key in [
            store::SessionKey::new(cached, "live-pin"),
            store::SessionKey::new(live, "cached-pin"),
        ] {
            harness.store.set_pinned(&key, true).await.unwrap();
            harness.store.mark_seen(&key, 42).await.unwrap();
            harness
                .store
                .raise_notification_marks(&key, 9, store::NotificationMark::Read)
                .await
                .unwrap();
        }
        let untouched = session_list(
            &harness.manager,
            &harness.store,
            &store::SessionFilter::default(),
            store::ListSort::Created,
        )
        .await
        .unwrap();
        assert_eq!(ids(&untouched.sessions), ["cached-pin", "live-pin"]);
        assert!(
            untouched.sessions.iter().all(|row| !row.pinned
                && row.pin_position.is_none()
                && row.seen_activity_at.is_none()
                && row.notifications_read_through == 0),
            "viewer facts on the other entry must not join by bare ID"
        );
        harness
            .store
            .set_pinned(&store::SessionKey::new(live, "live-pin"), true)
            .await
            .unwrap();
        let list = session_list(
            &harness.manager,
            &harness.store,
            &store::SessionFilter::default(),
            store::ListSort::Created,
        )
        .await
        .unwrap();
        assert_eq!(ids(&list.sessions), ["cached-pin", "live-pin"]);
        assert!(!list.sessions[0].pinned);
        assert_eq!(list.sessions[0].pin_position, None);
        assert!(list.sessions[1].pinned);
        assert_eq!(list.sessions[1].pin_position, Some(2));
        harness
            .store
            .set_pinned(&store::SessionKey::new(cached, "cached-pin"), true)
            .await
            .unwrap();
        let filtered = session_list(
            &harness.manager,
            &harness.store,
            &store::SessionFilter::default().host(cached),
            store::ListSort::Created,
        )
        .await
        .unwrap();
        assert_eq!(ids(&filtered.sessions), ["cached-pin"]);
        assert!(filtered.sessions[0].pinned);
        assert_eq!(filtered.sessions[0].pin_position, Some(3));
    }

    /// `SessionRow::seen_activity_at`'s listing join (R-S6QD9): a
    /// marked session's row carries exactly the stamp `HelmStore::mark_seen`
    /// recorded, an unmarked (or manually marked-unread) one carries `None`,
    /// and both are true JSON `null`/value pairs at the wire — not merely
    /// equal `Option`s in Rust — because the field's whole contract is that
    /// a client can tell "never seen" from "this helm predates the field"
    /// by whether the KEY is present at all.
    #[farhelm_testtrace::test]
    async fn the_listing_carries_each_sessions_seen_stamp() {
        use crate::rest_harness;

        let harness = rest_harness::helm_listing(vec![
            rest_harness::session("seen-1", 1_700_000_000),
            rest_harness::session("unseen-1", 1_700_000_100),
        ])
        .await;
        let viewer_host = rest_harness::local_id(&harness.store).await;
        harness
            .store
            .mark_seen(
                &store::SessionKey::new(viewer_host, "seen-1"),
                1_700_000_000,
            )
            .await
            .expect("mark seen-1 seen");

        let list = session_list(
            &harness.manager,
            &harness.store,
            &store::SessionFilter::default(),
            store::ListSort::Created,
        )
        .await
        .expect("the list reads");

        let seen = list
            .sessions
            .iter()
            .find(|row| row.info.id == "seen-1")
            .expect("the marked session is in the reply");
        assert_eq!(seen.seen_activity_at, Some(1_700_000_000));
        let unseen = list
            .sessions
            .iter()
            .find(|row| row.info.id == "unseen-1")
            .expect("the unmarked session is in the reply");
        assert_eq!(unseen.seen_activity_at, None);

        // The wire-shape half of the contract: a never-seen row's key must
        // be PRESENT and `null`, not simply absent the way an ordinary
        // `Option` field would serialize by default with `skip_serializing_if`
        // — `SessionRow` carries none for this field, which is what this
        // pins.
        let json = serde_json::to_value(unseen).expect("serialize the row");
        assert_eq!(
            json.get("seen_activity_at"),
            Some(&serde_json::Value::Null),
            "an unseen row's key must be present and null, never absent — a \
             client tells \"never seen\" from \"this helm predates the \
             field\" by exactly that distinction"
        );
    }
}
