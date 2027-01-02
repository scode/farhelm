+++
summary = "A session terminal: the uncached renderer owning its grid model, the attached stream and its local fault restart, the tab strip, file and web link displays and clicks, file copy and download, attachments (uploads), tunnels, text size and frame color."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-grid-model","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/direct_agent","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-input-mapping","crates/gui/farhelm-gui/src/voice"]
wire_depends = ["crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/ui_channel","crates/farhelm-supervisor/src/service","crates/farhelm-helm/src/session_list","crates/farhelm-supervisor/src/grid"]
implements = ["terminal-core","terminal-links","file-links","attachments","open-url-and-tunnels","session-view","keyboard-focus","desktop-chrome-and-ui","destructive-consent","sessions-delete","sessions-lifecycle","helm-connection","terminal-tabs","direct-agents","security"]
implements_rules = ["R-JWFRY","R-ZKTPS","R-RSKP3","R-VQKYV","R-B37QE","R-SD8RV","R-G048R","R-ZAXXN","R-9VCZC","R-WTXW1","R-6VHWT","R-EF4P7","R-2P4J5","R-MC1DX","R-D30DP","R-4MQ7F","R-3N5WK","R-8XZ82","R-A2RY0","R-91B8Y","R-3J7J9","R-KAMR0","R-27FD6","R-MX3GK","R-XEDC6","R-W9SPS","R-Q43TG"]

[[owns]]
path = "crates/gui/farhelm-gui/src/terminal.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/tests/fixtures/terminal/attach.jsonl"
tag = "permanent"
reason = "renderer fixtures (grid recordings through the real encoder) used by src/terminal/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/tests/fixtures/terminal/matrix.jsonl"
tag = "permanent"
reason = "renderer fixtures (grid recordings through the real encoder) used by src/terminal/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/tests/fixtures/terminal/README.md"
tag = "permanent"
reason = "renderer fixtures (grid recordings through the real encoder) used by src/terminal/tests.rs"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "the file status line precedence (R-GJ3JZ) needs a summary that names its shared line, what a refused click does and what a click on the line does to be followed alone. Together with attachment messages (R-QGTVP) and the reconnect card's delay (R-CSP8M) the summary exceeds the 2.5 KB cap. Left for summary maintenance."

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "attachment messages (R-QGTVP), clicks on the message line (R-GJ3JZ), the accepted gap in when a protocol-fault count is forgotten (R-QN2WF) and the reconnect card's delay across tab switches (R-CSP8M) bring the file past 15.0 KB. Splitting the attachment rules out needs a submodule, left for spec maintenance."

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "34 rule summaries come to 6.8 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "the over-limit file disclosure (R-HS80C, R-E8249) and the tunnel state across a session switch (R-G4KWT) took the file past 20.0 KB, to about 28.6 KB; splitting the link and tunnel rules out needs a submodule, left for spec maintenance"
+++

# Session terminal: contract

What the session pane, Settings and the helm side may rely on from a session's terminal: why its view is never cached,
how it treats a closed tab, what a file copy asks of the helm, what it leaves to the helm, whether it holds a text size
step ahead of the store, and what it reads from pushed state. The terminal's own behavior (streams, the tab strip, link
hovers and clicks) is in `INTERNALS.md`.

## Summary

**Rendering**

- R-WZMRH: A session terminal, and a direct agent's surface in its place, are the deliberate exceptions to store-fed,
  wrapper-cached views: each owns its stream's model, is never cached and notifies itself.

**Streams and tabs**

- R-A84PB: On `tab_closed` the terminal offers no Reconnect; an attached tab goes silently, a never-attached one shows
  the reason.
- R-MGAHC: Restarts after protocol faults wait the same six rungs; the seventh fault in a row stops on the red "Terminal
  stream error" band with Reconnect instead of probing.
- R-QN2WF: A protocol-fault restart that stays live for 15 s with no fault has its fault count forgotten; a connection
  drop in between does not stop that clock (detail).
- R-CSP8M: A reconnect card, a terminal's or a direct agent's, shows `Reconnect now` unavailable once an attempt has
  been under way for a brief delay. Count catch-up and attempts without an intervening wait as one. Hidden or retired
  surfaces keep no timer. Count hidden time on return. Automatic retry on host return stays immediate (R-58N4A).

**File copy and download**

- R-FS5ZT: A copy-contents click asks the download route for neither `save_to_downloads` nor `open`.
- R-9JKZT: On Linux a file copy puts only text on the clipboard.
- R-5Q508: Accepted gap: "Copy failed" covers only Farhelm's side; a write the system drops still shows as copied.
- R-GJ3JZ: Saves and the copy share one status line: a success never replaces a showing failure; progress returns when
  an outcome leaves mid-run; cancelling a save puts a progress line back to what still runs and leaves a showing outcome
  alone. A refused click clears the line; a click on it only puts it away.
- R-2K6VH: No GUI code touches a downloaded file: saving and opening happen in the helm.
- R-QYD9H: The file display's stripe and size color use decimal sizes (1000 bytes per KB) and exact byte thresholds.
- R-8D3PZ: Admitted downloads ask the helm to save into Downloads, adding `open` only on modifier-click when stat
  offered it; copy-contents neither saves nor opens.

**Attachment messages**

- R-QGTVP: A terminal's attachment messages cover a bounded part of it and scroll past that, with every line and control
  reachable by pointer and by keyboard unless the terminal is inert (R-W4PPP). Copy and Dismiss act on a click. A click
  elsewhere on the messages opens no link, selects no text under them and is not passed to the program. A drag starting
  on the grid or on the strip outside those buttons belongs to the terminal, even if it ends on the strip.

**Text size and host frame**

- R-WNZFC: Terminal text size stays on whole point sizes from 9 to 28.
- R-KG94Z: Stepping terminal text size writes `terminal_text_size` and shows immediately, held ahead of the store until
  the latest write replies (forgotten on reset).
- R-4HZHE: An open terminal's frame follows host appearance and frame-preference changes at once from the helm's pushes,
  with no read of its own; whether it draws a frame at all is R-VRV5Q.
- R-VRV5Q: A session's terminal frame takes its host's identity color while the shared frame preference is on, and has
  no frame while it is off or unset or the session or host is not listed.
- R-K76XK: The host frame is a 4-pixel band inside the pane's padding, under the grid's content; the grid neither moves
  nor shrinks and the terminal's background and palette stay as they are.

**Link displays**

- R-8CCXS: A panel drawn over its pointer hides. A click on the web link or downloadable file advises enlarging the
  window only if the panel was too tall beside the pointer, otherwise hovering again. A refused file keeps its reason
  for repeat clicks until the pointer changes cells, output replaces the link or a newer file status takes over.
  Over-limit files stay silent.
- R-SZ05K: On macOS, links Farhelm handles (R-VSRPH) whose parsed host is loopback, tunnelable or not, require known
  session locality unchanged from mouse down through release and, in remote sessions, a remote-host display fully
  visible and uncovered after being presented on screen that way (re-arming if clipped or covered, R-E8249); a click
  without that, or in a remote session a Cmd-click on one no tunnel can carry (R-47Y29), is refused with an explanation.

## Rules

### R-WZMRH: The terminal is the uncached exception

The terminal view (`crates/gui/farhelm-gui/src/terminal.rs`) owns its grid model, is never cached, and notifies itself
through the methods that change what it shows. Render-count tests pin that shown output redraws it and output it does
not show does not. The store's rule that views keep no copy of shared state (R-H800G) names this exception.

A directly integrated agent's session shows the direct-agent surface (`crates/gui/farhelm-gui/src/direct_agent.rs`) as
the terminal set's main surface instead of a terminal (R-GB343). It is the same kind of exception: it owns the
transcript its stream rebuilds, is never cached, and notifies itself as its stream delivers.

Why: its grid is bulk data streamed for one attachment, not shared state, and its inputs (the whole grid) cannot go
through the cache wrapper's comparison of computed inputs. A direct agent's transcript is the same: one attachment's
stream, rebuilt by every attach's snapshot.

enforced_by: test:tests.rs::shown_output_redraws_and_hidden_output_does_not, review

### R-A84PB: A closed tab offers no Reconnect

The desktop app's helm client stops on `tab_closed` (`crates/farhelm-helm-client/src/terminal.rs`) and its terminal
offers no Reconnect (`AttachedTerminal::status_line` in `attached.rs`). A tab it had attached says nothing and goes with
the next pushed tab list, the same way a tab whose shell exits disappears silently. A tab the helm never attached shows
the reason, or its pane would stay blank.

enforced_by: test:attached/tests.rs::a_tab_closed_before_it_was_ever_attached_explains_itself,
test:attached/tests.rs::detached_refused_and_closed_streams_keep_the_red_band

### R-MGAHC: Protocol-fault restarts are bounded

Beyond R-13JEK: A protocol fault (an undecodable binary frame reported by the helm client, or a decoded message the
terminal's grid model refuses) restarts the stream. Restarts wait the same six rungs (0.5, 1, 2, 4, 8, 15 s). The
seventh fault in a row stops on the red "Terminal stream error" band with Reconnect, instead of probing every 30 s.

Why: A peer that breaks the format will not be fixed by a full replay every 30 s, which would also spend idle CPU for
nothing.

enforced_by: test:attached/tests.rs::repeated_protocol_faults_back_off_and_end_in_the_red_band,
test:attached/tests.rs::undecodable_messages_on_live_attachments_back_off_and_end_in_the_red_band,
test:attached/tests.rs::undecodable_first_messages_back_off_and_end_in_the_red_band

### R-QN2WF: The fault count is forgotten after 15 s live

A restart that stays live for 15 s (`FAULTS_FORGOTTEN_AFTER` in `chrome.rs`) with no fault has its protocol-fault count
forgotten. A connection drop in between does not stop the clock, so time spent disconnected can count, but going live
again starts it anew. Accepted: each retry still waits its rung (R-MGAHC), and the only cost is that the error with
Reconnect shows later, or not at all while such drops and faults keep alternating.

enforced_by: test:attached/tests.rs::the_fault_count_starts_over_only_once_a_restart_has_held, review

### R-CSP8M: When Reconnect now looks unavailable

Catching up after the attach is part of the attempt. Back-to-back attempts with no wait count as one. Neither another
report about the same attempt nor the start of the catch-up starts the delay again. A hidden or retired surface keeps no
timer for it, and one shown again goes by the time since the attempt began. Only the button is held back. The automatic
retry when a host returns is not (R-58N4A).

enforced_by: test:attached/tests.rs::reconnect_now_tracks_attempts_and_waits,
test:attached/tests.rs::reconnect_now_counts_hidden_time_and_catch_up,
test:attached/tests.rs::reconnect_now_skips_a_restarts_wait,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::reconnect_now_tracks_attempts_and_waits,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::reconnect_now_counts_hidden_time_and_catch_up,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::reconnect_now_stays_scrollable_during_a_fault_restart,
test:set/tests.rs::returning_to_a_parked_session_reconnects_it_at_once,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_host_that_answers_again_reattaches_the_open_terminal_at_once,
review

### R-FS5ZT: Copy-contents uses the download route's plain body

The copy-contents click uses the download route's octet body: it asks for neither `save_to_downloads` nor `open`, so no
helm, supervisor or protocol change was needed for it.

enforced_by: test:files/tests.rs::a_copy_click_puts_the_contents_on_the_clipboard_without_saving,
test:crates/farhelm-helm-client/src/transfers/tests.rs::download_bytes_asks_for_a_relay_and_answers_the_body_exactly

### R-9JKZT: Linux copies text only

Beyond R-3RJ9Q: Linux copies text only because GPUI's Linux clipboard writes text alone, and vendored GPUI is not
patched for this.

enforced_by: test:files/tests.rs::images_copy_on_a_mac_and_are_refused_before_reading_on_linux

### R-5Q508: "Copy failed" covers only Farhelm's side

Beyond R-NY7J3: GPUI's `write_to_clipboard` reports nothing, so "Copy failed" covers only Farhelm's side (the read, the
cap, the classification). A dropped write (Wayland ignores one from an unfocused window, or of empty text) shows as
copied.

enforced_by: review

### R-GJ3JZ: One status line, failures first

Beyond R-9XT34 and R-NY7J3: a terminal's saves and its copy share one status line (`files/download.rs`; a direct agent's
surface uses the same line, R-Z6HX9), and they overlap, so the line keeps a precedence rather than showing whatever
finished last. A success (a save's "Saved to", the copy's "Copied to clipboard" or its skipped notice) that finishes
while a failure shows is not shown: the failure stays until the next press, download or copy unless a newer failure
replaces it or it leaves the line under R-9XT34 or R-NY7J3. When a success fades, or a failure is pressed away, while
the copy or a save still runs, the line says "Copying…" (the copy is named when both run) or "Downloading…" again rather
than going blank. Cancelling a save changes the line only if it shows progress. It then says "Copying…" if the copy
runs, "Downloading…" if another save runs, and otherwise goes. A refused click still clears the line outright.

A click on this line, or on a refused click's explanation in its place, puts it away and reaches nothing under it: no
link opens, nothing is selected, the program gets no press and focus stays. As an exception to R-6V6DF, that holds for a
whole double-click, though its first press already puts the line away. A double-click on a link doesn't put away the
line that its first press brought up. A progress line put away this way stays away until a save or copy starts, or ends
other than by being cancelled. The wheel still scrolls the surface beneath, and a selection being dragged still reaches
the text under a status line. The line otherwise keeps the pointer from the text under it, so a link there can be
hovered again only once the line is gone (accepted). While an explanation is raised above the approval cards it takes no
input (R-FV5SS).

Why: a failure is the user's only explanation for a transfer that did nothing, and a later success fading it away left
none; a blank line while a save runs reads as nothing in progress. A hidden success's work is still done: the file is in
Downloads and its result waits in the downloads list (R-9XT34), or the contents are on the clipboard. A hidden skipped
notice loses only the news that the copy stood down for a newer one (R-1JGRX).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::cancel_restores_copy_progress_with_or_without_another_save,
test:files/tests.rs::a_save_finishing_behind_a_copy_failure_leaves_the_failure,
test:files/tests.rs::a_copy_outcome_leaving_while_a_save_runs_goes_back_to_downloading,
test:files/tests.rs::with_a_copy_and_a_save_running_the_line_names_the_copy_and_a_refusal_still_clears_it,
test:files/tests.rs::a_click_on_the_message_line_only_puts_it_away,
test:files/tests.rs::a_double_click_on_a_file_under_the_message_line_keeps_its_progress,
test:files/tests.rs::a_progress_line_clicked_away_stays_away_and_the_outcome_still_shows,
test:files/tests.rs::the_wheel_over_the_message_line_scrolls_the_terminal,
test:files/tests.rs::a_display_over_the_message_line_still_lets_its_link_be_clicked,
test:files/tests.rs::a_click_on_the_message_line_ends_the_drag_hint,
test:files/tests.rs::a_message_that_comes_up_under_the_pointer_holds_nothing_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_on_the_message_line_only_puts_it_away,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_double_click_on_the_message_line_folds_no_heading_under_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_drag_selects_the_rows_under_the_message_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_display_over_the_message_line_still_lets_its_link_be_clicked,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_progress_line_scrolls_and_clicked_away_still_gives_the_outcome,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_message_that_comes_up_under_the_pointer_holds_nothing_back

### R-2K6VH: The helm saves and opens downloads

No GUI code touches the file a file-link click downloads: saving and opening happen in the helm (`files/download.rs`).

enforced_by: review

### R-QYD9H: Decimal sizes set the stripe

Beyond R-PEJ30: Decimal size (1000 bytes per KB) and exact byte thresholds set the left stripe and size color
(`files.rs`). The red tier is not a threshold of the display's own: it is the host's `TooLarge` answer, which the host
gives for a file over its exact 100,000,000-byte limit, so a file of exactly 100,000,000 bytes is still amber.

enforced_by: test:files/tests.rs::sizes_and_tiers_use_decimal_boundaries_including_the_exact_limit

### R-8D3PZ: A file click saves to Downloads

Beyond R-N7S0F: An admitted download click always asks the helm to save into Downloads (`save_to_downloads`), adding
`open` only for the platform's modifier-click when that hover's stat reply offered opening; otherwise the modified click
saves and its status says that opening was not offered (`files/download.rs`). Copy-contents clicks are separate and save
nothing (R-FS5ZT).

enforced_by: test:files/tests.rs::a_click_saves_into_downloads_and_the_line_says_where,
test:files/tests.rs::the_modifier_click_opens_only_what_the_helm_offered

### R-QGTVP: Attachment messages leave the terminal in view

The strip lies over the bottom right of the terminal, clear of its scrollbar, at most a third of its height and 80% of
its width. The strip never drops a line to make room: a line that says a file wasn't attached, or where one went without
its path being typed, can be the only record of the file (R-EDBS2). So it scrolls and has no count, and a line goes only
when it stops applying or the user dismisses it. An uploaded path that was shown rather than typed has a Copy button and
stays until dismissed. One Dismiss clears every message and leaves an `Attaching …` line alone. An inert terminal draws
neither button.

The terminal's key context doesn't cover the strip, so Shift+Tab from the controls after the terminal reaches it, and
Tab in the terminal stays the program's (R-Y35VV). A wheel turn over a strip that has more to show is the strip's alone;
over one that shows everything it is the terminal's.

A click outside the buttons is on a message, whatever lies under it: text and links the user can't see are not what was
clicked (R-2VP7A). A drag that starts outside the buttons passes through because the strip covers rows the user may want
to copy, or that a program with the mouse drew. It starts where the button went down, and that press counts as a single
one, never as a double or triple click or an Alt-click that moves the cursor. Small pointer jitter is still a click
(R-Y6G4A).

enforced_by: test:attached/tests.rs::many_attachment_messages_leave_most_of_the_terminal_in_view,
test:attachments/tests.rs::tab_reveals_copy_and_dismiss_leaves_the_upload_running,
test:attachments/tests.rs::dismiss_spares_a_path_that_has_not_been_drawn,
test:attachments/tests.rs::copy_takes_the_raw_path_and_leaves_focus_alone,
test:attached/tests.rs::a_wheel_turn_over_an_overflowing_strip_is_the_strips,
test:attached/tests.rs::a_wheel_turn_over_a_strip_that_fits_is_the_terminals,
test:attached/tests.rs::a_click_on_an_attachment_message_opens_no_link_under_it,
test:attached/tests.rs::a_click_on_an_attachment_message_selects_and_types_nothing,
test:attached/tests.rs::a_drag_from_or_to_an_attachment_message_selects,
test:attached/tests.rs::dismiss_takes_its_press_before_the_grid,
test:attached/tests.rs::a_program_with_the_mouse_hears_drags_on_an_attachment_message_and_no_clicks,
test:attachments/tests.rs::a_recordings_upload_draws_no_strip_over_the_terminal,
test:attachments/tests.rs::the_strip_is_read_with_the_keyboard_from_outside_the_terminal,
test:attachments/tests.rs::focus_goes_to_the_terminal_when_the_strip_it_was_on_goes

### R-WNZFC: Terminal text size stays on whole-point steps

Keep terminal text size to the existing steps (every whole point size from 9 to 28), which bounds what zooming adds to
GPUI's glyph atlas.

Why: The glyph atlas never evicts: every rasterized size stays in memory, so zooming through arbitrary sizes grows
memory without bound.

enforced_by: test:tests.rs::text_sizes_are_whole_points_in_range_and_bad_geometry_is_refused

### R-KG94Z: The text size is held ahead of the store

A step, from the session pane's text size buttons or a held shortcut, writes `terminal_text_size` to the helm and every
terminal shows the new size at once. The GUI holds the stepped size ahead of the store until the helm replies to the
latest `terminal_text_size` write; then the terminals show the size the helm stores, so a refused write falls back to
it. A reset of the UI session (a broken channel) forgets an unanswered step, as it forgets the sidebar's width hold
(R-TH7YZ). R-51HMW names every value that applies before it is saved.

Why: falling back for the round trip would refit every terminal twice per step, and a held chord would step from a stale
size.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_reset_forgets_an_unanswered_text_size_step,
test:tests.rs::a_new_text_size_redraws_kept_rows_without_output, review

### R-4HZHE: The host frame follows pushed state

Beyond R-VBCAF: Because both the frame preference and the host's color come from the helm's pushes, a host appearance
change or a Settings write recolors an open session at once, without the session view making a read of its own. When the
session has a frame at all is R-VRV5Q.

enforced_by: test:attached/tests.rs::the_frame_takes_the_hosts_color_while_the_preference_is_on

### R-VRV5Q: The frame takes the host's identity color while the preference is on

Beyond R-VBCAF: A session's terminal re-reads its frame color whenever the pushed state changes (`frame_color` in
`chrome.rs`). It uses its host's identity color while the shared preference to color frames is on, and draws no frame
while the preference is off or unset, or while the session or its host is not listed.

enforced_by: test:attached/tests.rs::the_frame_takes_the_hosts_color_while_the_preference_is_on,
test:attached/tests.rs::a_terminal_opened_with_the_preference_on_is_framed

### R-K76XK: The frame never moves the grid

Beyond R-8DYB5: The frame (`host_frame` in `chrome.rs`) is a 4-pixel band inside the pane's padding in the host's tint
(the ordinary foreground for `default`, the matching `--host-icon-*` token otherwise), drawn under the grid's content,
so the grid neither moves nor shrinks and the terminal's background and palette stay as they are.

enforced_by: review

### R-8CCXS: A display pushed over its pointer is held back

Even a display that fits the window uncovered can be too tall to fit above or below the pointer (R-5V0FF). The layer
manager pushes it back over the pointer, taking the hover from the terminal. Clearing the hover then would close and
reopen the display every frame. When the terminal loses the hover with the pointer still inside the display's last drawn
bounds (`AttachedTerminal::display_covers_pointer`), it holds the display back until the pointer changes cells or a
newer file status takes over.

Those bounds can outlast a dismissed display. For web links and downloadable files alike, a click during this hold
advises enlarging the window only if the display was too tall beside the pointer where it opened
(`disclosure::too_tall_beside`). Otherwise it advises moving the pointer away and hovering again (R-7RPY1, R-FAJVX). A
file over the download limit gets the same hold but no explanation.

A refusal on a downloadable file also holds the display back. Keep the reason so even a second click of a double-click
explains the refusal. The hold ends when the pointer changes cells, output replaces the file link or a newer save or
copy status takes over. Check a replacement path afresh (R-HDDB6). A web address that replaces another never inherits
its advice either.

enforced_by: test:files/tests.rs::a_file_panel_held_back_over_its_pointer_explains_the_refusal,
test:files/tests.rs::a_hold_over_a_dismissed_file_preview_says_to_hover_again,
test:files/tests.rs::output_replacing_a_refused_file_checks_the_new_path,
test:files/tests.rs::a_held_back_over_limit_panel_refuses_nothing,
test:attached/tests.rs::a_link_that_replaces_an_oversized_one_is_not_blamed_on_the_window

### R-SZ05K: A loopback click needs a known destination at mouse down

Beyond R-47Y29: `Destination::admit_route` (`tunnels.rs`) decides for both surfaces. Locality comes from the session's
tunnel list, unknown until its first successful read.

For a remote session the display must name the host and port, offer a tunnel or say there is none, and have been
presented whole, again after a frame clips or covers it (R-E8249). A changed destination or hint host at release is
refused.

enforced_by: test:attached/tests.rs::a_loopback_click_needs_a_successful_tunnel_read,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_loopback_click_needs_a_successful_tunnel_read,
test:attached/tests.rs::a_tunnel_offer_arriving_mid_click_does_not_turn_it_into_a_tunnel,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_tunnel_reply_after_a_transcript_press_cannot_authorize_the_click,
test:attached/tests.rs::a_loopback_link_no_tunnel_can_carry_warns_and_refuses_a_cmd_click,
test:attached/tests.rs::a_tunnel_offer_needs_its_hint_in_the_painted_osc_panel,
test:attached/tests.rs::both_clicks_need_the_first_tunnel_hint_to_have_been_shown,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::both_clicks_need_the_first_tunnel_hint_to_have_been_shown,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_changed_tunnel_hint_invalidates_a_transcript_press
