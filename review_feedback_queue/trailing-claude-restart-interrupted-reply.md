# Restart can leave an interrupted Claude reply looking complete above the separator

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Restarting a captured Claude session during a later answer can leave the unfinished text in the conversation without any
indication that it was cut short.

## Details

Review report adapter-2/l7 on 181c18e1fa24a35425e53e3208daa1de0a754f12 enabled live Claude Restart with the preview
handling from 288c654926840e7d113f99730b0bad5c0d61d2aa.

Pass 4 clarifies when this became user-visible. The later launch commit added Claude resume preflight and the
Claude-specific close check in service/core/direct_agents.rs. Confirmed the lead by tracing the live, consented Restart
with an unchanged conversation and a visible preview awaiting completion. Paths under crates/farhelm-supervisor/src/.
direct_agent/CONTRACT.md:3120-3123 (R-ZE9PQ) requires marking interrupted or incomplete previews.
direct_agent/claude/replies.rs:128-139 issues that warning on ordinary exit via direct_agent/claude/runtime.rs:130-150.
But service/core/direct_agents.rs:4741-4769 closes and copies before stopping. direct_agent/runtime.rs:5867-5888 marks
closed without ending the driver, and 6060-6065,3834-3846,3876-3905 copy existing history and settle prompts without
consulting pending previews. service/core/direct_agents.rs:1196-1216,1177-1189,1257-1266 adds tool endings and the same
separator a completed reply gets. crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1650-1672 resets turn state
there. Compare this copy with one just after matching completion. Use a read-only driver query for a pending visible
preview to add the warning to the selected old transcript before the separator. Leave the live driver untouched in case
Restart fails.

Suggested bucket: other, misleading retained answer after an intentional Restart, no loss of prompt or stored
conversation established.

Confidence: confirmed by source for a successful resume carrying history.

Possible cover: launch-2/l12 covers outstanding decisions on the same path, a distinct obligation. R-E956A in
service/core/host_launch/INTERNALS.md:284-287 requires copying before stop and CONTRACT/sessions-restart.md:371-375
(R-TK73X) retains history. Neither exempts a known incomplete preview from marking.

Proposed drop: none
