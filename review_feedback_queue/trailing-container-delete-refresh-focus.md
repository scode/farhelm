# Confirming a container Delete after Refresh dropped its return target also disables the promised Refresh fallback

Reviewed commit: 9a98887502508cbb1a4c667bc2ea7626d8cdcbc4

## TLDR

A keyboard user who confirms while the list changes can lose their place in Settings instead of returning to Refresh.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l15` at `crates/gui/farhelm-gui/src/settings/containers.rs:383-430`.

Commit `9a98887502508cbb1a4c667bc2ea7626d8cdcbc4` (pre-existing at 674024b484755eecc70384d5092f81839272bf68, which edits
this listing, its Delete completion and focus test)

Added the platform premise and exact test branch after checking the shared helper. Under
crates/gui/farhelm-gui/src/settings/, follow containers_tests.rs:768-815 with Refresh pending, focus on one Delete and
another row's inline question open. settings/tests.rs:5799-5803 models macOS click focus for AnothersQuestion, but
:5811-5816 closes only by Escape. prompt.rs:887-899 closes before running the confirmation action, and :1517-1535 runs
the answer observer before redraw. Let the answer drop the focused row while retaining the one being deleted. Confirm
instead of cancelling, with deletion still pending at the next frame. containers.rs:383-430 requests Refresh on answer
but sets deleting, disabling Refresh at :558-559 and all Deletes at :519. components/button.rs:1493-1510 omits focus
tracking on disabled buttons. focus.rs:881-903,920-923,2223-2228 discards the one-frame target and falls back to general
recovery. The later success removes the row without requesting focus recovery until another read. Use busy focusable
buttons and request recovery on successful removal as in tensorlake_sandboxes.rs:420,518,585. Check the confirmation
branch as well as cancellation.

Suggested bucket: other, keyboard navigation disruption, no unintended deletion established.

Confidence: confirmed by source for losing the named target, exact fallback depends on layout. No execution.

Possible cover: R-DNXMR, R-F17SX and R-RW94D. Distinct from sandboxes-1/l4, with no second list or covering dialog
required.

Proposed drop: none
