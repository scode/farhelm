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

## Follow-up through f677bd92

Completing a clear can start held work during Restart without another user action.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### Restart can kill a turn started by finishing /clear without consent

Reviewer `restore/r2`, log line 49, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1731-1767`

TLDR Restart while /clear is applying settings can stop a newly started turn and its processes without the warning about
stopping work.

Details in crates/farhelm-supervisor/src/ at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 (line references). Once
the clear has a new ID and waits for settings, direct_agent/acp.rs:2491-2497 maps Clearing to Ready, no turn. A viewer
prompt waits at 2260-2288. service/core.rs:12940-12946 captures the new ID. service/core/direct_agents.rs:1733-1748
checks consent while idle (service/core.rs:3879-3892), then awaits directory and store operations. During those waits
the independent runtime can finish configuration and start the held prompt
(direct_agent/acp.rs:1055-1073,1640-1646,1592-1608). Even if work is now running, direct_agent/runtime.rs:1861-1874
samples only conversation, replay and transcript. service/core/direct_agents.rs:1756-1769 accepts the unchanged ID and
closes the runtime. At 1825-1831 it sweeps the process tree. Refuse an unconfirmed restart if work began, checking under
the same lock as retiring the old core.

Check by inspection of the case where the final setting reply releases the queue between consent check and carry.

Bucket highest, established process loss route; source confirmed, not observed. Caveat R-BPTZ2
CONTRACT/sessions-restart.md:322-325 may cover resuming a previous conversation when an ID changes after the sample, but
here the ID stays the same and work starts.

R-9BG71 CONTRACT/destructive-consent.md:84-96 requires refusal “at the moment it acts” and R-2AHS7
CONTRACT/sessions-restart.md:39-40 says an agent that began working after an unconfirmed click is refused.

possible_cover none for work started. proposed_drop false. Prior restart logic also sampled early but clear introduces
the automatic idle-to-working path. At the reviewed commit compare
service/core/direct_agents.rs:1731-1746,1754-1767,1823-1829 with direct_agent/runtime.rs:1640-1653 and
direct_agent/acp.rs:1269-1288,2074-2100,2301-2307,995-996,1451-1476. The last setting response releases work
independently of restart. crates/farhelm/tests/e2e/direct_agents.rs:1289-1295 at tip always requests consent to stop
work, so the new e2e path cannot check this case. Synthesis: separate from clear/l17 at tip. The new conversation is
already captured at consent check. The final setting reply can release a held turn before carried_run itself.
service/core/direct_agents.rs:389-409 compares identity, and :1835-1848 fences the captured ID and ownership, neither
tests the turn. No late change of ID, journal loss, stale status publication or restart during detachment required. Keep
highest, proposed_drop false. Additional consent check at tip: GUI session_list/restart.rs:331-340,411-415 only grants
skipped consent for Running.

R-ZHVGQ CONTRACT/sessions-restart.md:217-219 explicitly tolerates “harnesses with weak activity detection” to avoid
habituation. This case needs no weak detection. A completed setting and dequeued turn produce a definite Running status
at runtime.rs:1522-1527 before the old process is stopped. The only reading was earlier. proposed_drop false.
