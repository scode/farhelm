# A shorter session title can move Pin into Mark read’s click area

Reviewed commit: 88c87376a5b051929dfade62fa37c87a30f03a4a

## TLDR

Likely, based on source inspection. A click intended to mark a session read can pin it instead while its menu closes.

## Details

The independent checks could not establish whether R-2805S allows a click after the header moves every item together.
R-5NHH8 and the reversible-action exception may apply. The demonstrated result is Pin, not a destructive choice.

### Evidence at the reviewed revision

The independent checks could not establish whether R-2805S allows a click after the header moves every item together.
R-5NHH8 and the reversible-action exception may apply. The demonstrated result is Pin, not a destructive choice.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/l1` at `crates/gui/farhelm-gui/src/session_list/menu.rs:1078`.

Revision after menus-2/l3. crates/farhelm-helm/src/agent_requests.rs:563-604 permits a title change. Under
crates/gui/farhelm-gui/src, session_list/menu.rs:497-499,1073-1081,1349-1355 keeps adjacent handlers on a fixed-position
menu while deferring closure. Compare the reverse of session_list/menu_tests.rs:781-805 in a tall window. One fewer line
at components/menu_header.rs:145-154 moves Pin over the bottom of the preceding item. session_list/pins.rs:311-315 sends
without a frame check. Reject clicks on the closing frame. Withdrawing the group and destructive examples. Local editing
is modal through save (session_list/rename.rs:454-500, settings/editing.rs:1160-1179) and
crates/farhelm-helm/src/ui_channel.rs:1107-1121 flushes before reply. No independent producer established for those
renames.

Suggested bucket: other, reversible pin.

Confidence: likely from source, timing not observed. Highest would require a demonstrated path shifting an enabled
unconfirmed Delete past its guard.

Possible cover: menus-2/l3, R-5NHH8 qualified by R-YT23K and R-2805S.

Proposed drop: none.

### menus-2/l3 — Header reflow can move Pin under Mark read after a session rename, but group and custom rename routes remain unproven

`crates/gui/farhelm-gui/src/session_list/menu.rs:1078`

Commit `88c87376a5b051929dfade62fa37c87a30f03a4a` (menus-1 l1)

An open menu whose title loses a line can act on a different command at the same pointer position.

Supplement to menus-1 l1, not a separate issue. Source under crates/gui/farhelm-gui/src. A session rename via
crates/farhelm-helm/src/agent_requests.rs:563-604 can change only the title. session_list/menu.rs:1073-1081 keeps
handlers during deferred closure. At :1166-1180,1349-1355 Mark read and Pin are adjacent with no separator. A
top-anchored panel that shrinks by one header line moves the Pin hit area over the bottom of Mark read
(components/menu_header.rs:145-154, components/menu_item.rs:356-370,384-388). session_list/pins.rs:311-315 closes then
sends without checking the frame. Invalidate handlers at height change per R-2805S. Normal group rename closes the menu
first and waits for save (menu.rs:596, rename.rs:454-500). Settings holds custom saves (settings/editing.rs:1160-1179).
crates/farhelm-helm/src/ui_channel.rs:1107-1121 flushes changes before reply. A reset closes menus. No established route
to concurrent group/custom rename and destructive overlap. Verify by reviewing pointer dispatch on the changed draw.

Suggested bucket: other for the demonstrated reversible command class.

Confidence: likely, pointer timing not observed. A demonstrated shifted Delete with skipped confirmation could be
highest.

Possible cover: menus-1 l1, R-5NHH8 qualified by R-YT23K and R-2805S.

Proposed drop: none Revision: isolated the session example to the commit introducing header_drawn. In a tall window a
context menu at a fixed point (menu.rs:497-499) need not shift to fit. For a live unmuted row (seen.rs:102-110) one lost
line moves the next contiguous item into the prior hit area. components/menu_item.rs:312-323,464-467 checks shown
highlight only on keyboard, components/mod.rs:484-488 forwards ordinary mouse clicks. The group layout also has no
separator (:1446-1474). For Stop to Delete, one needs more than 9 px of header shrink to span
components/menu_separator.rs:14-18. The custom catalog lookup is outside the row (harness.rs:23-30), but failed rereads
retain the previous entries (crates/farhelm-helm/src/ui_channel.rs:496-504). No ordinary concurrent rename producer
established. The user-facing impact should be judged from the reversible session example unless further evidence
emerges.
