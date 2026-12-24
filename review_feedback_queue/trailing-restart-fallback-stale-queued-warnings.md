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

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-1/f1`. Bucket raised from `other` to `high`: A submitted prompt
disappears and nothing says so, which the queue put in `high` for trailing-reopened-runtime-lost-prompt-unwarned.md. The
existing file is in `other`, and the window is narrow, so triage may keep `other`.

Still present at `4e37eb7dfda23b360aa77897bab84c00336c7631` (from reading the source): the decision is at
`service/core/direct_agents.rs:3373-3378`, the fallback at 3490-3501, and `restart_carry` returns Err (869-900) before
it reaches the queue (908-914).

The window is narrower than "before the capture ticker commits" suggests. The ticker records a direct agent's reported
conversation every 2 s (`service/ticker.rs:200`) and takes no lifecycle claim (`direct_agents.rs:3049-3085`), so it also
runs during a Restart. Once it has recorded the new conversation, `begin_relaunch_named` answers OfferChanged and
nothing is relaunched (3578-3586), as R-BPTZ2 describes. So the clear must finish, and the prompts be queued, after the
last tick before the generation is claimed, or the commit must fail or be refused.

R-BQ832 lets the transcript come "from the decision if not from the close" and says nothing of the queue. For its one
exception it still requires "a warning for each prompt it still held".

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-3/l4`.

A sequence that reaches it: a /clear is in flight and holds no prompt, so the decision passes in conversation s1 with an
empty queue. While `settle_earlier_agent_hosts` runs, the user sends two prompts. The clear finishes in s2, the first
prompt goes to the agent, and the second waits behind it. The close is allowed because no clear holds prompts any more,
and either the first prompt made the agent Waiting on a permission request, which Restart stops unasked (R-ZHVGQ), or
consent to stop was sent. The fallback then takes the empty decision-time queue, and the second prompt goes unnamed.

Limits: the settle takes noticeable time only when an earlier launch record is still to be settled, for example after a
failed Restart. The consent route exists for a caller that sends the flag up front, such as the CLI
(`crates/farhelm/src/main.rs:770-781`). It was not established through the app's own dialog, which asks only for a
session shown as working.

Nearest tests: `a_restart_refuses_when_a_clear_finishing_while_it_settles_sets_the_agent_working` uses one prompt, no
consent and an agent that answers the clear with the same conversation.
`a_restarts_carried_transcript_matches_what_it_resumes` checks the refusal with an empty queue only. A test would use
the settle seam with an agent that opens s2, a first prompt that asks permission and a second one queued.
