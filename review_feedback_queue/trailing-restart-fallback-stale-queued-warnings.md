# Restart fallback to decision-time carry uses stale queued-prompt warnings instead of close-time queue

Reviewed commit: fd420b4433d26e7b688db05d842c1979532731c4

## TLDR

If a `/clear` finishes in a direct-agent session during Restart's pre-stop settle window before Farhelm records the new
conversation, the restarted session's dropped-prompt warnings reflect what was queued before the settle rather than what
was actually held when the old agent stopped: prompts queued in the new conversation can drop silently, while prompts
already sent, retracted, or discarded before close can still be warned as undelivered.

## Details

Bucket: `other`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### restart_direct_agent's .unwrap_or(decided) fallback drops close-time old.carried_run().queued

Reviewer record `supervisor-queue-proto-core/f3` (finding, log line 6) and `supervisor-queue-unit-tests/f1` (finding,
log line 1); location: `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3297-3306`.

- Reviewed commit: `fd420b4433d26e7b688db05d842c1979532731c4` (introduced in `e763e73314dfed3b34be1545661db6afd67e1127`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3188-3193`, `restart_direct_agent` computes
`decided = restart_carry(old.as_ref().map(DirectAgentHandle::carried_run), named_given, &conversation, recordable)?` at
decision time. `restart_carry` (lines 812-858) bundles both the tidied transcript + `RESTART_SEPARATOR` and one
`A queued prompt was not delivered (...): the agent was restarted` warning per prompt in `run.queued` (lines 850-856).

While `settle_earlier_agent_hosts` awaits (`direct_agents.rs:3231-3234`), the old runtime stays open and accepts input
(`direct_agents.rs:3256-3259`). If a `/clear` finishes opening a new conversation `C2` (so `clear_holds_prompts` is
false and `old.close_if(...)` succeeds under `stop_if_running` or a waiting permission request) and prompts are queued
on `C2` (or decision-time queued prompts in `C1` were already sent, retracted, or discarded) before the capture ticker
commits `C2`, then at lines 3297-3306 `restart_carry(Some(old.carried_run()), ...)` returns `Err(Conflict)` because
`C2 != C1`. The `.unwrap_or(decided)` fallback discards `old.carried_run().queued` completely and carries `decided`'s
decision-time warnings into the new run. Note that `R-BQ832` (`direct_agent/INTERNALS.md:215-221, 279-281`) specifies
decision-time fallback only for the transcript, not for queued-prompt warnings; dropping close-time held prompts without
warning violates `R-ATSYP` and `R-ACCKR`.

Test gap (`supervisor-queue-unit-tests/f1`): `a_restart_names_each_prompt_its_run_still_held`
(`crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:1869-1950`) only unit-tests `restart_carry` in
isolation and does not cover this decision-vs-close fallback path.

How to verify: inspect `crates/farhelm-supervisor/src/service/core/direct_agents.rs:812-858, 3188-3193, 3277-3306` and
`crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:1869-1950`.

Fix: separate carried-transcript selection from dropped-queue warnings — select the transcript + separator from
close-time `old.carried_run()` with fallback to `decided`'s transcript on conversation change, and always append
non-delivery warnings from close-time `old.carried_run().queued` — and add a regression test for the fallback path.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `supervisor-queue-proto-core/f3` (finding), group `supervisor-queue-proto-core`, findings log line 6
- `supervisor-queue-unit-tests/f1` (finding, duplicate), group `supervisor-queue-unit-tests`, findings log line 1
