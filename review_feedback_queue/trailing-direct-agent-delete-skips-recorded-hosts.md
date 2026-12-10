# Delete preflight and consent guards skip recorded agent hosts, bypassing live-agent consent and destroying state before refusing

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

Guarded Delete (which promises not to kill a running agent without user consent) can kill a live directly integrated
agent left in a recorded agent host without consent. In addition, a Delete that must refuse because an agent-host launch
record is corrupt or belongs to another session first destroys the session's uploads, containers, processes, and shell
tabs before refusing.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### still_alive_for_delete checks only entry.direct and omits other-generation recorded agent hosts, letting guarded Delete kill a live leftover direct-agent host without consent

Reviewer record `g15/f12` (finding); location: crates/farhelm-supervisor/src/service/core.rs:14196-14231 (commit
e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest (destructive-consent bypass:
a guarded Delete whose confirmation assumes no live agent passes and kills a live leftover agent host from another
launch generation via `end_recorded_agent_hosts`, losing a live user-owned agent process beyond what the user agreed to;
overlaps with `g17`'s `session_hosts` finding) **Confidence**: confirmed **TLDR**: If a directly integrated session's
current run has exited, but an earlier failed Restart or unended previous run still has a live agent host recorded on
disk, deleting the session without force passes the liveness guard and kills that live agent host without asking for
consent. **Details**: In `crates/farhelm-supervisor/src/service/core.rs:14143-14155`, `still_alive_for_delete` documents
its destructive-consent invariant:

> "The session's recorded terminal hosts that no runtime here holds count too, since Delete ends them (`session_hosts`),
> so every guarded delete settles them once the recorded terminal's own probe has not already refused: an agent host of
> any launch generation still running its program is a live agent (a leftover of an earlier generation included, which a
> delete whose confirmation said the agent had ended must not kill)..."

For a directly integrated session, `still_alive_for_delete` (`core.rs:14196-14225`) checks ONLY `entry.direct` (the
currently held runtime's `direct_agent_running(&direct.status())`), and then delegates recorded launch records to
`self.session_hosts(&entry.info.id, entry.terminal.as_ref(), ...)`. However, `session_hosts`
(`service/session_hosts.rs`, reviewed by `g17`) skips every `is_agent_launch_record` file. Therefore, if a direct-agent
session has:

1. a live (or unreadable) agent host recorded in `<state>/launch/<id>.<other_gen>.host` (for example after an earlier
   Restart whose `end_agent_host(old)` failed at `direct_agents.rs:1981` or a failed Restart whose host was left on
   disk), and
2. its current `entry.direct` reports exited (`direct_agent_running == Some(false)`), then `still_alive_for_delete`
   returns `Ok((None, Some(hosts)))` under `DeleteGuard::AgentEnded` or `DeleteGuard::NothingAlive`, and Delete teardown
   proceeds to call `end_recorded_agent_hosts(&id)` (`direct_agents.rs:1421`), shutting down that live/unreadable agent
   host without user consent (violating `CONTRACT/destructive-consent.md` and `service/core.rs:14143-14155`).

Fix: Extend `still_alive_for_delete` (and/or `session_hosts`) to inspect every agent launch record of `entry.info.id`
not matching `entry.direct`'s socket: fence its starter, probe its agent host, and refuse guarded Delete if any other
generation's agent host is running or unreadable. **possible_cover**: none (coordinates/overlaps with `g17`'s
`session_hosts` finding) **proposed_drop**: none

### Delete preflight and consent guards skip agent-host launch records, bypassing live-agent consent and destroying state before refusing corrupt or foreign records

Reviewer record `g17/f2` (finding); location: crates/farhelm-supervisor/src/service/session_hosts.rs:263 (commit
e527fe255).

**Turn 2 synthesis confirmation**: Re-verified all premises, line numbers, and spec rules end-to-end; bucket remains
`highest` and confidence remains `confirmed`.

**No spec rule accepts either gap**:

- `CONTRACT/destructive-consent.md` R-MSEN9 and R-9BG71 strictly require Delete carrying `NothingAlive` or `AgentEnded`
  to refuse if the agent is running, with no exception for recorded or prior-generation agent hosts.
- `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-PEZB3, R-EEMBV, R-M9NRD, and R-MARCS require settling
  unheld launch records before teardown, counting every recorded host of the session (of whatever launch generation) in
  Delete's guard, and refusing before touching anything on a corrupt record or foreign-tagged socket. R-M9NRD (updated
  in this commit) explicitly includes `farhelm launch agent-host 1`.
- `CONTRACT/sessions-delete.md` R-1N89H / R-QV14R (partial progress without rollback) govern mid-teardown failures after
  preflight has succeeded; they do not relax preflight refusal (R-EEMBV "refuse and touch nothing", R-M9NRD, R-MARCS) or
  consent guards (R-9BG71, R-PEZB3).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest **Confidence**: confirmed
**TLDR**: Guarded Delete (which promises not to kill a running agent without user consent) can kill a live directly
integrated agent left in a recorded agent host without consent, and a Delete that must refuse on a corrupted or
foreign-tagged agent-host launch record destroys the session's uploads, containers, processes, and tab terminals before
refusing. **Details**: In `crates/farhelm-supervisor/src/service/session_hosts.rs:259-265`, `Supervisor::session_hosts`
skips every launch record whose first line matches `farhelm launch agent-host 1` (`is_agent_launch_record` in
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:177-181`, header-only check):

1. **Destructive-consent guard bypass (`highest`, kills user processes without consent)**:
   `Supervisor::still_alive_for_delete` (`crates/farhelm-supervisor/src/service/core.rs:14162-14256`) checks only the
   current `entry.direct` runtime (lines 14196-14216) and relies on `self.session_hosts(...)` (lines 14217-14231) to
   settle and inspect all unheld launch records. If a failed direct Restart left a live agent host in generation G+1's
   launch record while generation G exited (or `entry.direct == None` with a non-`Launching` outcome while a recorded
   agent host still runs), `still_alive_for_delete` allows `DeleteGuard::NothingAlive` / `DeleteGuard::AgentEnded`, and
   `finish_teardown_steps` (`crates/farhelm-supervisor/src/service/teardown.rs:606`) calls `end_recorded_agent_hosts`
   (`direct_agents.rs:1421-1442`), sending `Shutdown` to the live agent host without consent. An unreadable/wedged
   recorded agent host is likewise never flagged as untold to a guarded Delete.
2. **Destructive teardown before preflight refusal (violates R-EEMBV, R-M9NRD, R-MARCS)**: `prepare_teardown`
   (`teardown.rs:356`) calls `session_hosts`, which skips agent records. A malformed agent launch record (valid header
   line, corrupt body), an unfenceable starter, or a recorded socket serving another session's host is not discovered
   until `end_recorded_agent_hosts` runs at `teardown.rs:606` — AFTER `abort_session_uploads` (line 544),
   `container.revoke()/remove()` (lines 554-555), `reap_process_tree` (line 563), `hosts.end` (line 591), and
   `direct.close()` (line 602) have already destroyed live session state.

Fix: Settle and inspect unheld agent-host launch records during `session_hosts` (decoding the record, fencing its
starter, connecting with `Info`, verifying the tag belongs to `session_id`, checking `info.child` for liveness/untold
status for `still_alive_for_delete`, and keeping the settled hosts/connections for `finish_teardown_steps` to shut down
after the sweep). **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f12` (finding, duplicate), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 18
- `g17/f2` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 15
