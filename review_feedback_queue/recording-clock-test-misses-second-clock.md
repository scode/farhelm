# The shared-clock test would miss a recording that starts a second clock

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test meant to stop a dictation in an agent pane from waking the app with two one-second clocks counts only one of
the two places a clock can be held. It would not notice the second clock coming back. Nothing is wrong for users today.

## Details

Bucket: `other`. A gap in a test for a rule about wasted wakeups.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-6/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/direct_agent/tests.rs:30114`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

a_recording_beside_reply_ages_shares_the_one_second_clock (crates/gui/farhelm-gui/src/direct_agent/tests.rs:30114)
asserts only h.clock_handles() == (1, 0). clock_handles (tests.rs:29696) calls ticker::clock_holders with the
DirectAgentView's entity ID, which counts only handles whose holder is that view
(crates/gui/farhelm-gui/src/ticker.rs:664-674). When the view does not lend its clock, the recording takes its own in
window.use_keyed_state("voice-seconds", ...) (crates/gui/farhelm-gui/src/voice/overlay.rs:124-125), a separate entity
with another ID, which that count leaves out. The lending is a second step after the view takes the clock:
view.rs:9144-9176 takes it, view.rs:9570-9576 passes it to Placement::AboveComposer. Passing None there would leave the
view at (1, 0) and add the second clock. The test's comment says the view holding that clock 'is what keeps the
recording from taking another', which is true only while view.rs:9573 also lends it. The test does catch the view
staying on the age clock, the other half of the regression it describes. A search of the GUI sources finds no other test
naming voice-seconds or this lending.

How to verify: read the four places above; a mutation passing clock: None at view.rs:9573 should leave the test green.
Fix: also assert the total number of one-second holders across all entities is one while the recording shows.

Confidence: confirmed from source; the mutation was not run.

Possible cover: none known.
