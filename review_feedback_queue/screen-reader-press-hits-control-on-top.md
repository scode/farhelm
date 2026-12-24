# A screen reader's press on a covered or scrolled-away control presses whatever is drawn at that spot

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone using a screen reader can choose a button by name and have Farhelm press a different one. If the chosen control
is scrolled out of view, or lies under a dialog or an approval card, the press goes to whatever is drawn at that spot.
That can be a permission answer, 'Always allow from \<host>' on an approval card, or a Trash button that permanently
deletes a folder at once.

## Details

Bucket: `highest`. A press on one control can give a standing approval, answer an agent's permission request or
permanently delete trashed folders, none of which the user chose. The redirect is confirmed in source. That real layouts
line the controls up was calculated, not measured, and no screen reader was run. If the overlaps don't occur, this is
high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-layers-focus-1/l7`, `gui-components-2/l1`, `gui-components-2/l6`,
`gui-direct-view-3/l5`, `gui-direct-view-3/l6`, `gui-direct-transcript-3/l5`, `gui-direct-transcript-3/l3`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-2J825 (CONTRACT/keyboard-focus.md) accepts misplaced focus from two input means at
nearly the same instant, but never "a command or destructive action the user did not activate". R-1Q5TH says the page
behind a modal dialog cannot receive clicks. R-R42A3's known gaps don't mention this.

Location: `vendor/gpui/src/window.rs:8329`

### Mechanism

1. `handle_a11y_action` turns an assistive Click into a left press and release at `node_bounds.center()` when the node
   has no listener of its own (vendor/gpui/src/window.rs:8328-8349). It checks neither clipping
   (vendor/gpui/src/element.rs:461-475 stores layout bounds that include the scroll offset but are not cut to the
   scroller) nor whether another surface is drawn there. Ordinary hit testing gives the press to the topmost control,
   with each hitbox cut to its own clip (window.rs:1217-1221, 6852-6860, 7169-7170).
2. A div with a role and a click listener offers Click (vendor/gpui/src/elements/div.rs:3774-3776). No farhelm-gui code
   registers `on_a11y_action`. The shared helper `activate_on_click`
   (crates/gui/farhelm-gui/src/components/mod.rs:457-469) relies on a screen reader's activation arriving as a pointer
   press and release.
3. Assistive technology is offered these nodes. accesskit_consumer 0.38.0 src/filters.rs:22-90 drops an off-screen node
   only when it is hidden or its parent clips children. A search of vendor/gpui/src, the platform crates and farhelm-gui
   finds no set_clips_children, set_hidden, set_modal, aria_modal or ScrollIntoView (only the Wayland window's set_modal
   call), so controls behind a dialog or card stay offered too.
4. The adapters forward a press with no visibility check: accesskit_macos 0.26.3 src/node.rs:669-687,
   accesskit_atspi_common 0.19.1 src/node.rs:1034-1045. The Windows adapter was not read.

Rules: R-1Q5TH (CONTRACT/keyboard-focus.md:87, 458) says the page behind a modal dialog cannot receive focus or clicks.
Its test, layers_tests.rs:45 (`the_page_behind_a_dialog_takes_no_clicks_and_empty_space_keeps_focus`), clicks with the
pointer only. R-2J825 (CONTRACT/keyboard-focus.md:114, 566) never allows a destructive action the user did not activate.
R-N40W8 has the user choose the permission option.

### Harm 1: a standing approval on an approval card

The region is centered on the main pane, at most 660 px wide, its top 12 px below the tabs
(approvals/region.rs:118-153), and occludes (region.rs:509). A directly integrated agent's work-group headings are Click
nodes as wide as the pane (direct_agent/view.rs:6927-6941), so a heading behind the card has its center at the card's
middle. The answer bar lays its buttons from the left with 8 px gaps and Deny pushed right (approvals/card.rs:738-765),
in the order Allow, 'Always allow on \<host> only' (for some requests), 'Always allow from \<host>'
(approvals/model.rs:1309-1333). By label length the second or third button spans the middle of a 660 px card (330 px
from its left edge). A heading whose center is level with the answer bar therefore delivers its press to a standing
permission. The button takes any left press and release on it (card.rs:803-810). Its only guard is the 700 ms pause
after the card changes (answers.rs:38, 170). A dialog button under a card is the same case:
`a_raised_layers_box_is_drawn_above_the_cards_and_an_ordinary_dialog_under_them` (layers_tests.rs) shows a click at a
covered Save answering the card.

### Harm 2: permanent deletion in Trash

A covered page control. While Trash is open, a direct agent's transcript line with a shortened path or link destination
is still a Role::Button with a click handler (direct_agent/view.rs:7069-7128, `line_control`) around a full-width line
(view.rs:6819-6822). Opening a dialog does not make the transcript inert; session_pane.rs:630 does that only for the
unavailable card. A Trash entry's Delete runs `handles.delete(target)` directly (trash/dialog.rs:1008-1085); its help
reads 'Permanently delete this folder immediately without confirming. Uncommitted or unpushed work in it will be lost.'
`TrashButton::delete` (trash.rs:535-550) sends at once unless the registry is unknown, another delete is in flight or
the entry is refused. ActionFrame and the 700 ms settle pause only require that the button was already presented as
available.

Horizontal overlap, calculated from constants: the dialog is centered (layers.rs:2624-2626) and 680 px wide
(trash/dialog.rs:93). Its body padding is 24 px (theme.rs:617), the host card border 1 px, the entry padding 12 px, and
Delete is at the right end of the entry's heading. The button therefore ends about 302 px right of the window's center
and, with an assumed width of about 57 px, starts about 245 px right of it. A full-width control in the main pane is
centered half the sidebar's shown width right of the window's center. With the default 396 px sidebar (theme.rs:647) and
the host rail expanded, which adds 164 px when there is room (R-WDYX3), that is 280 px, inside the button. With the rail
collapsed it needs a sidebar of roughly 490 to 604 px, within the allowed 296 to 656 px. Vertical overlap depends on
transcript scroll and the entry's row.

A scrolled-out control in the same dialog. A dialog's body scrolls while its notices and answers stay pinned directly
below it (components/dialog.rs, body around 505-560, footer around 650-690), so a body control below the fold has its
center in the footer's band. In Trash, with the 'Delete all' question open, that band holds 'Delete permanently' for
every reachable host, right-aligned (trash/dialog.rs:728-737; prompt.rs:1323-1333), and each host's right-aligned
'Delete all on \<host>' stays available (trash/dialog.rs:437-449, 581-587). Both end about 302 px right of the dialog's
center. A press on a scrolled-out host's 'Delete all on', which should only ask about that host, can therefore confirm
deletion on all of them. It needs a list long enough to scroll and a matching vertical offset.

### Harm 3: an answer to an agent's permission request

From the slash-command menu. A slash row registers only on_click (direct_agent/slash.rs:2442-2450,
components/option_row.rs:160-218). The menu draws all its rows and is at most 260 px tall (slash.rs:152, 2196-2212). Its
anchor is the whole prompt area, the ask bar included (slash.rs:125-127, view.rs `prompt_area`), so rows past the list's
end have centers over the activity line, the ask bar and the editor. A press on the anchor does not close the menu
(layers.rs:1634-1650). The answer button accepts the press: `option_pressed` and `option_clicked` ask only for a left
press and release at the same position on this drawing, a fully shown option and `ask_ready` (view.rs:4164-4240).
`ask_ready` allows a draft, and `ask_uncovered` says the slash menu does not count (view.rs:4267-4314). A menu open over
a waiting request is a supported state (direct_agent/tests.rs,
`the_menu_opens_above_the_editor_and_any_waiting_request`). Estimated geometry: a row is about 33 px tall and rows are 2
px apart; an answer is 23 px tall (button.rs:256-263). With enough hidden rows to reach the answers, a row's center
falls within a given line of answers in roughly two layouts of three. The center is about 230 px from the menu's left
edge, so an answer must also span that place.

From the transcript. The transcript draws every row, also those out of view (view.rs:9114-9150), and the prompt area
with the ask bar is directly under it. With the transcript scrolled up while a request waits (new output does not move
it back, R-Q76YA), these controls below the view still offer Click: a work group's heading and a recording's head
(`named`, view.rs:6764 and 6927-6941), a line with a shortened path or link label (7079-7109), and Copy table
(7356-7371). Every turn that used tools has a work group heading; a plain tool row's head has no role and so no Click.
Headings and lines are as wide as the pane, so their center is at its middle, while the answers start at its left and
take the width of their labels (view.rs:8137-8184, 8191-8210). It therefore needs answers that reach the middle: long
labels, several answers or a narrow pane. A row scrolled above the view sends its press to the session header or tab
strip; whether a harmful control can lie there was not traced.

On the Mac the route holds as far as Farhelm's and its libraries' code goes. The app starts with accessibility available
(bootstrap.rs:451). accesskit_macos uses the common filter unchanged, `accessibilityPerformPress` is allowed and sends
Click with no visibility check, and `setAccessibilitySelected` and `accessibilityPerformPick` send the same Click for a
list option (src/node.rs:668-687, 1213). GPUI's Mac window queues it to `handle_a11y_action`
(vendor/gpui_platform_macos/src/window.rs:2624-2640, vendor/gpui/src/window.rs:2136-2210).

### Lesser effects

- Wherever the center is not on the control, the chosen control silently does nothing. Behind a dialog the press usually
  lands on the veil or the dialog's box; a dialog with dismiss_on_outside_press closes. Outside a popover's surface the
  press also closes the menu (layers.rs:1634-1650).
- Other places with scrolled-out controls: popovers at components/submenu.rs:153, components/select.rs:753,
  session_list/menu.rs:982, session_list/marking.rs:1510, help_menu.rs:436, voice/overlay.rs:530, terminal/set.rs:3085,
  terminal/tunnels.rs:1477, notices_bell.rs:550, rail_notices.rs:550; dialog bodies (components/dialog.rs), with their
  answers right below; the session list's 100 px overdraw. No harmful overlap was established for these.
- The center can also miss inside a visible control. A tool call's or group's head is announced as ', expanded' or ',
  collapsed' and offers Click, but its handler returns without folding when `links.on_link(index, event.position())` is
  true (view.rs:6946-6952, links.rs:964-967). If a live link is drawn at the title's center, the press goes to the link
  and the output stays as it was. `toggle_drawer` has only this caller, so there is no other way to fold it without a
  pointer.
- A closed reply line with a shortened path or a link label is one Role::Button around the full-width row
  (view.rs:7069-7125; table rows at 7497). `toggles_line` (links.rs:956-961) opens it only when the position is on the
  label, so a screen reader's press usually does nothing. If a web link is at the center, the press reaches pressable's
  mouse listeners (view.rs:7033-7059) and opens it (a web address without a hover disclosure opens on press and release
  alone, R-Z6HX9). An open line closes unless a link is at its center. The control is not focusable and has no key
  handler. The full path and target are in the button's name, so the text is not lost. No test in direct_agent/tests.rs,
  tests/work.rs or tests/tables.rs activates such a line this way.

### How to verify

Follow an accesskit Click on a heading behind a card through the lines above. With accessibility active, open Trash with
the rail expanded and an available entry, compare the recorded bounds of a transcript line control with those of
trash-entry-delete, then send Action::Click to the line's node. Do the same for a slash row below the list's end while a
permission request waits. None of this was executed.

### Fix

In GPUI's fallback, act only when the node's own hitbox is the topmost at the point, and otherwise refuse, or scroll a
clipped node into view first. That settles the covered and scrolled-away cases. Alternatively have the shared activation
helpers register a Click listener that runs the control's own handler when it is in the usable layer and does nothing
otherwise. Marking the open dialog modal in the accessibility tree helps only with covered page controls. The drawer
head and the closed line need a Click listener of their own that toggles the fold without the position test.

### Confidence

Likely. The redirect is confirmed from source, and so are the position tests on the drawer head and the closed line.
Unverified premises: the drawn button widths and vertical alignments (estimated from label lengths and constants),
whether VoiceOver lets its user reach a control that is covered or outside its list, and whether it focuses a control
first, which could scroll it into view (that would avoid the scrolled-out case but not the covered one). Nothing was
executed and no screen reader was observed. The reviewers suggested highest for the three harms, high if the overlaps
don't occur in real layouts, and other for the two position tests.

Possible cover: none known. R-R42A3's list of known gaps names approval text missing for assistive technology, not
redirected presses, and components/mod.rs:453 states that a screen reader's activation arrives as a pointer press
without noting this case. R-G9KB0 covers only that the Trash Delete was presented.
