+++
kind = "area"
scope = "Session list structure: environment sections, title/count, status and host filters, marks and bulk operations, row/group menus, groups and pins, drag, sort orders, hold while pointing, whole-list scale with cap"
+++

# The session list

This part is the sidebar's list of sessions as a whole: its title, count and filters, marking rows and acting on the
marked ones, the row and group menus, groups and pins and dragging them, the sort orders, holding the order still while
the pointer is over the list, and the list's scale. What a single row shows (status, marks, age, mute) is in the
session-status-row part; Delete itself is in sessions-delete, Restart in sessions-restart, Stop and Replace in
sessions-lifecycle, and the main pane in session-view.

## Summary

**Layout, title and count**

- R-4YDQ4: Environment sessions' list marks, metadata, suspended rows and menu actions are those of the
  environments-sandbox-sessions and environments-containers parts.
- R-PQK43: Session-owned hosts of environment sessions have no permanent host-rail entry; their sessions appear under
  All.
- R-X215H: The session list's title is the chosen order (**Recently active**, **Newest created**, **Title A–Z**), with a
  menu offering those and **Compact**.
- R-E2SJQ: Trash (with its count), Templates and New are compact icon buttons beside the title, explained by hover text
  and accessible names; New is the sidebar's one filled control.
- R-DQE51: Without effective marks, the list shows a count beside its title: N, or N of M when narrowed, M being the
  whole fleet.
- R-CYJQ1: A truncated reply keeps its explicit warning instead of claiming a complete matching count.
- R-B2FTA: A local (Mac) session is created the same way as a remote one, and local and remote sessions appear in one
  session list.
- R-MYHGM: Sessions on an unreachable host stay listed from the helm's last-known data, with a neutral cause mark,
  rather than vanishing.

**Marking rows**

- R-R3HZT: The open session is separate from the **marked** sessions.
- R-M35J3: Shift+click marks the range from the open session to the row, without opening it, replacing earlier marks;
  with the open session not displayed it marks only that row.
- R-AE8SZ: Shift+drag from a row's body replaces the marks with the range to the row under the pointer, even when the
  list moves. The heading keeps the height it had when the sweep started and its controls do nothing until the full bar
  is shown after release (R-XDAA9). Escape, a lost capture or the start row leaving restores the earlier marks.
- R-XMZWD: Cmd+click (macOS) or Ctrl+click (Linux) toggles one row's mark, the open row included; Shift wins when both
  modifiers are held. A fresh plain M on the focused session open button toggles the same mark without opening the
  session, moving focus or clearing other marks. During a drag or sweep it does nothing. If the button is out of view,
  reveal it and wait for another press.
- R-TH1N5: A plain accepted row click opens that session and clears all marks; row controls keep their own actions.
- R-4VTQM: The open row keeps its blue fill; a distinct side marker and tint identify marked rows.
- R-Y811D: Marks belong to the window and are not saved.
- R-PTEYX: Counts, offered actions and targets include only marked rows displayed now; hidden marks are kept but never
  counted or acted on, and a failed listing exposes no targets.
- R-83Z5B: Only a complete authoritative listing prunes vanished marked session keys; a partial, filtered, failed or
  non-authoritative reply does not.
- R-14JB5: Escape clears marks only from the session list, without preventing default handling, and yields to a menu,
  dialog or terminal that owns the key, and to active voice dictation (R-2P4J5).
- R-H7KEC: Quick switching keeps its meaning. Session shortcuts (R-SSWX3) act only on the open session, whatever is
  marked. M acts only on the focused session open button (R-XMZWD).
- R-YDSK5: Each row's own menu acts only on its own row (the combined marked menu of R-3VDST is not a row's own menu).
- R-N7VQZ: Rename, Clone, Replace with and Restart with stay single-session; Restart and Replace run on several sessions
  only through Restart/Replace.

**The marked bar and bulk actions**

- R-XDAA9: With any effective marks, the marked bar (count, applicable lifecycle actions, metadata menu, Clear) replaces
  the title, count and icon buttons. Filters and warnings stay. During a Shift+drag, show only the live count or update
  just the count on the earlier bar, with its controls fixed in place and inert (R-AE8SZ).
- R-RY01J: Bulk Stop and Delete target displayed marks outside environments being deleted. Stop also excludes retired
  sessions, sessions requiring Stop and suspend, and sessions whose host ownership or provider is unresolved. The bar
  and marked menu omit plain Stop when every mark is retired or requires Stop and suspend. Unresolved hosts keep Stop
  visible. Disable and explain any displayed Stop or Delete with no eligible target.
- R-KS7NC: The bar and combined marked menu offer Stop and suspend, Suspend and Resume for eligible session-owned
  sandboxes and containers. Each action takes all eligible marked sessions on a host together or none of them, and Stop
  and suspend leaves a host alone when a session it would have stopped drops out before the request (reworded questions:
  detail).
- R-6WZNJ: Bulk Pin applies only to unpinned marked rows, Unpin only to pinned ones, and Mark read/unread and
  Mute/Unmute only to rows whose own menus offer them.
- R-EG5RF: Bulk metadata choices reuse the ordinary writes and row-local errors, and clear the marks once their eligible
  writes are dispatched. Marked **New group…** clears them only once creation succeeds (R-YF39B).
- R-YRP81: Each bulk Stop, Delete or Restart/Replace batch sends one request at a time per host, hosts independently;
  concurrent batches each keep their own pace. Bulk Suspend, Resume and Stop and suspend send one request per host
  concurrently across hosts.
- R-7VQSH: Accepted queued rows stay pending until done; filtering or a listing failure neither cancels accepted work
  nor adds targets.
- R-87FAP: Bulk failures stay on the affected rows, except that a bulk Stop, Restart, Replace or session Delete that
  fails or can't be confirmed after the 20-second host reply bound reports in Notifications instead (R-FYHV7). Explain
  each refusal on its row. For bulk environment actions a busy marked sibling holds back its host. A failed Stop in Stop
  and suspend prevents suspension there but leaves the other Stops and other hosts independent.
- R-Q4DVY: A finished batch clears admitted targets, including failures, unless a newer marking choice, marked menu,
  bulk question or bulk activity check intervened. Skipped rows keep their marks (which rows count as skipped: detail).
- R-JB2D0: Pending bulk rows do not prevent opening sessions, marking other rows, Clear or actions on other rows.
- R-Y9ZAR: Automatic selection after Delete waits for every admitted Delete to settle and skips the sessions being
  deleted that R-6B2BH names; pending Stops do not delay it.
- R-3V5KZ: **Restart/Replace** is offered only while some marked displayed row is not a retired containerized session
  and every such row has ended or lost its terminal.
- R-CH7N8: Restart/Replace gives each resumable session its ordinary Restart and otherwise uses ordinary Replace where
  available (R-2RVX3). Its hover help says "Restart when possible, Replace when not" and explains that Restart can stop
  background jobs even when the agent is idle or has exited. Separate terminal tabs survive Restart. Identify each
  replacement in the batch question (R-4B1FS). Each press uses the current Resume offer, even after a refusal. Skip a
  Codex (Farhelm) resume with an active or unknown goal and point to Restart on that session alone.
- R-4B1FS: Before any work, Restart/Replace asks once if it would replace any session. Skip session confirmations waives
  the question unless a replacement would close an open terminal tab, its last known status is no longer reliable or an
  unsent draft or recovery text (R-WP6AH) would be lost. Identify each replacement and what would be lost. Keep the
  exclusions in R-HEN3Y. Each request carries the same consent as an unasked click (Restart) or the displayed row's
  Delete guard (Replace). The same question and Skip rules apply on a retry.
- R-HEN3Y: Restart/Replace leaves out a row whose Replace would end an agent that may still be running, with a line
  pointing to its own Replace, unless session confirmations are skipped (and even then a row whose last known status is
  no longer reliable or whose unsent draft or recovery text would be lost asks first, R-4B1FS); an open terminal tab
  does not leave a row out, but makes the press ask (R-4B1FS).
- R-QJK5S: Restart/Replace silently skips retired containerized sessions and sessions already restarting, being
  replaced, or waiting their turn. They keep their marks. A session skipped because its environment is busy gets a line
  saying so.
- R-T6SEX: The marked bar and combined marked menu explain why Restart/Replace is unavailable while no marked session is
  free to start, including when all eligible sessions are already restarting, being replaced, or waiting their turn.
  Restart/Replace waits during a host change. A row reached during the change is not sent, and a row that by then shows
  another run or would get a different action is skipped with a line saying why. If the row of a failed session isn't
  listed by then, its Restart goes ahead without that check (accepted, R-4B1FS).
- R-E517W: A Restart/Replace row queued behind its host's other rows says **Waiting to restart** or **Waiting to
  replace**, as do the open session's header and recovery card, until its request is sent; from then on it shows the
  ordinary progress and refusals. The waiting line has no spinner or elapsed time. A Replace's YOLO question asks on its
  row (the open session's moves as R-1QBY8 says while that row is not listed), and a keyboard press that asks nothing
  moves focus to the marked count (focus after a question: R-0Q647, R-WDCMN).

**Row and group menus**

- R-M73QC: While a session is held by another action, an open question or a change to its environment, its row menu's
  Rename, Mark read or unread, Pin, Move, Move to group and Mute items are unavailable and say why. Its mute bell gives
  the same reason, and so does its status dot when that offers Mark read or unread. A deletion takes precedence. If it
  failed, point to Hosts (R-4S0RT).
- R-0R196: A right press anywhere on a session row opens its actions menu at the pointer, inside the window, with the ⋯
  button's commands (⋯ still shows on hover and focus); a group header's right press opens the group's menu. A menu
  opened at the pointer stays at its opening position while the list shifts and closes if its row or group disappears;
  menus opened from ⋯ or Shift+F10 move with their row or header.
- R-0SXN6: Shift+F10 on a focused row or group header, or a control inside it, opens its menu beside the row, where ⋯
  opens it, except that on a marked row with two or more marked rows displayed it opens the combined marked menu
  (R-3VDST) beside that row.
- R-5MDE7: A right press while another row's menu or the marked menu is open closes it and opens the new menu in the
  same press.
- R-3VDST: With two or more marked rows displayed, a right press or Shift+F10 on a marked row opens the combined bulk
  menu (at the pointer or beside the row, respectively); on an unmarked row, or the only marked row, it opens that row's
  own menu, and the row's ⋯ button always opens that row's own menu.

**Filters**

- R-9MZAJ: Below the list title, a single-status choice offers **All**, **Running**, **Waiting** and **Idle** without
  counts; it joins the host choice in the helm's query and is not persisted.
- R-0BYNZ: Ended sessions appear only under the All status filter.
- R-13BRV: Status filters match the real status, never mute; a blocked session counts as waiting (R-ZXCRA): Waiting
  shows it, Running and Idle do not.
- R-MQ0PF: A narrowed list keeps its visible "N of M" count, even when every session matches; hiding the selected
  session changes neither selection nor its terminal.
- R-57D90: A chosen host shows beside the status segments as a removable chip with its mark and short name (full display
  name when another listed host shares that short name). Its tooltip gives name and destination only.
- R-19DWA: Removing the host chip chooses All exactly as the rail does, without changing status, sort or the open
  session.
- R-S7722: An empty filtered list names its filters (e.g. "No waiting sessions on [host mark] devbox.") using the host's
  mark and short name (full display name when another listed host shares that short name). Under Waiting, a complete
  listing also names the built-in agents whose waits Farhelm detects automatically and says that other agents appear
  only when they report being blocked.
- R-P9JZX: Link-style **Show all hosts** and **Show all statuses** clear each applicable filter; when that removes the
  focused control, focus goes to the rail's All.
- R-5XCGX: While a new filter loads, the empty message describes the result still on screen while the chip and segments
  follow the current choice.
- R-W4RZH: An unfiltered empty fleet says "No sessions"; a truncated listing keeps its qualified no-match message.
- R-V16F1: Host and status filters narrow the displayed rows but preserve the stored order.

**Sort orders**

- R-0D2WF: The list orders by recent activity, creation time or title; the pick is one helm preference shared by every
  client, with recent activity until someone picks.
- R-XYFE8: A client that asks the helm for no particular order gets sessions in creation order.
- R-PFCSP: Most-recent-activity sort puts connected running and waiting sessions first, then all others (idle,
  unclassified, ended, unreachable).
- R-8TS0Q: Within each bucket, order is the latest observed start of a work burst: entering running from idle or
  waiting, or starting to wait on the user.
- R-EW78F: Only a transition the supervisor observed between two of its own looks counts; the first look after a
  supervisor or session restart only sets a baseline.
- R-9G8S1: Idling and completion change the sort bucket, not the burst key; a session returning to running sorts with
  running work on the same key.
- R-913E1: Creation time is the stable sort fallback where an older supervisor has no work-start observation.
- R-NV3RZ: The row's last-activity time and seen/unseen are independent of sort order and never move a row.
- R-JD8ES: Sort buckets and the work-start key are authoritative helm and supervisor data, so all clients agree without
  a private rank.
- R-GXN8V: A muted session sorts with idle and ended sessions on its frozen key, except while waiting on a connected
  host, when it sorts with active work on its real key.
- R-RHKJX: Ending a mute keeps the row with idle and ended sessions on its frozen key until the next observed work
  start, even if running, except that a connected session waiting on the user sorts with active work (R-GXN8V).
- R-89RK6: Pinned rows keep their pin positions regardless of mute.
- R-7W7CZ: The quick switcher uses the same recently active order, including mute's effect.
- R-VGB46: The quick switcher keeps its own existing order and does not arrange rows by pins or groups.

**Groups and pins**

- R-47865: The sidebar shows global pins, then groups in manual order, then ungrouped unpinned sessions; a group's pins
  come first, in manual order.
- R-B6K0Q: The chosen sort orders only unpinned sessions within their group or the ungrouped part; activity never
  changes membership or group order.
- R-2JCMJ: The helm stores group names, order, membership, collapse and pin positions, so every client shares them.
- R-VF6NP: A session belongs to at most one group.
- R-59JH0: Groups can hold sessions from several hosts; membership belongs to the session on its host entry.
- R-YF39B: Row and marked-rows menus share a Move to group submenu; New group… names and creates one group of the
  targeted sessions, placed last, leaving out those the session list proves gone and saying so.
- R-EQEC0: Group create and rename dialogs reuse session rename's header field and footer, with their own labels and no
  session context line.
- R-GFF08: The helm trims group names and refuses an empty name or one another group has (ignoring case); the dialog
  shows the refusal.
- R-AAY7F: Every existing group is a Move to group destination even if filtered out; the submenu offers Remove from
  group and skips marked rows already in place.
- R-XX2VE: In a grouped pin's menu, Global pins removes its membership; a pin moved by menu stays pinned and goes last
  among its new area's pins.
- R-0CXN2: Retired containerized sessions keep Delete-only actions and cannot be moved to a group.
- R-SPMA1: The group header menu offers Rename, Ungroup, Move up and Move down when available.
- R-MRV4N: Ungroup removes the group; its members become ungrouped and its pinned members stay pinned, appended to the
  global pins in group order.
- R-C17C9: A group disappears when its last member moves out or is deleted, including when a host entry is removed or
  replaced by an import.
- R-0X06T: Restart keeps group membership; Replace and Replace with carry it and the pin's position; Delete removes it.
- R-D1N9C: **Pin to top** (worded **Pin in group** for a grouped session) appends to its group's pins (or the global
  pins if ungrouped); **Unpin** keeps group membership, and re-pinning appends in that area.
- R-XG8HX: Move up and Move down rearrange pins relative to the displayed neighbors within their area.
- R-V1338: Pins work even while a host is unreachable.
- R-CPW3S: Delete removes a pin, Restart keeps it, and Replace and Replace with carry it at its current position.
- R-5JDS2: Expanded group rows indent under the header with a guide line; fills, hairline, mark stripe and grip keep the
  full row edges.
- R-VEAF9: A group header shows name, collapse toggle and count; the toggle is keyboard-reachable and exposes its
  expanded state to assistive technology.
- R-DCSD3: A header count is the member count, or N of M under a filter; groups with no matches are hidden; incomplete
  counts carry the partial-reply warning.
- R-F5QE5: When a session opens other than by activating its row (from the quick switcher, a launch, a replacement or
  automatic selection), scroll its row — or its collapsed group's header without expanding the group (R-Q2579) — fully
  into view once it is listed, also after a filter change returns the list to the top (R-3E27M). A held order, a focused
  YOLO question in the list, or a settled listing that omits the row leaves the list where it is (detail).
- R-Q2579: Collapsing hides all the group's rows, pins included, for every client; opening a member does not change the
  shared collapse state.
- R-Z0QZC: A collapsed group holding the open session gets a blue left-edge stripe, and its toggle's hover help and
  accessible description name that session.
- R-M7S37: A collapsed header shows the dot of its most urgent matching member: waiting red, then unseen idle blue, then
  running green (a muted member counts only while waiting on a connected host).
- R-RBXFM: Marks and row actions follow the displayed rows.
- R-NG7SP: Member rows include their displayed group's name in their accessible description, even when the header has
  scrolled offscreen.
- R-7HDBV: A pinned row shows a subdued pin glyph immediately before its title, named in the row's tooltip and
  accessible text.
- R-XC924: A heavier separator follows the leading run of global pins, and the last group, when something follows; there
  is no Pinned heading.
- R-TB2F9: A lighter separator follows a group's leading run of pins when unpinned members follow.
- R-KDPKV: A new pin held below an area's leading run does not extend its separator; unpinning a row inside the run
  shortens it at once.

**Dragging**

- R-1VJTC: Hovering or focusing an eligible row or group header reveals a grip on its left edge only if it has somewhere
  to land. Dragging the grip lifts the row. The grip stays until the drag ends, even if the last destination disappears.
- R-5ER8E: An unpinned row joins a group when dropped on its header or members; the sort places it; a collapsed group
  accepts drops on its header and stays collapsed.
- R-F9E7Q: Dropping on an ungrouped row removes membership; with no ungrouped rows shown, a **Drop here to remove from
  group** strip appears.
- R-ZVYM2: An unpinned row's own group and the global pins do not accept its drop.
- R-RGZZS: A single dragged pin lands within its area, the global pins or an expanded group's pins, before or after the
  pin at the drop line, or first in an empty area.
- R-ENPXD: Over another group's unpinned rows a pin can land as that group's last pin; an insertion line takes
  precedence over this target.
- R-9MWR2: Dragging preserves pin status.
- R-9F2H5: A group header's grip moves the group among groups.
- R-RJ1P1: A pin move is refused if the moved pin or its neighbor has left the expected area.
- R-7PYY6: Escape, interrupted pointer capture, or release outside a valid drop area cancels a drag; still holding that
  Escape does nothing more, so marks stay.
- R-R589K: Row and header menus keep keyboard actions for every drag move.
- R-GDDGH: A newly pinned row waiting for the order hold to end has no grip or Move actions until it joins a movable
  area.
- R-588EJ: Dragging a marked row carries the other marked sessions shown in the list; the lifted row shows +N for them.
- R-135W9: A multi-session drag can land only on a group or on the ungrouped part of the list (including the remove
  strip).
- R-SS57H: In a multi-session drop, pinned sessions stay pinned and append to the destination's pins (the global pins
  when leaving a group).
- R-TFVJE: A multi-session drop skips sessions already there, reports busy sessions in their rows like the marked-rows
  menu, and keeps the marks.
- R-R2KMC: Holding a drag near the list's top or bottom scrolls it that way; moving away or ending the drag stops the
  scroll.

**Holding the order while pointing**

- R-N3XYY: A client holds back reordering while the pointer is over the list; the hold is display-only and the shared
  orders stay authoritative.
- R-4WMYZ: Leaving the list or holding the pointer still over it for five seconds ends the hold (exceptions in R-PC5WR).
  Movement, including scrolling, restarts the clock. A successful menu group move (including Remove from group and
  Global pins), New group or Ungroup in this window also ends the hold.
- R-691HH: During a hold rows update in place, a vanished session is removed at once, and a new session appears at the
  bottom until the hold ends.
- R-3E27M: Changing the list's host, filter or order applies at once, even during a hold. Scroll to the top before
  revealing any focused YOLO answer (R-1QBY8). Ordinary updates to the same list keep the scroll position.
- R-PC5WR: An open row or group menu, its naming dialog, or an active marking sweep keeps the hold even if the pointer
  leaves or stays still.
- R-AFZW1: During a hold, original groups and still-pinned original pins follow the shared manual order within their
  existing slots.
- R-3ZX81: A cross-area drag this window completes moves the row into its new area at once during the hold; an unpinned
  row goes after the pins.
- R-4M6RN: Other membership and pin changes update rows in place until the hold ends; headers follow held rows; collapse
  and expand apply at once.
- R-BBVS2: During a hold, newly pinned rows offer no grip or Move actions, and original pins cannot use them as Move
  neighbors.

**Scale**

- R-H5R6G: The session list is served and held whole at every layer, for a fleet of tens of sessions across a few hosts;
  the client builds only the rows near the view, and every row is reachable by scrolling.
- R-39S32: Each listing reply is cut at a fixed cap of a few hundred rows; a cut list's count line says "list
  truncated", which means only that the cap was hit.
- R-BC26T: No pagination, cursors, streaming, incremental listing or per-order server-side indexing at any layer;
  holding the whole fleet in memory is fine.
- R-EQ5F2: A fleet that outgrows the cap is out of scope; the count's warning and a bell notice that says how to see
  hidden sessions and asks for feedback are the whole answer (accepted).

## Rules

### R-4YDQ4: Environment sessions in the list

The rules live in the environments-sandbox-sessions and environments-containers parts.

enforced_by: review

### R-PQK43: Session-owned hosts have no rail entry

Hosts and the attention area keep ordinary diagnostics and controls for those session-owned hosts.

enforced_by: review

### R-X215H: The title is the chosen order

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::the_title_names_the_stored_order_and_follows_a_pushed_change,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::compact_is_a_checkbox_after_the_orders_checked_as_the_preference_is

### R-E2SJQ: Icon buttons beside the title

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::templates_opens_its_dialog_and_closing_returns_focus_to_the_button,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::new_opens_the_launcher_and_closing_returns_focus_to_the_button,
review

### R-DQE51: The count beside the title

N is the number of sessions matched; the list is narrowed by a host or status filter. While marks are in effect the
marked bar takes the title's place (R-XDAA9).

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_count_line_says_n_or_n_of_m_and_a_cut_list_warns

### R-CYJQ1: An incomplete count keeps its warning

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_count_line_says_n_or_n_of_m_and_a_cut_list_warns, review

### R-B2FTA: One list for every host

A local (Mac) session is created the same way as a remote one, and both appear in one session list.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::the_session_list_merges_every_host_into_one_creation_order,
review

### R-MYHGM: Unreachable hosts' sessions stay listed

The helm's last-known data survives helm restarts. The cause mark reads, for example, `Host unreachable, retrying` or
`Host needs update`. Compact rows carry the same cause in accessible text and hover help.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_down_hosts_sessions_stay_listed_and_marked_stale,
test:crates/farhelm-helm/src/sessions_tests.rs::the_stale_list_survives_a_helm_restart_from_helm_db_alone,
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::a_stale_row_names_its_cause_with_hover_help,
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::stale_causes_describe_host_recovery,
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::a_compact_stale_row_draws_a_clock_named_and_helped_by_its_cause

### R-R3HZT: Open and marked are separate

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::marking_clicks_open_nothing_and_a_plain_click_opens_and_clears

### R-M35J3: Shift+click marks a range

The range is inclusive and follows the displayed order. Each range click replaces the previous marking.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::a_range_follows_the_order_shown_and_replaces_every_earlier_mark,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::a_hidden_or_missing_anchor_marks_only_the_clicked_row

### R-AE8SZ: Shift+drag sweeps a range

Sweeping back shrinks the range. Group headers keep the last endpoint, collapsed members are left out, and going above
or below the list uses its nearest visible session row. Near an edge the list scrolls and extends the range while the
original row remains its anchor. A Shift press that stays on its row is a Shift+click. Once a sweep starts, release
keeps the marks without opening a row. Escape, interrupted pointer capture, or the start row leaving the listing
restores the earlier marks.

Keep the height of the heading on screen when the sweep starts moving, even if it changed since the press. With no
displayed marks at that point, show only the live marked count in the title row's space. Otherwise keep the bar's
controls where they were, inert to pointer and keyboard, and update only the count. This way marking cannot push the
rows out from under the pointer. Other bands above the rows, such as the hosts attention list (R-BTJAS), a notice or a
warning, can still appear, go or change height. The range follows the rows then too, just as when the list scrolls or
the listing changes.

Release keeps the highlighted range and reveals the full wrapping bar (R-XDAA9). Judge the endpoint at release if the
pointer moved again since the last highlight (R-G9KB0). The bar's controls need a newly shown frame.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_shrinks_back_to_its_start_without_leaving_a_click,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_press_that_stays_in_its_row_is_a_shift_click_and_plain_drag_is_inert,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::an_interrupted_sweep_restores_marks_and_rejects_the_late_release,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_restores_its_marks_if_the_store_loses_the_source_before_the_frame,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_crosses_collapsed_groups_without_marking_hidden_members,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_scrolls_to_more_rows_while_its_anchor_is_clipped,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_keeps_the_heading_height_until_release,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_longer_count_moves_no_marked_bar_control,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_keeps_the_focused_bar_control_inert,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_defers_disabling_the_focused_stop_button,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweeps_clear_and_menu_wait_for_the_released_bar_to_be_shown,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_release_on_the_bar_cannot_finish_an_older_clear_press,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_notice_moves_the_rows_under_a_still_sweep, review

### R-XMZWD: Toggling one mark

enforced_by: test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::plain_m_marks_only_the_focused_open_button,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::shift_wins_and_both_toggle_keys_work_everywhere

### R-TH1N5: A plain click opens and clears

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::marking_clicks_open_nothing_and_a_plain_click_opens_and_clears,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::row_controls_neither_mark_nor_clear

### R-4VTQM: How open and marked rows look

enforced_by: review

### R-Y811D: Marks are the window's

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::a_reset_forgets_the_marks_and_the_not_started_lines,
review

### R-PTEYX: Only displayed marks count

Filtering or opening Hosts keeps hidden marks, but they are never counted or acted on.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::hidden_marks_survive_a_filter_and_hosts_and_are_never_counted,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::a_frame_counts_and_offers_only_the_marks_it_shows,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::a_failed_listing_offers_nothing_and_forgets_nothing

### R-83Z5B: Only a complete listing prunes marks

A partial, filtered, failed or non-authoritative reply does not establish that a session disappeared.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::only_a_complete_listing_forgets_a_vanished_mark

### R-14JB5: Escape clears marks in the list

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::escape_in_the_list_clears_the_marks_and_goes_on,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::escape_in_a_menu_keeps_the_marks

### R-H7KEC: Session shortcuts and row marking

enforced_by: test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::plain_m_marks_only_the_focused_open_button,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::session_shortcuts_act_on_the_open_session_while_another_is_marked

### R-YDSK5: A row's menu acts on its row

enforced_by: review

### R-N7VQZ: Single-session actions

enforced_by: review

### R-XDAA9: The marked bar

The bar shows **N marked**, **Stop** (R-RY01J), **Restart/Replace** (R-3V5KZ), applicable **Stop and suspend**,
**Suspend** and **Resume** (R-KS7NC), **Delete**, a metadata menu and Clear. The filters and any truncation warning
remain available.

During a Shift+drag the heading keeps its height and shows only the count, or the count and the earlier bar's inert
controls if sessions were already marked and displayed. Release shows the full wrapping bar for the new range (R-AE8SZ).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::the_bar_replaces_the_heading_and_the_cut_band_stays,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_keeps_the_heading_height_until_release,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_longer_count_moves_no_marked_bar_control,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_keeps_the_focused_bar_control_inert

### R-RY01J: Bulk Stop and Delete targets

Both actions take the marked rows displayed at acceptance, subject to these exclusions. Retired containerized sessions
support only Delete. The bar and marked menu omit plain Stop when every displayed mark is retired or belongs to a
session-owned billed sandbox. Otherwise, when every target of Stop or Delete is excluded, both surfaces disable that
action with help explaining why. Even one unresolved non-retired row keeps plain Stop visible.

Plain bulk Stop includes ordinary hosts, standalone Tensorlake hosts and Podman containers. It skips session-owned
environments whose provider replaces plain Stop with Stop and suspend, and sessions whose host details Farhelm can't
verify (R-X4PSX). Excluded rows keep their marks even when the exclusion arises while queued (R-Q4DVY). Filtering or a
session listing failure alone still leaves accepted work intact (R-7VQSH).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::both_marked_controls_distinguish_running_and_failed_deletions,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_batch_acts_only_on_the_marks_shown,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_explains_exclusions_and_keeps_their_marks,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::queued_stop_checks_the_registry_at_dispatch,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::unresolved_hosts_disable_both_marked_stop_controls,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::marked_environment_controls_follow_the_host_phase

### R-6WZNJ: Bulk metadata targets

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::each_metadata_action_takes_the_rows_its_own_menu_would,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::the_marked_menu_mutes_and_unmutes_only_the_eligible_rows

### R-EG5RF: Bulk metadata writes

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::metadata_writes_go_once_per_eligible_row_and_clear_the_marks

### R-KS7NC: Acting on marked environments

Show each environment action when at least one displayed mark qualifies. Group by environment host in display order.
Only session-owned Tensorlake sandboxes and Podman containers qualify. Skip standalone hosts (including standalone
Tensorlake hosts), retired sessions, environments changing state or being deleted, and hosts whose phase or pending
launch rules out the action (R-ETMN8). After a failed host refresh a retained host still permits Resume or Suspend where
otherwise available, with activity uncertain for Suspend. Stop and suspend needs current host details.

Check activity once per host before either action that can suspend (R-BTHWQ). Check the marks, host phase and pending
launches again after the reads and before dispatch. If Hosts is open or the session listing failed when the reads
finish, send nothing (R-PTEYX) and say on each checked row that is still marked that the action was not started. A row
with its own reason shows that reason instead. For Stop and suspend, compare with the action pressed or, once a question
is open, the question as last shown. If a session that would have stopped has since been unmarked, hidden, deleted,
retired or moved to another host, send nothing to its original host. Say that the selection changed on each other target
there that is still marked and displayed. A row the action already excludes for its own or its host's reason shows that
reason instead. These rows count as skipped, so the other hosts go on under R-BTHWQ. Confirming a reworded question
accepts its shorter list (R-G7ACS). Hold every eligible marked session on a host for the duration of its request. If any
marked sibling is locally busy, release the holds just taken there and send nothing to that host (R-87FAP).

Suspend and Resume clear pending work on success or a 504 carry-on reply. Follow host updates for the latter. Report
other failures on each affected row with the action name. For Stop and suspend, a 200 reports each Stop and the host's
suspension outcome separately (R-CCZG5). Only the helm's marked 504 is a neutral deadline notice on each target
(R-QNYE5). An unmarked timeout or other request failure reports a Stop failure.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::marked_environment_controls_follow_the_host_phase,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::marked_containers_offer_both_stops,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_failed_registry_still_allows_checked_suspend,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::filtering_a_stop_target_withholds_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_stop_target_filtered_out_during_the_check_withholds_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_stop_target_gone_before_the_press_withholds_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_stop_target_that_retires_or_changes_hosts_withholds_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_stop_target_unmarked_during_the_check_withholds_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::unmarking_with_a_click_during_the_check_starts_nothing_elsewhere,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_withheld_host_leaves_the_others_going,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_host_that_loses_its_only_target_asks_nothing,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_deleted_stop_target_only_narrows_an_open_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::opening_hosts_during_the_check_says_it_was_not_started,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_listing_that_fails_during_the_check_says_it_was_not_started,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::grouped_stop_holds_siblings_and_settles_each_result,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::only_a_marked_deadline_is_neutral, review

### R-YRP81: Batches run one request per host at a time

Different hosts progress independently. A second batch started while the first is still running has its own pace, so it
can send to a host the first batch is also working on.

For Suspend, Resume and Stop and suspend the one request covers all targets on that host, even for a single marked
session. In Stop and suspend the helm runs the selected Stops sequentially before attempting one Suspend.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_batch_sends_one_request_per_host_and_a_second_batch_keeps_its_own_pace,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::grouped_stop_holds_siblings_and_settles_each_result

### R-7VQSH: Accepted work is neither cancelled nor widened

Accepted queued rows remain pending until their completions finish.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_queued_row_is_pending_until_its_turn_and_free_after_it,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_hidden_bulk_stop_learns_its_baseline_when_the_row_returns,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::an_action_keeps_its_drawn_targets_still_shown_and_marked_and_gains_none

### R-87FAP: Bulk failures stay on their rows

Each refused row, including one engaged by its own question or rename, gets the ordinary action-specific not-started
message. With a locally busy sibling in a bulk environment action every marked row withheld on that host gets a
not-started explanation. A host failure stays on that host's marked rows. Once grouped Stops start, a failure leaves the
remaining Stops to run. Report it on the failed row and explain the withheld suspension on siblings without labelling
their Stops failures (R-CCZG5). Never undo successful work.

A request still waiting at the bound gets the ordinary waiting line on its row (R-FYHV7). An environment session's
Delete keeps its own notice (R-1CJK0). Bulk Suspend, Resume and Stop and suspend keep their own late reporting (R-KS7NC,
R-SQRNA, R-KND66).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_hidden_bulk_stop_learns_its_baseline_when_the_row_returns,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_skipped_bulk_stop_keeps_the_waiting_line,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_busy_sibling_withholds_only_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_refused_row_keeps_its_line_and_its_siblings_go_on,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::a_busy_row_gets_the_not_started_line_until_its_next_operation

### R-Q4DVY: When a finished batch clears its marks

An accepted batch clears its own targets when every completion has finished, including when some rows failed or were
refused, but only if the user has made no newer marking choice and opened no marked-actions menu or bulk question.
Otherwise it leaves the current marks alone, its original targets included, even if that newer menu or question was then
cancelled. A row that the bulk Stop host check excludes at dispatch (R-X4PSX), or a bulk Restart/Replace row skipped at
its turn because it changed while waiting (R-4B1FS, R-T6SEX), leaves the batch and keeps its mark. This includes a
queued Stop whose environment is now being deleted. A row not sent for another reason (the row is busy, a host change is
in flight, or a Delete or Restart/Replace is held back by an environment Delete still running there) counts as refused
and clears with the batch.

Starting a bulk activity check counts as a newer marking choice for earlier batches. Before acceptance, keep only
original targets still displayed and marked. Environment actions leave excluded rows marked. Once admitted, even a
failed row or one refused for a busy sibling follows the ordinary batch completion rule.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::completion_keeps_the_marks_of_a_later_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::queued_stop_checks_the_registry_at_dispatch,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_row_that_changes_while_it_waits_is_not_sent,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_session_skipped_after_confirmation_stays_marked,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_waiting_skip_preserves_a_newer_selection,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_busy_row_says_it_was_not_started_and_the_rest_go_on,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_host_change_that_begins_mid_batch_holds_back_the_rows_still_waiting,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::an_activity_read_protects_marks_from_an_older_completion,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::completion_keeps_a_target_marked_again,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::completion_keeps_the_marks_under_a_later_menu

### R-JB2D0: Pending rows block nothing else

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_queued_row_is_pending_until_its_turn_and_free_after_it,
review

### R-Y9ZAR: Automatic selection waits for Deletes

Every admitted Delete includes queued rows and other hosts.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::automatic_selection_waits_for_every_admitted_delete,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_stop_batch_holds_no_automatic_selection_back,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_timed_out_delete_keeps_its_session_from_opening_by_itself

### R-3V5KZ: When Restart/Replace is offered

**Restart/Replace** starts the marked sessions again after they ended, such as after a host reboot. It sits beside Stop.
Ended means stopped, exited, interrupted or failed (Error).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::restart_replace_is_offered_only_while_every_marked_session_has_ended

### R-CH7N8: Restart when possible, Replace when not

When a goal could start work without a message, leave that session alone. Explain on its row that the user should choose
Restart on that session alone. Never substitute Replace for a skipped Restart.

A session that can resume is never started over. A later press uses the current Resume offer, including after a refused
Restart. Identify each session that starts fresh in the question (R-4B1FS). The marked bar and menu give Restart's
warning about background jobs (R-ZHVGQ) and distinguish the two actions. Both can stop background jobs (R-A4QZ1,
R-6EZDQ). Restart leaves separate terminal tabs running. Replace closes them (R-CBH9A).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::retry_after_a_refused_restart_asks_before_replacing,
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::restart_replace_is_offered_only_while_every_marked_session_has_ended,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_right_press_on_a_marked_row_opens_the_marked_menu_with_lifecycle_actions,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::cursor_bulk_replace_is_refused_with_confirmations,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::cursor_bulk_replace_is_refused_even_when_confirmations_are_skipped,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_batch_can_resume_a_legacy_session_but_never_copies_one

### R-4B1FS: When Restart/Replace asks

No batch question authorizes resuming an active or unknown goal. Check each Codex (Farhelm) resume before dispatch and
skip it unless the goal is known to be inactive (R-D5TWK). The supervisor must refuse a bulk resume that no longer meets
that condition. Skip session confirmations changes neither check.

A batch of restarts alone runs on click. Before starting any work in a batch that includes replacements, ask once,
naming the replacements and explaining that each starts fresh and loses the prior session and output. Skip session
confirmations waives this question only if no replacement shows open terminal tabs or an unreliable last status and no
replacement would strand a retained draft or recovery text (R-WP6AH, R-CR7XB). Identify the sessions at risk of losing
either in that same question. Apply the exclusions in R-HEN3Y first.

The question lists every session it would act on. Apply the same confirmation and Skip rules on each new press,
including a replacement after a refused Restart loses Resume. A session whose listed failed run is no longer the one
shown, whose agent runs again, or that can no longer be started from here leaves it with a line on its row. Cancel sends
nothing and keeps the marks.

A session waiting for its turn after the press or the answer is not sent either if its row then shows another run or a
different action (R-T6SEX), it would lose an unsent draft or recovery text the user wasn't warned about, or it is no
longer one Restart/Replace is offered for (R-3V5KZ).

Accepted gap: if the list no longer holds the row at its turn (a filter hides it, say), a Restart of a failed session
goes ahead even if the session was restarted and failed again meanwhile. Why: it is still failed, and its conversation
continues.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::retry_after_a_refused_restart_asks_before_replacing,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::retry_after_a_refused_restart_respects_skip,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_draft_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::one_question_covers_a_press_that_would_close_tabs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_a_press_that_would_close_tabs_still_asks,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_restarted_sessions_tabs_do_not_make_the_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_restart_does_not_make_the_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_tab_beside_a_possibly_running_agent_makes_replace_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_replaced_session_whose_failed_run_changed_leaves_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_restarted_session_whose_failed_run_changed_leaves_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_listed_failed_run_that_ends_stays_in_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_session_whose_agent_runs_again_leaves_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_waiting_restart_is_not_sent_to_a_newer_failed_run,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_waiting_restart_is_not_sent_to_an_agent_that_came_back,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_suspended_environment_takes_its_session_out_of_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_each_request_carries_the_drawn_rows_consent,
review

### R-HEN3Y: Rows whose Replace would end a running agent

A row whose Replace would end an agent that may still be running is left out with a not-started line pointing to its own
Replace. With Skip session confirmations on, such a row is included, and the press asks first if the row shows an open
terminal tab, its last known status is no longer reliable or it would lose an unsent draft or recovery text (R-4B1FS).

Why: the helm creates a replacement before it removes the source, so a refused removal would leave both sessions.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_possibly_running_agent_stays_out_of_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_keeps_replace_out_of_the_batch_with_confirmations_on,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_each_request_carries_the_drawn_rows_consent

### R-QJK5S: Rows Restart/Replace leaves out

Retired containerized sessions are left out without a line and keep their marks. The same applies to sessions already
restarting, being replaced, or waiting their turn when another mark is free to start or a press arrives before redraw.
When every eligible session is already starting, the control is disabled with a reason (R-T6SEX). A session whose
environment is being deleted, suspended, stopped or changing is left out with a line saying so.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/retired_tests.rs::the_marked_bar_leaves_a_retired_row_out_of_every_batch,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_second_press_before_redraw_skips_both_held_rows,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_second_press_leaves_the_rows_already_starting_alone,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_session_in_a_frozen_environment_is_left_out_with_its_reason

### R-T6SEX: When Restart/Replace waits or is unavailable

While no marked session is free to start, the marked bar and the combined marked menu disable Restart/Replace and say
why. If every eligible session is already restarting, being replaced, or waiting its turn, explain the wait even when
other marks are unavailable for other reasons. Enable the control as soon as any marked session is free to start. While
a host change is in flight the control waits, with that reason as its help, and a row reached in that state is not sent;
nor is a row whose state changed while it waited so that it now shows another run or would get something else, which
says so instead. R-4B1FS says what happens to a session whose row isn't listed at its turn.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::the_button_is_unavailable_while_no_marked_session_could_start,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_refusal_reenables_the_bar_and_the_open_marked_menu,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::queued_replacements_leave_no_free_mark,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::unavailable_marks_do_not_hide_a_pending_restart,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_second_press_leaves_the_rows_already_starting_alone,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::restart_replace_waits_for_a_host_change,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_host_change_that_begins_mid_batch_holds_back_the_rows_still_waiting,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_row_that_changes_while_it_waits_is_not_sent,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_waiting_restart_is_not_sent_to_a_newer_failed_run,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_waiting_restart_is_not_sent_to_an_agent_that_came_back

### R-E517W: Restart/Replace progress and focus

The waiting line has no spinner or elapsed time. Progress starts at dispatch.

enforced_by: test:crates/gui/farhelm-gui/src/operations_tests.rs::only_bulk_starts_report_a_queued_hold,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::an_open_queued_session_shows_one_status_until_dispatch,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_second_press_leaves_the_rows_already_starting_alone,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_inactive_goal_keeps_plain_restart_progress,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_batch_restarts_one_session_per_host_at_a_time_and_each_row_shows_its_wait,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_yolo_refusal_asks_on_its_row_and_the_queue_moves_on,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_rows_yolo_question_shows_at_the_open_session_while_its_row_is_not_drawn,
review

### R-M73QC: Why metadata actions are unavailable

A deletion's own reason comes first, so a failed one points to Hosts (R-4S0RT).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::metadata_explains_a_pending_replace_and_its_yolo_question,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::metadata_explains_an_open_card_question,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::metadata_explains_the_activity_check_then_deletion

### R-0R196: Right press opens the menu at the pointer

Anywhere on a session row includes its status dot, notification bell and pin grip. The menu is kept inside the window. A
right press on a group header opens the group's menu the same way. Unlike a menu opened from the row's or header's ⋯
button or with Shift+F10, which moves with its row or header, a menu opened at the pointer stays at its opening
coordinates if the list shifts (for example when a row above disappears, changes height, or the list scrolls) and closes
if its row or group disappears.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_right_press_on_a_row_opens_its_menu_at_the_pointer,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_right_press_on_a_group_header_opens_the_groups_menu

### R-0SXN6: Shift+F10 opens the menu beside the row

On a marked row when two or more marked rows are displayed, Shift+F10 mirrors a right press and opens the combined
marked menu (R-3VDST) beside the row, while the row's ⋯ button still opens that row's own menu. On an unmarked row, a
lone marked row, or a group header, Shift+F10 opens that row's or group's own menu beside it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::shift_f10_on_a_focused_row_opens_its_menu_beside_it,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::shift_f10_on_a_group_header_opens_its_menu_beside_it,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::shift_f10_on_a_marked_row_opens_the_marked_menu_beside_it

### R-5MDE7: One right press moves the menu

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::one_right_press_moves_the_menu_to_another_row,
review

### R-3VDST: The combined marked menu

The combined menu holds the bar's applicable lifecycle actions (**Restart/Replace**, **Stop**, **Stop and suspend**,
**Suspend**, **Resume**, **Delete**), then a divider and the metadata actions, each acting as the bar's control does. A
right press or Shift+F10 on an unmarked row opens that row's own menu and leaves the marks as they are; with exactly one
row marked, a right press or Shift+F10 on it opens its own menu. The row's ⋯ button always opens that row's own menu
even while several rows are marked.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::shift_f10_on_a_marked_row_opens_the_marked_menu_beside_it,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_right_press_on_a_marked_row_opens_the_marked_menu_with_lifecycle_actions,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::a_right_press_on_an_unmarked_row_opens_its_own_menu_and_keeps_the_marks,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::with_one_mark_a_right_press_or_shift_f10_on_it_opens_its_own_menu

### R-9MZAJ: The status filter

The choice is a single-status segmented control.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::the_segments_are_a_radio_group_with_the_old_words_and_the_chip_after_them,
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::every_query_carries_both_the_host_and_the_status, review

### R-0BYNZ: Ended sessions only under All

enforced_by: review

### R-13BRV: Filters ignore mute

Beyond R-ZXCRA (a blocked session reads as waiting everywhere the app shows a status): a muted session matches the
filter of its real status.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::a_blocked_row_shows_under_waiting_and_never_under_running_or_idle,
review

### R-MQ0PF: A narrowed list keeps its count

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_count_line_says_n_or_n_of_m_and_a_cut_list_warns, review

### R-57D90: The host chip

When two or more listed hosts share a short name, the chip shows the host's full display name so filtered hosts can be
told apart. The tooltip carries no state or attention details. A removed host keeps the rail's unregistered placeholder,
with removal still available. The chip truncates long names and wraps below the status segments when needed.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::a_chosen_hosts_long_alias_is_cut_inside_its_chip_at_the_narrowest_sidebar,
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::a_colliding_host_expands_the_chip_and_empty_sentence,
review

### R-19DWA: Removing the host chip

enforced_by: review

### R-S7722: An empty filtered list names its filters

Examples: "No sessions on [host mark] devbox.", "No waiting sessions on [host mark] devbox." or "No waiting sessions."
Use the same mark and name as the host's chip (R-57D90), including for aliases, Local and removed hosts. This means the
full display name when another listed host shares the short name. Under Waiting, a quiet note below the sentence names
the built-in agents whose waits Farhelm detects automatically and says that others appear here only when they report
being blocked. A truncated listing keeps only its own message (R-W4RZH).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::a_colliding_host_expands_the_chip_and_empty_sentence,
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::every_empty_answer_names_its_filters_with_a_link_per_filter,
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::each_link_clears_its_own_filter_and_focuses_all,
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::a_cut_empty_answer_says_only_what_could_be_read,
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::the_filter_and_bell_explain_waits_without_ntfy

### R-P9JZX: Clearing a filter from the empty list

The buttons are styled as links below the message. The same focus rule holds when the chip's removal removes its focused
control.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::each_link_clears_its_own_filter_and_focuses_all

### R-5XCGX: The empty message while a filter loads

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::the_listing_view_is_unknown_while_a_filter_change_is_unanswered,
review

### R-W4RZH: Empty fleet and truncated no-match

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_empty_fleet_says_so_in_the_list_and_the_pane,
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::a_cut_empty_answer_says_only_what_could_be_read

### R-V16F1: Filters keep the stored order

The stored order includes the pin and group order.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::a_narrowed_listing_keeps_its_pins_first_in_their_order

### R-0D2WF: Sort orders and the shared pick

The helm remembers the pick together with the last-selected session, visit history and compact-row choice, as
preferences shared by every client.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::the_title_names_the_stored_order_and_follows_a_pushed_change,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::choosing_an_order_sends_only_its_sparse_write_and_rechoosing_sends_nothing,
review

### R-XYFE8: The API's default order

This is the API's default; it differs from the order the app shows by default (R-0D2WF).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::the_session_list_merges_every_host_into_one_creation_order,
test:crates/farhelm-helm/src/sessions_tests.rs::the_sort_parameter_selects_the_order_and_an_unknown_word_is_refused

### R-PFCSP: Two activity buckets

The buckets apply among unpinned sessions. The second holds every other session: idle, unclassified, ended, and anything
on an unreachable host.

enforced_by:
test:crates/farhelm-helm/src/aggregate.rs::activity_sorts_connected_running_and_waiting_first_regardless_of_key

### R-8TS0Q: The work-start key

A session promotes (its key advances) when it moves from known idle or waiting into running (both idle-to-running and
waiting-to-running count) and when it starts waiting on the user. Later output inside that burst, and a question that
stays on screen, leave the position alone.

Why: a question for the user is work the user should see.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::work_starts_and_activity_dates_follow_the_reading_transitions,
test:crates/farhelm-helm/src/aggregate.rs::activity_order_moves_for_a_new_burst_or_a_group_change_only

### R-EW78F: Only observed transitions count

enforced_by: review

### R-9G8S1: Idling and completion change the bucket only

A finished session drops below still-running work within its part of the list without its burst key moving. Continued
work in the same burst, a redraw of the same question, and completion do not advance the key.

enforced_by:
test:crates/farhelm-helm/src/aggregate.rs::status_and_staleness_flips_move_rows_between_groups_with_unchanged_keys,
test:crates/farhelm-helm/src/aggregate.rs::activity_order_moves_for_a_new_burst_or_a_group_change_only

### R-913E1: Creation time as the fallback key

enforced_by: test:crates/farhelm-proto/src/lib.rs::effective_work_start_falls_back_stably_and_saturates

### R-NV3RZ: Age and seen never move a row

They describe when the agent was last working (the session-status-row part).

enforced_by: review

### R-JD8ES: The order is authoritative data

enforced_by: review

### R-GXN8V: How a muted session sorts

The frozen key is the work-start key the session had when muted. A connected session waiting on the user still sorts
with active work, muted or not; when the wait ends it returns to the frozen key.

Why: so the question can promote it.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::mute_order_is_held_except_while_connected_and_waiting

### R-RHKJX: After a mute ends

enforced_by: review

### R-89RK6: Mute does not move pins

Mute's sort effect applies to the unpinned order only.

enforced_by: review

### R-7W7CZ: The quick switcher follows the activity order

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::ties_keep_activity_order_and_the_second_group_takes_the_better_value,
review

### R-VGB46: The quick switcher ignores pins and groups

enforced_by: review

### R-47865: Sidebar order

Within a group, the group's pins appear in their manual order before its other (unpinned) members.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins.rs::pins_lead_in_their_shared_order_and_the_rest_keep_the_helms,
review

### R-B6K0Q: What the chosen sort orders

Activity can move a session within its part, but never between groups, and never reorders groups.

enforced_by: review

### R-2JCMJ: Groups and pins are shared

There is no per-client copy.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_groups_share_roster_and_inherit_pins, review

### R-VF6NP: One group per session

enforced_by: review

### R-59JH0: Groups across hosts

Membership is keyed by host entry and session.

enforced_by: review

### R-YF39B: Move to group and New group…

**New group…** opens a naming dialog and creates one group containing the targeted sessions (the row's session, or the
marked sessions). New groups go at the end of the group order. If a complete, unfiltered session list shows, when the
dialog opens or while it is open, that some of them are gone, the dialog says how many and Create leaves them out, also
when a later list is filtered, cut or unreadable; if none is left, Create is unavailable. Only a complete, unfiltered
list counts here, also for the open session: the exception that R-269TH makes for it belongs to the selection, not to
this dialog. If a session is gone without that proof, the helm creates nothing and the dialog shows its refusal. When
opened for marked sessions, **New group…** clears the marks only once creation succeeds, so a refusal keeps the marks
for retry or cancellation.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::marked_new_group_keeps_marks_through_refusal_and_clears_them_on_success,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::new_group_leaves_out_a_session_that_went_while_it_was_open,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::new_group_is_unavailable_once_all_its_sessions_went,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_filtered_or_cut_list_leaves_no_session_out_of_a_new_group,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_session_proven_gone_stays_out_of_a_new_group,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::new_group_leaves_out_a_session_that_went_before_it_opened,
review

### R-EQEC0: Group naming dialogs

enforced_by: review

### R-GFF08: Group name rules

enforced_by: test:crates/farhelm-helm/src/store/session_groups.rs::group_names_trim_fold_and_bound_the_stored_name,
review

### R-AAY7F: Move to group destinations

A group is a destination even when a filter hides its header.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::row_menu_can_move_to_a_group_with_no_displayed_members,
test:crates/farhelm-helm/src/sessions_tests.rs::session_group_routes_keep_filtered_destinations_and_remove_empty_groups

### R-XX2VE: Moving a grouped pin by menu

enforced_by: test:crates/farhelm-helm/src/store.rs::session_groups_move_pins_between_areas_and_reject_stale_area, review

### R-0CXN2: Retired containerized sessions and groups

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/retired_tests.rs::a_retired_rows_menu_holds_delete_alone_and_says_why

### R-SPMA1: The group header menu

Each item shows when available (no Move up for the first group, for example).

enforced_by: review

### R-MRV4N: Ungroup

The pinned members append to the global pins in their group order.

enforced_by: review

### R-C17C9: Empty groups disappear

Import removes remote memberships even for hosts that come back (R-JM5AR). A group that also has local members survives
with those members.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::session_group_routes_keep_filtered_destinations_and_remove_empty_groups,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_prunes_groups_emptied_by_replaced_hosts, review

### R-0X06T: Lifecycle and group membership

enforced_by: test:crates/farhelm-helm/src/store.rs::session_groups_share_roster_and_inherit_pins, review

### R-D1N9C: Pin to top and Unpin

A new pin goes at the bottom of its group's pins, or of the global pins for an ungrouped session.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_pin_positions_append_and_repin_at_the_bottom

### R-XG8HX: Move up and Move down

The neighbors are the ones currently shown (under a filter, for example); the area is the global pins or one group's
pins.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::moves_name_the_displayed_neighbor_take_effect_under_the_hold_and_keep_focus,
test:crates/farhelm-helm/src/store.rs::session_pin_moves_use_paired_neighbors_and_keep_hidden_pins

### R-V1338: Pins on unreachable hosts

Pinning, unpinning and pin moves all work while the session's host is unreachable.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::pin_route_succeeds_on_an_unreachable_host, review

### R-CPW3S: Lifecycle and pins

Replace and Replace with carry the pin to the new session.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_pins_round_trip_and_replacement_inheritance, review

### R-5JDS2: Group indentation

The indent applies in either density (compact or not), and the guide runs from the first member to the last. The group's
pin separator sits inside the indent. Selection and marked fills, the row's hairline, its mark stripe and its grip are
not indented.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::members_keep_their_indent_when_the_list_goes_compact,
review

### R-VEAF9: The group header

enforced_by: review

### R-DCSD3: The group header count

N members match out of M. An incomplete count follows R-CYJQ1.

enforced_by: review

### R-F5QE5: Reveal a newly opened session

This happens once per opening, and a row already fully in view does not move; focus does not move (R-1AA63). If the
pointer is holding the order (R-N3XYY), a YOLO question in a listed row has focus (R-1QBY8), or the settled listing
leaves the session out, nothing scrolls then or later. While Hosts covers the list, the reveal waits. A reset that keeps
the open session is not an opening (R-TQH4R).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_switcher_pick_after_a_repeat_click_reveals_the_row_once,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_switcher_pick_waits_for_the_wider_query_reply,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_launch_waits_for_the_wider_query_reply,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::opening_a_collapsed_member_reveals_its_header,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_reset_keeps_the_open_session_without_revealing_it_again,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_pointer_hold_cancels_the_opened_rows_reveal,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::the_opened_row_waits_for_hosts_to_close,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::activating_a_clipped_row_without_a_pointer_hold_keeps_it_in_place,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_focused_row_question_cancels_the_opened_rows_reveal

### R-Q2579: Collapse is shared

Opening a member does not expand its group.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_collapsed_group_marks_its_open_member_without_expanding,
review

### R-Z0QZC: A collapsed group with the open session

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_collapsed_group_marks_its_open_member_without_expanding

### R-M7S37: The collapsed header's dot

The dot uses a live attention color and the same mark as that member's row, and its tooltip names that member and its
status. The header draws the dot only while collapsed and only when some member qualifies. Its accessible text gives the
same information. A blocked member counts as waiting (the session-status-row part).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_blocked_member_raises_its_collapsed_groups_mark_to_waiting,
review

### R-RBXFM: Displayed rows only

Marks and row actions follow what is shown under collapse and filters, not hidden rows.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_crosses_collapsed_groups_without_marking_hidden_members,
review

### R-NG7SP: Group context for assistive technology

Why: it gives screen-reader users the same group context as the indentation and guide.

enforced_by: review

### R-7HDBV: The pin glyph

The glyph is drawn in a subdued color; this is visual weight, not session mute.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::pin_and_unpin_regroup_the_list_with_the_glyph_and_the_separator

### R-XC924: The heavier separator

The separator has a small gap and follows the displayed leading contiguous run of global pins when anything follows it.
The same separator follows the last group when ungrouped sessions follow.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins.rs::the_separator_follows_the_leading_pinned_run_only_before_an_unpinned_row,
review

### R-TB2F9: The lighter separator

The run is the group's displayed leading run of pins.

enforced_by: review

### R-KDPKV: Separators under the hold

The new pin is held below the run by the order hold (R-N3XYY).

enforced_by: review

### R-1VJTC: The grip

A row, lone pin or lone group header with nowhere to land offers no grip. A row being dragged keeps its grip until the
drag ends, even if its last destination goes.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_collapsed_group_accepts_members_but_has_no_slot_for_a_single_pin,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::marked_pins_need_a_group_to_drag_together,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_shift_sweep_without_groups_keeps_the_anchor_gripless,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::escape_cancels_a_grip_drag_after_its_last_destination_disappears,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::movable_pins_have_a_named_grip_revealed_by_the_pointer

### R-5ER8E: Dropping a row on a group

The whole destination group is outlined and tinted during the drag.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::an_unpinned_drop_accepts_a_collapsed_header,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::an_unpinned_drop_joins_the_group_after_its_pins_while_held

### R-F9E7Q: Dropping out of a group

The strip appears below the groups while an unpinned member is dragged.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::an_unpinned_drag_draws_an_ungroup_strip_with_no_loose_rows

### R-ZVYM2: Unaccepted drops

Dragging cannot pin an unpinned row.

enforced_by: review

### R-RGZZS: Where a single pin lands

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_drop_on_the_drop_line_sends_one_move_that_the_hold_shows_at_once,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::an_empty_group_accepts_its_first_pin_and_moves_the_held_slot,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_drop_below_the_last_pins_middle_goes_after_it

### R-ENPXD: The whole-group target for a pin

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_pin_dropped_on_an_unpinned_member_appends_in_its_group,
review

### R-9MWR2: Dragging never pins or unpins

A dragged pin stays pinned, and an unpinned row stays unpinned.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_marked_drag_moves_a_mixed_set_without_reordering_pins,
review

### R-9F2H5: Moving a group by its grip

enforced_by: test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_group_drag_names_the_header_neighbor

### R-RJ1P1: Stale pin moves are refused

The check is made when the move is applied.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_pin_moves_refuse_stale_keys_and_roll_back_failed_writes,
test:crates/farhelm-helm/src/store.rs::session_groups_move_pins_between_areas_and_reject_stale_area

### R-7PYY6: Cancelling a drag

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::escape_a_lost_release_and_a_release_outside_send_nothing,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::the_escape_that_ends_a_drag_goes_no_further

### R-R589K: Keyboard equivalents of drags

enforced_by: review

### R-GDDGH: New pins under the hold

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::a_pin_made_during_the_hold_waits_in_place_with_no_moves

### R-588EJ: Dragging marked rows

N is the number of other sessions carried.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_marked_drag_moves_a_mixed_set_without_reordering_pins,
review

### R-135W9: Where a multi-session drag lands

The remove strip is the one of R-F9E7Q, shown when there are no ungrouped rows.

enforced_by: review

### R-SS57H: Pins in a multi-session drop

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_marked_drag_moves_a_mixed_set_without_reordering_pins

### R-TFVJE: A multi-session drop's outcome

The sessions stay marked afterwards.

enforced_by: review

### R-R2KMC: Edge scrolling during a drag

Why: so a group outside the viewport can be reached.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_stationary_edge_drag_reaches_a_group_beyond_the_viewport

### R-N3XYY: The order hold

The hold keeps a row from moving out from under the pointer on its way to a click. Its snapshot is discarded when it
ends. The shared pin order, group order and chosen unpinned order stay authoritative throughout.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::the_pointer_holds_the_order_and_leaving_releases_it

### R-4WMYZ: When the hold ends

When the hold ends the client shows the authoritative order again. A successful menu group move, New group or Ungroup in
this window ends the hold on the helm's reply, after the pushed update (R-6XCCZ). This applies even while a menu, naming
dialog or sweep is open. R-PC5WR covers only the pointer leaving or staying still. The next pointer activity starts a
fresh hold.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::row_menu_can_move_to_a_group_with_no_displayed_members,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_menu_move_and_global_pins_end_the_hold,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::each_marked_menu_move_ends_its_own_hold,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::new_group_shows_its_header_when_the_dialog_closes_over_the_rows,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::keyboard_ungroup_returns_focus_home_and_releases_the_header,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_refused_menu_move_keeps_the_hold,
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::five_seconds_of_stillness_release_the_hold_and_movement_restarts_them,
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::a_scroll_over_the_rows_counts_as_movement

### R-691HH: Rows during a hold

A new session moves no row above it until the hold ends and it takes its place.

Why: a deleted session must not stay clickable.

enforced_by: review

### R-3E27M: A different list is not held

Asking for a different host, filter or order opens a different list, even when it contains the same rows in the same
order. Reset the scroll position before revealing a focused YOLO answer (R-1QBY8). Ordinary pushes to the same list keep
the scroll position.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/hold.rs::a_different_list_ends_the_hold,
test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::tab_reveals_the_clear_links_below_the_waiting_note,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_different_query_starts_at_the_top_even_with_identical_rows,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::a_change_to_the_listing_keeps_the_scroll_position,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_late_filter_reply_keeps_the_focused_answer_in_view,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::tab_shows_every_control_of_a_row_with_a_tall_question_asked_at_the_top

### R-PC5WR: What keeps the hold

enforced_by: test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::an_open_row_menu_keeps_the_hold,
test:crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs::a_sweep_keeps_the_order_held_after_pointer_stillness,
review

### R-AFZW1: Manual reorders show within held slots

Manual reorders show at once, within the held slots.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::moves_name_the_displayed_neighbor_take_effect_under_the_hold_and_keep_focus

### R-3ZX81: This window's cross-area drag

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::a_drop_on_the_drop_line_sends_one_move_that_the_hold_shows_at_once,
test:crates/gui/farhelm-gui/src/session_list/pin_drag_tests.rs::an_unpinned_drop_joins_the_group_after_its_pins_while_held

### R-4M6RN: Other changes during a hold

These are membership and pin or unpin changes apart from this window's own cross-area drag (R-3ZX81) and the group
actions that end the hold (R-4WMYZ). When the hold ends the rows take their proper places.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::a_menu_move_and_global_pins_end_the_hold,
test:crates/gui/farhelm-gui/src/session_list/groups_tests.rs::each_marked_menu_move_ends_its_own_hold, review

### R-BBVS2: New pins are not Move neighbors

Beyond R-GDDGH (a newly pinned row waiting for the hold to end has no grip or Move actions): original pins cannot use
newly pinned rows as Move neighbors until the hold ends.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::a_pin_made_during_the_hold_waits_in_place_with_no_moves

### R-H5R6G: The whole list at every layer

Every supervisor answers a listing with its entire list in one reply; the helm holds every host's list in memory and
sorts and filters the whole fleet there; a client receives one array and holds all of it, and every row is reachable by
scrolling. Holding the whole list does not mean drawing it: the desktop app builds only the rows in view and a few
beyond its edges, so assistive technology and the test bridge see only those (R-WA74T, R-FPE95).

Why: the fleet this product is for is tens of sessions across a few hosts, not thousands, and the design assumes that
scale outright.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_refresh_replaces_the_cache_with_the_whole_list,
test:crates/gui/farhelm-gui/src/session_list/list_tests.rs::only_the_rows_in_view_are_drawn_and_scrolling_reaches_every_row,
review

### R-39S32: The listing cap

The cap applies to each reply (a supervisor's listing, the helm's merged listing). A cut list says so in the same place
the count lives, rather than presenting a partial list as the whole one. The wording "list truncated" means exactly that
the cap was hit, never that something went wrong reading.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::the_cap_cuts_the_sorted_filtered_array_and_flags_it,
test:crates/farhelm-supervisor/src/service/listing.rs::the_cap_keeps_the_newest_rows_and_flags_only_a_real_cut,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_count_line_says_n_or_n_of_m_and_a_cut_list_warns

### R-BC26T: No paging at any layer

The helm and every client may hold and sort the entire fleet in memory.

enforced_by: review

### R-EQ5F2: Beyond the cap

A fleet that outgrows the cap is outside what this product is built for and sees a truncated list; no further handling
is planned. The notice in the navigation rail's bell explains which list was cut and how to see hidden sessions again,
and asks for feedback (R-B3WX3).

Accepted: the fleet this product is for is tens of sessions across a few hosts, not thousands, and the design assumes
that scale outright.

enforced_by: review
