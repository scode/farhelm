# Submit can send changed answers under a press that began on different values

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

On a one-screen form, changing the selection while holding Submit can send the new choice on release, even though the
press was on the earlier answer.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l3` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1069`.

crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1067-1070 saves action and position. :1083-1102 accepts a
release with the same drawing, but :1021-1046 constructs the response from current answers. :696-703 never invalidates a
press on edit. A user can move keyboard focus to the body and change a choice (:878-920, :992-1004) without leaving
Fill. The drawing and button ID (:1916-1920) survive. GPUI retains the mouse press on that element
(vendor/gpui/src/elements/div.rs:3119-3145,3269-3299). Freeze or compare the shown answer revision on press and release
and invalidate on edits, including unannounced input changes. Check the press through a keyboard choice on the same
form. R-DT3YT, R-N40W8.

Suggested bucket: other, uncommon mixed-input case with an unintended form answer.

Confidence: confirmed by source. Revision after checking questions-5/l3. No traversal needed on macOS.
components/button.rs:1499 and focus.rs:1250-1257,1930-1935 leave the choice focused, so a number can select during the
pending press. No runtime observation.

Possible cover: Same as questions-5/l3. Distinct from questions-5/l8, which clears another step via Skip. R-5NHH8 covers
sub-second early input only, not changes during an arbitrarily held press.

Proposed drop: none.

### questions-5/l3 — Holding Submit while changing a choice can send a different answer on release

`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1069`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

On a Mac, a user can press Submit on one choice and send another with that same click.

In crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1059-1103 the press captures only the action and
position, and the drawing counter guards form/stage changes. A Mac button press leaves focus on the options (R-WRNKE,
components/button.rs:1499 relative to crates/gui/farhelm-gui/src). With a single-screen radio choice already selected
and guard elapsed, a number while the mouse stays down selects another via question_dock.rs:843-919,992-1015 without
invalidating the press. Both choices keep the footer and button id unchanged (1910-1949). Even after a redraw, release
uses the current answers at 1020-1048, not those at press. Verify by tracing this input ordering against the whole-click
test in direct_agent/tests/questions.rs:865, which checks guard timing only. Invalidate a pending Submit on answer
changes and compare the rendered answer revision at press and release. Correction after reading
crates/gui/farhelm-gui/src/test_support.rs:380-390: a stationary release immediately after keyboard input can miss
because GPUI suppresses hover. Include a small pointer movement within Submit after changing the selection while still
holding the button, restoring hover without dragging. Same issue as questions-3/l3.

Suggested bucket: other, unusual mixed input sends unintended form content.

Confidence: confirmed by source. Revision after checking vendor/gpui/src/elements/div.rs:2338-2351,3119-3146,3261-3307.
The pending mouse down is retained by global element id, separately from keyboard input, and a hovered release delivers
it. crates/gui/farhelm-gui/src/focus.rs:1254-1257,1930-1934 keeps focus on macOS.

Possible cover: R-2J825 allows near-simultaneous moves between controls, but the mouse may be held indefinitely and
focus need not move. R-DT3YT and R-G9KB0 govern direct requests. R-2JEE1 excludes agent forms from GUI prompts.

Proposed drop: none
