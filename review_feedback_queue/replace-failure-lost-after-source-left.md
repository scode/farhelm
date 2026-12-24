# A Replace's failure message is shown nowhere once its source has left the list

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Replace makes a new session and then removes the old one. If the outcome of the removal is unknown, Farhelm's reply says
so and tells the user to check the old session. When the old session has already left the list by then, the app shows
that message nowhere and opens the new session as it does after a success.

## Details

Bucket: `other`. The loss is an explanation. In the tested sequence the list already shows that the old session is gone
and the new one is there.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-actions-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The filter may fit: the tested route needs a lost supervisor reply, and the loss is an
explanation. It is not clear that the trigger is always that rare or that opening the replacement is not success shown
for a refused Replace, so the finding is kept. The test's docstring cites a parity file's deviation list, which is not a
rule. (review_feedback_queue/FILTER.md, 'Rare, self-correcting glitches and imprecise diagnostics')

Location: `crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs:1001`

The refusal is filed on the source's operation key and drawn only on the source's row, its menu, its header or its card.
Once the pushed listing drops the source, the hold on the selection ends with the reply, the selection moves to the
replacement, and no surface for the source is left. `a_replace_refused_after_its_source_went_lets_the_selection_move_on`
(`lifecycle_tests.rs`, about 985-1025) asserts exactly this for 'created replacement session n but whether the original
a was removed is unknown after a lost reply; ... check a before deleting it or retrying', and its docstring gives only
'recorded in the parity file's deviations' as the ground. The helm produces those words in `finish_replacement`
(`crates/farhelm-helm/src/sessions.rs`, the non-definite arm).

Rules: R-4WWSV says of Replace 'A refusal keeps its ordinary explanation, including partial failure of the source's
removal'. R-5ET5A says Replace never claims success, 'which would hide a session or an uncertainty the caller needs to
see'. R-97RYH says an action the user started completes and reports its outcome. R-0GZCQ lists its silent exceptions and
this is not among them. No rule accepts the case.

The app already has a place for a result that outlives its row: a successful Replace's checkout notice goes to the
Delete notice band (`delete_notice.rs`) for this very reason.

Fix: when a Replace is refused and the source is no longer listed, show the words there or as a notice, and change the
test to require it.

Reviewer's suggested bucket: other. In the tested sequence the list already answers the question the message raises (the
old session is gone, the new one is there), so the loss is the explanation, not work or data. The route needs the
supervisor's reply to be lost after it did the removal.

Confidence: confirmed by source; not executed.

Possible cover: none in the spec; the test's docstring cites a parity file's deviation list, which is not a rule.
