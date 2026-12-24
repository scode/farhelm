# A notice during a thought turns the work heading to Thinking details while the agent still thinks

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a Farhelm notice appears while the agent is thinking, the line above the editor still says it is thinking, but the
transcript says that thought is over. The next piece of thought starts a new heading that says "Thinking" again.

## Details

Bucket: `other`. A wording mismatch that lasts until the next output.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-2/l1`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-F20D9's rule that a notice ends a group explains the division, not the changed word.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:359`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

Transcript::add keeps `thinking` true across an ordinary notice (transcript.rs:978), so Transcript::operation
(transcript.rs:1465) reports Thinking. Transcript::work (work.rs:359-363) also requires
`group.items.end == items.len()`. The notice is an item, so the condition is false and Summary::labelled (work.rs:121)
says `Thinking details`. R-F20D9 (direct_agent/CONTRACT.md) says a thoughts-only header 'says `Thinking` while one is
the running turn's newest activity, and `Thinking details` after that', and in the same rule that 'ordinary notices
don't interrupt a thought'.

Routes: (1) the agent sends an update Farhelm does not handle: the driver shows one dim `unhandled <kind>` notice per
kind, whenever it arrives (acp.rs:4229-4239, R-GB1W8). (2) With a prompt queued the user sends /clear: the supervisor
discards the queue and emits a Warning while the turn goes on
(crates/farhelm-supervisor/src/direct_agent/acp.rs:3018-3049). (3) A refused mode change emits one (acp.rs:3635), and a
refused setting change or answer reaches the viewer as a live Warning
(crates/farhelm-supervisor/src/service/direct_stream.rs:95-107). (4) A live PromptRefused becomes a notice item and
keeps `thinking` (transcript.rs:975). Nothing tests a notice after a thought:
lost_output_takes_the_turns_time_and_the_thinking_with_it (work.rs:995) covers loss, a reply and the turn's end. Verify:
apply TurnStarted, ThoughtDelta, Notice(Warning); headings() gives `Thinking details` while operation() gives Thinking.
Fix: compare against the last item that is not a plain notice, or change R-F20D9 if a divided thought is meant to read
as over. Letting a live-only notice not end the thought would settle routes 3 (refusals sent to one viewer) and 4, not 1
and 2, whose notices are part of the history.

Confidence: confirmed from source; not run.

Possible cover: none known. R-F20D9's rule that a notice ends a group explains the division, not the word.
