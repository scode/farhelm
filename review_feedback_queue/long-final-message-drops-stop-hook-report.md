# An end-of-turn report is dropped when the agent's last message pushes the hook payload over 64 KiB

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm learns which conversation an agent is in from small callbacks. The end-of-turn callback can also carry the
agent's whole last message. If that message is very long, Farhelm throws the callback away. In Codex, after the user
clears the conversation, that callback is what makes the new conversation restartable, so Restart is refused until a
later, shorter turn ends.

## Details

Bucket: `other`. The effect heals at the next turn under the cap, and such a long final message is uncommon. The Codex
half rests on its Stop payload carrying the last message, which was not verified. If a session ended before another
turn, its new conversation would stay unavailable to Restart.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `cli-2/l1`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-NVQND and R-Z9T8Q bound the read in time, not in size. R-G0FD4 accepts an unconfirmed
Codex clear only for sessions launched before Stop was injected.

Location: `crates/farhelm/src/hook.rs:175`

`MAX_PAYLOAD_BYTES` is 64 KiB and is justified by 'a few hundred bytes of JSON' (`hook.rs:171-175`). `read_payload`
refuses anything larger as 'oversized' (`hook.rs:508-511`), and `run_inner` then logs bad-payload and writes no report
(`hook.rs:405-408`). The same reader serves Stop. The repository's observed Claude Stop payload contains
`last_assistant_message` (`hook.rs:1042`), which is free text of no stated limit. For Codex, a SessionStart whose record
is not persisted yet is stored as pending only when its source is clear
(`crates/farhelm-supervisor/src/service/core/vendor/codex.rs:225`), and a later Stop for the same runtime id confirms it
(`codex.rs:127`, 167-200, 222). Losing that Stop leaves Restart unavailable. For Claude and Muse a dropped Stop delays
the pin or ancestor correction. The next Stop under the cap repairs each case. Verified by reading only.
`an_oversized_payload_is_refused` (`hook.rs:2460`) pins the drop with padding, not with a realistic Stop.

Fix: raise the cap well past a plausible final message, since the read is already bounded in time, or parse the stream
and keep only the needed fields. Add a test with a long `last_assistant_message`.

Confidence: likely. Unverified premise: that Codex's Stop payload, like Claude's, includes the last assistant message. A
search of crates, docs, CONTRACT and the docs website found the field only in the Claude fixture.

Possible cover: none found. R-NVQND and R-Z9T8Q bound the read in time, not in size; R-G0FD4 accepts an unconfirmed
Codex clear only for sessions launched before Stop was injected.
