# A release during the movement pause can leave an old press that answers on a later unrelated release

Reviewed commit: 015086f96078832e9a9c257523b1b71974ffcbc1

## TLDR

Releasing a button while it is disabled can leave the press active. A later drag can approve a request, stop work or
close another shell.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-2/l14` at `crates/gui/farhelm-gui/src/approvals/card.rs:1062`.

crates/gui/farhelm-gui/src/approvals/region.rs:267-275,535 makes the same request busy after movement.
card.rs:1021-1026,1062-1064 keeps the same ID and discards click origin. components/button.rs:1157-1165,1512-1515 and
components/mod.rs:479-490 remove the mouse listener while busy. vendor/gpui/src/elements/div.rs:2340-2354 retains
pending_mouse_down without an active drag. The listener that clears it on release (:3264-3280) only exists for click,
auxiliary click or drag (:3115-3122). The unconditional active-state listener (:3415 onward) manages a different field.
Thus a left down recorded at :3143 remains across a busy-frame release. After rearming, a down elsewhere does not
replace it and an up over the answer consumes it as a left click (:3269-3297). Compare separate down/up frames to
region_tests.rs:1815 onward which checks completed clicks. Clear pending presses when listeners go away or retain an
inert listener and invalidate the gesture across a pause.

Suggested bucket: highest, an unintended Allow can approve a Stop request and end a running program
(approvals/model.rs:294-297).

Confidence: confirmed by source for plain pointer events without a GPUI drag, not executed.

Possible cover: R-6DGH0, R-4VRJV. Prior busy states shared the underlying behavior, this commit adds the movement
trigger.

Proposed drop: none

### approval-2/l23 — A movement pause on the underlying card can leave Add host ready to approve and probe on an unrelated release

`crates/gui/farhelm-gui/src/hosts/add.rs:1579`

Commit `015086f96078832e9a9c257523b1b71974ffcbc1`

Cancelling a press on Add while the request behind the dialog moves can leave a later gesture that ends over Add able to
approve the request and start a host probe.

Under crates/gui/farhelm-gui/src, approvals/region.rs:267-275 and hosts/add.rs:743,915,1487,1571-1581 keep
add-host-submit mounted but busy through the shared pause (R-3YG60). components/button.rs:1157-1165,1512 and
components/mod.rs:479-490 remove the click listener. vendor/gpui/src/elements/div.rs:2340-2354,3115-3144,3264-3297
retains an earlier left down across a release during that frame, absent a GPUI drag. After the pause, a new down on
blank dialog space and release over Add consumes the old down. hosts/add.rs:940-966 checks current availability and
presentation of setup preference, not gesture origin. For valid fields and a waiting request :985-994 sends Allow, then
probes on a delivered receipt (R-EK3W9). No automatic setup assumed. Compare approvals/region_tests.rs:1843-1864 which
uses complete clicks. Clear pending presses when listeners disappear and cover the dialog separately from the card.

Suggested bucket: high, unintended approval and host probe, no demonstrated loss of work or automatic setup.

Confidence: confirmed by source for a continuously mounted dialog, no execution.

Possible cover: Same underlying listener defect as approval-2/l14. Distinct impact because Allow on the host-add card
itself only opens a dialog. Include this surface and verification if grouped.

Proposed drop: none

### questions-3/l15 — Releasing Stop during disconnect can let an unrelated gesture cancel work after reconnect

`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1129`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A user who released Stop while it was unavailable can later interrupt the running agent by releasing over Stop after
pressing somewhere else.

Trace a press on Stop, loss of the stream and release while reconnecting with the same form continuously drawn. In
crates/gui/farhelm-gui/src/direct_agent/view.rs:3709-3746,8313-8322,8348-8361,10221-10229 the activity row stays under
the same IDs. view/question_dock.rs:1111-1135 makes Stop busy with a constant ID.
components/button.rs:1157-1161,1512-1515 and components/mod.rs:479-490 remove the click handler while busy.
vendor/gpui/src/elements/div.rs:2338-2352,3115-3146,3261-3307 preserves the press but omits release cleanup then. Once
live on the same question the next press on empty space does not replace the stored down. Releasing over Stop without an
active GPUI drag delivers that earlier click and view.rs:4380-4395 sends cancel. Invalidate Stop presses on lost
availability or clear GPUI press state when listeners disappear. Check separate gestures across a busy frame with an
unchanged turn.

Suggested bucket: high, unintended interruption of ongoing work including commands. No established permanent loss.

Confidence: confirmed from source for continuous rendering and ordinary pointer input. No execution.

Possible cover: Same GPUI mechanism as questions-5/l16 for Skip. Independent of l2 since there is no turn change and the
original gesture ended. R-HCKBW governs delivery of an interrupt, not synthesizing one from two gestures.

Proposed drop: none

### questions-5/l16 — Releasing Skip while disconnected can let a later unrelated release erase the current answer

`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1757`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A cancelled Skip gesture can take effect after reconnection even when the user started their next click elsewhere,
losing a typed answer.

Under crates/gui/farhelm-gui/src/direct_agent/, trace an engaged optional step with text and a left press on Skip.
view.rs:3709-3746 makes a reconnect nonlive but keeps the transcript. The card overlays the pane (:9644-9679,10262) and
view/question_dock.rs:1193-1196,1260-1273,1746-1761,1782-1787 still draw the same numbered form and Skip id busy. The
GUI crate's components/button.rs:1157-1160,1512-1515 and components/mod.rs:479-490 omit click handling while busy.
vendor/gpui/src/elements/div.rs:2340-2354,3115-3146,3261-3307 retains pending_mouse_down by id and installs its release
cleanup only with click, auxiliary click or drag listeners. A release during that frame therefore misses cleanup. A
matching snapshot retains the form (:391-412 of question_dock.rs) and went_live (view.rs:3674-3679) disarms only guarded
answers. A plain down on empty space followed by release over Skip without a GPUI drag uses the old press. go
(:978-1011) clears and saves the answer via question.rs:532-534. Invalidate navigation gestures when going busy, e.g.
key them by a connection revision, or clear pending presses when click listeners disappear. Check a release during
disconnect followed by a separate gesture on the same step.

Suggested bucket: other, rare local draft loss.

Confidence: confirmed from source for a continuously drawn dock, ordinary pointer input and matching snapshot. No
execution.

Possible cover: Same GPUI behavior as approval-2/l14 but independent controls and reconnect trigger. Unlike l8 the
original release already happened and no step changes.

Proposed drop: none

### questions-5/l18 — Stop turn can fire after reconnection from a click already released offline

`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1128`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A later gesture ending over Stop turn can interrupt work and withdraw questions without a fresh press there.

In crates/gui/farhelm-gui/src/direct_agent/view.rs:3709-3746,8229-8237,8313-8322,8338-8340,10229,10409-10412 disconnect
leaves the waiting form's activity controls mounted under a reconnect card. view/question_dock.rs:1111-1136 retains
STOP_TURN_ID busy while offline. With a left down while live, GUI components/button.rs:1157-1165,1512-1515 and
components/mod.rs:479-490 remove the pointer listener on the busy frame.
vendor/gpui/src/elements/div.rs:2340-2354,3115-3146,3261-3307 retains the old down without an active drag and has no
release cleanup then. Trace an up while offline, a matching snapshot and return to live (:391-412 in question_dock.rs
and view.rs:3674-3679), then a fresh down on empty space and up over Stop. The old down pairs with this up.
view.rs:4380-4395 checks current liveness and sends CancelTurn. No turnover or continuous hold needed. Clear pending
presses on listener removal, or require a fresh Stop press on the current connection.

Suggested bucket: high, unintended interruption with withdrawal of outstanding forms.

Confidence: confirmed by source for an ordinary pointer gesture, same active turn and continuously mounted controls. No
execution.

Possible cover: Shared root with questions-5/l16, approval-2/l14, keys-1/l12,l13 and confirm-1/l10. Group for a shared
repair. Distinct from l2 because a turn-specific id alone would still match here. R-HCKBW covers delivery only.

Proposed drop: none

### systemd-3/l15 — A mouse press released while Keep sessions running is busy can trigger an unintended retry after refusal

`crates/gui/farhelm-gui/src/settings/containers/lingering.rs:102-110`

Commit `be0ae95235d55dc8931d12e6512b2c0927355b5f`

After a refusal, releasing the mouse over Keep sessions running can submit another account change even though that mouse
press began elsewhere.

Under crates/gui/farhelm-gui/src/, consider a focused button with left down when Space starts a request.
components/mod.rs:510-521 handles that key independently. settings/containers/lingering.rs:47-53,73-84,102-110 keeps the
same id while busy. components/button.rs:1157-1168,1512-1515 and components/mod.rs:479-490 remove the click listener
then. vendor/gpui/src/elements/div.rs:2338-2353,3114-3146,3261-3297 retains the original down without an active GPUI
drag and installs no clearing mouse-up listener during that busy frame. A refusal re-enables the same control
(settings/containers_tests.rs:1186-1230). A subsequent down outside does not replace the retained down. An ordinary
release over the button can consume it and dispatch a new request on the now free key. Clear pending clicks when the
listener goes away or keep a non-acting listener while busy.

Suggested bucket: other, unintended retry of a persistent preference after a particular combination of keyboard and
pointer use.

Confidence: confirmed by source for the described event ordering, no execution.

Possible cover: confirm-1/l10 and approval-2/l14 share the GPUI mechanism. A common fix should cover all.

Proposed drop: none

### keys-1/l12 — A stale confirmation press can retry a refused operation when a different gesture ends on the answer

`crates/gui/farhelm-gui/src/prompt.rs:860`

Commit `41a4fb37550a18c805afa457174f65b7111eacaf` (incomplete guard for inherited pending clicks)

After a refused attempt, releasing a later press that started elsewhere over the confirmation can run it again without a
new press on that answer.

Under crates/gui/farhelm-gui/src, trace a left down on Confirm and keyboard activation while held.
prompt.rs:877-888,1097-1107 retains the same busy button. components/button.rs:1157-1165,1512 and
components/mod.rs:483-490 drop its listener. vendor/gpui/src/elements/div.rs:2340-2354,3115-3144,3265-3297 retains the
old down on a busy-frame release without an active drag. After refusal and presentation (prompt.rs:906-914,1063-1072), a
new left down elsewhere updates focus.rs:443-452. Its release over Confirm pairs with the old down but prompt.rs:856-874
uses the latest global press (focus.rs:376-386). The old click therefore passes R-45WFZ's guard. Clear pending downs on
busy transitions or bind eligibility to the button's actual down. See hosts/remove.rs:296-327 for fallible removal.

Suggested bucket: highest provisionally, unintended permanent removal can lose work.

Confidence: confirmed by source for retained clicks, no execution.

Possible cover: approval-2/l14 shares GPUI mechanics but concerns approval cards. R-45WFZ and R-VMEW7 require new
consent after refusal.

Proposed drop: none Highest route clarification: hosts/remove.rs:284-292,315-337,365-371 uses the ordinary Confirm for
deleting a disposable machine with sessions and files. The additional permanent preference answer only applies to
ordinary host removal. On Linux focus.rs:1254-1256 focuses Confirm on left down so Enter can submit during the held
press. A transient refusal leaves it retryable. A later down in empty dialog space preserves the prompt
(hosts/remove.rs:321-323). No requirement for an active drag. Search 3 reconciliation: treat approval-2/l14, keys-1/l12
and l13, confirm-1/l10 and questions-5/l16 as one pending-down lifetime defect with separate consequences.
vendor/gpui/src/elements/div.rs:3415-3430 always clears clicked_state only. The common fix must invalidate a pending
down when its listener disappears, including holds spanning the whole busy interval. Under crates/gui/farhelm-gui/src,
approvals/card.rs:1021-1064 keeps request identity and gates movement, prompt.rs:856-874 tests a global primary press
against wording, terminal/set.rs:2073 filters later downs, session_list/marking.rs:970-995 checks the current shown
offer, direct_agent/view/question_dock.rs:1746-1761 gates navigation by busy state. None associates the retained down
with a continuously available action. Keep consent changes during uninterrupted enabled presentation separate (l14 and
confirm-1/l11). Search 4 interface addendum: group approval-2/l23 with the same listener repair for
hosts/add.rs:1571-1581 (setup_frame.shown at 940-951 gates presentation only). questions-3/l15 and questions-5/l18
describe the same STOP_TURN_ID at direct_agent/view/question_dock.rs:1124-1135, busy while disconnected. Count Stop
once, separately from Skip, and distinguish removal of the whole control when inert at 1112.

### keys-1/l13 — A refused tab close can leave a press that lets a later double-click close two shells

`crates/gui/farhelm-gui/src/terminal/set.rs:2073`

Commit `cecc980991be4f5e1a4c08fe4f002985bd02caf5`

With confirmations skipped, a second shell can still be closed by the second click if its previous close failed between
the clicks.

Under crates/gui/farhelm-gui/src, terminal/set.rs:1876-1886,2060-2076,2126 keeps each close mounted by tab ID. A left
down on tab B's close focuses it on Linux (focus.rs:1254-1256). Enter closes through terminal/set.rs:731-734,2945-2986.
While B is busy, components/button.rs:1157-1165,1512 drops its listener.
vendor/gpui/src/elements/div.rs:2340-2354,3115-3144,3265-3297 retains the down without an active drag even through the
release and a complete first click on tab A. If B's close is refused and A disappears before the second click, B moves
underneath as in terminal/set/tests.rs:3987-3996. components/button.rs:1461-1474 blocks the new down only. Its release
fires B's old pending click. Invalidate pending clicks while busy or require the recorded down to belong to this
gesture.

Suggested bucket: highest, closes another running shell.

Confidence: confirmed by source for this ordering, no execution.

Possible cover: R-Z8SP5 forbids this. Shared cause with approval-2/l14 and keys-1/l12, separate click-count rule.

Proposed drop: none Corrected the copied hash against git log. terminal/set/tests.rs:3929-3956 and 4150-4181 separately
cover concurrent close requests and busy-to-refused transitions. B must remain busy through A's first release.

### confirm-1/l10 — A stale Restart/Replace press can survive an unavailable frame and fire on an unrelated release

`crates/gui/farhelm-gui/src/session_list/marking.rs:988`

Commit `4270f75cf0b99193a0d559a0186ac66bf901386e` inherits this pre-existing bar behavior in the new question decision.

Releasing while the marked action is disabled can leave it armed. A later drag ending over the enabled button could run
an unasked batch.

As in approval-2/l14, components/button.rs:1157-1165,1512-1515 in crates/gui/farhelm-gui/src drops the handler when
disabled or busy. vendor/gpui/src/elements/div.rs:2340-2354,3115-3145,3264-3297 retains an earlier down without a GPUI
drag and has no listener to clear it on that release. session_list/marking.rs:970-994 keeps START_ID while the
environment goes suspended then connected for an ended session, session_list/bulk.rs:860-876 disables on that refusal
and :1564-1600 acts on the later release without a question for tabless rows. Check a down before suspension, up while
suspended, then down outside and up over the button after resume. Clear pending presses when a handler is removed.

Suggested bucket: highest if an unintended Replace discards a session.

Confidence: confirmed by source for successive host-only updates with an unchanged ended row and mark.
session_list/marking.rs:423-427,898-902,970-994,1062-1065 retains the same marked bar and button since neither depends
on phase for mounting. components/button.rs:1177 uses the same id. prompt.rs:1266 checks presentation, not click origin.
The initial press may even be on a row with a tab eligible for the new question and the later release after the last tab
exited. No execution.

Possible cover: approval-2/l14 shares underlying GPUI behavior. Search 3 reconciliation: group these five under one GPUI
pending-down lifetime defect. div.rs:3415-3430 resets clicked_state only. The common fix should invalidate
pending_mouse_down on loss of activation eligibility, even if the same physical hold spans the unavailable interval.
Separate regression cases matter. approvals/card.rs:1021-1064 (approval-2/l14) keys by request and answer, with a
movement pause. prompt.rs:856-874 and focus.rs:376-386 (keys-1/l12) check the latest global press after refusal, which
may differ from the retained one. terminal/set.rs:2073 and components/button.rs:1461-1474 (keys-1/l13) suppress later
double-click downs, leaving an earlier down possible. session_list/marking.rs:992 (this record) requires the latest
offer presented and bulk.rs:1564-1600 may still ask for tabs. direct_agent/view/question_dock.rs:1746-1761
(questions-5/l16) blocks navigation while disconnected but Skip has no post-reconnect press check. Changing terms during
uninterrupted availability (keys-1/l14 and confirm-1/l11) is separate. “Drag” above means ordinary pointer motion, no
active GPUI drag.

Proposed drop: none
