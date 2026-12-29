# A separate click before the first sweep redraw can still run the old marked bar’s actions

Reviewed commit: 60c1971f4913b4144c4b929c857758306536184a

## TLDR

A fast follow-up Delete can run on only the sessions common to the old and new selections before the released selection
has appeared. The bar promises to ignore that click.

## Details

Review navigation-4/l4 at 60c1971f4913b4144c4b929c857758306536184a

Static source analysis only. Paths under crates/gui/farhelm-gui/src. session_list/pin_drag.rs:934-937 explicitly permits
a whole gesture between frames. At 1533 the first movement calls session_list/marking.rs:709-718, which clears the
action frames. prompt.rs:1491-93,1543-47,1555-57 shows that clearing the slot leaves already shown Rc clones valid.
Unlike Clear at marking.rs:1246, handlers at 600,1118-20,1161-62 test only those clones. pin_drag.rs:987-1005 prevents
the sweep release itself but resets on a separate click. vendor/gpui/src/window.rs:6844-47,6965-68,7174-85 dispatches
mouse events to existing listeners without a dirty redraw, and vendor/gpui/src/elements/div.rs:3154-55,3280-3308 records
and consumes a press on that same frame. session_list/bulk.rs:1466-1497 intersects old targets with current marks and
can dispatch without a question (ordinary tabless exited target, session_list/delete.rs:428-435). Verify by tracing
these paths when the two sets overlap. Gate all bar callbacks on the current post-sweep presentation, as for Clear.
Cover a distinct follow-up click before any redraw, not just the sweep release or a key after redraw.

Suggested bucket: other. The early action violates R-AE8SZ, but is restricted to still-marked targets on the visible old
bar. No loss beyond the clicked targets established. Confidence: confirmed by source, timing-dependent, no runtime
observation.

Possible coverage: CONTRACT/helm-connection.md R-5NHH8 generally permits early input but CONTRACT/session-list.md
R-AE8SZ specifically requires “The bar's controls need a newly shown frame.”
