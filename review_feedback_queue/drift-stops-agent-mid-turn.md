# Four drift checks stop the agent before its turn ends and can fail falsely

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The live checks that Restart follows /new and /clear, that opening a named conversation works, that Restart does not
repeat a launch prompt, and that Restart keeps custom permission flags can fail although Farhelm and the agent work,
because the test ends the agent in the middle of its turn. A maintainer then triages a vendor regression that does not
exist.

## Details

Bucket: `other`. Harm is confined to opt-in maintainer test tooling. A false failure sends a maintainer after a
regression that does not exist.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs:1209`.

`rotate_session` (`conversation_rotation.rs:1264`) calls seed(), whose `wait_for_capture` returns as soon as the reply
is on screen and a resumable capture was acknowledged, and then goes directly to `restart_and_recall` (line 1198), whose
first action is `stop_session` (line 1209). `named_conversation.rs` `seed_capture` calls `stop_session` (line 80)
directly after `wait_for_turn`, and `check_without_capture` (OpenCode) calls it (line 290) directly after
`wait_for_reply`. `initial_prompt.rs` `check_fresh` waits for the reply and report, then for Terminal::ready (composer
cues only, no turn-end evidence), and `check_restart` then calls `stop_session`. `permission_modes.rs`
`check_custom_restart` (Custom modes, Codex included) calls `stop_session` after `wait_for_turn` with only an argv check
between. The shared `check_tracked_restart` in `drift/mod.rs` calls `wait_until_settled` (line 1437) before its own
`stop_session` (line 1441), with a comment saying why: the reply and its report can arrive before the vendor's turn
ends, stopping then interrupts the turn, and Codex 0.175.0 resumed such a conversation as 'Conversation interrupted'
with no context segment in its footer, which is the Codex profile's readiness cue, so the resumed terminal never read as
ready (2026-12-09). These four cases use the same profile and the same Terminal::ready cue. rotate() does call
`wait_until_settled` (line 1072), but only before typing a slash command, not before Stop; a grep of the drift directory
shows no other caller in these files.

How to verify: compare the call sequences; source conclusion, not executed.

Fix: call `wait_until_settled` after the turn's evidence is accepted and before `stop_session` in all four files.

Reviewer's suggested bucket: other (a false failure in opt-in maintainer tooling).

Confidence: likely; the missing wait is confirmed in source, the premise not re-observed is that the turn end still
trails the reply on the Codex version under test (the shared harness records it for 0.175.0).

Possible cover: none known. `FLAKES.md` and `TODO.md` were searched for these names and hold no entry.
