# The narrow-heading test never checks that unfinished calls are the last thing cut

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a narrow pane, the one-line work heading must keep "1 unfinished" (or "Turn 48s") longer than anything except the
failures. The test that says it checks this never looks at that part of the line, so a change that hides it early would
go unnoticed.

## Details

Bucket: `other`. Test only; the code looks right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-2/f1`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/direct_agent/tests/work.rs:836`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

The doc of a_narrow_heading_keeps_its_failures_and_copies_everything (tests/work.rs:836) states 'What follows them, such
as a call that never finished, is the last to be cut', as R-F20D9 requires ('and last cut what follows them'). The third
case (from tests/work.rs:866) builds such a heading, but the loop records only the first text that is not the mark, does
not start with a middle dot and does not contain 'failed', plus the failure text (tests/work.rs:914-926). The trail is
drawn as one text starting with the dot (view.rs:6669), so it is skipped, and nothing asserts its presence or width. The
expected states of the third case equal those of the second, which has no trail. The accessible name and the copy
(tests/work.rs:943) come from summary.text() (view.rs:6283), not from what is painted. Changing work_title
(view.rs:6598) to never draw the trail, or to give it up before the name, leaves every assertion true. The debug
selector direct-agent-work-trail-N (view.rs:6670) is used by no test. The current code looks right by inspection
(trail_width at view.rs:6633 gives way only after `least` and the failures), so this is a coverage gap and not a product
defect. The split-turn goldens draw a trail but do not state the order of cutting. Fix: in that loop also record the
trail's visible width and assert that it is whole while the name is longer than its minimum or the failure is still
spelled out.

Confidence: confirmed from source; not run.

Possible cover: none known.
