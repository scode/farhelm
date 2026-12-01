+++
summary = "The sidebar's session list and host rail: rows, status marks, selection, filters, marking and bulk actions, pins and groups, hold, quick switcher, attention list, the row operations (Stop, Restart, Replace, Delete, environment Delete, rename), and checkout trash (the header's Trash button and cue, archive reads, the Trash dialog)."
depends = ["crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/templates"]
wire_depends = ["crates/farhelm-helm/src/ui_channel"]
implements = ["session-list","session-status-row","session-view","sessions-lifecycle","sessions-restart","sessions-delete","destructive-consent","checkouts-trash","hosts-ui","desktop-chrome-and-ui","environments-sandbox-sessions","environments-containers","settings-and-preferences","keyboard-focus","templates-quick-launch","launch-agent-options","launcher-flow","notifications-alerts","notifications-notices"]

[[owns]]
path = "crates/gui/farhelm-gui/src/session_list.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash.rs"
tag = "move"
reason = "root file of the former trash module, merged into session_list; moves under crates/gui/farhelm-gui/src/session_list/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash/cue.rs"
tag = "move"
reason = "checkout trash in the GUI (merged into session_list); trash/ moves under session_list/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash/cue/tests.rs"
tag = "move"
reason = "checkout trash in the GUI (merged into session_list); trash/ moves under session_list/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash/dialog.rs"
tag = "move"
reason = "checkout trash in the GUI (merged into session_list); trash/ moves under session_list/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash/dialog/tests.rs"
tag = "move"
reason = "checkout trash in the GUI (merged into session_list); trash/ moves under session_list/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash/listing.rs"
tag = "move"
reason = "checkout trash in the GUI (merged into session_list); trash/ moves under session_list/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash/listing/tests.rs"
tag = "move"
reason = "checkout trash in the GUI (merged into session_list); trash/ moves under session_list/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/trash/tests.rs"
tag = "move"
reason = "checkout trash in the GUI (merged into session_list); trash/ moves under session_list/ later"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "one rule per ledger obligation (trash reads and deletes, pins and drags, the quick switcher and naming dialogs), most with short details; the summary share runs over 26%"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "user-visible trash, attention and Replace behavior moved here from INTERNALS so --part routes it; splitting needs submodules (trash, host rail, row operations), a redesign left to the maintainer"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "one rule per ledger obligation with short details; the summary share runs over 28%"
+++

# Session list: contract

What other parts of the desktop app, and the helm on the other side of the UI channel, may rely on from the sidebar's
session list, its attention list and the checkout trash it shows. The list's product promises are in the root product
parts it implements; this file holds the boundary facts and the gaps a caller or a test can observe.

## Summary

**Rows and status**

- R-SH1ET: The helm serves the whole capped fleet, the store holds all of it, and every row is reachable by scrolling:
  no paging, cursors or incremental listing (whether rows are built whole is the open question on R-WA74T).
- R-FPE95: Whether assistive technology and the test bridge may see only the session-list rows currently drawn, as they
  do today, is undecided (open question).
- R-12H9H: A blocked session reads as waiting only through `SessionRow::effectively_waiting` on the status surfaces
  (list in detail); lifecycle guards (Restart's working question R-ZHVGQ, Replace, Delete, Suspend) read the raw
  supervisor status, so a blocked mark never counts there.
- R-B7W3Y: The `switch` signal is sent only from the user's own switch, only while the window is active, and only for a
  row that reads as waiting; it is best effort on the UI channel's unordered lane.
- R-Y97EV: When a session's locality is unknown, its row's host-mark slot stays blank.

**Attention list**

- R-VBSGD: The attention list and the host rail read every host fact from the same source, per frame.
- R-J2DFA: Always update requests the displayed Update rows, then saves the same automatic-update preference the
  Settings switch saves.
- R-EQYJ5: Beyond R-JPHQX (resume and tunnel failures) and R-4S0RT (a sandbox being deleted or failing deletion is
  shown): for a container, or beyond what R-4S0RT shows for a sandbox, whether a stopped or failed-to-delete environment
  and undelivered credentials are problem rows, and an environment being destroyed a working "Deleting" row, is
  undecided (open question).
- R-936S3: Dismissing the attention list hides only optional Update rows, until a host outside the dismissed set gains
  an update or a reset shows them again; whether a helm build change also ends it is undecided (open question).
- R-DKCFE: The attention list's rows scroll within at most 280 px or 45% of the column height, keeping its heading and
  header actions reachable.
- R-1WSEW: The attention classifier treats a routine lifecycle transition as neither a Problem nor an Update;
  independent provisioning progress and unseen setup warnings keep their precedence.

**Checkout trash**

- R-GV0F6: Trash notices arrive through the pushed `Notices` collection; the trash mounts no timer or channel of its
  own; changes made through another helm are noticed on first connection, on reconnect, or when the dialog opens.
- R-MM3BQ: The archive cue wiggles the trash can (R-TC7V5); whether the row's outline first flies into the can, which it
  does not today, is undecided (open question).
- R-63DS4: A host whose last good listing says `removing` is reread every 3 s until it says otherwise, only that host
  and never while a read is out; whether a failed read ends the rechecks is undecided (open question).
- R-61PDF: Unknown host counts stay unknown; the global cleanup needs settled listings from every reachable host and
  refuses a host above the 10,000-ID batch limit.
- R-TJJMT: An immediate single-entry delete freezes only that ID and host incarnation, needs an eligible full host
  listing, and has no confirmation.
- R-ERKQK: Each host gets one frozen batch run independently in the operation store; a confirmed bulk delete closes the
  dialog at once and the work outlives it, while an entry Delete keeps the dialog open.
- R-BTF02: On a capable host, accepted IDs stay listed and counted as removing, old failures cleared, until a later
  listing confirms them gone; older hosts remove them optimistically (details in detail).
- R-3N7MJ: A row's Retry uses Delete's single-ID selection and guards; queued or running rows offer no second action; a
  change in a row's failure text or time starts the settle pause on every Delete.
- R-E07VN: Only the persistent trash icon turns upside down and bobs while requests are pending or a connected host's
  last listing reports removal, never under Reduce Motion; its tooltip names the hosts freeing space and retained
  issues.
- R-Y84VP: Opening the Trash dialog does not clear issues; a later success clears only its own IDs' issues, and new
  per-ID diagnostics replace older ones for the same IDs.
- R-77RVK: A delete answer that is not a cleanup report becomes one dialog notice naming the IDs sent, shrunk by later
  reports that confirm or diagnose them; a newer unconfirmed result takes over its IDs.
- R-B2D43: A successful host-registry read prunes trash notices only for hosts it no longer lists; disconnection or an
  unreadable registry keeps them, and a late answer for a removed host leaves nothing.
- R-Y8BEK: A lost trash-delete reply warns that some folders may already be deleted while other hosts continue; Close
  and Escape stay available during deletes.
- R-TC7V5: The archive cue wiggles the trash can when this window's session Delete reports an archived checkout, through
  ticker steps, never under reduced motion.

**Row operations**

- R-5939G: Row, header and bulk Stop derive both guards from the same displayed snapshot, independently: showing no tabs
  sets the tab guard, showing an ended agent sets the agent guard, whether the question was answered or skipped.
- R-M29V6: Plain Replace asks the shared YOLO question; its guarded answer sends the existing Replace-with request with
  the original host incarnation, the Delete guard and a Guarded permission selection.
- R-GR8HA: The guarded Replace answer reads the source's title and directory from the current listing when answered: a
  concurrent rename can carry over, and the directory stays fixed for that session.
- R-WCVME: If, before the YOLO answer, the source leaves the listing, moves to another host or its saved launch changes,
  the desktop sends no guarded Replace and records the note asking the user to choose Replace again.
- R-GX1XF: The desktop app's Replace with sends no `intent_key`.
- R-P529B: The desktop deletes an environment's session with `?delete_environment_session=true`; on the 504 that says
  Delete carries on, it drops the pending operation and follows pushes, offering no immediate whole-environment Delete
  and no late count.

## Rules

### R-SH1ET: Every row stays reachable

Beyond R-H5R6G: Row virtualization (R-WA74T) changes none of this.

enforced_by: test:list_tests.rs::only_the_rows_in_view_are_drawn_and_scrolling_reaches_every_row

### R-FPE95: What assistive technology and the test bridge see

open-question: I0086.3: "Because rows are virtualized, assistive technology and the test bridge see only the rows
drawn." P0285.1 (R-H5R6G): "The list is served and rendered WHOLE ... a client receives one array and renders all of
it." The code today draws only the rows in view and a few beyond
(list_tests.rs::only_the_rows_in_view_are_drawn_and_scrolling_reaches_every_row), so off-screen rows are absent from the
accessibility tree and the test bridge. I0086.2 holds that the product promise (no paging, whole fleet held, every row
reachable, R-SH1ET) is unchanged; whether "rendered" means drawn is for the maintainer. Other side: R-H5R6G. Old
precedence, not a resolution: under I0001.2 (now R-STXSN) the product spec governs observable behavior, which favours
P0285.1's side (the list is rendered whole), unless "rendered" does not mean drawn, as I0086.2 argues.

enforced_by: review

### R-12H9H: Status surfaces read effective waiting; lifecycle guards read the raw status

Beyond R-3N5WK: The surfaces that ask `effectively_waiting`, and nothing else does:

- the row's live mark (`status::live` in `status.rs`), which every surface that draws a status asks, the collapsed
  group's mark included;
- a mute's bell after the title (`after_title` in `mute.rs`);
- the local status filter (`Status::shows` in `filters.rs`), which must agree with the helm's;
- the status the sounds' owner hands the sound rules (`crates/gui/farhelm-gui/src/sounds/owner.rs`; the rules themselves
  are unchanged).

A blocked agent that its supervisor reports working therefore still gets Restart's question.

enforced_by: test:blocked_tests.rs::a_blocked_live_or_unclassified_row_draws_the_waiting_mark,
test:blocked_tests.rs::a_muted_blocked_row_keeps_its_red_dot_with_the_bell_after_its_title,
test:filters/tests.rs::a_blocked_row_shows_under_waiting_and_never_under_running_or_idle,
test:groups_tests.rs::a_blocked_member_raises_its_collapsed_groups_mark_to_waiting, review

### R-B7W3Y: When the switch signal is sent

Beyond R-ZXCRA: The user's own switch is `selection::switch_to`: a row's click or keyboard press, or a quick switcher
pick; never an automatic choice, or a launch or Replace opening its new session. The window counts as active when
`ticker::is_active` says so. Ordinary switching therefore sends nothing. The signal is an ordinary router command (no
typed command API), best effort like the seen mark.

Why: A switch to a row that does not read as waiting would withdraw nothing: an alert is held only for a waiting or
blocked session, and awareness before an alert's start does not count.

enforced_by: test:blocked_tests.rs::the_users_switch_to_a_blocked_session_tells_the_helm,
test:blocked_tests.rs::no_attention_from_an_inactive_window_or_an_automatic_choice,
test:blocked_tests.rs::a_quick_switcher_pick_of_a_blocked_session_the_sidebar_lacks_tells_the_helm

### R-Y97EV: An unknown locality draws no host mark

enforced_by: test:row_marks_tests.rs::an_unplaced_row_draws_no_host_mark_and_keeps_its_slot

### R-VBSGD: The attention list and the host rail read one source

The attention list (`attention.rs`) reads every fact per frame from `crates/gui/farhelm-gui/src/hosts/status.rs`, which
the host rail reads too.

enforced_by: review

### R-J2DFA: Always update saves the same preference as Settings

Beyond R-4NQ49: The header's Always update requests those same displayed rows, then saves automatic remote-host updating
under the preference row's key as the Settings switch saves it, so a later choice on either surface supersedes it.

enforced_by: test:attention/tests.rs::always_update_asks_for_the_displayed_hosts_and_the_preference

### R-EQYJ5: Environment hosts' own problems in the attention list

Common ground: an environment host's failed resume and failed tunnels are problem rows (R-JPHQX), and while a sandbox is
being deleted, or after its deletion failed, the sidebar attention area shows it (R-4S0RT).

open-question: I0786.4: "A sandbox or container host's own problems (a failed resume, a stopped or failed-to-delete
environment, undelivered credentials, failed tunnels) and its deletion as work going on are not classified yet: they
wait for the environments work." P0300.1 (R-JPHQX) names only "a environment resume or tunnel failure" among the
environment conditions of problem rows. The code today classifies all of them (`classify` and `problem_words` in
`attention.rs`): "Resume failed", "Stopped", "Deleting failed", "Credentials not delivered" and "Tunnels failed" are
problem rows, and an environment being destroyed is a working "Deleting" row. Which of the conditions beyond R-JPHQX and
R-4S0RT the attention list must show is for the maintainer. Other side: R-JPHQX. Old precedence, not a resolution: under
I0001.2 (now R-STXSN) the product spec governs observable behavior, and P0300.1 names no environment condition beyond
resume and tunnel failures; neither old text makes the further conditions the code shows problem rows, beyond P0158.6
(R-4S0RT) having the sidebar attention area show a sandbox's deletion and its failure, without naming the kind of row.

enforced_by: test:attention/tests.rs::environment_phases_have_their_rows_and_routine_ones_none, review

### R-936S3: Dismissal hides only optional Update rows

Beyond R-M8TK3: Problem, Working and required rows stay visible. The dismissal lives only in the UI session's memory.

open-question: P0303.2 (R-M8TK3): "hides those reminders until a host outside the dismissed update set gains an update
or the helm build changes." I0787.3: "until a host outside the set that had an update at the dismissal gains one ... It
belongs to the UI session, so a reset shows the reminders again" (no helm-build condition). The code today has no
helm-build condition: the UI channel reports no helm build, so a dismissal lasts its UI session (`attention.rs` module
docs). Other side: R-M8TK3. Old precedence, not a resolution: under I0001.2 (now R-STXSN) the product spec governs
observable behavior, which favours P0303.2's side (a helm build change ends the dismissal).

enforced_by: test:attention/tests.rs::dismissal_hides_only_optional_updates_until_a_new_host_has_one

### R-DKCFE: The attention list is bounded

The rows scroll inside the list, which is at most 280 pixels or 45% of the column high (`MAX_HEIGHT` and `MAX_SHARE` in
`attention.rs`), leaving its heading and header actions reachable.

enforced_by: test:attention/tests.rs::many_rows_scroll_inside_a_bounded_list

### R-1WSEW: Routine lifecycle transitions are not attention rows

enforced_by: test:attention/tests.rs::environment_phases_have_their_rows_and_routine_ones_none, review

### R-GV0F6: Trash notices come through pushed Notices

Trash notices arrive in the helm's pushed `Notices` collection like every other notice, so no timer or channel of the
trash's own is mounted. Changes made through another helm are noticed when the window first sees a host's connection, on
reconnect, or when the dialog opens and measures every connected host (`sync` and `open` in
`crates/gui/farhelm-gui/src/trash.rs`).

enforced_by: test:crates/gui/farhelm-gui/src/trash/tests.rs::reads_follow_each_hosts_connection_and_trash_epoch_only

### R-MM3BQ: The archive cue's row flight

open-question: P0198.1 (R-Z7E2H): "the row's dashed outline flies into the trash, which then wiggles briefly." I0424.15:
"the row outline's flight into the can is not built yet, waiting for an overlay above the sidebar that only the layer
manager may draw." The code today plays only the wiggle (`crates/gui/farhelm-gui/src/trash/cue.rs`). Other side:
R-Z7E2H. Old precedence, not a resolution: under I0001.2 (now R-STXSN) the product spec governs observable behavior,
which favours P0198.1's side (the outline flies into the trash).

enforced_by: review

### R-63DS4: Only a host that is removing is rechecked

Beyond R-P4KQX: A host whose last successful listing says `removing` is read again every three seconds until a
successful listing says otherwise. Only that host is rechecked, and not while a read of it is outstanding. A failed read
keeps the last removal report (R-P4KQX). A settled delete reads its host again, with the exceptions in R-RN38S.

open-question: I0423.2 says "A failed read keeps the last removal report and ends the rechecks until the host's trash
epoch moves, it reconnects or the dialog opens." P0197.2 says the window rechecks those hosts "every few seconds until
they report completion". Today the code pauses after a failed read until the epoch moves (R-BYVTG), the host reconnects
or the dialog opens. Does a failed read stop the automatic rechecks? The other side is R-HHXP7. Old precedence, not a
resolution: under I0001.2 (now R-STXSN) the product spec governs observable behavior, which favours P0197.2's side
(rechecks every few seconds until the hosts report completion).

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::only_a_host_freeing_space_is_rechecked_until_it_reports_completion,
test:crates/gui/farhelm-gui/src/trash/tests.rs::a_failed_recheck_ends_the_rechecks_until_the_trash_epoch_moves, review

### R-61PDF: Global cleanup needs every reachable host settled

Beyond R-ADFJ2: Unknown host counts stay unknown. The global cleanup requires successful, settled listings from every
reachable host, and refuses a host above the protocol's 10,000-ID batch limit rather than silently omitting it.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::delete_all_batches_every_reachable_host_and_waits_on_any_unsettled_one,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::delete_all_waits_for_every_reachable_host

### R-TJJMT: An entry's own delete

Beyond R-HVZFM: An immediate single-entry delete freezes only that checkout's ID and its host incarnation at click time,
requires the full host listing to be eligible, and uses the same dispatch and completion path, without a confirmation.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::an_entry_delete_selects_one_listed_checkout_only_under_the_hosts_guards

### R-ERKQK: One frozen batch per host, outliving the dialog

Beyond R-3Q9K1: Each host receives one frozen batch, with independent host tasks. Confirmed bulk submission sends those
requests and closes the modal at once; the requests run as work in the operation store under each host's trash key, so
closing the dialog does not end them. An entry Delete leaves the dialog open, and closing it does not cancel the
accepted request.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::delete_all_sends_one_frozen_delete_per_reachable_host,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::closing_the_dialog_leaves_a_running_delete_to_finish

### R-BTF02: Accepted IDs stay listed as removing

Beyond R-548ED: A capable host's accepted IDs stay in the local listing, count and size totals as removing, with any old
failure cleared, until a later listing confirms absence. Older hosts keep optimistic removal on the receipt. A capable
acceptance marks the host as removing, including for an accepted diagnostic-only ID, so a failed read right after can
retain that report. If a read issued after the delete has already succeeded and no refresh is outstanding, that listing
supplies the removal state.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::an_accepted_delete_keeps_a_capable_hosts_row_removing_until_a_later_listing

### R-3N7MJ: Retry is Delete for one row

The row's Retry uses the same single-ID selection and guards as Delete; queued or running rows offer no second action. A
change in a row's failure text or time can move other rows' Deletes, so it starts the dialog's settle pause on every
entry's Delete.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_failed_removal_offers_retry_through_the_same_delete,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::rows_moving_pause_every_entrys_delete

### R-E07VN: Only the trash icon bobs

Beyond R-G5X23: Only the persistent trash icon turns upside down and bobs while requests are pending or a connected
host's last listing reports removal, with stepped timing within the looping-indicator cap, the universal inactive-window
pause, and no animation under Reduce Motion. Its tooltip names the hosts freeing space and independently discloses
retained cleanup issues.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::the_can_bobs_while_space_is_freed_and_stands_still_under_reduced_motion

### R-Y84VP: Issues are cleared only by their own IDs

Refines R-3Q9K1.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::a_delete_answer_settles_only_its_own_checkouts_notices,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_refused_delete_stays_visible_on_the_next_opening

### R-77RVK: An answer that is not a report becomes one shrinking notice

An answer that is not a cleanup report becomes one dialog notice naming the IDs its delete sent. A later report shrinks
it by the IDs it confirms removed or answers with a per-ID diagnostic; unrelated successes leave it intact. A newer
unconfirmed result takes its IDs out of earlier unconfirmed notices and leaves refusals alone (`record_outcome` in
`crates/gui/farhelm-gui/src/trash/listing.rs`).

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::a_bulk_delete_answer_is_one_notice_that_later_reports_shrink

### R-B2D43: Notices go only when a readable registry drops their host

Refines R-4D4AN.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::notices_go_only_when_a_readable_registry_drops_their_host

### R-Y8BEK: A lost reply warns and the dialog stays closable

Refines R-RDTK2.

enforced_by: review

### R-TC7V5: The archive cue wiggles the can

Beyond R-Z7E2H: The archive cue (`crates/gui/farhelm-gui/src/trash/cue.rs`) wiggles the trash can when this window's
session Delete reports that it archived a checkout, through ticker steps, and never under reduced motion.

enforced_by: test:crates/gui/farhelm-gui/src/trash/cue/tests.rs::a_confirmed_archive_from_this_window_wiggles_the_can,
test:crates/gui/farhelm-gui/src/trash/cue/tests.rs::reduced_motion_or_a_hidden_button_plays_nothing

### R-5939G: Stop derives its guards from the displayed snapshot

Refines R-7KJS4.

enforced_by: test:lifecycle_tests.rs::stop_asks_only_about_tabs_and_carries_what_its_row_showed,
test:bulk_tests.rs::marked_stop_sends_the_drawn_no_tabs_guard,
test:lifecycle_tests.rs::skipped_confirmations_stop_and_replace_on_the_click_with_their_rows_guards, review

### R-M29V6: Plain Replace's guarded answer

Refines R-QK6P5.

enforced_by: test:lifecycle_tests.rs::guarded_answer_replaces_with_the_saved_choices_and_delete_guard

### R-GR8HA: The guarded Replace reads the current listing

enforced_by: review

### R-WCVME: A source that changed before the answer gets a note, not a Replace

enforced_by: test:lifecycle_tests.rs::guarded_answer_leaves_a_note_if_the_source_left_the_listing, review

### R-GX1XF: Replace with sends no intent key

See `replace.rs`.

enforced_by: review

### R-P529B: Environment session Delete on the wire and after a 504

Beyond R-6T8VQ: The request is `DELETE /api/sessions/{id}?delete_environment_session=true` (`environment_delete.rs`). A
timely success can show the remaining-session count and any cleanup notice.

enforced_by: test:environment_delete_tests.rs::each_lane_sends_its_own_flag_as_environment_delete_work,
test:environment_delete_tests.rs::a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows, review
