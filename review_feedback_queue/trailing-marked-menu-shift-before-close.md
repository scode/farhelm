# Bottom-edge marked menu can move bulk Delete onto Pin as one session becomes unread

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

Likely, based on source inspection. If the menu moves before it closes, a click meant for Pin or Stop can instead delete
or replace the marked sessions.

## Details

The reviewer traced this behavior to an earlier change, c1163ff06cd61d3aacae8b8e65c0aca51ee1bdd7. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, c1163ff06cd61d3aacae8b8e65c0aca51ee1bdd7. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/l12` at `crates/gui/farhelm-gui/src/session_list/marking.rs:1486`.

Commit `c1163ff06cd61d3aacae8b8e65c0aca51ee1bdd7` (pre-existing combined menu, still reaches the #6177 admission path in
67e8869c9edc3eddd99c493bf1c82e91d66a0e25).

Source under crates/gui/farhelm-gui/src. Two ordinary unpinned tabless running sessions, one read and one unread, with
stable order. Right-click low in the window so the menu fits only by shifting up (session_list/marking.rs:1142-1156,
layers.rs:431-433,2958). New activity on the read row leaves both unread. marking.rs:286-316,751-775,1524-1537 drops
Mark unread and defers closing but still draws the shorter panel. Delete immediately above the divider and Pin moves
down into the former Pin area (:1497-1509,1597-1624). status.rs:315-325,341-345 keeps Running unchanged.
bulk.rs:437-454,1087-1124 excludes the activity stamp. prompt.rs:1292-1300 thus reuses the presented Delete action, and
marking.rs:1486-1492 accepts it on the changed draw. Both rows pass bulk.rs:1188-1195,1216-1220. Compare the
changed-draw click in groups_tests.rs:275-278. Suppress marked menu commands on the closing draw as RowMenu::unchanged
does. Revision: confirmed original combined-menu commit by history. layers.rs:2958-2965,3047-3062 recomputes
y=min(pointer y, bottom minus measured height) on each draw. With space above, both menus fit and stay clamped to the
bottom. A single Mark unread entry with one description line uses about 47 px
(components/menu_item.rs:62-68,355-370,383-389) versus 9 px for the divider (components/menu_separator.rs:14-18). Thus
the upper part of old Pin lies inside new Delete. The shown-highlight guard at components/menu_item.rs:312-323 applies
to keyboard only, :464-467 and components/mod.rs:484-488 pass mouse clicks. Keep the read session unselected so output
remains unread, and use an order unaffected by the update.

Suggested bucket: highest, session loss.

Confidence: likely from source, no pointer timing observed.

Possible cover: R-3VDST. R-2805S specifically addresses individual menus. R-5NHH8 permits early delivery but does not
specifically address movement onto unconfirmed bulk Delete.

Proposed drop: none.

### confirm-1/l17 — A timed mute expiring can move marked Restart/Replace onto Stop before the menu closes

`crates/gui/farhelm-gui/src/session_list/marking.rs:1436`

Commit `4270f75cf0b99193a0d559a0186ac66bf901386e` inherits the combined-menu race on the new batch consent path.

A click intended to stop work can start replacements and discard the original sessions without asking.

Use two pinned, exited, tabless, copyable sessions with no resume offer, one timed mute, ordinary hosts.
CONTRACT/session-list.md:834-844 keeps pins stable. crates/farhelm-helm/src/session_mute.rs:137-187 covers automatic
expiry. Under crates/gui/farhelm-gui/src/session_list, marking.rs:286-316,423-427,447-459,1142-1156,1416-1456,1524-1537
now drops Unmute below Stop while keeping Start first. A bottom-clamped panel moves down by one description-bearing item
(layers.rs:3047-3062 and components/menu_item.rs:62-68,355-389 relative to src), putting Start over old Stop.
marking.rs:751-775 defers closing. status.rs:416-437 and bulk.rs:412-454,678-699,836-856 exclude mute from the unchanged
offer. prompt.rs:1292-1300 therefore preserves presentation. No tabs means no question (delete.rs:333-335).
marking.rs:1436-1441 does not require a still-open unchanged menu and bulk.rs:1542-1600 admits both. Suppress
changed-draw activation for the whole menu. Check the old Stop coordinates after a modifier redraw, before another
frame.

Suggested bucket: highest, unintended retirement of original sessions.

Confidence: likely by source. vendor/gpui/src/window.rs:7251 draws before key dispatch, app.rs:2483-2519 runs deferred
closure but only tests force dirty redraw, window.rs:7169-7183 uses the rendered listeners for subsequent mouse input.
Both pointer events must arrive before the next frame. No runtime observation.

Possible cover: same menu defect as menus-1/l12, consolidate with a second regression case. R-5NHH8 allows early input
but does not specifically address shifted destructive commands. R-3VDST.

Proposed drop: none Search 6 verification: Stop exists and is selectable for both Exited rows. Use registered
non-session-owned hosts. session_list/environment.rs:125-135 returns Plain, marking.rs:447-459,684-687,1456-1487
includes Stop and disables only on unavailable. bulk.rs:1087-1124 includes nonretired Exited rows, :1066-1083 returns no
exclusion for Plain and :1129-1144 returns None as soon as a target lacks an exclusion (Option ?). No live status
requirement for this menu. CONTRACT/session-list.md:566,680-686 also places the controls together. The user need only
click the displayed item. No claim that these sessions have work left to stop.

### Related checks

confirm-1/l16 (crates/gui/farhelm-gui/src/session_list/marking.rs:1486). [could be highest] Duplicate of menus-1/l12 for
Delete, refuted for the same example on Restart/Replace. Session loss possible for Delete. Under
crates/gui/farhelm-gui/src, session_list/seen.rs:102-110 and status.rs:315-345 change the metadata offer but preserve
Running. marking.rs:751-775 defers close, :1524-1537 draws the shorter panel. bulk.rs:437-454,1087-1124 and
crates/farhelm-proto/src/lib.rs:3562-3569 exclude activity from that tabless Delete snapshot. prompt.rs:1292-1300 reuses
its presentation. marking.rs:1486-1492 and bulk.rs:1185-1220 check neither the menu's closure nor geometry. GPUI
window.rs:7251 can install listeners on a key redraw. The changed-draw path at groups_tests.rs:275-278 is synthetic, so
retain the owner's timing qualification. No stale pending down or keyboard focus mismatch required. Ordinary Running
rows with a terminal exclude Start at marking.rs:423-427 and proto lib.rs:1559. Do not merge with l10, l11 or l13 or
queue a second Delete report. Correction: supersedes mistaken summary copied from the adjacent l17 lead when marking the
duplicate's possible severity. l17 remains a separate regression case.
