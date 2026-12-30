//! The rules the helm's two session caches share.
//!
//! The helm remembers each host's sessions in one of two places: durably in
//! the store's `session_cache` table for a host with an identity, and in the
//! host actor's published status for one without. Both answer the same
//! questions: how a mutation's reply combines with what was already known,
//! what order a host's sessions come in, which row makes room when a seed
//! would push a host past the listing cap, and which session ids may enter at
//! all. Those answers live here, as plain functions over plain values, so
//! the SQL backend (`store.rs`) and the in-memory one (`manager.rs`) call the
//! same code instead of each carrying a copy that can drift.
//!
//! This module depends on neither backend. The store used to reach into the
//! manager for the merge rule and the id bound, which tied the storage layer
//! to the connection layer above it.

use farhelm_proto::{SessionInfo, SessionStatus};
use std::cmp::Reverse;

/// A list, rename or restart can overtake the supervisor's answer.
/// Merge only warnings under the connection's cache lock. Never replace
/// unrelated fields or restore a positive reading from an older reply.
/// A later authoritative listing can clear a pending warning.
pub(crate) fn record_permission_warning(cached: &mut SessionInfo, reply: &SessionInfo) {
    if cached.creation_seq != reply.creation_seq || cached.created_at != reply.created_at {
        return;
    }
    let receipt = reply.permission_summary.and_then(|s| s.listed_generation);
    let recorded = cached.permission_summary.and_then(|s| s.listed_generation);
    // A permission answer can arrive after Restart. It proves nothing
    // about that new run. A fresh list is already requested by the caller.
    if receipt.is_some() && receipt < recorded {
        return;
    }
    if receipt > recorded {
        // A command for a new launch can beat the Restart reply to
        // the cache. Keep its warnings without claiming current checks
        // or carrying observations forward from the earlier launch.
        cached.screen_yolo = reply.screen_yolo;
        cached.permission_summary = reply.permission_summary;
    }
    if receipt != recorded {
        if let Some(summary) = &mut cached.permission_summary {
            summary.source = Default::default();
            summary.risk = Default::default();
        }
        return;
    }
    cached.screen_yolo |= reply.screen_yolo;
    let current = cached.permission_summary.get_or_insert_default();
    let incoming = reply.permission_summary.unwrap_or_default();
    current.observed_unrestricted |= incoming.observed_unrestricted;
    current.accepted_unrestricted |= incoming.accepted_unrestricted;
    current.possible_bypass |= incoming.possible_bypass;
    current.launch_bypass |= incoming.launch_bypass;
    current.pending_elevation |= incoming.pending_elevation;
    if current.risk != incoming.risk || current.source != incoming.source {
        current.risk = Default::default();
        current.source = Default::default();
    }
}

/// A concurrent list or mutation may have observed more than this
/// reply. Neither sample establishes a safer mode. Keep their warnings
/// until a fresh listing settles the disagreement.
///
/// Keep the wire screen flag verbatim on an accepted sample. A flag on
/// its own suggests possible bypass, never an observed direct report.
/// Return whether the manager should request that fresh listing now.
pub(crate) fn unordered_permissions(
    previous: &SessionInfo,
    reply: &mut SessionInfo,
    rename: bool,
) -> bool {
    if previous.creation_seq != reply.creation_seq
        || previous.created_at != reply.created_at
        || (previous.permission_summary == reply.permission_summary
            && previous.screen_yolo == reply.screen_yolo)
    {
        return false;
    }
    let prior_run = previous
        .permission_summary
        .and_then(|s| s.listed_generation);
    let new_run = reply.permission_summary.and_then(|s| s.listed_generation);
    if let (Some(old), Some(new)) = (prior_run, new_run) {
        if old > new {
            // The whole sample predates the current launch, including
            // its raw screen flag. Only a Rename still proves a title.
            let title = std::mem::take(&mut reply.title);
            reply.clone_from(previous);
            if rename {
                reply.title = title;
            }
            return true;
        }
        if old < new {
            // An unrelated cache change could have advanced the host
            // epoch. It cannot make an older launch evidence for this one.
            return false;
        }
    } else {
        // Old persisted rows have no generation. Don't promote them
        // to evidence of an observation on an identified launch.
        if prior_run.is_some() {
            reply.permission_summary = previous.permission_summary;
            reply.screen_yolo = previous.screen_yolo;
        }
        let evidence = reply.permission_summary.get_or_insert_default();
        evidence.source = Default::default();
        evidence.risk = Default::default();
        return true;
    }
    let screen = reply.screen_yolo;
    record_permission_warning(reply, previous);
    reply.screen_yolo = screen;
    if previous.screen_yolo
        && !screen
        && !previous
            .permission_summary
            .is_some_and(|p| p.observed_unrestricted || p.possible_bypass)
    {
        reply
            .permission_summary
            .get_or_insert_default()
            .possible_bypass = true;
    }
    true
}

/// Longest bare ID the helm accepts, leaving room for its entry prefix.
/// The supervisor wire keeps its older, larger allowance; public references
/// use the shared UUID-sized bound instead.
pub const MAX_SESSION_ID_BYTES: usize = farhelm_proto::MAX_BARE_SESSION_ID_BYTES;

/// What is wrong with a session id a peer sent, or `None` for one this helm
/// can record and address.
///
/// The one rule every peer ingress applies: a listing
/// (`manager::drain_sessions`), a create's reply
/// (`client::created_session_from`), and a mutation reply before either
/// cache records it ([`crate::store::CachedRow::new`]). A supervisor mints UUIDs,
/// so anything this refuses comes from a broken or hostile peer, and each
/// clause is about what the id goes on to do on this side:
///
/// - empty: no REST path can name it;
/// - past [`MAX_SESSION_ID_BYTES`]: outside the helm's UUID-sized ID contract;
/// - a control character: the agent relay prints ids on a CLI's stdout,
///   where a newline forges a second line and an ESC reaches a terminal;
/// - `.` or `..`: no client can address such a session. The old browser
///   client percent-encoded an id into a path segment, but under the WHATWG
///   URL Standard `%2E` still counts as a dot, so a request about such a
///   session would have resolved to a different helm route; the desktop
///   app's `ApiPath` refuses `.` and `..` segments outright.
///
/// Only those. A UUID-only character set was considered and not adopted:
/// nothing on this side needs it, and it would refuse ids from any
/// supervisor that ever minted something else.
pub fn session_id_problem(id: &str) -> Option<&'static str> {
    farhelm_proto::bare_session_id_problem(id)
}

/// Why a row's references cannot all be qualified at the helm boundary.
/// The working-copy origin is bare supervisor metadata, even when its
/// spelling resembles a full reference. It follows the same admission rule as
/// the row ID so every accepted row can be projected without inventing an encoding.
/// Static reasons let wire callers retain their typed invalid-reply error without
/// echoing any peer-supplied ID into a client error.
pub fn session_reference_problem(info: &SessionInfo) -> Option<&'static str> {
    if let Some(problem) = session_id_problem(&info.id) {
        return Some(problem);
    }
    if let Some(copy) = &info.working_copy
        && session_id_problem(&copy.origin_session_id).is_some()
    {
        return Some("the working-copy origin is not an admissible bare session id");
    }
    None
}

/// Reject old cached rows whose references cannot cross the public boundary.
/// New writes require [`crate::store::CachedRow`] instead, so malformed legacy
/// state keeps its existing skip-and-log read policy without a write bypass.
pub fn ensure_recordable_session(info: &SessionInfo) -> anyhow::Result<()> {
    if let Some(problem) = session_reference_problem(info) {
        anyhow::bail!("{problem}; this helm cannot record or address its session references");
    }
    Ok(())
}

/// The sort key for a host's sessions: newest first by creation time, ties
/// broken by id ascending so the order is total and repeatable.
///
/// The same key decides eviction ([`eviction_victim`] takes the LARGEST key,
/// the oldest row) and the order a cached slice is served in.
pub fn creation_order(created_at: i64, id: &str) -> (Reverse<i64>, &str) {
    (Reverse(created_at), id)
}

/// The row to evict when recording one more session would leave a host
/// with more than `farhelm_proto::LIST_SESSIONS_CAP` cached rows: the oldest
/// row other than `keep`, the one just recorded.
///
/// Both caches hold the cap by eviction rather than by refusing the new
/// row: the create already succeeded on the supervisor, and a cache without
/// its row would leave a session the caller was just told exists
/// unroutable until the next refresh. The victim is chosen by
/// [`creation_order`] rather than by position, because the in-memory list
/// keeps the peer's own order and the table has none. `None` only when
/// `keep` is the sole candidate.
pub fn eviction_victim<'a>(
    rows: impl IntoIterator<Item = (i64, &'a str)>,
    keep: &str,
) -> Option<&'a str> {
    rows.into_iter()
        .filter(|(_, id)| *id != keep)
        .max_by(|a, b| creation_order(a.0, a.1).cmp(&creation_order(b.0, b.1)))
        .map(|(_, id)| id)
}

/// Keep the cached status and its restart flag together when a listing or
/// mutation reply carries a provisional `Unknown` (R-PR742). Keeping just
/// `Running` would turn startup back into work for the sound rules (R-36NEP).
///
/// The asymmetry is the protocol's, not this helm's invention.
/// `SessionStatus::Unknown`'s own contract is explicit that the value means
/// "not yet known" rather than "known not to be running". A create's reply,
/// or a terminal agent's restart reply, carries it deliberately, because at
/// the instant it is built the terminal exists but the agent's own `exec`
/// inside it has not been observed. Claiming liveness there would be a
/// fabrication; the supervisor is right to refuse it.
///
/// What follows for THIS side is that such a reply is not evidence about
/// liveness at all, and must not be recorded as if it were. Letting it
/// through cost a real, user-visible regression: a restart of a live
/// session replaced a cached `alive` with `unknown`, so the list answered a
/// successful restart with a badge that says the helm has no idea — for a
/// session it had definite knowledge about a moment earlier.
///
/// Keeping the previous value can leave it briefly STALE — a restart of an
/// `exited` session goes on reading `exited` until the owning host's next
/// refresh computes the truth. That is the same one-interval lag the list
/// had before mutations were recorded at all, and it is strictly better
/// than the alternative: stale-but-definite is a claim the helm can defend,
/// and `unknown` is the absence of one.
///
/// The exception is an `Unknown` the supervisor marks authoritative
/// (`SessionInfo::unknown_authoritative`; see R-PR742 for its causes). Some last as
/// long as the supervisor runs, so "briefly stale" could too. There the `Unknown`
/// is the truth, and the cached status is what must go: a kept `exited` offers a
/// Delete that promises nothing is running, which the supervisor keeps refusing.
pub fn retain_provisional_status(previous: &SessionInfo, incoming: &mut SessionInfo) {
    if incoming.has_provisional_unknown_status() {
        incoming.status.clone_from(&previous.status);
        incoming.restart_settling = previous.restart_settling;
        // Waiting alone doesn't tell us whether Restart would stop work.
        // Preserve the whole observation until a fresh listing replaces it.
        incoming.has_background_work = previous.has_background_work;
        incoming.background_work_unknown = previous.background_work_unknown;
    }
}

/// Fold what the helm already cached for a session into the `SessionInfo`
/// a MUTATION's reply just produced, before that reply is recorded.
///
/// One helper for both storage shapes on purpose. The helm caches sessions
/// two ways — durably in `session_cache` for a host with an identity, in
/// memory for one without — and each has its own "what did we know"
/// lookup. The rules for reconciling a mutation's reply against it are the
/// same rules either way, and two copies of them is how the two shapes
/// come to disagree about what a reply is evidence of.
///
/// A mutation's reply is authoritative about everything it describes
/// EXCEPT the sampled status and timestamps handled here: each is computed
/// by machinery the reply did not run. [`retain_provisional_status`] handles
/// the status and its flag. Activity age and work-start ordering are the supervisor's
/// sampler's, and a create/rename/restart reply merely copies
/// whatever the entry happened to hold when it was built — which can be
/// OLDER than what a `ListSessions` drain already committed here, because
/// replies and drains race and nothing orders them. (`terminal_missing`
/// is not merged: it is taken from the reply as it is, so a successful
/// Restart's reply clears it even when its status is Unknown and the
/// previous status is kept.)
///
/// A provisional rename reply can predate a listing that recorded permanent
/// status loss. Keep that mark with the borrowed status so Delete still asks
/// for confirmation (R-PR742, R-DGZFS). A listing after a supervisor restart
/// can clear it (R-A2A3P), so this belongs only in the mutation merge.
///
/// Because replies and listings race, a reply may move either timestamp
/// forward, never back. `0` is the field's "unknown" (an old sender omits
/// it entirely — see `SessionInfo::last_activity_at` and
/// `SessionInfo::last_work_started_at`), and it is also the
/// smallest value the field takes, so a plain maximum is exactly the rule
/// "never let an absent or stale answer erase a real one". Moving it
/// backwards could undo activity/unseen evidence or drop a session down the
/// recent-work list just because somebody renamed or restarted it.
///
/// The `created_at` fallback a 0 implies is deliberately NOT applied here.
/// It belongs at read and sort time, where the reader has both fields in
/// hand; writing a synthesized value into the cache would make a guess
/// indistinguishable from an observation for every later merge.
pub fn merge_cached_session(previous: &SessionInfo, incoming: &mut SessionInfo) {
    let provisional = incoming.has_provisional_unknown_status();
    retain_provisional_status(previous, incoming);
    if provisional && previous.status == SessionStatus::Unknown && previous.unknown_authoritative {
        incoming.unknown_authoritative = true;
    }
    incoming.last_activity_at = previous.last_activity_at.max(incoming.last_activity_at);
    incoming.last_work_started_at = previous
        .last_work_started_at
        .max(incoming.last_work_started_at);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec: the eviction victim is the oldest row by creation time, with a
    /// tie going to the later id, and never the row just recorded.
    ///
    /// Both caches evict through this one function, so the choice it makes
    /// is the choice both make. The tie case matters because creation
    /// times are whole seconds and a burst of creates shares one; the
    /// exclusion matters because the new row is the one the caller was just
    /// told exists.
    #[farhelm_testtrace::test]
    fn eviction_takes_the_oldest_other_row_with_ties_to_the_later_id() {
        let rows = [(30, "new"), (10, "a"), (10, "b"), (20, "c")];
        assert_eq!(eviction_victim(rows, "new"), Some("b"));
        let oldest_is_new = [(5, "new"), (10, "a"), (20, "c")];
        assert_eq!(eviction_victim(oldest_is_new, "new"), Some("a"));
        assert_eq!(eviction_victim([(5, "new")], "new"), None);
    }

    /// Spec: a host's sessions sort newest first, ties by id ascending.
    ///
    /// The durable cache's read path serves rows in this order, and the
    /// eviction rule above is defined as its last element; the two must be
    /// the same key or the evicted row would not be the one listed last.
    #[farhelm_testtrace::test]
    fn creation_order_is_newest_first_with_ties_by_id() {
        let mut rows = [(10, "b"), (20, "c"), (10, "a")];
        rows.sort_by(|x, y| creation_order(x.0, x.1).cmp(&creation_order(y.0, y.1)));
        assert_eq!(rows, [(20, "c"), (10, "a"), (10, "b")]);
    }

    /// Spec: a provisional `Unknown` never replaces a definite status, an
    /// authoritative one always does, and any definite status replaces
    /// whatever was there.
    ///
    /// A mutation's reply can carry `Unknown` as a placeholder rather than an
    /// observation (see `SessionStatus`); recording it erased a known status
    /// in the list. Keeping Running must also keep a settling restart
    /// silent. Keeping an Error also keeps the identity that qualified
    /// consent for it, even when a Restart was the operation that replied.
    /// The authoritative `Unknown` is the opposite regression: keeping the
    /// status it replaces left a session reading `Exited` for good over an
    /// agent that may still run (R-PR742).
    #[farhelm_testtrace::test]
    fn only_a_provisional_unknown_keeps_the_previous_status() {
        let reply = |status: SessionStatus| SessionInfo {
            status,
            ..crate::rest_harness::session("s1", 100)
        };
        let authoritative = SessionInfo {
            unknown_authoritative: true,
            ..reply(SessionStatus::Unknown)
        };
        let mut running = reply(SessionStatus::Running);
        running.restart_settling = true;
        let mut provisional = reply(SessionStatus::Unknown);
        merge_cached_session(&running, &mut provisional);
        assert_eq!(provisional.status, SessionStatus::Running);
        assert!(provisional.restart_settling);
        let error = SessionStatus::Error {
            detail: "session failed".into(),
            failed_run: Some(farhelm_proto::FailedRun::Id([1; 16])),
            agent_ended: false,
        };
        let mut provisional = reply(SessionStatus::Unknown);
        merge_cached_session(&reply(error.clone()), &mut provisional);
        assert_eq!(provisional.status, error);
        let exited = SessionStatus::Exited { exit_code: Some(0) };
        let mut definite = reply(exited.clone());
        merge_cached_session(&running, &mut definite);
        assert_eq!(definite.status, exited);
        assert!(!definite.restart_settling);
        for previous in [running, reply(error), definite] {
            let mut incoming = authoritative.clone();
            merge_cached_session(&previous, &mut incoming);
            assert_eq!(incoming.status, SessionStatus::Unknown);
            assert!(!incoming.restart_settling);
        }
    }

    /// A late mutation can predate a listing that established status loss. Only a fresh
    /// listing may take that observation back to provisional after a supervisor restart.
    #[farhelm_testtrace::test]
    fn only_a_provisional_mutation_keeps_cached_authoritative_unknown() {
        let sample = SessionInfo {
            status: SessionStatus::Unknown,
            unknown_authoritative: false,
            ..crate::rest_harness::session("s1", 100)
        };
        let lost = SessionInfo {
            unknown_authoritative: true,
            ..sample.clone()
        };
        let mut mutation = sample.clone();
        merge_cached_session(&lost, &mut mutation);
        assert_eq!(mutation.status, SessionStatus::Unknown);
        assert!(mutation.unknown_authoritative);

        let mut listing = sample.clone();
        retain_provisional_status(&lost, &mut listing);
        assert!(listing.has_provisional_unknown_status());

        let mut running = SessionInfo {
            status: SessionStatus::Running,
            restart_settling: true,
            ..sample
        };
        merge_cached_session(&lost, &mut running);
        assert_eq!(running.status, SessionStatus::Running);
        assert!(running.restart_settling);
        assert!(!running.unknown_authoritative);

        let mut refused = lost;
        merge_cached_session(&running, &mut refused);
        assert_eq!(refused.status, SessionStatus::Unknown);
        assert!(refused.unknown_authoritative);
        assert!(!refused.restart_settling);
    }

    /// A provisional reply can't settle whether a waiting session still
    /// has active children. A fresh listing can clear both observations.
    #[farhelm_testtrace::test]
    fn provisional_reply_preserves_background_work_and_gaps() {
        let waiting = SessionInfo {
            status: SessionStatus::Waiting,
            has_background_work: true,
            background_work_unknown: true,
            ..crate::rest_harness::session("s1", 100)
        };
        for (status, authoritative, retained) in [
            (SessionStatus::Unknown, false, true),
            (SessionStatus::Unknown, true, false),
            (SessionStatus::Waiting, false, false),
        ] {
            let mut reply = SessionInfo {
                status,
                unknown_authoritative: authoritative,
                ..crate::rest_harness::session("s1", 100)
            };
            merge_cached_session(&waiting, &mut reply);
            assert_eq!(reply.has_background_work, retained);
            assert_eq!(reply.background_work_unknown, retained);
        }
    }

    /// The helm's small byte bound must agree with public reference parsing,
    /// including multibyte suffixes; the supervisor relay's larger cap is unrelated.
    #[farhelm_testtrace::test]
    fn the_id_bound_is_inclusive() {
        assert!(session_id_problem(&"x".repeat(MAX_SESSION_ID_BYTES)).is_none());
        assert!(session_id_problem(&"x".repeat(MAX_SESSION_ID_BYTES + 1)).is_some());
        assert!(session_id_problem(&"é".repeat(MAX_SESSION_ID_BYTES / 2)).is_none());
        assert!(session_id_problem(&"é".repeat(MAX_SESSION_ID_BYTES / 2 + 1)).is_some());
        assert_eq!(
            MAX_SESSION_ID_BYTES,
            farhelm_proto::MAX_BARE_SESSION_ID_BYTES
        );
    }

    /// Why: list and create ingress used to apply different id rules, and
    /// neither refused a dot segment, which the old browser client could
    /// not keep from resolving and the desktop app's `ApiPath` refuses
    /// outright. Spec: the one rule refuses an empty id, a control
    /// character and exactly `.` or `..`, and nothing else a supervisor
    /// could plausibly mint, so ids that merely contain dots still pass.
    #[farhelm_testtrace::test]
    fn the_id_rule_refuses_only_unaddressable_shapes() {
        for bad in ["", ".", "..", "a\nb", "a\u{1b}b"] {
            assert!(session_id_problem(bad).is_some(), "{bad:?}");
        }
        for good in ["...", ".x", "a.b", "0f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d"] {
            assert!(session_id_problem(good).is_none(), "{good:?}");
        }
    }
}
