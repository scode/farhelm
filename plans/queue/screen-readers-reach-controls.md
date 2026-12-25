# Every control and window can be reached and read

Everything in these parts of Farhelm works without a mouse: long failure texts, notification lists and the notices
window scroll from the keyboard, and you always see where you are in a menu. A screen reader says which controls are
unavailable, why, and what a quick-launch sequence will do, and it can't lead your typing behind an open dialog.

## Goal

- With New session open and a failure message too long for its area, Tab reaches the area and the scroll keys show the
  rest.
- Arrowing through a session's or host's menu, you see a focus ring on an unavailable command too. It still has no
  filled highlight.
- A screen reader reports an unavailable button, checkbox, menu command, list or choice as unavailable, everywhere in
  the app.
- In a menu, a screen reader user hears what a sighted user can read in the hover help: why Suspend is unavailable, and
  that Adopt resets the host's permissions and clears its saved credentials and tunnels.
- During a quick-launch sequence a screen reader finds one status whose name holds everything the pill shows.
- With a dialog, a menu or a question over the page open, a screen reader's attempt to focus something behind it leaves
  focus there, on the control that had it. A question drawn in the page or in a form holds focus in no such way.
- The sidebar's notifications panel and a session's notification list can both be scrolled to their ends by keyboard,
  whatever their entries hold.
- Open-Source Notices opens ready to scroll: Page Down, End and the other scroll keys move the text.
- A click on empty space puts away help that keyboard focus had shown, also in a dialog that keeps focus on such a
  click.

## Outcomes

- `focus-help-stays-after-empty-space-press.md` (`fix code`, PR 1). Put focus help away from the window-wide press
  listener, with a test that presses empty space. **Size gate:** over about 100 lines (code, tests and docs, not
  counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back
  to the maintainer.
- `screen-reader-focus-escapes-open-dialog.md` (`fix code`, PR 2). Refuse or undo a focus move that lands outside the
  open dialog, or hide the page behind a dialog from assistive technology.
- `unavailable-menu-item-shows-no-focus.md` (`fix code`, PR 3). Draw the keyboard ring on a focused unavailable item
  too, in a color visible without the fill, and keep it unfilled.
- `menu-help-never-reaches-screen-readers.md` (`fix code`, PR 4). In the shared menu item, use the help as the spoken
  description when there is none and add it when it says something else. Or give the three items visible descriptions
  with the reason and the consequence.
- `unavailable-controls-read-as-available.md` (`fix spec+code`, PR 5). Set the disabled state in the shared button, menu
  item, checkbox, select and option components, through one helper on the existing accessibility hook or a small builder
  in vendored GPUI. A rule states the behavior; the entry names R-R6TZG.
- `launcher-failure-text-not-keyboard-scrollable.md` (`fix code`, PR 6). Ask for the notices stop whenever the launcher
  shows a failure, or have every dialog add it when its notices overflow. The plan the entry says to wait for,
  `questions-need-a-fresh-click`, has landed.
- `notifications-panel-not-keyboard-scrollable.md` (`fix code`, PR 7). Give the panel the shared keyboard scrolling
  keys, ideally together with the session bell's list, or make its body a keyboard stop.
- `notices-window-not-keyboard-scrollable.md` (`fix code`, PR 8). Give the list the app's shared scroll stop, focused
  when the window opens, with a test that Page Down and End move the text. **Size gate:** over about 100 lines, counted
  as in the first item, execution blocks and brings the item back to the maintainer.
- `quick-launch-pill-silent-to-screen-readers.md` (`fix code`, PR 9). Give the pill one accessible name made of its
  label, queued entries, the word being typed, candidates and hint, with names spelled as shown, and check it in the
  sequence tests. **Size gate:** over about 100 lines, counted as in the first item, execution blocks and brings the
  item back to the maintainer.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided on 2026-12-24:

- "Should everything work with only the keyboard, and be read out by a screen reader?" "Fix them all": "Includes telling
  screen readers which controls are unavailable, everywhere (about 120 lines and an addition to the interface toolkit)."
  Applies to PRs 2 to 7.
- PRs 1, 8 and 9 were recorded without asking, because existing rules already say what must happen.

Planner's choices, each open to a better reason found while building:

- PR 2 undoes the move after the next frame instead of hiding the page. It is a few lines in the coordinator that
  already repairs focus after each frame. Hiding the page would need a new GPUI layer and care for approval cards, which
  stay usable over a dialog (R-1Q5TH). The page can therefore still be read out behind a dialog.
- PR 2 returns focus to the control that had it, not to the one closest to the page control. The closest one could be a
  destructive answer.
- PR 2 covers every layer that keeps Tab inside it, not only what the layer manager calls a dialog. Questions beside a
  control and the SSH sign-in question are popovers there, as menus are, so telling them apart would take extra state.
  The layer manager already knows which layers trap Tab. R-KR9GC asks for the same in menus, so no gap is left. The
  lists that let Tab through may still be left, which closes them (R-K4XZ4, R-Z7T07).
- PR 2 also stops a key pressed before the undo. R-2J825 allows misplaced focus in such a race, but never a command the
  user didn't activate. Farhelm's own keystroke interceptor sees every key first, so this needs nothing in GPUI.
- PR 4 takes the shared form. It also covers menu commands not named in the entry, and it leaves the visible
  descriptions alone, which `host-setup-questions-hold` compares to decide whether an open host menu changed.
- PR 5 adds a builder to vendored GPUI. The existing hook runs only while a screen reader is connected and isn't in the
  record that tests and the automation bridge read, so its effect would go untested.
- PR 5 follows what is shown. A busy button counts as unavailable, and so does a main action that would be refused now
  (Launch while something is missing). The latter still takes a press, which says why nothing happened. A control that
  ignores a press but keeps its ordinary look stays as it is, such as a row's drag grip while the row is busy.
- PR 5 adds the word "unavailable" to names on Linux, where the state isn't passed on for most controls. Asked "How
  should the Linux app tell a screen reader that a button or menu command is unavailable?", the maintainer chose "Add
  the word "unavailable" to the spoken name on Linux" (2026-12-24).
- On a Mac, the library stops reporting an unavailable option as selected, such as the highlighted search result in New
  session. That would take away something a screen reader says today. So for an option that is both, the Mac app keeps
  the selected state and adds the same word to the name. This is independent of the choice for Linux.
- PR 6 opts in the launcher's notices whatever they hold. One line of condition fewer, and the frame already drops the
  stop while the notices hold a control.
- PR 7 makes both lists' bodies a scroll stop. Page keys alone would not work: focus starts on the layer around the
  panel, and on a Mac Tab doesn't reach buttons by default (R-HHRNV). The bell's list is included because it shares the
  panel's code and is a named gap in the rules.
- Fixes of more than about 40 lines each have their own PR, and no two of the others change the same code.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-R6TZG.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/` unless they start with another top-level directory.

### PR 1: Any press puts focus help away

`root` in `focus.rs` has a window-wide capture listener for presses that calls `note_input(false, …)` and `note_click`.
Only `layers::pointer_pressed`, wired on controls that have help, puts help away.

Call `layers::pointer_pressed` from that listener too. On empty space nothing is hovered, so it only puts the tooltip
away. Over a control with help it does what the control's own press listener (`components::with_hover_help`) does today.
That listener is then redundant: remove it, so that one place holds the rule. Keep it if the existing hover help tests
need it, since a repeated call for one press changes nothing. Correct the docs of `pointer_pressed`, `focus_drawn` and
`with_hover_help` where they say which press counts.

Test in `components/tests/hover_help.rs`: in a dialog that keeps focus on an empty click, Tab to a control, wait for its
help, press the dialog's empty space: the help is gone, focus stays, and the help stays down until focus lands again.
Repeat with the press during the wait: no help appears. Add the test to `enforced_by` of R-MJM9P.

Rules: R-MJM9P, R-QA2VK, R-42WBP, R-8JZA6.

### PR 2: Focus stays in the open dialog

A screen reader's focus request goes straight to GPUI's `Window::focus` (`vendor/gpui/src/window.rs`,
`handle_a11y_action`). `settle_home` in `focus.rs` runs after every frame but returns at once while a layer that holds
focus is open.

In that branch, use `layers::focus_is_where_dialogs_allow`, which already accepts the topmost dialog, layers above it
and approval cards. Change where it starts: at the topmost layer that takes focus and traps Tab, as `layers::trap` finds
it, instead of the topmost `Kind::Dialog`. That covers dialogs, questions beside a control (`layers::open_anchored`),
the SSH sign-in question and menus. A menu and its submenus count as one, so start at the menu the chain began with.
Lists that let Tab through and popovers that never take focus are passed over, as `trap` does. Rename the function to
match. Its other users, `focus::invariant_violation` and the Templates dialog's leave question, then get the same
stricter check. Then:

- Allowed, with such a layer open: remember the focused handle, weakly, in the window's focus state.
- Not allowed, and the focus the frame was drawn for is still current and drawn: move focus back to the remembered
  handle if a place the check accepts still contains it, otherwise call `recover`. Then call `reveal_focused`. Make the
  return with `Move::Recover`, so that a stray request doesn't also drop a pending move (R-RW94D). The "still current
  and drawn" condition keeps a layer that opened after the frame out of it: its start isn't drawn yet. Focus lost
  altogether needs nothing new: the focus-lost listener already recovers it.

A key can arrive before that. GPUI draws a changed window before it dispatches a key, but the undo is queued to run
after that draw. So `intercept` in `actions.rs` makes the same check right after `focus::note_press`: in the "not
allowed" state it returns focus the same way and treats the key as swallowed. An armed key capture and a dictation
cancel still get the key first, as for other swallowed keys. Checking after `note_press` means the key's repeats count
as held from elsewhere (R-TJPYT). Share one function between the two places. Text that an input method commits without a
key press isn't covered; R-XBPQ5 states that.

Tab, clicks and Farhelm's own moves can't cause this state, so nothing else changes. Correct the docs of `settle_home`,
`intercept`, the renamed check and `focus::invariant_violation`, that function's message ("a layer that keeps Tab inside
it is open but focus is outside it, …"), the module docs of `focus.rs` on the approval region, and the doc link on
`Region` in `layers.rs`.

Uncertain: whether some existing test leaves focus outside an open menu on purpose. None was found by reading. The
harness runs the check after every step, so it would show.

Not built: hiding the page from assistive technology, or marking dialogs modal.

Tests in `focus_tests.rs`, with `focus::force_focus` standing in for the request, which the test support can't send: a
page control behind a dialog, then typing: focus and text are in the dialog's field that had it. A two-answer question
with focus on Cancel: back on Cancel, not on the answer nearer the page control. A control on an approval card: focus
stays there, and a request for a page control from there returns to the card. Enter with no frame after the request, on
a page button behind a dialog: the button doesn't run, and focus is back in the dialog. The Delete question beside a
session's row, then a request for the terminal, then typing: focus is back on the question's answer and the terminal got
nothing. The same with the SSH sign-in question, whose field gets the text, and with a session's menu, open on the page
and over a dialog. A submenu, opened by hover and also entered, with focus then on its parent item: nothing moves. The
session bell's list: a request for a page control closes it, as today. Focus may leave what is no such layer, and a
frame and a key press then move nothing: the interrupted card's Replace question, drawn in the page, with focus in the
sidebar; a direct agent's slash-command menu, with focus in the editor. Add the first and the one with Enter to
`enforced_by` of R-XBPQ5, and the one with Enter to that of R-2J825.

Rules: R-XBPQ5, R-DYCFS, R-8GH0R, R-HW2AY and R-X7RG1 (changed), R-KR9GC, R-6Z885, R-Z7T07, R-1DB87, R-9ZHBH, R-TJPYT,
R-ZTWH0, R-0WP18, R-4F46F, R-X9JFN, R-RWZ0K, R-1Q5TH, R-J71VR, R-RW94D, R-FZ5CF, R-EN4P4, R-2J825.

### PR 3: A ring on unavailable menu items

`MenuItem::render` in `components/menu_item.rs` derives both fill and ring from `enabled && focused`. Compute the ring
from `focus::shows_ring` alone. While the item has its fill, the ring stays as it is. Without it, draw the ring in
`palette.accent`. An unavailable item is drawn at half opacity, which would dim a ring inside it, so draw this ring on
the wrapper around the item (`<id>-highlight`), which needs `relative()` and insets that match the item's margin. Update
"Disabled is still focusable" in the module docs.

Tests in `components/tests/menu_item.rs`: arrow onto an unavailable item: a ring is drawn (give it a debug selector) and
no fill; Enter does nothing; a click elsewhere removes the ring. Update a golden only if one shows this state.

Rules: R-QA2VK, R-9GM3R, R-TB8SP, R-N1BTB, R-HS3P1, R-ZXHK1.

### PR 4: Menu help is spoken

`MenuItem` passes its hover help to `with_hover_help` as a tooltip only, and its accessible description is the visible
description or the suffix. Compose the accessible description from both with one small pure function in
`components/menu_item.rs`:

- no description or suffix: the help, unless it only repeats the label;
- the two are the same sentence, or one is made of whole sentences that include the other (ignoring case and a final
  period): the longer one;
- otherwise the description, then the help, as two sentences.

Use `HoverHelp::description`, which escapes host values (R-07RYQ). Suspend, Resume and Adopt need no change of their
own. Correct the "Help" part of the module docs and the comment above the `with_hover_help` call.

Tests: a unit test of the function's cases, with a template that already holds a key among them: "This template. Assign
⌘1 to this template"; and in `hosts/menu/tests.rs`, from the accessibility tree (`window.debug_a11y_tree_json()`, as
`direct_agent/tests/reach.rs` reads it, since the driver record has no description): Suspend during a launch on that
host has the reason, and Adopt has both the ID and what it resets.

Rules: R-R6TZG, R-4J7VJ, R-XWXS5, R-95RYK, R-07RYQ, R-3K9DF, R-N9C6S, R-JPF35 (changed). In the Templates key menu the
help joins the description that says who owns a key; the names there stay the chord.

### PR 5: Unavailable controls say so

- **GPUI layer.** Add `aria_disabled(bool)` beside the other `aria_` builders in `vendor/gpui/src/elements/div.rs`;
  `write_a11y_info` calls AccessKit's `set_disabled`. The Mac's adapter passes that state on for every control, with one
  side effect (below). `DriverNode::disabled` and the bridge's `[disabled]` mark already exist. Follow
  `vendor/README.md`: a new last layer `aria-disabled` under `vendor/patches/gpui/`, its row, description and place in
  the apply order. The layer puts the `Modified for Farhelm` line at the top of `src/window/a11y.rs`, which no earlier
  layer changed, and "Licenses" in `vendor/README.md` names it among the later layers that mark their own files. Test in
  `vendor/gpui/tests/driver_record.rs`: an element marked disabled records it, one marked not disabled or not marked
  doesn't. Add it to the description of that test command in `.agents/validation.md`, and to `.agents/run-all-tests.md`
  if it lists the tests.
- **Linux.** The pinned AccessKit adapter passes the state on only for text fields, checkboxes, switches, selects, radio
  buttons and checked menu items. A button, an ordinary menu command, a tab or a list option still reads as available. A
  newer adapter is right for all of them, but needs a newer AccessKit than the pinned GPUI takes. So a small pure
  function in `vendor/gpui/src/window/a11y.rs` adds ", unavailable" to the name of each disabled node of the other
  roles. It always adds it: a name can hold a user's or a host's own text, so finding the word there says nothing about
  the state. A name in Farhelm's words that already says it, such as "Restart unavailable — …", then says it twice,
  which does no harm.
- **Mac.** The same function, on macOS, takes a node that is both disabled and selected, clears its disabled state and
  adds the word, because that adapter reports no selection on a disabled node.
- Call the function in the one place where a frame's tree goes to the platform window (`vendor/gpui/src/window.rs`,
  before `a11y_tree_update`). The driver record is made separately and keeps the plain state and name. The function
  takes the platform as an argument, so that both forms are tested on either system. It is part of the `aria-disabled`
  layer. Say in the code and in `vendor/README.md` that the Linux half goes when an upgrade brings the newer adapter.
- Test it in `vendor/gpui/tests/driver_record.rs` too: per platform a button, a checkbox, a selected option, an enabled
  button, and an unavailable option whose own name contains the word. GPUI's own unit tests don't compile from this tree
  (`vendor/README.md`, "Running their tests"), so export the function for tests, with
  `#[cfg(any(test, feature = "test-support"))]` on its re-export in `vendor/gpui/src/window.rs`. The recorded command
  already runs that file.
- **Components.** One line each: `components/button.rs` (`disabled`, `busy` or `refused`; not the quiet caret of a split
  button, which still opens its menu, where each choice says why), `menu_item.rs`, `checkbox.rs` (not while its value is
  unread: it is a label then, and its name already ends "Unavailable."), `select.rs` (the closed control; an unavailable
  choice is a `MenuItem`), `radio_group.rs` (each option), `option_row.rs`, and `mark_toggle.rs` (with the button role
  and no click handler: a muted bell that can't be pressed now; the held status dot has the status role and stays a
  status). Icon buttons, copy buttons and tunnel rows are built from these.
- **Controls drawn outside `components/`.** The options of a direct agent's form (`option_rows` in
  `direct_agent/view/question_dock.rs`) are locked while an answer is on its way or the session isn't live: set the
  state from `locked`. Look once for others by every control role (button, checkbox, radio button, switch, combo box,
  tab, menu item, option). The three buttons found while planning, in `session_list/pin_drag.rs`,
  `terminal/drag_notice.rs` and `direct_agent/view.rs`, have no unavailable look.
- These say that the state can't be reported; correct them: the docs of `Button::busy` and of `waiting` in
  `session_list/attention.rs`, the comments beside the blocked name in `direct_agent/view.rs` and at Save in
  `templates/editor.rs`, `disabled` in `terminal/set/tests.rs`, `session_list/rename/tests.rs` (assert the state there),
  and two lines in `docs/gpui/parity/sidebar-and-session-view.md`. Names that say "unavailable" with a reason stay,
  because they carry the reason.

`templates/CONTRACT.md`: add `crates/gui/farhelm-gui/src/launcher/launch` to `depends`; `templates/editor.rs` already
uses it.

Not built: a description field in the driver record, or a change to any control's words in the app's own code.

Tests: one case per component in its file under `components/tests/`, reading `DriverNode::disabled` for the available
and the unavailable form; for the button also busy, refused and the quiet caret; for the mark toggle also that a status
isn't marked. In `direct_agent/tests/questions.rs`: the form's options report it while an answer is sent, and not
before. Goldens don't change.

Rules: R-R6TZG (changed), R-GMSQZ, R-ZVB57, R-7P3DR, R-1A6DV, R-EC8PY, R-0X2W3, R-YC4WY, R-45WFZ, R-N40W8, R-CTR2H,
R-12NBF.

### PR 6: The launcher's messages scroll by keyboard

`Launcher::render` in `launcher/view.rs` calls `DialogFrame::notices_stop` only while the sandbox question shows. Call
it whenever it draws notices: named "Creation confirmation" for that question, as today, and "Launch messages"
otherwise. The frame draws the stop only while the notices hold no control, and with it takes Page Up, Page Down, Home
and End from a control inside. So the YOLO and hook setup questions scroll from their answers too. That is safe since
`questions-need-a-fresh-click`: `prompt.rs` stops Enter and Space on an answer that is out of view, for every inline
question.

The stop comes after the footer's actions in Tab order, also for a short message without a button. Correct the module
docs of `launcher/view.rs` ("Other notices keep their existing keys") and the comment at the call, which explain the
stop for the sandbox question only, and the words "that holds a question" about `notices_stop` in
`docs/gpui/foundation-ownership.md`.

Tests in `launcher/view_tests.rs`: at the smallest window size, fail a launch with a 1,024-character reason. The message
is cut off, Tab from Launch reaches a stop named "Launch messages", and End brings its last line into view. With a short
refusal that has a button in the notices, there is no extra stop.
`notices_without_the_opt_in_take_no_keys_from_their_answers` stays as it is.

Rules: R-73S9R, R-4QMTF and R-E3V4R (changed), R-A06TZ, R-W4PPP, R-8AQQD, R-KNSJK, R-1FQYB, R-ZVB57, R-169ME, R-1QBY8,
R-45WFZ, R-TS3VJ, R-S53ZM, R-4FH5Z, R-KANNM.

### PR 7: Both notification lists scroll by keyboard

`NoticesPanel` (`rail_notices.rs`) and `NotificationList` (`notices_bell.rs`) each wrap their entries in
`focus::scroll_region`, which only reveals a focused control. Add one helper beside `list_panel` in `notices_bell.rs`
that puts a `components::scroll_stop` around that region, and use it in both, named "Notification entries". The stop
gets the entries' flex and shrink rules, so the panel's layout and height cap stay. Focus still starts on the panel, so
a stray Enter clears nothing. Tab then reaches the entries first. Correct the two places in `notices_bell.rs` that say
Tab walks the links and Clear all, and "An overflowing list scrolls only with the pointer" in
`docs/gpui/parity/other-dialogs.md`.

`layers/CONTRACT.md`: add `crates/farhelm-proto` and `crates/gui/farhelm-gui/src/session_list` to `depends`. Both files
already use them and the manifest doesn't say so.

Tests in `rail_notices/tests.rs` and `notices_bell/tests.rs`: more entries without a button or link than fit a short
window; Tab, then End: the last entry is in view; Page Up moves back. Run once with Tab reaching only text fields, as on
a Mac. Tests that count Tab presses into these lists get one more press.

Rules: R-W4PPP and R-R42A3 (changed), R-A06TZ, R-HHRNV, R-KNSJK, R-2ZY9Q, R-PQ114, R-N004A, R-HW2AY, R-6Z885, R-K4XZ4,
R-0NJM3, R-HN20X, R-Q48J6, R-MT19N.

### PR 8: Open-Source Notices scrolls by keyboard

`NoticesView` in `desktop/licenses.rs` gets a `UniformListScrollHandle` and a focus handle that is a tab stop. `content`
tracks the first in its `uniform_list` and turns the named region around the list into a stop with
`components::scroll_stop_on`, given the list handle's `base_handle`. No focus work belongs inside the builder of
`open_window` (R-Q02ZC), and area code doesn't defer a focus move (R-MGT79). So `open` makes the focus handle first and
hands it to `NoticesView::new`. The task that waits for the window then makes the stop the window's home with
`focus::set_home` through the window's handle, before it stores that handle. Focus reaches the stop once a frame has
drawn it (R-TQE7R). The screenshot goldens call `content` too and pass handles of their own. No ring shows until a key
is pressed, so they don't change.

The list draws the right rows after a change of the base handle's offset alone; a test in `uniform_list.rs` covers it.

Test in `desktop/tests.rs`, with `many_notices`: after opening, with no Tab first, Page Down moves the first line out of
view, End shows the last line and Home the first.

Rules: R-C6Q1P (changed), R-W4PPP, R-A06TZ, R-KNSJK, R-Q56DY, R-PQ114, R-Q02ZC, R-MGT79, R-TQE7R, R-5BHQ2, R-NHE74,
R-6SWP4, R-S0XCJ.

### PR 9: The sequence pill has a name

`SequencePill::render` in `components/sequence_pill.rs` ends in a node with the status role and no name. Compose a
`HostSentence` from the same parts the pill draws, in the order drawn: label, chips, the word, hint, candidates. Set its
`accessible_name()` as the node's `aria_label`. Separate the parts with commas and introduce the candidates with
"Matches:", so that names don't run together. Template names and the word are host text and come out spelled as shown.

This only makes the pill readable. Announcing its changes isn't asked for here and would belong to
`screen-readers-hear-changes`.

Tests: extend `the_pill_shows_chips_the_word_and_its_candidates` in `templates/armed_tests.rs`: the status node's name
contains the queued names, "Unbound key 9", the word, `web-a<U+200B>` and the hint, and no candidates once the word is
queued. The launcher's form says "apply".

Rules: R-R6TZG, R-CST41, R-RJXBB, R-BK6BT, R-KQ634, R-FQ0R9, R-NX9XK, R-07RYQ, R-N9C6S.

## PR stack

| # | Bookmark                    | Findings                                        | Size                           | Rule files                                                                                                 |
| - | --------------------------- | ----------------------------------------------- | ------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| 1 | `press-ends-focus-help`     | `focus-help-stays-after-empty-space-press`      | ~50 lines, gate ~100           | layers `CONTRACT.md` (test citation)                                                                       |
| 2 | `dialog-keeps-focus`        | `screen-reader-focus-escapes-open-dialog`       | ~110 lines                     | focus `CONTRACT.md` and `INTERNALS.md`, layers `CONTRACT.md`, `CONTRACT/keyboard-focus.md` (test citation) |
| 3 | `ring-on-unavailable`       | `unavailable-menu-item-shows-no-focus`          | ~40 lines                      | none                                                                                                       |
| 4 | `menu-help-spoken`          | `menu-help-never-reaches-screen-readers`        | ~60 lines                      | `CONTRACT/templates-quick-launch.md`                                                                       |
| 5 | `unavailable-is-said`       | `unavailable-controls-read-as-available`        | ~190 lines and the patch files | `CONTRACT/keyboard-focus.md`, templates `CONTRACT.md` (manifest)                                           |
| 6 | `launcher-messages-scroll`  | `launcher-failure-text-not-keyboard-scrollable` | ~50 lines                      | components `CONTRACT.md`, `CONTRACT/launcher-composer.md`                                                  |
| 7 | `notification-lists-scroll` | `notifications-panel-not-keyboard-scrollable`   | ~60 lines                      | `CONTRACT/keyboard-focus.md`, layers `CONTRACT.md` (manifest)                                              |
| 8 | `notices-window-scrolls`    | `notices-window-not-keyboard-scrollable`        | ~60 lines, gate ~100           | focus `CONTRACT.md`, `CONTRACT/keyboard-focus.md` (test citation)                                          |
| 9 | `sequence-pill-named`       | `quick-launch-pill-silent-to-screen-readers`    | ~60 lines, gate ~100           | templates part (none expected)                                                                             |

PRs 3, 4 and 5 touch the same component, in that order. The others don't build on each other, and a block in one leaves
the rest free to land.

## Dependencies

None.

Shared text and code, to merge in either order:

- `screen-readers-hear-changes`: owns announcements. It adds a rule after R-R6TZG, changes R-2ZY9Q, gives the launcher's
  failure message (PR 6) a live setting, makes `Sign in` unavailable while it can't run, which then reports itself
  through PR 5, and adds a GPUI patch layer of its own. Whichever lands second puts its layer last.
- `session-pane-cards-offer-help`: adds a scroll stop to the rename dialog and changes a held Escape in `pin_drag.rs`.
  No shared lines.
- `card-presses-hit-their-target`: adds a GPUI patch layer and edits `components/button.rs`, the press rule of scroll
  stops, `vendor/README.md` and the test inventories. Whichever lands second puts its layer last.
- `launcher-environments-explain`: PR 2 there gives `sandbox_inline` a `cx` argument and changes the lines around
  `notices_stop`. Its PR 3 replaces the check in `prompt.rs` with a stricter one, which PR 6 here relies on either way.
- `host-setup-questions-hold`: PR 5 there greys more host menu items, gives `MenuItem` an `accessible_name` with the
  reason, and compares visible descriptions in PR 2. PR 4 here changes none of those. If a name already holds the
  reason, treat it like the label when deciding whether the help repeats.
- `host-settings-keep-edits`: rewords Adopt's help. PR 4's test checks for what that help says then.
- `status-follows-the-agent` (an entry's age in `notices_bell.rs`), `deletes-finish-or-say-why` (titles in
  `rail_notices.rs`), `app-starts-and-explains` (docs in `desktop/licenses.rs` and R-NHE74), `sandbox-setup-recovers`
  (`recover`'s docs) and `launch-answers-tell-the-truth` (`templates/armed.rs`): neighboring text only.
- `menus-and-help-stay-clear` holds other menu and help faults, which are not part of this plan. It changes neighboring
  code in `layers.rs` and where help is drawn, and declares the same two modules in `layers/CONTRACT.md` as PR 7 does.
- `keyboards-type-their-letters`: adds a bullet to R-R42A3's gaps and adds or changes GPUI patch files. Each plan
  changes its own bullets and layers.
- `tests-launcher-and-templates` and `tests-gui-sessions` change tests beside the checkbox and the unavailable buttons.
  No shared lines. The latter's check of the pictures is right with and without PR 5.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/screen-readers-reach-controls`: after claiming the plan, find its directory with
`cargo xtask records path plan/screen-readers-reach-controls`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/screen-readers-reach-controls/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-screen-readers-reach-controls-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-R6TZG, R-07RYQ: warnings and status reach assistive technology, with host text escaped.
- R-W4PPP, R-A06TZ, R-HHRNV: every scrolling region works from the keyboard; one without controls has a named stop.
- R-KNSJK, R-2ZY9Q, R-PQ114, R-Q56DY, R-N004A, R-8AQQD: one scroll stop, its keys, its handle, and what stays with the
  control.
- R-KR9GC, R-1Q5TH, R-EN4P4, R-FSJA7: focus stays in the topmost dialog or on an approval card, which stays usable.
- R-J71VR, R-GTEKC, R-RW94D, R-FZ5CF, R-8GH0R, R-MGT79: only the focus coordinator moves focus, the per-step invariant
  holds, and a recovery leaves a pending move alone.
- R-1AA63, R-S0XCJ, R-QTNR6: only the user moves focus, and home is unchanged. PR 2 undoes a move into a place focus may
  not be.
- R-2J825: a race may misplace focus but never runs a command the user did not activate, also right after a screen
  reader's request.
- R-9ZHBH, R-ZTWH0, R-08A13, R-TJPYT, R-WDPFA, R-X3YRT, R-B6QNX: one interceptor sees every key first, an armed capture
  comes first in it, presses are recorded before anything acts, and the rules for held keys stay.
- R-Y35VV, R-REG31, R-RPNXY, R-HMNHB, R-APRGK: dictation, Escape and an armed launch sequence keep their order.
- R-GF2M4, R-JM7S7, R-9K1CK, R-0WP18: late results, Enter on a dialog and held Enter as before; one set of rules for a
  question wherever it is shown.
- R-CTR2H, R-46TP5, R-3TSBX: a split button's caret stays usable and is not reported unavailable.
- R-YPHS5, R-9RDJC, R-QXVGM, R-BN12N, R-W091R: Enter launches only as today; the launcher's colors and host picker stay.
- R-91YA1, R-CX011, R-92FCZ: the look, place and links of the notification lists.
- R-6DGH0, R-WSGMQ, R-HE14H, R-N6RSX, R-39JPZ, R-WK9P2, R-MQH4Q, R-T6SEX: when approval answers, Suspend, Resume and
  menu commands are available stays.
- R-1DB87, R-D1FSJ, R-1664T, R-RRYM6: when the SSH sign-in question opens and takes focus, and that its answer is
  masked.
- R-HD03Q, R-NG7SP: names and descriptions that screen readers already get stay.
- R-NEN0F, R-BN9KY: Adopt names what the user saw, and host text in spoken words stays escaped.
- R-4F46F, R-X9JFN, R-RWZ0K: a question drawn in the page or a form is no layer, and a popover that never takes focus
  holds none, so focus may leave both. The question keeps its place and answers.
- R-8E0C9: a key that PR 2 swallows still counts as the user moving on.
- R-714H9, R-8Y6EZ, R-SDZ3R, R-56JNK: focus may stay on the parent of a submenu that hover opened.
- R-B3258, R-3XSY1: Adopt acts as before.
- R-C6WDY, R-XNHTC, R-QBJXP: the mute mark keeps its words and look.
- R-DK175, R-ESBSE: closing a dialog returns focus as before, and a template shortcut's recovery target still wins.
- R-TQE7R, R-Q02ZC, R-5BHQ2: a home counts once drawn, no work in the window's builder, and the list keeps its height.
- R-QA2VK, R-HS3P1, R-MJM9P, R-42WBP, R-8JZA6, R-AXZPT, R-F4JWS: when the ring and focus help show, and one tooltip for
  both.
- R-9GM3R, R-N1BTB, R-TB8SP: one highlight per menu, and a fill only on an enabled choice.
- R-4J7VJ, R-7WYCK, R-XWXS5, R-95RYK, R-NJES0: hover text, its timing and visible descriptions stay as they are.
- R-JPF35, R-W7W3F, R-MMHY4: the key menu's names and descriptions, and the bolt's eligibility and help.
- R-3K9DF, R-N9C6S: spoken text joins host values with the app's words only in a host sentence.
- R-6Z885, R-K4XZ4, R-0NJM3, R-Z7T07: the notification lists and the tunnel list let Tab through and mark what they
  showed as read.
- R-HN20X, R-0CABA, R-ACM8Z, R-Q48J6, R-MT19N, R-J9MZ8, R-3K871, R-GJKXH, R-M97AP: what the lists hold, their order,
  look and clear actions, and who owns them.
- R-ZVB57, R-7P3DR, R-1A6DV, R-EC8PY, R-0X2W3: refused, busy and field-driven controls keep their focus and presses, and
  a refused Launch press still says why.
- R-45WFZ, R-N40W8, R-TS3VJ, R-YC4WY, R-7Q1B1, R-K1HWE: when answers and forms take a press, and how they look
  meanwhile.
- R-169ME, R-1QBY8, R-V6G9Y, R-S53ZM, R-4FH5Z, R-KANNM: the launcher's messages, questions and banners keep their place,
  answers and lifetime.
- R-0GZCQ, R-KJ5VF: failures stay readable, and controls for the same action report the same state.
- R-1FQYB: the sandbox question keeps Cancel focused and scrolls from it.
- R-CST41, R-RJXBB, R-BK6BT, R-KQ634, R-FQ0R9, R-NX9XK: what the pill shows, and that it takes no focus or input and
  decides nothing.
- R-NHE74, R-6SWP4: one plain read-only notices window, on both platforms.
- R-ZXHK1: colors come from theme tokens.
- R-F64VS, R-SMCM7, R-4DGJ9: the focus rules the maintainer confirmed change only as far as the outcomes say.
- R-GMSQZ, R-6XD7D, R-N5DRS, R-47XMQ: GPUI changes are layers with patch files; no upgrade happens here.
- R-12NBF: the automation bridge stays out of shipped builds.

### Must change

**R-R6TZG** (`CONTRACT/keyboard-focus.md`), PR 5. Follows from the outcome, except the sentence about Linux, which
follows from the maintainer's answer of 2026-12-24. The outcome names the rule and says "The rule states the behavior."
The maintainer confirmed the keyboard focus rules on 2026-11-10; this widens one, so `spec-lore/HISTORY.md` gets an
entry that cites the outcome.

Current summary:

> - R-R6TZG: Consent, warning and status text in the desktop app is available to assistive technology (known gap: some
>   approval text, R-R42A3).

Proposed summary:

> - R-R6TZG: Consent, warning and status text in the desktop app is available to assistive technology, and so is whether
>   a control is shown as unavailable or busy (known gap: some approval text, R-R42A3).

Current heading and first paragraph:

> ### R-R6TZG: Consent, warning and status text reaches assistive technology
>
> All consent, warning and status text shown in the desktop app is exposed to assistive technology (screen readers and
> similar). A plain label exposes its accessible name as its text unless it sets a value of its own, so a consent,
> warning or status label named only for its field does not expose what it shows. The cited tests cover that default,
> one instance each of a consent question's title as its accessible name and a status line announced as a status, and a
> direct agent's transcript for a screen reader that connects late, with what is out of view included. Every other
> surface is checked in review. The UI is behind here for some approval text (R-R42A3).

Proposed heading and text:

> ### R-R6TZG: Consent, warning and status text and unavailable controls reach assistive technology
>
> All consent, warning and status text shown in the desktop app is exposed to assistive technology (screen readers and
> similar). A plain label exposes its accessible name as its text unless it sets a value of its own, so a consent,
> warning or status label named only for its field does not expose what it shows. The cited tests cover that default,
> one instance each of a consent question's title as its accessible name and a status line announced as a status, and a
> direct agent's transcript for a screen reader that connects late, with what is out of view included. Every other
> surface is checked in review. The UI is behind here for some approval text (R-R42A3).
>
> A control that Farhelm shows as unavailable, or holds busy while its action is under way, is exposed as unavailable.
> That includes one that keeps focus meanwhile, one that still takes a press, such as Launch while something is missing,
> whose press says why nothing happened, and the options of a direct agent's form while its answer is on its way. Any
> other control that ignores a press but keeps its ordinary look, such as a question's answer before the question is on
> screen (R-45WFZ), need not be. A quiet or dimmed look on a control that works is not "unavailable": the caret of a
> split button whose choices are all unavailable still opens its menu, where each choice says why (R-CTR2H), and New
> session's form is only dimmed behind open search results. The cited tests cover the state in GPUI, a button, a direct
> agent's form and the wording on each platform; other controls are checked in review.
>
> On Linux, a control of a kind for which the accessibility system is not told the state (buttons, ordinary menu
> commands, tabs and list options) says "unavailable" in its accessible name instead. On macOS, an option that is both
> selected and unavailable does too, because it would otherwise no longer be reported as selected.

`enforced_by` gains the two new tests in `vendor/gpui/tests/driver_record.rs` (the recorded state, and the names and
states given to the platform), the button's test in `crates/gui/farhelm-gui/src/components/tests/button.rs` and the
form's in `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs`.

The part's `scope` line, which says what the part covers, ends today "consent, warning and status text reach assistive
technology". It becomes "consent, warning and status text and unavailable controls reach assistive technology".

**R-JPF35** (`CONTRACT/templates-quick-launch.md`), PR 4. Follows from the outcome ("add it when it says something
else"): one item has one description. The summary stays.

Current detail:

> Every option has a description, and occupied keys name their template there. Accessible command names remain "No
> shortcut" or the key chord; ownership and binding help are separate accessible descriptions.

Proposed detail:

> Every option has a description, and occupied keys name their template there. Accessible command names remain "No
> shortcut" or the key chord; who holds the key and what choosing it does are in the accessible description, not in the
> name.

**R-73S9R** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), PR 6. Follows from the outcome. The summary stays.

Current:

> A dialog's notices region can take the body's stop too (`DialogFrame::notices_stop`); the Trash dialog's global
> confirmation does. Its ring reaches out to the card's sides, since the notices sit inside the footer's padding.

Proposed:

> A dialog's notices region can take the body's stop too (`DialogFrame::notices_stop`); the Trash dialog's global
> confirmation, the launcher's notices and the save results in host settings do. Its ring reaches out to the card's
> sides, since the notices sit inside the footer's padding.

**R-4QMTF** (same file), PR 6. Follows from the outcome. The summary and the first paragraph stay.

Current second paragraph:

> Exceptions: a control keeps a key it uses itself (a text field its Home and End, a multi-line box Page Up and Page
> Down too, a tab strip its Home and End), and notices without the stop take none of the keys. The launcher's sandbox
> creation question (R-1FQYB) opts in so the user can scroll the disclosure from Cancel.

Proposed second paragraph:

> Exceptions: a control keeps a key it uses itself (a text field its Home and End, a multi-line box Page Up and Page
> Down too, a tab strip its Home and End), and notices without the stop take none of the keys. The launcher's notices
> opt in whatever they show, so the user can read a long failure and can scroll the sandbox question's disclosure
> (R-1FQYB) from Cancel.

**R-E3V4R** (`CONTRACT/launcher-composer.md`), PR 6. Follows from the outcome: the stop it asks for comes after the
footer in Tab order.

Current summary:

> - R-E3V4R: Launcher Tab order is command field, Close, the field's messages, body, footer, then any button in a
>   refusal below the footer; New, Clone and Replace with open in the command field, Restart with on Cancel.

Proposed summary:

> - R-E3V4R: Launcher Tab order is command field, Close, the field's messages, body, footer, then the messages below the
>   footer (their controls, or the messages themselves when they hold none); New, Clone and Replace with open in the
>   command field, Restart with on Cancel.

Current sentence in the detail:

> A button in a refusal below the footer comes after the footer actions.

Proposed:

> The messages below the footer come after the footer actions: their controls, or the message area itself when it holds
> none, so that the keyboard can scroll it (R-A06TZ).

`enforced_by` gains PR 6's test.

**R-XBPQ5** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), PR 2. Follows from the outcome, which allows undoing the
move, and from R-2J825, which decides about the key.

Current summary:

> - R-XBPQ5: While a dialog is open focus moves only inside it or onto an approval card above it; a move between parts
>   of one control starts from the part holding focus.

Proposed summary:

> - R-XBPQ5: While a layer that keeps Tab inside it is open (a dialog, a menu with its submenus, or a question over the
>   page), focus moves only inside the topmost one, into a layer opened above it or onto an approval card, and a screen
>   reader's request for anything else is undone (accepted gap in detail); a move between parts of one control starts
>   from the part holding focus.

The current detail stays and gains this paragraph:

> A screen reader can ask to focus any control without going through the coordinator. While a layer that keeps Tab
> inside it is open, a request for something outside the topmost such layer, the layers opened above it and the approval
> cards is undone after the next frame, or at the next key press if that comes first. That key then does nothing, unless
> an armed key capture (R-ZTWH0) or cancelling dictation takes it, so it never runs what the request landed on
> (R-2J825). Focus returns to the control that had it, on an approval card included, or to the closest one in the
> topmost layer if that is gone. A menu and its submenus count as one layer here, so focus may be on an item of the
> parent menu while a submenu is open (R-714H9). A question drawn in the page or in a form (R-4F46F), a popover that
> never takes focus (R-X9JFN) and one that lets Tab through (R-6Z885) are no such layers, and focus may leave them.
> Accepted gap: text an input method commits without a key press before then can still go to the control the request
> named.

`enforced_by` gains PR 2's first test and its test with Enter.

**R-DYCFS** (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`), PR 2. Follows from the same outcome and R-2J825: a key
swallowed there never reaches the physical-key rows.

Current summary:

> - R-DYCFS: For keys left by the after-close guards, capture and dictation, the interceptor matches physical-key rows
>   before any binding or listener and stops the key; R-TJPYT's check for a key first pressed elsewhere comes after the
>   rows.

Proposed summary:

> - R-DYCFS: For keys left by the after-close guards, capture, dictation and the check for focus outside a layer that
>   keeps Tab inside it (R-XBPQ5), the interceptor matches physical-key rows before any binding or listener and stops
>   the key; R-TJPYT's check for a key first pressed elsewhere comes after the rows.

Current start of the detail; the rest stays:

> For keys left by the after-close guards, capture and dictation, the keystroke interceptor matches the rows before any
> binding or listener:

Proposed:

> For keys left by the after-close guards, capture, dictation and the check for focus outside a layer that keeps Tab
> inside it (R-XBPQ5), the keystroke interceptor matches the rows before any binding or listener:

**R-8GH0R** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), PR 2. Follows from the same outcome: the harness uses the
same check.

Current summary:

> - R-8GH0R: After every in-process test step exactly one drawn element holds focus; while a modal is open it is in the
>   topmost modal, a layer opened above it, or an agent approval card.

Proposed summary:

> - R-8GH0R: After every in-process test step exactly one drawn element holds focus; while a layer that keeps Tab inside
>   it is open (R-XBPQ5) it is in the topmost such layer, a layer opened above it, or an agent approval card.

Current detail:

> After every in-process test step: exactly one element holds focus, the frame on screen draws it, and while a modal is
> open it is inside the topmost modal (or a layer opened above it) or in an agent approval card. A card is any control
> inside the layer manager's approval region; that region is the one place outside the modal the invariant accepts, and
> nothing else in the coordinator treats it specially. The harness runs `focus::invariant_violation` after every step.

Proposed detail:

> After every in-process test step: exactly one element holds focus, the frame on screen draws it, and while a layer
> that keeps Tab inside it (a dialog, a question over the page, a menu with its submenus) is open, it is inside the
> topmost such layer (or a layer opened above it) or in an agent approval card. A card is any control inside the layer
> manager's approval region; that region is the one place outside the layer the invariant accepts, and nothing else in
> the coordinator treats it specially. The harness runs `focus::invariant_violation` after every step.

**R-HW2AY** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), PR 2. Follows from R-8GH0R's change. The behavior of
these popovers and the summary stay.

Current end of the detail:

> It is not a trap: Tab's trap concerns only the layers that keep Tab in, and the focus invariant's "topmost modal" is
> the topmost dialog, which such a popover is not.

Proposed:

> It is not a trap: Tab's trap concerns only the layers that keep Tab in, and so does the focus invariant (R-8GH0R), so
> focus may leave such a popover.

**R-X7RG1** (same file), PR 2. Follows from R-XBPQ5's change. The summary stays, since it already points to exceptions
in the detail.

Current start of the detail's exceptions:

> Exceptions: while a mode the product says captures the keyboard (the quick-launch sequence) is armed, or while the
> topmost layer's dismissal hook keeps it open, Escape closes nothing, not even a tooltip.

Proposed:

> Exceptions: while a mode the product says captures the keyboard (the quick-launch sequence) is armed, or while the
> topmost layer's dismissal hook keeps it open, Escape closes nothing, not even a tooltip. Nor does an Escape that finds
> focus moved outside a layer that keeps Tab inside it by a screen reader: it only brings focus back (R-XBPQ5).

**R-C6Q1P** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), PR 8. Follows from the outcome ("focused when the window
opens").

Current summary:

> - R-C6Q1P: With nothing else focused, focus rests on the home the product names (Welcome's Start a session over an
>   empty fleet) or on the unavailable card, and on the window root only when none is on screen.

Proposed summary:

> - R-C6Q1P: With nothing else focused, focus rests on the home the product names (Welcome's Start a session over an
>   empty fleet), on the unavailable card, or on the text of the Open-Source Notices window, and on the window root only
>   when none is on screen.

Current first paragraph of the detail:

> Beyond R-S0XCJ (focus goes home when nothing holds it): when nothing else holds focus it rests on the home the
> product's keyboard focus rules name (the selected session's terminal or direct-agent surface, a stopped session's
> card, and Welcome's Start a session with no terminal on screen and an empty fleet, R-R9CNH), or on the unavailable
> card while it shows in the open session's terminal area, and on the window's root view only when none of those is on
> screen.

Proposed:

> Beyond R-S0XCJ (focus goes home when nothing holds it): when nothing else holds focus it rests on the home the
> product's keyboard focus rules name (the selected session's terminal or direct-agent surface, a stopped session's
> card, and Welcome's Start a session with no terminal on screen and an empty fleet, R-R9CNH), or on the unavailable
> card while it shows in the open session's terminal area. In the Open-Source Notices window (R-NHE74) it rests on the
> notices' text, so the scroll keys work as soon as the window opens. It rests on a window's root view only when none of
> those is on screen.

`enforced_by` gains PR 8's test.

**R-W4PPP** (`CONTRACT/keyboard-focus.md`), PR 7. Follows from the outcome: the gap closes and the rule itself stays.

Current summary:

> - R-W4PPP: Every scrollable region can be reached and scrolled by keyboard alone on every platform the desktop app
>   ships on (exceptions in detail; known gap: the session bell's list, R-R42A3).

Proposed summary:

> - R-W4PPP: Every scrollable region can be reached and scrolled by keyboard alone on every platform the desktop app
>   ships on (exceptions in detail).

Current detail:

> The platforms are macOS and Linux. The variants:
>
> - Pop-up suggestion lists and menus scroll with their own arrow keys.
> - The pointer-only file hover cannot be scrolled by anyone.
> - The terminal scrolls with Shift+PageUp/PageDown.
>
> The session bell's list is behind this rule (R-R42A3).

Proposed detail:

> The platforms are macOS and Linux. The variants:
>
> - Pop-up suggestion lists and menus scroll with their own arrow keys.
> - The pointer-only file hover cannot be scrolled by anyone.
> - The terminal scrolls with Shift+PageUp/PageDown.

`enforced_by` gains the tests of PR 7 and, in PR 8, the notices window's test.

**R-R42A3** (same file), PR 7. Follows from the outcome. This bullet goes; the rest of the rule stays as main has it:

> - The session bell's list (R-W4PPP, R-A06TZ): when its entries overflow a short window, the keyboard reaches only
>   their links and Clear all, so an entry without a link cannot be scrolled to by keyboard.

`spec-lore/HISTORY.md`, "Keyboard focus rulebook", gets one entry for R-R42A3 and R-W4PPP: the session bell's list left
the known gaps, because its entries and the sidebar panel's are now a scroll stop of their own; source: the outcome.

Test citations only: R-MJM9P (PR 1), R-2J825 (PR 2).

### Concerns

Triggers in root `INTERNALS.md`:

- R-3BX7G: no. No message between helm, supervisor and app changes.
- R-6D400: no. Terminal and agent hosts are not touched.
- R-RDJKN: no. Nothing is fetched and the feedback endpoint is not touched.
- R-ZM4W8: no. Nothing is stored.
- R-QMPWJ: no. Sessions and conversations are not touched.
- R-C5698: no. The installer, updater and release contents stay. The GPUI layer is compiled in like the others.

Path-independent questions:

- What an older or newer component sees: no. Everything is inside the desktop app.
- What survives a restart: no.
- Installer or updater layout, the Mac bundle, the release site: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no. PR 2 can keep keys from reaching a
  terminal behind a dialog, which R-KR9GC already demands.
- An outbound connection, credential flow, trust decision or destructive action: no. Adopt acts as before; only its
  spoken description grows. PR 6 lets more questions scroll from their answers, and the guard against an answer out of
  view stays.
- A per-harness or per-provider branch: no.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 4c3357).
>
> ### What is done
>
> This plan settles nine review findings about using the desktop app without a mouse or with a screen reader: texts that
> could not be scrolled from the keyboard, unavailable commands that did not show or say that they are unavailable, and
> a screen reader that could move typing behind an open dialog. In triage you decided to fix six of them. The other
> three were recorded without asking you, because existing rules already required the fix.
>
> All of it is built, in nine draft pull requests: [#6651](https://github.com/scode/farhelm/pull/6651/changes),
> [#6652](https://github.com/scode/farhelm/pull/6652/changes),
> [#6653](https://github.com/scode/farhelm/pull/6653/changes),
> [#6654](https://github.com/scode/farhelm/pull/6654/changes),
> [#6655](https://github.com/scode/farhelm/pull/6655/changes),
> [#6656](https://github.com/scode/farhelm/pull/6656/changes),
> [#6657](https://github.com/scode/farhelm/pull/6657/changes),
> [#6658](https://github.com/scode/farhelm/pull/6658/changes) and
> [#6659](https://github.com/scode/farhelm/pull/6659/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. The delivery report is drafted.
>
> ### What is missing
>
> Every plan that changes text a user meets gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody has done that review for these
> texts. Nothing new shows on screen; a screen reader speaks them, all in the desktop app:
>
> - `Launch messages`: the name of the area below the launcher's buttons, where refusals, failures, warnings and the
>   YOLO and hook setup questions appear.
> - `Notification entries`: the name of the list in the sidebar's notifications panel and in a session's notification
>   list.
> - On Linux, unavailable buttons, ordinary menu commands, tabs and list entries end their name with `, unavailable`,
>   for example `Suspend, unavailable`. You approved that word in the name during triage. On a Mac only an option that
>   is both selected and unavailable does. A name that already says it says it twice, for example
>   `Restart unavailable — <reason>, unavailable`.
> - The status shown while you launch templates by keyboard now has a name made of what it shows, the line of keys
>   included, with commas between the parts and `Matches:` before the names that fit what you typed:
>   `Launch sequence: my-codex, web, Type names or number keys · Tab complete · Enter launch · Esc cancel, Matches: web, webbuilder`.
>   With the launcher open it begins `Apply sequence:` and says `Enter apply`.
> - A menu command is described by its visible line and then its hover help, without what only repeats the command's
>   name or that line. For example, for Adopt on an SSH host whose Farhelm ID changed:
>   `Accept identity <id>. Accept this host's new ID. This resets its permissions to ask and clears its saved credentials and configured outbound tunnels.`
>   The texts themselves exist already.
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer.** The review
>    covers all nine pull requests, commits `7629ce88a..6c26b9678`. Earlier plans that stopped for the same reason were
>    settled this way, on the machine of the agent that lands the plans. The next agent to take this plan applies the
>    findings and delivers. This needs nothing from you as long as that machine is still signed in. Otherwise it costs
>    you one sign-in to Antigravity, on that machine or on the one this plan ran on.
> 2. **Accept the wording as it is above, as an exception to that rule for this plan only.** The next agent delivers
>    without the review, and the report says so. The risk is small: these are a few short spoken names, and all of them
>    can be reworded later.
>
> Recommendation: the first. If no machine is signed in and that can't change for a while, the second is reasonable,
> because none of these fixes reaches users while the plan waits. One of them matters for safety: today a screen reader
> can move the keyboard behind an open question, so that the rest of a typed password goes to the terminal.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`7629ce88a2..6c26b9678b`, #6651 to #6659). Its findings follow in full. The list below says which to take. Keep the
meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Take the first five findings as written. For the third and the fourth, first look for tests and scripts that find
  these buttons by their old names (`scripts/` included), and change them too. Hover help keeps its words.
- Take the sixth in a smaller form. The maintainer's triage criterion was to add the help "when it says something else",
  and for most described menu commands it says the same in other words, so a screen reader reads them almost twice.
  Don't try to detect that by comparing words. Let a menu item say, where it is built, that its help is the fuller form
  of its visible line, and then speak only the help. Use that on the items that the finding lists as paraphrases. Keep
  both texts where the visible line adds something: Adopt, Take over, Re-run's note, the key menu, Clone in a sandbox or
  container, and Ungroup. For Adopt it is fine that "Accept this host's new ID" follows the identity.
- With that, R-95RYK's sentence "leaves out help that only repeats its label or that line" needs one small change: of a
  line and a help that say the same, only the fuller one is spoken. No other rule changes.
- Extend the test of the spoken description by the cases above: a marked item, a capital letter after the label is taken
  off, and a label that ends in "…".
- Correct the changelog drafts that the review lists, as it says.
- These changes come from the review, so they need no second one.
- Say in the report that the review ran at landing's request and what it changed.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Quick-launch sequence pill puts static key hints ahead of live matches and runs sections together with commas**

- **Location**: `crates/gui/farhelm-gui/src/components/sequence_pill.rs:137-155` (Quick-launch / apply sequence status
  pill)
- **Before**:
  `"Launch sequence: my-codex, web, Type names or number keys · Tab complete · Enter launch · Esc cancel, Matches: web, webbuilder"`
  (and `"Apply sequence: ..."` with `"Enter apply"` inside the session launcher)
- **After**:
  `"Launch sequence: my-codex, web. Matches: web, webbuilder. Type names or number keys · Tab complete · Enter launch · Esc cancel"`
  (when no matches:
  `"Launch sequence: my-codex, web. Type names or number keys · Tab complete · Enter launch · Esc cancel"`; when empty:
  `"Launch sequence: Type names or number keys · Tab complete · Enter launch · Esc cancel"`)
- **Why**: Read aloud without the screen, placing the 12-word static hint between the typed word and `Matches:` buries
  the live matches at the end (even `releasing/changelog.d/sequence-pill-named.md` naturally orders it "its matches and
  the keys to use"), and using `, ` both inside item lists and between sections blurs the boundaries where `. ` gives a
  clear spoken pause.

2. **Notification list scroll region uses internal word "entries"**

- **Location**: `crates/gui/farhelm-gui/src/notices_bell.rs:737` (Session notification popover and navigation rail
  Notifications panel, via `crates/gui/farhelm-gui/src/rail_notices.rs:615`)
- **Before**: `"Notification entries"`
- **After**: `"Notification list"`
- **Why**: `"entries"` leaks the code's element IDs (`notification-entries`, `rail-notices-entries`) and is not used for
  any other UI region; `"Notification list"` distinguishes the scrollable list from the surrounding `"Notifications"` /
  `"Notifications for {title}"` panel and matches sibling `"Template list"`
  (`crates/gui/farhelm-gui/src/templates/dialog.rs:1387`).

3. **Disabled Restart button says "unavailable" twice on Linux**

- **Location**: `crates/gui/farhelm-gui/src/session_list/restart.rs:83-88` (used by
  `crates/gui/farhelm-gui/src/session_pane/header.rs:1159` and `crates/gui/farhelm-gui/src/session_pane/card.rs:513`,
  Session header and stopped-session recovery card Restart button)
- **Before**: `"Restart unavailable"` (announced on Linux via `vendor/gpui/src/window/a11y.rs:349` as
  `"Restart unavailable, unavailable"`, followed by description `"Restart unavailable — {reason}"`)
- **After**: `"Restart"` when `!offered(row)` (keeping `"Resume conversation"` when offered, and keeping
  `"Restart unavailable — {reason}"` in `hover_help`), so Linux announces `"Restart, unavailable"` and macOS announces
  `"Restart"` with native dimmed state
- **Why**: Now that disabled buttons set `aria_disabled`, keeping `"unavailable"` in the button's accessible name
  stutters back-to-back on Linux (`"Restart unavailable, unavailable"`). Fixing the two button call sites (this finding
  and #4) is smaller and safer than string-sniffing in `announce_unavailable`, which must still append `", unavailable"`
  to user-named hosts or templates that contain the word `"unavailable"`. (`R-3XDE5`, `R-46TP5`, and `R-R6TZG` do not
  quote `"Restart unavailable"` as the button's accessible name.)

4. **Busy host-update buttons say "unavailable" twice on Linux**

- **Location**: `crates/gui/farhelm-gui/src/session_list/attention.rs:1155-1161` (Sidebar attention strip `Update all`,
  `Always update`, and per-host `Update` buttons while a launch is pending)
- **Before**: `"{label} unavailable: {reason}"` (e.g. `"Update all unavailable: wait for the pending launch to finish"`,
  announced on Linux as `"Update all unavailable: wait for the pending launch to finish, unavailable"`)
- **After**: `"{label}: {reason}"` (e.g. `"Update all: wait for the pending launch to finish"`, announced on Linux as
  `"Update all: wait for the pending launch to finish, unavailable"`)
- **Why**: These `.busy(true)` buttons now expose `aria_disabled(true)`, so keeping `"unavailable"` in `waiting()`
  repeats `"unavailable"` twice on Linux and redundantly alongside native disabled state on macOS; `"{label}: {reason}"`
  preserves the reason and matches `direct_agent/view.rs:8951` (`"{option}: Wait for the pending answer"`).

5. **Menu-item label stripping leaves lowercase sentences and misses trailing ellipses**

- **Location**: `crates/gui/farhelm-gui/src/components/menu_item.rs:344-358` (`without_label`, affecting Host menu
  `Re-run` / `Update`, Session menu `Stop` / `Replace` / `Replace with…`, and any menu item whose hover help begins with
  `"{label}: lowercase..."`)
- **Before**:
  - Host menu `Re-run` (failed update): `"Try the failed update again. try this host's failed update again"`
  - Host menu `Update` (check for release):
    `"Check for a newer Farhelm and install it. check for a newer Farhelm release and install it"`
  - Session menu `Stop`:
    `"Ends the agent and its processes, and closes terminal tabs. end the agent and its processes, and close terminal tabs"`
  - Session menu `Replace with…`:
    `"Edit settings, then swap. Replace with: edit the settings, then swap this session for a new one"`
- **After**: Capitalize the first character of the remainder when `without_label` strips `": "` (so standalone or
  appended sentences start uppercase), and ignore a trailing `'…'` on `label` when matching `"{label}: "` (so
  `"Replace with…"` strips `"Replace with: "`).
- **Why**: Composed-string hygiene (`.agents/user-facing-text-review.md`, #4): stripping `"Label: "` currently leaves a
  lowercase clause after `. ` or at the start of a standalone description, and a trailing ellipsis on `"Replace with…"`
  leaves the redundant `"Replace with: "` prefix intact.

6. **Menu-item spoken description reads paraphrased visible lines and tooltips back-to-back**

- **Location**: `crates/gui/farhelm-gui/src/components/menu_item.rs:301-338` (`spoken_description`, affecting Help
  menu's 9 items, Update menu's 2 items, Host menu's `Retry`/`Adopt`/`Re-run`/`Update`/`Settings`/`Remove`/`Uninstall`,
  Session menu's `Clone`/`Replace`/`Replace with…`/`Stop`/`Suspend`/`Resume`/`Move to group`, and Group menu's
  `Rename`/`Ungroup`/`Move up`/`Move down`)
- **Before**:
  - Session menu `Stop`:
    `"Ends the agent and its processes, and closes terminal tabs. end the agent and its processes, and close terminal tabs"`
  - Host menu `Uninstall`:
    `"Remove Farhelm from this host, keeping its data. Remove Farhelm from this host while keeping its data"`
  - Host menu `Settings`:
    `"Name, appearance, checkouts, and permissions. Edit this host's name, appearance, checkouts, and permissions"`
  - Host menu `Adopt`:
    `"Accept identity new-id. Accept this host's new ID. This resets its permissions to ask and clears its saved credentials and configured outbound tunnels."`
  - Help menu `Documentation`:
    `"Opens farhelm.io/docs in your browser. Open the docs at farhelm.io/docs in your browser"` (all 9 Help menu items
    double similarly)
- **After**: Speak only the fuller explanation (hover help with the label prefix stripped) when the visible line is a
  shorter paraphrase of it, and combine both only when the visible line adds concrete information the tooltip omits
  (`Adopt`'s identity `new-id` without repeating `"Accept this host's new ID."`, `Take over`'s
  `Managed by helm {owner}`, `Re-run`'s probe note, `KeyMenu`'s shortcut holder, and `SelectOption`'s unavailable
  suffix). Watch two cases where the shorter line holds a detail the tooltip currently lacks: `Clone` on a
  sandbox/container (`"in a new environment"`) and `Ungroup` (`"and their pins"`).
- **Why**: Sentence-exact comparison misses paraphrases, causing screen readers to speak nearly every described menu
  command twice in a row (`.agents/user-facing-text-review.md`, #3 & #4). **spec: `R-95RYK`**
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md:259-260`) currently says
  `"A menu item's description also has its visible line, and leaves out help that only repeats its label or that line"`
  — update `R-95RYK` in lockstep if paraphrased visible lines are omitted in favor of the fuller help.

### Checked and clean

- `"Launch messages"` (`crates/gui/farhelm-gui/src/launcher/view.rs:3589`): clear, concise, covers
  refusals/warnings/banners across launcher modes, and fits sibling names like `"Delete notices"` and `"Error details"`.
- `"Open-Source Notices"` (`crates/gui/farhelm-gui/src/desktop/licenses.rs:308`): reuses the window title consistently
  with `"Keyboard shortcuts"`.

### Changelog fragments and rule text checked (non-in-app)

Per the prompt's focus point 4, these non-in-app files in the range quote these concepts or carry wording mismatches
worth cleaning up alongside the fixes above:

- **`releasing/changelog.d/dialog-keeps-focus.md:8`**: `"An approval card stays reachable while a dialog is open."` ->
  replace banned `"approval card"` with `"approval dialog"` (`website/EDITORIAL_RULES.md`, Vocabulary).
- **`releasing/changelog.d/press-ends-focus-help.md:5`**: `"A help card that keyboard focus had opened..."` -> replace
  banned `"card"` with `"A tooltip that keyboard focus had opened..."` or
  `"Hover help that keyboard focus had opened..."` (`website/EDITORIAL_RULES.md`, Vocabulary).
- **`releasing/changelog.d/unavailable-is-said.md:6-7`**:
  `"On Linux, buttons, ordinary menu commands and list entries say \"unavailable\" as part of their name."` omits `tabs`
  compared to `CONTRACT/keyboard-focus.md` (`R-R6TZG`: `"buttons, ordinary menu commands, tabs and list options"`), and
  puts Linux desktop behavior in the first (entry-candidate) paragraph (`releasing/EDITORIAL_GUIDANCE.md`: omit Linux
  desktop behavior from public notes while unsupported — move platform notes to the second context paragraph for
  curation).
- **`releasing/changelog.d/launcher-messages-scroll.md:5-6`** and
  **`releasing/changelog.d/notification-lists-scroll.md:5-6`**: `"the launcher's buttons"` ->
  `"the session launcher's buttons"` (`website/EDITORIAL_RULES.md`), and both frame the second sentence as an
  instruction (`"press Tab until..."`, `"Press Tab once..."`), which `releasing/EDITORIAL_GUIDANCE.md` avoids.
- **`releasing/changelog.d/sequence-pill-named.md:5-6`**: already lists `"its matches and the keys to use"`, which will
  match the code once finding #1 is applied.
- **`CONTRACT/keyboard-focus.md:204-206` (`R-R6TZG`)**: remains accurate after findings #3 and #4.
- **`crates/gui/farhelm-gui/src/components/CONTRACT.md:259-260` (`R-95RYK`)**: needs a lockstep update if finding #6
  drops paraphrased visible lines in favor of fuller hover help.
