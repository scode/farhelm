# New session named X can open for a template query entered before mouse release

Reviewed commit: 5ea74257e6244e655c89930c36beeaa78867b304

## TLDR

Finishing a template search during a click can open New with the search syntax as its name. Debug builds can instead hit
an assertion.

## Details

Review launch-2/l10 at 5ea74257e6244e655c89930c36beeaa78867b304 (pre-existing in #6575's New handoff)

In crates/gui/farhelm-gui/src, session_list/quick_switcher.rs:489-490 and components/option_row.rs:205-222 leave focus
in the input. Trace a press on New session named tl, typing the colon and releasing before redraw.
vendor/gpui/src/window.rs:7255-7258 draws before key dispatch, while :7174-7176 uses the rendered frame for mouse
events. quick_switcher.rs:812-820 updates selection but :1247-1253 captures no name. At :1030-1044 pick_new reads the
new text, which fails shows_new_row at :1359-1361. R-NS099 and R-3MAZA require the shown name and no New for template
queries. Bind pointer activation to the shown name and reject a changed or absent row. This is separate from the marked
template shortcut and never directly launches.

Suggested bucket: other, narrow ordering with incorrect editable prefill. Confidence: confirmed by source for this event
order.

Possible coverage: R-5NHH8 on background updates does not address editing the query.
