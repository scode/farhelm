# Direct-agent Restart closes the runtime early and skips re-checking working-agent consent after settle

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

When restarting a directly integrated agent, Farhelm checks working-agent consent early, then awaits filesystem and
database work while viewers can still submit prompts, detaches viewers and closes the runtime before settling earlier
launch records, and never re-checks whether the agent started working before killing its process tree. An agent that
began working in the meantime can be stopped without consent, and a Restart refused during settle still disrupts
viewers. Bucket uncertain between `highest` and `high`.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### restart_direct_session closes old runtime before settle_earlier_agent_hosts and omits the post-settle working-agent consent recheck (R-BB0YW / R-2AHS7)

Reviewer record `g16/f3` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1632-1725
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest (uncertain between high and
highest: killing a working agent and its process tree without user consent destroys in-flight agent/subprocess work,
though Restart resumes the conversation; recording `highest` per unattended priority-bucket guidance) **Confidence**:
confirmed **TLDR**: When restarting a directly integrated agent, Farhelm checks working-agent consent early, then awaits
filesystem/DB work while viewers can still submit prompts, then detaches viewers and closes the runtime _before_
settling earlier launch records, and never re-checks whether the agent started working before killing its process tree.
An agent that began working in the meantime can be stopped without consent, and a Restart refused during settle still
disrupts viewers and forces runtime re-adoption. **Details**:

- Revision note (Turn 2): verified exact shipped-code interleaving including `direct_stream::route_input` lock
  independence.
- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1632-1725` (`restart_direct_session`):
  1. Line 1633 checks `super::refuse_unconsented_stop(running, stop_if_running, entry)?` using `old_status` sampled at
     line 1614.
  2. Lines 1634-1650 await `ensure_cwd_usable`, `ensure_cwd_identity`, and `store.session_token`. Throughout these
     awaits, viewers remain attached and `service/direct_stream.rs:230-258` (`route_input`) holds only `sup.attachments`
     (not `lifecycle_locks`), so a viewer `DirectAgentInput::SendPrompt` delivered to `old.input(...)` transitions the
     agent from `Idle` to `Running` and checkpoints/sends the prompt to the agent.
  3. Lines 1662-1665 immediately call `self.detach_for_restart(&id).await` and `old.close()` — _before_
     `settle_earlier_agent_hosts` runs.
  4. Lines 1692-1715 call `self.settle_earlier_agent_hosts(...)`, which performs blocking network/process work (fencing
     starters up to 5s + verified signal graces up to 30s, connecting to and shutting down earlier hosts).
  5. Line 1720 calls `self.sweep_before_direct_restart(entry, &earlier).await` without repeating
     `refuse_unconsented_stop` (and cannot repeat it because `old` was already closed at line 1664).
- This violates `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-BB0YW ("Beyond R-2AHS7, Restart
  repeats the consent check right before the stop, after that settle; an agent that started working meanwhile refuses
  the Restart") and `CONTRACT/sessions-restart.md`, R-2AHS7 ("The supervisor applies the same working rule from its own
  reading at the moment of the restart, so an agent that began working after an unconfirmed click is refused, not
  stopped").
- Additionally, whenever `settle_earlier_agent_hosts` refuses the Restart, viewers were already detached with "session
  restarted" and `old` was already closed, forcing `reopen_previous_runtime` to re-adopt the host from scratch.
- How to verify: compare `restart_direct_session` (`direct_agents.rs:1632-1725`) against the terminal Restart flow
  (`service/core.rs` + `host_restart.rs:18-32`), which settles outstanding launches first, repeats
  `refuse_unconsented_stop`, and only detaches/stops after both pass.
- Fix: run `settle_earlier_agent_hosts` _before_ `detach_for_restart` and `old.close()` (safe because
  `settle_recorded_agent_host` skips sockets held on `self.sessions`), then re-read `old.status()` and repeat
  `direct_restart_may_stop` + `refuse_unconsented_stop`, then capture `carried = old.transcript()`, detach viewers,
  close `old`, and sweep. **possible_cover**: none **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules because killing a working agent and its subprocesses
without consent can lose in-flight work; triage can lower to `high` because Restart resumes the conversation.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f3` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 17
