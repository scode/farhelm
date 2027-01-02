+++
kind = "area"
scope = "Paste/drop uploads to the session host, pasted text as file, storage outside the workspace, cancel and failure semantics, typing never blocked, Desktop Quit interrupts transfers"
+++

# Attachments

This part is what happens when the user pastes or drops files, images or text into a session's terminal: what is
uploaded to the session's host, where it lands, how long it stays, and what the user sees when a transfer fails or is
cut off. It also covers when the desktop asks before quitting and what happens to transfers on quit.

## Summary

**What a paste or drop uploads**

- R-ZT4FW: Paste or drop into any session terminal is classified by flavor: file references first, then image data, then
  plain text; path-like text is still text.
- R-PGWZB: Pasted or dropped files and images are uploaded to the session's host and their host-side path is inserted at
  the cursor (or shown, when the terminal can't take it: R-FSQB0), or in a directly integrated agent's session attached
  as a removable chip to its own draft, kept separate from other messages during prompt recall (up to 32 per prompt,
  R-PRYFD).
- R-PRYFD: A directly integrated agent's prompt accepts at most 32 attachments, counting existing chips and outstanding
  uploads (those being checked or queued included); a drop or paste that exceeds the remaining slots is refused whole
  before uploading any file, with a visible warning that says how many files were refused and how many slots were free.
- R-DMFXM: The app refuses an ordinary terminal paste over 8 MiB of original clipboard UTF-8 before sending any text,
  names the limit and suggests Paste via file upload without uploading automatically. Otherwise pasted text loses ASCII
  controls except tabs and line breaks, subject to the separate input budget. A directly integrated agent's prompt
  editor takes pasted text as before. Paste via file upload intercepts text in either case (R-E2PP7).
- R-9A5T9: Dropped directories are rejected with a visible error in v1.
- R-6KW0W: Always intercept files and images, regardless of the agent's native paste handling. Even on the same
  computer, supply a separate copy so editing the prompt attachment leaves the original alone.

**Paste via file upload**

- R-E2PP7: **Paste via file upload** also uploads plain text as a temporary attachment with the exact UTF-8 bytes, named
  `pasted-<n>.txt`, and inserts the host path instead of the text (a chip in a directly integrated agent's session,
  shown instead when R-FSQB0 says so). Each terminal or chat numbers pasted text and images together across session
  switches until the window reconnects to the helm or the app restarts.
- R-MV5XQ: Paste via file upload is Shift+Cmd+V on macOS and Ctrl+Alt+V on Linux; it works from a focused terminal or
  directly integrated agent's surface, never reaches the program, and uploads once while held.
- R-Q3Z6C: The Mac app's Edit menu lists **Paste via File Upload**, enabled only while a terminal, the opening tab
  (R-8E0C9) or a directly integrated agent's surface has focus.
- R-5VAXZ: Under Paste via file upload, files and images upload as for an ordinary paste, and an empty clipboard does
  nothing.
- R-ZQQ17: A terminal or directly integrated agent's surface that is not connected, or whose program has ended, refuses
  Paste via file upload visibly, as it refuses files and images, rather than dropping the text. The same applies while
  Replace holds a live chat's prompt box read-only (R-DEXZZ).

**Where attachments live**

- R-3N6VC: Attachment files land in a per-session directory under the supervisor's own data area, never in the working
  directory. These temporary copies belong to the session.
- R-A24HN: Attachment files are removed when their session is deleted, even local copies. This includes Replace. Stop
  and Restart keep them. Delete can remove them before a later failure, with a visible error and no rollback.
- R-FGZ0Q: Neither Stop nor a supervisor start removes attachment files, even if its database (such as a restored older
  one) does not list the session; a start only finishes an interrupted Delete (detail).
- R-49MEY: Attachment bytes go client → helm → supervisor; there is no direct client-to-supervisor path, and the window
  only needs to reach the helm's machine.

**Transfers and their failures**

- R-FSQB0: An upload must not block typing in the terminal or prompt editor. When it finishes, the path goes at the
  current cursor position or becomes a chip on the receiving draft, even if set aside during recall or while the chat
  isn't shown. Typing an ordinary upload's path into a terminal neither scrolls a view the user has scrolled back nor
  clears a selection or ends a drag. If the terminal's agent reads waiting, its program has ended, it is unavailable or
  disconnected, or the user is on another session or tab, the path is shown instead of typed and stays until dismissed,
  with a Copy button except while the terminal is dimmed as unavailable.
- R-EDBS2: Upload failures must be visible and an attachment must never disappear silently. The strip announces each
  failure, refusal or shown path politely, leaving upload progress silent. Dismiss clears the messages without hiding or
  cancelling an upload in progress. In a terminal or chat, later clicks in the same sequence on Dismiss reach nothing
  the strip uncovered. The next independent click works immediately (R-6V6DF). If an ordinary file upload fails while
  the terminal or chat isn't shown or is dimmed under the unreachable-host card, a notice that stays until dismissed
  names the file and, if titled, the session, and says why the upload failed and whether the file may have been
  uploaded.
- R-DYVZK: File uploads continue in order across session and tab switches. Each interruption except Quit (detail) is
  reported once in the terminal or chat shown for its session, or else in a notice that stays until dismissed, naming
  the file and, if titled, the session. Both reports say whether the upload was sent. Grouped notices lead with the
  count and outcome for each group before naming every file. Files already sending may or may not have arrived. Files
  still queued were never sent. A dictated recording is kept instead (R-MC1DX).
- R-8QVF2: Before publication starts, ordinary staging cleanup applies; partial files must never become published
  attachments.
- R-632BV: An upload failure response must distinguish a definitely unpublished upload from one whose publication
  outcome is unknown.
- R-EH4TX: Cancelling, disconnecting (Quit included) or a disk-stage timeout during final publication may leave a
  complete attachment with no acknowledged path; stopping the wait does not roll back (known gap).
- R-Z73JE: An unacknowledged published file is an ordinary attachment kept until session deletion, not removed on
  startup or Stop; a retry may add another copy.
- R-ZG8YS: The attachment failure guarantee covers Farhelm's own failures and crashes; surviving a power loss or system
  crash right after upload is best effort.

**Desktop Quit and expected use**

- R-WP6AH: Before Quit, main-window close or Restart to update, name the sessions with unfinished input the user can
  find there and would lose, and allow cancellation. Show each full session ID with the last known title and host name
  when available, even under a filter. Protect nonblank draft text and current local message recovery on exit and on a
  Replace the user starts, even with confirmations skipped. An agent's Replace warns only on its card. Text written
  after the answer, or when no card is shown, can be lost (accepted gap). History alone never counts, even the last
  copy. On exit also protect draft attachments and partial answers. On those three exits, include in the same
  cancellable warning each nonblank first message the user edited in the launcher, even in a hidden field, during a
  pending launch or behind a dismissed notice. Exclude untouched template drafts. Count each message once across drafts
  and recovery. Without quoting input, say how many first messages the launcher holds, where to find them and which are
  still awaiting a launch result. Once confirmed, quit promptly without waiting for uploads or requests.
- R-W5BYY: Quitting the desktop app interrupts unfinished transfers rather than keeping the app open for them.
- R-ZBSXP: Ordinary cleanup of work interrupted by Quit still applies, with the accepted final-publication race; a
  completed attachment is not rolled back.
- R-KJ9BA: Agent sessions outlive the desktop app under the existing durability contract.
- R-254X4: Giant bulk uploads (such as 50 GB files) are not an expected attachment use case, yet no new numeric upload
  limit is imposed.
- R-80P3Q: Attachments let users refer to text, images, documents or audio in a prompt without making temporary files
  themselves. These copies need no extra labels, warnings or Save controls. Farhelm promises no permanent storage. Keep
  the recovery guarantees for unfinished input.
- R-EMQZT: Credential rotation is a separate operation from Quit and keeps its admission-only contract.

## Rules

### R-ZT4FW: Paste and drop are classified by flavor

This holds for any of a session's terminals, the agent's or a tab's. A file reference means an actual file object on the
clipboard or in a drag; pasted text that merely looks like a path is still text.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::precedence_is_files_then_images_then_text,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::pasted_text_that_looks_like_a_path_is_typed,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_drop_on_a_tab_reaches_only_that_tab

### R-PGWZB: Files and images are uploaded and their path typed

The client transfers the file to the session's host and inserts the resulting host-side path into the terminal input at
the cursor, so the agent picks it up with no manual copying. This holds for a remote session too: a Mac screenshot
pasted into a remote session's terminal puts the uploaded file's path at the cursor, and the agent (Claude, say) reads
the file.

A directly integrated agent's session has no terminal input to type into: the uploaded file's host path becomes a chip
shown when its draft is in the editor (R-1S9PD), removable until the prompt is sent, and the prompt carries it as an
attachment rather than as typed text.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_pasted_file_is_uploaded_and_its_host_path_typed,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_program_that_ends_during_an_upload_leaves_the_path_shown,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_dropped_file_rides_the_next_prompt_as_a_removable_chip,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_pasted_image_is_uploaded_under_a_generated_name,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::an_upload_lands_in_the_sessions_attachments_directory_at_the_reported_path,
review

### R-PRYFD: Attachment limit in directly integrated agent sessions

In a directly integrated agent's session, each prompt carries at most 32 attachment paths, matching the direct-agent
protocol bound (R-MQ6EB). Existing chips and outstanding uploads (including items being checked or queued) each occupy a
slot until the upload fails or its chip is removed. When a drop or paste exceeds the remaining slots, Farhelm refuses
the entire batch before uploading any file and shows how many files were refused and how many slots were free, so the
user is never left guessing which subset uploaded (desktop admission and layout details are in R-1S9PD).

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_file_past_the_bound_is_refused_by_the_count,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_drop_must_fit_beside_chips_and_outstanding_uploads,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::paste_shares_the_attachment_limit_and_removing_a_chip_frees_a_slot,
review

### R-DMFXM: Check terminal paste size before sending text

Measure the original clipboard text before filtering controls, normalizing line endings or adding bracketed paste
markers. Exactly 8 MiB passes this check. The terminal can still refuse input if the encoded bytes and earlier input
waiting for delivery exceed its budget. Never upload a refused paste automatically.

A paste into a terminal loses every ASCII control character (below U+0020, and U+007F) except tab, carriage return and
line feed, whether or not the program asked for bracketed paste. Text copied from elsewhere can hide one, such as
Ctrl+C, that makes a shell end the paste early and run what follows by itself. The two-byte C1 controls (U+0080 to
U+009F) stay. Keys the user types are not affected.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_paste_limit_counts_original_utf8_bytes,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::pasted_text_that_looks_like_a_path_is_typed,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_paste_puts_one_line_at_each_cursor,
test:crates/farhelm-supervisor/src/grid_input/tests.rs::a_paste_loses_its_hidden_control_characters,
test:crates/farhelm-supervisor/src/grid_input/tests.rs::a_dropped_control_character_changes_nothing_else_in_the_paste,
test:crates/farhelm-supervisor/src/grid_input/tests.rs::a_typed_ctrl_c_is_still_sent

### R-9A5T9: Directories are refused

enforced_by: test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_dropped_directory_is_refused_visibly,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_offer_replaces_the_lines_it_found_once_it_uploads_something,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_pasted_directory_is_refused_visibly

### R-6KW0W: Interception is unconditional

Editing the local copy leaves the original alone.

enforced_by: review

### R-E2PP7: Paste via file upload intercepts text too

Follow ordinary paste rules except for plain text. Upload its exact UTF-8 bytes as a temporary prompt attachment
(R-80P3Q) named `pasted-<n>.txt`, numbered with pasted images. Inserting the path keeps large blocks of text from
reaching the agent as typing.

Each terminal or chat has its own numbers. They continue when the user leaves the session and comes back, and start over
when the window reconnects to the helm or the app restarts.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_remounted_chat_continues_numbering_pasted_images,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::paste_numbers_survive_remount_and_reset_with_the_ui_session,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::the_chord_uploads_clipboard_text_once_and_types_its_path_instead,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_upload_shows_its_path_instead_of_typing_it_to_a_waiting_agent

### R-MV5XQ: The Paste via file upload chord

On Linux, Ctrl+Shift+V is ordinary paste. Holding the chord does not repeat the upload.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::the_chord_uploads_clipboard_text_once_and_types_its_path_instead,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_keymap_and_the_input_mapping_agree_on_terminal_keys,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::every_chord_the_table_shows_runs_the_action_its_row_names, review

### R-Q3Z6C: The Edit menu item

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_mac_menu_is_the_old_apps_with_no_close_window,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_menus_commands_are_handled_app_wide_and_the_edit_items_by_a_focused_field,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_edit_menus_copy_paste_and_select_all_reach_a_focused_terminal,
review

### R-5VAXZ: Files, images and an empty clipboard

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::paste_via_file_upload_treats_files_and_images_as_paste_does

### R-ZQQ17: A terminal that can't take input refuses visibly

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::replace_refuses_new_attachments_and_keeps_admitted_uploads,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::paste_via_file_upload_into_a_terminal_that_is_not_live_is_refused_visibly,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_terminal_whose_program_has_ended_refuses_files,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_file_dropped_on_a_closed_surface_is_refused, review

### R-3N6VC: Attachments stay out of the workspace

A drop must never silently add untracked files to the workspace.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::an_upload_lands_in_the_sessions_attachments_directory_at_the_reported_path

### R-A24HN: Delete removes attachments

Prompt copies (R-80P3Q) need no separate warning or recovery. Checkout files have their own lifetime.

Accepted gap: an explicit Delete can leave the session available for retry without its attachments.

enforced_by: test:crates/farhelm/tests/e2e/attachment_uploads.rs::deleting_a_session_removes_its_attachments_directory,
review

### R-FGZ0Q: Stop and start-up keep attachments

Only deleting the session removes them. If a crash interrupts a Delete that had already set the files aside, the next
start removes them if the database does not list the session (R-A24HN), and otherwise puts them back if it can. If the
supervisor starts with a database that does not list a session, for example an older one restored from a backup, that
session's attachment folder is kept and logged at every start. It stays until the user removes it, or until a database
that lists the session is restored and the session is deleted.

enforced_by:
test:crates/farhelm-supervisor/src/attachments.rs::reconciliation_keeps_the_attachments_of_unlisted_sessions,
test:crates/farhelm-supervisor/src/attachments.rs::reconciliation_removes_the_quarantined_attachments_of_deleted_sessions,
review

### R-49MEY: Attachments ride the existing edges

The window never needs to reach any machine but the helm's.

enforced_by: review

### R-FSQB0: Uploads never block typing

For a typical screenshot the transfer is imperceptible; that is an expectation, not a measured requirement. In a
directly integrated agent's session the prompt editor stays usable during the upload, and completion adds the chip to
its receiving draft (R-1S9PD), visible when that draft is shown.

Waiting is the status the session row carries, ignoring the blocked mark (R-3N5WK). Running, idle and unknown don't
withhold the path. A shell tab has no agent to wait. A path that was shown is not typed later. If the upload finished
while the user was on another session or tab, the path is shown when they come back. It stays through later uploads and
session switches until the user dismisses it or its session is gone (R-6YTCT). If they return before the upload ends,
the usual checks apply when it finishes.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::typing_goes_on_during_an_upload_and_the_path_lands_after_it,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_file_upload_keeps_the_selection_and_scroll_position,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_file_upload_during_a_drag_still_copies_on_release,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_file_path_suppresses_enter_for_a_queued_recording,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_returning_terminal_takes_only_the_path_that_arrives_after_return,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_returned_shell_that_has_never_been_shown_keeps_its_path,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_background_upload_joins_the_kept_draft_once,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_upload_that_lands_with_no_live_terminal_shows_its_path,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_program_that_ends_during_an_upload_leaves_the_path_shown,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_upload_shows_its_path_instead_of_typing_it_to_a_waiting_agent,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::copy_takes_the_raw_path_and_leaves_focus_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shown_path_survives_switch_reset_and_recovery,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_background_path_waits_for_dismiss_without_ever_being_typed,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_chat_copies_the_path_left_by_a_closed_shell,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_shell_tab_of_a_waiting_agent_still_gets_the_path

### R-EDBS2: Failures are visible

Each failure, refusal or shown path in a terminal's or a directly integrated agent's upload strip is announced politely
when it appears. Dismissing them doesn't cancel or hide an upload in progress. In a terminal or chat, later clicks in
the same sequence on Dismiss reach nothing the strip uncovered. The next independent click works immediately (R-6V6DF).
The `Attaching …` line is not announced. A line drawn anew, because the user came back to its tab or its session, it
moved to another terminal of its session or the window reconnected to the helm, may be announced again. A refusal shown
beside a directly integrated agent's prompt instead of in the strip (R-PRYFD, R-1S9PD) is readable but not announced.

A failure reported in a notice is never repeated in the strip. A failure the strip already showed stays there when the
user leaves. A dictated recording's failure is shown with the recording instead (R-MC1DX).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::each_failure_says_whether_the_file_was_attached,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::copy_takes_the_raw_path_and_leaves_focus_alone,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::tab_reveals_copy_and_dismiss_leaves_the_upload_running,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::dismiss_spares_a_path_that_has_not_been_drawn,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::repeated_clicks_on_upload_dismiss_leave_the_terminal_alone,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_fresh_click_while_the_terminal_is_hidden_ends_the_upload_dismiss_sequence,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_repeated_upload_dismiss_click_leaves_the_file_preview_usable,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::repeated_upload_dismiss_clicks_neither_open_nor_copy_the_chat_row,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_fresh_click_while_chat_is_hidden_ends_the_upload_dismiss_sequence,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::repeated_upload_dismiss_clicks_keep_the_download_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_repeated_upload_dismiss_click_leaves_the_chat_file_preview_usable,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::repeated_upload_dismiss_clicks_leave_the_chat_scrolled_up,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::dismiss_leaves_the_upload_and_returns_to_the_editor,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::with_no_helm_client_a_paste_fails_visibly,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_offer_that_uploads_nothing_keeps_the_earlier_lines,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_shown_failure_and_a_background_upload_outlive_their_terminal,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_invalid_path_pasted_before_a_tab_switch_reports_in_a_notice,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::identical_upload_failures_survive_reset_and_dismiss_separately,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_dimmed_terminal_reports_upload_failure_in_a_notice,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_parked_chat_takes_one_chip_and_reports_failures_in_notices,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_new_upload_failure_scrolls_into_view_in_a_full_strip

### R-DYVZK: A cut-off upload is reported

An upload is cut off when its session is deleted, replaced, retired or otherwise proven gone, when its shell tab closes
or the tab's shell exits, when the recovery card takes the place of the main terminal or chat it was started in, and
when the window resets. An upload started in a shell tab that stays listed goes on under the recovery card (R-S4T8H).
Quit cuts uploads off too and reports nothing (R-W5BYY).

Both reports say whether the upload was sent. Grouped notices lead with the count and outcome for each group before
naming every file. Files already sending may or may not have arrived. Files still queued were never sent. The notice
names the file and the session (when a nonempty title is available) and stays until dismissed. Separate interruptions
are each reported, even if they name the same file in the same session. If the open session settles without a terminal,
or on its recovery card, the window shows its pending upload interruptions. A dictated recording leaves no such report.
The recording is kept, with the reason (R-MC1DX, R-3J7J9).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_closed_tab_reports_its_cut_off_uploads_in_the_agent_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_returning_terminal_takes_only_the_path_that_arrives_after_return,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_background_recovery_card_spares_the_listed_shell_upload,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::retiring_a_background_session_interrupts_all_its_uploads,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_late_replace_interrupts_the_filtered_sources_upload,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_filtered_out_chat_keeps_its_upload_on_return_before_its_row,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_reports_open_and_background_uploads_once,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::interrupted_upload_batches_use_the_first_nonempty_title,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_long_upload_banner_wraps_and_scrolls_to_the_last_file,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::deleting_the_only_filtered_session_shows_interrupted_uploads_without_a_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_upload_the_recovery_card_cuts_off_is_reported_once, review

### R-8QVF2: Partial files are never published

enforced_by: test:crates/farhelm/tests/e2e/attachment_uploads.rs::an_upload_shorter_than_it_declared_publishes_nothing,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_storage_failure_mid_stream_aborts_the_transfer_and_publishes_nothing,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::startup_reconciliation_sweeps_staging_and_keeps_published_attachments

### R-632BV: Failure responses say whether anything may have landed

When the publication outcome is unknown, an error response must not claim that nothing was stored. This does not change
staging cleanup before publication, no-clobber publication, prompt desktop Quit (R-WP6AH), or the assumption of a
healthy local filesystem.

enforced_by:
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_dead_connection_fails_visibly_and_says_whether_an_upload_may_have_landed,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_refused_large_upload_keeps_the_reason_and_stops_sending,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_file_cut_short_mid_upload_fails_as_unpublished,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_marked_server_error_reads_as_not_published,
test:crates/farhelm-helm/src/uploads.rs::a_failure_is_marked_unpublished_only_when_that_is_known,
test:crates/farhelm-helm/src/client.rs::a_commit_that_was_never_sent_published_nothing,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::each_failure_says_whether_the_file_was_attached

### R-EH4TX: An abandoned publication may still land

Cancellation, disconnection (desktop Quit included) or a disk-stage timeout may stop waiting for the final publication
without stopping it, so a complete attachment may exist although the client never received its path. Stopping the wait
does not roll back publication, and there is no deduplication or background undo; R-Z73JE says what becomes of the file.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_cancelled_publication_can_leave_an_attachment_and_a_retry_copy,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_publication_that_outlives_its_bound_frees_the_session

### R-Z73JE: An unacknowledged file is an ordinary attachment

Retrying may create an additional copy under a different name.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_cancelled_publication_can_leave_an_attachment_and_a_retry_copy,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::startup_reconciliation_sweeps_staging_and_keeps_published_attachments,
review

### R-ZG8YS: Power loss is best effort

The guarantee covered is: failures are visible, nothing disappears silently, and no partial file is published. The same
allowance for downloads and checkouts is R-45469.

enforced_by: review

### R-WP6AH: Quit is prompt

Ask once for all affected sessions and launcher drafts, including those out of view. Judge each session as it would
appear on return. Count unsent draft text with non-whitespace content, including a draft set aside while browsing
history. Count a failed or unconfirmed message when the session indicates pending work or recovery, even in a group, and
the action would strand the only recoverable copy on the desktop. A missing listing alone does not establish loss.
Ignore ordinary saved queues and messages available only through prompt history. Minimized forms still count on app
exit. The question identifies the sessions without quoting the user's input. Use the current listing first. A remembered
title may predate a rename. Keep the ID even when both names are known. Cancelling keeps the app open, including on
Restart to update.

In the launcher, Undo to the loaded text leaves it untouched. A submitted recovery copy still counts regardless of draft
origin. Count the same submission and its unchanged form once, a changed draft separately. A pending launch can succeed
just after the warning. Don't promise Copy while waiting or imply that quitting cancels the launch.

With nothing at risk, or once the user confirms, quit promptly. Interrupting in-flight work is intentional. Never add a
grace period for uploads or requests.

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::unfinished_input_guards_each_user_exit,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::quit_names_filtered_sessions_and_follows_renames,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::a_reset_forgets_filtered_exit_labels,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::edited_first_message_guards_each_user_exit,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::restart_needs_fresh_consent_after_a_launch_refusal,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_exit_warning_outlives_a_launcher_that_hides_under_it,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::exit_loss_follows_edits_to_a_loaded_prompt,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::exit_loss_keeps_equal_drafts_on_different_forms,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::exit_loss_counts_an_unidentified_submission_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::recovery_protects_messages_while_the_last_status_is_unreliable,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::filtering_preserves_the_last_queue_and_launch_recovery_offer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::a_return_in_history_stops_warning_after_the_notice_retires,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::skipped_replace_ignores_history_and_blank_input

### R-W5BYY: Quit interrupts transfers

R-WP6AH is the fuller rule.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::quitting_starts_no_upload_for_a_queued_recording, review

### R-ZBSXP: Cleanup after Quit

The final-publication race is R-EH4TX.

enforced_by: review

### R-KJ9BA: Sessions outlive the desktop app

Quitting the desktop app does not end agent sessions.

enforced_by: review

### R-254X4: No numeric upload limit

Quit interrupting a giant upload is acceptable because such uploads are not an expected use.

enforced_by: review

### R-80P3Q: Attachments are temporary prompt inputs

A screenshot can go straight into a prompt. Expect ordinary inputs without imposing a numeric limit (R-254X4). Upload
errors stay visible (R-EDBS2). Undelivered recordings keep their recovery guarantee (R-3J7J9).

enforced_by: review

### R-EMQZT: Credential rotation is not Quit

The prompt-Quit rule does not change credential rotation.

enforced_by: review
