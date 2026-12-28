# Enter can quick-launch the newly drawn mark before the user sees it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Enter on Quick launch can start a different template, or start a session while the row still offers to mark a template.

## Details

### Source from `templates/l5`

Change under review: ee84ca942deeefc356ee417e9ffa13c039938111

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1056`

In crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1056-1065 each render replaces quick_name.
vendor/gpui/src/window.rs:7249-7255 redraws a dirty window before dispatching a key, without presenting it (R-TS3VJ). A
pushed mark change followed by Enter on the highlighted row thus gives :571,753-767,797-801 the unshown name.
templates/rows.rs:201-211 then sees the new mark agree and dispatches it. The added test at
session_list/quick_switcher/tests.rs:2125 exercises a click with no redraw. Check Enter after a dirty draw before
presentation and admit only the last shown target or refuse until presented, including the no-name case.

Suggested bucket: high, unintended real session launch. Confidence: confirmed by source, no execution.

Possible cover: CONTRACT/helm-connection.md R-5NHH8 and R-XRNS6 allow early input generally, but R-YT23K preserves
explicit guards and R-DMFYA specifically binds the target to the row. prompt/CONTRACT.md R-DT3YT and R-TS3VJ distinguish
presentation from rendering.

Proposed drop: none

Synthesis revision: store.rs:51-54 notifies on pushed changes. quick_switcher.rs:1056-1066 overwrites the same field
both pointer and keyboard handlers consult. templates/rows_tests.rs:323-379 supply the previous name directly, and
quick_switcher/tests.rs:2125-2164 deliberately prevents the intervening draw. They catch a live mark lookup but cannot
catch a dirty draw replacing the saved name. R-TD05W (templates/CONTRACT.md:238-245) and R-DMFYA require preserving the
row's named choice. The relevant distinction is between two different names, not changed contents of the same named
template.
