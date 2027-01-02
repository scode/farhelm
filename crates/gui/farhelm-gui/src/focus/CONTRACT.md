+++
summary = "Keyboard and focus: the focus coordinator (the only code that moves focus; homes, traps, opener records, press-to-focus, reveal) and actions and keymap (actions declared once, the terminal pass-through table, physical keys, the one keystroke interceptor and capture slot)."
depends = ["crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/voice","crates/gui/farhelm-input-mapping","crates/gui/farhelm-gui/src/session_list","vendor","crates/gui/farhelm-gui/src/session_pane"]
implements = ["keyboard-focus","desktop-chrome-and-ui","terminal-core","terminal-tabs","attachments","templates-quick-launch","direct-agents","helm-connection","open-url-and-tunnels"]
implements_rules = ["R-6VHWT","R-EF4P7","R-AM5N4","R-2P4J5","R-7PYY6","R-AE8SZ","R-14JB5","R-8XZ82","R-46MDH","R-SD38R","R-2743Q","R-WSGMQ","R-TB8SP","R-8NRAE"]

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
kind = "summary"
reason = "37 rule summaries come to 4.2 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Keyboard and focus

What feature code may rely on and must do about keyboard focus and keys. Two owners share this module. The focus
coordinator (`crates/gui/farhelm-gui/src/focus.rs`) implements the product's keyboard focus rules in one place: the
"user moved on" counter, home (the selected session's terminal, or a directly integrated agent's surface), the dialog
stack's trap and restore, and the record of who opened what. Actions and keymap
(`crates/gui/farhelm-gui/src/actions.rs`) declare every action and key binding, and run the one keystroke interceptor.

## Summary

**The focus coordinator**

- R-J71VR: The focus coordinator is the only Farhelm code that moves focus (GPUI Kit's text inputs excepted, R-GRAV1).
- R-GRAV1: GPUI Kit's focus moves inside its own text inputs on clicks are accepted.
- R-XBPQ5: While a layer keeps Tab inside it (a dialog, a menu with its submenus, or a question over the page), focus
  stays in the topmost such layer, a layer above it or the approval region (R-8GH0R). Reject outside screen-reader focus
  requests and opener focus moves before focus changes, including during composition. After rejection, until the next
  frame settles or focus is handed off, the first intercepted key must not activate the control that kept focus. Armed
  capture and dictation cancellation still take precedence. Recover actual stray focus after the next frame or on the
  first earlier intercepted key press, consuming that key unless armed capture or dictation cancellation takes it.
  Return to the control that had focus. If it is gone, follow R-KR9GC for a layer or R-EN4P4 for a card. A move between
  parts of one control starts from the part holding focus.
- R-GTEKC: An element tracks a focus handle only through `focus::track` or its button variant `focus::track_button`.
  Both use the same press rule in place of GPUI's.
- R-57V6P: On the page, a result that arrives later moves focus only through `focus::focus_control` or, for the terminal
  the user chose, `focus::choose_terminal`.
- R-V4D20: Inside the open dialog, a move to another control goes through `focus::focus_in_layer`.
- R-895Y0: `focus::focus_control` and `focus::focus_in_layer` do nothing once the user has moved on; `focus_in_layer`
  also refuses once focus left the dialog.
- R-FZ5CF: In the open dialog or menu, a move to a control not drawn yet waits as the window's one pending move until a
  frame draws it. An action that resizes the scroll region and requests a redraw can ask a drawn Tab stop to wait for
  fresh bounds the same way. On the page, `focus::focus_control` moves focus at once.
- R-RW94D: Focus moves other than the coordinator's own recovery drop the pending move. Returning focus on close also
  drops it. Area code never schedules a focus move on a frame itself. An action, push or helm reply that removes a
  control may name a recovery target for one frame via `focus::recover_in_layer_to`. Under another layer the update uses
  `layers::return_instead_to` instead, which holds until that layer closes. Only a safe replacement qualifies on returns
  under R-EN4P4.
- R-MGT79: Area code never defers a focus move with `window.defer`. From the action it calls `focus::focus_in_layer` in
  the open dialog or menu, which waits for the frame. On the page it calls the coordinator as in R-57V6P, which moves
  focus at once.
- R-60DWB: A dialog or menu opened from a button does not focus that button first; closing follows R-DK175, including
  safe returns under R-EN4P4.
- R-BW0PR: `focus::move_within_control` scrolls nothing.
- R-4XB1H: A keyboard or app focus move scrolls opted-in containers around the control by the least distance.
- R-3ZXYP: Give `focus::reveal_bounds` last-drawn window bounds. For a drawn control it scrolls opted-in regions
  innermost first by the least distance with margin, counting scrolls since draw, without moving focus. Only an offset
  change requests a redraw.
- R-7XZJY: Virtualized lists keep their own reveal.
- R-RQADB: The coordinator does not scroll to a control focused before it is first drawn: a layer's start (known gap),
  or a page control focused in the update that shows it.
- R-WXCAY: Tabbing to a control below the fold can leave its help hidden (accepted gap).
- R-8GH0R: After every in-process test step exactly one drawn element holds focus; while a layer that keeps Tab inside
  it is open (R-XBPQ5) it is in the topmost such layer, a layer opened above it, or an agent approval card.
- R-C6Q1P: With nothing else focused, focus rests on the home the product names (Welcome's Start a session over an empty
  fleet), on the unavailable card, or on the text of the Open-Source Notices window, and on the window root only when
  none is on screen.
- R-QA2VK: The focus ring and focus help show only while the latest press in the window was a key. A click that only
  brings a Mac window forward doesn't count (R-RXA7R).
- R-HS3P1: A menu item the pointer highlights after keyboard use keeps the ring but shows pointer help.

**Actions and keymap**

- R-VWZ6A: All GUI actions are declared in one place, the actions module.
- R-BKMZE: Buttons, menu items and keys that do the same thing dispatch the same action.
- R-R3P45: The actions module's pass-through table protects the terminal's keys from bindings. The configured voice
  shortcut, the cancelling key and its repeats (R-6VHWT), and plain Escape during dictation are intercepted before
  bindings run (R-Y35VV).
- R-834EB: No key context containing a terminal holds a multi-key chord prefix.
- R-AMSNJ: A bare printable key is never bound in a text field.
- R-17VXP: The shortcuts that ignore repeat list their actions in one place in the actions module; a key that ignores
  repeat only for one owner in some states (an agent editor's Escape and Ctrl+C) is checked in that owner's hook
  instead.
- R-R94TA: A repeat-ignoring action's handler takes every key that reaches it.
- R-VDCN9: Session Delete and Rename check whether the shown surface holds focus with marked text (a terminal, the
  opening tab, or a directly integrated agent's drawn prompt editor or the text field of its open form, R-YC4WY) before
  acting.
- R-XQ00Q: Shortcuts matched by key position are rows of one physical-key table.
- R-54985: A mode that takes every key without taking focus arms the one key capture slot. Changing sections or closing
  Settings disarms its recorder. Active dictation leaves the slot free and takes only its own keys (R-Y35VV).
- R-ZTWH0: An armed capture slot gets every key-down first, held repeats included.
- R-08A13: The capture handler answers consumed or cancel; modifiers alone never reach it.
- R-KMZ31: Arming an armed slot is refused; the holder disarms, and a reset disarms and tells the holder.
- R-52JBW: The capture slot never sees input-method text (known gap).
- R-TWPXK: The terminal, the opening tab included (R-8E0C9), drops input-method commits while the capture slot is armed.
- R-9ZHBH: Only the actions module installs GPUI's app-wide keystroke interceptor.
- R-7H6BW: Inside a key binding's action, `focus::key_held` says whether the key-down behind it was a held repeat,
  except in the action of a replayed held-back chord key, which reads the key-down before it (detail).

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

### R-XBPQ5: Focus stays in the open dialog, menu or question

Beyond R-KR9GC (focus stays inside a dialog or menu): the one place outside the open dialog focus may go is an agent
approval card drawn above it (R-EN4P4, the invariant in R-8GH0R). The one move between parts of one control (along a
radio group or a tab strip) happens only from the part that holds focus (`focus::move_within_control`).

While a layer that keeps Tab inside it is open, reject a screen reader's focus request outside the topmost such layer,
the layers opened above it and the approval region (R-8GH0R) before keyboard focus changes. If focus nevertheless
strays, undo that move after the next frame, or at the next intercepted key press if that comes first. That key then
does nothing, unless an armed key capture (R-ZTWH0) or cancelling dictation takes it, so it never activates the stray
target (R-2J825). Focus returns to the control that had it, on an approval card included. If a control inside the
topmost layer is gone, focus moves to the closest remaining one there (R-KR9GC). If a control on an approval card is
gone, focus returns as R-EN4P4 says, so it never lands on a destructive control by proximity.

A menu and its submenus count as one layer here, so focus may be on an item of the parent menu while a submenu is open
(R-714H9). A question drawn in the page or in a form (R-4F46F), a popover that never takes focus (R-X9JFN) and one that
lets Tab through (R-6Z885) are no such layers, and focus may leave them. A press on the opener of a menu or question
that stays open must not move focus outside the allowed controls, even momentarily on Linux. Neither that press nor a
rejected accessibility request can send text to a covered control, whether the input method commits without a key press
or consumes a key.

Keep the same protection against a racing key when the move is rejected (R-2J825). Until the next frame settles or focus
is handed off, the first intercepted key must not activate the control that kept focus. The same capture and dictation
exceptions apply.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_stays_inside_the_topmost_dialog,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_rejected_focus_keeps_composition_in_the_dialog,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_menu_and_a_question_keep_input_off_the_page_until_release,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_screen_reader_can_move_between_a_submenu_and_its_parent,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_rejected_focus_does_not_activate_either_button,
test:crates/gui/farhelm-gui/src/layers_tests.rs::moving_to_cancel_after_rejection_allows_enter,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_focus_request_may_reach_a_card_over_a_dialog_but_not_the_page,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_request_for_a_control_behind_a_dialog_leaves_typing_in_the_dialog,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_key_right_after_a_request_behind_a_dialog_presses_nothing,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_stray_request_as_the_card_vanishes_returns_to_cancel,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_focus_request_leaves_neither_the_menu_nor_its_question,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_press_on_the_open_menus_own_button_leaves_focus_in_it,
review

### R-GTEKC: Tracking focus goes through the coordinator

GPUI focuses any element that tracks a focus handle when it is pressed, with any mouse button, so tracking focus goes
through the coordinator too (`focus::track` and `focus::track_button`). Both use the same handler for every mouse
button. GPUI's `track_focus` is banned outside the coordinator.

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
scroll the control into view, `focus_control` only if it is already drawn (R-RQADB). `focus_in_layer` also does nothing
once focus has left that dialog, or for a control drawn outside it.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_does_nothing_after_the_user_moved_on,
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_refuses_a_target_outside_the_topmost_dialog,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_waiting_focus_in_layer_is_dropped_once_focus_left_the_layer

### R-FZ5CF: The one move waiting for a frame

In the open dialog or menu, a control that is not drawn yet (one the action itself makes appear, or any control of a
dialog opened in the same update) becomes the window's one pending move (`focus::focus_in_layer`). An action that
resizes the scroll region and requests a redraw can use `LayerTarget::AfterLayout` for a drawn Tab stop. This puts the
move in the same slot so a pinned error can take its space before the field scrolls into view. The coordinator makes it,
with the same checks, once a frame has drawn the control: the position record every control draws while a frame is
prepared tells it the target was drawn, and the move runs once that frame is drawn. On the page `focus::focus_control`
keeps no pending move: it moves focus at once, also to a control that the same update makes appear, and doesn't scroll
to one that isn't drawn yet (R-RQADB).

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_waits_for_the_frame_that_draws_its_target,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_drawn_control_can_wait_for_fresh_bounds,
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_in_layer_asked_as_its_dialog_opens_moves_after_the_first_frame

### R-RW94D: Newer moves win

Any other focus move but the coordinator's own recovery drops the pending move, and so does a layer that took focus
closing with focus returned, so a newer move wins. Area code never schedules a focus move on a frame itself.

An action that may remove the control holding focus, in a dialog whose rule sends focus somewhere other than the closest
remaining control (R-KR9GC; the launcher's template shortcuts send it to the search, R-ESBSE), says so from the action
with the coordinator's `focus::recover_in_layer_to`; the coordinator, not area code, waits for the next frame, and
recovery in that frame goes to the named control unless the user has moved on since the action (R-8E0C9). The preference
ends with that frame, and the moves that drop the pending move drop it too.

An update can take a control away with no action of the user's at that moment: a pushed one (a finished snapshot build's
button, R-X40DV), or an answer from the helm to a read or a Delete (a leftover sandbox or container that is gone or
being cleaned up). The code that applies the update then names the target, with a mark taken as it does so: presses made
before the update don't count as moving on, and a press after it does. If a dialog or menu covers the layer the control
was in, nothing loses focus yet, so the target is kept with the covering layer instead (`layers::return_instead_to`):
closing that layer moves focus to the target when the control it would return focus to (R-DK175) is gone, and otherwise
returns focus as usual. On every return under R-EN4P4, including a card's dialog or warning closing over a confirmation
or menu, the named target can replace a missing control only if safe to focus.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_newer_focus_move_replaces_a_waiting_one,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_returns_safely_when_the_prior_control_goes,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::focus_follows_a_sandbox_and_goes_to_refresh_when_it_is_gone,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::focus_follows_a_container_and_goes_to_refresh_when_it_is_gone,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::enter_builds_only_on_the_build_button,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_build_finished_behind_settings_leaves_focus_off_launch,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_waiting_focus_in_layer_survives_recovery_from_a_control_that_vanished,
test:crates/gui/farhelm-gui/src/focus_tests.rs::recovery_in_the_next_frame_goes_to_the_preferred_control,
test:crates/gui/farhelm-gui/src/focus_tests.rs::closing_a_dialog_goes_to_the_control_named_for_one_that_went_under_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::returning_from_a_card_uses_the_covered_dialogs_named_target,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_recovery_preference_speaks_only_for_the_next_frame,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_recovery_preference_is_refused_once_the_user_moved_on,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_recovery_preference_is_dropped_by_a_newer_focus_move,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_recovery_preference_is_dropped_when_its_layer_closes_and_reopens

### R-MGT79: No deferred focus moves

Review refuses a `window.defer` around a coordinator call that moves focus.

Why: a control an action shows is not drawn while the action runs, nor when a deferred callback queued there runs
(before the next frame), so a move then has no position to scroll to and, in a dialog, no layer to check against. On the
page there is no layer to check. Code that needs such a control in view may defer `focus::reveal_control` from the
render that draws it, which moves no focus.

enforced_by: review

### R-60DWB: Where focus returns to an opening button

Opening a dialog or menu from a button (a session row's menu toggle) does not first focus that button. Subject to
R-DK175's exceptions, closing returns focus to the button only if it held focus when the layer opened. A Mac click
leaves a button unfocused. For the safe returns from a card's dialog or warning specified in R-DK175, use R-EN4P4.

Why: a focus move made first costs a whole-window refresh and is refused from inside another dialog.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_menu_opened_by_a_click_that_focuses_nothing_returns_focus_where_it_was,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_menu_opened_by_a_click_that_focuses_its_toggle_returns_focus_to_the_toggle,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_warning_returns_safely_while_its_opener_survives,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::card_warning_skips_settings_cancel,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_skips_recording_discard,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_returns_focus_to_its_named_button_only_if_the_button_held_focus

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

### R-3ZXYP: Revealing part of a control

Give `focus::reveal_bounds` the control's handle and the bounds to show in window coordinates from the last drawn frame.
It ignores a control that frame didn't draw (R-RQADB). Each enclosing `focus::scroll_region`, innermost first, scrolls
vertically by the least distance that shows those bounds with the usual reveal margin, as far as it can. Count any
scrolling since that frame, including what the inner regions just did (R-SDZDW). Request a redraw only if an offset
changed.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::reveal_bounds_scrolls_only_for_the_requested_part_of_a_drawn_control

### R-7XZJY: Virtualized lists reveal themselves

Virtualized lists keep their own reveal; the coordinator's scroll-into-view does not handle them, since their rows are
not all drawn.

A scroller that leaves out only content that can't take focus, with space of its exact height in its place, isn't one of
them. Every control in it is drawn where it belongs, so the coordinator reveals it (a direct agent's transcript,
R-9AFFA).

enforced_by: review

### R-RQADB: Not-yet-drawn controls are not revealed

A control focused before it is first drawn (a layer's start, or a control `focus::focus_control` focuses in the update
that shows it) has no position, and the coordinator does not scroll to it.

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

After every in-process test step: exactly one element holds focus, the frame on screen draws it, and while a layer that
keeps Tab inside it (a dialog, a question over the page, a menu with its submenus) is open, it is inside the topmost
such layer (or a layer opened above it) or in an agent approval card. A card is any control inside the layer manager's
approval region. That region is the one place outside the layer the invariant accepts. R-54J4H, R-EN4P4, R-613A0 and
R-P1QYF say how the coordinator enters it, keeps Tab in it, moves between waiting cards and returns from it. The harness
runs `focus::invariant_violation` after every step.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::the_invariant_catches_focus_on_an_element_the_frame_does_not_draw

### R-C6Q1P: Where focus rests

Beyond R-S0XCJ (focus goes home when nothing holds it): when nothing else holds focus it rests on the home the product's
keyboard focus rules name (the selected session's terminal or direct-agent surface, a stopped session's card, and
Welcome's Start a session with no terminal on screen and an empty fleet, R-R9CNH), or on the unavailable card while it
shows in the open session's terminal area. In the Open-Source Notices window (R-NHE74) it rests on the notices' text, so
the scroll keys work as soon as the window opens. It rests on a window's root view only when none of those is on screen.

Why: so a key press always reaches Farhelm's own key bindings rather than GPUI Kit's.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_goes_home_when_nothing_holds_it_and_never_takes_it_from_a_control,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_notices_scroll_from_the_keyboard_as_soon_as_they_open

### R-QA2VK: The ring follows the latest press

The focus ring, and the hover help that focus shows, show while the user's latest press in the window was a key rather
than a mouse button (`focus::last_input_was_keyboard`). A key press sets that state and a press of any mouse button
clears it, except the click that brings a Mac window forward (R-RXA7R). Pointer movement, the wheel and a modifier
pressed alone leave it unchanged.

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

The table applies to keys that reach the keymap. Dictation takes its shortcut, the key that cancels a held recording and
its repeats (R-6VHWT) and can take plain Escape while opening or listening (R-2P4J5). Ordinary typing still reaches the
terminal in hands-free mode.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_key_the_terminal_or_its_program_owns_reaches_the_terminal

### R-834EB: No chord prefixes over a terminal

Why: GPUI holds the first key of a chord back until the next key shows whether the chord goes on; it gives up after a
second only when that key alone is bound too, or when it types text into an element that accepts text input, and
otherwise waits with no time limit, which includes typing into a terminal.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::the_keymap_takes_no_key_from_a_terminal_and_holds_no_chord_prefix_there

### R-AMSNJ: No bare printable keys in text fields

Bound keys never reach the input method. In a directly integrated agent's prompt editor plain letters and digits type
even when the editor is empty. Only with focus on the permission answers do plain `y`, `a`, `n` and digits answer a
request (R-N40W8). The surface's own key listener checks for composition first. The same listener reads Space and the
digits for the options of a direct agent's form (R-YC4WY), and never while its text field has focus.

enforced_by: review

### R-17VXP: Repeat-ignoring shortcuts are listed

The shortcuts the product says ignore repeat list their actions in one place in the actions module; a binding stays
where every other binding is.

The list is for actions that ignore repeat wherever their binding wins. A key that ignores repeat for one owner and only
in some states (a directly integrated agent's composer: Escape in the editor, Ctrl+C with nothing selected, R-DBDAA) is
checked in that owner's hook instead, because listing Kit's action would drop its repeats in every text field (R-QG05J).
An action that arrives without its key event asks `focus::key_held` (R-7H6BW), which reports the latest key-down
recorded before any binding (R-WDPFA), until a click; a key-down listener reads `is_held` directly.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_session_shortcut_runs_once_and_again_after_a_release

### R-R94TA: Listed handlers consume their keys

A listed (repeat-ignoring) action's handler must take every key that reaches it, even when it does nothing.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_session_shortcut_in_a_terminal_runs_once_and_never_reaches_it,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_terminal

### R-VDCN9: Delete and Rename refuse during composition

Beyond R-SSWX3 (the session shortcuts ignore composition): GPUI's key events do not say whether an input method is
composing, so the session Delete and Rename handlers ask the shown surface whether it is composing, and do not act while
it is: a terminal or the opening tab (R-8E0C9) when it holds focus and has marked text, or a directly integrated agent's
surface when its prompt editor, or the text field of its open form (R-YC4WY), is drawn, holds focus, and has marked
text. That marked text is read with the window and app taken mutably, which the handlers have.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::session_shortcuts_ignore_a_focused_terminal_composition,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::session_shortcuts_ignore_a_composing_direct_agent_editor,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::shortcuts_ignore_a_composing_form,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::leaving_or_hiding_a_composing_direct_agent_editor_commits_the_text_and_blocks_no_shortcut,
test:crates/gui/farhelm-gui/src/terminal/set/tests/keys.rs::marked_text_follows_the_opening_tab_into_its_terminal

### R-XQ00Q: One physical-key table

The shortcuts the product matches by key position rather than printed character (the template number keys, Keyboard
shortcuts, terminal text size and terminal tab switching) are rows of one physical-key table in the actions module.

Why: a binding matches only the logical key.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_row_answers_its_own_chord_on_both_platforms

### R-54985: Modes that take every key arm the slot

Quick launch and the Settings shortcut recorder use the one app-wide capture slot. Changing sections or closing Settings
disarms the recorder (R-KMZ31). Active dictation leaves the slot free and takes only its own keys (R-Y35VV).

enforced_by: review

### R-ZTWH0: The armed slot sees keys first

Focus cannot move to a capturing element, so the keystroke interceptor hands every key-down to the armed slot's handler
before the physical-key rows, the bindings (Escape's dismiss binding included) and the focused element (a terminal
included), and held repeats with them.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::an_armed_capture_takes_every_key_down_before_the_terminal_bindings_and_rows,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::voice_capture_rejects_the_approval_shortcut,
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

The terminal's input handler, which the opening tab shares, drops input-method commits (composition, CJK input source,
dead key, multi-character Wayland commits) while the key capture slot is armed. A directly integrated agent's prompt
editor is a text field, not the terminal: it shares the text fields' gap (R-52JBW) rather than dropping commits.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_dead_key_in_a_sequence_leaves_no_composition_behind,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_composed_commit_during_quick_launch_stays_out_of_the_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests/keys.rs::a_commit_during_key_capture_stays_out_of_early_typing

### R-9ZHBH: One keystroke interceptor

GPUI's app-wide keystroke interceptor (`gpui::App::intercept_keystrokes`) is banned in the GUI crates outside the
actions module, so the key rules (key capture, physical-key rows, dropped repeats) cannot be bypassed by a second
interceptor.

enforced_by: lint:crates/gui/clippy.toml::gpui::App::intercept_keystrokes, check:scripts/check-gui-lints.py

### R-7H6BW: A binding's action can ask whether its key was held

GPUI hands a key binding's action no event, and runs it before any key listener could read the key-down (R-RP3S2), so an
action that must not act on a held key's repeat reads `focus::key_held` instead. Inside a key binding's action it says
whether the key-down that triggered it is a held repeat: the keystroke interceptor records every key-down's held flag
before the key capture, a physical-key row or a binding acts on it (R-WDPFA), keys the capture consumes and repeats it
swallows included.

Outside a binding's action it means little. It is the latest key-down's flag until a click, which clears it (the
interceptor never sees a release, so an action with no key behind it, after a held key was let go and before any other
press or click, reads as held), and GPUI's replay of a held-back chord key never reaches the interceptor, so a replayed
key's action reads the key-down before it.

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::a_binding_action_reads_whether_its_own_key_down_was_held,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_key_never_answers_across_a_click_and_a_fresh_press_does
