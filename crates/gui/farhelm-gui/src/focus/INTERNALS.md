# Keyboard and focus: internals

Focus rules, dismissal guards, keystroke order and GPUI traps.

## Summary

**The focus coordinator**

- R-TQE7R: A home counts only while the frame on screen draws it; until then focus rests on the window root.
- R-WRNKE: Button-like controls never take focus from a right or middle press; on macOS no click focuses them.
- R-QCGPR: An element that takes focus when pressed takes it from any mouse button.
- R-ED8A6: A press-focusing element takes focus only if the press did not move focus into a control inside it.
- R-GWYZ0: A focus move a closing layer makes during the press does not count as the press being taken.
- R-R9P8N: A press on the page's empty space that no element took sends focus home.
- R-MC09V: On macOS Tab follows Keyboard navigation at every press, except per R-HHRNV and R-QHC43. Linux reaches all
  controls.
- R-X3YRT: Key presses count toward "the user moved on" before any binding runs, and keys an input method takes count
  when the platform reports them.
- R-B6QNX: For 500 ms guard Escape after it closes the last menu or dialog, cancels dictation or leaves a card with no
  focus-taking layer open, and plain session Escape/Enter after opted-in auto-close. Holds stay caught longer. Other
  fresh keys, IME text or clicks end it. Focus-taking layers get fresh presses at once.
- R-TJPYT: A held key counts only where it was first pressed: once focus has moved, its repeats do nothing until a fresh
  press or a click, except for keys that walk through controls and shortcuts that repeat across tabs (detail).
- R-WDPFA: A key press is recorded before anything acts on it.
- R-A1GBA: GPUI's own `last_input_was_keyboard` does not decide the ring or focus help.
- R-GWT54: Clippy bans GPUI's `Window::last_input_was_keyboard` in the GUI crates.
- R-SDZDW: Scroll-into-view works from where controls were last drawn and asks for its own frame.
- R-M4H51: The coordinator's focus-lost listener asks for one more frame.
- R-7MSZ7: A GPUI focus handle is a Tab stop only when built with `.tab_stop(true)`.
- R-DQE7Y: A virtualized row that can hold focus is registered with `ListState::splice_focusable`.
- R-3R00D: The coordinator knows a highlight is shown through the prompt's one-shot `when_shown` callback.

**The keystroke interceptor and the keymap**

- R-QG05J: The interceptor drops a held repeat when the binding GPUI would try first runs a listed action.
- R-N4AK9: A physical-key row matches a key position and exact modifiers by the key's native identity.
- R-DYCFS: For keys left by the after-close guards, capture, dictation and R-XBPQ5's check, the interceptor matches
  physical-key rows before any binding or listener and stops the key; R-TJPYT's check for a key first pressed elsewhere
  comes after the rows.
- R-QDSMJ: Only a key event with no native identity is matched by its unshifted US key.
- R-D2K6J: Refusing a physical-key chord typed mid-composition is the action handler's job.
- R-CVHG3: On Linux the shortcuts overview can open for a press that began during composition (known gap).
- R-RP3S2: Keys a terminal must receive get `NoAction` bindings in the terminal context.

## Rules

### R-TQE7R: Only a drawn home counts

A home counts only while the frame on screen draws it. The coordinator gives an undrawn home no focus, leaves focus on
the window's root (a dialog that returns focus home included), and after every frame sends a window resting on its root
home once that frame draws it. Homes go undrawn in ordinary use when the interrupted card is made home before its first
frame, or when Welcome's Start a session is disabled during a launch or a host change. GPUI's own focus-lost report does
not catch an undrawn focused handle when the frame before drew nothing focused either.

Why: GPUI gives focus to a handle whether or not anything draws it, and key dispatch for a focused handle missing from
the frame starts above the root's key context, so Tab, Escape and every binding stop working.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_home_the_frame_does_not_draw_is_no_home_until_a_frame_draws_it,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_returning_to_an_undrawn_home_leaves_focus_on_the_root

### R-WRNKE: Which presses focus a button

A button-like control (`OnPress::Control`: buttons, menu items, checkboxes, radio options, tabs) never takes focus from
a right or middle press. On macOS no click focuses one; on Linux only a primary press does.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_click_focuses_a_button_only_where_the_platform_rule_says,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_right_or_middle_press_focuses_a_terminal_but_not_a_button

### R-QCGPR: Press-focusing elements take any button

An element that takes focus when pressed (the terminal, a dialog's empty space) takes it from any mouse button.

Why: so the keys typed after a right or middle click into a full-screen program reach it.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_right_or_middle_press_focuses_a_terminal_but_not_a_button

### R-ED8A6: Where focus went decides

An element that takes focus when pressed takes it only from a press that did not move focus into it, because GPUI hands
the press to the controls under the pointer first: a click into a dialog's text field is the field's, not a click on the
dialog's empty space. Where focus went tells them apart, not a prevented default (GPUI's usual signal), because the
coordinator prevents the default on every control to keep GPUI from focusing it.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_click_into_a_dialogs_text_field_leaves_the_field_focused

### R-GWYZ0: A closing layer's move is not the press's

A move a closing layer makes during the same press (focus going back to a menu's opener when the press closed the menu)
does not count as the press being taken, so a click on a dialog's empty space focuses the dialog whether or not a
select's list inside it was open.

enforced_by: review

### R-R9P8N: Empty space sends focus home

Why: GPUI would otherwise focus the window's root on a right or middle press there, taking the keys from the terminal.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::empty_page_space_sends_focus_home_from_a_card,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_right_or_middle_press_on_the_pages_empty_space_sends_focus_home

### R-MC09V: Tab reach per platform

Read Keyboard navigation on every Tab or Shift+Tab. Off by default, it limits both to text fields, pop-ups, prompt
settings (R-QHC43) and enabled answers to destructive questions. A walk from the approval region also reaches its
buttons and waiting headers (R-HHRNV). With it on, with Option or on Linux, both reach all controls. Chat takes Tab to
permission answers first (R-7Q1B1).

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::the_tab_setting_is_read_on_every_press,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::restricted_tab_walks_the_card_and_waiting_headers_on_the_page,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::tab_can_leave_delete_even_when_buttons_are_skipped,
test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_skips_buttons_unless_every_control_is_reached_and_option_tab_reaches_them

### R-X3YRT: Every key counts as moving on

Key presses count toward "the user moved on" where GPUI shows every keystroke before any binding runs: a key a binding
handles (Farhelm's Tab and Escape, GPUI Kit's editing keys in a text input) never reaches an ordinary key listener.

A key an input method takes is no keystroke to GPUI. It counts at the root, through the event the vendored platform code
sends for it: on macOS for each such key that is not a held repeat, on Wayland for composition text and for a commit
longer than one byte (a shorter one arrives as a key press). Wayland reports text, not keys, which leaves the known gap
R-R42A3 lists.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::what_counts_as_the_user_moving_on, review

### R-B6QNX: The after-close guard

The keystroke interceptor uses one after-close slot (R-REG31). Both intervals include the 500 ms endpoint
(`CLOSING_REPEAT`). A new focus-taking layer ends either guard for fresh presses.

After Escape closes the last dialog or menu, cancels dictation (opening or listening) or leaves an approval card with no
focus-taking layer open, swallow a second tap. A direct agent's slash menu counts despite taking no focus. Other layers
that take no focus, such as a link display, stop only the held key (R-6V6DF). A fresh Escape can still dismiss a
focus-taking layer left open, and leaving a card with one open stops only held repeats.

When a menu closes itself (R-7W585), time from the close. With no focus-taking layer, swallow unmodified Escape and
Enter headed into a terminal or direct-agent context. Each counts as moving on (R-X3YRT), leaves the guard armed and
stays caught while held, even past 500 ms. Any other fresh press, input-method text or a click clears the guard. As on
other closes, also stop repeats of the last key pressed before the close, even walking keys R-TJPYT would let through.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_second_escape_right_after_the_command_menu_stops_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_terminal,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog,
test:crates/gui/farhelm-gui/src/focus_tests.rs::auto_close_guards_the_terminal_through_half_a_second,
test:crates/gui/farhelm-gui/src/focus_tests.rs::auto_close_guards_a_direct_agent_through_half_a_second,
test:crates/gui/farhelm-gui/src/focus_tests.rs::other_input_ends_the_auto_close_guard,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_new_layer_ends_auto_close_for_fresh_keys_only,
test:crates/gui/farhelm-gui/src/focus_tests.rs::auto_close_stops_a_held_arrow,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_press_caught_after_auto_close_stays_caught_while_held,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_after_the_open_menu,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_second_escape_after_the_last_layer_closed_reaches_nothing_within_the_interval,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_held_escape_closes_one_layer_and_a_second_press_the_next,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_closes_the_menu_and_keeps_the_draft_and_the_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_quick_escape_after_a_link_display_still_interrupts

### R-TJPYT: Held keys never cross a handoff

Beyond R-9K1CK (a held or composing Enter never answers or confirms): for Enter and every other key the coordinator
keeps a held repeat from crossing the focus handoff (the answering Enter's auto-repeat must not submit a terminal's
draft), including a held Tab when a caret menu closes. The same holds for any other move of focus while the key is down:
a session chosen from its row, a pressed control that goes away, a shell tab that exits. Only Tab, the arrows, Page Up,
Page Down, Home and End, with or without modifiers, keep repeating after such a move, because moving on is what they
were pressed for. They stop too when focus is now in a terminal or in a text field of a directly integrated agent's
surface, where they mean something else. A tab shortcut that is meant to repeat across tabs still does. A fresh key
press, a key an input method takes or a click ends the guard.

Known gap: the check sees only repeats the platform marks as held. Text an input method commits is not among them: it
arrives without a key-down (R-52JBW) or, for a single ASCII character on Wayland, as a key-down never marked held
(R-K1HWE), so a held letter can still type after focus has moved. On Wayland an input method's key is known only by its
text, so composition text or a commit longer than one byte ends this guard, and the after-close guard (R-B6QNX) with it,
even when it is sent again without a key press (R-R42A3).

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_layer_closed_without_a_key_swallows_only_a_key_still_held,
test:crates/gui/farhelm-gui/src/focus_tests.rs::another_key_ends_the_escape_guard,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_key_held_from_elsewhere_never_edits_a_text_field,
test:crates/gui/farhelm-gui/src/focus_tests.rs::backspace_held_through_a_composition_goes_on_deleting,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_key_the_input_method_takes_ends_the_closing_guard,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_click_lets_a_held_key_act_where_it_landed,
test:crates/gui/farhelm-gui/src/focus_tests.rs::held_tab_and_arrows_walk_on_through_controls,
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_key_held_from_elsewhere_never_reaches_a_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::enter_held_on_a_session_row_types_nothing_into_the_terminal_it_opens,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_key_held_through_a_reconnect_reaches_no_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::enter_held_on_a_direct_agents_row_neither_sends_nor_answers,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_held_into_a_prompt_editor_stops_there

### R-WDPFA: Presses are recorded first

The coordinator records a key press (`note_press`) before anything acts on the key. A layer that the key capture closes
(its handler runs inside the keystroke interceptor) is therefore taken as closed by that press, which the after-close
guards (R-B6QNX, R-TJPYT) depend on, as does the record of what held focus when the key went down (R-TJPYT). GPUI shows
no key release before bindings run, and the focus guards need none: a held repeat is marked as one, and only a fresh
press follows a release. Voice dictation observes window key-up and `ModifiersChangedEvent` separately to distinguish a
tap from a hold.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_layer_the_key_capture_closes_is_taken_as_closed_by_that_press

### R-A1GBA: The coordinator's own keyboard flag

GPUI's own `last_input_was_keyboard` does not decide whether the ring and focus help show (R-QA2VK). GPUI's own uses of
it (hover styles held back while the keyboard is in use) are unchanged.

Why: GPUI clears its flag on any pointer movement, which took the ring from a keyboard user who nudged the mouse while
the help their Tab had shown stayed up.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/list_row.rs::the_ring_and_help_outlast_pointer_movement_and_a_press_ends_the_ring_until_a_key

### R-GWT54: GPUI's flag is banned

Clippy bans GPUI's `Window::last_input_was_keyboard` in the GUI crates, so their code reads the coordinator's flag
instead.

enforced_by: lint:crates/gui/clippy.toml::gpui::Window::last_input_was_keyboard, check:scripts/check-gui-lints.py

### R-SDZDW: Reveal from the last drawn positions

The scroll-into-view (R-4XB1H) works from where controls were last drawn, moved by any scroll since then, and asks for
its own frame.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_second_focus_move_before_a_frame_measures_the_scroll_the_first_made

### R-M4H51: Focus-lost moves need another frame

A focus move made in a focus-lost listener draws no frame: GPUI runs those listeners while it finishes a frame, when a
refresh is ignored, so the drawn frame keeps showing nothing focused until something else redraws. The coordinator's
listener asks for one more frame (`window.defer`).

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_control_that_removes_itself_on_click_hands_focus_home_in_a_drawn_frame

### R-7MSZ7: Focus handles block Tab by default

enforced_by: review

### R-DQE7Y: Focusable virtualized rows

A virtualized row keeps focus only if registered with `ListState::splice_focusable`. Otherwise a focused row that
scrolls out, or is re-spliced, fires focus-lost.

enforced_by: review

### R-3R00D: Knowing a highlight is shown

For R-RC5MA the focus coordinator uses the same one-shot frame callback as a reworded prompt (the prompt's
`when_shown`), since GPUI can route a key through a frame it has drawn but has yet to present.

enforced_by: review

### R-QG05J: Dropping held repeats

GPUI runs a binding's action on every auto-repeat of a held key. So the keystroke interceptor drops a held repeat before
any binding matches it whenever the binding GPUI would try first, where focus is, runs a listed (repeat-ignoring) action
(R-17VXP). The dropped repeat neither runs the action again nor reaches anything behind the binding. The interceptor
goes by that binding's action rather than by the chord, so where a deeper binding takes the same chord (a text field's,
say), its repeats keep coming.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_session_shortcut_runs_once_and_again_after_a_release,
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_repeat_of_a_key_not_bound_to_a_listed_action_is_untouched,
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_listed_chord_that_a_deeper_binding_takes_keeps_its_repeats

### R-N4AK9: Matching by position

A physical-key row names the key's position and its exact modifiers on each platform. The position comes from the key
event's native identity (an XKB position name on Linux, a virtual keycode on macOS), so a non-US layout's key at the
same place matches and a keypad digit does not.

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::the_position_decides_whatever_the_layout_prints,
test:crates/gui/farhelm-gui/src/actions_tests.rs::keypad_digits_and_extra_modifiers_do_not_match

### R-DYCFS: Rows run before bindings

For keys left by the after-close guards, capture, dictation and the checks for rejected moves and stray focus (R-XBPQ5),
the keystroke interceptor matches the rows before any binding or listener: it dispatches the row's action and stops the
key, so no terminal program or text field receives it, whether or not a feature handles the action yet. The check that
drops the repeats of a key first pressed elsewhere (R-TJPYT) comes after the rows, so a chord that repeats across tabs
(R-T9ZRX) keeps repeating. A held repeat of a row whose action ignores repeat is stopped without dispatching.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_shortcut_runs_from_a_focused_terminal_and_never_reaches_it,
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_number_key_acts_once_and_held_terminal_chords_repeat,
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_physical_shortcut_with_no_handler_never_reaches_a_focused_text_field,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_held_tab_chord_walks_from_terminal_to_terminal

### R-QDSMJ: The US fallback

Only an event with no native identity at all (a key the test bridge injects) is matched by its unshifted US key instead.
On real hardware such events are input-method text and replayed keystrokes, never these chords.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_shortcut_without_a_native_identity_falls_back_to_the_logical_key

### R-D2K6J: Handlers refuse mid-composition chords

Because the interceptor takes these keys before the element that owns the input handler, refusing one typed
mid-composition (the product asks it of Keyboard shortcuts and terminal tab switching) falls to the action's handler,
which can ask the focused input whether it is composing.

enforced_by: review

### R-CVHG3: Linux can commit before the chord

On Linux, Wayland and X11 can commit the pre-edit text when XKB cancels composition, before delivering the same
Ctrl+Shift+/ key to Farhelm. The terminal's mark is then clear when the handler checks it, so the shortcuts overview can
open even though the press began during composition.

Known gap: closing it would require GPUI to preserve composition state from before native dispatch.

enforced_by: review

### R-RP3S2: Bindings beat listeners

Beyond R-R3P45: the pass-through table holds `NoAction` bindings in the terminal context.

Why: key bindings dispatch before capture-phase key listeners, and a binding with no context ranks as the deepest, so a
binding can swallow a key a terminal needs.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_key_the_terminal_or_its_program_owns_reaches_the_terminal
