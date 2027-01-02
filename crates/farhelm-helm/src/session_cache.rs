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

/// A list, Rename, Restart or Replace can overtake the supervisor's answer.
/// Merge only warnings under the connection's cache lock. Never replace
/// unrelated fields or restore a positive reading from an older reply.
/// A later authoritative listing can clear a pending warning.
pub(crate) fn record_permission_warning(cached: &mut SessionInfo, reply: &SessionInfo) {
    if cached.creation_seq != reply.creation_seq
        || cached.created_at != reply.created_at
        || cached.agent_instance != reply.agent_instance
    {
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

/// Compare whole launches before comparing permission samples. A new command
/// can have exactly the same shield as the old one (R-E8RX5). Only a Rename
/// still proves its title after a later launch overtakes the reply.
///
/// Both caches call this under their write lock, before merging timestamps
/// and provisional status. Return whether a listing should settle the result.
pub(crate) fn unordered_permissions(
    previous: &SessionInfo,
    reply: &mut SessionInfo,
    rename: bool,
    unordered: bool,
) -> bool {
    use farhelm_proto::LaunchOrder::Disputed;
    if previous.creation_seq != reply.creation_seq || previous.created_at != reply.created_at {
        return false;
    }
    // Replace can repeat the exact same command. Even then the two
    // agents' status and permission samples have nothing in common.
    let same_agent = previous.agent_instance == reply.agent_instance;
    // A Rename cannot withdraw a loss that makes Delete ask. A definite
    // answer may have been sampled before that loss (R-PR742).
    if same_agent
        && rename
        && reply.status != SessionStatus::Unknown
        && previous.status == SessionStatus::Unknown
        && previous.unknown_authoritative
    {
        retain_status(previous, reply);
        reply.unknown_authoritative = true;
    }
    let prior_run = previous
        .permission_summary
        .filter(|_| same_agent)
        .and_then(|s| s.listed_generation);
    let new_run = reply.permission_summary.and_then(|s| s.listed_generation);
    let different =
        !same_agent || previous.launch != reply.launch || previous.invocation != reply.invocation;
    let old_number = previous.launch_order.generation();
    let new_number = reply.launch_order.generation();
    match (old_number, new_number) {
        (Some(old), Some(new)) if old > new => {
            // A restored supervisor can report a current loss under an
            // older launch number. Keep the loss with its own flags, but
            // never borrow the older run's command or permission evidence.
            let older = std::mem::replace(reply, previous.clone());
            if same_agent && older.status == SessionStatus::Unknown && older.unknown_authoritative {
                retain_status(&older, reply);
                reply.unknown_authoritative = true;
            }
            // Both cache writers take the maxima against the previous
            // row next. Preserve the reply's half of each comparison.
            reply.last_activity_at = older.last_activity_at;
            reply.last_work_started_at = older.last_work_started_at;
            if rename {
                reply.title = older.title;
            }
            return true;
        }
        (Some(old), Some(new)) if old < new => {
            // The permission action for this run (or a later one) can
            // arrive before Restart. Its warnings still apply.
            if prior_run.is_none_or(|generation| generation < new) {
                return false;
            }
        }
        // Only a successful Restart or Replace proves a new launch over an
        // unnumbered terminal row. Even a modern Rename can describe
        // restored backup settings for the same running host (R-6BT3F).
        (None, Some(new)) if (!rename && !unordered) || prior_run.is_some_and(|old| old < new) => {
            if prior_run.is_none_or(|old| old < new) {
                return false;
            }
        }
        // A keyed Create replay may read Restart with's replacement
        // before an abort restores the old settings under the SAME number.
        // Preserve the number so a later launch can settle this tie.
        _ if different || matches!(previous.launch_order, Disputed(_)) => {
            reply.launch_order = Disputed(old_number.or(new_number));
        }
        (Some(_), None) => reply.launch_order = previous.launch_order,
        _ => {}
    }
    // A tie can leave the launch disputed. Keep the reply's agent ID
    // with its own launch and warnings until a fresh listing settles it.
    if !same_agent {
        return true;
    }
    if previous.permission_summary == reply.permission_summary
        && previous.screen_yolo == reply.screen_yolo
    {
        return matches!(reply.launch_order, Disputed(_));
    }
    // Screen observations on a terminal latch for one launch. Never
    // manufacture a direct permission reading to represent that latch.
    if previous.permission_summary.is_none() && reply.permission_summary.is_none() {
        reply.screen_yolo |= previous.screen_yolo;
        return true;
    }
    if prior_run > new_run {
        reply.permission_summary = previous.permission_summary;
        reply.screen_yolo = previous.screen_yolo;
        if new_run.is_none() {
            let evidence = reply.permission_summary.get_or_insert_default();
            evidence.source = Default::default();
            evidence.risk = Default::default();
        }
        return true;
    }
    if new_run > prior_run && prior_run.is_some() {
        return matches!(reply.launch_order, Disputed(_));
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
/// mutation reply for the same agent carries a provisional `Unknown`
/// (R-PR742). Keeping just `Running` would turn startup back into work
/// for the sound rules (R-36NEP).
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
///
/// Return whether we kept the previous sample. Only mutation replies
/// also keep that sample's authoritative mark.
pub fn retain_provisional_status(previous: &SessionInfo, incoming: &mut SessionInfo) -> bool {
    if previous.agent_instance == incoming.agent_instance
        && incoming.has_provisional_unknown_status()
    {
        retain_status(previous, incoming);
        return true;
    }
    false
}

/// The restart and background flags describe one status sample. Whether a
/// retained Unknown still counts as authoritative depends on who asked.
/// A listing can withdraw that mark after a supervisor restart (R-PR742).
fn retain_status(previous: &SessionInfo, incoming: &mut SessionInfo) {
    incoming.status.clone_from(&previous.status);
    incoming.restart_settling = previous.restart_settling;
    incoming.has_background_work = previous.has_background_work;
    incoming.background_work_unknown = previous.background_work_unknown;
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
/// Create, Restart and Replace can replace the run's permission evidence. Rename
/// needs the additional protections in [`unordered_permissions`]. All four
/// can carry old samples. [`retain_provisional_status`] handles
/// the status and its flag. Activity age and work-start ordering are the supervisor's
/// sampler's, and a mutation reply merely copies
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
    // A status loss belongs to one agent. The activity stamps below
    // belong to the session, which outlives that agent.
    if retain_provisional_status(previous, incoming)
        && previous.status == SessionStatus::Unknown
        && previous.unknown_authoritative
    {
        incoming.unknown_authoritative = true;
    }
    incoming.last_activity_at = previous.last_activity_at.max(incoming.last_activity_at);
    incoming.last_work_started_at = previous
        .last_work_started_at
        .max(incoming.last_work_started_at);
}

/// Exercise the same two steps as the cache writers, with a concurrent update.
#[cfg(test)]
fn merge_renamed_session(previous: &SessionInfo, incoming: &mut SessionInfo) {
    unordered_permissions(previous, incoming, true, true);
    merge_cached_session(previous, incoming);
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

    /// Create and Restart can replace a definite status with a definite
    /// answer or an authoritative `Unknown`, never a provisional one.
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

    /// A Replace can repeat the same command and still be waiting for
    /// its first status. Neither a listing nor a mutation should give
    /// that agent its predecessor's work, failed run or status loss.
    #[farhelm_testtrace::test]
    fn provisional_status_never_borrows_from_another_agent() {
        use farhelm_proto::LaunchOrder::Known;

        let replacement = SessionInfo {
            agent_instance: Some("next".into()),
            launch_order: Known(2),
            status: SessionStatus::Unknown,
            ..crate::rest_harness::session("s1", 100)
        };
        for status in [
            SessionStatus::Unknown,
            SessionStatus::Running,
            SessionStatus::Error {
                detail: "failed".into(),
                failed_run: Some(farhelm_proto::FailedRun::Id([1; 16])),
                agent_ended: false,
            },
        ] {
            let previous = SessionInfo {
                launch_order: Known(1),
                unknown_authoritative: status == SessionStatus::Unknown,
                restart_settling: status == SessionStatus::Running,
                has_background_work: true,
                background_work_unknown: true,
                status,
                ..crate::rest_harness::session("s1", 100)
            };
            let mut listing = replacement.clone();
            retain_provisional_status(&previous, &mut listing);
            assert_eq!(listing, replacement);
            let mut reply = replacement.clone();
            unordered_permissions(&previous, &mut reply, false, false);
            merge_cached_session(&previous, &mut reply);
            assert_eq!(reply, replacement);
        }
    }

    /// A Rename sampled before Replace can report authoritative loss,
    /// but only its title still applies. In the other order a definite
    /// new sample must clear that loss even if it comes from Rename.
    #[farhelm_testtrace::test]
    fn a_late_rename_cannot_report_loss_for_the_replacement() {
        use farhelm_proto::LaunchOrder::Known;

        let lost = SessionInfo {
            title: "renamed".into(),
            agent_instance: Some("earlier".into()),
            launch_order: Known(2),
            status: SessionStatus::Unknown,
            unknown_authoritative: true,
            background_work_unknown: true,
            screen_yolo: true,
            ..crate::rest_harness::session("s1", 100)
        };
        let current = SessionInfo {
            agent_instance: Some("next".into()),
            launch_order: Known(3),
            ..crate::rest_harness::session("s1", 100)
        };
        let mut late = lost.clone();
        merge_renamed_session(&current, &mut late);
        assert_eq!(
            late,
            SessionInfo {
                title: lost.title.clone(),
                ..current.clone()
            }
        );
        let mut fresh = current.clone();
        merge_renamed_session(&lost, &mut fresh);
        assert_eq!(fresh, current);
        record_permission_warning(&mut fresh, &lost);
        assert_eq!(fresh, current);
    }

    /// A launch number alone cannot order two agents after a rollback.
    /// Even identical settings leave a dispute, and neither agent can
    /// supply the other's screen warning or status pending a fresh list.
    #[farhelm_testtrace::test]
    fn a_tied_launch_keeps_the_incoming_agent_and_disputes_the_launch() {
        use farhelm_proto::LaunchOrder::{Disputed, Known};

        let previous = SessionInfo {
            launch_order: Known(2),
            screen_yolo: true,
            ..crate::rest_harness::session("s1", 100)
        };
        let next = SessionInfo {
            agent_instance: Some("next".into()),
            launch_order: Known(2),
            status: SessionStatus::Unknown,
            ..crate::rest_harness::session("s1", 100)
        };
        let mut reply = next.clone();
        assert!(unordered_permissions(&previous, &mut reply, false, true));
        merge_cached_session(&previous, &mut reply);
        assert_eq!(
            reply,
            SessionInfo {
                launch_order: Disputed(Some(2)),
                ..next
            }
        );
    }

    /// A provisional mutation can predate a listing that established status loss.
    /// A fresh listing may take that observation back to provisional after a
    /// supervisor restart. A definite Restart reply can replace it outright.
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

    /// An old Idle can skip Delete's extra question. A settling Running
    /// can also bring along flags from the wrong observation. The loss wins
    /// in both orders while the title and the two recency keys still advance.
    #[farhelm_testtrace::test]
    fn rename_keeps_status_loss_in_either_order() {
        let lost = SessionInfo {
            status: SessionStatus::Unknown,
            unknown_authoritative: true,
            background_work_unknown: true,
            last_activity_at: 120,
            ..crate::rest_harness::session("s1", 100)
        };
        for status in [
            SessionStatus::Idle,
            SessionStatus::Running,
            SessionStatus::Unknown,
        ] {
            let sample = SessionInfo {
                restart_settling: status == SessionStatus::Running,
                has_background_work: status == SessionStatus::Running,
                status,
                last_work_started_at: 110_000,
                ..crate::rest_harness::session("s1", 100)
            };
            for (previous, reply) in [(&lost, &sample), (&sample, &lost)] {
                let mut incoming = reply.clone();
                incoming.title = "renamed".into();
                incoming.terminal_missing = true;
                merge_renamed_session(previous, &mut incoming);
                assert_eq!(incoming.title, "renamed");
                assert!(incoming.terminal_missing);
                assert_eq!(incoming.last_activity_at, 120);
                assert_eq!(incoming.last_work_started_at, 110_000);
                assert_eq!(incoming.status, SessionStatus::Unknown);
                assert!(incoming.unknown_authoritative);
                assert!(!incoming.restart_settling);
                assert!(!incoming.has_background_work);
                assert!(incoming.background_work_unknown);
            }
        }
    }

    /// A fresh report of loss owns its background flags, even when the
    /// cache already said Unknown or a newer launch was still settling.
    #[farhelm_testtrace::test]
    fn rename_keeps_the_incoming_loss_flags_across_launches() {
        use farhelm_proto::LaunchOrder::Known;
        for status in [SessionStatus::Unknown, SessionStatus::Running] {
            let previous = SessionInfo {
                unknown_authoritative: status == SessionStatus::Unknown,
                restart_settling: status == SessionStatus::Running,
                status,
                launch_order: Known(2),
                last_work_started_at: 500,
                ..crate::rest_harness::session("s1", 100)
            };
            for order in [Known(1), Known(2)] {
                let mut reply = SessionInfo {
                    status: SessionStatus::Unknown,
                    unknown_authoritative: true,
                    background_work_unknown: true,
                    last_activity_at: 300,
                    launch_order: order,
                    ..crate::rest_harness::session("s1", 100)
                };
                merge_renamed_session(&previous, &mut reply);
                assert_eq!(reply.status, SessionStatus::Unknown);
                assert!(reply.unknown_authoritative && reply.background_work_unknown);
                assert!(!reply.restart_settling);
                assert_eq!(reply.launch_order, Known(2));
                assert_eq!(
                    (reply.last_activity_at, reply.last_work_started_at),
                    (300, 500)
                );
            }
        }
    }

    /// Restart with can change the command and its permission assertion
    /// together. Neither order of the replies should show a safer launch or
    /// turn that assertion into an observation. A real Restart can reset both.
    #[farhelm_testtrace::test]
    fn rename_keeps_launch_warnings_separate_from_observations() {
        use farhelm_proto::{CommandLaunch, LaunchHarness, SessionLaunch};

        let command = |text: &str, yolo| {
            let launch = SessionLaunch::Command(CommandLaunch {
                command: text.into(),
                yolo,
                agent: Some(LaunchHarness::Claude),
                custom_agent: None,
                resume: Some("claude --resume {conversation} {farhelm_args}".into()),
            });
            SessionInfo {
                invocation: launch.display_command(),
                agent_kind: launch.agent_kind(),
                launch,
                ..crate::rest_harness::session("s1", 100)
            }
        };
        let guarded = command("claude {farhelm_args}", false);
        let bypass = command("claude --dangerously-skip-permissions {farhelm_args}", true);
        assert_eq!(guarded.launch.yolo(), Some(false));
        assert_eq!(bypass.launch.yolo(), Some(true));
        for (older, newer) in [(&guarded, &bypass), (&bypass, &guarded)] {
            let mut legacy = newer.clone();
            merge_renamed_session(older, &mut legacy);
            assert_eq!(
                legacy.launch_order,
                farhelm_proto::LaunchOrder::Disputed(None)
            );
            // Another Rename cannot settle which command was current.
            let mut retry = older.clone();
            merge_renamed_session(&legacy, &mut retry);
            assert_eq!(
                retry.launch_order,
                farhelm_proto::LaunchOrder::Disputed(None)
            );

            let mut old = older.clone();
            old.launch_order = farhelm_proto::LaunchOrder::Known(1);
            old.screen_yolo = true;
            let mut new = newer.clone();
            new.launch_order = farhelm_proto::LaunchOrder::Known(2);
            for (previous, reply) in [(&old, &new), (&new, &old)] {
                let mut incoming = reply.clone();
                incoming.title = "updated".into();
                merge_renamed_session(previous, &mut incoming);
                assert_eq!(incoming.title, "updated");
                assert_eq!(incoming.launch, new.launch);
                assert_eq!(incoming.invocation, new.invocation);
                assert_eq!(incoming.launch_order, new.launch_order);
                assert!(!incoming.screen_yolo);
                assert_eq!(incoming.permission_summary, None);
            }
        }

        // Equal permission settings do not imply the same command. An
        // earlier launch must never become the source for Clone.
        let mut current = command("claude --model sonnet {farhelm_args}", false);
        current.launch_order = farhelm_proto::LaunchOrder::Known(2);
        let mut earlier = guarded.clone();
        earlier.launch_order = farhelm_proto::LaunchOrder::Known(1);
        for (previous, reply) in [(&current, &earlier), (&earlier, &current)] {
            let mut incoming = reply.clone();
            merge_renamed_session(previous, &mut incoming);
            assert_eq!(incoming.launch, current.launch);
            assert_eq!(incoming.invocation, current.invocation);
        }

        let mut observed = guarded.clone();
        observed.screen_yolo = true;
        for (previous, reply) in [(&guarded, &observed), (&observed, &guarded)] {
            let mut incoming = reply.clone();
            merge_renamed_session(previous, &mut incoming);
            assert_eq!(incoming.launch, guarded.launch);
            assert!(incoming.screen_yolo);
            assert_eq!(incoming.permission_summary, None);
        }
        let mut restarted = guarded.clone();
        merge_cached_session(&observed, &mut restarted);
        assert_eq!(restarted, guarded);
    }

    /// An upgrade can leave an unnumbered cache row. The new supervisor's
    /// answer supersedes it even when an unrelated write changed the epoch.
    /// A replay during a failed Restart with can instead disagree with
    /// recovery at the same generation. A later launch resolves that tie.
    #[farhelm_testtrace::test]
    fn a_numbered_restart_resolves_older_launch_disagreements() {
        use farhelm_proto::LaunchOrder::{Disputed, Known};
        let mut old = crate::rest_harness::session("s1", 100);
        old.screen_yolo = true;
        let mut next = old.clone();
        next.invocation = "new command".into();
        next.launch = farhelm_proto::SessionLaunch::plain_command("new command");
        next.screen_yolo = false;
        next.launch_order = Known(2);
        let mut reply = next.clone();
        unordered_permissions(&old, &mut reply, false, false);
        assert_eq!(reply, next);
        let mut restored = next.clone();
        unordered_permissions(&old, &mut restored, true, true);
        assert_eq!(restored.launch_order, Disputed(Some(2)));
        old.launch_order = Known(2);
        let mut conflict = next.clone();
        unordered_permissions(&old, &mut conflict, false, true);
        assert_eq!(conflict.launch_order, Disputed(Some(2)));
        let mut late = old.clone();
        late.launch_order = Known(1);
        unordered_permissions(&conflict, &mut late, true, true);
        assert_eq!(late.launch_order, conflict.launch_order);
        for rename in [true, false] {
            let mut resolved = next.clone();
            resolved.launch_order = Known(3);
            unordered_permissions(&conflict, &mut resolved, rename, true);
            assert_eq!(resolved.launch_order, Known(3));
            assert!(!resolved.screen_yolo);
        }
    }

    /// A restricted reading can race a broader request or a gap. Keep the
    /// reasons separate so a pending request never becomes an observation.
    #[farhelm_testtrace::test]
    fn rename_requires_matching_direct_evidence_and_keeps_each_warning() {
        use farhelm_proto::direct_agent::permissions::{
            PermissionEvidence, PermissionRisk, PermissionSummary,
        };
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection};

        let launch = crate::launches::compile(LaunchSelection {
            harness: LaunchHarness::CodexDirect,
            permissions: Some(LaunchPermission::Guarded),
            custom_agent: None,
            model: None,
            effort: None,
            guarded_reviewer: None,
            permission_flags: None,
            workspace_trust: None,
            wrapper_prefix: None,
            container: None,
        })
        .unwrap();
        let restricted = PermissionSummary {
            risk: PermissionRisk::Restricted,
            source: PermissionEvidence::Reported,
            ..Default::default()
        };
        assert!(restricted.guarded(launch.yolo() != Some(false)));
        let base = SessionInfo {
            invocation: launch.display_command(),
            agent_kind: launch.agent_kind(),
            launch,
            permission_summary: Some(restricted),
            ..crate::rest_harness::session("s1", 100)
        };
        let mut agreed = base.clone();
        merge_renamed_session(&base, &mut agreed);
        assert_eq!(agreed, base);
        let check = |evidence, expected: PermissionSummary| {
            let other = SessionInfo {
                permission_summary: evidence,
                ..base.clone()
            };
            assert!(!expected.guarded(false));
            for (previous, reply) in [(&base, &other), (&other, &base)] {
                let mut incoming = reply.clone();
                merge_renamed_session(previous, &mut incoming);
                assert_eq!(incoming.permission_summary, Some(expected));
                assert!(!incoming.screen_yolo);
            }
        };
        let unknown = PermissionSummary::default();
        check(None, unknown);
        let mut accepted = restricted;
        accepted.source = PermissionEvidence::Accepted;
        check(Some(accepted), unknown);
        let mut gap = restricted;
        gap.risk = PermissionRisk::Unknown;
        check(Some(gap), unknown);

        let mut pending = restricted;
        pending.pending_elevation = true;
        check(Some(pending), pending);
        let mut observed = restricted;
        observed.observed_unrestricted = true;
        observed.risk = PermissionRisk::Unrestricted;
        check(
            Some(observed),
            PermissionSummary {
                observed_unrestricted: true,
                ..unknown
            },
        );
        let mut history = restricted;
        history.accepted_unrestricted = true;
        history.launch_bypass = true;
        history.possible_bypass = true;
        check(Some(history), history);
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
