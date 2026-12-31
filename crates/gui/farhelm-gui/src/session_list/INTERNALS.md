# Session list: internals

Rules for the list, session pane and checkout trash (`../trash.rs` and `../trash/`).

## Summary

**Following the store**

- R-RXT95: The session list follows the current store through `session::observe_current` and keeps its per-session state
  in `PerSession`; what the session pane follows to decide what it mounts is R-75PZX in the pane's INTERNALS.

**Rows**

- R-WA74T: The session list builds and draws only the rows in view and a few beyond its edges, and every row stays
  reachable by scrolling (R-SH1ET).

**Checkout trash reads and deletes**

- R-921RW: The window reads each connected host's trash independently: without sizes for the button's count, with sizes
  while the dialog is open, and every connected host when the dialog opens.
- R-BYVTG: A per-host in-memory Trash epoch advances on accepted cleanups, archiving Deletes and Replaces, and notice
  changes; only its change makes the window reread an idle host.
- R-MF0AN: The window keeps each host's newest trash read, keyed by host and connection incarnation, and drops older
  answers; nothing is read or dropped while the host registry is unreadable; a failed host-list refresh is disclosed,
  not taken as proof of reachability.
- R-HYK37: Trash confirmations freeze the deduplicated IDs and observed host incarnations; diagnostic IDs can be
  selected for forgetting while every diagnostic stays visible.
- R-D4W55: Before a trash delete is dispatched the window checks the host's operation key is free, no other trash delete
  of its own runs, and the connection is the one confirmed; a refused press sends nothing.
- R-RN38S: A settled trash delete rereads its host unless a read went out since; a delete answered with a host timeout
  (504) gets no read, and the epoch a late acceptance advances triggers it instead.

**Pins, groups and drags**

- R-N9KH1: The sidebar partitions the listing into global pins, groups and the ungrouped tail, and each expanded group
  reuses the global pins' partition, leading-run and separator code.
- R-DJ60X: The display hold captures the uncollapsed layout and projects from it: held rows keep their bands and slots,
  new rows append at the bottom, disappeared rows go at once (details in detail).
- R-JJYBY: Move up and Move down share menu actions, focus return and relative placement for pins and group headers;
  missing or mixed pin positions withhold pin moves.
- R-XNTH2: Group headers, pins and unpinned sessions share the grip's pointer capture, focus and Escape rules.
- R-58WSP: Drag targets (insertion bands and membership targets) are projected from the held layout and clipped to the
  viewport, with fixed fallbacks for empty areas (list in detail).
- R-CGSJ0: A marked drag carries the visible marked set at the press, offers only membership targets when carrying
  several, rechecks rows at the drop, and leaves marking intact.
- R-C4JFM: A batch drop holds accepted rows in the operation store and sends one membership request per reply within the
  channel's command bound; pin drops name the expected source area.
- R-F23P4: A successful cross-area drop moves the held slot on the helm's reply, which comes after the helm pushed order
  and membership (placement rules in detail).
- R-1S0AG: A lifted drag edge-scrolls in bounded steps and resamples its targets; losing capture, the list, or the
  source's movability cancels it without a write.
- R-1NXGE: The row body's Shift sweep uses the grip's drag owner, capture and edge deadline, and applies Shift+click's
  range rule over the full displayed order.
- R-XHXP5: A native Shift-press click is admitted only if released before the sweep reaches another row; a released or
  cancelled sweep leaves no click, and cancelling restores the marks kept at the press.
- R-KBJZH: Row and marked menus share one destination submenu; group naming reuses the session Rename editor; collapse
  saves through the queued preference writer with one key per group.

**Marked actions**

- R-J664B: On the marked bar and combined menu, Stop, Delete, Restart/Replace, Stop and suspend, Suspend and Resume need
  a fresh click if the action, targets, availability or consequences change on screen during a press. Even a title
  change can cost a click. Before redraw, live checks may narrow the shown offer but never widen it.

**Quick switcher and naming dialogs**

- R-GKGJR: The switcher uses registry host marks and names with its own listing. Keep the selection by identity. If it
  disappears, keep the query and any refusal. Select nothing until an edit, row click or arrow (R-4F4BY). Up and Down
  select the rows before and after the lost slot respectively, clamped at the ends.
- R-VWVKA: Quick switcher rows reuse the sidebar's harness mark, status mark and activity-age formatter.
- R-W1Z0F: The quick switcher holds the ticker's wall clock only while an activity age is visible.
- R-XDDVD: The quick switcher and the template list share the dialog frame's control header and footer; the frame's
  height is capped and only the matches scroll.
- R-F876Z: Session Rename and the group naming dialogs use the dialog frame's control header, as the quick switcher and
  template list do.
- R-XTJN0: In naming dialogs the field and Close are laid out in reversed child order, so Close is drawn at the field's
  right and the keyboard keeps its Close-first traversal (Close, field, the body when it shows, Cancel, Save).
- R-Q7T27: Session Rename reads its context line from the current store row, with the host's name completed from the
  host registry, and draws it in the header's detail slot.
- R-NNG26: A naming dialog's body appears only for an escaped current title (when escaping changes it), unavailability,
  sessions that New group will leave out (R-YF39B), a refusal, or the waiting message or late result of a rename past
  the 20-second host reply bound. The body scrolls that content.
- R-4THBT: A naming dialog opened before its session row arrives shows the supplied draft at once and adds the context
  line when the row arrives.

## Rules

### R-J664B: A held click cannot accept a changed action

A first terminal tab changes what Stop can close even with confirmations skipped (R-X4PSX). A row already restarting or
being replaced stays out of this press (R-QJK5S). If an eligible marked row was shown with an activity check in
progress, its whole host stays out of this press even if the check finishes before redraw. An unchanged redraw keeps the
press.

enforced_by: test:bulk_tests.rs::marked_bar_stop_requires_a_fresh_click,
test:bulk_tests.rs::marked_menu_stop_requires_a_fresh_click,
test:bulk_tests.rs::marked_bar_delete_requires_a_fresh_click,
test:bulk_tests.rs::marked_menu_delete_requires_a_fresh_click,
test:bulk_start_tests.rs::a_held_bar_click_cannot_turn_restart_into_replace,
test:bulk_start_tests.rs::a_held_menu_click_cannot_turn_restart_into_replace,
test:bulk_start_tests.rs::the_bar_keeps_a_just_refused_restart_out_until_redraw,
test:bulk_start_tests.rs::the_menu_keeps_a_just_refused_restart_out_until_redraw,
test:bulk_start_tests.rs::the_bar_needs_a_fresh_click_to_include_a_refused_restart,
test:bulk_start_tests.rs::the_menu_needs_a_fresh_click_to_include_a_refused_restart,
test:bulk_environment_tests.rs::marked_environment_clicks_need_the_same_offer,
test:bulk_environment_tests.rs::a_finished_check_needs_a_fresh_click_after_presentation,
test:bulk_environment_tests.rs::a_check_that_finishes_before_redraw_stays_out_of_the_press, review

### R-RXT95: Who follows the current store

The session list follows the store through `session::observe_current` and keeps the rest of its per-session state in
`PerSession`. The session pane's half of this rule, which store and connection state decide whether it mounts terminals,
is R-75PZX in `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`, beside the pane it binds.

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::per_session_state_reads_back_only_under_the_ui_session_it_was_written_in,
test:crates/gui/farhelm-gui/src/session_tests.rs::per_session_state_reads_nothing_while_the_window_is_inert, review

### R-WA74T: Only the rows near the view are built

The session list builds only the rows in view and a few beyond its edges, through GPUI's variable-height `list`
(`crates/gui/farhelm-gui/src/session_list.rs` module docs); scrolling builds the others. The store still holds the whole
list (R-SH1ET), and what assistive technology and the test bridge see follows from this (R-FPE95).

Why: An uncached view re-renders on every window redraw, and the running pulse and the terminal's cursor blink redraw
the window several times a second, so building every row costs idle CPU in proportion to the fleet.

enforced_by: test:list_tests.rs::only_the_rows_in_view_are_drawn_and_scrolling_reaches_every_row

### R-921RW: Each host's trash is read on its own

The window reads each connected host's trash independently (`crates/gui/farhelm-gui/src/trash.rs`): without sizes for
the button's count, and with sizes while the dialog is open. Opening the dialog reads every connected host.

enforced_by: test:crates/gui/farhelm-gui/src/trash/tests.rs::reads_follow_each_hosts_connection_and_trash_epoch_only,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::opening_measures_each_reachable_host_and_starts_on_footer_close

### R-BYVTG: The trash epoch is the only reason to reread an idle host

A per-host in-memory Trash epoch advances on an accepted nonempty Delete or Retry, on a session Delete or Replace that
archived a checkout, and on a recorded notice change, before the fleet wake. An archive wakes the fleet even if a
previous refresh has already removed the session row. Hosts listings carry the epoch; only its change makes the window
read an idle host again, so a cleanup the window did not start (for example a session Delete from the command line, or
an agent that archived a checkout) is still read and its removal rechecked. Ordinary pushes do not themselves read
Trash.

enforced_by: test:crates/gui/farhelm-gui/src/trash/tests.rs::reads_follow_each_hosts_connection_and_trash_epoch_only

### R-MF0AN: Only the newest read of a host counts

The window keeps each connected host's newest read, keyed by host and connection incarnation, and drops an answer to any
older read, so a reply from a host's earlier connection, from before a delete, or from an older recheck never replaces a
newer one; unrelated hosts' reads are unaffected (`crates/gui/farhelm-gui/src/trash/listing.rs` records the decision).
While the host registry cannot be read, nothing is read or dropped. Host-list refresh failures are disclosed rather than
treated as proof of current reachability.

enforced_by: test:crates/gui/farhelm-gui/src/trash/tests.rs::an_answer_from_a_hosts_old_connection_is_dropped,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_late_delete_reply_keeps_the_newer_trash_listing

### R-HYK37: Confirmations freeze IDs and incarnations

Trash confirmations freeze the deduplicated IDs and the observed host incarnations. Diagnostic IDs are selectable for
explicit forgetting, while every diagnostic remains visible, including several for one ID.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_confirmation_names_counts_size_and_hosts_and_warns

### R-D4W55: A refused press sends nothing

Beyond R-WC0GZ: Before dispatch, the window checks that the host's own operation key is free and that no other trash
delete of this window's is running; a refused press sends nothing. Connection identity is rechecked before dispatch.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_confirmation_while_its_host_is_busy_sends_nothing_and_says_why,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_confirmation_while_another_trash_delete_runs_sends_nothing_and_says_why,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_confirmation_on_a_reconnected_host_sends_nothing_and_says_why

### R-RN38S: Reads after a delete settles

Beyond R-S3KCS: A settled delete reads its host again unless a read has gone out since the delete did
(`TrashButton::deleted` in `crates/gui/farhelm-gui/src/trash.rs`). A delete the helm answers with a host timeout (504)
is followed by no read: the helm goes on with the cleanup while holding the host's trash gate, and the epoch the helm
advances when a late answer accepts a checkout reads the host then.

Why: A read after a 504 would wait out the same bound while the helm holds the host's trash gate.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_timed_out_delete_reads_nothing_until_the_trash_epoch_moves

### R-N9KH1: One partition for pins in every area

The sidebar partitions the listing into global pins, groups and the ungrouped tail. Each expanded group uses the same
pin partition, leading run and separator code as the global pins.

enforced_by: test:pins_tests.rs::pin_and_unpin_regroup_the_list_with_the_glyph_and_the_separator,
test:pins.rs::the_separator_follows_the_leading_pinned_run_only_before_an_unpinned_row

### R-DJ60X: The display hold projects from the captured layout

Beyond R-4M6RN, project collapse, visible marks, controls and neighbors from the snapshot. Membership changes preserve
held bands. Original groups and pins still eligible in their bands follow manual order within existing slots using the
same reconciliation. If group metadata disappears during a hold, keep its header as long as any held member is visible.

enforced_by: test:pins_tests.rs::a_pin_made_during_the_hold_waits_in_place_with_no_moves

### R-JJYBY: Move up and Move down are shared

Move up and Move down reuse the same menu actions, focus return and relative placement for pins and group headers
(`pins.rs`). Missing or mixed pin positions keep the stable partition and withhold pin moves.

enforced_by: test:pins.rs::a_listing_without_every_position_keeps_the_plain_partition_and_no_moves,
test:pins_tests.rs::moves_name_the_displayed_neighbor_take_effect_under_the_hold_and_keep_focus

### R-XNTH2: One grip behavior

Group headers, pins and unpinned sessions share the grip's pointer capture, focus and Escape rules (`pin_drag.rs`).

enforced_by: test:pin_drag_tests.rs::escape_a_lost_release_and_a_release_outside_send_nothing,
test:pin_drag_tests.rs::a_group_drag_names_the_header_neighbor

### R-58WSP: Drop targets come from the held layout

The frame projects both insertion bands and membership targets from the held layout, and each drawn target contributes
bounds clipped to the viewport. Fallbacks:

- an expanded group without visible pins takes its first pin at the header's bottom edge;
- with no visible global pins, the first group header's top edge serves as their insertion line;
- a single pin uses these positional targets before it can append to a group by landing on an unpinned member.

enforced_by: test:pin_drag_tests.rs::an_empty_group_accepts_its_first_pin_and_moves_the_held_slot,
test:pin_drag_tests.rs::a_pin_dropped_on_an_unpinned_member_appends_in_its_group

### R-CGSJ0: A marked drag carries what was marked at the press

A marked drag carries the visible marked set at the press, offers only membership targets when carrying several, and
rechecks that each row is still shown and marked at the drop. Marked drops and the marked menu share per-row admission
and refusal notices. A drop leaves marking intact.

enforced_by: test:pin_drag_tests.rs::a_marked_drag_moves_a_mixed_set_without_reordering_pins

### R-C4JFM: A batch drop is operation-store work

enforced_by: review

### R-F23P4: Where a cross-area drop lands under the hold

Unpinned arrivals follow leading pins. Pin appends follow the last pinned slot even across a gap left by an unpin. Other
membership changes keep their slots until release, including release on this window's successful menu group move, New
group or Ungroup (R-4WMYZ).

enforced_by: test:groups_tests.rs::row_menu_can_move_to_a_group_with_no_displayed_members,
test:groups_tests.rs::a_menu_move_and_global_pins_end_the_hold,
test:groups_tests.rs::each_marked_menu_move_ends_its_own_hold,
test:groups_tests.rs::new_group_shows_its_header_when_the_dialog_closes_over_the_rows,
test:groups_tests.rs::keyboard_ungroup_returns_focus_home_and_releases_the_header,
test:groups_tests.rs::a_refused_menu_move_keeps_the_hold,
test:pin_drag_tests.rs::an_unpinned_drop_joins_the_group_after_its_pins_while_held,
test:hold.rs::a_pin_appends_below_the_last_held_pin_even_after_a_gap

### R-1S0AG: Edge scrolling and cancellation

A lifted drag's edge deadline scrolls the existing virtualized list state in bounded steps and resamples the measured
targets. The source can leave the viewport while it stays in its movable band. Interrupted capture, a hidden or
unavailable list, or a source that ceases to be movable cancels the gesture and its deadline without a write.

enforced_by: test:pin_drag_tests.rs::a_stationary_edge_drag_reaches_a_group_beyond_the_viewport,
test:pin_drag_tests.rs::the_dragged_row_going_away_cancels_the_drag,
test:pin_drag_tests.rs::the_window_going_inactive_ends_a_drag

### R-1NXGE: The Shift sweep shares the drag owner

Beyond R-AE8SZ: The row body's Shift sweep uses the same drag owner, capture and edge deadline as the grip. It samples
its endpoint from the list's measured viewport and applies the same range rule as Shift+click over the full displayed
order. A row scrolled out of view keeps its place in that order.

enforced_by: test:shift_drag_tests.rs::a_sweep_scrolls_to_more_rows_while_its_anchor_is_clipped,
test:pin_drag.rs::a_sweep_clamps_to_visible_rows_and_skips_headers

### R-XHXP5: When a Shift press is a click

The drag owner admits a native Shift-press click only when its release ends before the range has swept to another row. A
released or canceled sweep leaves no click permission. Cancellation restores the marks kept at press, subject to the
listing's usual rule for forgetting vanished sessions.

enforced_by: test:shift_drag_tests.rs::a_press_that_stays_in_its_row_is_a_shift_click_and_plain_drag_is_inert,
test:shift_drag_tests.rs::an_interrupted_sweep_restores_marks_and_rejects_the_late_release

### R-KBJZH: Group menus, naming and collapse reuse the list's pieces

Beyond R-YF39B (row and marked-rows menus share a Move to group submenu): it is one submenu in the code, not two alike.
Both group naming actions (rename a group, and New group…) open the session Rename editor
(`crates/gui/farhelm-gui/src/session_list/rename.rs`) and take its draft and refusal behavior. A group's collapse is
saved through the sidebar's queued preference writer (`crates/gui/farhelm-gui/src/session_list/queued_preference.rs`)
under one sparse write key per group, so a second click can change the displayed choice while the first write settles.

enforced_by: test:groups_tests.rs::grouped_layout_and_collapse_queue_follow_the_latest_choice,
test:groups_tests.rs::row_menu_can_move_to_a_group_with_no_displayed_members, review

### R-GKGJR: What the quick switcher takes from the registry

Beyond R-KBCWJ and R-SXMET: The quick switcher (`quick_switcher.rs`) draws each session's host mark from the host
registry the GUI store holds as pushed, while keeping its own session listing (its one read per opening). It also gives
a host's display name (R-TNNA4) and the label of a session's own sandbox or container (R-9V9W1, R-G5AX6); the name that
label replaces comes from the listing (R-6HPXC). Keep a matching row selected when others disappear (R-WEFH2). After
loss, Enter does nothing even if the row returns.

enforced_by: test:quick_switcher/tests.rs::a_row_draws_its_hosts_chosen_mark_to_the_right_of_the_destination,
test:quick_switcher/tests.rs::the_local_host_is_found_by_the_name_its_rows_draw,
test:quick_switcher/tests.rs::an_environment_session_is_found_by_its_label_and_by_the_name_it_replaces,
test:quick_switcher/tests.rs::a_pushed_registry_never_moves_the_selection_to_another_session

### R-VWVKA: Quick switcher rows reuse the sidebar's marks

enforced_by: review

### R-W1Z0F: The switcher holds the clock only while an age shows

enforced_by: review

### R-XDDVD: Switcher and template list share the dialog frame

Beyond R-ZRXNE: The quick switcher and the template list share the dialog frame's control header and footer. The top
placement caps the frame's height and the matches take the scroll, keeping the entry field, the navigation keys and the
pinned action row in view.

enforced_by: test:quick_switcher/tests.rs::the_selected_row_stays_in_view

### R-F876Z: Naming dialogs share the control header

Refines R-EQEC0.

enforced_by: review

### R-XTJN0: Close comes first for the keyboard

Beyond R-SA17S: The field and Close are laid out in reversed child order (Close drawn to the field's right) so keyboard
traversal stays Close-first (`rename.rs`).

enforced_by: test:rename/tests.rs::tab_walks_close_the_field_cancel_and_save_and_wraps,
test:rename/tests.rs::tab_reaches_a_shown_body_between_the_title_and_cancel_and_its_keys_scroll_it

### R-Q7T27: Rename's context line comes from the store row

Beyond R-HT9A2: Session Rename reads its context line (agent, host, directory, status) from the current store row and
draws it in the control header's detail slot. The registry gives the host's display name (R-TNNA4, R-Y12FT) or, for a
session's own sandbox or container, its label (R-9V9W1, R-G5AX6).

enforced_by: test:rename/tests.rs::rename_names_the_local_host_as_the_rest_of_the_app_does,
test:environment_tests.rs::a_wait_and_rename_name_an_environment_as_its_row_does, review

### R-NNG26: A naming dialog's body is only for an escaped title, unavailability, left-out sessions, a refusal or a slow rename

Refines R-HT9A2.

enforced_by: test:rename/tests.rs::a_refusal_keeps_the_draft_and_shows_the_helms_words_escaped,
test:rename/tests.rs::a_same_title_save_waits_for_its_own_result,
test:rename/tests.rs::a_title_with_hidden_characters_is_also_shown_escaped,
test:rename/tests.rs::an_ordinary_title_gets_no_escaped_line_or_body,
test:groups_tests.rs::new_group_leaves_out_a_session_that_went_while_it_was_open

### R-4THBT: A naming dialog can open before its row

enforced_by: review
