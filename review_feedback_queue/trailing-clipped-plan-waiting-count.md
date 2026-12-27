# Form controls can clip the plan and waiting count on the pinned line

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

At narrow widths a user answering questions can lose the plan or how many questions remain.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/l1` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:8320`.

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202` (question dock integration with
97f67fec0b0d81622eb380211ff6b3b0b007f144).

crates/gui/farhelm-gui/src/direct_agent/view.rs:8313-8321 wraps controls only below 180 px of remaining label space.
:8253-8258 adds plan and waiting count. :847-871 stops at 9 px (../terminal.rs:115) even if it cannot fit, :885-913
clips nonshrinking text. The bundled cell is 0.6 times size (../terminal/tests.rs:293-304), so 180 px fits 33 cells.
Even shortened “◆ Question · turn 1m 42s · plan 3/7 · 2 waiting” needs 47. view/question_dock.rs:1111-1167 puts controls
alongside. Compare tests/pinned_time.rs:812-864 without a form and tests/questions.rs:1091-1109 without a plan. Wrap
controls using the measured minimum for the actual line including tail and budgeted time, and reconcile R-F20D9’s fixed
180 px with its readability promise.

Suggested bucket: other, partial status loss at specific widths.

Confidence: confirmed from layout source, no execution.

Possible cover: R-F20D9 specifies 180 px but does not accept clipping.

Proposed drop: none.

### questions-4/l9 — Waiting count can clip beside the question buttons in narrow panes

`crates/gui/farhelm-gui/src/direct_agent/view.rs:8320`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

Users can lose the indication that another question is waiting when a plan and turn time share the line.

Source supports this sizing defect. crates/gui/farhelm-gui/src/direct_agent/view.rs:8253-8276,8313-8322 reserves just
180px before wrapping controls. At :847-872 shrinking stops at 9pt (../terminal.rs:115), and :874-913 hides overflow on
nonshrinking words. Even shortened “◆ Questions · turn 59m 59s · plan 3/7 · 2 waiting” needs roughly 49 monospace cells,
more than 180px at the usual 9pt advance. Check with the real-text helper tests/pinned_time.rs:734-753 around the button
wrap threshold. Wrap controls based on measured minimum of all retained parts per CONTRACT.md:642-655.

Suggested bucket: other, visual count missing.

Confidence: likely, exact font metrics and wrap threshold not measured.

Possible cover: none

Proposed drop: none

Synthesis: Duplicate of work-3/l1. terminal/tests.rs:293-304 gives a 0.6 advance at 9pt, so 180px fits 33 cells against
47 needed. The controls displace required information at a width used by the tests.
