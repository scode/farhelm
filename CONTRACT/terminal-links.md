+++
kind = "area"
scope = "Web links in terminals: click behavior choice, drag never opens, OSC 8 hover disclosure and mismatch warnings, clipboard (selection copy, OSC 52 write-only), last-drawn-grid acceptance"
+++

# Terminal links and the clipboard

What a session's terminal does with web links (who gets the click, the hover that discloses where a program's hyperlink
really goes, and when it warns) and with the clipboard (selection copy, a program's OSC 52 writes, paste, the drag-copy
notice). File links are the file-links part (its R-N67K8 also lists the marks that end a printed web address); the
remote-localhost tunnel hint and Cmd-click tunnels are the open-url-and-tunnels part.

## Summary

**Selection and the clipboard**

- R-D132T: Selecting text copies it to the system clipboard: a plain drag without mouse reporting, or Shift-drag
  (Option-drag on macOS) to force a local selection under mouse reporting.
- R-VW7J4: After the program exits, wheel, clicks and drags act on the terminal itself even if the program was reporting
  mouse input. While the terminal is not live (disconnected, or still catching up after a reconnect), the wheel does
  too, except under the unreachable card (R-WHJ9X).
- R-TASG4: Every completed selection re-copies, even one identical to the current clipboard.
- R-8NRAE: In a focused terminal, `Cmd+C` (macOS) or `Ctrl+Shift+C` (Linux) copies the local selection again. With
  nothing selected it leaves the clipboard alone. The key never reaches the program.
- R-FARNY: A program's OSC 52 write to the clipboard selection copies to the system clipboard; it is the only path for a
  selection an app under mouse reporting makes itself.
- R-SDDRG: Beyond R-FARNY, a program in an attached remote terminal may write the viewer's clipboard without a local
  gesture, even maliciously; no opt-out is required (accepted).
- R-376YQ: A primary-selection write leaves the system clipboard alone; an OSC 52 read is never answered with clipboard
  contents.
- R-BDRZG: Programs must not read the viewer's clipboard through Farhelm; a user-initiated paste delivers its content to
  the selected terminal but grants no program-initiated read.
- R-3FK26: Clipboard operations are best-effort and silent on failure, a deliberate named exception to R-0GZCQ.
- R-SPM3V: Farhelm assumes the system clipboard works: copies may be dropped while it is broken, hung or slow, and a
  paste the user starts on macOS may stall the window (accepted).
- R-4YZ96: Farhelm stays responsive during clipboard operations other than a paste the user starts on macOS.
- R-5W6NH: On Wayland, keys typed during a paste fetch—Enter to submit included—may arrive before the pasted text, and a
  text-field paste is dropped if the field is edited, its cursor moved, submitted into read-only or closed state, or
  left first. Of two text-field pastes still on their way only one lands, and it may be the earlier (accepted). A
  one-line field drops a copied value's trailing line ending, except that an external Wayland paste leaves a space.
  Fields whose validation needs the line break keep it (detail). A form's growing text box takes pasted Windows line
  endings and lone carriage returns as plain line breaks, except in agent-requested forms and for external Wayland
  pastes into a box already containing a carriage return. Text pasted into a directly integrated agent's message box
  that has not arrived when its session closes, its run or agent changes or Replace makes the box read-only (R-DEXZZ) is
  dropped too, and the app says so.

**The drag-copy notice**

- R-5QGED: When a plain drag goes to a program under mouse reporting and no OSC 52 write follows, a notice says the
  program handles selection itself (wording and suppression in detail).
- R-XZJZF: The notice sits three rows above the release pointer, else three rows below, else six pixels above, clamped
  in the window and centred horizontally on the pointer.
- R-CVZHA: The notice stays 30 seconds or until its × or the next mouse press in that terminal; dismissal keeps terminal
  focus and sends no input; the rest of it is pointer-transparent.

**Clicking web links**

- R-VSRPH: The **Terminal** settings choose whether PTY terminals' web links open in Farhelm without passing the click
  on (the default), open and pass it on, or only pass it on; the helm's choice applies live.
- R-MMYJW: A Mac activation click neither opens a link nor reaches the terminal program. Otherwise terminal http(s)
  links open on click without confirmation unless set to pass clicks on only (Mac loopback R-47Y29). A double- or
  triple-click opens the link at most once.
- R-8W33D: Beyond R-VSRPH, opening and passing the click on lets the program open the link again, and passing it on only
  opens nothing without mouse reporting.
- R-TDWGH: By default a primary press on a web link Farhelm would open is withheld, with its release and drag, from a
  mouse-reporting program; the forcing modifier still selects locally.
- R-FYYPX: A withheld link press dismisses the drag-copy notice and never raises it.
- R-AKPGS: File links, other buttons, the wheel and all other mouse gestures keep their behavior under the web-link
  withholding.
- R-4B7DD: Program-initiated URL forwarding and its host permissions are independent of the link click choice and
  unchanged by it.
- R-Y6G4A: Dragging across a terminal link never opens it, downloads a file or opens a saved file, even under mouse
  reporting; small pointer jitter still counts as a click.
- R-D1QPV: A click on a printed terminal link uses the last drawn grid at the press position, so grid or scrollback
  updates before the next draw can make it do nothing (accepted).

**Hovering web links**

- R-BTRYC: Hovering a web link underlines every visible stretch across its rows, skipping gaps, wide-wrap padding and
  concealed or hidden cells. Separate pieces on a lone row underline independently. Over budget (R-ZS6G6), only the
  hovered stretch underlines, with the full destination and the incomplete warning from every row.
- R-EFMN6: Hovering an OSC 8 hyperlink first shows its exact target in full, wrapped not shortened, with its host
  emphasized.
- R-7RPY1: The hover discloses the target only once presented on screen, fully visible and uncovered (re-arming if
  clipped or covered); a click (or a Cmd-click tunnel open) without that is refused with an explanation, which advises
  enlarging the window only when the hover did not fit inside it or could only be shown over the link (R-5V0FF).
- R-5V0FF: A hover too large to show beside the pointer is held back until the pointer moves to another cell, so a click
  on the link is refused.
- R-2VP7A: Plain printed URLs need no hover disclosure, because what is shown is what opens (apart from the Mac
  remote-localhost disclosure, R-47Y29, R-EAST9).

**Warnings about the link text**

- R-GVP2M: The hover warns when link text gives reason to doubt the target, one line per reason, in five fixed strings
  (list in detail).
- R-NR8DB: Under the reasons the hover shows the first differing address ("Text mentions:", "and N more") or else the
  visible text ("Link text:"), then the real target.
- R-1A5SK: When the text's address names another place, the differing middle of the target is marked as an inverted
  chip, except in listed cases (list in detail).
- R-4880G: An address in link text counts anywhere in it and is one of a defined set of URL, host and IP forms (list in
  detail).
- R-FGVP1: Email addresses, `@handles`, SCP-style git remotes, file names, version numbers and dotted code names do not
  count as addresses.
- R-S42ZX: Look-alike punctuation, compatibility forms and invisible characters are folded to recognize addresses; one
  that needed folding in its scheme or site, or has login details first, always warns.
- R-38NZE: Address comparison is strict apart from listed decorations and normalizations; a bare site name matches any
  target on its host; an address that does not parse warns.
- R-4F29C: Link text is read over every row the hyperlink continues on, with defined rules for continuations, identities
  and joined rows (list in detail).
- R-6P3VV: A row break a program made separates like a space when what follows has an address with no letter before it,
  else joins; a mismatch must hold in both readings to warn.
- R-CS2FZ: Every row of a hyperlink shows the same hover; a multi-row hyperlink shown in separate pieces on one row is
  incomplete if any piece mentions an address.
- R-ZS6G6: Link text over 128 rows or 8,192 UTF-16 units is incomplete from every row, and no text is shown.
- R-Z9B69: Concealed cells and hidden text (contrast below 1.35:1 as drawn) break a printed URL, which ends where
  readable text does.
- R-0E2HJ: Concealed and hidden text are left out of a hyperlink's visible text, hover, click area and underline, yet
  the hyperlink still owns those cells.
- R-V3QEA: Concealed or hidden ink of the hyperlink's target on its rows makes the hover warn that text is hard to see
  and makes split rows incomplete; a row that shows none of the hyperlink ends its text and does not count.
- R-7ED6A: The warning is judged when the hover starts and again whenever visible or hidden text changes on any row of
  the hyperlink within the label budget (R-ZS6G6) while the pointer rests. The destination display stays authoritative.
- R-6KVKF: The warning is an aid, not a guarantee: it catches common disguises only and will sometimes miss one or warn
  about an honest link, and reports of further ones aren't wanted, because the always-shown real host is what counts
  (accepted; known misses in detail).

## Rules

### R-D132T: Selection copies

Shift (Option on macOS) is the modifier xterm itself uses to win a selection back from an app that has grabbed the
mouse.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_drag_selects_and_copies_and_a_click_does_not,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::under_mouse_reporting_only_the_forcing_modifier_selects

### R-VW7J4: When the mouse is the terminal's

A terminal that is not live keeps showing its last screen, and no program hears its input. That covers reconnecting,
catching up, a stalled or refused attachment and a stream that stopped on an error. The wheel scrolls the history that
screen can show and sends nothing. A terminal under the unreachable card stays inert (R-WHJ9X).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_plain_drag_and_pointer_motion_stay_local_after_exit,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_wheel_scrolls_a_disconnected_terminal_whose_program_took_it

### R-TASG4: Every selection re-copies

enforced_by: test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_drag_selects_and_copies_and_a_click_does_not

### R-8NRAE: The terminal copy key

The key lets the user copy an existing selection after another app replaces the clipboard. Like Paste, terminal Copy
stays out of Keyboard shortcuts (R-8SP9C).

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::terminal_copy_leaves_interrupt_to_the_program,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::linux_copy_stays_local_with_or_without_a_selection,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::select_all_and_copy_copy_the_whole_terminal

### R-FARNY: OSC 52 writes copy

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_programs_clipboard_write_reaches_the_clipboard,
test:crates/farhelm-terminal-emulator/tests/side_effects.rs::clipboard_writes_name_their_target

### R-SDDRG: Remote clipboard writes are allowed

This is an explicitly allowed, bounded effect across the remote-host boundary, including when a malicious program
replaces the clipboard. Clipboard writes stay best-effort (R-3FK26); an opt-out control is not a current requirement.

enforced_by: review

### R-376YQ: Primary selection and OSC 52 reads

The read side is R-BDRZG's rule applied to OSC 52.

enforced_by: test:crates/gui/farhelm-grid-model/tests/model.rs::clipboard_parts_are_atomic_and_primary_is_ignored,
test:crates/farhelm-terminal-emulator/tests/queries.rs::color_and_clipboard_queries

### R-BDRZG: No clipboard reads by programs

A user-initiated paste is intentional delivery of the pasted content to the selected terminal, not permission for
program-initiated clipboard reads.

enforced_by: test:crates/farhelm-terminal-emulator/tests/queries.rs::color_and_clipboard_queries,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_paste_sends_the_clipboards_text_as_a_paste

### R-3FK26: Clipboard failures are silent

This is a deliberate, named exception to the rule that every failed operation surfaces an error, not a lapse in it.

Why: the operating system's clipboard behavior is outside this system's control.

enforced_by: review

### R-SPM3V: The system clipboard is assumed to work

A paste the user starts on macOS may stall the window while the system clipboard supplies its contents.

enforced_by: review

### R-4YZ96: Responsive during clipboard operations

enforced_by: review

### R-5W6NH: Wayland paste ordering

A paste into a text field is dropped if the user types in the field, moves its cursor, leaves it, or presses Enter to
submit the form (submitting the prior text and making the field read-only or closing it) before the text arrives. If the
user pastes again before the text arrives, only one of the two lands, and it may be the earlier one, with the clipboard
as it stood then: the text input library's own paste, which every text field uses for another program's text, keeps
whichever read answers first. This keeps the window responsive while a slow Wayland clipboard owner answers (R-4YZ96).

A one-line text field leaves out the line end a value was copied with. Accepted gap: on Wayland, text copied in another
program still arrives with a space in its place, which can make a pasted password or address wrong. A form's text box
that grows with its text (a first message, a template's prompt, those in Settings and the feedback form) takes pasted
Windows line endings, and lone carriage returns, as plain line breaks. Those in a value the box was loaded with stay
(R-GG4C8), and on Wayland, text copied in another program keeps its own in a box that already holds one. Fields whose
check must see a line break keep them (Rename, R-EGXWB; a recipe's label, R-CC888), and so do a directly integrated
agent's message box and the text box of a form the agent asks the user to fill in (R-YC4WY).

Text pasted into a directly integrated agent's message box that has not arrived when the agent ends, fails to start or
loses its session, or when Replace makes the box read-only (R-DEXZZ), does not go into the draft. The same goes for a
change of run or agent even if the app never saw the previous run exit. A note beside the box or the line that replaced
it says that the text was not added, even if editing is already available again. Keep any attachment refusal visible too
(R-1S9PD). Show no note for a text paste the user starts while Replace holds the box read-only, one dropped while the
box was still editable or a failed clipboard read (R-3FK26). When the user pastes again while an earlier paste is still
on its way, the earlier one may get none either (accepted). The app does not change the clipboard for this.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_paste_the_closing_agent_cuts_off_stays_out_of_the_draft_and_says_so,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::replace_cuts_off_a_pending_text_paste,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_new_run_cuts_off_a_paste_even_without_an_exit,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_replaced_chat_leaves_the_recording_and_paste_out_of_the_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::text_that_arrives_before_the_closing_is_drawn_stays_out_too,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_paste_the_closing_agent_did_not_cut_off_gets_no_note,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_paste_into_a_closed_editor_still_on_screen_gets_the_note,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_unavailable_card_does_not_take_the_note_away,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_read_still_waiting_in_the_editor_does_not_reach_the_next_run,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_note_about_a_late_paste_stands_beside_an_attachment_refusal,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_note_about_a_late_paste_goes_when_the_editor_is_back,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_growing_box_takes_pasted_carriage_returns_as_line_breaks,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_one_line_field_leaves_out_the_line_end_a_value_was_copied_with,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::carriage_returns_from_another_programs_clipboard_become_line_breaks_too,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::undo_brings_a_stored_carriage_return_back,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::the_field_that_keeps_line_breaks_keeps_carriage_returns,
review

### R-5QGED: The drag-copy notice

The notice says the program handles selection itself: use its own copy command, or hold the forcing modifier while
dragging. It appears on every such drag, with the exceptions below. For a Codex session's agent terminal it names
Codex's own copy key instead. It is guidance about the program, not a report of a clipboard failure. Any completed OSC
52 write to the clipboard or primary selection suppresses it during the grace window, and so does a press in that
terminal or the terminal ceasing to take input. A key press doesn't, the copy key included, nor does a click elsewhere
in Farhelm: as an exception to R-8E0C9, whether the user has moved on is judged from the end of the grace window. The
notice is dropped, not delayed, when at that moment a dialog or menu holds the keyboard, that terminal's link
destination display is open, or that terminal is not on screen.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_plain_drag_under_mouse_reporting_raises_the_notice_after_the_grace_window,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::no_notice_after_a_forced_drag_a_click_or_a_drag_without_mouse_reporting,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_program_clipboard_write_in_the_grace_window_suppresses_the_notice,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_codex_sessions_notice_names_codexs_own_copy_key,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_key_in_the_grace_window_leaves_the_notice_and_a_press_in_the_terminal_drops_it,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_on_the_message_line_ends_the_drag_hint,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::no_notice_once_the_terminal_takes_no_input,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_notice_is_dropped_when_a_dialog_is_open_as_the_grace_window_ends,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::no_notice_opens_while_a_link_destination_display_is_open,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_drag_notice_due_while_its_tab_is_hidden_never_opens

### R-XZJZF: Where the notice sits

Its bottom edge sits three terminal rows above the release pointer when it fits inside the terminal's pane and the
window. Otherwise its top edge sits three rows below; if neither fits, it falls back to six pixels above, clamped inside
the window.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_notice_sits_three_rows_from_the_release_with_its_fallbacks,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_drawn_notice_sits_three_terminal_rows_from_its_release

### R-CVZHA: How long the notice stays

enforced_by: test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_notice_goes_after_thirty_seconds,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_notices_x_puts_it_away_keeping_focus_and_sending_nothing,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_next_press_in_the_terminal_puts_the_notice_away,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_press_on_the_notice_reaches_the_terminal_and_puts_it_away,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_on_the_message_line_ends_the_drag_hint

### R-VSRPH: The web link choice

The two choices that pass the click on explain the risk of a second browser tab and that a program without mouse
reporting cannot act on a click. The choice takes effect in every mounted terminal immediately. The three choices share
one keyboard radio group in the **Web links** card.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_terminal_section_offers_the_link_choices_with_their_risks,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_link_choice_saves_only_its_preference_field_and_follows_the_helm,
test:crates/gui/farhelm-gui/src/settings/tests.rs::an_unset_or_unknown_link_choice_reads_as_intercept

### R-MMYJW: Web links open on click

The click that brings a Mac window forward goes to neither the browser nor the program (R-RXA7R).

No confirmation or prompt. Only the first click of a double- or triple-click can open the link. The later ones open
nothing and, as an exception to R-7RPY1 and R-47Y29 (R-SZ05K), get no explanation, except that a link still held back
after a refusal is refused again.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_double_click_on_a_web_link_opens_it_once,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_repeated_click_on_a_hyperlink_opens_nothing_and_says_nothing,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_double_click_on_a_remote_localhost_link_opens_it_once,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_repeated_click_never_opens_a_link_that_was_just_refused,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_click_whose_destination_is_not_fully_visible_is_refused,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_printed_web_address_hovers_and_opens_on_a_click,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_link_choice_decides_who_gets_a_click_on_a_link

### R-8W33D: The other link choices

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_link_choice_decides_who_gets_a_click_on_a_link

### R-TDWGH: Withholding the press from the program

Why: so programs that open links themselves cannot open a second browser tab from the same click.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_link_choice_decides_who_gets_a_click_on_a_link, review

### R-FYYPX: A withheld press and the notice

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_withheld_press_on_a_web_link_never_raises_the_notice

### R-AKPGS: Only the primary press on a web link is withheld

enforced_by: review

### R-4B7DD: URL forwarding is separate

enforced_by: review

### R-Y6G4A: Dragging never opens

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_drag_across_a_program_hyperlink_copies_and_opens_nothing,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_printed_web_address_hovers_and_opens_on_a_click,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_switch_cancels_a_terminal_link_press, review

### R-D1QPV: A click uses the last drawn grid

Accepted by the maintainer.

enforced_by: review

### R-BTRYC: Which stretches underline

For a program's hyperlink the same rows and pieces count for the underline as for the warning (R-CS2FZ, R-0E2HJ). When
the text is too long to check, the short underline says only which piece the pointer is on.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_wrapped_hyperlink_underlines_every_visible_stretch,
test:crates/gui/farhelm-gui/src/terminal/tests.rs::a_hyperlink_that_begins_in_history_underlines_only_visible_rows,
test:crates/gui/farhelm-gui/src/terminal/tests.rs::an_over_budget_hyperlink_underlines_only_the_hovered_stretch, review

### R-EFMN6: The hover shows the exact target

A hyperlink a program emits (OSC 8) can underline text that differs from where it goes, so the target comes first,
however long it is.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_program_hyperlink_shows_its_destination_and_opens_on_a_click,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_long_destination_is_shown_in_full_and_a_click_opens_it,
test:crates/gui/farhelm-grid-model/tests/links.rs::the_hover_discloses_a_long_destination_in_full

### R-7RPY1: The hover is the whole safeguard

Presented means that the window has had a chance to show the hover: a press made while it has only been drawn early, so
that a key (the modifier of a Cmd-click, say) could be handled, does not count, even if the hover reaches the screen
before the button comes up. Fully visible means inside the window and not covered by another Farhelm surface such as an
approval card or a tunnel-error notice. The hover must have been presented like that: a hover drawn clipped or covered
starts the wait again, so once it is back in full view a click counts only after a frame showing it whole has been
presented. All of it is judged at the press.

The explanation advises enlarging the window only when the hover did not fit inside it or could only be shown over the
link itself (R-5V0FF), a repeat click while the link is held back for that included. Otherwise, a click on a hover that
was covered, had yet to be presented or was not open gets an explanation that says to move the pointer and hover again.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_program_hyperlink_needs_its_panel_shown_before_the_press,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_click_whose_destination_is_not_fully_visible_is_refused,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_real_approval_card_covering_the_link_panel_refuses_the_click,
test:crates/gui/farhelm-gui/src/terminal/disclosure/tests.rs::a_display_reaching_past_the_content_area_is_not_fully_visible,
test:crates/gui/farhelm-gui/src/terminal/disclosure/tests.rs::a_panel_first_shown_hidden_waits_for_a_clear_frame,
test:crates/gui/farhelm-gui/src/terminal/disclosure/tests.rs::a_panel_hidden_for_one_frame_waits_again,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_panel_shown_only_under_an_approval_card_admits_no_click_until_it_is_shown_clear,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_window_too_small_for_the_whole_destination_refuses_the_click,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_link_that_replaces_an_oversized_one_is_not_blamed_on_the_window,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_click_after_escape_put_the_display_away_says_to_hover_again,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_sequence_pill_over_a_link_display_refuses_the_click,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_tunnel_at_the_printed_byte_limit_needs_the_whole_encoded_display,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_after_escape_put_the_display_away_says_to_hover_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_hold_begun_by_a_card_over_a_dismissed_display_does_not_blame_the_window,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_display_that_opened_late_over_the_pointer_does_not_blame_the_window,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_sequence_pill_over_a_remote_loopback_display_refuses_the_click,
review,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_of_any_size_pushed_back_from_an_edge_ends_inside_at_every_scale

### R-5V0FF: An oversized hover is held back

Such a hover is one the window could only show over the link itself.

enforced_by: review

### R-2VP7A: Printed URLs need no disclosure

Even a fully visible printed address stays closed when the click brings a Mac window forward (R-RXA7R).

In the Mac app, a printed loopback address in a remote session does get one, whether or not it can be tunneled: what is
shown opens on this Mac, not on the host that printed it. That disclosure is in the open-url-and-tunnels part (R-47Y29,
R-EAST9).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_printed_web_address_hovers_and_opens_on_a_click

### R-GVP2M: The five warning reasons

The reasons are: "The link text mentions an address that differs from where it goes"; "The address in the link text uses
look-alike or invisible characters"; "The address in the link text puts login details before the real site"; "The whole
link text couldn't be checked"; "Part of the link text is hard to see".

enforced_by: test:crates/gui/farhelm-grid-model/tests/links.rs::each_address_reason_reaches_the_hover,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_lookalike_hyperlink_shows_the_warning

### R-NR8DB: What the warning quotes

"and N more" appears when other addresses in the text differ too. The visible text is marked partial when it couldn't be
checked whole.

enforced_by: test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::every_address_is_judged_and_counted, review

### R-1A5SK: Marking where the target differs

The marked stretch is what differs as the URL parser reads it: the one stretch of the target left once the two drop the
longest beginning and then the longest ending they share. Nothing is marked when that stretch is empty, when the address
doesn't parse, or when the address uses look-alike or invisible characters or puts login details first; that address is
shown escaped like all link text.

enforced_by:
test:crates/gui/farhelm-grid-model/src/link_disclosure.rs::the_difference_is_the_targets_middle_between_a_common_prefix_and_suffix,
test:crates/gui/farhelm-grid-model/tests/links.rs::only_a_plain_mismatch_marks_where_the_destination_differs

### R-4880G: What counts as an address

An address counts in prose, Markdown, brackets or quotes, after a list marker or a ticket number, or glued to
punctuation. An address is: a URL with a scheme (including the spellings browsers accept, such as `https:github.com` and
`//intranet/`); a `www.` name; a dotted host whose ending is a common site ending (`.com`, `.org`, `.io`, most
two-letter country endings and a few others) or looks like one with a non-ASCII letter; a dotted host with any real
ending followed by a path; an IPv4 address or `localhost` followed by a path or port; a bracketed IPv6 address; or a
host after login details and an `@`. The full list of common endings is the code's.

enforced_by:
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::example_labels_mention_exactly_these_addresses,
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::recognition_edges_hold

### R-FGVP1: What does not count

Handles are `@name`; an SCP-style git remote is `git@github.com:org/repo.git`. These claim nothing.

enforced_by:
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::example_labels_mention_exactly_these_addresses, review

### R-S42ZX: Folding disguised addresses

Compatibility forms include fullwidth letters.

enforced_by: test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::disguised_addresses_still_warn,
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::invisible_characters_inside_an_address_still_warn,
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::an_at_address_reads_its_host_after_the_at

### R-38NZE: Comparing an address with the target

Trailing sentence punctuation, closing quotes, emoji and Markdown emphasis after an address are decoration. Otherwise
the comparison is strict: http against https, an added `www.`, an extra query or fragment, a differently escaped
character and a shortened address all differ, and only the URL parser's own normalization, one trailing slash, the case
of percent-escapes and an empty `?` or `#` are ignored. A bare site name with no path (`github.com`) matches any target
on that host.

enforced_by: test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::example_labels_get_these_verdicts,
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::equivalent_address_spellings_stay_quiet,
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::trailing_url_punctuation_is_not_decoration

### R-4F29C: Reading link text across rows

The text stops at a change of hyperlink identity. Two anonymous pieces (no explicit id) with exactly the same target
count as one when they touch on a row or meet edge to edge across rows. A piece that inherited an earlier piece's
identity need not pass it on across a break that fails both tests, even if the program kept the link open there. Edge to
edge means the link reaches the last text column and resumes at column zero, whether the terminal wrapped it or the
program moved the cursor itself.

Away from the edge, a restart at column zero can be the start of a separate line. Only an indented restart can continue
the anonymous link in that case, when the pieces look like a word wrapped by the program. The first piece must end the
non-space text on its row and the next must start the non-space text on the next row, with only spaces before it. No
unseen ink may intervene. The leading token of the next piece must be wider in terminal columns than the space left on
the first row after allowing four columns for a right margin. Short links stacked with room to spare stay separate, even
when their destinations match. Only edge-to-edge pieces join unconditionally in the warning's reading. Indented
continuations follow R-6P3VV. Both count towards the same budget (R-ZS6G6).

enforced_by:
test:crates/gui/farhelm-grid-model/tests/links.rs::labels_over_several_rows_join_and_separate_at_their_seams,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_hyperlink_that_fills_its_row_joins_the_next_row_without_a_wrap,
test:crates/gui/farhelm-grid-model/tests/links.rs::osc_precedence_and_generated_continuation_identity,
test:crates/gui/farhelm-grid-model/tests/links.rs::codex_six_row_bulleted_url,
test:crates/gui/farhelm-grid-model/tests/links.rs::short_stacked_links_do_not_inherit_identity_from_their_destination

### R-6P3VV: Row breaks a program made

The break separates when the text that follows it, up to the next such break, has an address with no letter before it,
so a host or path a program broke over rows is judged whole; the hover shows a separating break as a space. Text that
mismatches read that way is read again with every such break joined, and warns only when both readings mismatch.

enforced_by:
test:crates/gui/farhelm-grid-model/src/link_claims/tests.rs::separating_seams_cut_tokens_and_joining_seams_do_not,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_seam_is_soft_only_where_the_hyperlink_itself_wraps

### R-CS2FZ: Rows and pieces

When a row shows the hyperlink in more than one separate piece, the pieces can't be put back together. A hyperlink on a
single row whose pieces are separate is several links, each judged alone.

enforced_by:
test:crates/gui/farhelm-grid-model/tests/links.rs::a_row_with_several_stretches_makes_a_multi_row_label_incomplete,
test:crates/gui/farhelm-grid-model/tests/links.rs::stretches_of_a_one_row_label_are_judged_on_their_own,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_two_row_lookalike_hyperlink_warns_on_both_rows_and_still_opens

### R-ZS6G6: Text too long to check

enforced_by:
test:crates/gui/farhelm-grid-model/tests/links.rs::an_explicit_label_over_the_row_budget_is_incomplete_from_every_row,
test:crates/gui/farhelm-grid-model/tests/links.rs::an_explicit_label_over_the_text_budget_is_incomplete_from_every_row

### R-Z9B69: Concealed and hidden text break printed URLs

Text is hidden when it has a character other than whitespace, a format character or a combining mark, and its color
contrasts with its background at less than 1.35:1, judged as Farhelm draws it (after reverse video, bold, dim and the
program's own color changes).

enforced_by: test:crates/gui/farhelm-grid-model/tests/links.rs::a_printed_link_ends_before_a_concealed_suffix,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_printed_link_ends_before_hidden_text,
test:crates/gui/farhelm-grid-model/src/colors.rs::unseen_is_concealed_or_low_contrast_with_something_to_draw

### R-0E2HJ: Concealed and hidden text in a hyperlink

Such text also breaks the link text there in every reading. Because the program hyperlink still owns those cells, a
printed URL or file path cannot take its place there.

enforced_by:
test:crates/gui/farhelm-grid-model/tests/links.rs::a_concealed_gap_splits_the_hit_ranges_of_an_explicit_program_link,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_concealed_program_link_over_a_printed_address_has_no_fallback_link,
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_concealed_program_link_keeps_ownership_over_a_printed_path

### R-V3QEA: Hidden text makes the hover warn

This applies to concealed or hidden text with something to draw and the hyperlink's target, on a row of its text. A row
that shows none of the hyperlink ends its text and does not count.

enforced_by: test:crates/gui/farhelm-grid-model/tests/links.rs::a_hidden_suffix_leaves_the_label_and_warns_hidden,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_hidden_middle_piece_warns_from_either_visible_piece,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_concealed_only_row_breaks_a_program_link_label

### R-7ED6A: When the warning is judged

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_sibling_row_rewrite_refreshes_the_hover_and_invalidates_a_press,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_run_turning_hidden_on_the_hovered_row_changes_the_link,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_hyperlink_relabelled_under_the_pointer_is_judged_again

### R-6KVKF: Known misses of the warning

Accepted: the warning catches common disguises only and will sometimes miss one or warn about an honest link. Reports of
further ones aren't wanted, because the real host, always shown on hover, is what counts. Known cases, not a complete
list: unlinked text around the hyperlink is outside the comparison; a program that chooses its own line breaks or uses
separate hyperlinks can still split an address into pieces none of which looks like one; a host continued after a break
(`https://github.com` above `.evil.test/`) that joins into the target is quiet only when the pieces form one hyperlink
(R-4F29C). With separate anonymous links too short to wrap, the first address still warns. A row that is entirely hidden
ends the text without counting as hidden; two hyperlinks to one target on a row share hidden text; an invisible
character before an address whose visible text is the target itself is not a disguise; site names on endings left off
the common list (docs.rs) count only with a path; a `_` glued before a host (`secure_paypal.com/login`) hides it; a git
remote such as `git@host:path` claims the rest of its word, so an address glued after it is not seen; `www.` followed by
a single name with an ending off the list (`www.intranet/x`) is not an address; a change to the link that is undone
between a press and its release is not noticed. The ordinary display, which always names the real host, is what remains.

enforced_by: review
