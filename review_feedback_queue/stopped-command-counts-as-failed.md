# A command the user stopped is recorded as a failure

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent runs a long test suite and you press Escape because you want something else. The conversation says "Turn
cancelled", but the work row above it reads `1 command · 1 failed` in amber, and the command inside is red and marked
`failed`. Coming back later, or skimming for failures, you look into a test failure that never happened.

## Details

On a stop the host notes that it sent the cancel and tells the agent
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:5188-5213`). Antigravity then reports the running command as failed:
`spec-lore/HISTORY.md` (2026-12-10, R-7SXR6) records from `agy acp` 1.5.28 driven by hand that a cancel "reported the
command failed and ended its process". `update_tool` (`acp.rs:4738-4761`) takes that status as it comes. Only a call
that is still running when the turn ends becomes cancelled (`cancel_running_calls`, 4831). The app then says `failed`
(`tool_stat`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2499-2538`) and counts it on the heading
(`transcript/work.rs:182-186`).

Verify by reading those places; the fake agent copies the behavior (`crates/farhelm-fixtures/src/fake_acp.rs`). Fix:
treat a failure reported after the cancel, for a call that was running when it was sent, as cancelled.

Suggested bucket: `other`. It misleads each time a running command is stopped, but "Turn cancelled" stands nearby.
Confidence: confirmed from source, with the agent's behavior resting on the recorded probe of one version.

Possible cover: none. R-F20D9 says of the failure count that a refusal and a cancellation are not failures, so this goes
against the rule.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
