# Shift+Tab to the row menu hides it when the preceding Replace question fills the list viewport

Reviewed commit: 2ae26b43862fadc1a53e51efdbe03ac0d3cbf1b1

## TLDR

In a small window with two adjacent Replace questions, tabbing through one can show only its neighbor, hiding the
control the keyboard will operate.

## Details

Review agent-1/l3 at 2ae26b43862fadc1a53e51efdbe03ac0d3cbf1b1

Static analysis. crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs:2162 establishes that a refusal leaves the
queue running. lifecycle_tests.rs:3636-3687 establishes that a row with its question can exceed the viewport, but
exercises ordinary neighbors. session_list.rs:841-862 always reveals the previous item for a row control above its own
question if that previous item is clipped. For two tall rows, focus the second row's menu with the first above the
viewport. GPUI 0.3.0 src/elements/list.rs:666-694 sets the top to the previous item's start, hiding the second row
entirely. The analogous next-item branch aligns a measured tall neighbor's bottom. The focused-control fallback is
skipped and :819-821 suppresses correction. Check the same keyboard traversal with both questions present. Bound
neighbor reveal by the focused control's visibility, exposing just the adjacent edge for Tab. The previous-row branch
now takes precedence where the old code would reveal below instead.

Suggested bucket: other, occasional keyboard disorientation. No loss established. Confidence: confirmed from source for
the scroll calculation. Synthesis qualification after checking focus-4's overlapping lead: the two-row layout is
inferred, not measured. replace_yolo.rs:174-189,322-337 preserves separate open questions by source and keeps row-origin
ones on listed rows even if selected. lifecycle_tests.rs:3636-3687 asserts a single oversized row at MIN_WINDOW_SIZE and
Shift+Tab from Cancel to menu. With two such rows and initial reveal frames spent, the previous index is at or before
the viewport start when the second row's answers are visible. vendor/gpui/src/elements/list.rs:666-694 therefore anchors
to the previous row at offset zero regardless of its measured height. Its layout can retain offscreen focus
(:1227-1249). session_list.rs:914-948 only re-reveals a returning focused answer or a pending initial reveal, neither
applies to the menu. focus.rs:2060-2104 operates on registered scroll regions. No child autoscroll request found for
that menu. Unverified: actual adjacent heights and end-to-end focus after layout, especially for the forward direction
which depends on the neighbor's measured height. No unseen activation claimed. Clarification: verified conditional
production path for backward traversal. Only the preceding row must fill the viewport. In
crates/gui/farhelm-gui/src/session_list, bulk.rs:760,1742-1799 passes then(false) and advances after each Replace.
replace.rs:534-543,563-572,593-598 asks on that row before advancing. Two adjacent eligible ended sessions refused for
YOLO therefore can retain separate questions without any host setting change (replace_yolo.rs:322-337). With initial
reveals over, scroll to the second question, then Shift+Tab from its Cancel to the menu as in
lifecycle_tests.rs:3654-3668. The previous item is above or at the current top. session_list.rs:841-862 takes the
previous branch independent of the second row's height. vendor/gpui/src/elements/list.rs:666-694 resets the offset to
zero. At :1070-1115 the preceding item is laid out at actual height. At :1227-1249,1290-1296,1365 an offscreen focused
item is appended after it and clipped to the viewport. Thus even retaining keyboard focus does not keep the menu
visible. This requires no external service behavior or measurement of two tall rows together. The single-row geometry is
the minimum-window case asserted by lifecycle_tests.rs:3636-3687 (bootstrap.rs:66,204). Exact platform dimensions, the
forward case and any ensuing key action were not observed. This narrows the earlier two-tall-row premise. Focus-4/l2
covers a different entry to the same neighbor logic.

Possible coverage: R-1QBY8, R-ZQ9X6, R-W4PPP

### Related report from focus-4/l2

Moving from the terminal to the session list can leave the keyboard on an invisible session and require an extra M to
reveal it.

Review focus-4/l2 at f41b21b5ef29583d5a6f8752f2f30776498095d9

The prior missing premise is resolved by vendor/gpui/src/elements/list.rs:665–695. With the open session first and a
measured second row taller than the viewport, the shortcut in crates/gui/farhelm-gui/src/main_view.rs:288–294 and
session_list.rs:985–990 places the first row at the top and focuses it. On the new focus, session_list.rs:816–858
records the focus and reveals the next row, checking for a question only on the focused row. GPUI sets goal_top to row
2's bottom minus the view height, strictly past the first row, and saves that offset. There is no subsequent correction
for unchanged focus. session_list/lifecycle_tests.rs:3636–3686 describes the minimum-size layout with the second row's
question still open after choosing the first session. It checks traversal starting on the second row, never the shortcut
to the first. Compare the first button's settled bounds with the list in this layout, as required by R-59R82. Limit the
neighbor scroll so the focused control remains visible. M rechecks visibility separately at session_list/row.rs:594–598.

Suggested bucket: other, recoverable keyboard navigation failure in an uncommon layout Confidence: confirmed by source
for the measured tall neighbor layout, no execution

Possible coverage: none
