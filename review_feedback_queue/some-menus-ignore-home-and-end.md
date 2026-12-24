# Home and End do nothing in the host, Help, update and template number-key menus

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a session's menu Home jumps to the first command and End to the last. In a host's menu, the Help menu, the update
menu and the Templates dialog's number-key menu the same keys do nothing.

## Details

Bucket: `other`. A missing convenience key. The arrow keys reach every item.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/components/menu_keys.rs:55`

the menu key context binds only Up and Down (actions.rs:522-523), so each menu must add home_end_keys
(components/menu_keys.rs:55) to its panel. Six places do: session_list/order.rs:496, session_list/marking.rs:1589,
session_list/menu.rs:1024 and 1331, session_pane/header.rs:1486 and components/submenu.rs:163. Four menus with the menu
role do not, and handle neither key elsewhere: hosts/menu.rs (role at 639; its only key handler is the toggle's, at
130), help_menu.rs (441), update_readout/view.rs (639) and templates/dialog.rs (1287). R-TB8SP
(CONTRACT/session-view.md:522-527) says the split menus follow 'the app's shared keyboard rules' and lists Home/End
among them. How to verify: open a host's menu and press End. Fix: bind Home and End in the shared menu context, so no
menu can miss them.

Reviewer's bucket suggestion: other. Reason: a missing convenience key; the arrows reach every item. Confidence: likely.
The missing handlers are confirmed by source; the unverified premise is that R-TB8SP's list is meant for every menu,
since keyboard-focus.md's menu rules name no Home or End. Possible cover: none.
