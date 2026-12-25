# An agent stopped at its own sign-in screen reads idle

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a host, launches an agent there with a first message and goes back to other work. The agent is not signed in
on that host, so it shows its sign-in screen and waits. Farhelm lists the session as Idle, like one that has finished,
and neither the waiting sound nor a phone alert comes. Later the user finds that nothing was done.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `high`. It meets new hosts and new users first, and the list says the opposite of what is true.
`other` is defensible, because a user usually stays to see the first launch on a new host.

Codex: its onboarding source (`tui/src/onboarding/auth.rs` in openai/codex) lists choices such as "Sign in with ChatGPT"
with a `>` before the selected one and ends in "Press enter to continue". `CodexReader::read`
(`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`, about 1141-1190) knows "enter continue" but not "enter to
continue", and finds no `›` row, so it falls back to change counting. That gives Idle after three still samples and
never Waiting (R-H041Z).

Claude: `ClaudeReader::read` (930-965) reads Waiting only when "esc to cancel" is in the last two rows. Whether its
sign-in screen ends that way is not known. If it does, Claude is not affected.

Farhelm's live checks expect such screens (`auth_block` in `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`)
but give up there, so no test looks at the status. No fixture shows a sign-in screen.

Verify by starting each agent in an empty home, capturing the screen and running the reader on it.

Fix: recognize both agents' sign-in screens as Waiting, with captured fixtures.

Confidence: likely for Codex, from both sources; unverified for Claude. Possible cover: R-HSP22 accepts wrong status in
general. R-X67KB says that a definite gap for Claude Code or Codex is a defect.

The same screens can also raise a false warning. The first Enter in a session starts a clock of 65 seconds, unless the
last reading was waiting (`crates/farhelm-supervisor/src/service/capture.rs:226-267`). Choosing the sign-in method is
such an Enter. A sign-in through the browser often takes longer, and a loud notification then says that the agent should
have reported its conversation by now, although the user has not sent a prompt yet. The plan `status-follows-the-agent`
removes this for Codex and keeps Claude's clock. R-C7QWK defers the clock only for a recognized question. It was not
checked whether Claude's hook runs before the sign-in.
