# Composer arrows can leave a new form free to open immediately

Reviewed commit: 13532e25a4943900a29df935682896f47726cf39

## TLDR

A new question can take the next arrow key immediately after you finish browsing prompt history or try to recall a
file-only entry.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `clear-2/l10` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:4966`.

Commit `13532e25a4943900a29df935682896f47726cf39` exposes an existing missing activity update when the last history
entries are filtered.

Under crates/gui/farhelm-gui/src/, direct_agent/view.rs:4909,4965-4968 now leaves no walk when only files remain. After
an otherwise idle empty editor receives Up, :4769-4843 records no activity. The multiline composer (:8830,8914-8918,
components/text_input.rs:646-655,1607-1622) hands the miss to Kit. Pinned gpui-base 1.1.0
src/input/base/state.rs:230,6446-6449 binds Up, movement.rs:422-428 consumes it without propagating.
vendor/gpui/src/window.rs:7827-7836,7397-7416,7483 therefore skips the key-down listener at view.rs:4684-4686. No text
edit occurs. direct_agent/view/question_dock.rs:499-514,562-580 sees no walk and an old activity time. :780-794 takes
the next fresh arrow. CONTRACT/direct-agents.md:527-533 R-YC4WY requires 400 ms alone before opening. Record editor
activity on a vertical press reaching history even when there is nothing to recall. Compare tests.rs:5861-5892 which
exercises a permission request, not form arrival.

Suggested bucket: other, unexpected form opening and navigation, no automatic submission.

Confidence: confirmed by source only. Interface revision: consolidate with questions-4/l25
(66f4bfc9cdba803844c6c5cc1ec92d30e9db4202), retaining both triggers. Down past the newest entry restores an empty draft
via view.rs:4991-4998 without Changed and is consumed by components/text_input.rs:1616-1620. Up with only file entries
returns false at :4966-4968 and Kit consumes it. Both miss the same activity update. Mark the composer action before
either return, after giving an already open form its own keys.

Possible cover: questions-4/l25.

Proposed drop: none.

### questions-4/l25 — Composer arrows can skip the idle period both on leaving history and when no prompt is recallable

`crates/gui/farhelm-gui/src/direct_agent/view.rs:4775`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A question can open immediately after Down returns to an empty draft. A subsequent Up intended to recall the prompt goes
to the form.

CONTRACT/direct-agents.md:526-532 (R-YC4WY) requires 400 ms of editor inactivity. In
crates/gui/farhelm-gui/src/direct_agent/view.rs:8914-8918,4837-4840,4991-4998 the last Down consumes the action and
restores the blank draft. set_text reports no edit (:5021-5024). ../components/text_input.rs:1616-1620 stops propagation
and vendor/gpui/src/window.rs:7397-7417 returns before the key listener at view.rs:4684-4685. Thus even after recent
history navigation, view/question_dock.rs:500-514,562-575 sees neither history nor recent activity if the preceding edit
is old. Its :780-795 takes the next fresh arrow immediately. Verify by tracing Down past the newest entry with a
question arriving within 400 ms. Record activity on consumed composer actions including history navigation.
tests/questions.rs:477-493 only checks recent typing.

Suggested bucket: other, brief interruption of prompt recall.

Confidence: confirmed by source, no runtime observation. Interface revision: clear-2/l10 exposes the same omission after
13532e25a4943900a29df935682896f47726cf39. Up when only file entries remain (view.rs:4909,4965-4968) returns false and
leaves no history walk. Kit consumes the movement instead (gpui-base 1.1.0 src/input/base/state.rs:6446-6449,
movement.rs:422-428), also bypassing the key listener. Preserve both this miss and Down returning to a blank draft as
regression cases. Mark composer activity in vertical after dock_arrow and before either history outcome.

Possible cover: clear-2/l10, consolidated here

Proposed drop: none
