# Marked-click summary omits unchanged redraws and the whole-host scope of a pending check

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Following the summary alone would let a harmless repaint swallow a user's click.

## Details

Review report sessions-2/f1 on 02432129fc789b5df6ff193b74c34ec3868bac18

crates/gui/farhelm-gui/src/session_list/INTERNALS.md:61-63 says “need a fresh click if the action, targets, availability
or consequences change on screen during a press” and permits narrowing before redraw. Lines 90-93 add “An unchanged
redraw keeps the press.” Resetting every press on every render satisfies the one-way summary and fails that explicit
requirement, including the unchanged redraw in bulk_environment_tests.rs:220-247. Add “Keep a press through unchanged
redraws.” to the summary. The implementation already reuses equal snapshots in prompt.rs:1608-1621.

Synthesis extension: “If an eligible marked row was shown with an activity check in progress, its whole host stays out
of this press even if the check finishes before redraw” (lines 90-93) also defines which rows were offered. Without it a
reader could freeze just the busy row and still check its free sibling on the same host. That fails
bulk_environment_tests.rs:300-335, which allows only the other host's read. Include “A check shown on an eligible marked
session excludes that whole host for this press.” in the same summary repair. No change to the detail or history is
needed.

Suggested bucket: other, spec-only omission under Checks beyond the verdicts.

Confidence: confirmed from text.

Possible cover: none

Proposed drop: none
