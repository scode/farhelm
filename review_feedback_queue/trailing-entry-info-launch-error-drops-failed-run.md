# Uncommitted launch_error fallback in entry_info drops failed_run when a direct host is gone

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764

## TLDR

When a directly integrated agent fails during launch and its host exits before being adopted, the session can
temporarily (or while outcome persistence is unavailable) show an Error state that cannot be stopped, deleted, or
replaced because the supervisor omits the failed-run identifier from the uncommitted error fallback.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Uncommitted launch_error fallback in entry_info drops failed_run when a direct agent host is gone before adoption

Reviewer record `failed-run-sup/l1` (finding, log line 10); location:
`crates/farhelm-supervisor/src/service/status.rs:609-617`.

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764 Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: When a directly integrated agent fails during launch and its host exits before being
adopted, the session can temporarily (or while outcome persistence is unavailable) show an Error state that cannot be
stopped, deleted, or replaced because the supervisor omits the failed-run identifier from the uncommitted error
fallback. Details: In `crates/farhelm-supervisor/src/service/status.rs:277-293`, `session_status` computes `failed_run`
for a committed `LastOutcome::Error` by falling back to `ended_direct_attempt(entry)` whenever `direct` is
`Some(status)` with `status.host_missing() && status.core.is_none()`. In `entry_info`
(`crates/farhelm-supervisor/src/service/status.rs:609-617`), the uncommitted `entry.run.launch_error` fallback branch
sets `failed_run` using only `entry.direct.as_ref().and_then(|direct| direct.status().run_id())`, which returns `None`
when `status.link == Link::Gone` and `status.core.is_none()`. In
`crates/farhelm-supervisor/src/service/ticker.rs:1290-1356` (`observe_entries`), `entry.run.launch_error` is populated
when `observe_entry` (`crates/farhelm-supervisor/src/service/status.rs:750-870`) finds a launch sentinel for a
direct-agent entry with `TerminalEvidence::Absent` (`Link::Gone`, `core: None`) before `transition_many` commits, or
persistently when `!sup.may_record()` or `transition_many` fails. While `entry.run.launch_error` is the source of the
`Error` status, `entry_info` emits `SessionStatus::Error { detail, failed_run: None }`, which
`SessionInfo::failed_run_guard()` maps to `Some(FailedRun::Unknown)`. Any Stop, Delete, `DeleteSessionOrSeal`, or
Replace action built from that listing sends `failed_run = unknown` and is refused with
`Farhelm can't identify the failed agent run`. Fix: extract a shared helper for computing `failed_run` from
`(entry, direct.as_ref())` on a launch error (handling
`status.host_missing() && status.core.is_none() => ended_direct_attempt(entry)` as well as `status.run_id()`), and use
it in both `session_status` (lines 279-289) and `entry_info` (lines 610-616). Verify with a unit test in
`crates/farhelm-supervisor/src/service/status.rs` building a direct-agent `SessionEntry` with `Link::Gone`,
`core: None`, `outcome: Running`, and `entry.run.launch_error = Some(...)`, asserting
`entry_info(&entry).failed_run_guard()` returns `Some(FailedRun::Id(_))` matching the committed `LastOutcome::Error`
value.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `failed-run-sup/l1` (finding), group `failed-run-sup`, findings log line 10
