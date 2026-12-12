# The new Ready ordering rationale assumes only between-turn sends

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

The explanation for when to show Ready still assumes every prompt waits for the previous turn to finish.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r17`, log line 34, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:985-995`

TLDR A maintainer following the startup guidance could wrongly assume that a running launch turn protects the next
queued prompt from going out immediately.

Details: crates/farhelm-supervisor/src/direct_agent/runtime.rs:985-995 says the desktop sends waiting work “unless it
knows of a running turn” and that an early send “would only wait behind that turn here”. But
crates/gui/farhelm-gui/src/direct_agent/view.rs:1314-1323,1352-1357 admits it even with a running turn when
mid_turn_prompts and no ask, as :49-54 explains, and crates/farhelm-supervisor/src/direct_agent/acp.rs:1530-1556 sends
it unless cancelling or awaiting approval. Tip runtime.rs:1067-1069 still states the other module's gate
unconditionally. Per .agents/spec-compliance-review.md “Comment scope” explain the local sequencing obligation
(R-ZE9PQ), citing R-89Q4W and R-S4ME6 for viewer behavior instead.

Check both metadata modes.

Bucket other, confirmed comment defect by source only, no separate runtime failure.

possible_cover: correct for between-turn agents alone. proposed_drop false.
