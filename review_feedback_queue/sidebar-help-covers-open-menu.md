# Hover help from a sidebar row is drawn over an open session, host or notification menu

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Open a session row's menu (or its notification list, or a host's menu), which flies out just right of the sidebar, then
rest the pointer on that row or one just below it for a third of a second. The row's 310-pixel summary card appears in
the same strip and covers the menu until the pointer moves off the row. The rail's own help correctly stays hidden in
the same situation.

## Details

Bucket: `other`. A temporary visual obstruction. Moving onto the menu takes the card down.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-layers-focus-2/f2`, `gui-layers-focus-1/l5`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-2XVX8 says row hovers sit just right of the sidebar but does not mention or accept
covering a menu.

Location: `crates/gui/farhelm-gui/src/layers/beside.rs:177`

layers/INTERNALS.md R-3Q60E: 'An open popover keeps its space. If the preferred card would cover it, try above, and hide
the card for that frame if the popover still needs the space.' HelpEdges::place (beside.rs:157-184) handles Beside, Rail
and in-page List together: Rail checks clears_panels, List uses keep_clear, Beside falls to `_ => Some(placed)` without
looking at self.panels, which layers.rs passes in. The tooltip is the top rung, so the card is painted over the menu.
Beside is what session rows (session_list/row.rs:368), their marks, the bell (notices_bell.rs:341), group headers
(groups.rs:283), attention rows (attention.rs:912-916) and Hosts rows (hosts.rs:1060, 1350) ask for. The menu and the
question a row's command asks share one anchor placed Anchor::beside (session_list/menu.rs:326-332): left at the menu
button's right edge + 10, top at its top - 4 (popover_origin). The card is centred on the hovered row with its left 6 px
past the sidebar's right edge (beside.rs place). On the menu's own row the card therefore spans the height where the
menu starts, and both occupy the strip right of the sidebar, so they overlap whenever the window has room for beside
help. A popover has no veil and does not occlude the sidebar, so rows still get hovers. The user cannot click a hidden
item by mistake: moving onto the menu leaves the row and takes the card down. Ordinary help has the same omission
(vertical_panels is empty unless the placement is Below). Tests: none covers this. menu_tests.rs:405 and 1090 and
help_menu/tests.rs:449 hover items inside the open menu; host_rail/tests.rs:395 hovers the rail button;
summary_tests.rs, row_tests.rs, groups_tests.rs, notices_bell/tests.rs:341, attention/tests.rs and sidebar/tests.rs
hover with no menu open. order/tests.rs:122 (the_open_sort_menu_keeps_its_space_when_its_toggle_is_hovered) covers the
rule for Below placement, host_rail/tests.rs:395 for Rail; the same check is what Beside lacks. R-3Q60E's cited test
covers only Tall placement, and mute_help_leaves_the_open_submenu_clear only Menu placement. Verify: click
session-menu-b, hover session-row-b past HOVER_DELAY, compare tooltip-card with session-menu. Fix: use keep_clear for
Beside as for List, and check panels for Ordinary. Established by source reading; not executed.

Reviewer's bucket suggestion: other - temporary visual obstruction. Confidence: confirmed (source and geometry).
Possible cover: R-2XVX8 says row hovers sit just right of the sidebar, but does not mention or accept covering a menu.

More users of the Beside placement: the filters (session_list/filters.rs:767, 777) and hosts.rs:1381 and 1415.
`place_menu` and `place_tall` do check open panels. `hover_began` (tooltip.rs:504) doesn't look at open layers, and
opening a menu only puts away the help already showing (layers.rs:1407-1409). R-N5WFK (layers/INTERNALS.md) states the
rule for this case directly: "A beside candidate must clear the other open panels."
