# A prompt sent while the agent writes a code block breaks the rendering of the rest for good

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You can send a new prompt while the agent is still writing. If it is inside a code block then, the rest of the code
appears under the new prompt as formatted text. What follows, the next answer included, is drawn as code. A reconnect
does not repair it.

## Details

Bucket: `other`. Display only, though a reconnect does not repair it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-1/f7`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The full damage needs the agent to finish its interrupted text after taking the new
prompt, which no capture shows. Text already on its way when the prompt goes is misplaced either way, so the filter for
unestablished routes does not fully match.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1032`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

Antigravity (Farhelm) takes a prompt during a turn (R-7SXR6). send_prompt then emits TurnFinished, UserPrompt and
TurnStarted at once, when the prompt is queued for sending
(crates/farhelm-supervisor/src/direct_agent/acp.rs:3315-3360). Text the agent writes before it has read the prompt
arrives after those three as ordinary AssistantTextDelta (acp.rs:4107-4113). In the model the last item is then a
TurnStarted, so the text starts a new Item::Reply (transcript.rs:1032-1049). reply_into reads each Reply with a fresh
ReplyBlocks (2715), so the open block is forgotten and its closing fence opens a new one. Later deltas join the same
Reply unless a thought or tool call comes between, so the next answer continues inside that wrong block, even on the
same line. The supervisor keeps the three events in its history, so every snapshot gives the same result.

This differs from a reply split by refused input. That one is repaired by a reattach, and placing live-only notices
elsewhere fixes it. This needs only an accepted prompt, stays, and is not covered by that fix.

Evidence on the agent: spec-lore/HISTORY.md, 2026-12-10 (R-7SXR6, R-S4ME6), says that a prompt sent to agy acp 1.5.28
'while it was still generating got the same end_turn and both requests handled in one continued run'. The adapter's
comment on the same observation says that the agent then answers 'the open one `end_turn` at once and carr[ies] on under
the new one' (crates/farhelm-supervisor/src/direct_agent/antigravity.rs, takes_prompt_mid_turn). Neither says whether
the interrupted text is finished. No capture shows it. Searched: every tracked file with ACP messages (plans, queue and
triage files left out). The fake agent and the driver, runtime and checkpoint tests write their own messages, and the
checkpoint fixtures v1 to v7 come from such tests. The live drift cases
(crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs, acp_mid_turn_prompt.rs) keep only request methods, IDs
and replies and drop the agent's updates on purpose. The screen fixtures are of the terminal agent. The mid-turn case
also waits 15 seconds before its second prompt, so as not to 'race the model's ordinary reply', and so avoids this
situation. If the agent stops at once, only the text already on its way is misplaced and no closing fence comes, so the
damage is a few lines of code drawn as prose.

Why wrong: R-Z6HX9 promises that code blocks are styled as such, and nothing accepts losing one at a prompt. No test
streams text across a prompt.

Verify: TurnStarted 1, a reply delta ending inside a fence, TurnFinished 1, UserPrompt, TurnStarted 2, a delta with the
rest, the closing fence and a sentence; read rows(), live and replayed.

Fix: when a reply follows a turn that ended with its reply's fence open and only a superseding prompt between them,
start its reader with that fence open; or have the driver mark text that belongs to the superseded turn.

Confidence: likely; the code path is confirmed from source, that the shipped agent goes on to close the block is the
unverified premise.

Possible cover: none known.
