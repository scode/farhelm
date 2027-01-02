+++
kind = "area"
scope = "The focus rulebook: who may move focus, where it rests, opening and closing, things changing underneath, menus, keyboard reach; consent, warning and status text and unavailable controls reach assistive technology"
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
- R-R6TZG: Consent, warning and status text in the desktop app is available to assistive technology, and so is whether a
  control is shown as unavailable or busy (known gap: some approval text, R-R42A3).
- R-AMCX3: The banners across the top of the window, the screens shown without a helm connection and the reason shown
  inside one of Farhelm's own questions (R-2JEE1) after an answer fails are announced politely to a screen reader each
  time they appear, also when a notice is reported again or an answer fails again with the same words (limits in
  detail).

**Who may move focus**

- R-RXA7R: On a Mac, the click that brings an inactive window forward only activates it. The title bar still drags.
- R-1AA63: Only the user moves focus: results that finish later and things the user did not start wait to be reached,
  except a result the user sat and waited for (R-DJG9G), the SSH question exceptions in R-2A0B1 and R-AMC9A, a direct
  agent's form, which can open under an idle prompt editor (R-YC4WY), and keyboard focus moving from one waiting
  approval card to the next (R-613A0).
- R-8E0C9: New terminal selects the pending tab at the request. What the user types there waits in memory for that shell
  alone, also after they choose another tab of the same session. It is sent at most once, in order, when the terminal
  first takes input, or discarded before any of it is sent, which the opening tab says, or a notice once that tab isn't
  shown (when, the exceptions, a tab that is never listed and the limit on a dropped connection, in detail). For later
  results, first ask whether the user has moved on since starting the work: any key press or click inside Farhelm
  (exclusions in detail), or a request to quit that opens the unfinished-messages warning, for a refusal's move to
  Cancel too.
- R-6V6DF: After the user dismisses, answers or submits something, a fresh press or click is ordinary input, subject to
  R-9K1CK, R-REG31, the pause before a permission request takes an answer (R-N40W8) and the later clicks of a
  double-click, which answer no question, agent permission request, agent form action or approval card (R-45WFZ,
  R-N40W8, R-6DGH0), close no further tab (R-Z8SP5), put away nothing more and don't close the launcher after its
  header's Close put away one part of it (detail), cancel no further download (R-XWERQ), press no Discard, Continue or
  Send on a kept recording's bar or notice and no live Send or Cancel while opening the microphone or listening
  (R-3J7J9) and reach nothing under the file status line or refused-click explanation that the first click put away
  (R-GJ3JZ), the upload messages it dismissed in a terminal or chat (R-EDBS2), a dictation message it dismissed
  (R-EF4P7), a session outcome it dismissed (R-FYHV7), a tab close's refusal or waiting line it dismissed (R-W9PAV) or a
  prompt setting menu. They activate no other prompt setting or choice.
- R-V4P1S: New terminal immediately selects and focuses the opening tab. Its completion never takes the user back after
  a switch. Once the user has moved on, a later result moves no focus, opens no dialog and switches no session, except
  that a Replace started in the app whose source is still selected selects its replacement (still moving no focus), and
  that an open session, group, marked-session, host or prompt setting menu may close and return focus when the result
  invalidates it (R-2805S).
- R-JEQ5E: A launch that fails or needs a follow-up answer after the user moved on shows a notice naming the session
  when one is known, and how many more wait behind the same notice. Clicking it brings back the launcher with its draft
  and message or question.
- R-DJG9G: If the user has not moved on, a result may take focus and lands somewhere safe: a new session's terminal, or
  a question's harmless answer (Cancel), never the risky one.
- R-P7CB7: Switching to another app and back is not by itself moving on: a launch the user had not otherwise moved on
  from is open when they come back.
- R-GF2M4: Things the user did not start never take focus and never open over what the user is doing, even while a
  dialog is open (SSH question exceptions in R-2A0B1 and R-AMC9A, a direct agent's form under an idle prompt editor in
  R-YC4WY, and keyboard focus already on an approval card moving on to the next waiting one, R-613A0).
- R-54J4H: A waiting item is reached with the pointer or a shortcut that answers or focuses it. Shift+Cmd+A on a Mac and
  Ctrl+Shift+A on Linux focus the open approval card's Copy ID from anywhere in the window unless an input method is
  composing, an armed shortcut capture consumes the key or a raised tunnel warning is open (known gap: how each kind
  announces itself, and which shortcuts reach the other kinds, is not settled).
- R-Y35VV: While a terminal has focus, Tab, Escape, Enter and ordinary keys go to its program, even while an item waits,
  except the configured voice shortcut, the approval-card shortcut (R-54J4H), the Sessions focus shortcut, the Mac
  Settings shortcut, the key that cancels a held recording and its repeats (R-6VHWT), plain Escape during active
  dictation, the repeats of a key first pressed elsewhere, and the keys R-REG31's half-second after-close guard takes
  (detail). During opening or listening, Escape cancels dictation and arms the half-second guard. A kept recording takes
  no keys. Apart from the approval-card shortcut, a waiting item takes none of a directly integrated agent's prompt
  editor's keys either. Its open slash-command menu and active dictation still take their keys, while its own ask bar
  takes answer keys only when uncovered (not while an approval card waits, R-N40W8; R-QHC43, R-6VHWT). A form open in
  the editor's place takes the keys R-YC4WY names. A nonblocking form takes no keys until opened. A choice that could
  grant access needs a separate Submit.
- R-59R82: A fresh Command+B on Mac or Ctrl+Shift+B on Linux from anywhere in the displayed session pane, including the
  header, transcript and question controls, shows Sessions, reveals the open session's row and focuses its open button.
  If the row is absent, focus All hosts in the rail without activating it. From the Sessions sidebar, including that
  rail, the same shortcut returns focus to the displayed session home, except on an open question the user has taken up.
  There restore the same answer field or neutral question frame if still current, otherwise use the current question’s
  neutral frame. Never land on Submit or reopen a minimized or withdrawn question. Do nothing without a displayed
  session home, during composition or while a layer or approval card owns the keyboard. Respect capture and dictation
  cancellation. Neither direction opens a session, changes filters or group expansion, or clears marks.
- R-2A0B1: An SSH question from a host's first connection attempt at startup may open its popover on the answer field,
  only before the first key or click after opening Farhelm.
- R-AMC9A: SSH questions from later connection attempts wait in the sidebar, except a sign-in the user just started and
  the handoffs after an answer or a security-key touch (detail).
- R-1V053: While an SSH question waits, its attention row can open its popover at any time.

**Where focus rests**

- R-S0XCJ: On the main screen with no dialog, menu or popup list open, whenever nothing holds focus it goes to the
  selected session's terminal (a directly integrated agent's surface, R-Y35VV), whatever the cause (shell-tab exit, a
  focused approval card going away (R-613A0) and accepted gap in detail). If an SSH question expires with its answer
  field open, the notice stays in place until explicitly dismissed. Typing there never reaches the terminal.
- R-QTNR6: The terminal never takes focus from a control that holds it, such as the session filter or a header button.
- R-R9CNH: With no terminal on screen and an empty fleet, focus rests on Welcome's Start a session in the main pane;
  while unavailable it explains the wait and ignores Enter.
- R-7MQW1: When the first session appears, a terminal can take focus only once the focused Welcome control has left the
  pane.
- R-KE5VJ: When the selected session has stopped, focus rests on its card while the main tab is shown; Enter there does
  nothing, and Tab reaches Restart and Replace. A shown shell tab is home instead and takes keys as usual.
- R-RVVD7: While the selected session's host cannot be reached, focus rests on its Session unavailable card, whose text
  the keys scroll.
- R-CAC7H: Choosing a session, including the one already selected, focuses its terminal.
- R-613A0: Choosing a waiting request whose header holds focus moves focus to the open card's Copy ID, which answers
  nothing. So does a focused approval card going away while another request waits and the user's last press was a key.
  Both work over a dialog or menu but never behind a raised tunnel warning (R-4PRNS). Arriving requests and mouse
  answers move no focus to a card (R-GF2M4).

**Opening and closing**

- R-YNKQ8: The confirmations for session Stop, Delete, Replace and Restart, tab close, ordinary host removal and bulk
  permanent trash deletion start on the confirming button, or on Cancel when it is disabled. A separate Codex (Farhelm)
  goal warning starts on Cancel (R-4PAGG). On macOS Tab and Shift+Tab reach the buttons in destructive questions
  regardless of Keyboard navigation (R-HHRNV). Bulk Delete with any sandbox or container session starts on Cancel even
  when connected. So do the warnings that offer to delete a stuck session anyway (R-4PAGG). Host setup, uninstalling
  Farhelm from a host and creating a sandbox in Add host start on Cancel (R-DJG9G), as does deleting a disposable
  sandbox or container host or a saved credential, replacing the configuration through an import, **Forget this host**,
  or forgetting what no saved Tensorlake key can confirm (R-4PAGG). So does permanent template deletion (R-NNAQK).
- R-4PAGG: Prompts that warn of an unexpected risk, and confirmations that irreversibly delete a disposable sandbox or
  container host or a saved credential, replace the active configuration through an import, forget a container host with
  everything Farhelm tracks on it (**Forget this host**, R-S6JK2), or forget what no saved Tensorlake key can confirm
  (R-ZSN74, R-G6YCY), start on Cancel. So does bulk Delete with any sandbox or container session, whether deleting
  individual sessions or whole environments. Deleting one checkout from its Trash row, including Retry, and the bell's
  Retry now start on Cancel. So do the warnings that offer to delete a stuck session anyway (R-SBZ3E). Permanent
  template deletion starts on Cancel (R-NNAQK).
- R-VHSJ2: The Restart with launcher starts on Cancel.
- R-9K1CK: A held or composing Enter never answers a newly shown question or confirms a dialog; a fresh Enter goes to
  the new focus, whose control applies its own activation rules.
- R-REG31: After Escape closes the last open dialog or menu, cancels voice dictation, or leaves an approval card with no
  dialog or menu open, a held Escape or a second tap within half a second goes nowhere. After a session, group,
  marked-session, right-click, host or focused prompt setting menu closes on its own and returns focus to a session,
  unmodified Escape and unmodified Enter go nowhere for half a second, nor does the rest of such a press if it is held
  longer, unless another key or click happens first. Otherwise, Enter after a close goes to whatever has focus.
- R-RPNXY: While another dialog or menu is still open, one under a focused approval card included (R-P1QYF), a fresh
  second Escape closes that one.
- R-M8STH: Escape cancels the session header's Stop, Restart, Replace or Delete question and returns focus to the
  terminal (an explicit exception to R-DK175; Cancel follows R-DK175).
- R-FSJA7: Every modal dialog keeps Tab and Shift+Tab within its visible, enabled controls and keyboard scroll regions.
  While focus is on an approval card over it, they stay in the approval region instead, unless a raised tunnel warning
  is open (R-EN4P4).
- R-1Q5TH: The page behind a modal dialog cannot receive focus or clicks; independent agent approval cards stay usable
  except that the approval-card shortcut reaches none while a raised tunnel warning is open (R-54J4H) (known gap: under
  a layer opened over the raised tunnel warning, the UI is behind, R-R42A3).
- R-QSX65: Hidden quick-launch preparation blocks page input without focusing its hidden fields; revealing the launcher
  supplies its normal focus (known gap: the UI is behind, R-R42A3).
- R-CQBAQ: Once a submitted launch is pending, its hidden launcher releases that isolation until it needs to show an
  outcome or question.
- R-K8WN2: A primary click on empty space keeps focus on the control in use in the dialogs the detail lists. Tab close,
  the interrupted card's Replace question and the host update confirmation do not have this rule yet.
- R-JM7S7: Enter on a focused dialog container presses its enabled main action, even a destructive confirmation; a
  dialog without one main action does nothing.
- R-DK175: Closing something the user opened returns focus to where it was before it opened, on every platform, also
  when the button that opened it never held focus (exceptions in detail: R-JV4T2, R-M8STH, R-W310D and the safe returns
  from approval-card dialogs and warnings over confirmations or menus, when the previous control is missing in chat or
  when returning would discard work, R-EN4P4).
- R-KR9GC: Inside a dialog or menu focus stays inside; when the focused control goes, focus moves to the closest
  remaining control there (or one named by the action or update that removed it, R-RW94D), never out, except that a
  session's, group's or marked-session sidebar menu, a host's menu or a focused prompt setting menu closes instead
  (R-2805S).
- R-2805S: Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing it is about
  is gone, a session's or group's sidebar menu or a host's menu would show different items or shift them within it, the
  actions a marked-session menu offers change, fewer than two marked sessions remain shown for a marked menu opened by
  right press or Shift+F10, the attention list above a sidebar menu changes (R-M37S7), an anchored question's anchor
  goes, the tab a close question names is renamed, or the connection to the helm resets (Settings unsaved-changes and
  configuration import exceptions in detail). A press on a session, group, marked-session or host menu that is closing
  because its items or offered actions changed, or because too few marked sessions remain, chooses none of its items. A
  prompt setting menu also closes when the session, run, anchor, room or eligibility goes away or a blocking form or
  approval arrives.

**Things changing underneath**

- R-ZQ9X6: Focus follows the thing, not the position: when the session list shifts or reorders, a focused row or a menu
  opened from its ⋯ button (or Shift+F10) moves with its session; a context menu opened at the pointer stays where it
  opened and closes if its row disappears.
- R-RBT5F: A refresh never changes what the user is typing: text, caret and focus stay, and only what the user is not
  editing updates.
- R-WNTDZ: If refreshed information makes the input invalid, the field shows that and saving refuses, but focus does not
  move.
- R-2J825: Moves made by two input means within tens of milliseconds may leave focus or selection misplaced (accepted),
  but never run a command or destructive action the user did not activate on a visibly focused control.

**Menus**

- R-9GM3R: A dropdown or context menu has one highlight, set by whichever moved last (pointer or keys), and Enter acts
  on it; lists whose field or picker button keeps focus (the launcher's, its folder dropdown and Host picker included,
  and the quick switcher) and the direct-agent slash-command menu keep Enter on the keyboard highlight while pointer
  hover only shades a row for clicking.
- R-D7J94: In a menu or dropdown list that holds keyboard focus, Up and Down move between choices, and unmodified Home
  and End jump to the first and last choice, skipping dropdown options that can't be chosen. Scroll the destination into
  view. Modified Home or End leaves focus alone. In the all-tabs list Up and Down also reach Close, but Home and End go
  to the first and last tab rows (R-HGHZ2). In a prompt setting menu Home and End scroll instead (R-4QMTF). Lists whose
  field or button keeps focus follow their own rules (R-9GM3R, R-D5KC3).
- R-PNDBS: Typing on an open or closed choice dropdown highlights the first available option starting with the typed
  text, ignoring case. Typing opens a closed dropdown on its usual option if nothing matches. Escape closes it
  unchanged. Only Enter or Space commits the keyboard choice. Space opens a closed dropdown and never counts as typed
  text. Typing restarts after a one-second pause. A repeated letter cycles when no option starts with the longer prefix.
  The launcher's Host picker follows R-D5KC3.
- R-N1BTB: While a submenu is open its parent item stays highlighted too; the keyboard focus ring is on the focused item
  only.
- R-G9FHQ: Keys typed before a menu finishes appearing apply in order, as if typed slowly. For a live permission
  setting, or a `/clear` that would change permissions, an early Enter only reveals the choice. An early Enter on manual
  Compact only reveals the choice.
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
  on (exceptions in detail).
- R-A06TZ: A scrollable region whose content holds nothing focusable gets its own tab stop with an accessible name,
  except a prompt setting preview (R-W4PPP).
- R-HHRNV: On macOS, regions holding only buttons need no extra tab stop. Tab and Shift+Tab reach a destructive
  question's enabled answer buttons even with Keyboard navigation off. Once focus is inside the approval region, Tab and
  Shift+Tab also reach its enabled buttons and waiting request headers with Keyboard navigation off, except while a
  raised tunnel warning is open (R-EN4P4).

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
- The dialogs R-K8WN2 names as not having the empty-space click rule yet.
- Approval cards under a layer opened over the raised tunnel warning (R-1Q5TH, R-PB8A8): while such a layer is up, its
  veil covers the cards, so they are not usable.
- Some approval text reaches no assistive technology (R-R6TZG). On an approval card: the "Agent request" badge, the
  count of waiting requests, a template's permission mode, which is drawn as a chip (rows in Farhelm's own words and a
  launch's Permissions row are exposed), the field name of a value that wraps (the value itself is exposed), and the
  fixed notes. In an agent's Add host request: who asks and the details Add approves.
- On Linux, typing through an input method counts as moving on (R-8E0C9) by the text it produces, not by its key
  presses. A held key's repeats, and text sent again or committed without a key press, therefore count too, and a key
  that leaves no new text (Backspace on a composition's last character) does not. Text that comes without a key press
  also ends the after-close and held-key guards early (R-REG31, R-22S0V, R-Y35VV).

enforced_by: review

### R-R6TZG: Consent, warning and status text and unavailable controls reach assistive technology

All consent, warning and status text shown in the desktop app is exposed to assistive technology (screen readers and
similar). A plain label exposes its accessible name as its text unless it sets a value of its own, so a consent, warning
or status label named only for its field does not expose what it shows. The cited tests cover that default, the title,
summary, lines and failure reason of a question, a host's setup plan, the rows of the question that deletes several
sessions, one instance of a status line exposed with the status role, a refused tab close's line, the notice of a tab
that is not attached, and a direct agent's transcript for a screen reader that connects late, with what is out of view
included. Every other surface is checked in review. The UI is behind here for some approval text (R-R42A3).

A control that Farhelm shows as unavailable, or holds busy while its action is under way, is exposed as unavailable.
That includes one that keeps focus meanwhile, one that still takes a press, such as Launch while something is missing,
whose press says why nothing happened, and the options of a direct agent's form while its answer is on its way. Any
other control that ignores a press but keeps its ordinary look, such as a question's answer before the question is on
screen (R-45WFZ), need not be. A quiet or dimmed look on a control that works is not "unavailable": the caret of a split
button whose choices are all unavailable still opens its menu, where each choice says why (R-CTR2H), and New session's
form is only dimmed behind open search results. The cited tests cover the state in GPUI, a button, a direct agent's form
and the wording on each platform; other controls are checked in review.

On Linux, a control of a kind for which the accessibility system is not told the state (buttons, ordinary menu commands,
tabs and list options) says "unavailable" in its accessible name instead. On macOS, an option that is both selected and
unavailable does too, because it would otherwise no longer be reported as selected.

enforced_by: test:vendor/gpui/tests/driver_record.rs::a_plain_label_exposes_its_name_unless_it_sets_a_value,
test:vendor/gpui/tests/driver_record.rs::an_elements_disabled_state_reaches_the_driver_record,
test:vendor/gpui/tests/driver_record.rs::each_platform_is_told_that_a_control_is_unavailable,
test:vendor/gpui/tests/driver_record.rs::the_platform_is_sent_what_it_needs_told_about_unavailable_controls,
test:crates/gui/farhelm-gui/src/components/tests/button.rs::a_button_says_when_it_is_unavailable,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::the_options_say_they_are_unavailable_while_an_answer_is_sent,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_long_close_refusal_wraps_in_the_pane_and_can_be_read_aloud,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tabs_past_the_bound_are_listed_but_not_attached,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_title_that_names_a_host_value_is_drawn_and_named_escaped,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_questions_own_words_reach_a_screen_reader_however_it_is_asked,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_plan_opens_the_setup_confirmation_in_place_of_add_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_delete_question_lists_each_target_and_cancel_keeps_the_marks,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::only_the_headers_copy_of_a_wait_line_is_announced,
test:crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs::a_screen_reader_that_connects_late_hears_all_of_the_conversation,
review

### R-AMCX3: What is announced as it appears

Announced means that the user is told without going there. Only the words are announced, not buttons, clocks or
counters, and a redraw does not repeat them. A status or alert role alone is not enough. Words already on screen when a
screen reader connects, such as the first screen of a starting app, may only be readable. A banner still posted when the
window reconnects to the helm appears again, so it is announced again. So is a notice reported again while its banner is
still up, and the reason of an answer that fails again, even in the same words. A session's reconnect card is not
announced, because each attempt would interrupt. Neither is a failure reported somewhere other than those banners
because its question had closed, nor the reason an answer on an approval card was refused. Other announcements have
their own rules.

enforced_by: test:crates/gui/farhelm-gui/src/main_view_tests.rs::every_window_notice_is_announced_in_its_own_words,
test:crates/gui/farhelm-gui/src/main_view_tests.rs::a_notice_reported_again_is_announced_again_and_nothing_else_is,
test:crates/gui/farhelm-gui/src/main_view_tests.rs::a_notice_still_posted_after_a_reconnection_is_announced,
test:crates/gui/farhelm-gui/src/main_view_tests.rs::every_connection_screen_is_announced,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::every_failed_answer_is_announced,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_dropped_stream_shows_the_reconnect_card_over_the_kept_screen

### R-RXA7R: The first click brings the Mac window forward

The press, drag and release trigger no control, link, selection, copy or terminal mouse input. The rest of the same
double- or triple-click is ignored too. The Mac window reports each Control-click as a single right click, so a second
Control-click counts as a fresh one. Farhelm treats the ignored clicks as part of switching apps. They don't count as
moving on (R-8E0C9, R-P7CB7), and the focus ring and focus help stay as they were (R-QA2VK, R-MJM9P). Dragging the title
bar by its empty background still moves the window (R-N25GD). A fresh click in the active window works as usual.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::activation_click_cannot_stop_a_session,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::activation_click_preserves_the_clipboard,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::activation_click_reaches_neither_browser_nor_program,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::activation_click_preserves_title_drags_and_linux_buttons

### R-1AA63: Only the user moves focus

Things that finish later, and things the user did not start, do not take focus; they wait to be reached (R-V4P1S,
R-GF2M4). The exceptions: a result the user sat and waited for (R-DJG9G), the SSH questions R-2A0B1 and R-AMC9A allow to
open or take focus, keyboard focus moving from one waiting approval card to the next (R-613A0), and the form a directly
integrated agent waits on (R-YC4WY). That form can open in the prompt editor's place, but only the first time it is in
view, in an active window with nothing over it, while focus is already in that editor and the editor is empty and has
been left alone for 400 ms (or at once when the user switches to a session whose form already waits, R-YC4WY). Even then
focus stays with the editor until the user acts on the form, and typing puts the form away.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::keyboard_focus_follows_waiting_cards_until_the_queue_empties,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_focused_button_keeps_focus_through_its_hosts_recheck, review

### R-8E0C9: The moved-on test

New terminal takes the keyboard when the request starts. For app shortcuts, dictation and input methods the opening tab
counts as a focused shell terminal (R-Y35VV, R-SSWX3, R-6VHWT). Until the shell is ready, keep what the user types in
memory only, Enter included, and say that it will be sent. Send it all to that shell when its terminal first takes
input, before anything typed later. Never send it to another terminal or agent, leave out a piece or send it twice. If
the connection drops during the send, the shell may have received only the beginning. Nothing is resent, as for ordinary
typing (R-PXT0D).

Keep waiting, and send it, if the user chooses another tab of the same session or opens another new terminal there
first. Sending then shows nothing and moves no focus. If they return to the tab before its shell is ready, the opening
tab is normally still waiting and takes more typing (the exception is below). Once the host has confirmed the open, this
wait has no time limit. (Without a reply it ends at the 20-second limit, R-Z6GFB.) Accepted gap (the maintainer,
2027-01-02), an exception to R-97RYH: if the shell exits before its tab is listed, nothing says that the typing is still
waiting behind the other tab, until something below discards it or the window closes. On a very slow host it can be sent
long after it was typed.

Discard it as soon as the user opens another session, closes the new tab (from when the close starts), dismisses the
opening tab or starts a Stop, Delete or Replace of this session in this window. Joining a queue counts as starting, and
so does the press of a Stop and suspend that asks nothing about the Stop, even if its activity check then asks and the
user cancels. Replace with starts when a press of Launch is accepted, also while it waits for a setting, and even if the
user then takes it back. A press that opens a question at once starts it only once that is answered. Discard it too if
the session becomes unavailable, if the wait ends without the terminal taking input, if the user chose the new tab from
the strip before Farhelm knew it was the one they had asked for, or if one of Farhelm's own questions, about anything,
is on screen when it would be sent. That way no command starts under a question that didn't count it or in a session the
user has agreed to end (R-7KJS4). A Stop, Delete or Replace that an agent asked for doesn't discard: it can run without
a card, and the window isn't told when it starts. Some input can't wait and discards everything held: a paste with a
line break, a paste still being read when the terminal is ready or whose read fails while other input is held, a file,
an image, text to upload, or more than about 1,000 bytes.

After a discard the opening tab says so, takes no more typing and stays until the user acts. Announce that, and a
failed, unconfirmed or late open, politely to a screen reader when it appears. The waiting text is only readable. If the
opening tab isn't shown, or the unavailable card still covers it when the user opens another session, a notice that
stays until dismissed names the session instead, never what was typed. If the recovery card takes the opening tab's
place (R-S4T8H) or the session goes away, the notice says it. The discard is silent only if the user closed or dismissed
the tab, the window reset, another window took over (R-D7EJM) or the app quit. Quit doesn't ask about it (R-WP6AH).

The moved-on test below doesn't apply to this input. Typing during a later reconnect is dropped as before.

Why: the user typed it for that shell, and looking at another tab doesn't take it back. A command must not run with a
piece missing. A shell that is still starting can't ask for pasted lines to wait, so they would run one by one.

Something the user started that finishes later (a launch's reply, a terminal that finishes loading, a question that
arrives after a reply) first asks whether the user has moved on since starting it. Moving on means any key press or any
click inside Farhelm. So does asking to quit or close the main window when that opens the unfinished-messages warning
(R-WP6AH), even if the platform reports no key or click. Auto-repeat, a lone modifier, scrolling, pointer movement, and
switching to another app and back do not count. Nor does the click that only brings a Mac window forward (R-RXA7R).

The same test governs a refused answer's move of focus to Cancel (R-HJR7J): any key press or click inside Farhelm since
the answer was pressed counts, including a press on the question's backdrop or empty space, an Escape or Close the busy
question held, and on macOS a click that focuses nothing (R-53Q3V). After such a press the refusal does not move focus
to Cancel.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::what_counts_as_the_user_moving_on,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_sends_early_typing_once_in_order,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::native_close_during_a_pending_launch_keeps_the_warning_in_front,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::native_close_during_a_pending_launch_preserves_selection,
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_completion_says_whether_the_user_moved_on_since_the_work_started,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_chosen_terminal_that_arrives_after_the_user_moved_on_only_becomes_home,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_refusal_moves_focus_to_cancel_only_while_the_user_has_not_moved_on

### R-6V6DF: Input after a dismissal is ordinary

A fresh press after a dismissal, answer or submission is not swallowed as part of it. Right after a message is sent, a
press or click doesn't answer a waiting permission request (R-N40W8), except that Escape's stop can refuse it (R-ATSYP).
Keys still go to the prompt editor. The later clicks of a double-click still count as the user moving on (R-8E0C9).

The launcher's header Close puts away search results, a highlighted item, Save as template or the folder browser before
it closes the launcher and discards the draft. The later clicks of a double-click on it neither put away another part
nor close the launcher.

The later clicks of a double-click on Dismiss for a session's outcome line reach nothing that moved into its place, on
the row, below the header or on a card. The same holds for a tab close's line, whether another line, a terminal, a chat
or the recovery card takes its place. The next independent click works at once.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::dismissed_close_leaves_only_the_other_tabs_notice,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::double_clicking_tab_dismiss_spares_the_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::double_clicking_tab_dismiss_spares_the_chat,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::double_clicking_tab_dismiss_spares_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::voice_dismiss_absorbs_the_second_grid_click,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_dismiss_spares_the_chat_link,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::double_clicking_dismiss_keeps_marks_and_opens_no_row,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::repeated_header_dismiss_clicks_keep_the_download_failure,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::double_clicking_dismiss_does_not_restart,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::a_double_click_picks_once_and_leaves_the_work_folded,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::a_double_click_cancels_only_one_download,
test:vendor/gpui_platform_linux/src/linux/wayland/client.rs::wayland_click_counts_a_late_second_press,
test:crates/gui/farhelm-gui/src/focus_tests.rs::enter_after_answering_a_question_reaches_the_terminal,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_emptied_editor_pauses_the_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_pause_after_a_message_holds_clicks_and_alt_digits_and_lets_typing_through,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::the_second_click_of_a_double_click_answers_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_double_click_never_answers_a_permission_request,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_double_click_never_submits_declines_or_cancels_a_form_but_steps_stay_fast,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_double_click_never_answers_an_approval_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_double_click_on_a_close_button_closes_one_tab,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::the_header_close_cancels_a_pending_read_and_keeps_the_form,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_double_click_on_the_kept_bar_acts_once,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_double_click_on_continue_leaves_the_microphone_open,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_double_click_on_a_notice_spares_the_next_recording,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_double_click_on_the_message_line_folds_no_heading_under_it,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_on_the_message_line_only_puts_it_away

### R-V4P1S: A result the user moved on from waits

The opening tab already owns focus. Once the reply names a listed tab, in either order, that tab takes its place in the
strip, and the shell replaces it when its terminal takes input or the wait ends. If typing was discarded, the opening
tab stays and says so. If the user has chosen another tab of the session or opened another new terminal there, what they
typed still goes to its shell without bringing them back. Opening another session discards it (R-8E0C9). After the user
switches away, neither success nor failure takes focus back (R-7KJS4).

The result shows up where it belongs (the session's row, a question card on its session) or as a notice the user can
click. A launch the user moved on from leaves their typing where it was: its new session appears in the list with a
brief **Started** report.

Two exceptions. A Replace started in the app whose source is still the selected session selects its replacement when it
finishes, even after the user moved on; it still moves no keyboard focus. And a session's, group's or marked-session
sidebar menu, or a host's menu, whose items the result changes closes (R-2805S), which returns focus as when the user
closes it (R-DK175).

Why: for the Replace exception, the session the user was looking at is gone.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_the_user_moved_on_from_moves_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_failure_waits_for_dismissal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_sends_early_typing_once_in_order,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_that_does_not_open_reports_started,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_replace_after_the_user_moved_on_opens_its_replacement_without_focus,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_after_the_user_moved_on_waits_without_focus,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_layer_does_not_open_once_the_user_moved_on,
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::an_owner_found_after_the_user_moved_on_says_how_to_take_over

### R-JEQ5E: A launch failure the user moved on from is a notice

Neither a failure nor a question reopens anything by itself. R-1ZYR9 and R-Q8HQG say what the notice names and tells
apart.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_refusal_the_user_moved_on_from_waits_behind_a_notice,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_waiting_sandbox_confirmation_asks_for_an_answer,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::open_launcher_takes_the_newest_waiting_form_first

### R-DJG9G: A result the user waited for lands somewhere safe

Questions that arrive later always start on their harmless answer. A plain Replace whose YOLO question arrives while the
user touched nothing puts focus on that question's Cancel.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_the_user_waited_for_opens_its_session,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_that_takes_focus_scrolls_its_row_into_view,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::the_plain_replace_question_leaves_focus_once_the_user_moved_on,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::enter_on_a_late_host_question_changes_nothing,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::enter_on_a_late_host_question_changes_nothing,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::enter_on_a_late_host_question_changes_nothing,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::enter_on_a_new_browser_check_opens_nothing, review

### R-P7CB7: Another app is not by itself moving on

Switching to another app does not count as moving on (R-8E0C9), so a launch that finishes while the user is in another
app, and that the user had not moved on from before switching, is treated as waited for: its result is open when they
come back.

enforced_by: review

### R-GF2M4: What the user did not start never takes focus

That covers agent approvals, an agent's request to add a host, and anything else an agent, the command line or a host
begins. They announce themselves and wait: an agent's request to add a host, arriving while the user types in a terminal
or fills in the launcher, is offered by a notice and opens nothing until the user opens it. Keyboard focus already on an
approval card may move on to the next waiting card's Copy ID (R-613A0). A newly arriving request or a card answered with
the mouse still never takes focus.

A form from a directly integrated agent opens by itself only in place of that session's own prompt editor, and only
while the user has focus there and is doing nothing with it (R-1AA63, R-YC4WY). It never opens over or takes focus from
another session, a shell tab, a selection, a control, a dialog or a menu.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_that_would_interrupt_stays_a_strip_until_it_is_opened,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::arrivals_and_mouse_answers_never_focus_a_card,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::keyboard_focus_follows_waiting_cards_until_the_queue_empties,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_arriving_request_takes_no_focus_and_enter_answers_nothing,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_agents_host_add_arriving_leaves_a_typed_add_host_draft_alone

### R-54J4H: Reaching a waiting item

The approval shortcut answers nothing, closes no dialog and loses no draft. It works from a focused terminal or prompt
editor (R-Y35VV). It does nothing when no approval waits, while an input method is composing, or while a raised tunnel
warning or a layer over it is open (R-4PRNS, R-1Q5TH). An armed shortcut capture (R-ZTWH0) comes first. If one of the
chord's modifiers is the dictation key and started a recording, the second modifier cancels that recording (R-6VHWT) and
the shortcut still runs. Escape goes back (R-P1QYF).

Known gap: this part does not settle how each kind of waiting item announces itself, or which shortcuts reach the other
kinds.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_prompt_editor,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::approval_shortcut_from_dialog,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::approval_shortcut_from_filter,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_tunnel_list,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::voice_capture_rejects_the_approval_shortcut,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_shift_cancels_right_command_before_the_approval_shortcut,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_approval_shortcut_stops_at_the_tunnel_warning, review

### R-Y35VV: A focused terminal keeps its keys

A waiting item never gets Escape from a focused terminal. Normally the press goes to the terminal's program. If focus
moves into a terminal or a directly integrated agent's prompt editor while a key is down, by any route but a click, that
key's repeats never reach it, whatever the key. A fresh press counts at once, except as R-REG31 says, and a click ends
the guard (R-TJPYT). Farhelm takes the approval-card shortcut (R-54J4H) from a focused terminal or prompt editor. The
chord never reaches the program, whether or not a card waits. Farhelm also takes the Sessions focus shortcut and, on
Mac, Command+comma from the terminal or prompt editor. Neither goes to the program.

The terminal and the direct-agent editor give the configured voice shortcut to dictation (R-6VHWT). Dictation also takes
the key that cancels a lone-modifier recording and its repeats before any app shortcut, permission answer, terminal or
editor action (R-6VHWT). While dictation is opening or listening, plain Escape cancels dictation and arms the
half-second guard (R-REG31). A kept recording (R-3J7J9) takes no keys. An open focus-taking dialog or menu still gets
first refusal (R-RPNXY). Ordinary typing stays live in toggle mode.

A directly integrated agent's surface stands where the agent's terminal would: it is the session's home surface for
global and session shortcuts and for R-REG31's after-close guard, and its prompt editor, a text field, keeps Escape,
Enter and ordinary keys for the surface rather than for a waiting item. Tab is not among them: as in any text field, it
moves focus, except that plain Tab completes the highlighted choice while the surface's slash-command menu is open. The
surface's own permission request answers to its keys only as R-N40W8 says.

A form open in the editor's place (R-YC4WY) has its own keys once the user takes it up, and Escape then leaves its text
field or puts it away. Before that it takes only what can't be typing: the arrows, Enter, Tab unless it reaches
uncovered permission answers (R-N40W8), Escape, and Space and the numbers after R-N40W8's guard. Everything else goes to
the editor and puts the form away. With the form put away the editor's keys work as R-ATSYP says for a blocking form. A
nonblocking form leaves the editor's keys alone until the user opens it. When an answer could grant access, Enter can
advance to review but cannot submit from the review body. The user must move to Submit answers to activate it by
keyboard.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_prompt_begun_as_a_form_arrives_stays_that_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::consent_requires_a_choice_and_an_explicit_submit,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::an_optional_question_leaves_stop_keys_alone,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_keep_marks_and_return_to_the_terminal,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_return_to_the_prompt,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_prompt_editor,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_batch_is_answered_by_keyboard_and_reviewed_before_it_goes,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_arriving_request_takes_no_focus_and_enter_answers_nothing,
test:crates/gui/farhelm-gui/src/actions_tests.rs::escape_in_a_terminal_goes_to_the_program_and_leaves_a_tooltip_open,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_escape_right_after_a_dialog_closed_does_not_cancel_the_turn,
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_key_held_from_elsewhere_never_reaches_a_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::enter_held_on_a_session_row_types_nothing_into_the_terminal_it_opens,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::enter_held_on_a_direct_agents_row_neither_sends_nor_answers,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_held_into_a_prompt_editor_stops_there, review

### R-59R82: Moving focus between the session and the list

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_reveal_an_unmounted_row,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_respect_composition_and_approval_focus,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_leave_hosts_and_keep_a_hidden_selection,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_keep_marks_and_return_to_the_terminal,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_return_to_the_prompt,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_from_header_and_transcript,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_return_from_submit_to_the_question_frame,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_return_to_the_current_answer,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_do_not_reopen_a_question,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_return_from_the_sidebar_divider,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_reveal_a_measured_row_past_unmeasured_ones,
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
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::explicit_sign_in_waits_for_the_requested_hosts_question,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_question_after_a_browser_check_waits_in_the_sidebar

### R-1V053: A waiting SSH question's row opens it

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_ssh_question_mid_work_waits_without_taking_terminal_input

### R-S0XCJ: The selected terminal is home

The causes include: the user closed or deleted the focused control; it went away on its own (the last notice was
dismissed, a shell tab exited); or Farhelm selected the next session after a Delete, including a Delete from the command
line or by an agent, whose terminal then takes the rest of the user's typing. When a shell tab exits on its own while
the user types in it, the nearest earlier surviving tab takes focus, or the session's main terminal if there is none. In
a directly integrated agent's session, its surface is home in place of the terminal (R-Y35VV). When an approval card
that holds focus goes away, or a layer opened from a focused card control closes after that card has gone, focus goes
where R-613A0 and R-EN4P4 say instead.

When an SSH question expires while the user types a password, focus stays in the question (R-K0SBY). Expiry gives no
other waiting question permission to take it (R-AMC9A).

Accepted gap: because focus returns home on its own, a key the user presses then can occasionally land in a terminal
unexpectedly. That is accepted in exchange for never having to click back into the terminal. It covers new presses only,
which count at once except where R-REG31's after-close guard takes them. Unless the user clicks in between, the repeats
of a key held since before focus went home reach neither a terminal nor a directly integrated agent's prompt editor
(R-Y35VV). A short delay before the terminal takes focus back is a possible later mitigation, not a rule.

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_expired_question_keeps_typing_out_of_the_terminal_until_dismissed,
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_goes_home_when_nothing_holds_it_and_never_takes_it_from_a_control,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::denying_in_add_host_returns_to_the_page_even_with_another_card_waiting,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_never_returns_to_the_interrupted_sessions_replace_answer,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_removal_pushed_from_elsewhere_selects_the_next_session_whose_terminal_takes_focus,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::enter_held_on_a_control_that_vanishes_reaches_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_key_held_on_a_control_an_update_takes_away_reaches_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_tab_exiting_under_a_held_key_leaves_the_draft_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reaped_tab_goes_silently_and_its_predecessor_takes_focus

### R-QTNR6: Home never takes focus from a control

A user who selects a session and, before its terminal finishes loading, types in the session filter keeps focus in the
filter when the terminal arrives.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::focus_goes_home_when_nothing_holds_it_and_never_takes_it_from_a_control,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::an_automatic_choice_never_takes_focus_from_a_control,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_chosen_terminal_that_arrives_after_the_user_moved_on_only_becomes_home

### R-R9CNH: Home over an empty fleet

With no terminal on screen and an empty fleet, focus rests on **Start a session** in the main pane. Enter there opens
the launcher and Tab reaches the three links below it. While Start a session is unavailable (R-07QD0), it stays home and
keeps its place in the Tab order. Its help explains the wait. Enter and Space do nothing.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::with_no_sessions_enter_opens_the_launcher_from_welcome,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::busy_start_stays_home_over_an_empty_fleet,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::removing_the_last_session_sends_focus_to_welcome

### R-7MQW1: The first session's terminal waits for Welcome to leave

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_first_session_pushed_into_an_empty_fleet_can_take_focus

### R-KE5VJ: A stopped session's card is home

Why: so typing that was already under way cannot restart anything.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_card_is_home_enter_does_nothing_and_tab_reaches_restart_then_replace,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_tab_works_beside_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shown_shell_tab_stays_as_the_agents_terminal_goes_and_comes_back

### R-RVVD7: An unreachable session's card is home

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::choosing_an_unreachable_session_focuses_its_card,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_card_is_a_scroll_stop_that_tab_reaches

### R-CAC7H: Choosing a session focuses its terminal

Choosing means clicking its row, for example.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::choosing_a_session_focuses_its_terminal_and_makes_it_home

### R-613A0: Choosing a waiting request keeps the keyboard on it

Every card has Copy ID. It comes into view and another Enter answers nothing. When the focused card goes away, focus
carries on whether it was answered from the keyboard, expired or was withdrawn, but only if the user's last press was a
key. Choosing a waiting request moves focus to its card only if its header held focus, with a key or a click alike.

When focus does not move to another card, and on Escape, it returns to where it was before it went to the cards, or to a
safe control or home when that is gone or destructive, never to a destructive one (R-EN4P4). Without the move to Copy
ID, focus could go home to a terminal, which takes the next Tab or Enter (R-S0XCJ, R-Y35VV), and the user would have to
find the next card again.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_header_chosen_from_the_keyboard_opens_its_card_and_pauses_the_answers,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_focused_header_over_a_dialog_takes_focus_to_copy_id,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_terminal,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::keyboard_focus_follows_waiting_cards_until_the_queue_empties,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::clicking_a_header_from_deny_returns_to_the_dialog,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::in_a_tiny_window_a_chosen_header_scrolls_to_the_focused_control,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_chosen_header_scrolls_nothing_when_the_focused_control_shows,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::arrivals_and_mouse_answers_never_focus_a_card,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_region_that_scrolls_again_starts_at_its_top

### R-YNKQ8: Confirmations the user asked for start on the confirming button

For an ordinary session, from a row's menu, Delete then Enter deletes. A fresh Enter confirms a single session's Delete
on a connected sandbox or container. It also confirms bulk Stop, bulk Delete without sandbox or container sessions (even
with running sessions or open tabs), and Delete all in Trash, even with only one checkout left. For a Trash row's Delete
or Retry, for bulk Delete with a sandbox or container session and for the warnings after a refused Delete see R-4PAGG.

The confirming button starts focused because the user has already made their intent clear. They can still change their
mind. On a Mac with Keyboard navigation off, Tab then Enter cancels a single ordinary session's Delete question
(R-HHRNV). In bulk Delete, Tab from Delete reaches the list of sessions first, where Enter does nothing, and then
Cancel.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_starts_on_the_answer_the_rules_pick,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_delete_tracks_hidden_programs_and_tabs,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_pins_tab_loss_even_when_every_session_has_ended,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::delete_then_enter_asks_about_a_live_session_and_enter_deletes_it,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_delete_warning_keeps_the_refusal_after_cancel,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::the_question_names_everything_and_starts_on_cancel

### R-4PAGG: Unexpected risk, disposable host or credential deletion, configuration import and Forget this host start on Cancel

The question about an active or unknown Codex (Farhelm) goal starts on Cancel, even on Restart from the interrupted card
(R-D5TWK). The user can expect to reopen a conversation without expecting Codex to start spending money.

Bulk Delete starts on Cancel if even one listed session belongs to a sandbox or container. This applies to the marked
bar even with one mark, and to the combined marked menu when offered (R-3VDST). A connected session whose checkout skips
Trash can be buried in a batch. That is why this exception to R-KJ5VF applies only to bulk Delete. Deleting a whole
sandbox or container still starts on Cancel.

A Trash row's Delete and Retry both put focus on Cancel (R-HVZFM), so a fresh Enter there keeps the checkout.

The warnings that offer to delete a stuck session anyway (R-SBZ3E) start on Cancel. Those warnings follow a Delete the
user already asked for, but what they warn about is new to the user.

An example is a warning before a YOLO launch on a host set to ask for confirmation. A confirmation that irreversibly
deletes a disposable sandbox or container host also starts on Cancel, and so does the configuration import question,
whose answer irreversibly replaces this Farhelm's active configuration (R-D49ES). Deleting a saved credential starts on
Cancel too (R-RW2E7). So does **Forget this host**: the machine may only be switched off (R-S6JK2). The question before
a Tensorlake key is saved is a warning of an unexpected risk (R-QAZZH). Deleting a template that Undo cannot restore
starts on Cancel (R-NNAQK).

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_starts_on_the_answer_the_rules_pick,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_delete_starts_on_cancel_for_one_buried_connected_container,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_delete_warning_keeps_the_refusal_after_cancel,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_header_and_shortcut_never_skip_a_delete_warning,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::an_entrys_delete_and_retry_cancel_on_enter_or_escape,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_machines_deletion_starts_on_cancel_and_enter_keeps_it,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_same_version_import_starts_on_cancel_and_sends_the_inspected_digest,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::enter_on_the_import_question_keeps_the_configuration,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::deleting_a_credential_asks_first_even_with_confirmations_skipped,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::the_question_names_everything_and_starts_on_cancel,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_sandbox_no_key_can_confirm_is_forgotten_only_after_a_second_question,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_recipe_is_forgotten_only_with_the_entries_the_question_named,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::a_key_that_may_lose_sandboxes_is_saved_only_after_the_question,
review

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

Cancelling voice dictation with Escape arms the same guard as closing the last dialog or menu. This also protects a
directly integrated agent from an accidental retraction or interrupt. Leaving an approval card with Escape while no
dialog or menu is open arms the same guard (R-P1QYF).

A menu that closes on its own (R-2805S, R-M37S7) gives no warning, so an Enter or Escape meant for it could otherwise
submit to or interrupt the agent. The half second counts from the close. A press it catches stays caught while the key
is held, however long. Any other key, a modified Escape or Enter, text from an input method, a click, or a newly opened
dialog or menu ends the half second. It applies only when focus is back in a session's terminal or anywhere in a
directly integrated agent's surface, not on a control elsewhere, such as the button that opened the menu. No other close
holds back a fresh Enter. It goes straight through when the user closes a menu, when a reset of the connection to the
helm closes everything, or when another popup or menu closes on its own, such as the session header's Restart and
Replace menus or the list of all tabs.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::a_request_retires_the_open_setting,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_after_the_open_menu,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_terminal,
test:crates/gui/farhelm-gui/src/focus_tests.rs::auto_close_guards_the_terminal_through_half_a_second,
test:crates/gui/farhelm-gui/src/focus_tests.rs::auto_close_guards_a_direct_agent_through_half_a_second,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::only_the_sidebar_menu_guards_the_next_session,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::auto_close_protects_the_live_prompt_and_turn,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_press_caught_after_auto_close_stays_caught_while_held,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_guard_survives_modifier_release,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_second_escape_after_the_last_layer_closed_reaches_nothing_within_the_interval,
test:crates/gui/farhelm-gui/src/focus_tests.rs::enter_after_answering_a_question_reaches_the_terminal,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_closes_the_menu_and_keeps_the_draft_and_the_turn

### R-RPNXY: Escape closes one layer at a time

The half-second guard of R-REG31 applies only once no dialog or menu is open. Over an open one, the first Escape leaves
the card, its held repeats do nothing, and a fresh second one closes the dialog or menu.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::a_held_escape_closes_one_layer_and_a_second_press_the_next,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_held_escape_closes_one_list_and_keeps_the_launcher

### R-M8STH: Escape on a header question returns to the terminal

An explicit exception to R-DK175: pressing Escape on a session-header confirmation returns focus to the terminal even
when the header button held focus. Clicking or activating Cancel returns focus where it was before the question opened
(R-DK175).

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::escape_from_claude_enablement_returns_to_the_session,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::escape_returns_to_the_terminal_and_cancel_to_the_button

### R-FSJA7: A modal dialog keeps Tab inside

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_stays_inside_the_topmost_dialog,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog,
test:crates/gui/farhelm-gui/src/layers_tests.rs::cards_beside_a_raised_dialog_stay_usable

### R-1Q5TH: The page behind a modal dialog is inert

While the raised tunnel warning is open, cards beside it still take clicks (R-JTDP4), but the shortcut does nothing, so
it cannot put the keyboard on something behind the warning.

The UI is behind here (R-R42A3): while a layer opened over the raised tunnel warning is up, the approval cards are not
usable (R-PB8A8).

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_page_behind_a_dialog_takes_no_clicks_and_empty_space_keeps_focus,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_approval_shortcut_stops_at_the_tunnel_warning,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_screen_readers_press_on_the_page_behind_a_dialog_does_nothing,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog

### R-QSX65: Hidden quick-launch preparation isolates the page

The UI is behind here (R-R42A3): page input is not blocked during the preparation.

enforced_by: review

### R-CQBAQ: A pending hidden launch releases the page

It releases the page-input isolation of R-QSX65.

enforced_by: review

### R-K8WN2: A click on empty space keeps focus in the listed dialogs

This applies to the session launcher, Restart with, Templates and its permanent deletion question (R-NNAQK), Rename
(including group and quick-launch naming), and the dialogs that share the host and Settings installer. It also applies
to the session row and header Stop, Restart, Replace and Delete questions, the bell's Retry now question (R-8P5AM) and
the tunnel consent warning.

Tab close, the interrupted card's Replace question and the host update confirmation do not have this rule yet. Host
Update currently asks no confirmation (R-B6TC1), so that last entry names no dialog today.

enforced_by: test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::clicks_beside_a_template_field_keep_its_caret,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_click_beside_the_title_keeps_its_caret,
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_page_behind_a_dialog_takes_no_clicks_and_empty_space_keeps_focus,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_that_opts_in_keeps_focus_on_an_empty_space_click,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::delete_then_enter_asks_about_a_live_session_and_enter_deletes_it,
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::a_discovered_owner_requires_takeover_confirmation,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::an_unsaved_folder_asks_before_a_close_discards_it, review

### R-JM7S7: Enter on a dialog container presses its main action

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::enter_on_the_dialog_itself_presses_its_main_action

### R-DK175: Closing returns focus

Closing something the user opened returns focus to where it was before it opened, on every platform, including those
where clicking the button that opened it did not move focus to the button. On macOS, closing a session row's menu opened
with a click while typing in a terminal returns focus to that terminal. Where focus was before it opened and the button
that opened it are the same control, focus returns there. Exceptions: closing Rename opened by its shortcut returns
focus to the terminal even when another control held focus (R-JV4T2), Escape on a session-header confirmation returns
focus to the terminal even when the header button held focus (R-M8STH, R-RDWSH; Cancel still follows this rule), and
Keep editing or Escape on the Templates editor's unsaved-changes question moves focus to the Name field when focus was
outside the editor before the question opened (R-W310D; when focus was inside the editor, it still follows this rule).

When a dialog or warning opened from an approval card closes over a confirmation or menu, follow R-EN4P4 whether it
opened by mouse or keyboard and whether it closed by dismissal, expiry or completion of a background save. Return to the
prior control only if it is still available and safe. Otherwise prefer Cancel in a confirmation or a safe item in a
menu. Never return to a destructive control. Also follow R-EN4P4 when a dialog or warning opened from an approval card
would return to a control that discards unsaved work, withdraws unsent answers, cancels live dictation or deletes a kept
recording, even outside a confirmation or menu. This includes Add host, its setup confirmation and Add host reopened
after refusal. Use the same chat fallback when the previous control is gone.

enforced_by: test:crates/gui/farhelm-gui/src/focus_tests.rs::escape_closes_the_dialog_and_focus_returns_to_its_opener,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_warning_returns_safely_while_its_opener_survives,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::card_warning_skips_settings_cancel,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_skips_recording_discard,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::agent_add_and_its_replacements_skip_discard,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_loses_its_opener_over_review,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_skips_delete_in_a_menu,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_naming_a_control_no_longer_drawn_does_not_return_focus_to_it,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::under_the_macos_click_rule_cancel_returns_focus_where_it_was_before_the_press,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_returns_focus_to_its_named_button_only_if_the_button_held_focus,
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_layer_opened_while_nothing_held_focus_does_not_return_to_its_named_button,
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::send_feedback_returns_focus_to_the_button_only_if_it_held_focus,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::closing_settings_opened_from_add_host_returns_focus_where_it_was_in_add_host

### R-KR9GC: Focus stays inside a dialog or menu

Never out to the page or a terminal behind it. The exception is a session's, group's or marked-session sidebar menu, or
a host's menu or a focused prompt setting menu: when one of its items goes, the menu closes (R-2805S), and focus returns
as when the user closes it (R-DK175).

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_control_vanishing_inside_a_dialog_moves_focus_to_the_closest_remaining_one,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::the_group_below_going_closes_the_menu_before_ungroup_takes_move_downs_place,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_group_menu_stays_open_while_its_items_stay_the_same,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_changed_run_closes_the_menu_before_uninstall_takes_settings_place

### R-2805S: Nothing closes what it did not open

Each dialog, menu, popup list or confirmation goes away when the user closes it, when whatever opened it closes it, or
when the thing it is about is gone (a deleted session's open menu, say). A bulk Stop that finishes, for example, leaves
a Delete confirmation open on another row alone.

Close a prompt setting menu if the session, run, anchor, room or available actions change, or a blocking form or
approval arrives. Selection marks alone never close it. Only a focused menu can arm the automatic close guard (R-REG31).

The sidebar's menu for a session or group, and a host's menu in Hosts or the host rail, each close when one of their own
items appears, goes, is renamed, changes places or changes the text under its name, and a press on the changed menu
chooses none of its items. A session or group menu also closes when the title and status above the items take more or
fewer lines, which moves the items; a host's menu keeps the header it opened with, so the header moves nothing. An item
that only becomes available or unavailable does not close the menu, unless that changes its text: a longer or shorter
reason moves the items below. Why: the user's click could otherwise land on Delete where Stop was, or on Remove where a
host's Settings was.

The marked-session menu closes when the actions it offers change or, when a right press or Shift+F10 opened it, when
fewer than two marked sessions are shown. A press on the changed menu, before it has closed for either reason, chooses
none of its items: at the bottom of the window the remaining items move down, and a click meant for Pin could otherwise
land on Delete. Otherwise, a change only in the text under an item or in the marked count leaves it open. A change in
the attention list closes the sidebar's menus below it (R-M37S7).

Three more things close a question the user has not answered. An anchored question closes when its anchor (the control
it hangs from) goes, even while its subject is still there: a tab close question asked under the all-tabs button closes
when that button hides. And a reset of the connection to the helm closes every dialog and question, a centered one
waiting on its answer's request included, since everything open starts over on a reset (R-KD04V). A terminal tab's close
question also closes when the tab's shown name changes, so the name it asked about never comes to mean another tab
(R-MSEN9).

The Settings exceptions: choosing **Save** for a Settings form (a custom agent's, a recipe's or a credential's) in an
unsaved-changes question (Settings' question on closing, or the recipe editor's on leaving) takes that form's own
unanswered Delete confirmation, in its pinned footer, away when the save starts (**Keep editing** leaves it open).
Choosing **Discard** in one closes a discarded recipe or credential editor together with its unanswered Delete
confirmation, and drops a Tensorlake key's open question with the key (R-MBG7X), also when Settings stays open for a
failure nobody has seen (R-NS0X3). A custom agent's editor then stays, with its confirmation, because it is a page of
its own. A configuration import that may have replaced the configuration takes every such footer confirmation away with
its form (R-5YFKT).

Why: for the Settings exceptions, the newer answer wins.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::an_open_permission_menu_takes_new_evidence_while_unavailable,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::a_setting_survives_app_switching_but_not_a_hidden_tab,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_question_closes_when_its_subject_is_gone,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::the_marked_menu_closes_when_its_offers_change,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_changed_description_leaves_the_marked_menu_open,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_closing_marked_menu_cannot_move_delete_under_pin,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_closing_marked_menu_cannot_move_restart_under_stop,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_goes_when_its_tab_does_wherever_it_hangs,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_goes_when_its_tab_is_renamed,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::the_leave_questions_save_takes_an_unanswered_delete_question_away,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::keep_editing_keeps_an_unanswered_delete_question,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_close_save_takes_an_unanswered_credential_delete_question_away,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::discard_drops_only_listed_drafts_before_showing_a_checkout_refusal,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::discard_drops_a_listed_recipe_and_its_delete_question,
test:crates/gui/farhelm-gui/src/settings/tests.rs::discard_restores_a_saved_agent_and_keeps_its_delete_question,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::discard_drops_the_key_question_before_showing_a_checkout_refusal,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::an_agent_ending_closes_its_menu_before_delete_takes_stops_place,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_menu_closes_only_when_what_it_offers_changes,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::losing_the_only_other_pin_closes_a_pinned_sessions_menu,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_finished_request_closes_the_menu_whose_reasons_it_takes_away,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_closing_menu_takes_its_open_submenu_with_it,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::the_group_below_going_closes_the_menu_before_ungroup_takes_move_downs_place,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_group_menu_stays_open_while_its_items_stay_the_same,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_reruns_question_closes_when_its_host_is_gone,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_sandboxs_rerun_question_closes_when_the_sandbox_is_gone,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_changed_run_closes_the_menu_before_uninstall_takes_settings_place,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_new_build_a_lost_connection_or_a_greyed_command_leaves_the_menu_as_it_was,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::starting_and_finishing_host_work_close_the_menu,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_rerun_that_would_run_something_else_closes_the_menu,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_failed_deletion_closes_the_menu_opened_before_it,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::the_delete_all_question_goes_once_every_host_has_lost_its_targets,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_hosts_question_goes_once_only_checkouts_it_left_out_remain,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::targets_are_gone_only_on_proof,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::another_app_and_back_leaves_the_field_as_it_was,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::retry_nows_question_closes_once_its_checkout_is_unlisted,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::retry_nows_question_closes_once_its_host_is_gone, review

### R-ZQ9X6: Focus follows the thing

A menu opened from a row's ⋯ button or with Shift+F10 follows its row when the list shifts or reorders. A context menu
opened at the pointer by a right press stays at its opening coordinates while the list shifts and closes if its row
disappears (R-0R196).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::an_open_menu_follows_its_button_through_what_the_helm_pushes,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::rows_follow_the_pushed_order_and_the_selection_follows_its_session,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::focus_follows_a_sandbox_and_goes_to_refresh_when_it_is_gone,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::focus_follows_a_container_and_goes_to_refresh_when_it_is_gone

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

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_key_right_after_a_request_behind_a_dialog_presses_nothing, review

### R-9GM3R: One highlight per menu

Dropdown and context menus keep a single highlight moved by whichever input acted last (pointer hover or keyboard
arrows), and Enter acts on it. Lists whose rows leave focus on their field or picker button (R-EC8PY), such as the
launcher's search, model, folder and Host picker lists and the quick switcher, and a directly integrated agent's
slash-command menu are exempt: pointer hover shades rows for clicking without moving the keyboard highlight that Enter
runs, so a resting pointer cannot redirect Enter.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_pointer_and_the_arrows_move_one_highlight_and_enter_runs_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::arrows_walk_every_menu_item_and_wrap_and_the_pointer_moves_the_same_highlight,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::pointer_hover_never_moves_the_slash_menus_highlight

### R-D7J94: Jump to the first or last menu choice

Modified Home or End leaves focus alone, and the destination of an unmodified key scrolls into view. In the all-tabs
list Up and Down also stop at the close buttons, but Home and End go to the first and last tab's row (R-HGHZ2).

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/menu_keys.rs::home_and_end_in_an_open_menu_move_to_its_first_and_last_item,
test:crates/gui/farhelm-gui/src/focus_tests.rs::menu_home_and_end_skip_non_stops_and_reveal_the_destination,
test:crates/gui/farhelm-gui/src/focus_tests.rs::menu_home_and_end_follow_submenu_focus,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::home_and_end_jump_between_retry_and_remove,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_shortcut_menu_reveals_both_ends_in_a_short_window,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::home_and_end_in_all_tabs_switch_to_rows_and_skip_close_buttons,
test:crates/gui/farhelm-gui/src/components/tests/select.rs::home_and_end_skip_unavailable_options,
test:crates/gui/farhelm-gui/src/components/tests/select.rs::a_long_select_list_is_capped_at_the_window_and_keeps_its_focus_in_view

### R-PNDBS: Type to find a dropdown option

Typing on a closed dropdown opens it on the match, or on its usual starting option when nothing matches. Escape closes
it unchanged. Unavailable options are skipped. The launcher's folder and model lists are text fields and follow their
own rules.

enforced_by: test:crates/gui/farhelm-gui/src/components/typeahead.rs::a_two_digit_hour_takes_precedence_over_cycling,
test:crates/gui/farhelm-gui/src/components/typeahead.rs::a_miss_keeps_the_prefix_until_the_pause_exceeds_one_second,
test:crates/gui/farhelm-gui/src/components/tests/select.rs::closed_typeahead_keeps_both_digits_before_the_next_frame,
test:crates/gui/farhelm-gui/src/components/tests/select.rs::opening_by_typeahead_reveals_the_match_and_escape_cancels,
test:crates/gui/farhelm-gui/src/components/tests/select.rs::typeahead_cycles_over_available_labels_only,
test:crates/gui/farhelm-gui/src/components/tests/select.rs::unmatched_typeahead_stays_put_until_the_pause

### R-N1BTB: An open submenu's parent stays highlighted

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::hovering_switches_submenus_and_preserves_the_expanded_parent_highlight

### R-G9FHQ: Keys typed early apply in order

Preserve key order. A live permission setting, or a `/clear` that would change permissions, needs a fresh Enter after
the whole highlighted choice and its warning appear (R-51AQN, R-QHC43). Manual Compact also waits for a fresh Enter
after the choice appears for this draft.

Apart from that Enter, none are dropped or reordered.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_requires_a_presented_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::permission_fast_arrow_and_held_enter_need_a_new_press,
review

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
- A prompt setting preview takes no focus. Opening its keyboard menu makes the same rows and explanations scrollable.
- The pointer-only file hover cannot be scrolled by anyone.
- The terminal scrolls vertically with Shift+PageUp/PageDown. When an ended program's full-screen frame is wider than
  the pane, Left and Right scroll it horizontally (R-7BF1B).

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::a_long_setting_menu_starts_at_the_reported_id,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_labelled_box_is_a_tab_stop_with_its_role_and_every_scroll_key_scrolls_it,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::the_keyboard_scrolls_entries_that_hold_no_control,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::the_keyboard_scrolls_the_panels_entries,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_smaller_pane_scrolls_the_final_frame_on_both_axes,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_notices_scroll_from_the_keyboard_as_soon_as_they_open, review

### R-A06TZ: A region with nothing focusable gets a tab stop

For prompt settings only the keyboard menu gets the named scroll stop when it has no enabled row.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::an_empty_setting_opens_an_explanation,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::tab_reaches_a_long_links_request_details,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_labelled_box_is_a_tab_stop_with_its_role_and_every_scroll_key_scrolls_it

### R-HHRNV: Button-only regions on macOS

A question is destructive if it offers a danger-tier answer. The default Tab order includes text fields, pop-ups, a
direct agent's prompt settings (R-QHC43) and all enabled answers to a destructive question, including Cancel. Once focus
is inside the approval region, Tab and Shift+Tab also reach its enabled buttons and waiting request headers with
Keyboard navigation off, except while a raised tunnel warning is open (R-EN4P4). Keyboard-only users reach other buttons
with the system's Keyboard navigation setting or Option-Tab. For Tab from chat to permission answers, see R-N40W8.

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::tab_skips_buttons_unless_every_control_is_reached_and_option_tab_reaches_them,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::restricted_tab_walks_the_card_and_waiting_headers_on_the_page,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::restricted_tab_wraps_over_a_dialog_and_keeps_paused_answers_inert,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_approval_shortcut_stops_at_the_tunnel_warning,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::tab_can_leave_delete_even_when_buttons_are_skipped
