# Form footer promises Space selects even when the focused button will send an answer

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The footer can tell someone Space selects an option when it will actually send Decline, Cancel or Submit.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l27` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1886`.

In crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1740-1744,1855-1870,1877-1888 the choice hint depends
on whether the text box has focus, so a wide form still says “Space Select” or “Space Toggle” with Decline focused. At
:878-921 the choice handler only takes Space on the body or from the automatic editor.
crates/gui/farhelm-gui/src/components/button.rs:1513 and components/mod.rs:494-516 activate the focused button on Space,
and question_dock.rs:1086-1102 dispatches that answer once guarded. R-YC4WY in CONTRACT/direct-agents.md:540-542
distinguishes picking from sending. Compare the focused Decline in direct_agent/tests/questions.rs:1161-1180 with the
hint and the shared Space path. Limit the hint to focus and readiness states where those keys actually select, and cover
each focused action.

Suggested bucket: other, misleading instructions can end a question or send the current answers unexpectedly when
following keyboard help.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
