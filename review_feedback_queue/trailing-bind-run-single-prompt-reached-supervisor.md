# bind_run uses single-prompt reached_the_supervisor on replacement runs

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

After Restart replaces a direct-agent run while more than one prompt is still on its way, Farhelm can put an old-run
duplicate prompt back into the new run's editor as though it belonged to the same run, or falsely warn that an already
delivered prompt was never sent (borderline `high`/`other`).

## Details

Bucket: `high`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty (`high`/`other`): placed in `high` under the unattended bucketing rule because leaking an old-run
prompt into a replacement run's editor with a same-run note (violating `R-A70GF`) or falsely flagging delivered prompts
invites duplicate or wrong-run submission; `gui-direct-agent-view/f1` suggested `high` (borderline `high`/`other`) and
`gui-direct-agent-tests/f3` suggested `other` because the prompt requires user Enter and loses no persisted user work.
Related item: `trailing-replacement-run-drops-attachment-only-prompt.md` covers attachment-only (`""`) collisions and
blank `Unsent::Replaced` notes; this finding covers the multi-prompt `bind_run()` regression introduced in `#5607`.

### bind_run still assumes a single in-flight prompt after #5607 enabled multiple concurrent sends

Reviewer record `gui-direct-agent-view/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2030-2077`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `high` (uncertain between `high` and `other`)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:2048-2077`, `DirectAgentView::bind_run` settles stale in-flight
prompts against a replacement run's snapshot by calling `self.reached_the_supervisor(&in_flight.text)` (lines
2030-2033), which checks
`self.transcript.last_prompt() == Some(text) || self.transcript.held().iter().any(|held| held.text == text)`. Unlike
`settle_cut_off` (lines 1982-2026), which `#5607` updated to multiset matching over the newest `cut_off` transcript
prompts plus held prompts, `bind_run` still assumes at most one in-flight prompt.

Three concrete failures follow:

1. Duplicate in-flight prompts leak into the new run's editor (violates `R-A70GF`): if the user submits two identical
   prompts (`"go"`, `"go"`) on run 1, only one reaches run 1 before disconnect and Restart, and run 2's snapshot carries
   run 1's transcript ending in `"go"` plus `RESTART_SEPARATOR`, `bind_run` evaluates
   `reached_the_supervisor("go") == true` for both stale entries and keeps both in `self.in_flight` (`stale: true`) with
   no `Unsent::Replaced` note. Immediately afterward, `went_live()` (lines 2127-2128) calls `settle_stale()` ->
   `settle_cut_off()`, which consumes the single transcript match for the first entry, returns the second `"go"` as
   `unknown`, and calls `hand_back_all`, putting the old run's unsent prompt into the new run's editor with
   `UNSENT_TEXT` (or on a closed replacement run, mislabeling it `Unsent::Dropped` instead of `Unsent::Replaced`).
2. Multiple distinct delivered prompts produce a false `Replaced` warning: if the user submits `"a"` and `"b"` on run 1
   and both are delivered before Restart (so the carried transcript ends with `[..., "a", "b"]`),
   `reached_the_supervisor("a")` compares only against `last_prompt()` (`"b"`), returns `false`, and drops `"a"` with
   `Unsent::Replaced("a")` even though `"a"` was delivered.
3. New-run `held()` queue matched as old-run delivery: `reached_the_supervisor` checks `self.transcript.held()`, which
   on a replacement run contains only prompts queued for the new run (Restart starts with an empty queue per
   `R-ATSYP`/`R-ACCKR`). An old-run stale prompt matching text queued by another viewer on the new run is misclassified
   as delivered (or leaks into `settle_stale`).

Test gap (`gui-direct-agent-tests/f3`, log line 3):
`a_replacement_run_drops_a_cut_off_prompt_rather_than_putting_it_back` (`tests.rs:14530-14568`) and
`a_replacement_run_drops_prompts_on_their_way_with_a_note_even_without_a_separator` (`tests.rs:14478-14519`) only test
replacement snapshots with empty carried transcripts.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:1982-2077`, or add GPUI tests in
`crates/gui/farhelm-gui/src/direct_agent/tests.rs` sending two prompts (duplicate with one delivered, and distinct with
both delivered) before reconnecting to a replacement run snapshot carrying that transcript.

Fix: settle stale prompts in `bind_run()` with the same multiset logic as `settle_cut_off()` against the newest
`cut_off` transcript prompts only (not the new run's `held()` queue), handle `before_clear` entries via
`uncertain_before_clear`, consume all unmatched stale prompts into `Unsent::Replaced` so `settle_stale()` never sees
them, delete `reached_the_supervisor`, and add regression tests for both cases.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-view/f1` (finding), group `gui-direct-agent-view`, findings log line 1
- `gui-direct-agent-tests/f3` (finding, duplicate), group `gui-direct-agent-tests`, findings log line 3
