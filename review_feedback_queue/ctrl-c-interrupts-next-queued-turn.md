# Ctrl+C aimed at a turn that just ended can stop the queued prompt that replaced it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You press Ctrl+C to stop the agent just as it finishes and starts the next queued prompt. The new prompt's work is
stopped instead, along with commands the agent left running. Escape guards against this and Ctrl+C does not.

## Details

Bucket: `highest`. Uncertain. Cancelling a turn also ends the commands the agent left running (R-7SXR6), so an interrupt
aimed at a finished turn can end processes the user wanted. If stopping a turn at the user's own key press is not
counted as losing processes, this is `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient.
(crates/farhelm-supervisor/src/direct_agent/CONTRACT.md, R-HCKBW detail)

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:4084`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

interrupt (view.rs:4084-4109) with no text in the editor calls cancel_turn (4118-4139), which reads the live turn,
in_flight and turn_pending rather than what the frame on screen showed. DirectAgentInput::CancelTurn names no turn.
Escape goes through escape_frame (4013-4037) and treats a press as stale when the queue on screen has moved on. Test
escape_aimed_at_a_queued_prompt_that_went_meanwhile_does_not_interrupt (tests.rs:1023-1068) covers Escape only;
ctrl_c_clears_a_draft_and_then_cancels_the_turn (1202-1226) and the held-key test (1300-1319) never change turns between
the frame and the press. This press is no confirmation dialog, so R-CYFE7 does not strictly apply, but R-DT3YT's 'acts
on what was shown' does by its wording.

Confidence: confirmed for the live read by source inspection; not executed.

Possible cover: crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-DBDAA and
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-HCKBW.

R-HCKBW: "A cancel names no turn. The runtime applies it to whichever turn is open when it handles the input, which may
be a newer one than the viewer has seen", because "the desktop relies on this to send an interrupt before it knows
whether a turn has started (R-DBDAA)". R-DBDAA: "Interrupt acts on whatever turn the supervisor has open when it handles
the request, and does nothing with none open" and "another turn can already have taken over".

Added when recorded: this was first proposed as covered by R-HCKBW. An independent check found that the rule only
describes a cancel that reaches a newer turn, and that the reason quoted above belongs to the case where no turn is
open. R-DBDAA only describes it too.
