+++
summary = "The sidebar's session list and host rail: rows, status marks, selection, filters, marking and bulk actions, pins and groups, hold, quick switcher, attention list, the row operations (Stop, Restart, Replace, Delete, environment Delete, rename), and checkout trash (the header's Trash button and cue, archive reads, the Trash dialog)."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/direct_agent","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/launcher/recents","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/settings/ntfy","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/templates"]
wire_depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/ui_channel","crates/farhelm-supervisor/src/checkouts/trash","crates/farhelm-supervisor/src/service/status"]
implements = ["session-list","session-status-row","direct-agents","session-view","sessions-lifecycle","sessions-restart","sessions-delete","destructive-consent","session-identity","checkouts-trash","hosts-ui","hosts-connection","desktop-chrome-and-ui","environments-sandbox-sessions","environments-containers","environments-credentials","environments-recipes","settings-and-preferences","keyboard-focus","templates-quick-launch","launch-agent-options","launcher-flow","harness-custom","notifications-alerts","notifications-notices","security","harness-cursor","harness-grok","helm-connection","tensorlake-hosts","durability-and-upgrades"]
implements_rules = ["R-XWERQ","R-9XT34","R-2P4J5","R-4MQ7F","R-WEFWM","R-M0DN7","R-6PA0Z","R-DYVZK","R-W9PAV","R-Z6GFB","R-XEDC6","R-D5TWK","R-A2RY0","R-WP6AH","R-QD59H","R-1JGRX","R-3FK26","R-VMD4Q"]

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
file = "CONTRACT.md"
kind = "size"
reason = "user-visible trash, attention and Replace behavior moved here from INTERNALS so --part routes it; splitting needs submodules (trash, host rail, row operations), a redesign left to the maintainer"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "The summaries of row operations, checkout trash and the attention list exceed the 2.5 KB cap for a module CONTRACT. Splitting them needs the same submodules as the size allowance above."

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "The marked action rule and its bar and menu regression tests take this file over 20 KB. Splitting the ownership of row actions, drag and drop, and checkout trash calls for the same module split as CONTRACT.md."

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "The summaries for marked actions, drag and drop, checkout trash and naming exceed the 3 KB cap while they share this module."
+++

# Session list: contract

What other parts of the desktop app, and the helm on the other side of the UI channel, may rely on from the sidebar's
session list, its attention list and the checkout trash it shows. The list's product promises are in the root product
parts it implements; this file holds the boundary facts and the gaps a caller or a test can observe.

## Summary

**Rows and status**

- R-SH1ET: The helm serves the whole capped fleet, the store holds all of it, and every row is reachable by scrolling:
  no paging, cursors or incremental listing, though only the rows near the view are built (R-WA74T).
- R-FPE95: Assistive technology and the test bridge see only the session-list rows currently built, those in view and a
  few beyond; every other row is reachable by scrolling.
- R-12H9H: A blocked session reads as waiting through `SessionRow::effectively_waiting` on the status surfaces and
  attention-signal checks (list in detail); lifecycle guards (Restart's working question R-ZHVGQ, Replace, Delete,
  Suspend) read the raw supervisor status and applicable background work flags, so a blocked mark never counts there.
  Present Restart again if the background work flag changes. For Suspend use a fresh listing and ask on incomplete child
  reports even for Stop targets (R-N0VYH).
- R-B7W3Y: The `switch` signal is sent only from the user's own switch, only while the window is active, and only for a
  row that reads as waiting; it is best effort on the UI channel's unordered lane (accepted propagation gap in detail).
- R-Y97EV: When a session's locality is unknown, its row's host-mark slot stays blank.

**Attention list**

- R-VBSGD: The attention list and the host rail read every host fact from the same source, per frame.
- R-J2DFA: Always update requests the displayed Update rows, then saves the same automatic-update preference the
  Settings switch saves.
- R-EQYJ5: A failed resume and a stopped or failed-to-delete sandbox or container are problem rows. A "Delete failed"
  row shows the nonblank provider reason on a wrapping line. The row, hover help and accessible name escape the reason
  as host text. Details opens Hosts for retry. Destruction in progress is a working "Deleting" row. Failed tunnels
  (while connected) and undelivered credentials are problem rows on a sandbox, container or ordinary SSH host, with a
  required protocol-skew Update taking precedence over undelivered credentials (R-2CZJV, R-JPHQX).
- R-936S3: Dismissing the attention list hides only optional Update rows, until a host outside the dismissed set gains
  an update or a reset shows them again; no helm-build condition applies.
- R-DKCFE: The attention list's rows scroll within at most 280 px or 45% of the column height, keeping its heading and
  header actions reachable.
- R-1WSEW: The attention classifier treats a routine lifecycle transition as neither a Problem nor an Update;
  independent provisioning progress, undismissed setup or Update warnings, and unacknowledged setup, Update or uninstall
  failures and uncertain outcomes keep their precedence.

**Checkout trash**

- R-GV0F6: Trash notices arrive through the pushed `Notices` collection with no idle polling timer or channel of their
  own (active removal rechecks use R-63DS4's 3 s timer); changes made through another helm are noticed on first
  connection, on reconnect, or when the dialog opens.
- R-MM3BQ: The archive cue's row outline flies into the trash can before the wiggle (R-TC7V5); the desktop app does not
  draw the flight yet (known gap).
- R-63DS4: A host whose last good listing says `removing` is reread every 3 s until it says otherwise, a failed read
  included, only that host and never while a read is out.
- R-61PDF: Unknown host counts stay unknown; the global cleanup needs settled listings from every reachable host and
  refuses a host above the 10,000-ID batch limit.
- R-TJJMT: A row's Delete or Retry freezes only that ID and host incarnation at the press and requires an eligible full
  host listing then. The question names the checkout and host, warns that uncommitted or unpushed work will be lost
  permanently and starts on Cancel.
- R-ERKQK: Each host gets one frozen batch run independently in the operation store; a confirmed bulk delete closes the
  dialog at once and the work outlives it, while an entry Delete keeps the dialog open.
- R-BTF02: On a capable host, accepted IDs stay listed and counted as removing, old failures cleared, until a later
  listing confirms them gone; older hosts remove them optimistically (details in detail).
- R-3N7MJ: A row's Retry uses Delete's single-ID selection and guards; queued or running rows offer no second action;
  any change that can move a row, a change in its failure text or time included, starts the settle pause on every
  entry's Delete, and a read that moves none starts none.
- R-E07VN: Only the persistent trash icon turns upside down and bobs while requests are pending or a connected host's
  last listing reports removal, never under Reduce Motion; its tooltip names the hosts freeing space and retained
  issues.
- R-Y84VP: Opening the Trash dialog does not by itself clear issues; a later success clears only its own IDs' issues,
  new per-ID diagnostics replace older ones for the same IDs, and a listing, including the one opening reads, settles
  only deletes that got no cleanup report, never a host's refusal of a checkout (R-77RVK).
- R-77RVK: A delete answer that is not a cleanup report becomes one dialog notice naming the IDs sent, shrunk by later
  reports that confirm or diagnose them and by a later listing without them from a host that reports accepted cleanup
  (which listings: detail); a newer unconfirmed result takes over its IDs.
- R-B2D43: A successful host-registry read prunes trash notices only for hosts it no longer lists; disconnection or an
  unreadable registry keeps them, and a late answer for a removed host leaves nothing.
- R-Y8BEK: A lost trash-delete reply warns that some folders may already be deleted, unless a newer listing no longer
  has them (R-77RVK), while other hosts continue; Close and Escape stay available during deletes.
- R-TC7V5: The archive cue wiggles the trash can when this window's session Delete reports an archived checkout, through
  ticker steps, never under reduced motion.

**Row operations**

- R-08Z5Q: Every surface gets single-session Stop, Stop and suspend, Restart, Restart with, Replace, Replace with,
  Clone, Delete, Suspend and Resume availability from `session_list::availability`. Use exhaustive `SessionAction` for
  drawing and `Actionable::allows_action` for the live check before confirmation or direct dispatch. No private
  availability flags or boolean parameters to select availability checks. Resume host uses the standalone helper.
  Rename, the other metadata items of a session's menu, the status dot and the mute bell share `menu::refused` and one
  stated reason for it. Open questions keep visible refusals. Centered single-session Stop, Suspend and Stop and suspend
  questions stay open with the reason when an answer cannot start the request (surface differences and bulk actions in
  detail). Row and header Delete both ask on interruption unless skipped. Disable Clone, Replace with and Restart with
  while the launch is disputed, explain why and leave open forms alone (R-YXP5M).
- R-M9ES0: Withhold plain Stop on unresolved hosts, with an explanation. Single-session and bulk Stop recheck the
  captured host at dispatch even when a filter hides the row. For a single-session plain Stop, explain a deletion in
  progress or a failed deletion awaiting Retry even then (R-08Z5Q).
- R-0AM7N: For plain Stop, Restart, Rename, ordinary Delete, Replace, New terminal and closing a tab, only a 504 with
  `HelmMarker::HostReplyBound` draws as a neutral waiting line. An unmarked 504 stays a failure. Clear on newer evidence
  for that session, action and, for a close, tab, or when the user dismisses the line (missing rows, removals and
  accepted gaps in detail). An agent's Replace notice never settles the app's Replace. A bulk action that skips the
  session leaves it in place. Environment actions and an environment session's Delete keep their own handling (R-VFSWX,
  R-P529B).
- R-VFSWX: Stop and suspend uses typed helm markers and grouped results to distinguish Stop failures, withheld
  suspension, post-Stop recovery and the neutral deadline notice.
- R-5939G: Stop, Stop and suspend, session Delete, Restart and Replace pin the agent shown. Beyond R-9BG71, Stop and
  Stop-and-suspend guard no-tabs, ended-agent and work independently, non-ended direct Errors pin the snapshot's failed
  run across Stop/Delete/Replace (even with confirmations skipped), and a run or ended-state change requires a fresh
  action or bulk answer (accepted same-text bulk re-arming gap in detail). When a direct Error counts as ended, Delete
  and Replace say the agent failed without claiming it ended, may still run or never started. An interruption can
  require a Delete question even with the nothing-alive guard (R-PAD9D).
- R-M29V6: Plain Replace asks the shared YOLO question unless launch records conflict and cannot be ordered. Its guarded
  answer sends the Replace-with request, marked as copied from the source (R-2ET33), with the original host incarnation,
  the original agent, the Delete guard and a Guarded permission selection.
- R-GR8HA: The guarded Replace answer reads the source's title and directory from the session's current entry when
  answered, also while a filter leaves the open session's row out (R-4J40Y): a concurrent rename can carry over, and the
  directory stays fixed for that session.
- R-WCVME: While Replace's inline YOLO question is open on a chat session, its prompt box stays read-only with a Cancel
  action beside it that cancels the question and unlocks editing (busy while an answer's host write is in flight,
  R-GYPW2). If, before a one-time, permanent or guarded answer to Replace's YOLO question, the helm no longer lists or
  carries the source (a filter alone does not remove the open session, R-4J40Y), the source moves to another host, its
  saved launch changes or becomes disputed, or it gains a draft or a failed or unconfirmed message recovery copy
  (R-WP6AH) the user was not warned about, the desktop sends no Replace and asks the user to choose Replace again. A
  change of agent closes the question unanswered. A permanent answer checks before and after saving the host setting.
  Report a saved change with any Replace failure (timeout and unlisted-source cases in detail).
- R-GX1XF: The desktop app's Replace with sends no `intent_key`.
- R-HTBMC: A single ordinary Delete from a row, the header or its shortcut can ask once on either override marker, even
  when the first question was skipped. Keep the refusal. Ask only if the user hasn't moved on and the session still
  accepts actions (header checks, placement and warning contents in detail). Confirming sends the escalated Delete once
  and never asks again.
- R-P529B: Desktop environment-session Delete sends `?delete_environment_session=true` (plus `expected_agent_instance`
  when present and `failed_run` for non-ended direct Errors), while whole-environment consent covers all sessions. A
  reconnect replaces an open whole-environment offer with a fresh session question that explains last-session removal.
  On a 504 carry-on, a session Delete keeps the helm's words as a neutral notice (R-1CJK0), and a whole-environment
  Delete drops the pending op and follows pushes (detail).

## Rules

### R-SH1ET: Every row stays reachable

Beyond R-H5R6G: Row virtualization (R-WA74T) changes none of this.

enforced_by: test:list_tests.rs::only_the_rows_in_view_are_drawn_and_scrolling_reaches_every_row

### R-FPE95: What assistive technology and the test bridge see

Beyond R-H5R6G: Because rows are virtualized (R-WA74T), assistive technology and the test bridge see only the rows
built, those in view and a few beyond; an off-screen row is absent from the accessibility tree and the test bridge until
scrolling brings it near the view.

Why: building only the rows near the view keeps an idle window's redraw cost flat as the fleet grows (R-WA74T).

enforced_by: review

### R-12H9H: Status surfaces read effective waiting; lifecycle guards read the raw status

Beyond R-3N5WK: In the desktop app, the callers that ask `effectively_waiting` are four status surfaces and two
attention-signal checks:

- the row's live mark (`status::live_with` in `status.rs`). Every surface that draws a status from a session row, the
  collapsed group's mark included, asks it with the open session's pending automatic read mark applied (R-G6GBH),
  directly, through `live_for` or through a badge. A mute's label can ask plain `status::live`, since a muted row always
  reads seen.
- a mute's bell after the title (`after_title` in `mute.rs`);
- the local status filter (`Status::shows` in `filters.rs`), which must agree with the helm's;
- the status the sounds' owner hands the sound rules (`crates/gui/farhelm-gui/src/sounds/owner.rs`; the rules themselves
  are unchanged);
- the switch signal's attention check (R-B7W3Y, in `selection.rs`) and the interaction signal's (R-0Y33Y, in
  `session_pane.rs`).

The agent Stop card gets only the status classification, with the same `SessionRow::effectively_waiting` applied by the
helm. It shows no read or unread state.

Lifecycle guards read the raw supervisor status, so a blocked agent that its supervisor reports working still gets
Restart's question. A direct agent can report Waiting and still have confirmed background work. Count that work for
Restart, including the consent given when skipping the question, and require a new presentation if the flag changes.
Suspend checks the host's fresh listing and also asks on incomplete child reports, even for a Stop target (R-N0VYH).

enforced_by: test:blocked_tests.rs::a_blocked_live_or_unclassified_row_draws_the_waiting_mark,
test:menu_tests.rs::changed_session_consent_needs_a_new_frame,
test:restart.rs::only_a_working_agent_asks_and_a_skipped_question_consents_only_for_it,
test:environment_tests.rs::only_conclusive_fresh_statuses_let_suspend_go_ahead,
test:blocked_tests.rs::a_muted_blocked_row_keeps_its_red_dot_with_the_bell_after_its_title,
test:filters/tests.rs::a_blocked_row_shows_under_waiting_and_never_under_running_or_idle,
test:groups_tests.rs::a_blocked_member_raises_its_collapsed_groups_mark_to_waiting, review

### R-B7W3Y: When the switch signal is sent

Beyond R-ZXCRA: The user's own switch is `selection::switch_to`: a row's click or keyboard press, or a quick switcher
pick; never an automatic choice, or a launch or Replace opening its new session. The window counts as active when
`ticker::is_active` says so. Ordinary switching therefore sends nothing. The signal is an ordinary router command (no
typed command API), best effort like the seen mark.

Why: Keeping ordinary switches silent avoids attention traffic on every row click when nothing is waiting or blocked.

Accepted gap: If the user switches to a session after the helm has observed a wait or recorded a blocked mark, but
before the pushed row update reaches the desktop app, the row does not yet read as waiting locally and no `switch`
signal is sent. On the local desktop-to-helm loopback link that propagation window is normally small, and accepting it
avoids sending attention traffic on every ordinary switch. A quick switcher pick of a session the store holds no row for
(filtered out of the sidebar's query or cut by its cap) is judged by the switcher's own listing, read once when it
opened (R-GKGJR), so there the window runs from that read to the pick. Once the row catches up, later terminal input or
another switch clears the blocked mark, and pane interaction withdraws a pending ntfy alert.

enforced_by: test:blocked_tests.rs::the_users_switch_to_a_blocked_session_tells_the_helm,
test:blocked_tests.rs::no_attention_from_an_inactive_window_or_an_automatic_choice,
test:blocked_tests.rs::a_quick_switcher_pick_of_a_blocked_session_the_sidebar_lacks_tells_the_helm

### R-Y97EV: An unknown locality draws no host mark

enforced_by: test:row_marks_tests.rs::an_unplaced_row_draws_no_host_mark_and_keeps_its_slot

### R-VBSGD: The attention list and the host rail read one source

Each frame the attention list and the host rail read the same pushed `HostView` entries. Both use `host_status` in
`crates/gui/farhelm-gui/src/hosts/status.rs` for derived operation status.

enforced_by: review

### R-J2DFA: Always update saves the same preference as Settings

Beyond R-4NQ49: The header's Always update requests those same displayed rows, then saves automatic remote-host updating
under the preference row's key as the Settings switch saves it, so a later choice on either surface supersedes it.

enforced_by: test:attention/tests.rs::always_update_asks_for_the_displayed_hosts_and_the_preference,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_press_of_the_switch_drops_always_updates_waiting_save

### R-EQYJ5: Environment problems, undelivered credentials and failed tunnels in the attention list

While Farhelm deletes a sandbox or container, its working row reads "Deleting" with an empty bar and no button. "Resume
failed", "Stopped" and "Delete failed" are problem rows (R-JPHQX). Under "Delete failed" the provider's reason wraps on
its own line. The row, hover help and accessible name all show it escaped as `HostText` (R-07RYQ). An empty or
whitespace-only reason adds no line. **Details** opens Hosts for retry (R-4S0RT, R-ADKGZ).

"Credentials not delivered" and "Tunnels failed" also apply to ordinary SSH hosts. The host phase reads the host's
credential warning. For tunnels it checks the host's status before the environment's. A failed tunnel counts only while
connected. On any of these hosts, a protocol skew with a required Update on offer is a required Update row instead
(R-2CZJV, R-JPHQX, R-X9NQB).

enforced_by: test:attention/tests.rs::environment_phases_have_their_rows_and_routine_ones_none,
test:attention/tests.rs::failed_deletes_show_the_reason_and_open_hosts_for_retry,
test:attention/tests.rs::blank_delete_failures_omit_the_reason_line,
test:attention/tests.rs::delete_failures_belong_only_to_problem_rows,
test:attention/tests.rs::delete_failures_are_escaped_in_the_row_name_and_help,
test:attention/tests.rs::a_long_delete_failure_wraps_and_scrolls_in_a_narrow_sidebar,
test:attention/tests.rs::an_ssh_hosts_undelivered_credentials_are_a_problem_row,
test:attention/tests.rs::failed_tunnels_show_only_while_the_host_reads_connected,
test:attention/tests.rs::a_required_update_stays_an_update_row_beside_undelivered_credentials_or_a_warning, review

### R-936S3: Dismissal hides only optional Update rows

Beyond R-M8TK3: Problem, Working and required rows stay visible. The dismissal lives only in the UI session's memory,
and nothing ends it on a helm build change: the UI channel reports no helm build, and a helm restarted on another build
starts a new UI session, which shows the reminders again.

enforced_by: test:attention/tests.rs::dismissal_hides_only_optional_updates_until_a_new_host_has_one

### R-DKCFE: The attention list is bounded

The rows scroll inside the list, which is at most 280 pixels or 45% of the column high (`MAX_HEIGHT` and `MAX_SHARE` in
`attention.rs`), leaving its heading and header actions reachable.

enforced_by: test:attention/tests.rs::many_rows_scroll_inside_a_bounded_list,
test:attention/tests.rs::a_long_delete_failure_wraps_and_scrolls_in_a_narrow_sidebar

### R-1WSEW: Routine lifecycle transitions are not attention rows

enforced_by: test:attention/tests.rs::environment_phases_have_their_rows_and_routine_ones_none,
test:attention/tests.rs::a_persisted_warning_keeps_its_own_cue_and_yields_to_required_update,
test:attention/tests.rs::an_uninstall_failure_cues_once_even_after_a_failed_update, review

### R-GV0F6: Trash notices come through pushed Notices

Trash notices arrive in the helm's pushed `Notices` collection like every other notice, so no channel or idle polling
timer of the trash's own is mounted (only a host actively reporting `removing` is rechecked every 3 s under R-63DS4).
Changes made through another helm are noticed when the window first sees a host's connection, on reconnect, or when the
dialog opens and measures every connected host (`sync` and `open` in `crates/gui/farhelm-gui/src/trash.rs`).

enforced_by: test:crates/gui/farhelm-gui/src/trash/tests.rs::reads_follow_each_hosts_connection_and_trash_epoch_only

### R-MM3BQ: The archive cue's row flight

Beyond R-Z7E2H: The row's dashed outline flies from the row's place into the trash can, and the wiggle (R-TC7V5)
follows. The flight draws above the sidebar, so it goes through an overlay that only the layer manager may draw.

Known gap: no such overlay exists yet, so the desktop app plays only the wiggle
(`crates/gui/farhelm-gui/src/trash/cue.rs`).

enforced_by: review

### R-63DS4: Only a host that is removing is rechecked

Beyond R-P4KQX: A host whose last successful listing says `removing` is read again every three seconds until a
successful listing says otherwise. Only that host is rechecked, and not while a read of it is outstanding. A failed read
keeps the last removal report (R-P4KQX) and the three-second rechecks go on. A settled delete reads its host again, with
the exceptions in R-RN38S.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::only_a_host_freeing_space_is_rechecked_until_it_reports_completion,
test:crates/gui/farhelm-gui/src/trash/tests.rs::a_failed_recheck_keeps_the_removal_report_and_the_rechecks_going, review

### R-61PDF: Global cleanup needs every reachable host settled

Beyond R-ADFJ2: Unknown host counts stay unknown. The global cleanup requires successful, settled listings from every
reachable host, and refuses a host above the protocol's 10,000-ID batch limit rather than silently omitting it.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::delete_all_batches_every_reachable_host_and_waits_on_any_unsettled_one,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::delete_all_waits_for_every_reachable_host

### R-TJJMT: An entry's own delete

If the checkout named in the question (R-HVZFM) disappears or the host reconnects, the answer sends nothing, even if
another checkout now occupies the same row. A read in progress does not invalidate the last listing. The confirmed
request uses the same dispatch and completion path as bulk cleanup.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::an_entry_delete_selects_one_listed_checkout_only_under_the_hosts_guards,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::an_entrys_question_follows_only_its_checkout,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::an_entrys_confirmation_refuses_a_new_connection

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

The row's Retry uses the same single-ID selection, confirmation and guards as Delete. Queued or running rows offer no
second action. Before the question opens, any change that can move the rows, such as a row's failure text or time, a
kept notice or a host's card appearing, starts the dialog's settle pause on every entry's Delete. A read in progress is
not such a change.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_failed_removal_offers_retry_through_the_same_delete,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::rows_moving_pause_every_entrys_delete,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_recheck_leaves_other_hosts_deletes_usable,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_reread_that_moves_rows_pauses_the_deletes,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::sizes_and_totals_move_no_row_beside_names_that_wrap,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::the_fingerprint_covers_everything_drawn_but_sizes_and_reads

### R-E07VN: Only the trash icon bobs

Beyond R-G5X23: Only the persistent trash icon turns upside down and bobs while requests are pending or a connected
host's last listing reports removal, with stepped timing within the looping-indicator cap, the universal inactive-window
pause, and no animation under Reduce Motion. Its tooltip names the hosts freeing space and independently discloses
retained cleanup issues.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::the_can_bobs_while_space_is_freed_and_stands_still_under_reduced_motion,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_help_names_every_connected_host_a_delete_runs_on,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::delete_all_sends_one_frozen_delete_per_reachable_host,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_summary_and_help_say_what_the_trash_holds_and_who_frees_space

### R-Y84VP: Issues are cleared only by their own IDs

Refines R-3Q9K1.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::a_delete_answer_settles_only_its_own_checkouts_notices,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::a_later_listing_settles_only_unconfirmed_deletes_it_can_speak_for,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_refused_delete_stays_visible_on_the_next_opening

### R-77RVK: An answer that is not a report becomes one shrinking notice

An answer that is not a cleanup report becomes one dialog notice naming the IDs its delete sent. A later report shrinks
it by the IDs it confirms removed or answers with a per-ID diagnostic; unrelated successes leave it intact. A newer
unconfirmed result takes its IDs out of earlier unconfirmed notices and leaves refusals alone (`record_outcome` in
`crates/gui/farhelm-gui/src/trash/listing.rs`).

A successful listing that arrives after the delete was sent, from a host that reports accepted cleanup, shrinks the
notice by the IDs it names neither as a checkout nor in a diagnostic. A checkout still being removed is listed, so its
notice stays until the folder is gone. A failed read, an older host's listing or one with a diagnostic about the whole
host settles nothing, and no listing settles a host's refusal of a single checkout, because a host can drop a record and
leave its folder in place.

Known gap: when the answer that never arrived said that the host left a folder in place and stopped tracking it, the
listing clears the notice, or keeps it from appearing, and nothing says that the folder is still on disk.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::a_bulk_delete_answer_is_one_notice_that_later_reports_shrink,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::a_later_listing_settles_only_unconfirmed_deletes_it_can_speak_for,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_timed_out_delete_reads_nothing_until_the_trash_epoch_moves,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_lost_answer_after_a_newer_listing_leaves_no_warning,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_listing_from_before_the_delete_settles_nothing,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_delete_the_helm_refuses_settles_from_the_read_that_follows

### R-B2D43: A readable registry drops a removed host's notices

Refines R-4D4AN.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_readable_registry_that_drops_a_host_drops_its_notices

### R-Y8BEK: A lost reply warns and the dialog stays closable

Refines R-RDTK2.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_lost_answer_after_a_newer_listing_leaves_no_warning, review

### R-TC7V5: The archive cue wiggles the can

Beyond R-Z7E2H: The archive cue (`crates/gui/farhelm-gui/src/trash/cue.rs`) wiggles the trash can when this window's
session Delete reports that it archived a checkout, through ticker steps, and never under reduced motion.

enforced_by: test:crates/gui/farhelm-gui/src/trash/cue/tests.rs::a_confirmed_archive_from_this_window_wiggles_the_can,
test:crates/gui/farhelm-gui/src/trash/cue/tests.rs::reduced_motion_or_a_hidden_button_plays_nothing

### R-08Z5Q: One availability decision per session action

The row menu, open-session header, caret menus, recovery and unavailable cards, post-Stop recovery and Delete shortcut
share the decision, including why an action is unavailable (for offline Stop, R-S63QS). The live check can veto a press.
It cannot change what the user acted on (R-DT3YT, R-2TZ5M). Once a question is open, keep its own guards and show a
refusal if the operation cannot proceed (R-0GZCQ, R-M9ES0). If a single-session Stop, Suspend or Stop and suspend
request cannot start, leave the reason on the session. A centered question also stays open with that reason, including
for the container Stop question's extra answer and recovery Suspend (R-PT006 still applies). An anchored question closes
on confirmation. Once the request starts, close the question and report the outcome on the session. Silently dropping
the answer through `allows_action` would look like success.

Clone, Replace with and Restart with take defaults from the newest launch the helm identifies. When it cannot order
conflicting launch records, disable these actions and explain why until a fresh check or a later launch resolves the
conflict. Leave the choices in an open form alone.

Keep the surface differences the product specifies (R-KJ5VF).

- The row menu omits Restart and Restart with. The recovery card offers Restart only when resumable and substitutes
  Replace with for Replace on legacy, Cursor and old Grok sessions (R-ZW3YM, R-2DFP2).
- A toolbar button can use `Button::busy` to keep an explanation keyboard-reachable where a menu uses
  `MenuItem::disabled`. An unavailable Restart alone never closes off its caret menu (R-46TP5, R-CTR2H).
- Header Delete asks even for an ordinarily completed session where the row can proceed directly. For an interrupted
  session both ask, with or without Resume, subject to the skip preference (R-PWN9D, R-CR7XB). The Delete shortcut
  invokes header Delete (R-X3S14).

The unavailable card's **Resume host** targets a standalone host (R-HBM0E). Use the standalone helper in
`session_list::availability` for both drawing and dispatch. Rename and the status dot check retirement and
`menu::refused` directly. Their reason, and that of the other metadata items and the mute bell, comes from one shared
helper beside it. Quick-launch naming can precede its row (R-4THBT), and drawing a status dot needs no lifecycle
snapshot (R-WA74T). Bulk eligibility stays in `bulk.rs` and `bulk_environment.rs` (R-RY01J, R-X4PSX).

enforced_by: test:menu_tests.rs::metadata_explains_a_pending_replace_and_its_yolo_question,
test:menu_tests.rs::metadata_explains_an_open_card_question,
test:environment_tests.rs::metadata_explains_the_activity_check_then_deletion,
test:availability.rs::session_action_matrix, test:environment_tests.rs::session_action_parity,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::disputed_launch_waits_then_copies_the_resolved_settings_once,
test:lifecycle_tests.rs::a_consented_replace_that_finds_its_session_busy_says_so,
test:environment_tests.rs::centered_session_answers_retry_only_after_showing_the_refusal,
test:environment_tests.rs::a_refused_recovery_keeps_the_suspend_offer,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::header_answers_without_an_anchor_keep_the_refusal, review

### R-M9ES0: When plain Stop is safe

Plain Stop requires a current host entry. A pending or failed lookup, a missing host or a session-owned host with no
environment metadata cannot establish that plain Stop is safe. Disable the single-session control and explain why.
Recheck before sending, including after a question, without converting a plain Stop click into consent to suspend. Check
the host captured with the question, so a confirmed Stop is still sent when a filter has hidden the session's row
meanwhile. If the session's environment is being deleted or its deletion failed and awaits Retry, refuse plain Stop and
explain which applies, even if the row is filtered out or another operation is pending. Show the refusal as in R-08Z5Q.

Bulk Stop excludes these rows (R-RY01J). Recheck each queued target by its captured host id at dispatch, even if a
filter has hidden the session since acceptance (R-7VQSH).

enforced_by: test:environment_tests.rs::plain_stop_waits_for_the_host_registry,
test:environment_tests.rs::a_failed_host_lookup_blocks_stop_but_recovery_still_checks_activity,
test:environment_tests.rs::plain_stop_rechecks_the_host_after_confirmation,
test:environment_tests.rs::a_centered_stop_is_sent_after_a_filter_hid_its_row,
test:environment_tests.rs::a_centered_stop_that_cannot_be_sent_stays_up_and_says_why,
test:environment_tests.rs::a_centered_stop_of_a_deleting_environment_gives_its_reason_as_a_sentence,
test:bulk_tests.rs::queued_stop_checks_the_registry_at_dispatch, review

### R-0AM7N: When to clear a waiting line

The app notes the row's success number for this action (R-CN3XF) and the newest notice ID before sending the request.
The push that settles the action can arrive before the 504. A higher number or a newer late problem for the same session
and action (R-W9SPS) clears the line. Compare full session references (R-C8037). An agent's Replace problem never clears
the app's waiting line, even for the same session (R-W9SPS).

A row without a number counts as zero. With no row at all, the first value the app sees becomes the baseline and clears
nothing. A filter can hide a queued bulk target before dispatch (R-7VQSH), and the returning row can carry an older
success. A Delete's or Replace's line also goes when the listing proves the session gone.

A tab close has its own waiting line (R-W9PAV). Its notice must match the tab as well. The line also goes when the tab
leaves the row's tab list, when the user dismisses the line, or on the next close of that tab. Dismiss or the session's
next operation clears the session's line, and a reset clears all lines. A bulk action that skips the session starts
nothing on it, so the reason appears beside the line. Dismissing a Replace line leaves the prompt box's timeout note and
lock in place until the wait would otherwise end (R-DEXZZ). R-FYHV7 lists the accepted gaps.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::dismissing_a_tab_wait_keeps_its_late_report,
test:lifecycle_tests.rs::only_the_helms_timeout_waits_for_a_late_restart,
test:lifecycle_tests.rs::dismiss_accepts_a_learned_waiting_baseline,
test:lifecycle_tests.rs::dismiss_session_line_ignores_a_learned_baseline,
test:lifecycle_tests.rs::dismiss_rejects_a_new_bulk_skip,
test:lifecycle_tests.rs::replace_locks_only_its_chat_across_switches_until_a_late_failure,
test:lifecycle_tests.rs::a_late_stop_can_settle_before_the_timeout_reply,
test:lifecycle_tests.rs::only_a_new_problem_for_this_stop_clears_its_line,
test:lifecycle_tests.rs::a_timed_out_replace_says_nothing_about_the_setting,
test:bulk_tests.rs::a_hidden_bulk_stop_learns_its_baseline_when_the_row_returns,
test:bulk_tests.rs::a_skipped_bulk_stop_keeps_the_waiting_line,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_that_opens_late_leaves_focus_and_selection_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::timed_out_closes_and_a_session_action_settle_independently,
test:outcome.rs::a_notice_uses_neutral_ink_off_the_selection_fill

### R-VFSWX: A failed Suspend can itself be a timeout

For one session check `StopAndSuspendSuspendFailed` and `StopAndSuspendCleanupIncomplete` before interpreting a 504.
Both suppress the Stop prefix and offer Suspend with a fresh activity check in the row and in the open session's pane:
its header banner, or the recovery card while that stands in for the banner. The row menu already offers Suspend. Clear
recovery on Suspended, Deleting, the user's dismissal or the next session action (R-CCZG5).

For a grouped request, HTTP 200 carries a `HostSuspendOutcome` and a Stop result per session. `Suspended` clears the
operation. `Failed` after clean Stops and `SkippedCleanupIncomplete` offer the same recovery, preserving each row's
cleanup notice. With `SkippedStopFailed`, only failed Stops get the `Stop:` prefix. On each sibling show why suspension
was withheld as a neutral notice, including that session's own cleanup notice if any. No row on that host gets a
recovery button in this case.

On either route only a 504 with `StopAndSuspendReplyBound` means the outcome is uncertain (R-QNYE5). An unmarked timeout
stays a Stop failure (R-J29DE). Neither gets a recovery button.

enforced_by: test:environment_tests.rs::both_post_stop_markers_offer_only_checked_suspend,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_card_offers_suspend_after_a_stop_that_suspended_nothing,
test:environment_tests.rs::suspension_retires_filtered_sessions_recovery,
test:environment_tests.rs::a_marked_stop_and_suspend_timeout_shows_until_the_host_suspends,
test:environment_tests.rs::an_unmarked_stop_and_suspend_timeout_is_a_stop_failure,
test:bulk_environment_tests.rs::grouped_stop_holds_siblings_and_settles_each_result,
test:bulk_environment_tests.rs::only_post_stop_failures_offer_recovery,
test:bulk_environment_tests.rs::only_a_marked_deadline_is_neutral

### R-5939G: Stop derives its guards from the displayed snapshot

Refines R-7KJS4 and R-9BG71.

Stop (including Stop and suspend), session Delete (including an override), Restart and Replace keep the agent the user
acted on, including for marked sessions, skipped questions and both launchers. No instance ID means the first agent. A
filter hiding the row doesn't release this check. Close a single agent's question if another agent takes over. A bulk
question can change in place (R-BW9DK), but a batch already under way can't switch targets. Deleting the whole
environment covers every agent in it (R-P529B).

Stop sets the tab guard when the row shows no tabs and the ended-agent guard when it shows an ended agent, including a
terminal agent's Error. Stop and suspend sends the same guards. Skipping a question keeps both guards. Unless the user
skips session confirmations or the question covered work on this target, also refuse if the agent is working when the
host checks. Closing tabs alone gives no consent to stop newly busy work.

A directly integrated agent's Error can still mean a live process (R-NDD3T, R-N0Z5E) until its listing reports that the
agent ended (`agent_ended`). Until then, Stop, session Delete and Replace (including Replace with) carry the failed run
from that same snapshot. Refuse before teardown if the run has changed or cannot be identified, even when the new run
shows the same Error. A changed run needs a fresh action. A single session's Delete over a run the supervisor cannot
identify gets the override warning (R-SBZ3E), except an environment session's. Once the row shows the agent ended, they
take the ended-agent guards and carry no run. Delete and Replace word it as an agent that failed (without claiming it
may still run, has ended, or never started). As on ordinary completion, the tabless row can then skip the ordinary
Delete question (header Delete still asks, R-PWN9D, and an environment's Delete always asks). An interrupted session
needs confirmation even without Resume, subject to the skip preference (R-PAD9D). A change of run, or of whether the
agent is shown ended, in an open bulk Stop, Delete, or Stop and suspend question requires a fresh answer even when all
the words stay the same.

Accepted gap: that fresh answer needs only one frame of the reworded question on screen (R-45WFZ). When a newer run
failed with the same error text, the user sees no change, and Confirm then carries the newer run (R-G7ACS).

enforced_by: test:lifecycle_tests.rs::stop_asks_about_work_and_tabs_and_carries_what_its_row_showed,
test:lifecycle_tests.rs::a_stop_question_ends_with_its_agent, test:delete.rs::delete_overrides_keep_the_displayed_agent,
test:bulk_start_tests.rs::a_waiting_restart_skips_a_replacement_agent,
test:lifecycle_tests.rs::an_idle_stop_refused_by_the_host_does_not_prompt_again,
test:lifecycle_tests.rs::a_live_shell_asks_without_tabs_unless_skipped,
test:bulk_tests.rs::a_tabless_bulk_stop_asks_once_and_keeps_the_idle_rows_guard,
test:bulk_environment_tests.rs::grouped_stop_asks_about_work_and_live_shells_without_tabs,
test:bulk_environment_tests.rs::a_host_activity_warning_cannot_authorize_stopping_new_work,
test:delete.rs::a_direct_agents_error_row_does_not_promise_that_nothing_runs,
test:menu_tests.rs::a_refused_row_delete_warns_once_and_sends_only_the_confirmed_override,
test:bulk_tests.rs::a_new_failed_run_requires_a_fresh_bulk_answer_even_with_identical_words,
test:delete.rs::an_ended_direct_agents_error_row_takes_the_ended_agent_consents,
test:bulk_tests.rs::an_ended_failed_agent_requires_a_fresh_bulk_answer,
test:bulk_start_tests.rs::a_marked_replace_takes_a_failed_direct_agent_once_it_has_ended,
test:lifecycle_tests.rs::a_skipped_stop_and_a_replace_yolo_retry_keep_the_displayed_failed_runs,
test:bulk_environment_tests.rs::a_quiet_stop_keeps_press_time_guards,
test:bulk_tests.rs::marked_stop_sends_the_drawn_no_tabs_guard,
test:lifecycle_tests.rs::skipped_confirmations_stop_and_replace_on_the_click_with_their_rows_guards, review

### R-M29V6: Plain Replace's guarded answer

Refines R-QK6P5.

The initial request lets the host use its own launch. If that request needs YOLO confirmation but the listed launch is
disputed, keep the refusal visible. The app cannot show what the user would confirm or copy settings for Guarded.

enforced_by: test:lifecycle_tests.rs::disputed_launch_prevents_replace_from_copying_unconfirmed_settings,
test:lifecycle_tests.rs::guarded_answer_replaces_with_the_saved_choices_and_delete_guard

### R-GR8HA: The guarded Replace reads the session's current entry

enforced_by: test:lifecycle_tests.rs::guarded_answer_replaces_with_the_saved_choices_and_delete_guard,
test:lifecycle_tests.rs::a_moved_yolo_questions_guarded_answer_sends_the_frozen_replace_once, review

### R-WCVME: A source that changed before the answer gets a note, not a Replace

If the listing shows a different agent, retire the waiting question and unlock editing even if a filter hid the row.

The read-only prompt box (R-DEXZZ) prevents typing a new draft while the question waits. A message already sent can
still fail or go unconfirmed. Check each recovery copy against what the original warning covered, including the initial
message and interrupted queued prompts (R-WP6AH). A warning about an earlier draft or another recovery copy never covers
a new one. Cancelling the question leaves no refusal note.

A permanent answer checks again after the host has saved the setting. Because the listing can lag behind the host, the
one-time and the permanent answer also send the agent and launch that the question showed, and the helm refuses the
Replace, with nothing created, if either differs on the host (`crates/farhelm-helm/src/sessions/INTERNALS.md`, R-QT4W7).
If a permanent answer saved the setting and the Replace is then refused or fails, in this check, in the app (such as for
a host change in flight) or at the helm, the session's message also says that the host now starts YOLO sessions without
asking. A Replace whose reply timed out (`HelmMarker::HostReplyBound`) goes on. Its message gets no note about the
setting, and a later failure in the notices bell does not mention it. Accepted gap: while the window neither lists the
session nor has it open, that message is not shown, and only the host's settings show the saved change.

enforced_by: test:lifecycle_tests.rs::an_answer_leaves_a_note_if_the_source_left_the_listing,
test:lifecycle_tests.rs::yolo_answers_recheck_each_recovery_source,
test:lifecycle_tests.rs::disputed_launch_prevents_replace_from_copying_unconfirmed_settings,
test:lifecycle_tests.rs::replace_yolo_cancel_from_chat, test:lifecycle_tests.rs::replace_yolo_busy_cancel,
test:lifecycle_tests.rs::a_new_draft_refuses_an_unwarned_replace_and_its_yolo_retry,
test:lifecycle_tests.rs::a_moved_yolo_questions_guarded_answer_sends_the_frozen_replace_once,
test:lifecycle_tests.rs::an_approving_answer_sends_nothing_once_the_source_changed,
test:lifecycle_tests.rs::cancel_leaves_no_note_after_the_source_changed,
test:lifecycle_tests.rs::a_change_after_the_setting_was_saved_says_the_host_no_longer_asks,
test:lifecycle_tests.rs::the_note_about_a_saved_setting_waits_for_the_row_to_come_back,
test:lifecycle_tests.rs::the_header_shows_the_note_while_a_filter_hides_the_row,
test:lifecycle_tests.rs::a_helm_refusal_after_the_setting_was_saved_says_both,
test:lifecycle_tests.rs::a_host_change_after_the_setting_was_saved_says_both,
test:lifecycle_tests.rs::a_timed_out_replace_says_nothing_about_the_setting,
test:lifecycle_tests.rs::a_session_busy_again_after_the_setting_was_saved_says_both,
test:lifecycle_tests.rs::an_unanswered_create_after_the_setting_was_saved_says_both,
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_that_lost_its_answer_may_still_start, review

### R-GX1XF: Replace with sends no intent key

See `replace.rs`.

enforced_by: review

### R-HTBMC: One warning after a refused Delete

The warning (R-4QCZA) shares environment Delete's follow-up path (R-P529B) and branches only on the helm markers
(R-4NHYT). Anchor it to the row or header control if drawn when the refusal arrives. Otherwise center it. Nothing opens
if the user moved on (R-51X61), the session is gone or takes no new action, or the Delete belongs to a batch. For a
header Delete (including the shortcut), nothing opens if the header no longer shows that session or has another question
open. The refusal stays on the session in all those cases, while the warning is open and after Cancel, until the user
dismisses it or starts another operation on the session (R-FYHV7).

Both warnings say that confirming stops any running agent or shell and closes all open terminal tabs. The force-delete
warning limits that promise to what Farhelm can identify and adds that an untracked shell or host process may keep
running (R-A2RY0). Both keep the managed-checkout consequence when it applies.

enforced_by: test:menu_tests.rs::a_refused_row_delete_warns_once_and_sends_only_the_confirmed_override,
test:menu_tests.rs::a_delete_warning_keeps_the_refusal_after_cancel,
test:menu_tests.rs::a_scrolled_away_row_gets_a_centered_delete_warning,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_header_and_shortcut_never_skip_a_delete_warning,
review

### R-P529B: Environment session Delete on the wire and after a 504

Beyond R-6T8VQ, the request is `DELETE /api/sessions/{id}?delete_environment_session=true` (`environment_delete.rs`),
with `expected_agent_instance` when listed and `failed_run` when R-5939G requires it, so never a run for a row that
shows its agent ended. The separate whole-environment confirmation covers all sessions and runs. When the sandbox or
container reconnects while the user decides about session deletion, withdraw that offer and require fresh per-session
consent, including the last-session consequence. A timely success can show the remaining-session count and any cleanup
notice. After a 504 that says the Delete carries on, R-1CJK0 covers the notice a session Delete keeps and the missing
count and R-6T8VQ the whole-environment Delete that is not offered at once. R-19PR4 covers both for containers.

enforced_by: test:environment_delete_tests.rs::each_lane_sends_its_own_flag_as_environment_delete_work,
test:environment_delete_tests.rs::reconnect_before_a_rows_answer_replaces_the_whole_container_offer,
test:environment_delete_tests.rs::a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows,
test:bulk_tests.rs::a_504_identifies_the_slow_delete_and_stops_its_environments_queue, review
