+++
kind = "area"
scope = "The focus rulebook: who may move focus, where it rests, opening and closing, things changing underneath, menus, keyboard reach; consent, warning and status text reach assistive technology"
+++

# Keyboard focus

This part is the rulebook for where keyboard focus (where typing goes) moves in the desktop app. "Moved on" always means
the test in R-8E0C9.

## Summary

**The rulebook and its gaps**

- R-ZQNZD: Focus details stated elsewhere (where a control starts with focus, where a dialog returns it) apply these
  rules and never override them.
- R-R42A3: Where the UI and these rules differ, the rules are the intended behavior and the UI is behind (named gaps in
  detail).
- R-R6TZG: Consent, warning and status text in the desktop app is available to assistive technology.

**Who may move focus**

- R-1AA63: Only the user moves focus: results that finish later and things the user did not start wait to be reached,
  except a result the user sat and waited for (R-DJG9G) and the SSH question exceptions in R-2A0B1 and R-AMC9A.
- R-8E0C9: Something the user started that finishes later first asks whether the user has moved on since starting it:
  any key press or click inside Farhelm (exclusions in detail); what counts for a refusal's move to Cancel is undecided
  (open question).
- R-6V6DF: After the user dismisses, answers or submits something, a fresh press or click is ordinary input, subject to
  R-9K1CK and R-REG31.
- R-V4P1S: Once the user has moved on, a later result moves no focus, opens no dialog and switches no session, except
  that a Replace whose source is still selected selects its replacement (still moving no focus).
- R-JEQ5E: A launch that fails after the user moved on shows a notice; clicking it brings back the launcher with its
  draft and error.
- R-DJG9G: If the user has not moved on, a result may take focus and lands somewhere safe: a new session's terminal, or
  a question's harmless answer (Cancel), never the risky one.
- R-P7CB7: Switching to another app and back is not by itself moving on: a launch the user had not otherwise moved on
  from is open when they come back.
- R-GF2M4: Things the user did not start never take focus and never open over what the user is doing, even while a
  dialog is open (SSH question exceptions in R-2A0B1 and R-AMC9A).
- R-54J4H: A waiting item is reached with the pointer or a shortcut that answers or focuses it (known gap: how each kind
  announces itself and which shortcuts reach it is not settled).
- R-Y35VV: While a terminal has focus, Tab, Escape, Enter and ordinary keys go to its program, even while an item waits.
- R-2A0B1: An SSH question from a host's first connection attempt at startup may open its popover on the answer field,
  only before the first key or click after opening Farhelm.
- R-AMC9A: SSH questions from later connection attempts wait in the sidebar, except a sign-in the user just started and
  the handoffs after an answer or a security-key touch (detail).
- R-1V053: While an SSH question waits, its attention row can open its popover at any time.

**Where focus rests**

- R-S0XCJ: On the main screen with no dialog, menu or popup list open, whenever nothing holds focus it goes to the
  selected session's terminal, whatever the cause (shell-tab exit and accepted gap in detail).
- R-QTNR6: The terminal never takes focus from a control that holds it, such as the session filter or a header button.
- R-R9CNH: With no terminal on screen and an empty fleet, which control is home is undecided: Welcome's Start a session
  in the main pane, or the sidebar's New (open question).
- R-7MQW1: When the first session appears, a terminal can take focus only once the focused Welcome control has left the
  pane.
- R-KE5VJ: When the selected session has stopped, focus rests on its card; Enter there does nothing, and Tab reaches
  Restart and Replace.
- R-RVVD7: While the selected session's host cannot be reached, focus rests on its Session unavailable card, whose text
  the keys scroll.
- R-CAC7H: Choosing a session, including the one already selected, focuses its terminal.

**Opening and closing**

- R-YNKQ8: The confirmations for session Stop, Delete, Replace and Restart, tab close, host setup, removal and
  uninstall, and permanent trash deletion start on the confirming button, or on Cancel when it is disabled.
- R-4PAGG: Prompts that warn of an unexpected risk start on Cancel.
- R-VHSJ2: The Restart with launcher starts on Cancel.
- R-9K1CK: A held or composing Enter never answers a newly shown question or confirms a dialog; a fresh Enter goes to
  the new focus, whose control applies its own activation rules.
- R-REG31: After Escape closes the last open dialog or menu, a held Escape or a second tap within half a second goes
  nowhere; Enter after a close goes to whatever has focus.
- R-RPNXY: While another dialog or menu is still open, a second Escape closes that one.
- R-M8STH: Escape cancels the session header's Stop, Restart, Replace or Delete question and returns focus to the
  terminal.
- R-FSJA7: Every modal dialog keeps Tab and Shift+Tab within its visible, enabled controls and keyboard scroll regions.
- R-1Q5TH: The page behind a modal dialog cannot receive focus or clicks; independent agent approval cards stay usable
  (known gap: under a layer opened over the raised tunnel warning, the UI is behind, R-R42A3).
- R-QSX65: Hidden quick-launch preparation blocks page input without focusing its hidden fields; revealing the launcher
  supplies its normal focus (known gap: the UI is behind, R-R42A3).
- R-CQBAQ: Once a submitted launch is pending, its hidden launcher releases that isolation until it needs to show an
  outcome or question.
- R-K8WN2: A primary click on empty space keeps focus on the control in use in the dialogs the detail lists; Rename, tab
  close, the interrupted card's Replace question and the host update confirmation do not have this rule yet.
- R-JM7S7: Enter on a focused dialog container presses its enabled main action, even a destructive confirmation; a
  dialog without one main action does nothing.
- R-DK175: Closing something the user opened returns focus on every platform; when a button opened it and that button
  did not hold focus before, whether focus returns to the button or to where focus was is undecided (open question).
- R-KR9GC: Inside a dialog or menu focus stays inside; when the focused control goes, focus moves to the closest
  remaining control there, never out.
- R-2805S: Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing it is about
  is gone (one Settings Save exception in detail); whether an anchored question may close when only its anchor goes, or
  a centered question when a connection reset leaves its subject and opener in place, is undecided (open question).

**Things changing underneath**

- R-ZQ9X6: Focus follows the thing, not the position: when the session list reorders, a focused row or its open menu
  moves with its session.
- R-RBT5F: A refresh never changes what the user is typing: text, caret and focus stay, and only what the user is not
  editing updates.
- R-WNTDZ: If refreshed information makes the input invalid, the field shows that and saving refuses, but focus does not
  move.
- R-2J825: Moves made by two input means within tens of milliseconds may leave focus or selection misplaced (accepted),
  but never run a command or destructive action the user did not activate on a visibly focused control.

**Menus**

- R-9GM3R: A menu has one highlight, set by whichever moved last (pointer or keys), and Enter acts on it.
- R-N1BTB: While a submenu is open its parent item stays highlighted too; the keyboard focus ring is on the focused item
  only.
- R-G9FHQ: Keys typed before a menu finishes appearing apply in order, as if typed slowly.
- R-8Y6EZ: In every menu, an item with a submenu opens it beside the item as soon as the pointer rests on it, with no
  delay.
- R-714H9: Focus stays on a submenu's parent item until the pointer moves into the submenu or Right or Enter moves it in
  (click rules in detail).
- R-ZGVYP: Moving the pointer onto another item of the parent menu closes the open submenu and opens that item's own, if
  it has one.
- R-ER4E9: Hovering a menu never closes a dialog or question opened from it.
- R-SDZ3R: Left or Escape closes a submenu and returns focus to its parent item; closing the parent menu closes its
  submenu.

**Reaching everything by keyboard**

- R-W4PPP: Every scrollable region can be reached and scrolled by keyboard alone on every platform the desktop app ships
  on (exceptions in detail; known gap: the session bell's list, R-R42A3).
- R-A06TZ: A scrollable region whose content holds nothing focusable gets its own tab stop with an accessible name.
- R-HHRNV: On macOS, regions holding only buttons need no extra tab stop.

## Rules

### R-ZQNZD: This part is the focus rulebook

Other parts and modules say where a specific control starts with focus, or which control a specific dialog returns focus
to. Those details apply these rules and do not override them; focus wording elsewhere that disagrees with this part
yields to it.

Why: the focus rules are stated once, in product terms, so they hold whatever toolkit draws the GUI.

enforced_by: review

### R-R42A3: The rules lead and the UI is behind

Parts of the current UI predate these rules. Where the UI and a rule in this part differ, the rule states the intended
behavior and the UI is behind: a known drift to fix toward the rule, never a reason to change the rule.

The known differences, each a known gap until fixed:

- Hidden quick-launch preparation (R-QSX65) does not block page input. Pointer input on the page goes through, and a
  click or key during the preparation counts as moving on, so the result falls back as R-V4P1S says.
- The session bell's list (R-W4PPP, R-A06TZ): when its entries overflow a short window, the keyboard reaches only their
  links and Clear all, so an entry without a link cannot be scrolled to by keyboard.
- The dialogs R-K8WN2 names as not having the empty-space click rule yet.
- Approval cards under a layer opened over the raised tunnel warning (R-1Q5TH, R-PB8A8): while such a layer is up, its
  veil covers the cards, so they are not usable.

enforced_by: review

### R-R6TZG: Consent, warning and status text reaches assistive technology

All consent, warning and status text shown in the desktop app is exposed to assistive technology (screen readers and
similar). The cited tests cover one instance each: a consent question's title as its accessible name, and a status line
announced as a status. Every other surface is checked in review.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_title_that_names_a_host_value_is_drawn_and_named_escaped,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::only_the_headers_copy_of_a_wait_line_is_announced, review

### R-1AA63: Only the user moves focus

Things that finish later, and things the user did not start, do not take focus; they wait to be reached (R-V4P1S,
R-GF2M4). The exceptions: a result the user sat and waited for (R-DJG9G), and the SSH questions R-2A0B1 and R-AMC9A
allow to open or take focus.

enforced_by: review

### R-8E0C9: The moved-on test

Something the user started that finishes later (a launch's reply, a terminal that finishes loading, a question that
arrives after a reply) first asks whether the user has moved on since starting it. Moving on means any key press or any
click inside Farhelm. Auto-repeat, a lone modifier, scrolling, pointer movement, and switching to another app and back
do not count. Both sides agree on this test for every result except a refused answer's move of focus to Cancel.

open-question: P0379 says "Moving on means any key press or any click inside Farhelm", with only the exclusions above
and none for a refusal. I0138.4 and I0138.5 say that for a centered question whose answer is refused, the move to Cancel
happens only while focus is still on the answer the attempt started from: "here the user counts as moved on only when
focus is somewhere else when the refusal arrives", and a press on the veil or the question's empty space, or an Escape
or Close the question held, does not count. The code follows I0138 today
(`a_refusal_moves_focus_to_cancel_only_while_focus_stayed_on_the_answer`). The other side is R-53Q3V and R-HJR7J (prompt
module). Old precedence, not a resolution: P0376.1 (now R-ZQNZD) makes the focus rulebook the maintainer confirmed the
intended behavior and I0001.2 (now R-STXSN) lets the product spec govern observable behavior, which favours P0379.1's
definition, while I0138.4 records a dated maintainer direction for exactly this case, given after the rulebook's
confirmation, which favours I0138.4 and I0138.5.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::what_counts_as_the_user_moving_on,
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_completion_says_whether_the_user_moved_on_since_the_work_started,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_chosen_terminal_that_arrives_after_the_user_moved_on_only_becomes_home

### R-6V6DF: Input after a dismissal is ordinary

A fresh press after a dismissal, answer or submission is not swallowed as part of it.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::enter_after_answering_a_question_reaches_the_terminal

### R-V4P1S: A result the user moved on from waits

The result shows up where it belongs (the session's row, a question card on its session) or as a notice the user can
click. A launch the user moved on from leaves their typing where it was: its new session appears in the list with a
brief **Started** report.

The one exception: a Replace whose source is still the selected session selects its replacement when it finishes, even
after the user moved on. It still moves no keyboard focus.

Why: for the Replace exception, the session the user was looking at is gone.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_the_user_moved_on_from_moves_nothing,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_that_does_not_open_reports_started,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_replace_after_the_user_moved_on_opens_its_replacement_without_focus,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_after_the_user_moved_on_waits_without_focus,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_layer_does_not_open_once_the_user_moved_on

### R-JEQ5E: A launch failure the user moved on from is a notice

The failure reopens nothing by itself.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_refusal_the_user_moved_on_from_waits_behind_a_notice

### R-DJG9G: A result the user waited for lands somewhere safe

Questions that arrive later always start on their harmless answer. A plain Replace whose YOLO question arrives while the
user touched nothing puts focus on that question's Cancel.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_the_user_waited_for_opens_its_session,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_that_takes_focus_scrolls_its_row_into_view,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::the_plain_replace_question_leaves_focus_once_the_user_moved_on,
review

### R-P7CB7: Another app is not by itself moving on

Switching to another app does not count as moving on (R-8E0C9), so a launch that finishes while the user is in another
app, and that the user had not moved on from before switching, is treated as waited for: its result is open when they
come back.

enforced_by: review

### R-GF2M4: What the user did not start never takes focus

That covers agent approvals, an agent's request to add a host, and anything else an agent, the command line or a host
begins. They announce themselves and wait: an agent's request to add a host, arriving while the user types in a terminal
or fills in the launcher, is offered by a notice and opens nothing until the user opens it.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_arriving_request_takes_no_focus_and_enter_answers_nothing,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_agents_host_add_arriving_leaves_a_typed_add_host_draft_alone

### R-54J4H: Reaching a waiting item

Known gap: this part does not settle how each kind of waiting item announces itself, or which shortcuts reach it.

enforced_by: review

### R-Y35VV: A focused terminal keeps its keys

A waiting item does not capture them: Escape typed into a terminal while a question waits on that session goes to the
terminal's program, not to the question.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_arriving_request_takes_no_focus_and_enter_answers_nothing,
test:crates/gui/farhelm-gui/src/actions_tests.rs::escape_in_a_terminal_goes_to_the_program_and_leaves_a_tooltip_open,
review

### R-2A0B1: The startup SSH question may open

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::startup_opens_the_question_and_send_can_focus_the_next_one

### R-AMC9A: Later SSH questions wait

Later attempts include retries for hosts that were unreachable at startup. Two exceptions:

- A sign-in the user just started may open its question.
- After the user sends an answer while the field still has focus, the field may move to the same sign-in's next question
  or to another question that was already waiting.

If a security-key touch notice is open when it ends, the same sign-in can focus its next question. These handoffs follow
the moved-on test (R-8E0C9).

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_touch_and_answer_only_hand_focus_to_the_same_attempt_or_already_waiting_hosts,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_ssh_question_mid_work_waits_without_taking_terminal_input,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::explicit_sign_in_waits_for_the_requested_hosts_question

### R-1V053: A waiting SSH question's row opens it

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_ssh_question_mid_work_waits_without_taking_terminal_input

### R-S0XCJ: The selected terminal is home

The causes include: the user closed or deleted the focused control; it went away on its own (the last notice was
dismissed, a shell tab exited); or Farhelm selected the next session after a Delete, including a Delete from the command
line or by an agent, whose terminal then takes the rest of the user's typing. When a shell tab exits on its own while
the user types in it, the nearest earlier surviving tab takes focus, or the session's main terminal if there is none.

Accepted gap: because focus returns home on its own, a key can occasionally land in a terminal unexpectedly. That is
accepted in exchange for never having to click back into the terminal. A short delay before the terminal takes focus
back is a possible later mitigation, not a rule.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_goes_home_when_nothing_holds_it_and_never_takes_it_from_a_control,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_removal_pushed_from_elsewhere_selects_the_next_session_whose_terminal_takes_focus,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reaped_tab_goes_silently_and_its_predecessor_takes_focus

### R-QTNR6: Home never takes focus from a control

A user who selects a session and, before its terminal finishes loading, types in the session filter keeps focus in the
filter when the terminal arrives.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_goes_home_when_nothing_holds_it_and_never_takes_it_from_a_control,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::an_automatic_choice_never_takes_focus_from_a_control,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_chosen_terminal_that_arrives_after_the_user_moved_on_only_becomes_home

### R-R9CNH: Home over an empty fleet

Common ground: both descriptions address where focus rests with no terminal on screen and an empty fleet. When focus is
on Welcome's **Start a session**, Enter opens the launcher and Tab reaches the three links below it. P0385 adds: while
Start a session is disabled, the window has no home control.

open-question: P0385 says "With no terminal on screen and an empty fleet, focus rests on **Start a session** in the main
pane." I0095.3 lists the resting places as "the selected session's terminal, New, a stopped session's card". The code
rests on Welcome's Start a session today (`session_pane.rs`: "With nothing mounted, Welcome's Start a session is home
over a proven empty fleet"), while the focus module's docs still say New. The other side is R-C6Q1P (focus module). Old
precedence, not a resolution: P0376.1 (now R-ZQNZD) makes the focus rulebook the maintainer confirmed the intended
behavior where the UI differs, and under I0001.2 (now R-STXSN) the product spec governs observable behavior; both favour
P0385.1's side (Start a session).

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::with_no_sessions_enter_opens_the_launcher_from_welcome,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::while_start_is_disabled_focus_rests_on_the_root_and_returns_to_welcome,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::removing_the_last_session_sends_focus_to_welcome

### R-7MQW1: The first session's terminal waits for Welcome to leave

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_first_session_pushed_into_an_empty_fleet_can_take_focus

### R-KE5VJ: A stopped session's card is home

Why: so typing that was already under way cannot restart anything.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_card_is_home_enter_does_nothing_and_tab_reaches_restart_then_replace

### R-RVVD7: An unreachable session's card is home

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::choosing_an_unreachable_session_focuses_its_card,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_card_is_a_scroll_stop_that_tab_reaches

### R-CAC7H: Choosing a session focuses its terminal

Choosing means clicking its row, for example.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::choosing_a_session_focuses_its_terminal_and_makes_it_home

### R-YNKQ8: Confirmations the user asked for start on the confirming button

A new Enter therefore goes ahead: from a row's menu, Delete then Enter deletes.

Why: the user has already made their intent clear.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_starts_on_the_answer_the_rules_pick,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::delete_then_enter_asks_about_a_live_session_and_enter_deletes_it

### R-4PAGG: Unexpected risk starts on Cancel

An example is a warning before a YOLO launch on a host set to ask for confirmation.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_starts_on_the_answer_the_rules_pick, review

### R-VHSJ2: Restart with starts on Cancel

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::restart_with_starts_on_cancel_and_says_restart_error

### R-9K1CK: A held or composing Enter answers nothing new

Held means auto-repeated; composing means part of input-method composition. A control such as a confirmation button that
the fresh Enter reaches applies its own activation rules.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_fresh_enter_answers_a_layer_that_opened_after_the_enter_that_closed_one,
test:crates/gui/farhelm-gui/src/layers_tests.rs::enter_on_the_dialog_itself_presses_its_main_action,
test:crates/gui/farhelm-gui/src/focus_tests.rs::enter_and_space_activate_a_focused_button_and_a_held_key_does_not,
review

### R-REG31: A double Escape cannot reach the terminal

Why: so a double tap cannot interrupt an agent in its terminal.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_second_escape_after_the_last_layer_closed_reaches_nothing_within_the_interval,
test:crates/gui/farhelm-gui/src/focus_tests.rs::enter_after_answering_a_question_reaches_the_terminal

### R-RPNXY: Escape closes one layer at a time

The half-second guard of R-REG31 applies only once the last one has closed.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_held_escape_closes_one_layer_and_a_second_press_the_next

### R-M8STH: Escape on a header question returns to the terminal

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::escape_returns_to_the_terminal_and_cancel_to_the_button

### R-FSJA7: A modal dialog keeps Tab inside

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_stays_inside_the_topmost_dialog

### R-1Q5TH: The page behind a modal dialog is inert

The UI is behind here (R-R42A3): while a layer opened over the raised tunnel warning is up, the approval cards are not
usable (R-PB8A8).

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_page_behind_a_dialog_takes_no_clicks_and_empty_space_keeps_focus,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog

### R-QSX65: Hidden quick-launch preparation isolates the page

The UI is behind here (R-R42A3): page input is not blocked during the preparation.

enforced_by: review

### R-CQBAQ: A pending hidden launch releases the page

It releases the page-input isolation of R-QSX65.

enforced_by: review

### R-K8WN2: A click on empty space keeps focus in the listed dialogs

The dialogs: the session launcher; Restart with; the dialogs that share the host and Settings installer; and the session
row and header Stop, Restart, Replace and Delete questions.

Known gap: Rename, tab close, the interrupted card's Replace question and the host update confirmation do not have this
rule yet. Host Update currently asks no confirmation (R-B6TC1), so that last entry names no dialog today.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_page_behind_a_dialog_takes_no_clicks_and_empty_space_keeps_focus,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_that_opts_in_keeps_focus_on_an_empty_space_click,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::delete_then_enter_asks_about_a_live_session_and_enter_deletes_it,
review

### R-JM7S7: Enter on a dialog container presses its main action

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::enter_on_the_dialog_itself_presses_its_main_action

### R-DK175: Closing returns focus

Common ground: closing something the user opened returns focus, on every platform, including those where clicking the
button that opened it did not move focus to the button. Where focus was before it opened and the button that opened it
are the same control, focus returns there.

open-question: P0392.1 says "Closing something the user opened returns focus to where it was before it opened, on every
platform, including those where clicking the button that opened it did not move focus to the button." I0094.10 says "A
dialog or menu opened from a button (a session row's menu toggle) names that button as where closing returns focus",
because "on macOS a click leaves a button unfocused, so what held focus before the click would get it back". Today a
dialog returns focus to the button its opener names even when that button never held focus
(`a_dialog_returns_focus_to_the_control_its_opener_names`). The other side is R-60DWB (focus module). Old precedence,
not a resolution: P0376.1 (now R-ZQNZD) makes the focus rulebook the maintainer confirmed the intended behavior where
the UI differs, and under I0001.2 (now R-STXSN) the product spec governs observable behavior; both favour P0392.1's side
(focus returns to where it was before the opening).

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::escape_closes_the_dialog_and_focus_returns_to_its_opener,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_returns_focus_to_the_control_its_opener_names

### R-KR9GC: Focus stays inside a dialog or menu

Never out to the page or a terminal behind it.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_control_vanishing_inside_a_dialog_moves_focus_to_the_closest_remaining_one

### R-2805S: Nothing closes what it did not open

Common ground: each dialog, menu, popup list or confirmation goes away when the user closes it, when whatever opened it
closes it, or when the thing it is about is gone (a deleted session's open menu, say). A bulk Stop that finishes, for
example, leaves a Delete confirmation open on another row alone.

The one exception is a Settings form's own Delete confirmation in its pinned footer (a custom agent's or a recipe's):
choosing **Save** for that form in an unsaved-changes question (Settings' question on closing, or the recipe editor's on
leaving) takes the unanswered confirmation away when the save starts. **Keep editing** leaves it open.

Why: for the exception, the newer answer wins.

open-question: P0394 says each goes away only "when the user closes it, when whatever opened it closes it, or when the
thing it is about is gone". I0138.11 says "An anchored question closes on a press outside it or its anchor going, which
nothing can veto", which also closes a question whose subject still exists when only its anchor (the control it hangs
from) goes. The code follows I0138.11 today: a tab-close question asked from the all-tabs list vanishes when the list's
button goes. The other side is R-GQ2XD (prompt module). Old precedence, not a resolution: P0376.1 (now R-ZQNZD) makes
the focus rulebook the maintainer confirmed the intended behavior where the UI differs, and under I0001.2 (now R-STXSN)
the product spec governs observable behavior; both favour P0394's side (losing only its anchor does not close it).

open-question: P0394 gives no connection-reset reason for closing. I0138.12 says "A centered question still closes when
its subject goes or the connection resets, mid-attempt too". The code follows I0138.12 today: a centered question closes
on a connection reset even while an attempt is unsettled (the docs of `Question::fallible_alternative` in
`crates/gui/farhelm-gui/src/prompt.rs`). The other side is R-PT006 (prompt module). Old precedence, not a resolution:
P0376.1 (now R-ZQNZD) makes the focus rulebook the maintainer confirmed the intended behavior where the UI differs, and
under I0001.2 (now R-STXSN) the product spec governs observable behavior; both favour P0394's side (no connection-reset
reason for closing).

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_closes_when_its_subject_is_gone,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::the_leave_questions_save_takes_an_unanswered_delete_question_away,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::keep_editing_keeps_an_unanswered_delete_question, review

### R-ZQ9X6: Focus follows the thing

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::an_open_menu_follows_its_button_through_what_the_helm_pushes,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::rows_follow_the_pushed_order_and_the_selection_follows_its_session

### R-RBT5F: A refresh never changes what the user is typing

Every form in the GUI honors this.

enforced_by: test:crates/gui/farhelm-gui/src/drafts.rs::a_pushed_change_never_overwrites_a_touched_field,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_reorder_under_an_open_editor_keeps_its_draft_caret_and_focus,
review

### R-WNTDZ: Input a refresh invalidates keeps focus

enforced_by: review

### R-2J825: Races between input means are accepted within a firm bound

The moves are between controls (menu items, buttons, switches), by different means at nearly the same instant, such as
an arrow key and a pointer or screen reader. Such a race is still worth fixing when the fix is reasonably simple, but it
is not a defect to engineer around otherwise. Keys alone do not race this way (R-9GM3R, R-G9FHQ).

enforced_by: review

### R-9GM3R: One highlight per menu

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_pointer_and_the_arrows_move_one_highlight_and_enter_runs_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::arrows_walk_every_menu_item_and_wrap_and_the_pointer_moves_the_same_highlight

### R-N1BTB: An open submenu's parent stays highlighted

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::hovering_switches_submenus_and_preserves_the_expanded_parent_highlight

### R-G9FHQ: Keys typed early apply in order

None are dropped or reordered.

enforced_by: review

### R-8Y6EZ: Submenus open on hover at once

enforced_by:
test:crates/gui/farhelm-gui/src/components/submenu.rs::hover_opens_a_submenu_before_its_first_choice_takes_focus

### R-714H9: When focus enters a submenu

Right, Enter or a click on a parent whose submenu is closed opens it and moves focus in. A click on a parent whose
submenu is already open leaves it open and focus where it was.

enforced_by:
test:crates/gui/farhelm-gui/src/components/submenu.rs::hover_opens_a_submenu_before_its_first_choice_takes_focus,
test:crates/gui/farhelm-gui/src/components/submenu.rs::a_submenu_returns_focus_and_follows_its_parent

### R-ZGVYP: Hovering another parent item switches submenus

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::hovering_switches_submenus_and_preserves_the_expanded_parent_highlight

### R-ER4E9: Menu hover never closes what the menu opened

Moving across a menu's items counts as hovering it.

enforced_by: test:crates/gui/farhelm-gui/src/components/submenu.rs::a_menu_hover_does_not_replace_an_anchored_question

### R-SDZ3R: Leaving a submenu

enforced_by: test:crates/gui/farhelm-gui/src/components/submenu.rs::a_submenu_returns_focus_and_follows_its_parent

### R-W4PPP: Every scrollable region is keyboard-reachable

The platforms are macOS and Linux. The variants:

- Pop-up suggestion lists and menus scroll with their own arrow keys.
- The pointer-only file hover cannot be scrolled by anyone.
- The terminal scrolls with Shift+PageUp/PageDown.

The session bell's list is behind this rule (R-R42A3).

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_labelled_box_is_a_tab_stop_with_its_role_and_every_scroll_key_scrolls_it,
review

### R-A06TZ: A region with nothing focusable gets a tab stop

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_labelled_box_is_a_tab_stop_with_its_role_and_every_scroll_key_scrolls_it

### R-HHRNV: Button-only regions on macOS

Keyboard-only users reach buttons with the system's Keyboard navigation setting or Option-Tab (the default Tab order
includes only text fields and pop-ups).

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_skips_buttons_unless_every_control_is_reached_and_option_tab_reaches_them
