+++
summary = "Client state and the helm connection: the UI session (one reset path on any channel break, what survives it, the displaced window's Take back state), the store (one copy of what the helm pushed; caching only through the cache wrapper), the download store, operation stores and drafts for work that finishes later."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/direct_agent","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/terminal","crates/gui/farhelm-gui/src/voice"]
wire_depends = ["crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/ui_channel","crates/farhelm-supervisor/src/direct_agent"]
implements = ["helm-connection","desktop-chrome-and-ui","settings-and-preferences","sessions-lifecycle","destructive-consent","keyboard-focus","terminal-core","launcher-flow","session-list","sessions-delete","direct-agents","checkouts-trash","session-view"]
implements_rules = ["R-ZTSHZ","R-JWFRY","R-QNYE5","R-CCZG5","R-2P4J5","R-3J7J9","R-CTAZT","R-AM9XZ","R-M101V","R-AHFM9","R-RKE1Q","R-9XT34","R-1QVQG","R-09A25","R-Y0FQK","R-H4WEE","R-8A4M7","R-PGWZB","R-FSQB0","R-DYVZK","R-PRYFD","R-MC1DX","R-1CJK0","R-V1F7P","R-19PR4","R-XWERQ","R-VQ08N","R-2TAFE","R-W9SPS","R-S3ZQR","R-W9PAV","R-Z6GFB","R-453WA","R-K0SBY","R-1AZV3","R-P62NG","R-N3XXK","R-WP6AH","R-B37QE","R-R5MY8","R-SD8RV","R-07RYQ"]

[[owns]]
path = "crates/gui/farhelm-gui/src/cache.rs"
tag = "move"
reason = "the one way to cache a view, enforcing the store's redraw rule; belongs in store/cache.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/drafts.rs"
tag = "move"
reason = "(from operations) editor drafts save through the operation store; belongs in store/operations/drafts.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/local_state.rs"
tag = "move"
reason = "(from session) the selected session's id, which survives a reset. Belongs in store/session/local_state.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/operations_tests.rs"
tag = "move"
reason = "(from operations) the operation store's tests; belong in store/operations/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/operations.rs"
tag = "move"
reason = "root file of the former operations module, merged into store; moves under crates/gui/farhelm-gui/src/store/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/render_count.rs"
tag = "move"
reason = "per-view render counts that test the store's redraw rule; belongs in store/render_count.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/session_tests.rs"
tag = "move"
reason = "(from session) the UI-session owner's tests; belong in store/session/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/session.rs"
tag = "move"
reason = "root file of the former session module, merged into store; moves under crates/gui/farhelm-gui/src/store/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/store_tests.rs"
tag = "move"
reason = "the store's tests; belong in store/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/store.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "merges three old owners (UI session, store, operation store with drafts) whose rules all bind every feature"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "41 rule summaries come to 5.9 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# GUI store and UI session: contract

NOTE: "session" in this module means the UI session, the GUI's connection to a helm, not a Farhelm session.

What every GUI feature may rely on and must do: the UI session (one reset path on any channel break, and what survives
it), the store (one copy of what the helm pushed), the download store, the operation store and drafts (work that
finishes later). The code is `crates/gui/farhelm-gui/src/session.rs`, `crates/gui/farhelm-gui/src/store.rs`,
`crates/gui/farhelm-gui/src/cache.rs`, `crates/gui/farhelm-gui/src/store/downloads.rs`,
`crates/gui/farhelm-gui/src/operations.rs` and `crates/gui/farhelm-gui/src/drafts.rs`. The user-facing promises are the
helm-connection part.

## Summary

**Reset and UI session**

- R-PFA82: A reset drops the UI's async owners, not just data: transient stores and their tasks, subscriptions and
  callbacks live under one UI-session owner, which is dropped, its queued callbacks rejected, before the new snapshot,
  except the wait for Settings → Export & import's Save or Open panel (R-YBFYG) and waiting download results, which are
  finished data with no task (R-TQH4R).
- R-XC6EG: Any break of the UI channel resets the whole UI through the same code: the window goes inert behind
  "Reconnecting to the helm…", drops everything that came from the helm, and rebuilds from the new snapshot.
- R-TA0MY: A view that acts on pushed state as it changes follows each new UI session's store through
  `session::observe_current`.
- R-EKCCH: The selected session survives a reset by ID if the new snapshot still has it; it is kept outside the
  UI-session owner in a foundation that is not a device-local preferences store.
- R-ZX8CM: Appearance, sidebar width, host rail, status sounds, terminal text size and voice dictation settings are helm
  preferences, so they come back with the new snapshot after a reset.
- R-J76YW: The store holds only helm state; half-typed drafts, open dialogs and menus do not survive a reset, and going
  inert closes every layer.
- R-B403W: The GUI has no lost-reply reconciliation, retry keys, request fences or outcome-unknown reports of its own
  for commands, except messages about work that may still be going on (detail). None adds a retry, read or poll. The
  helm supplies the unconfirmed outcomes in Notifications (R-W9SPS) and the early lost Restart result (R-N3XXK).
- R-30C28: A displaced window is the reset's inert state with the takeover message, no automatic reconnect and a Take
  back control that runs the ordinary connect.
- R-XBJDM: Displacement tears down the window's terminal attachments and their reconnect workers; none restarts until
  the user takes the seat back.

**The store and redraws**

- R-PQZHY: The store is fed only by the UI channel.
- R-H800G: The store holds what the helm pushed; views read it when they draw and never keep their own copy of shared
  state (exceptions in detail, including labels for the exit warning and the Delete notice band).
- R-51HMW: A control may show its own pending choice until the save's reply. An unsaved choice or in-flight write never
  applies outside that control, except the layout values and the open session's pending automatic read mark named in
  detail.
- R-NY4Y2: Shared GUI state changes only through store methods that notify.
- R-KDK16: A view is cached only through the cache wrapper, which computes its inputs from the store and redraws only
  when they differ.
- R-SQRTQ: Cached views are flat and explicitly sized, sit behind the wrapper, and none has accessibility roles.
- R-0M22M: A child view talks to its parent only by emitting events the parent subscribes to, never through a parent
  handle.
- R-3WZXD: The sessions collection can hold the open session outside the list: views drawing the order skip it, lookups
  by key find it.

**Operation store**

- R-1ASHS: The operation stores and the download store outlive the views that start work.
- R-6HJWY: Task handles are stored under the operation or download that owns them, not held by views or detached, except
  that the UI session's upload queues hold ordinary uploads (R-6YTCT), the recordings holder holds dictated ones
  (R-37E83), an app-wide owner holds the wait for Settings → Export & import's Save or Open panel (R-YBFYG), and a
  terminal's or chat's file links hold the read of their contents copy, which ends with that terminal or chat (R-X7G70).
- R-TS3PM: "Latest wins" applies only to work explicitly supersedable for the same resource; independent actions each
  keep their completion handling until they settle or the UI resets.
- R-BN1BE: Running saves into Downloads belong to the UI session's download store, not to the terminal or chat that
  started them. Cancel or a reset ends them, and neither removes a saved file. Each save has its own entry and outcome.
  Waiting results (R-9XT34) live outside the UI session as finished data without tasks, subscriptions or callbacks.
- R-1ZM6T: Dropping a waiter never cancels work the helm accepted, except an attachment upload, whose waiting task owns
  the transfer, and a file-contents copy, whose read ends with its terminal or chat. Saves into Downloads live in the UI
  session's download store, where Cancel or a reset drops the transfer (detail).
- R-51X61: A completion that would focus, open or select something first asks the focus coordinator whether the user has
  moved on; one that closes its own subject (a successful save closing its dialog) does not ask.
- R-RY5HT: Work is filed under a typed key naming what it acts on; a key admits one request at a time, and keys of
  different kinds never collide.
- R-SFGWP: The feature that sends a command builds it with its route's API semantics; the store knows no routes.
- R-JXQ38: A reply settles as done, refused or accepted (202); for accepted work the store keeps no result.
- R-4NHYT: A refusal reaches its completion with the reply's status and helm markers. Features and, for
  `HostReplyBound`, the operation store itself branch on those, never on words written for people.
- R-B756T: A read is not work on a key: no busy state, no refusal on a key; it goes through the store's one read helper,
  which words a refusal as an operation's is worded.
- R-8X47Y: Keyless writes go through the store's keyless send, with the same refusal wording. The store draws nothing
  busy for them and records no refusal. The caller may do both.
- R-KEJ14: A reset drops the wait of a read or a keyless send like any other.
- R-NFHE1: A busy refusal gives an area's own lead-in ("Not saved:", "Not started:") and the shared busy reason, unless
  the line uses domain-specific wording (exceptions in detail).
- R-V608W: Whether work creates a session or changes the host registry is answered only by the kind of work's two
  exhaustive methods; areas ask them instead of matching kinds of work.
- R-JT80P: Other questions about work (per-kind wording, the session list's Delete-in-flight check) are not those two
  classifications and keep their own matches.
- R-XTSRJ: Launches and host-registry changes exclude each other: each side refuses its own action while the other's
  work is in flight anywhere in the store, with no shared lock.

**Drafts**

- R-67WK1: Each draft field records whether the user touched it. Pushes never overwrite touched fields. Untouched fields
  follow pushes, except while their save is in flight and in a whole-object editor (R-Z9S77).
- R-P63VN: Saves keep the API's semantics; partial saves only where the API supports them or where needed so a GUI write
  does not undo an agent's or the command line's change.
- R-68T9A: A failed save is reported, never retried and never treated as saved; whether the field reverts or keeps its
  text follows that editor's own rule.
- R-XMES4: A save is operation-store work under the key of what it saves, so every kind of editor saves the same way.
- R-X11XS: An accepted (202) save leaves its draft touched, since the stored value has not changed yet.
- R-QDXYX: A text field over a separately saved draft is the drafts module's one binding, not wiring each editor
  repeats.
- R-Z9S77: A whole-object editor (the template editor) keeps one draft for the object with its own plain inputs, and its
  untouched fields need not follow pushes while it is open (accepted gap in detail).
- R-7P3DR: While a save is in flight its Save button is busy, not disabled: it keeps focus and its Tab position and
  ignores presses.

## Rules

### R-PFA82: The reset drops async owners

The UI-session owner is `crates/gui/farhelm-gui/src/session.rs`; the UI channel's watchdog in
`crates/farhelm-helm-client` detects the break. The wait for the Save or Open panel of Settings → Export & import
survives a reset, because the system can leave that panel usable. After a reset it can only post a notice (R-YBFYG).
Waiting download results also stay outside this owner. A transfer still running ends with the reset (R-1ZM6T).

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::a_completion_queued_across_a_reset_never_reaches_the_new_session,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_retired_surface_drops_its_waiting_paste_and_its_clock,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_choice_made_after_a_reset_does_nothing_and_says_so

### R-XC6EG: One failure path

Beyond R-RPC8S (the window goes inert and reconnects to the same helm), the GUI side runs one code path for every kind
of break: nothing about a break's cause changes what is dropped or how the window is rebuilt.

enforced_by:
test:crates/gui/farhelm-gui/src/store_tests.rs::a_change_pushed_after_a_reset_redraws_a_view_that_reads_the_store,
review

### R-TA0MY: Following the current store

A view that acts on pushed state as it changes, rather than only drawing it, must move its store subscription to each
new UI session's store and drop the old one, so it neither goes on observing a retired store nor misses the store that
replaced it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::following_the_current_session_moves_to_the_new_store_on_a_reset

### R-EKCCH: The selected session survives by ID

Beyond R-TQH4R (the selected session survives a reset by ID), the selection lives in a small foundation of its own
outside the UI-session owner (`crates/gui/farhelm-gui/src/local_state.rs`, owned paths in
`docs/gpui/foundation-ownership.md`), which is not a device-local preferences store and has no room for one.

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::the_selected_session_survives_a_reset_only_if_it_still_exists, review

### R-ZX8CM: Settings are helm preferences

Beyond R-F15FJ (settings come back with the rest of what the helm reports), this names the settings that might look
per-device and are not: appearance, sidebar width, host rail, status sounds, terminal text size and the voice shortcut,
preamble and pinned microphone. Even the microphone choice comes back from this helm after a reset, though it stays
behind on export.

enforced_by: review

### R-J76YW: What does not survive a reset

Beyond R-KD04V (dialogs, menus, unsaved edits and launcher drafts start over), going inert closes every layer through
the layer manager (`layers::close_all`).

Why: menus close anyway with the ground they are anchored to, but a dialog closes only when its opener or its subject
says so, and one left open would keep its veil over the inert window, taking the clicks and Tab presses meant for Take
back or Retry.

enforced_by: test:crates/gui/farhelm-gui/src/session_tests.rs::a_reset_closes_open_dialogs_so_take_back_stays_reachable,
review

### R-B403W: No lost-reply machinery in the GUI

Beyond R-8BYNK, the GUI adds no lost-reply reconciliation, request fences or retry keys. It reports uncertain command
outcomes only in the cases below.

An upload cut off by a reset is not a command. The reset abandons its request, its outcome cannot be told, and the
session's restored surface or a window notice reports it (R-6YTCT). Retrying is up to the user. A dictated recording's
upload is abandoned the same way, but the recording is kept and says itself that the upload may have arrived (R-MC1DX).
A configuration import is not a command either: it is the helm client's file transfer, which the operation store only
waits on (`Operations::run`), and when its answer leaves it unknown whether the import committed, Settings says the
configuration may have been replaced (R-5YFKT).

Within one UI session the following messages can outlast a command's reply.

- A trash delete without a cleanup report leaves a notice in Trash until a later report or listing settles it (R-77RVK).
- A pushed row or notice settles a waiting line past the helm's 20-second host reply bound (R-0AM7N). A Rename editor
  kept open by it matches the reply's command ID against the result on the Sessions collection (R-W9HNJ, R-XRY0V).
- Pushed state also settles the separate notices of Stop and suspend and an environment session's Delete past that bound
  (R-VFSWX, R-P529B).
- If a sent environment session Delete loses its answer before that bound, the helm's unconfirmed result stays on the
  session like any other refusal (R-FYHV7), even when the window offers whole-environment deletion.
- The launcher's messages that a session may still start or the outcome is unknown stay with the waiting draft
  (R-Q8HQG).
- A lost or unusable Restart answer before the helm's bound leaves the helm's unconfirmed result on the source row and
  in the header or recovery card (R-N3XXK). It starts no waiting line and lasts only as long as the ordinary operation
  result or until a reset.
- A live permission change or a `/clear` that restores permissions says by the editor that its reply is lost, late or
  uncertain. A chat reconnect while the outcome is open leaves the note in R-A70GF until a late refusal arrives, the
  session shows the outcome or the user acts (R-QHC43).
- A manual compaction still unanswered at a chat reconnect or when the agent closes says by the editor that the
  conversation may have compacted (R-KYVNC). The note goes once a turn runs or another compaction starts, or the
  conversation or run changes.
- The host row's line for a slow SSH Remove or confirmed **Forget this host** follows its own attempt in the pushed host
  entry (R-TRBNN, R-Q0EWA).

None of these retries the command, reads or polls on its own. A reset drops them all (R-J76YW). The host row's removal
line then comes back only from what the helm still reports (R-J5DDH).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::an_unconfirmed_restart_stays_on_its_source,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_reconnect_matches_the_submission,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_reset_reports_a_cut_off_upload_in_the_new_agent_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_reports_open_and_background_uploads_once, review

### R-30C28: Displacement reuses the reset's inert state

The displaced window shows the takeover message in place of "Reconnecting to the helm…". There is no separate machinery
for displacement or for taking the seat back.

enforced_by: test:crates/gui/farhelm-gui/src/session_tests.rs::a_displaced_window_waits_for_take_back_then_rebuilds,
review

### R-XBJDM: Displacement tears down attachments

Beyond R-BGYHC (a displaced window shows no terminal screen and reattaches nothing), this includes the automatic
reconnect workers of the window's terminal attachments, torn down as a reset tears them down.

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::a_retired_session_opens_no_terminal_even_through_an_earlier_opener,
review

### R-PQZHY: The store's one source

The store is `crates/gui/farhelm-gui/src/store.rs`.

enforced_by:
test:crates/gui/farhelm-gui/src/store_tests.rs::a_snapshot_fills_the_store_and_a_pushed_change_redraws_the_views_that_read_it

### R-H800G: No private copies of shared state

The exceptions: a session terminal's grid (R-WZMRH), a directly integrated agent's transcript, which its surface builds
from its own stream as a terminal builds its grid (R-CZFGC), a choice the user just made and the open session's pending
automatic read mark (R-51HMW). A control may show its own pending choice until the save's reply. An unsaved choice or
in-flight write never applies outside that control, apart from the exceptions R-51HMW names. A direct agent's prompt
draft is the user's, never pushed, so keeping it (`drafts::PromptDrafts`) copies nothing of the store's. A host's open
menu keeps the name, address, build and connection state it opened with, so that its header cannot move its commands
(R-2805S). A Replace with or Restart with form keeps the title its session had when the form opened. The form and its
waiting notice show that title only while the session is not listed (R-9JKB8).

A direct agent's surface may return before its session row does. While the row is absent, the surface may keep the last
listed launch's agent type and mark for that full session key alone. A listed row always takes precedence, even when its
launch names no agent. Discard the remembered identity with the surface.

For the loss check alone (R-WP6AH), `drafts::PromptDrafts` may keep whether a session's last known status offered a
message to copy and whether a complete listing proved the session gone. That status comes from its last listed row or,
for a new session, from the create reply or host lookup that identified it. For the exit warning alone it may also keep
the last known title and host display name for that full session key. Use them only where current information is
missing. Neither label decides whether a message is at risk. While a launch with a first message is pending, the new
session isn't known yet, so the same facts may be kept for every row listed in that time. Which of those answers counts
is documented at `drafts::observe_launch` and `drafts::begin_launch_lookup`. A row in the store always takes precedence
over anything kept. A UI reset discards it all. For returning `/clear`-held prompts when another Farhelm installation
takes over a host (R-A70GF), `drafts::PromptDrafts` may also keep the host registry ID for each session key that owns an
outbox, reading the live session row first and discarding it on a UI reset.

Beside a notice in the Delete notice band (R-74JV4), the band may keep the title and host display name the session had
when its Delete or Replace was sent, because the session is gone by the time the notice shows. They may predate a
rename. Dismiss or a UI reset discards them.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs::takeover_finds_hidden_outboxes_only_in_the_current_ui,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::quit_names_filtered_sessions_and_follows_renames,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::a_reset_forgets_filtered_exit_labels,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::the_band_keeps_the_deleted_sessions_labels_until_reset,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::waiting_forms_follow_the_source_title_until_it_disappears,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_recent_agent_returns_before_its_filtered_row_and_goes_on_proven_removal,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::hidden_recovery_expires_with_the_queue_or_session,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::a_failed_launch_can_be_known_only_from_the_environment_read,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::filtering_an_older_row_does_not_override_the_environment_read,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::a_complete_list_settles_an_older_filtered_launch,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_filtered_launch_failure_precedes_the_create_reply, review

### R-51HMW: Values held ahead of the store

A control that saves at once, such as a switch in Settings, may show the choice that waits to be sent or is being saved.
Everything else uses the value in the store, so a failed save leaves nothing to undo elsewhere. The open session is not
such a choice: it is this window's own state and opens at once, and saving it as the last selection only serves later
picks (R-D9AFP).

Some layout values apply at once, before they are saved. The sidebar width is shown ahead of the store while the user
moves it and until its write's reply (R-Z9VG6), and the terminal text size is held the same way from a step until the
helm replies to the latest write (R-KG94Z). These two holds are separate code on purpose. The list's Compact choice, a
group's collapse (R-KBJZH) and the host rail's expansion are saved through
`crates/gui/farhelm-gui/src/session_list/queued_preference.rs` and show the newest choice until the reply to its save.
The list's order is saved the same way, but only its title and menu show the pending order.

One non-layout write applies across views while in flight. From dispatch of an automatic read mark for the open session
(R-G6GBH), `crates/gui/farhelm-gui/src/session_list/seen.rs` treats that activity as seen until the reply to the latest
such mark for the session or a UI-session reset. Otherwise new output could briefly turn the session unread and close
its menu. Refusal restores the helm's state. Manual Mark read and Mark unread never apply ahead of the store.

enforced_by: review

### R-NY4Y2: Changes notify

Each store has a test that a change through its public methods redraws the views that read it. The tests count redraws
per view with an app-level render counter compiled into test builds (`crates/gui/farhelm-gui/src/render_count.rs`), with
no GPUI patch.

enforced_by:
test:crates/gui/farhelm-gui/src/store_tests.rs::a_snapshot_fills_the_store_and_a_pushed_change_redraws_the_views_that_read_it,
test:crates/gui/farhelm-gui/src/store_tests.rs::a_change_pushed_after_a_reset_redraws_a_view_that_reads_the_store,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::waiting_results_redraw_the_button_and_open_list

### R-KDK16: One cache wrapper

The wrapper is `crates/gui/farhelm-gui/src/cache.rs`. A forgotten notification cannot leave a cached view stale, because
the wrapper compares computed inputs.

Why: missed notifications are silent; tests did not find them, only review or turning caching on did.

enforced_by: lint:crates/gui/clippy.toml::gpui::Entity::cached, lint:crates/gui/clippy.toml::gpui::AnyView::cached,
test:crates/gui/farhelm-gui/src/cache.rs::a_change_redraws_only_the_cached_rows_whose_inputs_changed

### R-SQRTQ: Cached views are flat and sized

Beyond R-KDK16, a cached view is flat and has an explicit size, and none has accessibility roles until replay restores
them.

Why: a cache miss re-renders the whole subtree uncached; nested cached views miss when their parent re-renders
(zed#66451); a cached view is laid out from its style alone, so it needs an explicit size; and replay skips per-frame
paint callbacks and, while assistive technology is active, the view's accessibility nodes, focus report and actions.

enforced_by: review

### R-0M22M: Children emit events

A child never holds a parent handle to call `update` on it.

Why: re-entrant entity updates panic, and abort the app inside an AppKit callback.

enforced_by: review

### R-3WZXD: The open session outside the list

Beyond R-4J40Y (the helm carries the open session outside the query, marked `selected_outside_query`), the GUI side: a
view that draws the collection's order skips it, and a view that looks a session up by key finds it, so the open
session's pane reads the store like any other view.

enforced_by: review

### R-1ASHS: Operation stores outlive views

The operation stores are `crates/gui/farhelm-gui/src/operations.rs`, and the download store is
`crates/gui/farhelm-gui/src/store/downloads.rs`. Work started from a view settles after the view is gone.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::work_started_from_a_view_settles_after_the_view_is_gone

### R-6HJWY: Task handles belong to operations

The handle sits in the operation store, under the key of what the work acts on, or in the download store, under its
save. An ordinary upload's handle sits in its queue under the UI session instead, because the uploads of one terminal or
chat run one after another and take turns with its recordings (R-6YTCT). A dictated recording's upload sits with the
recording (R-37E83). The wait for the Save or Open panel of Settings → Export & import sits with an app-wide owner
(R-YBFYG). A terminal's or chat's file links hold the read of their contents copy, which ends with that terminal or chat
(R-X7G70).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::overlapping_terminals_deliver_each_upload_to_its_owner,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_returning_terminal_takes_only_the_path_that_arrives_after_return,
review

### R-TS3PM: Latest wins only when declared

Example of supersedable work: a search being retyped. Example of independent actions: a Stop on one session while a
Delete on another is in flight.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::independent_work_on_two_sessions_keeps_its_own_completion, review

### R-BN1BE: Each download has its own entry

The store is `crates/gui/farhelm-gui/src/store/downloads.rs`. Each save is its own entry, so two saves of one name are
two entries with two results. Ending one drops its transfer, and the helm removes what it staged (R-KE4A4). Cancel is
withdrawn once the helm reports the whole file received, because the helm finishes putting a file in place even when its
request is dropped.

Results that wait for the user (R-9XT34) are finished data kept outside the UI session, with no task, subscription or
callback.

Accepted gap (R-ESSR9): once the helm starts publishing, dropping the request cannot stop the save. A Cancel pressed
before the window hears of that can leave a saved file that nothing reports. A reset at any time after it can leave one
that only the generic notice covers (R-97RYH).

enforced_by:
test:crates/gui/farhelm-gui/src/store/downloads.rs::cancel_rechecks_publication_before_the_next_progress_sample

### R-1ZM6T: Dropping a waiter cancels nothing but an attachment upload or a contents copy

A waiter is a view, a completion, or a reset retiring the store. Dropping one sends no cancel for work the helm
accepted. A save into Downloads is not operation-store work. Its entry in the download store owns the HTTP transfer
(R-TPNGF), so Cancel or a reset ends the save, and the helm removes what it staged (R-KE4A4, publication exception in
R-BN1BE). A file-contents copy's task owns its transfer too, but the terminal or chat holds it through its file links
(R-6HJWY) and cancels the read when it goes (R-NY7J3). An attachment upload's task owns its transfer the same way, a
dictated recording's included, so a reset abandons it (R-6YTCT), and so does anything else that cuts it off (R-DYVZK).

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_reset_drops_pending_completions_without_cancelling_the_helms_work,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_reports_open_and_background_uploads_once,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_reset_does_not_start_a_recording_behind_a_file,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_reset_ends_a_copy_silently,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_reset_ends_a_save_with_the_generic_notice_alone

### R-51X61: Completions ask whether the user moved on

Beyond R-V4P1S (once the user moved on, a later result moves no focus, opens no dialog and switches no session), a
completion that would focus, open or select something asks the focus coordinator whether the user has moved on since the
work started. Closing its own subject is not on that list: a successful save closes its dialog even if the user clicked
or typed elsewhere meanwhile, as a successful Rename closes its editor.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_completion_says_whether_the_user_moved_on_since_the_work_started,
review

### R-RY5HT: Typed keys

The key kinds cover sessions, session groups (and new-group creation), hosts, templates, preferences, pending launches
and host adds (numbered, since neither has its ID yet), a session's tunnels, individual terminal tabs, approval
requests, feedback submission, a host's trash, turning on lingering for a container host (R-8A4M7), dismissing a host's
setup or Update warning (R-NBDPZ), credentials, custom agents, recipes, and configuration import. Keeping independent
work (tunnels, tabs, trash, lingering, warning dismissal) on separate key kinds prevents it from blocking session or
host lifecycle actions, and keys of different kinds sharing an ID string stay independent.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::work_on_a_host_and_a_template_keeps_its_own_busy_state_and_refusal,
review

### R-SFGWP: Features build commands

enforced_by: review

### R-JXQ38: How a reply settles

Accepted (202) is long work the helm carries on with, except a pending setup sign-in (R-V13MW): nothing has been planned
or saved, the feature repeats the request once the sign-in succeeds (R-X5NMP), and giving up on it cancels it (R-RF83A).
For host setup, Update, Uninstall and an environment session create, the result arrives in the hosts' pushed progress.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::an_accepted_reply_ends_the_work_without_claiming_success_or_failure

### R-4NHYT: Refusals carry status and markers

Features that answer a refusal include the YOLO question, a wait for a busy host, and a launch for which the helm is
still waiting. The key keeps the words and any typed presentation or recovery metadata the completion attaches, such as
the host for a Stop and suspend deadline notice or a post-Stop Suspend button. For session actions the store reads one
marker itself. It records a 504 with `HelmMarker::HostReplyBound` as a waiting line with the baselines it took before
sending the request, so every such line settles the same way (R-0AM7N). Never infer the outcome by parsing error text.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_refused_operation_keeps_its_status_and_markers_beside_its_words,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::only_the_helms_timeout_waits_for_a_late_restart, review

### R-B756T: Reads

A read is a GET for something the helm does not push. A failed read and a failed save say the helm's reason the same
way; the feature shows the result itself.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_reads_answer_decodes_and_its_refusal_is_worded_as_an_operations

### R-8X47Y: Keyless sends

Examples: a remembered preference, the automatic seen mark, the session list's filter query. The keyless send hands the
caller the reply's body or its refusal's words, and the caller decides what, if anything, to show. A caller that must
tell a refusal from an unknown outcome also gets the reply's status, if there was one. The read helper is that send plus
a decode.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_keyless_sends_answer_is_its_body_and_its_refusal_is_worded_as_an_operations,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_keeps_focus_and_exposes_partial_failure,
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_keyless_send_hands_back_the_body_or_the_refusal_an_operation_would_record

### R-KEJ14: A reset drops reads and keyless sends

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_read_sends_a_get_and_hands_back_the_answer_unless_a_reset_drops_it,
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_keyless_send_hands_back_the_body_or_the_refusal_an_operation_would_record

### R-NFHE1: Busy refusal wording

The shared reason is `NotStarted::BUSY_REASON`, and the area's lead-in names what did not happen, so that a refused save
never reads as a start that did not happen. Exception: a busy line with domain-specific wording keeps it (the terminal's
"Another tunnel action is already in progress", for one); a busy line with no domain-specific wording uses the shared
reason.

enforced_by: review

### R-V608W: Two exhaustive work classifications

The methods are `Work::creates_a_session` and `Work::changes_host_registry`; a new kind of work decides both when it is
added, so the two sides of the exclusion (R-XTSRJ) cannot drift apart.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::work_that_creates_a_session_is_launch_restart_and_replace,
test:crates/gui/farhelm-gui/src/operations_tests.rs::work_that_changes_the_host_registry_is_probe_setup_and_remove_host,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::a_launch_in_flight_refuses_forgetting, review

### R-JT80P: Other work questions keep their own matches

A view's wording per kind of work is one example (a session row's progress line).

enforced_by: review

### R-XTSRJ: Launches and registry changes exclude each other

Beyond R-0762X (launches and host-registry changes exclude each other), each side reads the other side's set from the
two classifications (R-V608W). Reconnecting settings saves (destination, Tailscale and outbound tunnels) are one-sided
and outside the host-registry set (R-9XYC5).

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::add_refuses_while_a_session_launch_restart_or_replace_is_in_flight,
review

### R-67WK1: Touched fields

An untouched field follows pushed changes, except while its save is in flight (the save's answer reloads it) and in a
whole-object editor (R-Z9S77).

enforced_by: test:crates/gui/farhelm-gui/src/drafts.rs::a_pushed_change_never_overwrites_a_touched_field

### R-P63VN: Saves keep the API's semantics

Beyond R-EJJ1R (a GUI write must not undo an agent's or the command line's change), saves keep the API's existing
semantics, and partial saves are used only where the API already supports them or where R-EJJ1R needs them.

enforced_by: test:crates/gui/farhelm-gui/src/operations_tests.rs::a_draft_saved_untouched_sends_the_helms_own_bytes,
review

### R-68T9A: Failed saves

Beyond R-ZAXXN (a failed save is reported, by default discarding the attempted change), a failed save is never retried
and never treated as saved, and whether the field then reverts or keeps its text follows that editor's own product rule
(several explicit-save editors keep the draft).

enforced_by: test:crates/gui/farhelm-gui/src/operations_tests.rs::a_refused_save_keeps_the_draft_and_is_not_retried

### R-XMES4: One way to save

Editors include a session's title, a template, the preferences and a host's settings.

enforced_by: test:crates/gui/farhelm-gui/src/operations_tests.rs::a_draft_saves_as_work_on_a_template

### R-X11XS: An accepted save stays touched

enforced_by: review

### R-QDXYX: The bound text field

The binding is `DraftInput`. It mirrors the user's edits into the draft, shows a pushed value only while the draft
follows it, is read-only while its save is in flight, and after a refused save takes up the last pushed value if the
user had not touched it.

Accepted gap: making the field read-only for a save erases its undo history, so after a refused save the text is still
there but Undo does not reach the edits made before it.

enforced_by: test:crates/gui/farhelm-gui/src/operations_tests.rs::a_bound_field_follows_pushes_until_the_user_types,
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_bound_field_is_read_only_and_shows_no_push_while_saving,
test:crates/gui/farhelm-gui/src/operations_tests.rs::after_a_refused_save_only_an_untouched_field_takes_up_the_last_push,
review

### R-Z9S77: Whole-object editors

The template editor's fields are typed and come and go, and it saves the whole object in one request.

Why: the save replaces the whole object anyway.

Accepted gap: in a whole-object editor an untouched field can show a stale value while the editor is open.

enforced_by: review

### R-7P3DR: A saving Save button is busy

Why: a disabled button gives up focus.

enforced_by: test:crates/gui/farhelm-gui/src/components/tests/button.rs::a_busy_button_keeps_focus_and_ignores_presses,
review
