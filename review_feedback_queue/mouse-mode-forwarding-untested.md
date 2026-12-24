# No test checks that the supervisor tells the app which mouse mode a program turned on

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a program in a session turns on mouse support, Farhelm tells the app so that clicks and drags go to the program. No
test would notice if Farhelm stopped sending that or sent the wrong mode, for example after the user reopens the
session.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-harness-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/grid_output.rs:541`.

`terminal_state` (`crates/farhelm-supervisor/src/grid_output.rs:537-556`) maps the emulator's mouse reporting to the
mode sent to the client (lines 541-546). The mouse-modes script (`crates/farhelm-fixtures/src/fake_agent.rs:2342-2437`)
was written to cover this end to end, and its comment says it is the reattach fixture for that field. No test or script
starts it or reads its MOUSE-MODE:, INPUT-SYNC: or LINKS-READY: markers; the only other mentions are parity notes. The
removed browser spec's entry in `docs/gpui/parity/terminal.md:976-981` says the app's half is covered by
`mouse_reporting_survives_a_reattach` and that the replay carrying the mode is the supervisor's to test.

A search of the crates for the state's mouse field, MouseMode and MouseReporting finds no supervisor or end-to-end test
that expects a mode other than Off: `grid_output/tests.rs` mentions it once, as Off, in a helper that builds a client
(line 67). The emulator's own mode tests (`crates/farhelm-terminal-emulator/tests/modes.rs`) stop before the mapping,
the app's tests build the state themselves, and the `grid_input` tests cover the opposite direction. Swapping two arms
of the mapping, or always sending Off, would leave all of these passing.

The mapping itself reads correctly today; this is a test gap, not a live defect.

How to verify: search crates/farhelm-supervisor and crates/farhelm/tests for MouseMode.

Fix: a unit test in `grid_output/tests.rs` that feeds DECSET 1000, 1002 and 1003 to the emulator and checks
`terminal_state`, plus a check that a reattached client's first state carries the mode. Then use the mouse-modes script
for the latter or remove it.

Reviewer's suggested bucket: other, because no user-visible fault exists today.

Confidence: confirmed by source search; no test was run.

Possible cover: none
