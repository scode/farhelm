# Session terminal: internals

Rules for changing the session terminal: protocol-fault restarts, the tab strip's reveal and overflow, link hovers,
displays and clicks, file copy, what the terminal carries across a UI-session reset, and tab restoration.

## Summary

**Tab strip**

- R-3DZ3C: The terminal tab strip keeps its own reveal rather than relying on the focus coordinator's scroll-into-view,
  as virtualized lists do.
- R-YW245: The strip reveals a newly focused strip control once, and the chosen tab once per choice change, through one
  armed request, so a later wheel turn is never pulled back (the close chord's reveal of the shown tab's close button
  aside, R-453WA).
- R-RKQ2A: When focus reaches a strip control in the same frame as a tab choice, the focused control wins and the
  choice's reveal is dropped.
- R-N15NX: A change of the strip's layout reveals the focused control and the chosen tab again.
- R-0MFXQ: Whether the strip pins its main tab and New terminal is decided from widths as last laid out that do not
  depend on that decision, so a width change settles within a frame.
- R-Q3KK7: The strip's overflow controls show only while the shell tabs are wider than their room without the controls,
  and showing them must not change that answer.
- R-4NQ05: The overflow decision settles without oscillating: when the tab box's width cap came from other widths it
  draws once more before deciding, and it keeps a pixel of hysteresis against rounding.
- R-SHDSF: Which overflow controls show (the all-tabs button alone in a tight strip) is a width tier decided, like the
  pinning in R-0MFXQ, from widths as last laid out that do not depend on the decision.
- R-S44Q5: The strip's edge fades and scroll buttons never animate, and no fade covers the focused control; a scroll
  button jumps by a step.
- R-QX4GS: A step that disables the focused scroll button moves focus to the other scroll button.
- R-CVYYR: The all-tabs list is a menu layer (Tab and the arrows stay inside, Escape returns focus as R-DK175 says)
  whose rows are buttons, pressed when their tab is shown, each with a close button beside it: a group, never a control
  inside a control.

**Across a reset, and tab restoration**

- R-NQFDG: The last chosen shell tab per session survives a reset and is restored only if the new terminal set builds
  that tab within the attach cap; choosing Agent clears it, and an absent or unattached tab keeps it.
- R-Z88Y9: Restoring a remembered shell tab falls back to the main terminal on a marked `tab_unavailable` refusal or
  `tab_closed` before a successful attachment; the shell stays listed until the roster changes, the remembered choice
  survives, and an explicit choice ends restoration.
- R-6YTCT: The UI session owns ordinary uploads. They run even after the user leaves the terminal or chat (R-DYVZK). A
  reset abandons the request of an upload it cut off, and nothing retries it. A dictated recording's upload is abandoned
  the same way, but its holder keeps the recording and no interruption notice is left (R-MC1DX). Shown attachment
  failures, uploaded paths that were shown rather than typed, and pending upload interruptions survive the reset and go
  to the restored terminal; interruptions with no terminal to take them become window notices, so the user sees each
  once (conditions in detail). A direct agent's surface takes them as a terminal does. A new agent gets no pending
  paste, upload or recording from its predecessor except ordinary uploads for a draft kept between chats. Shell tabs are
  unaffected.
- R-P79B4: While a remembered tab being restored is still attaching or automatically reconnecting, carried upload
  notices wait and go to the terminal finally shown; leaving before restoration settles promotes interrupted uploads to
  window notices.

**Link hovers and clicks**

- R-VM954: A copy is decided from the bytes and the resolved path's extension: a listed raster extension must carry its
  signature and becomes an image on macOS only, anything else must be UTF-8 without NUL and becomes text; nothing is
  sniffed or decoded.
- R-C4J7T: The file display shows a Nerd Font file-type icon and the name, then host:directory, without shortening
  either.
- R-04JD0: Every remote fragment in the file display goes through the host-text element: escaped, direction-isolated,
  format characters visible.
- R-7V1TS: A file hover is the link under the pointer: the same link on a redraw keeps its host check, a changed link is
  a new hover and checks again, and leaving or a history reset abandons the check. A joined path the host can't find or
  read gives way to the row's own path (R-1TGWM).
- R-HS80C: Only a `Ready` host check enables a file link's underline, pointing hand and click; it and a `TooLarge` one
  open its display; pending checks, other refusals and errors stay silent.
- R-PZMVY: A file click needs a presented, fully visible, uncovered display at press (re-arming if clipped or covered,
  R-E8249) and the same display and ready check at release, with the link found again from the live text; a new check
  never inherits an earlier press.
- R-KA8SW: Web links show their underline and pointing hand immediately, without a host check.
- R-HVC9C: `TerminalView::underlined_rows` gives every nonempty visible range of the hovered web link on each shown
  non-notice row, excluding wide-wrap padding. The view refreshes on changes to any row of the link, including history.
- R-H88KA: A file click reopens the disclosed canonical path independently.
- R-E8249: When a clickable link has a display (OSC 8 hyperlink, a qualifying chat web label's destination, remote
  loopback disclosure, or file disclosure), a click is blocked before any open or transfer unless the display lies
  inside the content area, is uncovered by any other Farhelm surface (a surface that blocks the pointer, or the sequence
  pill, the launch pill or a tooltip, R-PKRA3), and has been presented on screen in a frame where both held (R-TS3VJ;
  painting clipped or covered re-arms the wait).
- R-5MHWF: Cover checks use the display panel's hitbox in the rendered frame, captured at mouse down before popovers
  close; a cover found at press still refuses the release, and a press that ends an armed quick-launch sequence still
  finds the sequence pill it hides (details in detail).
- R-ESYF1: A link press must hit the same cell in the current grid and its last paint; updates that change the grid or
  viewport withdraw the paint record, hover alone does not.
- R-DVRZ1: A terminal link click requires one undisturbed primary press and release on the same link, the first of a
  click series; any other mouse press or non-left release anywhere in the window, hiding the tab, or leaving its session
  while its terminals stay parked, cancels pending link presses, a press held over the attachment messages (R-QGTVP),
  selection drags in progress and drag-notice tracking without disturbing PTY mouse reporting. Text the press itself
  selected (a double-click, triple-click or Shift-click) is still copied. A quick Option-click (Alt-click) on a link
  Farhelm would act on goes to the link and doesn't move the program's cursor.
- R-MAM83: A visible continuation of a wrapped web link resolves to the whole address.
- R-X7G70: Closing a terminal abandons its file check and cancels its contents copy, which a notice reports (R-NY7J3).
  An unfinished save goes on until it ends or is cancelled, and reports as R-9XT34 says.

**Link displays**

- R-MFT3Y: The link display shows the full parsed target a click opens, wrapped and never shortened; only the label and
  address a warning quotes are shortened.
- R-H10EB: The mark is drawn through `host_text::marked` and dropped rather than misplaced if the presentation ever
  differs from the raw target.
- R-M0ZGB: The mark is an inverted chip (`on_fill` ground, `danger_bg` text), held above 4.5:1 contrast in both palettes
  by tests.

**Tunnels across a session switch**

- R-G4KWT: A session's undismissed tunnel action failures are kept per UI session and full session reference, outside
  its views, until dismissed or the next open or close; its live tunnel state is shared by its views and outlives them
  only while an open or close is in flight; a reset drops both.

## Rules

### R-3DZ3C: The tab strip keeps its own reveal

The session view's terminal tab strip (`set.rs`) keeps its own reveal rather than relying on the focus coordinator's
scroll-into-view, as virtualized lists do.

enforced_by: test:set/tests.rs::a_tab_keyboard_focus_reaches_is_scrolled_into_view

### R-YW245: Each reveal is spent once

The strip scrolls into view a focused tab, close button or New terminal (or, in a strip too narrow to pin it, the main
tab) once per control focus reaches, and the chosen tab once each time the choice changes. This goes through one request
that the choice arms and the strip's next draw spends, so a later wheel turn is never pulled back.

enforced_by: test:set/tests.rs::a_close_fallback_is_scrolled_into_view_and_the_wheel_is_not_pulled_back,
test:set/tests.rs::a_tab_new_terminal_opens_is_scrolled_into_view

### R-RKQ2A: Focus wins over a choice in the same frame

enforced_by: review

### R-N15NX: A layout change reveals again

enforced_by: review

### R-0MFXQ: Pinning is decided from widths that do not depend on it

Whether the strip pins its main tab and New terminal is decided from its own and its main tab's widths as last laid out,
neither of which depends on that decision, so a change of width settles within a frame.

enforced_by: test:set/tests.rs::the_strip_pins_its_ends_only_with_room_for_a_control_of_shell_tabs

### R-Q3KK7: Overflow controls show only while the tabs overflow

The strip's overflow controls (edge fades, scroll buttons, the all-tabs list) show only while the shell tabs are wider
than the room they would have without the controls, and showing them must not change that answer.

Why: Beside a tunnel pill the top row shares a short row in proportion to content widths, so controls that only added to
the strip's content would widen it, could make the tabs fit, and would then come and go on alternate frames.

enforced_by: test:set/tests.rs::overflow_controls_show_only_while_the_shell_tabs_overflow,
test:set/tests.rs::a_tab_that_makes_the_strip_overflow_stays_whole_beside_the_controls,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::overflow_controls_settle_beside_a_pill_at_every_width

### R-4NQ05: The overflow decision settles

The cap is the width limit on the shell tabs' box while the controls show (`max_w` in `set.rs`). The decision reads both
widths as the strip is laid out.

enforced_by: test:set/tests.rs::a_strip_widening_into_room_for_the_controls_shows_them_unprompted

### R-SHDSF: Which overflow controls show is a width tier

enforced_by: test:set/tests.rs::a_tight_strip_drops_the_scroll_buttons_before_the_all_tabs_button

### R-S44Q5: Fades and scroll steps do not animate

Neither goes through `components::transition`; the fades follow the scroll position as laid out.

enforced_by: test:set/tests.rs::an_edge_fade_leaves_out_only_the_control_focus_is_on,
test:set/tests.rs::the_scroll_buttons_step_the_tabs_and_stop_at_each_end

### R-QX4GS: A disabled scroll button hands focus to the other

Why: The focus coordinator's recovery would otherwise put focus on the terminal.

enforced_by: test:set/tests.rs::a_scroll_button_reaching_its_end_hands_focus_to_the_other

### R-CVYYR: The all-tabs list is a group of buttons in a menu layer

The all-tabs list is a menu layer (`layers::panel`: Tab and the arrows stay inside, and focus returns to where it was
before the list opened, the button only if it held focus then; R-DK175). Each row is drawn as a menu item but is a
button reporting itself pressed when its tab is shown, with its close button beside it, never a control inside a
control: the list is a group, since a menu could not hold the close buttons.

enforced_by: test:set/tests.rs::the_all_tabs_list_lists_every_tab_and_shows_the_one_chosen,
test:set/tests.rs::escape_closes_the_all_tabs_list_with_focus_back_on_its_button, review

### R-NQFDG: The remembered shell tab

Beyond R-TQH4R (the app remembers the last terminal chosen in each session across a reset): the choice lives in the
app's `ShownTerminals` global (`set.rs`). A new terminal set restores it only if it builds a terminal for that tab
within the attach cap. Choosing Agent clears the entry, and so does Open session on a kept recording's notice (R-3J7J9),
since the recording's bar is on the main tab. An absent or unattached tab keeps its entry, because a short snapshot can
omit a tab that is still open. Tab IDs are never reused, so an old entry cannot select a different tab.

enforced_by: test:set/tests.rs::reopening_a_session_focuses_the_remembered_tab_until_agent_is_chosen,
test:set/tests.rs::a_missing_tab_falls_back_to_agent_without_erasing_the_choice, review

### R-Z88Y9: Restoring a remembered shell tab falls back to the main terminal

When restoring a remembered shell tab, the desktop falls back to the main terminal on that marked (`tab_unavailable`)
refusal or `tab_closed` before a successful attachment. The shell remains listed until the roster changes, and the
remembered choice survives the fallback. An explicit choice ends restoration.

enforced_by: test:set/tests.rs::a_closed_remembered_tab_routes_the_upload_notice_to_main,
test:set/tests.rs::a_remembered_shell_tab_falls_back_after_a_retry_is_refused,
test:set/tests.rs::dismissing_an_unopened_tab_keeps_the_shell_hidden_by_a_fallback

### R-6YTCT: Carried attachment messages and upload interruptions

Uploads are kept by the session's full key (R-B37QE) and its tab, so two hosts' sessions with the same ID never share
any. A terminal or chat made again for the same key finds the uploads still running, in their order. A dictated
recording leaves the queue with its view and stays with its holder (R-37E83). On a session switch, a file waiting behind
that recording then starts. Quit starts nothing (R-W5BYY).

An ordinary upload for a replaced agent still finishes on the host. Show its path with Copy instead of inserting it for
the new agent, even if the session went through a recovery card. Only the kept draft's ordinary uploads between chats
still make chips (R-1S9PD). An old history slot can never put a chip in a new draft that happens to use that slot. Drop
pending pastes (R-5W6NH) and keep the recording on its bar for a new Send (R-27FD6). The session's shell tabs keep their
own uploads.

A reset abandons the request of an upload it cut off, and nothing retries it. A dictated recording's upload is abandoned
the same way, but its holder (R-37E83) keeps the recording, and no interruption notice is left (R-MC1DX). The terminal's
shown attachment failures, uploaded paths that were shown rather than typed (with what their Copy buttons need), and
pending upload interruptions survive a reset in `Carried` (`attachments.rs`). Shown failures and untyped paths also wait
there when the user leaves and the queue has drained. For a session that stays open, the new terminal set gives them to
its shown terminal once it knows which tab to restore. The notice center gets the interruptions when the selection moves
on, or when a connected pane settles without a terminal set or on the recovery card in the main tab's place (R-S4T8H),
including when a filtered listing cannot prove the session gone. Each notice names the original files and session title
and says whether the upload was sent. Once posted, those interruptions are out of `Carried`, so the user sees them once.
Interruptions of sessions that aren't open become notices at the reset. A complete listing that proves the session gone
still prunes its already-shown failures and paths when a terminal's attachments check the store.

A directly integrated agent's session has the direct-agent surface as its main surface (R-GB343), whose own attachments
take the carried notices as an agent terminal's do: the set hands them to the surface while no shell tab is chosen, and
to the shown shell tab otherwise. While the recovery card is shown in the main tab's place (R-S4T8H), of either kind of
agent, interruptions become window notices, and shown failures and paths wait for the next surface.

enforced_by: test:attachments/tests.rs::a_reset_reports_a_cut_off_upload_in_the_new_agent_terminal,
test:set/tests.rs::a_replaced_terminal_keeps_paths_but_takes_no_pending_input,
test:set/tests.rs::a_replaced_chat_keeps_only_the_current_drafts_uploads,
test:set/tests.rs::a_replaced_chat_leaves_the_recording_and_paste_out_of_the_draft,
test:set/tests.rs::replacing_a_terminal_disarms_a_recording,
test:set/tests.rs::a_replacement_on_the_recovery_card_keeps_both_background_uploads,
test:set/tests.rs::a_reset_reports_open_and_background_uploads_once,
test:set/tests.rs::a_returning_terminal_takes_only_the_path_that_arrives_after_return,
test:attachments/tests.rs::overlapping_terminals_deliver_each_upload_to_its_owner,
test:attachments/tests.rs::a_reset_does_not_start_a_recording_behind_a_file,
test:set/tests.rs::a_shown_path_survives_switch_reset_and_recovery,
test:set/tests.rs::two_hosts_with_the_same_bare_session_id_keep_separate_uploads,
test:set/tests.rs::a_chat_copies_the_path_left_by_a_closed_shell,
test:set/tests.rs::an_interrupted_upload_is_reported_once_across_a_tab_restore,
test:set/tests.rs::leaving_during_tab_restore_posts_the_pending_upload_notice,
test:set/tests.rs::an_upload_the_recovery_card_cuts_off_is_reported_once,
test:set/tests.rs::a_recovery_card_reports_the_selected_sessions_interrupted_upload,
test:set/tests.rs::retiring_the_open_session_reports_its_closed_shells_upload_once,
test:attachments/tests.rs::after_a_reset_the_lines_of_a_session_gone_from_the_listing_go, review

### R-P79B4: Upload notices wait for tab restoration

While a remembered tab is still attaching or automatically reconnecting, carried upload notices wait. They go to the
terminal the desktop ends up showing. Leaving the session before restoration settles promotes pending interrupted
uploads to the window's notices. A direct agent's session waits the same way, and its restored shell tab, not the hidden
direct-agent surface, takes them.

enforced_by: test:set/tests.rs::a_closed_remembered_tab_routes_the_upload_notice_to_main,
test:set/tests.rs::a_direct_agent_sessions_restored_tab_takes_the_carried_upload_notice,
test:set/tests.rs::leaving_during_tab_restore_posts_the_pending_upload_notice,
test:set/tests.rs::a_restored_shell_tab_receives_its_interrupted_upload_notice

### R-VM954: Copy classifies by extension, without sniffing

Beyond R-S05N7: The GUI decides what reaches the clipboard from the bytes and the resolved path's extension
(`files/copy.rs`): a listed raster extension must carry its format's signature and becomes a GPUI clipboard image on
macOS; anything else must be UTF-8 with no NUL byte and becomes text. There is no sniffing: an image extension over
other bytes is refused rather than copied as text, and nothing is decoded. The listed raster extensions are R-S05N7's
fixed built-in list, independent of the user's list of file types to open, so an AVIF file is refused.

enforced_by: test:files/tests.rs::only_text_and_listed_images_reach_the_clipboard

### R-C4J7T: The file display shows icon and name, then host and directory

Beyond R-PEJ30: The hover splits the disclosed path for presentation into a file-type Nerd Font icon and name, then
host:directory, without shortening either.

enforced_by: test:files/tests.rs::icons_distinguish_documents_pdfs_images_and_archives

### R-04JD0: Remote fragments go through host text

Refines R-KBW56.

enforced_by: test:files/tests.rs::a_hosts_file_name_with_format_characters_is_shown_with_them_visible

### R-7V1TS: A file hover is the link under the pointer

Beyond R-HDDB6: A hover is the link as the grid model finds it under the pointer: its file (the path as printed) and its
cells (`files.rs`). A redraw that finds the same link again is the same hover and keeps its host check, including a
settled non-actionable result. A changed link (other text over the same cells, a path that grew, other cells) is a new
hover and checks again. Leaving drops the check, and dropping its future abandons the request on the helm. A history
reset does the same even if the view finds the same link again. One exception: when the host reports that a path joined
over a program's line break doesn't exist or can't be read, the view takes the row's own path as the link there, which
is a new hover with its own check (R-1TGWM).

The file links key a hover by a `LinkRange`: the grid's link for a terminal, or, for a directly integrated agent's
transcript, which has no cells, a transcript row with a byte range of its shown text and the path as printed. The same
place and path is the same hover there too; everything after the key (the check, the display, the click and its
refusals, the save and the copy) is one code path for both surfaces.

enforced_by: test:files/tests.rs::each_hover_checks_afresh_and_leaving_cancels,
test:files/tests.rs::a_pending_history_check_is_not_used_after_a_same_number_same_text_reset,
test:files/tests.rs::ready_for_a_transcript_stretch_requires_the_same_row_range_and_file,
test:files/tests.rs::a_rewrite_under_the_pointer_withdraws_the_check_only_when_the_paths_text_changes,
test:files/tests.rs::output_replacing_a_held_back_over_limit_path_checks_the_new_path,
test:files/tests.rs::two_paths_that_look_like_one_cut_path_are_each_offered,
test:files/tests.rs::only_a_missing_joined_path_gives_way_and_only_while_its_text_stays,
test:files/tests.rs::two_missing_readings_settle_and_ask_nothing_more

### R-HS80C: Only a ready check makes a file link live

A `Ready` answer enables the underline and pointing hand and opens a disclosure that starts with a fresh paint witness.
A `TooLarge` answer opens the same disclosure, with the over-limit notice, and enables nothing else. Pending checks,
other host refusals and transfer errors stay silent: no hover affordance.

enforced_by: test:files/tests.rs::a_hover_is_silent_until_the_host_confirms_the_file_is_ready,
test:files/tests.rs::unsuccessful_file_checks_stay_silent_and_admit_nothing,
test:files/tests.rs::the_pointing_hand_waits_for_a_ready_check_on_a_printed_path,
test:files/tests.rs::a_file_over_the_download_limit_is_disclosed_without_inviting_a_click,
test:files/tests.rs::every_click_on_a_file_over_the_download_limit_does_nothing

### R-PZMVY: A file click needs a presented display at press

Beyond R-M5XPE: The terminal finds the link again from the live text at release. A click requires a disclosure that is
fully visible and uncovered at press and has been presented like that (R-E8249), and the same disclosure and ready check
at release. Restoring the old printed path with a new check does not restore the earlier press's authorization.

enforced_by: test:files/tests.rs::a_replacement_file_check_cannot_inherit_a_press,
test:files/tests.rs::a_click_before_the_answer_has_painted_stays_silent,
test:files/tests.rs::a_click_before_the_panel_is_shown_stays_silent,
test:files/tests.rs::a_click_right_after_output_changed_the_path_is_judged_on_the_new_text

### R-KA8SW: Web links need no host check

enforced_by: test:attached/tests.rs::a_printed_web_address_hovers_and_opens_on_a_click

### R-HVC9C: The underline follows the link across the viewport

Only the painting stops at the viewport edge. A history update can change the warning on an OSC 8 hyperlink whose first
row is above the view even when no visible cell changed (R-7ED6A). Even when the link stays the same, repainting
restores the record that history damage invalidated (R-ESYF1).

enforced_by: test:attached/tests.rs::a_wrapped_hyperlink_underlines_every_visible_stretch,
test:tests.rs::a_hyperlink_that_begins_in_history_underlines_only_visible_rows, review

### R-H88KA: A file click reopens the disclosed path

enforced_by: review

### R-E8249: A link click needs its whole display visible and uncovered

Beyond R-M5XPE (file links) and R-7RPY1 (web links): The hover's display is the click's safeguard. A click is blocked
before an open or transfer whenever the display lies outside the content area or another Farhelm surface (a surface that
blocks the pointer, or the sequence pill, the launch pill or a tooltip, R-PKRA3) covers any part of it, and until it has
been presented with neither being so (R-TS3VJ). Each new display waits for its own presentation, and a frame that paints
it clipped or covered starts the wait again.

What covers a display is known only once the whole frame is drawn, so the callback from `prompt::when_shown` ends the
wait only if the last frame drawn shows the display inside the content area and `layers::pointer_covers` finds nothing
over it. The callback alone would miss a covered frame that another draw replaces before it runs, so each paint asks
too, which finds a pointer-blocking cover in the frame before and a display-only one in the frame being painted.

A blocked web link click is refused with an explanation whichever of these it was (R-7RPY1), except that an early click
on a qualifying chat label, or on one whose display cannot fit, reveals its address instead (R-Z6HX9). A Mac loopback
link still explains why it did not open (R-47Y29). A downloadable file gets one when its display was clipped or covered
(presented or not), closed after presentation or held back (R-FAJVX, R-8CCXS). Advise enlarging the window only when the
display didn't fit inside it or was too tall beside the pointer. A file click before paint or while only waiting for
presentation stays silent (R-M5XPE). A file over the download limit has no click to refuse (R-HS80C). A printed web link
can open without a display (R-2VP7A), except a loopback one in a remote session on macOS, tunnelable or not (R-SZ05K).

enforced_by: test:attached/tests.rs::a_click_whose_destination_is_not_fully_visible_is_refused,
test:attached/tests.rs::a_real_approval_card_covering_the_link_panel_refuses_the_click,
test:files/tests.rs::a_hold_over_a_dismissed_file_preview_says_to_hover_again,
test:files/tests.rs::a_click_whose_file_details_are_not_fully_visible_is_refused,
test:files/tests.rs::a_clipped_or_covered_over_limit_disclosure_refuses_nothing,
test:attached/tests.rs::a_program_hyperlink_needs_its_panel_shown_before_the_press,
test:files/tests.rs::a_click_before_the_panel_is_shown_stays_silent,
test:files/tests.rs::a_clipped_or_covered_panel_refuses_even_before_it_is_shown,
test:attached/tests.rs::a_sequence_pill_over_a_link_display_refuses_the_click,
test:disclosure/tests.rs::a_panel_first_shown_hidden_waits_for_a_clear_frame,
test:disclosure/tests.rs::a_panel_hidden_for_one_frame_waits_again,
test:attached/tests.rs::a_panel_shown_only_under_an_approval_card_admits_no_click_until_it_is_shown_clear,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_display_shown_only_under_an_approval_card_admits_no_click_until_it_is_shown_clear,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_of_any_size_pushed_back_from_an_edge_ends_inside_at_every_scale

### R-5MHWF: How a cover is found

The panel contributes a transparent hitbox after its own card's hitbox, so the layer manager can check the other
surfaces in the rendered frame. Mouse down captures the result before it closes popovers. A file release uses the same
query, preserving a cover found at mouse down even if the cover has gone. A press that ends an armed quick-launch
sequence is judged against the surfaces painted in the frame the user pressed in, so the sequence pill that press hides
still covers the display. A release can still finish an admitted press after it closes its own panel. An out-of-view
panel gets the resize explanation before any cover is considered.

enforced_by: test:files/tests.rs::a_covered_file_panel_refuses_the_transfer_even_if_the_press_dismisses_the_cover,
test:attached/tests.rs::adjacent_and_pass_through_popovers_do_not_refuse_a_link,
test:attached/tests.rs::a_sequence_pill_over_a_link_display_refuses_the_click

### R-ESYF1: A link press must hit the painted cell

An ended program's full-screen grid can be wider than the pane (R-7BF1B). Move the whole grid under the clip and
translate the pointer back to its original column for links and selection. A horizontal scroll invalidates the paint
record even when the same link extends across both cells.

enforced_by: test:attached/tests.rs::a_wrapped_link_waits_for_the_scrolled_cell_to_paint,
test:attached/tests.rs::a_smaller_pane_scrolls_the_final_frame_on_both_axes, review

### R-DVRZ1: A click or drag is one undisturbed gesture

Beyond R-Y6G4A, R-AKPGS, R-MMYJW and R-5QGED: Like a directly integrated agent's transcript (R-NFHM0), a terminal link
click requires a single undisturbed primary press and its matching release on the same link. Only the first press of a
click series can open a link, so a double- or triple-click opens it once. A repeated click on a web link or downloadable
file held back by a refusal or whose display is held back over the pointer is refused again. A quick Option-click
(Alt-click) on a link that Farhelm would act on goes to the link and doesn't move the program's cursor. Any other mouse
press (capture phase) or non-left release anywhere in the window cancels pending link presses, a press held over the
attachment messages (R-QGTVP), selection drags in progress, and drag-notice press tracking while leaving PTY mouse
reporting (`self.reporting`) and a new left press's capture-phase visibility check undisturbed. Switching away from a
main terminal or shell tab, or from its session while its set stays parked (`AttachedTerminal::tab_hidden`), cancels the
same gesture state. It also ends the hover (R-7V1TS), tells a program that asked that its terminal lost focus (R-CAP7W),
clears the last-painted grid record (R-ESYF1) and stops the terminal being the voice target (R-2P4J5), which an
interrupted gesture does not.

A canceled drag is not a completed selection (R-D132T, R-TASG4): it ends uncopied and its highlight goes, even if it
began with a double-click and has since grown. Text that a double-click, triple-click or Shift-click selected at the
press is complete, so canceling the gesture copies it and leaves it selected.

enforced_by: test:attached/tests.rs::another_press_or_another_buttons_release_ends_a_terminal_link_press,
test:attached/tests.rs::canceling_a_selection_copies_only_what_its_press_selected,
test:attached/tests.rs::canceling_copies_what_history_left_of_a_presss_selection,
test:attached/tests.rs::another_press_leaves_the_programs_own_drag_alone,
test:files/tests.rs::a_closed_file_preview_says_to_hover_again_on_every_click,
test:attached/tests.rs::a_double_click_on_a_web_link_opens_it_once,
test:attached/tests.rs::an_alt_click_on_a_web_link_opens_it_and_moves_no_cursor,
test:files/tests.rs::an_alt_click_on_a_path_moves_the_cursor_only_without_a_ready_file,
test:attached/tests.rs::a_press_held_over_the_messages_ends_with_the_gesture,
test:set/tests.rs::a_tab_switch_cancels_a_terminal_link_press,
test:set/tests.rs::a_tab_switch_copies_a_word_double_clicked_and_still_held,
test:set/tests.rs::leaving_the_session_cancels_a_shell_tabs_link_press,
test:set/tests.rs::leaving_the_session_abandons_a_shell_tabs_selection_drag,
test:set/tests.rs::leaving_the_session_copies_a_word_double_clicked_and_still_held,
test:set/tests.rs::a_program_hears_that_its_tab_was_left_and_chosen_again,
test:set/tests.rs::a_tab_chosen_again_shows_no_hover_the_pointer_left_behind

### R-MAM83: A wrapped web link resolves whole

enforced_by: test:attached/tests.rs::an_address_begun_above_the_view_hovers_and_opens_whole

### R-X7G70: File checks and contents copies end with their terminal, saves don't

The download store holds running saves, so a save outlives its terminal but not a Cancel, a reset or Quit, after which
the helm removes what it staged. The file links hold a contents copy's read, and their terminal or chat cancels it when
it goes, even if something else still holds the links. A reset ends a copy without a notice of its own, even when the
terminal or chat goes away before it sees the reset (R-EYM56).

enforced_by: test:files/tests.rs::a_save_outlives_the_hover_and_the_terminal,
test:files/tests.rs::leaving_with_the_file_display_open_cancels_one_copy,
test:crates/farhelm-helm/src/downloads.rs::cancelled_desktop_save_removes_staging_and_aborts_the_host

### R-MFT3Y: The link display shows the whole target

The hover's display (`disclosure.rs`) draws `LinkDisclosure::target` whole, the URL parser's serialization that a click
opens, as one host-text element that wraps like any other text. A 300-unit shortening applies only to the label and
address a warning quotes.

enforced_by: test:attached/tests.rs::a_long_destination_is_shown_in_full_and_a_click_opens_it,
test:crates/gui/farhelm-grid-model/tests/links.rs::the_hover_discloses_a_long_destination_in_full

### R-H10EB: A mark that cannot be placed is dropped

The display draws the mark through `host_text::marked`. A serialization is ASCII with nothing to escape, so the mark's
byte range is also its character positions in the presentation; were the presentation ever to differ from the raw
target, the mark is dropped rather than drawn at the wrong characters.

enforced_by: review

### R-M0ZGB: The mark is a readable inverted chip

The mark is an inverted chip, `on_fill` ground under `danger_bg` text, the warning's own two colors swapped. Both
palettes use those two tokens, at about 6.07:1, and `crates/gui/farhelm-gui/src/theme.rs`'s tests hold the pair above
4.5:1.

enforced_by: test:crates/gui/farhelm-gui/src/theme.rs::a_link_warnings_marked_difference_is_readable_in_both_appearances

### R-G4KWT: Tunnel state outlives the session's views

A switch can drop all views, retain the recent direct surface alone or park the protected set (R-CZFGC). Any surviving
view keeps the shared tunnel state alive. So the session's tunnel state cannot live only in its views. `SessionTunnels`
(`tunnels.rs`) keeps, per session, a weak handle on the live `Tunnels` and the failures not yet dismissed: the last
tunnel action's, followed by any refusal said while a close ran (a Cmd-click refused as busy), which the close's own
lines do not replace. An open's or close's operation callback holds the `Tunnels` strongly until the helm answers; every
view of the session gets its tunnels through `Tunnels::for_session`, which reuses the live state when there is one, so a
view made while an action is in flight shows that action's answer. The failures stay in `SessionTunnels` until they are
dismissed or the next open or close starts, so a view made after the state itself went still shows them (R-14Z7Z,
R-97RYH). A read's failure is not kept there; it lives and goes with the live state. A view that reuses the live state
shows that state's read failure as it stands and sends no open-time read of its own; a view made after the state went
starts without one and reads the listing as any new state does.

The map is filed by the session's key as the store files it, the full entry-bound reference (R-VQKYV), so sessions that
share a bare ID on different host entries keep separate failures (R-B37QE). It lives in `session::PerSession`, so a
reset drops it with its UI session (R-PFA82, R-2N7QS). The handle is weak so that nothing but views and in-flight work
keeps the state alive: the tunnel warning still closes with the state that asked it, and an Allow given before that
state went opens nothing (R-CJBKS).

enforced_by: test:attached/tests.rs::a_tunnel_open_refused_while_another_session_is_open_shows_on_return,
test:attached/tests.rs::returning_while_a_tunnel_open_is_in_flight_shows_its_answer,
test:attached/tests.rs::close_all_finishes_after_the_terminal_leaves_the_pane,
test:attached/tests.rs::sessions_sharing_a_bare_id_keep_their_own_tunnel_failures,
test:attached/tests.rs::a_tunnel_close_refused_while_another_session_is_open_shows_on_return,
test:attached/tests.rs::a_reset_drops_a_kept_tunnel_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_tunnel_open_refused_after_switching_away_shows_in_the_transcript_on_return,
test:attached/tests.rs::a_busy_refusal_during_close_all_outlasts_the_close,
test:attached/tests.rs::close_all_keeps_its_failures_and_a_busy_refusal_said_while_it_ran,
test:attached/tests.rs::a_cancelled_warning_keeps_the_last_tunnel_failure
