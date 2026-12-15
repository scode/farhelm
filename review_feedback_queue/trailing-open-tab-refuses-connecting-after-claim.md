# open_tab can immediately refuse a connecting direct-agent runtime without waiting when a Restart or reconnect switches the runtime after the pre-claim wait

Reviewed commit: 2b69616e7f64084a916a3db81ea6b19055e94518

## TLDR

Opening a shell tab on a directly integrated agent session while a Restart is running (or right as the runtime begins a
reconnect) can fail immediately with "agent host cannot be read (Farhelm is still connecting to it; try again shortly)"
instead of waiting up to the connection deadline as promised.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### open_tab can immediately refuse a connecting direct-agent runtime without waiting when a Restart or reconnect switches the runtime after the pre-claim wait

Reviewer record `direct-agent-stop-and-restart/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/service/core.rs:15326-15407`.

Reviewed commit: 2b69616e7f64084a916a3db81ea6b19055e94518 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: Opening a shell tab on a directly integrated agent session while a Restart is running
(or right as the runtime begins a reconnect) can fail immediately with "agent host cannot be read (Farhelm is still
connecting to it; try again shortly)" instead of waiting up to the connection deadline as promised. Details: In
`Supervisor::open_tab` (`crates/farhelm-supervisor/src/service/core.rs:15326-15342`), the wait for a `Link::Connecting`
direct-agent runtime runs once BEFORE acquiring `self.lifecycle_locks.claim(session_id)`, on whatever `entry.direct` is
in `self.sessions` at entry. After taking the lifecycle claim, `open_tab` reloads `entry` (`:15349`) and checks
`direct.status().link` (`:15400-15407`), immediately returning `ErrorKind::Conflict` if the link is `Link::Connecting`.

Two concrete routes in shipped code bypass the wait completely:

1. Concurrent Restart: while `restart_direct_session` holds the session's lifecycle claim, `open_tab` reads the old
   `entry.direct` (either `Connected`, `Closed`, or `None` if restarting an interrupted/gone session). The pre-claim
   wait returns immediately (0 ms) because the old handle is not `Link::Connecting`. `open_tab` then blocks on
   `self.lifecycle_locks.claim(session_id)`. When `Restart` finishes — publishing a brand-new `DirectAgentHandle`
   started asynchronously via `DirectAgentHandle::start` in `Link::Connecting`
   (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2404-2423`) — and releases the claim (especially quickly when
   restarting a session with no old host, or after `reopen_previous_runtime` / `publish_ambiguous_direct_restart`),
   `open_tab` acquires the claim, loads the new entry, sees `Link::Connecting`, and immediately refuses without waiting
   at all.
2. Reconnect transition: if the runtime was `Link::Unavailable` during the pre-claim read (`wait_for` returns
   immediately), and before `open_tab` acquires the claim `run()` connects and calls
   `set_link(&shared, Link::Connecting)` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2996`) while `serve()`
   adopts the host, `open_tab` again sees `Link::Connecting` under the claim and immediately refuses.

This violates `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` R-HHQBD ("A direct agent's runtime
still connecting is waited for, up to one connection attempt's deadline, then refuses as unreadable").

How to verify: hold `lifecycle_locks.claim("s1")`, spawn `sup.open_tab("s1")` while `s1` holds a `Connected` or `None`
runtime, replace `s1` with a `Link::Connecting` runtime, release the claim, and then transition that new runtime to
`Connected` after ~50 ms; `open_tab` currently fails immediately with `still connecting` instead of waiting up to
`tab_open_connect_wait`.

Fix: bound `open_tab` with a single deadline `Instant::now() + self.timeouts.tab_open_connect_wait`. If, after taking
the lifecycle claim, `entry.direct` is `Some(direct)` with `Link::Connecting` and time remains before the deadline, drop
the lifecycle claim, await `direct`'s watch until `!Connecting` or the remaining deadline, and re-acquire the claim to
re-check (refusing only once the deadline has elapsed).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-stop-and-restart/f1` (finding), group `direct-agent-stop-and-restart`, findings log line 1
