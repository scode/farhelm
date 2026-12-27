# Skip can erase the next field’s answer when Enter advances during a click

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A click begun on one optional question can discard an answer the user had already entered on a different question.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-5/l8` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1749`.

Trace two middle optional text steps with the same footer layout, the second already filled in and the user back on the
first. On macOS pressing Skip leaves the field focused (crates/gui/farhelm-gui/src/focus.rs:1254-1257,1930-1934). Enter
before release advances via crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:616,962-972,986. A redraw
reuses the identical Skip id and handler at 1746-1761,1782-1787. vendor/gpui/src/elements/div.rs:3119-3146,3261-3307
retains that mouse down across redraws. Release while hovered calls go at question_dock.rs:987, and
crates/gui/farhelm-gui/src/direct_agent/question.rs:532-534 clears the live step, then moves on and saves the loss
(question_dock.rs:1010). Scope navigation ids to the step, reject callbacks whose rendered step no longer matches and
check that such a press never clears a subsequent draft. Existing direct_agent/tests/questions.rs:700 covers ordinary
navigation. Clarification from crates/gui/farhelm-gui/src/test_support.rs:380-390: move the held pointer slightly within
Skip after Enter so GPUI restores hover. A stationary release immediately after a key can miss. Unlike questions-3/l3
this clears the wrong field without sending.

Suggested bucket: other, rare loss of unsaved form input, excluded from highest for readily recreated text.

Confidence: confirmed by source.

Possible cover: R-2J825 concerns nearly simultaneous moves between controls, whereas holding Skip across a step change
need not involve a short race and a step-specific id is straightforward. R-G9KB0.

Proposed drop: none
