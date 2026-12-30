+++
kind = "area"
scope = "Host rail and Hosts panel, host filter, version-skew words and Update buttons, compact attention list (sign-in, progress, problems, updates), Always update, host dialog layout"
+++

# Hosts in the sidebar

How hosts appear around the session list: the host rail and its host filter, the Hosts panel that swaps in for the
sessions, the version-skew words and Update buttons, an Update's progress on its row, and the compact attention list
above the sessions. What a connection phase means is in the hosts-connection part, what setup, Update and uninstall do
in the hosts-provisioning part, the installed desktop app's own update in the app-updates part, and the session list
itself in the session-list part.

## Summary

**The host rail**

- R-39AY2: One flat session list spans all registered hosts, with an always-visible host rail: **All** (initially
  selected), hosts in registry order, **Add host**.
- R-XXTAK: Each rail avatar uses its host's icon and color with a short-name caption truncated to the 56px rail; the
  local caption is `Local` unless aliased.
- R-F1PHB: The collapsed rail is 56px wide and never widens on hover or keyboard focus.
- R-TNNA4: Avatar tooltips and accessible names carry display name, destination when different, and state; local is
  `Local (this machine)` unless aliased.
- R-CF9KE: Each rail avatar always shows its host's connection state, with name and phase on hover and to screen
  readers; R-8E8QE (the hosts-connection part) states the same promise.
- R-X5SGW: Rail avatar marks: connection dot (phase), update badge, ring for setup/update/uninstall, dimmed when
  unreachable; host colors identify hosts only.
- R-13RXQ: A setup, Update or uninstall warning has its own avatar mark and hover. Acknowledging or dismissing it
  changes neither diagnostic nor connection state.
- R-6V03Q: A setup, Update or uninstall that fails or is uncertain while Hosts is closed puts a warning mark on the rail
  avatar until Hosts opens, a later run of that same action succeeds, setup recovery by discovery resolves that failed
  setup, or Adopt clears that failed uninstall while it is still the latest run (a retry or another action does not
  clear it). A setup or Update that finishes with a warning the user hasn't already dismissed marks the avatar until a
  clean setup or Update, Adopt or Dismiss. Opening Hosts does not clear that mark. An uninstall refused before it
  starts, or whose reply can't be used, raises no mark by itself (see detail).
- R-NCQ3X: An uncertain initial Add marks only its authoritative matching host if one registered; otherwise its Add
  notice remains.
- R-8TFXG: An uncertain Update after a destination or installation change warns that host entry; Connected or a current
  version alone does not acknowledge it.
- R-7M61P: A failed registry refresh keeps the avatars, naming their state as last-read; a failed first read invents no
  hosts.
- R-RAXFJ: The rail scrolls independently while Hosts, Settings and Help stay reachable at its foot.
- R-QVCRM: While the downloads list (R-XWERQ) has an entry or is open, the rail shows a Downloads button between the
  notices bell and the metered count, with the running count if any. Otherwise the button is absent. A red badge counts
  waiting failures beside the running count when expanded and in its place when collapsed. With only saved results
  waiting, the button shows no count. Hover help and the accessible name give running, saved and failed counts.
- R-K8ZS0: Between the notices bell and Hosts the rail counts registered metered environments running or possibly
  billing. It hides zero and warns in amber for uncertain state, failed deletion or a connected host reporting zero
  sessions on a successful refresh. Hover and the accessible name explain the count and flag a failed registry refresh.
  A press opens Hosts at the first counted host in registry order without changing the filter.
- R-8NRSF: The rail's Hosts control shows ↑ when any avatar has an update badge: red if any update is required, else
  amber; its help gives the host count.
- R-JNBM8: A keyboard-reachable button below Hosts, Settings and Help expands the whole rail to 220px (» / « with named
  labels) and exposes its expanded state.
- R-S9E1X: Expanded rail rows show name and destination, truncate long names (full in tooltip and accessible name),
  label all controls, and select as one target (more in detail).
- R-2G9MF: Rail expansion is a helm preference shared by every client, so a window opens with the rail as last left; a
  helm with none starts collapsed.
- R-8HE7H: Touch screens follow the same host-rail rules.

**The host filter**

- R-Y45SE: Choosing a host sends a server-side query at once and is not persisted; All widens it again; status, sort and
  selected session stay unchanged.
- R-DCX45: Unavailable hosts keep their last-known sessions; a removed selected host stays selected and unavailable
  until another host or All is chosen.

**The Hosts panel**

- R-Q4HRN: The **Hosts** control swaps session content for host management, keeping query, sort, selection and details
  choice; attention hosts stay visible when closed.
- R-84SW3: The Sessions focus shortcut from the displayed session pane (R-59R82), All, a host avatar, an accepted
  quick-switcher pick or launcher handoff (Clone, Restart with…, Replace with… included) returns to Sessions; a refused
  one does not.
- R-JB20V: Host and session reading, sounds and in-flight host work continue while Hosts conceals them; rail menus and
  host dialogs stay available over Sessions.
- R-TK8NV: Hosts never opens by itself.
- R-1AZV3: While Hosts is closed, a host setup or host command that was refused, didn't start, didn't finish in time or
  has to be chosen again posts a notice, if its message shows only in Hosts; the notice's button opens Hosts. A refusal
  that raises the host warning mark (R-6V03Q) posts none. When launches stop blocking host changes, clear a launch
  refusal at the top of Hosts for setup (including Re-run), Update (including Update all) or removal if Hosts showed it
  or the user dismissed its notice. Otherwise keep any notice still posted for it, put the line in past tense with retry
  advice and clear it on dismissal of that notice or at the end of the next Hosts visit. The usual replacement and
  withdrawal rules still apply (detail). Leave unrelated errors alone. For a user-started Uninstall, Update or Re-run,
  end SSH sign-in quietly, without a failure notice, red line or warning mark, only when the user cancelled and Farhelm
  confirms sign-in ended without connecting before confirmation or start. Report expiry, failure, uncertainty and
  cancellation after confirmation or start.
- R-VQBJT: Hosts has one header row with the host count, an unpersisted details switch, the secondary add action and
  Update all.
- R-NBDPZ: Every expanded host row shows phase words (Connected included); actions open from the row or avatar menu;
  details show per-row facts (list in detail). Hosts offers Copy for the connection failure, host refusal dialogs, and
  failed setup, Update or uninstall errors as displayed. A closed row with an undismissed setup or Update warning shows
  an indicator that opens that warning.
- R-3YMM2: Hosts and sidebar attention show a session-owned environment's alias when set. Otherwise they show the
  recipe, kind of environment, container host if applicable and a short resource suffix. The editor uses the stored
  alias. Suspend keeps the full registry name. Surfaces identifying the resource keep its exact name, and the ones
  listed in detail show the environment's label beside it.
- R-X1ZRS: The Update all inside Hosts still considers every remote host whose individual Update is available at the
  click (what it sends: R-67TBP), not only the attention list's rows.
- R-45V35: Host setup, removal, uninstall and refusal dialogs pin header and answers; a window too short for them
  scrolls the whole card.
- R-E05H7: In these host dialogs, a shortened heading keeps the full destination in the body.

**Version skew and Update**

- R-A3JGM: A compatible supervisor on an older build stays connected and usable, labelled `Old version`; an incompatible
  protocol remains `Needs update`.
- R-15A3P: A supervisor newer than the helm (a newer build on the same protocol, or a higher protocol) reads `Too new`,
  gets no Update, and its hover and Hosts details name both versions (and both protocols when they differ) and advise
  updating Farhelm on this machine.
- R-W45YC: If either build string is not a semantic version, or the helm is an unreleased dev build, build age is
  unknown and an otherwise connected row stays `Connected`; protocol skew still reads as R-A3JGM and R-15A3P say.
- R-B6TC1: Remote hosts with Update available get an outlined ↑ Update button (amber optional, red required) that
  updates without confirmation (exceptions in detail).
- R-TSR6T: The helm's own machine is not updated from the panel (greyed Update says how), except in the installed
  desktop app, where the local row always offers Update.
- R-CCWQD: The update badge and attention Update rows need a compatible older build or lower protocol plus an available
  Update action; an available action alone is not enough.

**An Update's progress on its row**

- R-0JGEP: A running update never opens its host row by itself. The row shows `Updating…` until a progress snapshot
  exists, then the current step, step count and client-measured elapsed time.
- R-CM77P: Hovering a running update's status opens the same card as a working host in the attention list, with every
  step and its status (contents in detail).
- R-1JGF5: In a short window the card's step list shrinks keeping the current step visible; oversized detail becomes a
  tail preview with `Full details in Hosts` (exceptions in detail).
- R-J21MP: The update hover card uses the shared hover delay and beside-the-sidebar placement, is absent on touch, and
  adds no keyboard stop to the status label.
- R-1M6XG: Reduced-motion settings replace the animated progress indicator with a static one.
- R-R0M7T: Row and hover use the plan's readable step names and fixed step colors: done green, running pulsing amber,
  pending/unchanged grey, degraded amber warning, failed red.
- R-7RRYK: Success returns the status spot to its normal label and leaves the row folded (unless global details are on
  or this visit opened the row's details from the attention list), keeping a warning indicator on the closed row when
  the run finished with an undismissed warning. Failure or an uncertain outcome expands it.

**The attention list: place and rows**

- R-BTJAS: When hosts need attention, a compact host list sits below the app bar, above the list title and status
  filter, and stays visible while sessions scroll.
- R-6SPBZ: The compact attention list is absent when nothing needs attention and while Hosts is open.
- R-236HN: With no undismissed host needing attention, the attention list disappears.
- R-6KH77: The attention list above sessions has one row per host with its rail mark, name, state and the action that
  state offers. The row and progress card use the short name, or the full display name if another listed host shares
  that short name. Unaliased session-owned environments keep their Hosts label (R-3YMM2).
- R-9ZQ3Y: SSH sign-in rows (Waiting for sign-in / Answer; Sign-in needed / Sign in) count as problems and take
  precedence over the host's other status. **Sign-in needed** also states whether the last sign-in was refused,
  cancelled or expired when the running helm knows which (R-K0SBY). With no question open, Sign in is unavailable and
  says why while a session launch this window sent is pending, another request that holds that host's actions is in
  flight, or a setup, update, uninstall or address-change check the user started on that host has not finished its own
  sign-in.
- R-2CZJV: For other hosts, live setup, update or uninstall progress shows ahead of a required update or a problem, and
  a problem shows ahead of an optional update (a required protocol-skew update takes precedence over a credential,
  setup, Update or uninstall warning).
- R-8VXDR: Attention rows are ordered problems, then working hosts, then updates, in registry (rail) order within each
  group.
- R-7PNC1: Working rows say Setting up/Updating/Uninstalling (the run's actual verb) plus the step name when known, with
  a progress bar and no action button.
- R-S21X7: Hovering a working row or focusing its identity button opens the shared progress card; before step data, the
  row shares the button's plain tooltip.
- R-AYWDD: A connection interruption during setup, update or uninstall does not replace its progress row with a problem.
- R-JPHQX: Problem rows offer Details for a fixed set of conditions, including failed outbound tunnels on connected SSH
  and environment hosts, setup and Update warnings, and failed or unknown-outcome uninstalls (list in detail). A
  protocol skew with a required Update stays an Update row even alongside a credential, setup, Update or uninstall
  warning, and an environment being destroyed is a working Deleting row. When the provider confirms absence (R-08DR0),
  an existing problem row names the missing sandbox or container and points to Delete in Hosts even while Connecting. An
  Unreachable remote host where Farhelm is stopped or missing, and whose entry Update accepts (R-NH767), reads **Farhelm
  not running** and points to **Update** in its menu in Hosts. Confirmed absence takes precedence. An Unreachable local
  host with no supervisor running also reads **Farhelm not running** and points to quitting and reopening Farhelm.
- R-9Z36J: Connecting, connected current, usable newer-build and ordinarily suspended environment hosts need no row
  absent other warnings; a host leaves when it clears.
- R-QSNZS: Details, or a press on a row outside its button, shows Hosts with that host's row in view and its menu toggle
  focused; the session filter is unchanged. That row's details, its last connection failure and any undismissed setup or
  Update warning show for that visit (what ends it sooner is in detail) even with the details switch off, without
  unfolding a folded run (a running Update's included). The failure stays exposed through retries. The switch keeps its
  setting.

**The attention list: the amber cue**

- R-XJVWX: An attention row has an amber left edge while SSH needs an answer or retry, a setup, Update or uninstall
  failed or is uncertain, a finished setup or Update has an undismissed warning, or the host has an identity or
  ownership problem (another owner on a different protocol version gives none, see detail).
- R-GE1TY: When such a condition first appears in a visible row, an amber light travels from the window centre and
  flashes the row (about 1 s, no focus or input; reduced motion in detail).
- R-FAQTN: Ordinary connection retries get neither the cue nor the amber edge.
- R-H9CKS: Problems already present in the first snapshot do not replay the cue when the app reconnects.

**The attention list: updates**

- R-X9NQB: Update rows use the rail's update-badge test and offer Update; a required update says the host's sessions
  stay unreachable until updated and stays an Update row even if undelivered credentials or a setup, Update or uninstall
  warning is also present.
- R-KNYCP: The header reads 'N hosts need attention' and offers Update all only when 2+ displayed rows offer Update; it
  updates exactly those hosts, independently.
- R-TH874: These Update actions keep their existing confirmations and refusals.
- R-4NQ49: With automatic remote updates off and an Update row shown, the header offers Always update: update those
  hosts, then turn the preference on.
- R-Q69SB: If Always update's save fails, updates keep running. While the preference reads off, show an error with Try
  again until a newer choice. An import that replaced or may have replaced configuration also clears the error, even if
  Settings closed. A refusal before any change leaves the error alone. The error never keeps an otherwise empty list
  visible.
- R-3Z04J: A successful Always update save hides the button and Settings shows the switch enabled.
- R-M37S7: A change in what the attention list draws (rows, their words, the header's buttons or error) closes the
  session menus below it and the marked menu; a step or step-count progress tick does not.
- R-J1X1F: Step-name changes in the attention list do not invalidate session menus below it.
- R-Y6P3D: The attention list's close control dismisses only optional Update rows, never required updates, problems or
  working hosts (a setup or Update warning has its own Dismiss in Hosts, R-NBDPZ).
- R-M8TK3: Dismissing Update reminders with the list's close control keeps rail badges, ends when a host outside the
  dismissed set gains an update, and is in-memory only, so restarts and resets bring reminders back. It does not track
  the helm's build.

## Rules

### R-39AY2: One list across hosts, with a host rail

One flat list covers all registered hosts. The rail is always visible: **All** starts selected, followed by each
registered host in registry order and then **Add host**.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::the_rail_lists_all_then_registered_hosts_in_order_with_their_names,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::add_host_is_the_rails_last_entry_with_its_name_help_and_role

### R-XXTAK: Avatars and captions

Each avatar uses that host's chosen icon and color, with its short name in a small caption underneath, truncated to the
56px rail. The local caption is `Local` unless the local host has an alias.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::the_rail_takes_its_56_pixels_of_the_sidebar_and_cuts_long_captions,
review

### R-F1PHB: The collapsed rail never widens

Only the expand button of R-JNBM8 widens it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::the_rail_takes_its_56_pixels_of_the_sidebar_and_cuts_long_captions,
review

### R-TNNA4: What an avatar's help says

Each avatar's tooltip and accessible name carry its display name, its destination when different, and its state,
including any existing last-read or attention explanation. The local display name is `Local (this machine)` unless
aliased, with no destination suffix.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::identity_names_local_and_adds_a_destination_only_when_it_differs,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::an_avatars_hover_help_is_its_name,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::state_words_keep_the_old_tooltips_order

### R-CF9KE: Connection state is always on the avatar

R-8E8QE in the hosts-connection part states the same promise; a change to one is a change to both.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::each_avatar_draws_its_dot_and_names_its_phase

### R-X5SGW: Avatar marks

A connection dot keeps the phase's meaning; an available update adds a badge; setup, update or uninstall in progress
adds a ring; an unreachable host's identity mark is dimmed. Host colors identify hosts independently of state.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::each_avatar_draws_its_dot_and_names_its_phase,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::behind_remote_hosts_show_the_update_badge_and_hosts_counts_them,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::running_work_rings_the_avatar_and_names_the_work,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::a_red_phase_stays_red_beside_undelivered_credentials,
review

### R-13RXQ: The setup, Update or uninstall warning mark

The warning mark and its hover explanation sit alongside the connection dot, available-update badge and any running
ring. The hover's words match the kind of warning. Acknowledging or dismissing the warning does not change the host's
diagnostic or connection state. A dismissed warning stays readable under Hosts details.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::a_failed_update_marks_the_avatar_until_hosts_opens,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::the_hosts_control_acknowledges_the_warning_and_failures_while_it_shows_warn_nothing,
review

### R-6V03Q: How long the warning mark lasts

When a setup, Update or uninstall fails or has an uncertain outcome while Hosts is closed, the host's rail avatar shows
a warning mark until Hosts is opened or a later run of that same action succeeds. Starting a retry does not acknowledge
the warning, and an unrelated action does not clear it. Setup recovery by discovery can resolve the same failed setup
run, and so clear the warning. Adopt clears a failed uninstall's mark while that uninstall is still the host's latest
run. It does not clear the mark of an uncertain uninstall, or of one that another run has replaced.

An outcome is uncertain when a run in progress disappears or is replaced during the same UI session while the host stays
listed, or when the reply to a setup or Update request can't be used. An uninstall request that is refused, or whose
reply can't be used, raises no mark. A dialog shows the message, or it waits in Hosts with a notice (R-1AZV3). If its
run started after all, that run's own result still marks the avatar. Runs are not kept across a restart of Farhelm, so
none is reported as uncertain after one.

The mark of a setup or Update that finished with a warning not already dismissed stays until a clean setup or Update,
Adopt, or the user's Dismiss (R-ADE27). A host without a rail avatar (R-45WQF) shows all of these warnings in the
attention list and Hosts only.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_failure_while_hosts_is_closed_warns_until_hosts_opens,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::only_a_later_success_of_the_same_action_clears_the_warning,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_run_that_ends_unseen_is_uncertain,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::uninstall_results_warn_only_while_hosts_is_closed,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::replacing_a_failed_uninstall_keeps_its_mark,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::adopting_from_the_avatar_clears_the_failed_uninstall_but_retry_does_not,
review

### R-NCQ3X: An uncertain initial Add

When an initial Add (host setup) ends with an uncertain outcome, the warning marks only its authoritative matching host,
if one has registered; otherwise the existing Add notice remains and no host is marked.

enforced_by: review

### R-8TFXG: An uncertain Update

A destination or installation change that leaves an Update outcome uncertain warns that same host entry. A Connected
state, or a current version, alone does not acknowledge (clear) the mark.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_withdrawn_run_warns_and_the_next_run_does_not,
review

### R-7M61P: A failed registry refresh

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::a_failed_registry_refresh_names_the_avatars_state_as_last_read,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::a_host_list_never_read_shows_the_unavailable_status,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_failed_read_keeps_the_rows_it_had_and_says_so

### R-RAXFJ: The rail scrolls; its foot stays

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::a_long_host_list_scrolls_above_the_foot_which_stays_put

### R-QVCRM: The Downloads button

The button has a label when expanded (R-S9E1X). The red badge gives the number of failures beside the running count when
expanded and in its place when collapsed. With only saved results waiting, the button shows no count.

enforced_by: test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::only_failed_saves_have_a_badge_and_red_edge,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::the_last_row_leaves_the_panel_and_its_anchor_until_close,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::downloads_fit_above_metered_hosts_in_both_rail_widths

### R-K8ZS0: Environments that may be billing

Count each registered environment whose provider charges for running it and whose compute is running or uncertain,
including both session-owned and standalone hosts. A failed connection alone never establishes that billing stopped.
This count is separate from the avatars' connection dots. It says nothing about resources outside this helm's registry
or snapshot storage charges (R-D3VYB, R-ZCW1J).

The button has a label when expanded (R-S9E1X). It turns amber if any counted host's running state is uncertain,
deletion failed or a connected host's successful refresh showed no sessions. Hover help and the accessible name give the
breakdown, including the reasons for amber, and disclose a failed registry refresh (R-7M61P). A press opens Hosts at the
first counted host in registry order without changing the session filter.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::metered_hosts_count_the_whole_registry_and_reveal_the_first_match,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::metered_host_warnings_explain_the_risk

### R-8NRSF: The Hosts control's arrow

The Hosts control at the foot of the rail carries an `↑` whenever any rail avatar has an available-update badge. It is
red when any update is required, amber otherwise. Its accessible name and hover help give the number of hosts.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::behind_remote_hosts_show_the_update_badge_and_hosts_counts_them,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::hosts_names_one_update_and_drops_its_arrow_when_none_is_left

### R-JNBM8: Expanding the rail

An ordinary keyboard-reachable button below Hosts, Settings and Help shows » and "Expand navigation rail" while
collapsed, or « Collapse and "Collapse navigation rail" while expanded, and exposes its expanded state. It expands the
whole rail, its foot included, to 220px beside the session list.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::the_expand_control_sits_below_help_with_the_old_toggles_words,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::tab_reaches_the_control_and_enter_and_space_toggle_it_keeping_focus,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::the_sidebar_widens_by_164_pixels_down_to_the_main_panes_floor

### R-S9E1X: The expanded rail

Expanded host rows show the display name and, when different, a smaller destination underneath. Long names truncate and
remain available in the tooltip (cut at eight lines, like all short hover help) and in full in the accessible name.
Captions disappear; All hosts, Add host and the foot controls show labels; each whole row highlights and selects as one
click target. Picking a host keeps the rail expanded. Badges, menus and actions keep their behavior.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::the_expanded_rail_names_its_rows_and_keeps_every_mark_in_its_column,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::choosing_and_badges_work_in_the_expanded_rail,
test:crates/gui/farhelm-gui/src/session_list/host_rail/avatar_menu_tests.rs::the_expanded_rows_menu_opens_beside_its_icon_box

### R-2G9MF: Expansion is a shared helm preference

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::the_rail_follows_the_stored_preference_and_its_pushes,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::expanding_writes_the_preference_and_shows_the_choice_in_flight

### R-8HE7H: Touch

Touch screens follow the same rules as pointer and keyboard for the host rail.

enforced_by: review

### R-Y45SE: Choosing a host

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::choosing_a_host_sends_its_query_once_and_all_sends_an_empty_one,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::a_reset_forgets_the_choice, review

### R-DCX45: Unavailable and removed hosts in the filter

A removed selected host remains explicitly selected, and unavailable, until another host or All is chosen.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::a_removed_chosen_host_keeps_a_pressed_inert_placeholder,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::a_registry_change_keeps_the_chosen_host_by_id_through_rename_reorder_and_return,
review

### R-Q4HRN: The Hosts control

The **Hosts** control sits above Settings and Help and swaps session content for complete host management; hosts that
need attention stay visible in the compact list above sessions while management is closed. Sessions is shown initially;
opening or closing Hosts keeps the current query, sort, selected session and details choice. The control keeps focus and
exposes its pressed and expanded state.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::hosts_swaps_the_list_for_the_panel_and_back_keeping_focus,
review

### R-84SW3: What returns from Hosts to Sessions

The Sessions focus shortcut from the displayed session pane (R-59R82), All or a host avatar returns to Sessions, as does
an accepted quick-switcher pick or New handoff: the session header's Clone, Restart with… and Replace with… are
included, and so is the interrupted card's Replace with…. A refused handoff leaves the panel as it was.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_leave_hosts_and_keep_a_hidden_selection,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::session_list_keys_from_header_and_transcript,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::choosing_all_or_a_host_returns_from_the_panel_to_sessions,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_pick_leaves_the_hosts_panel_and_a_refused_widening_keeps_both_choices,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::the_new_action_leaves_the_hosts_panel_only_when_new_opens,
review

### R-JB20V: What keeps running behind Hosts

Host reading, session reading, sounds and in-flight host work continue while their ordinary content is concealed by the
Hosts panel. Rail menus and host dialogs remain available over Sessions.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_run_keeps_its_clock_while_hosts_is_closed_and_a_reset_starts_it_over,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::dialogs_from_an_avatars_menu_keep_sessions_and_return_focus_where_it_was,
review

### R-TK8NV: Hosts never opens by itself

Not on a failed setup or update either: the rail's warning mark (R-6V03Q), the attention list (R-QSNZS) and the notice
for a refusal waiting in Hosts (R-1AZV3) lead the user there.

enforced_by: review

### R-1AZV3: A refusal waiting in Hosts is announced

The notice says that there is a message, without repeating it, and names the host when it is one that Hosts lists.
Opening it brings that host's row into view. It goes when Hosts opens, when its message is replaced or cleared, when the
user starts another command on that host, when the host is gone, or on a reset. A line at the top of Hosts is shared by
all hosts, so work on another host, or opening Add host, can clear it. A warning mark left by an earlier setup, Update
or uninstall doesn't hold a notice back (R-6V03Q).

For these setup, Update and removal lines, showing the line in Hosts or dismissing its notice while a launch still
blocks the action counts even if Hosts is closed when the wait ends. Clear that line then. Otherwise any notice still
posted for it stays and the line explains that the action did not start because a session was starting and suggests
trying again. Dismissing that notice clears the line. Opening Hosts withdraws the notice and keeps the explanation until
the user leaves Hosts. Automatic withdrawal does not count as dismissal. The ordinary replacement and withdrawal rules
still apply. A later launch never revives an earlier refusal.

Cancelling the sign-in question during planning leaves earlier warnings alone. Pressing Cancel alone cannot establish
that sign-in stopped. The quiet end also applies while planning Update or a Re-run that skips confirmation, before the
change starts. Automatic retry rules still apply (R-6F85B).

Why: Hosts never opens by itself (R-TK8NV), so a message drawn only there would go unseen.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_refused_setup_of_a_new_host_posts_a_notice_that_opens_hosts,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_refused_setup_posts_no_notice_while_hosts_shows,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_setup_held_back_by_a_launch_posts_the_notice,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::the_setup_notice_goes_with_its_line,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_late_result_posts_a_notice_that_opens_the_hosts_row,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_removal_still_running_past_its_reply_posts_a_notice,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_command_held_back_by_a_launch_posts_a_notice,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::host_changes_wait_for_the_whole_environment_create,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_refusal_reveals_the_draft_without_a_create,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_seen_refusal_waits_for_the_last_launch,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::an_unseen_update_waits_for_one_hosts_visit,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::dismiss_update_all_before_or_after_completion,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::only_the_shown_host_notice_acknowledges_its_line,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_reset_drops_launch_refusals,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_deferred_add_refusal_can_outlive_its_launch,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::an_open_panel_retires_only_the_launch_refusal,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_refusal_that_raises_the_warning_posts_no_notice,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::nothing_is_posted_while_hosts_shows,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::choosing_another_command_takes_the_notice_away,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::the_notice_goes_with_its_message,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::cancelling_a_planning_sign_in_releases_the_host_quietly,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::cancelling_a_retry_preserves_the_earlier_warning,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_failed_or_missing_sign_in_result_still_reports_the_problem,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_reset_during_planning_sign_in_reports_the_gap,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_ready_replay_can_still_fail_after_confirmation,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::only_cancel_on_a_live_setup_question_can_confirm_cancellation,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::an_inconclusive_browser_check_stays_a_failure,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::cancelling_an_automatic_setup_question_waits_for_a_new_incarnation,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::cancelling_a_shared_uninstall_notice_leaves_no_failed_update,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::cancelling_registered_setup_requires_an_absent_master,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::an_expired_manual_update_question_reports_failure,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::cancelling_sign_in_after_update_confirmation_fails_the_run,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_notice_goes_when_another_hosts_command_replaces_its_line,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::without_asking_a_refused_removal_opens_the_refusal_dialog, review

### R-VQBJT: The Hosts header

In Hosts, the host count, its unpersisted details switch and the secondary add action share one header row, alongside
Update all (R-X1ZRS).

enforced_by: test:crates/gui/farhelm-gui/src/hosts/tests.rs::the_heading_counts_the_hosts_the_helm_lists,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::the_headings_add_button_opens_add_host_and_escape_returns_focus_where_it_was,
review

### R-NBDPZ: Host rows and details

Every expanded host row shows its phase words, including Connected. Host actions open on demand from the row menu or the
same menu on its rail avatar, with the older-host update button (R-B6TC1) also available inline. The details switch
reveals, under every row, the version, identity, session count, remedies, diagnostics and provisioning progress. On an
ordinary SSH host, a changed identity's remedy is followed by a button that opens Host settings. Hosts offers Copy for
the connection failure as displayed, including when opened from the attention list. Copy is also offered in host refusal
dialogs and for failed setup, Update or uninstall errors as displayed in the Hosts row.

Pressing the warning indicator, or opening the host from the attention list (R-QSNZS), shows that row's warning with any
administrator's command and **Dismiss**, even when the details switch is off. Once dismissed, the indicator goes and the
warning stays under details until a clean setup or Update, or Adopt, clears it (R-ADE27).

enforced_by: test:crates/gui/farhelm-gui/src/hosts/tests.rs::every_row_shows_its_name_mark_and_phase_words,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::details_open_and_close_every_row,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_setup_warning_is_shown_once_and_stays_through_reconnect,
test:crates/gui/farhelm-gui/src/hosts/remedies/tests.rs::a_changed_identitys_remedy_opens_host_settings,
test:crates/gui/farhelm-gui/src/session_list/host_rail/avatar_menu_tests.rs::a_secondary_click_on_an_avatar_opens_its_hosts_menu_beside_it

### R-3YMM2: Session-owned environment names

Without an alias, the row shows the recipe, kind of environment and (for a container) the machine it runs on, followed
by a short suffix from the resource name. Examples are `dev sandbox · a12f` and `dev container on Build machine · a12f`.
An explicit alias wins (R-SD8RV). The Alias field edits only the stored alias (R-G409B). The Suspend confirmation keeps
the full registry name. Details, diagnostics, Delete confirmation (R-8ZHNE) and `farhelm agent hosts` (R-J62NK, R-W3J69)
keep exact resource names wherever they identify the resource.

While the host registry lists a session-owned environment, the following surfaces show both its label (R-9V9W1, R-G5AX6)
and its exact resource name or alias. An approval names its requesting host this way on the card, waiting header,
loopback note and Always allow buttons. So do rows and host headings in bulk questions, the skip-permissions questions
for Replace, Replace with and Restart with, and notices in the rail's Notifications panel where they name the host. Two
environments can share a recipe, so the label alone never identifies the target (R-MVW5B). Target-host facts on an
approval card keep the exact resource name or alias alone. A host command's window notice keeps the label from Hosts
(R-V5WP6), and phone alerts keep the display name (R-645Y8).

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/identity/tests.rs::environment_targets_keep_the_exact_name_beside_the_recipe,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_delete_names_the_recipe_and_the_exact_sandbox,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_follows_the_containers_machine_name,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_skipped_sandbox_names_its_recipe_and_alias,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_names_the_environment_in_the_yolo_question_and_saved_setting,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::replace_with_and_restart_with_name_the_environment_in_the_yolo_question,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::notices_name_the_environment_and_its_exact_resource_or_alias,
test:crates/gui/farhelm-gui/src/hosts/identity/tests.rs::environment_row_labels_preserve_aliases_and_exact_registry_names,
test:crates/farhelm-helm/src/hosts.rs::an_environment_uses_its_resource_name_for_display_and_alias_collisions,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::an_environment_row_names_its_host_as_hosts_does, review

### R-X1ZRS: Update all in Hosts

The broader **Update all** inside Hosts considers every remote host whose individual Update action is available at the
click, not only the attention list's displayed rows (R-KNYCP). What it sends, and how busy hosts are skipped, is
R-67TBP.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::update_all_updates_every_available_remote_host_and_skips_the_rest,
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::update_all_lets_each_host_keep_its_own_result

### R-45V35: Host dialogs in a short window

Host setup, removal, uninstall and refusal dialogs normally pin their header and their answers (the buttons). When the
window is too short to fit them, the whole card scrolls instead.

Why: so every explanation and every control stays reachable in a short window.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::a_long_name_leaves_the_removal_questions_answers_on_screen,
review

### R-E05H7: A shortened heading keeps the destination

In host setup, removal, uninstall and refusal dialogs, when a heading is truncated to fit, the full destination it names
stays in the dialog body.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::remove_asks_naming_the_host_its_destination_and_what_removal_keeps,
review

### R-A3JGM: Old version and Needs update

A compatible supervisor whose build is older than the helm's is still connected and usable, but its row says
`Old version` as an advisory. An incompatible protocol handshake remains `Needs update`.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::every_phase_has_its_words_and_tone

### R-15A3P: Too new

A host whose supervisor is newer than the helm, by a newer build on the same protocol or a higher protocol version, says
`Too new` instead, is not offered Update, and its hover names the host's version and the helm's. It adds their protocol
versions only when they differ. Hosts details give the same comparison and advice to update Farhelm on this machine so
keyboard users can read both without hovering, even when the host is connected.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::a_newer_host_reads_too_new_with_both_versions_on_hover,
test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::a_too_new_host_is_not_offered_update

### R-W45YC: Unknown build age

If either build string cannot be parsed as a semantic version, or the helm is an unreleased development build, build age
is unknown and the row stays `Connected`: neither `Old version` nor `Too new` by build age. This concerns a row that
would otherwise read `Connected`; a protocol skew still reads `Needs update` or `Too new` (R-A3JGM, R-15A3P).

enforced_by: test:crates/farhelm-helm/src/hosts.rs::connected_build_age_uses_semver_and_tolerates_unknown_values, review

### R-B6TC1: The inline Update button

On a remote host with Update available, an outlined `↑ Update` button accompanies the words (`Old version` or
`Needs update`): amber for an optional compatible-build update, red for a required update when the host's protocol is
lower. The dot keeps its color and the accessible status keeps its words. Hover names both builds (and both protocols
for a skew), says whether updating is optional or required, and explains that clicking updates the host to the helm's
version. When this helm knows that another one manages a host it can't talk to, hover says so, and that the other helm
can connect after the update only if it runs this protocol version too. Clicking starts the menu's Update without
confirmation, and inline progress replaces the button.

Exceptions: local hosts, hosts whose update options are still loading, and hosts occupied by setup or another run keep
the plain words with no button. While a session launch is pending the button stays but is disabled, and its hover says
to wait for that launch (R-0762X).

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::the_inline_update_shows_on_an_older_remote_host_and_starts_the_update,
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::the_hover_names_both_builds_the_urgency_and_the_action,
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::the_inline_update_and_update_all_wait_for_a_launch, review

### R-TSR6T: Updating the helm's own machine

The helm's own machine is not updated from the Hosts panel: its row menu shows Update greyed out wherever it would
otherwise be offered, saying how that machine is updated instead, and choosing it sends nothing. The words differ by
platform: on macOS they say to run the installer again; on Linux, which has no desktop installer, "Install a newer
Farhelm on this machine to update it".

Exception: in the installed desktop app the local row always offers Update, and choosing it checks for a newer release
and installs it (the app-updates part).

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::the_local_hosts_update_is_greyed_and_points_at_the_installer,
test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::the_greyed_updates_reason_is_this_platforms_way_to_update,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::the_local_hosts_greyed_update_says_why_and_sends_nothing,
test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::in_the_desktop_app_the_local_hosts_update_checks_for_a_release,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::the_apps_own_update_check_waits_for_no_launch

### R-CCWQD: An available Update alone is not a needed update

Beyond R-X9NQB: having an available Update action does not itself mean the host needs an update. The rail's update badge
and the attention list's Update rows require a compatible older build or a lower protocol, as well as an available
remote Update action.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::the_badge_needs_an_available_update_and_an_older_build_or_protocol

### R-0JGEP: An updating row

While an update is running, its host row stays folded unless its details are open (the switch, or R-QSNZS, which leaves
the steps folded), and shows `Updating…` until a progress snapshot is available. Then it shows the current step, the
completed-step count and client-measured elapsed time inline in the status spot.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/progress/tests.rs::the_inline_status_counts_steps_names_the_current_one_and_times_the_run,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::the_inline_update_and_its_progress_keep_the_header_on_one_line,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::the_elapsed_time_counts_from_when_the_panel_first_saw_the_run

### R-CM77P: The update's hover card

Hovering that status opens the same card as a working host in the attention list (R-S21X7). The card shows the host's
mark and name, the operation and completed-step count with elapsed time, and every step with its status and explanation.
It highlights the current step, shows the running step's progress text and gives the reason for any degraded or failed
step. While the host is not connected, connection detail follows the steps, including the attempt and the last
connection error; the run's own message follows when present.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_card_shows_the_host_its_count_time_and_every_step,
test:crates/gui/farhelm-gui/src/hosts/progress/tests.rs::running_messages_show_in_the_panel_and_card,
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_current_step_stays_whole_as_the_run_moves_it,
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_connection_detail_follows_the_hosts_phase

### R-1JGF5: The card in a short window

In a short window the step list shrinks, keeping the current step in view as it changes. If connection detail or a run
message cannot fit beside a readable current step, only the oversized text becomes a preview of whole lines from its
end, and the card says `Full details in Hosts`. Messages that fit stay whole. The card stays non-interactive; opening
Hosts through the host identity gives access to the whole diagnosis.

Exception: this is the narrow exception to the rule of full detail on hover.

Why: the sidebar is too narrow to show a long step name, let alone the rest of the run.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::a_short_window_previews_only_diagnostics_that_cannot_fit,
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_current_step_stays_whole_as_the_run_moves_it,
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::a_fitting_text_stays_whole_and_a_preview_keeps_whole_lines

### R-J21MP: How the card is shown

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::hovering_the_running_status_shows_the_card_beside_the_sidebar,
review

### R-1M6XG: A static indicator under reduced motion

enforced_by: test:crates/gui/farhelm-gui/src/ticker_tests.rs::reduced_motion_delivers_no_animation_ticks, review

### R-R0M7T: Step names and colors

The row and its hover use the helm's readable names for the same steps that appeared in the plan. Completed work is
checked green; the running step pulses amber (static under reduced motion); pending work is grey; unchanged work is
grey; degraded work is an amber warning; failure is red with the helm's reason.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_card_shows_the_host_its_count_time_and_every_step,
review

### R-7RRYK: After the update

On success the status spot returns to its normal label and the row stays folded unless global details are on or this
visit opened the row's details from the attention list (R-QSNZS). If the run finished with an undismissed warning, the
folded row keeps a warning indicator until a clean setup or Update, Adopt or Dismiss (R-NBDPZ). Failure or an uncertain
outcome expands the row so its step list and diagnostic stay visible in Hosts.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_failed_run_opens_only_its_own_row, review

### R-BTJAS: Where the attention list sits

Its own bounded row region scrolls when needed.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_draws_one_row_per_host_with_its_words_and_action,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::many_rows_scroll_inside_a_bounded_list

### R-6SPBZ: When the attention list is absent

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_is_absent_when_nothing_needs_attention_and_while_hosts_shows

### R-236HN: The list goes when nothing is left

Dismissed rows (R-Y6P3D) do not keep it up.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_is_absent_when_nothing_needs_attention_and_while_hosts_shows,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::dismissal_hides_optional_rows_until_another_host_gains_an_update

### R-6KH77: One row per host

A session-owned environment uses the same label as its row in Hosts (R-3YMM2). For other hosts, compare short names
across the whole host list, including hosts that need no attention. When two hosts share a short name, the attention row
and its progress card use the host's full display name.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_draws_one_row_per_host_with_its_words_and_action,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_colliding_host_changes_the_attention_name_and_layout_key,
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_card_expands_a_colliding_host_name

### R-9ZQ3Y: SSH sign-in rows

When the running helm knows how the last sign-in ended, the attention list, Hosts and the unavailable session card say
whether SSH refused sign-in, the user cancelled or the question expired (R-K0SBY). A dropped connection after an answer
or a wait restored after a helm restart keeps the general **Sign-in needed** wording.

An open SSH question shows **Waiting for sign-in** with **Answer**. A connection that needs a fresh sign-in shows
**Sign-in needed** with **Sign in**. These rows appear among the problems and take precedence over the rest of the
host's status.

With no question open, **Sign in** retries the connection. Farhelm does not start that while a session launch this
window sent is pending, while another request that holds the host's actions is in flight (R-RY5HT), or while a setup,
update, uninstall or address-change check the user started on the host has not finished its own sign-in. The button then
stays in place but is unavailable and says why, here, in Hosts and on the unavailable session card. A setup, update or
uninstall run that is already going on does not by itself make it unavailable, because the run may need that sign-in to
finish (R-MX1T3, R-SWJ9D). An open question can still be answered.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::cue_reasons_follow_one_sign_in_and_distinguish_retrying_from_identity_failure,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::update_actions_wait_visibly_while_a_launch_is_in_flight,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::sign_in_says_what_it_waits_for_on_every_surface,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::sign_in_waits_between_the_questions_of_a_setup_check,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_run_in_progress_does_not_hold_sign_in_back,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_question_can_be_answered_during_a_launch,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::sign_in_outcomes_reach_the_sidebar_hosts_and_session_card, review

### R-2CZJV: Which reason a host's row shows

For a host with no SSH sign-in row, the row shows live setup, update or uninstall progress in preference to anything
else, a required protocol-skew update in preference to an undelivered-credentials, setup, Update or uninstall warning,
and any problem in preference to an optional update.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::rows_group_problems_then_work_then_updates_in_registry_order,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_required_update_stays_an_update_row_beside_undelivered_credentials_or_a_warning

### R-8VXDR: Row order

Problems come first, then working hosts, then updates; within each group, rows follow the host registry's order, which
is the rail's order.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::rows_group_problems_then_work_then_updates_in_registry_order

### R-7PNC1: Working rows

Working rows say **Setting up**, **Updating** or **Uninstalling**, whichever the run actually is, followed by the
current step's name when known, ellipsized to fit. They show a progress bar, filled as steps complete when a step count
is available and otherwise left empty and static, which keeps the row's height. They have no action button.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_working_row_names_its_step_and_fills_its_bar,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_draws_one_row_per_host_with_its_words_and_action

### R-S21X7: A working row's hover

Hovering anywhere on a working row opens the identity button's shared progress card, including over its bar, gaps and
padding. Moving within that row keeps the card in place, and pressing anywhere dismisses it. Keyboard focus on the
identity button opens the same card, with the same detail as the Hosts progress line. Before step data arrives, the
whole row shares the button's plain tooltip. The row's marks and bars have no separate plain tooltip.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_working_rows_hover_is_the_progress_card_once_its_run_shows,
review

### R-AYWDD: Interrupted work stays a working row

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::rows_group_problems_then_work_then_updates_in_registry_order

### R-JPHQX: Problem rows

Problem rows offer **Details**. Besides the SSH sign-in rows (R-9ZQ3Y), the problem conditions are Unreachable, Identity
mismatch, a host that another Farhelm owns (worded **Managed by another Farhelm**), Identity unverified, Duplicate,
Retired (worded **Disconnected**), a protocol skew without an available Update or with the host's higher protocol,
**Credentials not delivered** on any host Farhelm delivers credentials to (an ordinary SSH host or an environment host),
**Tunnels failed** on a connected ordinary SSH or environment host, an environment host's own trouble (**Resume
failed**, **Stopped**, **Delete failed**), an unacknowledged failed or unknown-outcome uninstall (**Uninstall failed**
or **Uninstall status unknown**), an unacknowledged setup or Update failure or uncertain outcome (**Setup or update
needs attention**), and an undismissed setup or Update warning (**Set up with a warning** or **Updated with a
warning**).

Unreachable reads **Unreachable, retrying** with three exceptions. When the provider confirms absence (R-08DR0), name
the missing sandbox or container and point to deleting the host in **Hosts**. While Connecting, include the same cause
and advice on an otherwise applicable problem row. Keep the other warning, **Details** and the priority of live
progress. Connecting alone still gets no row (R-9Z36J).

When Farhelm is stopped or missing on an Unreachable remote host whose entry Update accepts (R-NH767), the row reads
**Farhelm not running** and points to **Update** in the host's menu in **Hosts**. Confirmed absence takes precedence. It
stays a problem row with **Details** (R-CCWQD) and has no amber edge of its own (R-XJVWX).

When no supervisor is running on the computer Farhelm runs on (R-8E43S), its Unreachable row reads **Farhelm not
running** and says to quit and reopen Farhelm. It is a problem row with **Details** and has no amber edge of its own
(R-XJVWX).

A protocol skew whose required Update is on offer is an Update row (R-X9NQB) even if **Credentials not delivered** or
any of these setup, Update or uninstall conditions is also present. Those stay visible in Hosts details, and each setup,
Update or uninstall condition still keeps the row's amber edge and accessible status. An environment being destroyed is
a working **Deleting** row, with no button (R-EQYJ5).

Why: a sandbox or container a session owns has no avatar in the host rail, so the attention list is the main place its
own trouble shows. An ordinary SSH host can also stay connected while its sessions lack the credentials or tunnels they
need.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_stopped_remote_supervisor_points_to_update_without_an_update_row,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_missing_local_supervisor_points_to_reopening_farhelm,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::stopped_host_advice_wraps_beside_details,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::missing_evidence_changes_problem_words_without_adding_rows,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::each_problem_has_its_words_and_healthy_hosts_have_none,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::environment_phases_have_their_rows_and_routine_ones_none,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::an_ssh_hosts_undelivered_credentials_are_a_problem_row,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_required_update_row_keeps_its_update_and_names_its_warning,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::failed_tunnels_show_only_while_the_host_reads_connected,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_required_update_stays_an_update_row_beside_undelivered_credentials_or_a_warning

### R-9Z36J: Hosts that need no row

Without another warning, tunnel failure or live work, these need no attention row: Connecting; a connected current host;
a usable connected host running a newer build; an environment host that is ordinarily suspended, suspending or resuming.
A host leaves the list when its condition clears.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::each_problem_has_its_words_and_healthy_hosts_have_none,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::environment_phases_have_their_rows_and_routine_ones_none,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::environment_rows_offer_details_and_go_when_the_environment_recovers

### R-QSNZS: Details

**Details**, or a press on an attention row outside its action button, opens Hosts with that host's row brought into
view and its menu toggle focused, without changing the session filter. Opening Hosts this way acknowledges failures and
uncertain outcomes as any opening of Hosts does (R-6V03Q), and leaves a persisted warning until a clean setup or Update,
Adopt or Dismiss. Hosts never opens by itself (R-TK8NV). For that visit the row also shows its own details, including
evidence, remedies, failed tunnels, undelivered credentials and any settings button, with its last connection failure
and any undismissed setup or Update warning, even with the details switch off. A running setup, Update or uninstall that
is folded stays folded. Leaving Hosts, a reset, or a later press that brings a host's row into view (the metered count
or a closed row's warning indicator) ends this. So does using the details switch, except that an undismissed warning
stays open for the visit. The failure stays exposed through retries. The warning stays exposed across host reconnects.
The switch keeps its setting.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/tests.rs::attention_details_leave_update_folded,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::details_opens_hosts_at_the_host_with_its_toggle_focused,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::attention_reveals_and_copies_only_the_chosen_hosts_connection_failure,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::reveal_focuses_a_far_rows_toggle_and_scrolls_it_into_view

### R-XJVWX: The amber edge

An attention row keeps an amber left edge while SSH needs an answer or retry, an unacknowledged setup, Update or
uninstall failure or uncertain outcome needs attention, a finished setup or Update has an undismissed warning (R-6V03Q),
or a host has an identity or ownership problem.

Another helm's ownership of a host on a different protocol version gives no edge. On a lower protocol with its Update on
offer, the host is a required Update row (R-X9NQB), and the Update button's hover names the other helm (R-B6TC1).
Otherwise it is a problem row for the protocol difference (R-JPHQX).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_skewed_host_managed_elsewhere_has_its_ordinary_row_without_an_edge,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_persisted_warning_keeps_its_own_cue_and_yields_to_required_update,
review

### R-GE1TY: The arrival cue

When one of R-XJVWX's conditions first appears in a visible row, a small amber light travels from the center of the
window and flashes the row on arrival. It lasts about a second and takes no focus or pointer input. With reduced motion,
a brief stationary flash is shown instead.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::cue_reasons_follow_one_sign_in_and_distinguish_retrying_from_identity_failure,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::an_uninstall_failure_cues_once_even_after_a_failed_update,
test:crates/gui/farhelm-gui/src/layers/cue.rs::a_cue_leaves_input_and_focus_on_its_anchor,
test:crates/gui/farhelm-gui/src/layers/cue.rs::activation_paints_and_expires_the_stationary_flash

### R-FAQTN: Ordinary retries are quiet

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::cue_reasons_follow_one_sign_in_and_distinguish_retrying_from_identity_failure,
review

### R-H9CKS: No replay on reconnect

Problems already present in the first snapshot after the app connects or reconnects do not replay the cue.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::cue_reasons_follow_one_sign_in_and_distinguish_retrying_from_identity_failure

### R-X9NQB: Update rows

Update rows use the rail's update badge test, not the Hosts heading's Update all list (R-X1ZRS): an available Update and
either an older build (an optional update) or a lower peer protocol (a required one). They offer **Update** for that
host (and participate in **Update all** and **Always update**). Required updates say that sessions on the host stay
unreachable until it is updated. When **Credentials not delivered** or a setup, Update or uninstall warning (R-JPHQX) is
also present on that host, the row remains a required Update row (showing **Update required** and the
unreachable-sessions line, with the warning kept in Hosts and, for a setup, Update or uninstall warning, the row's amber
edge and accessible status).

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::the_badge_needs_an_available_update_and_an_older_build_or_protocol,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_draws_one_row_per_host_with_its_words_and_action,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_required_update_stays_an_update_row_beside_undelivered_credentials_or_a_warning,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_required_update_row_keeps_its_update_and_names_its_warning

### R-KNYCP: The header and its Update all

The attention header reads **N hosts need attention** and offers **Update all** only when more than one displayed row
offers Update. Each row's Update sends the ordinary authorized Update request for its displayed host, and Update all
sends that request for exactly the displayed Update hosts, independently (one request per host).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::update_and_update_all_send_exactly_the_displayed_hosts,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_draws_one_row_per_host_with_its_words_and_action

### R-TH874: Existing confirmations and refusals stay

The attention list's Update and Update all actions keep their existing confirmations and refusals.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::update_actions_wait_visibly_while_a_launch_is_in_flight,
review

### R-4NQ49: Always update

While **Update remote hosts automatically** is off and at least one displayed row offers Update, the attention header
also offers **Always update**. It requests the same displayed hosts as Update all, then saves that preference once. The
preference shows as on once it is stored, not before (R-898GY), and a failed save is reported (R-Q69SB). Its tooltip
explains that later updates install without asking and that Settings → Hosts changes the choice.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::always_update_asks_for_the_displayed_hosts_and_the_preference,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::always_update_requests_the_hosts_then_saves_and_a_failed_save_waits_for_try_again

### R-Q69SB: A failed Always update save

A failed save leaves the requested updates running. While the preference still reads off, an error shows under the
header explaining that later updates will still wait, with **Try again**, which saves only the preference. The error
survives opening and closing Hosts while attention remains, and stops applying after a newer choice for that setting. An
import that replaced or may have replaced the configuration also clears the earlier error and **Try again**, even if
automatic updates remain off or Settings has closed by the time the answer arrives. A refusal before any change leaves
them alone. The error does not keep an otherwise empty attention list visible.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_failed_always_update_shows_its_line_until_try_again_saves,
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_newer_choice_in_settings_or_elsewhere_retires_the_failed_save,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_that_may_have_replaced_configuration_clears_the_always_update_failure,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_refusal_before_any_change_keeps_the_always_update_failure,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_clears_the_always_update_failure_after_settings_is_gone,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_list_is_absent_when_nothing_needs_attention_and_while_hosts_shows

### R-3Z04J: A successful Always update save

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::always_update_requests_the_hosts_then_saves_and_a_failed_save_waits_for_try_again,
review

### R-M37S7: Changes in the list close the menus below it

A change in what the list draws moves everything under it, so it closes the rows' menus and the marked menu: rows coming
or going, their visible words, and the header's buttons or failure line appearing or going. A run's step and step count
are not part of that, so a progress tick keeps an open menu open.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_layout_key_follows_copy_and_buttons_but_not_progress,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::menus_below_close_when_the_list_moves_and_stay_through_progress

### R-J1X1F: Step-name changes keep the menus

A change of a working row's step name does not close session menus anchored below the attention list.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::the_layout_key_follows_copy_and_buttons_but_not_progress

### R-Y6P3D: Only optional updates can be dismissed

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::dismissal_hides_only_optional_updates_until_a_new_host_has_one

### R-M8TK3: How long a dismissal lasts

Dismissing Update reminders leaves the rail badges in place and hides the dismissed optional reminders. The dismissal
ends when a host outside the dismissed set gains an update. It lives only in interface memory, so a restart, or a reset
after a lost connection, shows optional reminders again. The helm's build is not tracked: a helm restarted on another
build starts a new UI session, which shows the reminders again.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::dismissal_hides_optional_rows_until_another_host_gains_an_update,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::dismissal_hides_only_optional_updates_until_a_new_host_has_one
