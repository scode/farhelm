# bind_run silently clears a cut-off retraction on a replacement run

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

If you press Escape to take back a queued prompt, the host removes it from the queue, the connection drops before the
confirmation reaches the desktop app, and the agent restarts before reconnect, the retracted prompt disappears with no
note, no editor restore, and no prompt-history entry.

## Details

Bucket: `highest` (raised from `other` 2026-12-23; see the last section). From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### DirectAgentView::bind_run unconditionally sets self.retracting = None on replacement runs

Reviewer record `gui-direct-agent-tests/f5` (finding, log line 5), corroborated by `gui-direct-agent-view` Turn 2
synthesis; location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:2059`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:2059`, when a reattach snapshot names a replacement run
(`same == false`), `DirectAgentView::bind_run` unconditionally clears `self.retracting = None;` before `settle_stale()`
runs. The comment at `view.rs:2045-2046` assumes the old run still held the prompt so Restart will name it in the new
run's transcript (`R-ACCKR`).

However, if `RetractQueued { id }` reached the supervisor and removed the prompt from run 1's queue before the stream
dropped (losing only the `QueueUpdated { retracted: Some(id) }` confirmation), run 1 no longer held that prompt when
Restart occurred, so the supervisor emits no dropped-prompt warning in run 2's transcript. Because `bind_run()` discards
`self.retracting` without naming it (`Unsent::Replaced` or `Unsent::Named`) or pushing it to `self.cleared`, the
retracted prompt vanishes from the editor, prompt history, transcript, and notes alike. There is also no test in
`crates/gui/farhelm-gui/src/direct_agent/tests.rs` covering a cut-off retraction meeting a replacement run's snapshot.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:2045-2065`, or add a GPUI test with a pending
`self.retracting` that reconnects to a replacement run's snapshot carrying no Restart warning for that prompt.

Fix: when `bind_run()` discards a stale `retracting` prompt that is not present in the replacement snapshot's transcript
(or already named by a Restart warning), preserve it in `self.cleared` and/or name it via `Unsent::Replaced`, and add a
regression test in `direct_agent/tests.rs`.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-tests/f5` (finding), group `gui-direct-agent-tests`, findings log line 5

### Extended by the trailing review through e734645f

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only; line numbers are at `e734645f07093eba5de0e895f525f62ace42e65b`.

Reviewer records `gui-prompts/l1` and `prompt-ids/f2`: still present, now at `direct_agent/view.rs:3048`, and it doesn't
need a dropped connection. The supervisor takes the prompt off the queue at once but withholds the confirmation until a
checkpoint holds it (`direct_agent/runtime.rs:3527`). `restart_may_close` (`service/core/direct_agents.rs:983`) does not
consider an unsaved removal, so a Restart in that window closes the run and the confirmation is never sent.
`carried_run` (`runtime.rs:2321`) no longer has the prompt, so no warning names it. `retire` has the same effect when
the host goes away.

c7807bec1 (#6028) now sends every other cut-off prompt to the prompt history and counts it, but left this one out,
although the take-back now carries the prompt ID that would settle it. The comment that "the supervisor names" what the
run held is untrue here. `R-A70GF` is silent on a pending take-back, and `R-ACCKR` covers only prompts the run still
holds.

Fix: in `bind_run`, unless `has_prompt` finds the take-back's ID, push its text to `cleared` and name or count it in the
note. Naming a prompt the supervisor also names is harmless.

Moved from `other` to `highest`. The bucket rests on a submitted prompt's text being lost with no copy. If the exemption
for something the user can recreate in a moment covers prompts, it is `high`. One reviewer suggested each of those, and
an independent check found it ambiguous, so the higher bucket is recorded.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-view-1/f2`, `gui-direct-tests-1/f2`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`. Source and contract analysis only; line
numbers are at that commit.

Still present, now at `direct_agent/view.rs:3345`. New points:

- This window's own Restart is enough. `restart::begin` (`crates/gui/farhelm-gui/src/session_list/restart.rs:439-453`)
  looks at the row's offer and status and at Skip session confirmations, never at the pane's unsettled work, and the
  header calls it directly (`session_pane/header.rs:763`). Its question for a working agent (`restart.rs:399-400`) does
  not mention a prompt being taken back.
- A snapshot whose run is `Unknown` also counts as a replacement (`view.rs:3338-3344`), so the prompt is lost there too
  if the host had taken it back.
- `R-DBDAA` says that a cut-off take-back found neither held nor in the transcript comes back or "is named", with no
  exception for a replacement run. `settle_stale` does that for the same run and for a closed one.
- The recovery warning about unsaved take-backs (`runtime.rs:1611-1621`) is for a rebuild of the same run and names no
  prompt.

Tests: `a_replacement_run_accounts_for_each_cut_off_prompt_by_id` (`tests.rs:2608-2838`) presses Escape only after the
replacement. `a_restart_names_each_prompt_its_run_still_held`
(`crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:2026`) builds its `CarriedRun` by hand and has no
take-back.
