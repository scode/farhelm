+++
summary = "Keyboard and focus: the focus coordinator (the only code that moves focus; homes, traps, opener records, press-to-focus, reveal) and actions and keymap (actions declared once, the terminal pass-through table, physical keys, the one keystroke interceptor and capture slot)."
depends = ["crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/layers"]
implements = ["keyboard-focus","desktop-chrome-and-ui","terminal-core","terminal-tabs","attachments"]

[[owns]]
path = "crates/gui/farhelm-gui/src/actions_tests.rs"
tag = "move"
reason = "(from actions) the keymap's tests; belong in focus/actions/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/actions.rs"
tag = "move"
reason = "root file of the former actions module, merged into focus; moves under crates/gui/farhelm-gui/src/focus/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/focus_tests.rs"
tag = "move"
reason = "the coordinator's tests; belong in focus/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/focus.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "two merged owners (focus coordinator, actions and keymap) with about 35 atomic consumer rules; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "many one-line consumer rules whose details are short; the summary runs a few points over 19%"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "one-line press, key and GPUI trap rules whose detail is barely longer than the summary line"
+++

# Keyboard and focus

What feature code may rely on and must do about keyboard focus and keys. Two owners share this module. The focus
coordinator (`crates/gui/farhelm-gui/src/focus.rs`) implements the product's keyboard focus rules in one place: the
"user moved on" counter, home (the selected session's terminal), the dialog stack's trap and restore, and the record of
who opened what. Actions and keymap (`crates/gui/farhelm-gui/src/actions.rs`) declare every action and key binding, and
run the one keystroke interceptor.

## Summary

**The focus coordinator**

- R-J71VR: The focus coordinator is the only Farhelm code that moves focus (GPUI Kit's text inputs excepted, R-GRAV1).
- R-GRAV1: GPUI Kit's focus moves inside its own text inputs on clicks are accepted.
- R-XBPQ5: While a dialog is open focus moves only inside it or onto an approval card above it; a move between parts of
  one control starts from the part holding focus.
- R-GTEKC: An element tracks a focus handle only through `focus::track`, whose press rule replaces GPUI's.
- R-57V6P: On the page, a result that arrives later moves focus only through `focus::focus_control`.
- R-V4D20: Inside the open dialog, a move to another control goes through `focus::focus_in_layer`.
- R-895Y0: Both do nothing once the user has moved on; `focus_in_layer` also refuses once focus left the dialog.
- R-FZ5CF: A move to a control not drawn yet waits as the window's one pending move until a frame draws it.
- R-RW94D: Any other focus move drops the pending move, and area code never schedules a focus move on a frame itself
  (exception in detail).
- R-MGT79: Area code never defers a focus move with `window.defer`; it calls `focus::focus_in_layer` from the action,
  which waits for the frame.
- R-60DWB: A dialog or menu opened from a button does not focus that button first; whether closing returns focus to that
  button or to where focus was before it opened, when they differ, is undecided (open question).
- R-BW0PR: `focus::move_within_control` scrolls nothing.
- R-4XB1H: A keyboard or app focus move scrolls opted-in containers around the control by the least distance.
- R-7XZJY: Virtualized lists keep their own reveal.
- R-RQADB: The coordinator does not scroll to a layer's start, a control focused before it is first drawn (known gap).
- R-WXCAY: Tabbing to a control below the fold can leave its help hidden (accepted gap).
- R-8GH0R: After every in-process test step exactly one drawn element holds focus; while a modal is open it is in the
  topmost modal, a layer opened above it, or an agent approval card.
- R-C6Q1P: With nothing else focused, focus rests on the home the product names or on the unavailable card, and on the
  window root only when none is on screen; which control is home with an empty fleet is undecided (open question).
- R-QA2VK: The focus ring and focus help show only while the latest press in the window was a key.
- R-HS3P1: A menu item the pointer highlights after keyboard use keeps the ring but shows pointer help.

**Actions and keymap**

- R-VWZ6A: All GUI actions are declared in one place, the actions module.
- R-BKMZE: Buttons, menu items and keys that do the same thing dispatch the same action.
- R-R3P45: A terminal pass-through table in the actions module lists the keys the terminal always receives.
- R-834EB: No key context containing a terminal holds a multi-key chord prefix.
- R-AMSNJ: A bare printable key is never bound in a text field.
- R-17VXP: The shortcuts that ignore repeat list their actions in one place in the actions module.
- R-R94TA: A repeat-ignoring action's handler takes every key that reaches it.
- R-VDCN9: Session Delete and Rename check the shown terminal's marked text before acting.
- R-XQ00Q: Shortcuts matched by key position are rows of one physical-key table.
- R-54985: A mode that takes every key without taking focus arms the one key capture slot.
- R-ZTWH0: An armed capture slot gets every key-down first, held repeats included.
- R-08A13: The capture handler answers consumed or cancel; modifiers alone never reach it.
- R-KMZ31: Arming an armed slot is refused; the holder disarms, and a reset disarms and tells the holder.
- R-52JBW: The capture slot never sees input-method text (known gap).
- R-TWPXK: The terminal drops input-method commits while the capture slot is armed.
- R-9ZHBH: Only the actions module installs GPUI's app-wide keystroke interceptor.

## Rules

### R-J71VR: One code path moves focus

The focus coordinator is the only Farhelm code that moves focus. GPUI's focus calls (`Window::focus`, `blur`,
`focus_next`, `FocusHandle::focus` and the rest) are banned in the GUI crates outside it.

Why: in GPUI moving focus also clears pending keystrokes and refreshes the whole window, which is one more reason for
one owner.

enforced_by: lint:crates/gui/clippy.toml::gpui::Window::focus, lint:crates/gui/clippy.toml::gpui::FocusHandle::focus,
check:scripts/check-gui-lints.py

### R-GRAV1: Kit's own input moves

GPUI Kit moves focus inside its own text inputs on user clicks. Those moves are accepted, and the per-step focus
invariant (R-8GH0R) covers them.

enforced_by: review

### R-XBPQ5: Focus stays in the open dialog

Beyond R-KR9GC (focus stays inside a dialog or menu): the one place outside the open dialog focus may go is an agent
approval card drawn above it (R-EN4P4, the invariant in R-8GH0R). The one move between parts of one control (along a
radio group or a tab strip) happens only from the part that holds focus (`focus::move_within_control`).

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_stays_inside_the_topmost_dialog, review

### R-GTEKC: Tracking focus goes through the coordinator

GPUI focuses any element that tracks a focus handle when it is pressed, with any mouse button, so tracking focus goes
through the coordinator too (`focus::track`), which applies its own press rule in place of GPUI's to a press of every
mouse button. GPUI's `track_focus` is banned outside it.

enforced_by: lint:crates/gui/clippy.toml::gpui::InteractiveElement::track_focus, check:scripts/check-gui-lints.py

### R-57V6P: Late results on the page

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_control_moves_focus_unless_the_user_moved_on_or_a_layer_is_open

### R-V4D20: Moves inside the open dialog

Inside the open dialog, a move to another control goes through `focus::focus_in_layer`: for a result that arrives later
(Settings moving to an agent's switch once its trust read answers), for the user's own action there (the launcher's
Custom choice moving into its flags field), and for a question the prompt draws inline in the dialog, as it opens and
closes.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_moves_focus_inside_the_dialog_and_scrolls_the_control_into_view,
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_from_the_action_moves_to_a_control_the_action_showed

### R-895Y0: Late moves respect the user

Both `focus::focus_control` and `focus::focus_in_layer` do nothing once the user has moved on since the action, and both
scroll the control into view. `focus_in_layer` also does nothing once focus has left that dialog, or for a control drawn
outside it.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_does_nothing_after_the_user_moved_on,
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_refuses_a_target_outside_the_topmost_dialog,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_waiting_focus_in_layer_is_dropped_once_focus_left_the_layer

### R-FZ5CF: The one move waiting for a frame

A control that is not drawn yet (one the action itself makes appear, or any control of a dialog opened in the same
update) becomes the window's one pending move. The coordinator makes it, with the same checks, once a frame has drawn
the control: the position record every control draws while a frame is prepared tells it the target was drawn, and the
move runs once that frame is drawn.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_waits_for_the_frame_that_draws_its_target,
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_asked_as_its_dialog_opens_moves_after_the_first_frame

### R-RW94D: Newer moves win

Any other focus move but the coordinator's own recovery drops the pending move, and so does a layer that took focus
closing with focus returned, so a newer move wins. Area code never schedules a focus move on a frame itself.

Exception: a dialog closed before its first frame keeps the pending move, harmlessly, since its target is never drawn
elsewhere.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_newer_focus_move_replaces_a_waiting_one,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_waiting_focus_in_layer_survives_recovery_from_a_control_that_vanished

### R-MGT79: No deferred focus moves

Review refuses a `window.defer` around a coordinator call that moves focus.

Why: a control an action shows is not drawn while the action runs, nor when a deferred callback queued there runs
(before the next frame), so a move then has no position to scroll to and no layer to check against.

enforced_by: review

### R-60DWB: Where focus returns to an opening button

Common ground: opening a dialog or menu from a button (a session row's menu toggle) does not first focus that button;
closing returns focus to the button if it already held focus when the layer opened.

Why: a focus move made first costs a whole-window refresh and is refused from inside another dialog.

open-question: I0094.10 says such a layer "names that button as where closing returns focus (`focus::ReturnTo::Control`)
rather than focusing it before opening: on macOS a click leaves a button unfocused, so what held focus before the click
would get it back". P0392.1 (R-DK175) says closing "returns focus to where it was before it opened, on every platform,
including those where clicking the button that opened it did not move focus to the button". Today the opener names the
button through `focus::ReturnTo::Control`, and the named button gets focus even when it never held it
(`a_dialog_returns_focus_to_the_control_its_opener_names`). The other side is R-DK175. Old precedence, not a resolution:
P0376.1 (now R-ZQNZD) makes the focus rulebook the maintainer confirmed the intended behavior where the UI differs, and
under I0001.2 (now R-STXSN) the product spec governs observable behavior; both favour P0392.1's side (focus returns to
where it was before the opening).

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_menu_returns_focus_to_the_toggle_its_opener_names,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_returns_focus_to_the_control_its_opener_names

### R-BW0PR: Moves inside a control scroll nothing

`focus::move_within_control`, which carries focus along inside one control as part of the key the user pressed there (a
radio group, a tab strip), scrolls nothing.

enforced_by: review

### R-4XB1H: Reveal by the least distance

A focus move made by the keyboard or by the app, never by a pointer press or hover itself, scrolls every scrolling
container around the focused control that opted in (`focus::scroll_region`, as the dialog frame's body and card do),
innermost first, by the least distance that shows the whole control, as a browser's `scrollIntoView({block: 'nearest'})`
does.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_scrolls_the_least_distance_and_not_at_all_for_a_control_already_in_view,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_press_leaves_a_partly_hidden_control_where_it_is_and_the_apps_focus_move_reveals_it

### R-7XZJY: Virtualized lists reveal themselves

Virtualized lists keep their own reveal; the coordinator's scroll-into-view does not handle them, since their rows are
not all drawn.

enforced_by: review

### R-RQADB: Not-yet-drawn controls are not revealed

A control focused before it is first drawn (a layer's start) has no position, and the coordinator does not scroll to it.

Known gap: the product's archive global confirmation, whose actions are brought into view when it opens, still needs a
way to scroll a layer's start into view.

enforced_by: review

### R-WXCAY: Help below the fold

Tab to a control below the fold of a scrolling dialog body (a Settings switch) scrolls the body the least distance that
shows the control (R-4XB1H), so help drawn under it stays below the fold while the control has focus, and for the last
control Tab never shows it.

Accepted gap, recorded rather than fixed: the component layer cannot tell which help belongs to which control, because
Settings draws its help lines itself, so a fix needs either area code to declare each control's block or a different
alignment in the coordinator's reveal, which every scrolling region would feel.

enforced_by: review

### R-8GH0R: The per-step focus invariant

After every in-process test step: exactly one element holds focus, the frame on screen draws it, and while a modal is
open it is inside the topmost modal (or a layer opened above it) or in an agent approval card. A card is any control
inside the layer manager's approval region; that region is the one place outside the modal the invariant accepts, and
nothing else in the coordinator treats it specially. The harness runs `focus::invariant_violation` after every step.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::the_invariant_catches_focus_on_an_element_the_frame_does_not_draw

### R-C6Q1P: Where focus rests

Beyond R-S0XCJ (focus goes home when nothing holds it): when nothing else holds focus it rests on the home the product's
keyboard focus rules name (the selected session's terminal, a stopped session's card), or on the unavailable card while
it shows in the open session's terminal area, and on the window's root view only when none of those is on screen. Which
control is home with an empty fleet is the open question.

Why: so a key press always reaches Farhelm's own key bindings rather than GPUI Kit's.

open-question: with an empty fleet, I0095.3 has focus rest on "New" ("the selected session's terminal, New, a stopped
session's card"), while P0385.1 (R-R9CNH) says "With no terminal on screen and an empty fleet, focus rests on **Start a
session** in the main pane". Today the session pane makes Welcome's Start a session home over a proven empty fleet
(`crates/gui/farhelm-gui/src/session_pane.rs`), while `focus.rs`'s module docs still say "New when there are no
sessions". Which control is home with an empty fleet? The other side is R-R9CNH. Old precedence, not a resolution:
P0376.1 (now R-ZQNZD) makes the focus rulebook the maintainer confirmed the intended behavior where the UI differs, and
under I0001.2 (now R-STXSN) the product spec governs observable behavior; both favour P0385.1's side (Start a session).

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_goes_home_when_nothing_holds_it_and_never_takes_it_from_a_control

### R-QA2VK: The ring follows the latest press

The focus ring, and the hover help that focus shows, show while the user's latest press in the window was a key rather
than a mouse button (`focus::last_input_was_keyboard`). A key press sets that state and a press of any mouse button
clears it. Pointer movement, the wheel and a modifier pressed alone leave it unchanged.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/list_row.rs::the_ring_and_help_outlast_pointer_movement_and_a_press_ends_the_ring_until_a_key

### R-HS3P1: Pointer-highlighted menu items

Its help stays the pointer's, not focus help (`focus::focus_came_by_keyboard` tells that focus apart).

enforced_by: review

### R-VWZ6A: Actions in one place

enforced_by: review

### R-BKMZE: One action per thing done

enforced_by: review

### R-R3P45: The terminal pass-through table

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_key_the_terminal_or_its_program_owns_reaches_the_terminal

### R-834EB: No chord prefixes over a terminal

Why: GPUI holds the first key of a chord back until the next key shows whether the chord goes on; it gives up after a
second only when that key alone is bound too, or when it types text into an element that accepts text input, and
otherwise waits with no time limit, which includes typing into a terminal.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::the_keymap_takes_no_key_from_a_terminal_and_holds_no_chord_prefix_there

### R-AMSNJ: No bare printable keys in text fields

Why: bound keys never reach the input method.

enforced_by: review

### R-17VXP: Repeat-ignoring shortcuts are listed

The shortcuts the product says ignore repeat list their actions in one place in the actions module; a binding stays
where every other binding is.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_session_shortcut_runs_once_and_again_after_a_release

### R-R94TA: Listed handlers consume their keys

A listed (repeat-ignoring) action's handler must take every key that reaches it, even when it does nothing.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_session_shortcut_in_a_terminal_runs_once_and_never_reaches_it

### R-VDCN9: Delete and Rename refuse during composition

Beyond R-SSWX3 (the session shortcuts ignore composition): GPUI's key events do not say whether an input method is
composing, so the session Delete and Rename handlers ask the shown terminal whether it holds focus and has marked text,
and do not act while it is composing.

enforced_by: review

### R-XQ00Q: One physical-key table

The shortcuts the product matches by key position rather than printed character (the template number keys, Keyboard
shortcuts, terminal text size and terminal tab switching) are rows of one physical-key table in the actions module.

Why: a binding matches only the logical key.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_row_answers_its_own_chord_on_both_platforms

### R-54985: Modes that take every key arm the slot

A mode that takes every key without taking focus (the product's quick-launch sequence) arms the one app-wide key capture
slot in the actions module.

enforced_by: review

### R-ZTWH0: The armed slot sees keys first

Focus cannot move to a capturing element, so the keystroke interceptor hands every key-down to the armed slot's handler
before the physical-key rows, the bindings (Escape's dismiss binding included) and the focused element (a terminal
included), and held repeats with them.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::an_armed_capture_takes_every_key_down_before_the_terminal_bindings_and_rows,
test:crates/gui/farhelm-gui/src/actions_tests.rs::escape_reaches_an_armed_capture_before_the_dismiss_binding

### R-08A13: Consumed or cancel

The handler answers consumed, which stops the key, or cancel, which disarms the slot and lets the key go on as if
nothing had been armed. Modifiers pressed alone never reach it. Its handler may close a layer and disarm from inside.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_cancel_disarms_the_capture_and_the_key_goes_on_to_its_normal_target,
test:crates/gui/farhelm-gui/src/actions_tests.rs::the_capture_handler_may_close_a_layer_and_disarm_from_inside

### R-KMZ31: One holder at a time

Arming an armed slot is refused (`arm_key_capture` is `#[must_use]`), so no mode silently takes the keys from another.
The holder disarms the slot explicitly, and a reset disarms it too, telling the holder through a callback given when it
armed.

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::arming_an_armed_capture_is_refused_until_it_is_disarmed,
test:crates/gui/farhelm-gui/src/session_tests.rs::a_reset_disarms_a_key_capture_and_tells_its_holder

### R-52JBW: Input-method text bypasses the slot

Committed text from a composition, a CJK input source or a dead key (and on Wayland a commit of several characters)
reaches the focused element's input handler without a key-down, so the slot never sees it.

Known gap: refusing such text while the slot is armed falls to the text receiver (R-TWPXK).

enforced_by: review

### R-TWPXK: The terminal drops commits while armed

The terminal's input handler drops input-method commits (composition, CJK input source, dead key, multi-character
Wayland commits) while the key capture slot is armed.

enforced_by: review

### R-9ZHBH: One keystroke interceptor

GPUI's app-wide keystroke interceptor (`gpui::App::intercept_keystrokes`) is banned in the GUI crates outside the
actions module, so the key rules (key capture, physical-key rows, dropped repeats) cannot be bypassed by a second
interceptor.

enforced_by: lint:crates/gui/clippy.toml::gpui::App::intercept_keystrokes, check:scripts/check-gui-lints.py
