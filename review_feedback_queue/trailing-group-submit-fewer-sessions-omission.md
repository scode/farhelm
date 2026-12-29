# New group can submit fewer sessions before the omission warning reaches the screen

Reviewed commit: 37c709146a60921c32498c254c3b6e840f0a2cb6

## TLDR

Pressing Enter as another session disappears can create a smaller group and clear the marks before the user sees that
the selection changed.

## Details

Review navigation-2/l4 at 37c709146a60921c32498c254c3b6e840f0a2cb6

crates/gui/farhelm-gui/src/session_list/rename.rs:542–560 mutates the target list on a push before notifying the view.
The dialog and field Enter paths (272–273,512) and Create (896) call save, which checks only availability and saving,
then clones the current subject at 604 and sends it at 614 via 427 and session_list/groups.rs:1007–1017. A partial
removal keeps Create available. The message at 828–853 need not have been presented. Dispatch clears marks at 644–648
and success closes the dialog. Compare the last presented targets with the retained set on every activation, withholding
a changed submission until shown. Check the event ordering without settling between push and Enter, unlike the
groups_tests.rs cases.

Suggested bucket: other, a narrow race affecting organization. Confidence: confirmed from source and R-TS3VJ's input
ordering.

Possible coverage: R-YF39B requires omission and disclosure. R-DT3YT requires shown targets. R-NX2GG does not establish
trivial reversal here, as moving members can remove their former groups and order.
