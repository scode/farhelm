# The new screen-reader test skips the shell-tab hide callback before returning

Reviewed commit: 5b157ec63bf4f865689e0ae7e49f197f4a3c7b4b

## TLDR

Missing conversation content after switching back from a shell tab could go undetected if it depends on how the app
hides the conversation.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-1/l11` at `crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs:656-659`.

Under crates/gui/farhelm-gui/src/, direct_agent/tests/reach.rs:618-623,656-659 compares the tree after only removing and
restoring the pane. direct_agent/tests.rs:13228-13237 toggles a harness field. The real switch at terminal/set.rs:1568
calls direct_agent/view.rs:2560-2579, setting hidden, clearing row probes and releasing clocks and table state. Neither
trial exercises that callback, so a regression in restoration after that reset cannot fail this step. Invoke tab_hidden
between the calls to show as in direct_agent/tests/tables.rs:1110-1112. The earlier table trace at
tests/reach.rs:573-575 shares this omission.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no runtime failure asserted.

Possible cover: none

Proposed drop: none
