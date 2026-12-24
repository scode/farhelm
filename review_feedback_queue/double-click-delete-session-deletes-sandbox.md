# Double-clicking Delete session can also accept the Delete session and sandbox question that replaces it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user deletes one session in a sandbox and double-clicks the answer. If the sandbox dropped its connection while the
question was open, Farhelm at once replaces the question with a much bigger one, whose red answer deletes the whole
sandbox with every session and unpushed change. For a row low in the window that answer appears where the pointer
already is, so the second click can accept it before anyone could read it.

## Details

Bucket: `highest`. The second click can delete a whole sandbox with its other sessions and unpushed work, without real
consent. Uncertain: the timing (reply and one shown frame inside a double-click) and the exact overlap of the buttons
were worked out from source, not observed. If either fails, this is other.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-45WFZ states the one-frame wait but does not accept the second click of a double-click.

Location: `crates/gui/farhelm-gui/src/session_list/environment_delete.rs:315`

The session lane is frozen into the question, so a question answered after the environment disconnected still sends the
session Delete (environment_delete.rs module docs, 'The answer sends the lane it was asked in'). The first click's
release closes it and sends. With no connection the helm answers EnvironmentUnasked at once, before asking any host
(crates/farhelm-helm/src/sessions/sandbox.rs delete_environment_session, the status.client None arm; its docs: 'at once
when the helm is not connected, which is the common case'). settle() (environment_delete.rs:315-326) then reopens the
whole-lane question through ask_again_at_row (session_list/delete.rs) unless settled.user_moved_on. That mark is read
when the reply arrives (operations.rs, Settled), so a second mouse-down before the reply blocks the reopen, but one
after it does not. The only other guard is R-45WFZ: the answer works once one frame showing the question is on screen
(prompt.rs answer(), 'unseen'). Nothing there looks at click_count or waits longer. starts_on_cancel (delete.rs
question()) protects a second Enter, not a second click. Placement: both questions hang on the same row button's anchor
with Placement::Beside (session_list/menu.rs:327-332), are at most 288 px wide, and right-align their answers in the
last line with the confirming answer last (prompt.rs, Shown::Anchored). popover_origin clamps y to area.bottom - height
(layers.rs, after the placement match), so for a row within one question's height of the window's bottom both questions
sit flush with the bottom edge, at the same x, and their confirming answers overlap. Higher up, both start at the same
top and the second, longer text moves its answers down, so an overlap there is not established. The header's question
normally reopens centered and bulk Delete never reopens, so this is the row's question. Why it is wrong: R-MSEN9 limits
a destructive answer to what the user was shown at the click, and R-HE8FA requires the whole-sandbox warning before this
Delete; a click already on its way is not an answer to it. Approval cards have a 700 ms pause for exactly this
(R-6DGH0); this question has none. Test gap: a_rows_unasked_delete_offers_the_whole_sandbox_delete checks a second
Enter, not a second click. Verify: in that test, use a row near the window's bottom, reply unasked, let one frame show,
and click at the first answer's old position. Fix: ignore clicks on a question that reopens by itself for a short pause,
as the cards do, or ignore a click whose click_count is above 1 on a destructive answer, or reopen it centered.
Reviewer's bucket suggestion: highest, because it can destroy other sessions and unpushed work without real consent.
Uncertainty for triage: the timing (reply and one frame inside a double-click's gap) and the exact overlap are read from
source, not observed; if either fails, it is other. Confidence: likely; unverified premises are that timing and that
both questions reach the same width. Possible cover: R-45WFZ states the one-frame wait and that no question opts out,
but does not accept a double-click's second click.
