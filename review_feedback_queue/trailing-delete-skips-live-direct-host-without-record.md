# Delete skips ending entry.direct's live agent host when no .host launch record matches its socket

Reviewed commit: 8e297b47d091906abde5d6d41fa7dd72f0deda7b

## TLDR

If a directly integrated agent session has a live runtime holding its agent host (for example after reload from the
session row's `terminal_address`) while its `.host` launch record file is missing, Delete closes the runtime and removes
the session without ever shutting down or signalling that live agent host, leaving the host process orphaned.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Delete skips ending entry.direct's live agent host when no .host launch record matches its socket

Reviewer record `direct-agent-delete-and-reclaim/f2` (finding, log line 11); location:
`crates/farhelm-supervisor/src/service/session_hosts.rs:471`.

Reviewed commit: 8e297b47d091906abde5d6d41fa7dd72f0deda7b (still present at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none

TLDR: If a directly integrated agent session has a live runtime holding its agent host (for example after reload from
the session row's `terminal_address`) while its `.host` launch record file is missing, Delete closes the runtime and
removes the session without ever shutting down or signalling that live agent host, leaving the host process orphaned.

Details:

- In `crates/farhelm-supervisor/src/service/session_hosts.rs:412-508`, `Supervisor::session_hosts` builds
  `agent_hosts: Vec<RecordedAgentHost>` exclusively by iterating `agent_records` discovered from `<state>/launch/`
  (`self.launch_records_of(session_id)`). `RecordedAgentHost::Held { socket, adopted }` is only pushed when a `.host`
  file in `agent_records` matches `runtime_socket` (`settle_agent_record` at `session_hosts.rs:573-577`).
- In `crates/farhelm-supervisor/src/service/teardown.rs:665-671`, teardown closes `entry.direct` and calls
  `agent_hosts.end(self, self.timeouts.delete_host_end, unguarded)`. Unlike `SessionHosts::end` for terminal hosts
  (`session_hosts.rs:1126-1133`, which always ends `entry.terminal` directly regardless of whether a `.host` launch
  record exists, and even settles an unrecorded placeholder at lines 432-438), `SessionAgentHosts::end` does not receive
  `entry.direct` and does nothing if `agent_hosts` lacks a `Held` entry for `direct.socket()`.
- Concrete route in shipped code: Reload (`core.rs`) opens `entry.direct` from `row.terminal_address` in SQLite without
  requiring `<state>/launch/<id>.<gen>.host` to exist. If that `.host` file is missing (e.g., deleted externally or
  after restoring `supervisor.db` without `<state>/launch/`), `entry.direct` is live and connected, `session_hosts`
  produces `agent_hosts = []`, `teardown.rs:666` closes `entry.direct`, `agent_hosts.end` returns `Ok(())`, and Delete
  removes the session row while `direct.socket()`'s agent host remains running (its child is swept by
  `direct.pinned_child_root()` at `teardown.rs:454-462`, but the agent host process itself and its socket stay alive
  until a later startup reclaim).
- Why it is wrong: `R-QNMRT` (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:155`) states 'Delete acts on the
  agent's host when its runtime holds one, the session's tab runtimes, and the session's launch records', and `R-FYA95`
  states 'Once the runtime has closed Delete connects to that host, checks that its tag names this session, and ends it
  over that connection'. Even commit `8e297b47`'s own tests
  (`an_unconditional_delete_signals_its_runtimes_stopped_agent_host` at `direct_agents.rs:6475`) had to manually plant a
  `.host` launch record just so Delete would end `entry.direct`'s host.
- Caveats: Pre-existing before `#5548`, though `#5548` directly modified `session_hosts.rs:471-508` and
  `teardown.rs:665-671` to wire `direct.adopted_process()` through `RecordedAgentHost::Held`. In normal operation a
  `.host` launch record is written before host spawn and kept until host end, so this requires the `.host` file to be
  missing while `row.terminal_address` / `entry.direct` is present. `R-75GZX` accepts 'a host the session does not
  record (a record deleted by hand) is not found by Delete', but here the session actively holds `entry.direct` in
  memory (analogous to `entry.terminal`, which Delete always ends).
- How to verify: Run `an_unconditional_delete_signals_its_runtimes_stopped_agent_host` without the
  `write_agent_launch_record(...)` call — Delete returns `SessionDeleted` while the agent host process still runs.
- Fix: In `Supervisor::session_hosts`, if `direct` is `Some(direct)` and no entry in `agent_hosts` is
  `RecordedAgentHost::Held` for `direct.socket()`, push
  `RecordedAgentHost::Held { socket: direct.socket().to_path_buf(), adopted }` (still checking
  `check_agent_socket(direct.socket())` before teardown per R-9K9QQ).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-delete-and-reclaim/f2` (finding), group `direct-agent-delete-and-reclaim`, findings log line 11
