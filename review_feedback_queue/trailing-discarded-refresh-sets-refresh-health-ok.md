# Discarded first or post-failure host refresh still sets RefreshHealth::Ok

Reviewed commit: 577c97b259c30e64897e838c0f0437514ae71658

## TLDR

When a host's first or post-outage session refresh is discarded due to a concurrent change, the helm still marks that
host's last refresh as succeeded, which can let a seen mark suppress the unseen dot for pre-outage activity the helm has
not fetched yet.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### A discarded first or post-failure refresh still sets RefreshHealth::Ok, letting seen_mark_time vouch for unfetched pre-outage activity

Reviewer record `notify-activity/f1` (finding, log line 5); location: `crates/farhelm-helm/src/session_mute.rs:56`.

Reviewed commit: 577c97b259c30e64897e838c0f0437514ae71658 Suggested bucket: other (narrow race requiring a cache-seeding
mutation during the first reconnect or post-failure refresh plus a seen mark/unmute before the follow-up refresh;
user-visible consequence is a missed unread dot on unfetched output rather than data loss or a severe UX failure).
Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Triggering the race requires a session
create/rename/restart/stop/delete (which bumps `seed_epoch`) to land while a host's first `ListSessions` after reconnect
(or first walk after `RefreshHealth::Failed`) is in flight, followed by a seen mark, unmute, or mute expiry on another
session on that host before the subsequent refresh commits. On a healthy host with a pending `SessionsChanged` hint, the
follow-up refresh runs after `SESSIONS_CHANGED_MIN_GAP` (200 ms) plus one round trip; without a pending hint (or when
hints are delayed on a busy terminal), the window lasts up to the 30-second backstop poll (`cadence.refresh`). TLDR:
After a remote host reconnects (or recovers from failed refreshes), if a session mutation races its first listing
refresh, the helm discards that listing without updating the cached session list yet still marks the host's refresh
state as healthy. Until the next refresh finishes, marking another session read, leaving it, or ending a mute records a
helm mark time that can hide unfetched activity from the outage as already seen. Details:

- `crates/farhelm-helm/src/session_mute.rs:56-65` (`seen_mark_time`) decides whether a seen mark or unmute may record
  `seen_marked_at` solely by checking
  `matches!(status.state, HostState::Connected { last_refresh: RefreshHealth::Ok { .. }, .. })`.
- `R-S6QD9`, `R-ZYMSN`, `R-E3168`, and `R-5PHKR` require recording no mark time until the host is connected AND its
  latest session list has actually been fetched (so unfetched pre-outage activity cannot be covered by the mark time).
- However, in `crates/farhelm-helm/src/manager.rs:6351-6372` (and `6311-6325` for identity-less hosts), when
  `self.seed_epoch.load(Acquire) != epoch_before` because a session mutation (`remember_session` at line 2801 or
  `forget_session` at line 2894, already routable once `Pending` publishes `client` at line 5852) landed during
  `refresh_once`, the refresh discards the walk (`discarded: true`, `cache_changed: false`, `replace_host_sessions` is
  skipped) so `session_cache` still holds the pre-outage rows — yet `refresh_once` still returns
  `health: RefreshHealth::Ok { sessions }`, and `serve` (`manager.rs:5956-5967`) publishes
  `HostState::Connected { last_refresh: RefreshHealth::Ok { sessions }, .. }`.
- Consequently, `seen_mark_time` returns `Some(at)` for `mark_seen` (`crates/farhelm-helm/src/sessions.rs:4373`),
  `set_mute` Unmute (`sessions.rs:4474`), and `session_mute::expire` (`session_mute.rs:81`) while `session_cache` has
  never been refreshed on the current connection (or since the prior `RefreshHealth::Failed`). Any unfetched activity on
  other sessions from the outage with `last_activity_at <= marked_at` will then read as seen
  (`crates/gui/farhelm-gui/src/session_list/status.rs:343`) once the next refresh commits.
- How to verify: In a helm test (like `mark_read_on_an_unreachable_host_records_no_mark_time`), reconnect a host with
  `hold_next_list`, trigger a session rename/create on another session of that host while the first `ListSessions` is
  held (bumping `seed_epoch`), release the first list so it is discarded, hold the second list, and observe that
  `status.state` has transitioned to `RefreshHealth::Ok` and `PUT /api/sessions/<other>/seen` records
  `seen_marked_at: Some(...)` even though `<other>`'s pre-outage cached row has never been refreshed.
- Fix: Either avoid transitioning `last_refresh` from `Pending`/`Failed` to `RefreshHealth::Ok` on a discarded walk
  (preserving the previous `RefreshHealth` when `step.discarded` is true and scheduling an immediate follow-up refresh),
  or track an explicit committed-refresh flag on `HostStatus` that becomes true only after a non-discarded
  `RefreshHealth::Ok` commits and is cleared on disconnect/failed refresh, and have `seen_mark_time` check that flag.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `notify-activity/f1` (finding), group `notify-activity`, findings log line 5

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-direct-grid-3/l10`.

### The same state lets Suspend skip its question (at `4e37eb7dfda23b360aa77897bab84c00336c7631`)

A second consumer trusts the published health. The app suspends without asking for an untruncated listing, a host that
is Connected with refresh Ok, and no status needing confirmation
(`crates/gui/farhelm-gui/src/session_list/environment.rs:551-635`). After a discarded refresh the kept rows are those
from before the disconnect plus the one written row, so a session that was idle then and is working now can be frozen
without the question. That contradicts `R-0QQ0X` (`CONTRACT/tensorlake-hosts.md`): "A connected host with a pending or
failed session refresh still asks." The frozen processes continue on Resume. `R-0AT2H` accepts that a mistaken status
reading can skip the question, but it describes misclassification in "even a fresh live listing", not an unread listing
treated as fresh.

The lost unread mark is permanent. A row is unread only when its activity is newer than both the seen stamp and the mark
time (`crates/gui/farhelm-gui/src/session_list/status.rs:340-345`), and the mark time only moves forward
(`write_seen_stamp` in `crates/farhelm-helm/src/store.rs`), so no later refresh corrects it. The session shows unread
again only when it produces newer output or the user chooses Mark unread. The routes are Mark read from the list,
unmuting, and the automatic mark on leaving an open session whose remembered status is Running. A timed mute uses its
deadline as the mark time, so it covers only output from before the deadline. The output itself is not touched, and a
session that waits for the user still shows as waiting. `R-ZYMSN`'s accepted gaps are clock skew and the opposite error,
so they do not cover this.

Why the refresh reports Ok: the comment at the discard (`crates/farhelm-helm/src/manager.rs:7151-7172`; `:7111-7125` for
a host without an identity) says "the walk itself succeeded (so the connection is healthy and the count is real)", and
`RefreshHealth::Ok` is documented as "Drained, not cached" (`:381-392`). Both concern connection health and the count,
and the branch (`fb0821ad1`, 2026-08-05) predates both consumers: the Suspend check (`23ba5ede5`, 2026-11-21) and the
mark time (`577c97b25`, 2026-12-13). No rule in the manager's contracts states what health a discarded refresh has;
`R-7TRZ7` covers only its retry.

Fix, for both consumers: when a refresh is discarded, keep the previously published health, so Pending stays Pending and
Failed stays Failed. Extend `mark_read_on_an_unreachable_host_records_no_mark_time`
(`crates/farhelm-helm/src/sessions_tests.rs:3722`), which covers only the pending state, and the discarded-refresh tests
(`crates/farhelm-helm/src/manager.rs:13032-13183`), which check only the retry.

Confirmed from source and history, not executed. How long the window lasts in practice was not measured.
