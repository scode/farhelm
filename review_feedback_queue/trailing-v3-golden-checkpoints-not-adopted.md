# Format 3 golden blobs for /clear and Restart are never adopted by a runtime, leaving R-AE47K unsatisfied for the current format

Reviewed commit: 5654b9b1d5153133f7f7b542530689da2119efd5

## TLDR

The test suite does not adopt four of the six current-format (v3) golden checkpoints (including both in-flight /clear
checkpoints and both Restart checkpoints) through a real direct-agent runtime, leaving regressions in adopting the
current checkpoint format uncovered.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Format 3 golden blobs for /clear and Restart are never adopted by a runtime, leaving R-AE47K unsatisfied for the current format

Reviewer record `direct-agent-test-gaps/c2` (finding, log line 8); location:
`crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:5592`.

Reviewed commit: 5654b9b1d5153133f7f7b542530689da2119efd5 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The test suite does not adopt four of the six current-format (v3) golden checkpoints
(including both in-flight /clear checkpoints and both Restart checkpoints) through a real direct-agent runtime, leaving
regressions in adopting the current checkpoint format uncovered. Details: Revised from Turn 1 candidate after checking
git history: `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/` was added in commit e51fdf7e1
(#5354) with all six golden blobs (`initial`, `restart-carried`, `mid-turn`, `restart-plan`, `clear-opening`,
`clear-configuring`) before commit 5654b9b1d5153133f7f7b542530689da2119efd5 (#5589). Under
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:370-371` (R-AE47K), "The golden blobs are adopted by a real
runtime against a real host, not only decoded, and are never regenerated: a new format adds its own beside them." Commit
5654b9b1 extracted reusable adoption helpers (`adopts_golden_initial`, `adopts_golden_restart_carried`,
`adopts_golden_mid_turn`, `adopts_golden_restart_plan`), added the section banner at
`crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:5251-5258` stating "Each format's golden blobs are adopted
by a real runtime against a real agent host", and refactored `format_three_golden_checkpoints_are_adopted` at
`runtime/tests.rs:5592-5632` to call `golden_blob(3, name)`, yet left `format_three_golden_checkpoints_are_adopted`
adopting only `v3/initial.blob` and `v3/mid-turn.blob`. The other four v3 blobs (`restart-carried`, `restart-plan`,
`clear-opening`, `clear-configuring`) are only decoded by `checkpoint/tests.rs:574-595`, never adopted by a real runtime
against a real host, even though format 3 is the format this build writes. Fix: in
`format_three_golden_checkpoints_are_adopted`, adopt `v3/restart-carried.blob`, `v3/restart-plan.blob`,
`v3/clear-opening.blob`, and `v3/clear-configuring.blob` (sharing the `adopts_golden_*` and clear-adoption helpers with
`format_two_golden_checkpoints_are_adopted`, while keeping the minted stream-ID assertions on `v3/mid-turn.blob`), and
update the section comment at lines 5251-5258 to reflect all three formats.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-test-gaps/c2` (finding), group `direct-agent-test-gaps`, findings log line 8
