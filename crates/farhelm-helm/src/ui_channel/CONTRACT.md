+++
summary = "The helm's side of the UI channel: the seat (one UI per helm, displacement), pushed collections and how changes are found by re-running GETs, re-diff before each reply, the session-list query state."
depends = ["crates/farhelm-helm/src/client","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/store","crates/farhelm-proto","crates/farhelm-proto/src/gui_api"]
implements = ["helm-connection","session-list","session-identity","terminal-core","session-view","settings-and-preferences"]
implements_rules = ["R-AM9XZ","R-2P4J5","R-7Y32C","R-J5VZS","R-AHFM9","R-1QVQG","R-9AFPY","R-XRY0V","R-K0SBY","R-ZTSHZ","R-JWFRY"]

[[owns]]
path = "crates/farhelm-helm/src/ui_channel_tests.rs"
tag = "move"
reason = "UI channel ordering, seat and collection tests"

[[owns]]
path = "crates/farhelm-helm/src/ui_channel.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "27 rule summaries come to 4.6 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "26 rules, one per reviewable promise; 15.6 KB, just over the 15.0 KB budget once R-EJKGK stated whole-query replacement and R-HEVXV the fixed listing cap (2026-12-13); not folded to fit"
+++

# The UI channel, helm side

What the GUI may rely on from the helm's end of the UI channel (`crates/farhelm-helm/src/ui_channel.rs`). The wire types
live in `crates/farhelm-proto/src/ui_channel.rs`.

## Summary

**Commands**

- R-G39MG: Except for the channel-local session query (R-EJKGK), the helm runs UI-channel commands through its existing
  HTTP router in process; there is no second, typed command API (a route that cannot is a recorded decision).
- R-EJKGK: The session-list query is the channel-local command `PUT /ui/session-query`, which the channel handles itself
  without routing; each accepted PUT replaces the whole query (omitted fields reset), while a refused one keeps the
  prior query.
- R-K9Q1A: A reply relays status and body, a closed set of markers from helm-only headers and an optional duplicate-ID
  refusal only from a helm handler's in-process response extension. No host can set a marker or issue a refusal on the
  helm's behalf. A 500 replacing an oversized reply drops both markers and refusal.
- R-B39R9: A segment with an encoded `/` or `\` is canonical and decodes, but the dispatcher refuses that command with
  an ordinary reply, so a host-supplied id cannot reset the GUI.
- R-CS7NM: Other GUI reads (directory browse, repository history, trash list, launch history) are ordinary commands
  whose reply body is the result; file stat and the other transfers use plain HTTP instead (R-JZJ55).
- R-JZJ55: File stat is an HTTP request of the helm client's transfers (`POST /api/sessions/{id}/files/stat`), not a
  channel command, so leaving a link cancels it.

**Pushed collections**

- R-SHJD9: Pushed collections are the helm-local data the fleet feed already invalidates (list in detail).
- R-ZE775: Each pushed collection is read through its existing GET route under one fixed key per entry; preferences and
  the announcement queue travel as one entry each (routes and keys in detail).
- R-DZ3NE: The helm reads and pushes the session list before the host list, so a host's first successful list does not
  reach the window ahead of the sessions it brought (R-J5VZS has the accepted exception).
- R-9V3WW: The snapshot sent when a UI channel opens never waits on a remote host.
- R-W9HNJ: Pushed collections carry their metadata: completeness or unavailability, counts and order. Sessions also
  carries the result of this channel's latest Rename past the reply bound, even when a filter hides the row. An
  unavailable list still carries a failure or unconfirmed outcome but withholds success until the next successful read.
- R-EH422: Changes are sent per collection, keyed by id, and an entry is always replaced whole; there are no field-level
  patches. A change that removes a timed-out SSH answer question also names it as expired.
- R-YAEY1: Only successful, comparable projections are diffed: a failed or partial read is never an empty collection or
  evidence of deletion.
- R-6XCCZ: When a command completes, the channel sends any remaining collection changes before the reply, so on "done"
  the GUI's store already shows the result.
- R-898GY: The store already shows a command's result when its reply arrives. A control may show its own pending choice
  until then. An unsaved choice or in-flight write never applies outside that control, except as R-51HMW says.
- R-TBQ1Z: The GUI makes automatic picks from the preferences as last pushed, not from a fresh reread of shared
  preferences.
- R-7RSVJ: Data the GUI polls is not turned into a replicated collection; it stays a query the GUI issues again, except
  Podman check readiness and the recipe catalog and places.
- R-HV1DK: A pushed read must start nothing (it runs after every bump), so none schedules a Podman check; the GUI asks
  for each check with its own command.
- R-W1BBG: Recipe collections do not follow the clock: a prepared artifact past its freshness window reads stale only at
  the next re-read (known gap).

**The session-list query**

- R-HEVXV: The session list is a per-channel query (filter and sort set by a command) under the fixed listing cap; the
  helm serves the filtered, capped view with `total`, `matching` and `truncated` counts.
- R-KT5XZ: A channel starts unfiltered in the stored shared list order (most recent activity if none or unknown), so its
  first snapshot, after a reset too, is already in the user's order.
- R-28GD0: Until a GUI query names its own sort, the channel follows the stored order preference, so a change made
  elsewhere reorders the open list.
- R-4J40Y: When the session query leaves out the open session, the helm reads that one session too and, if found,
  carries it in the collection, marked `selected_outside_query` and kept out of the order (a miss on a cut host list is
  R-CTQCG).
- R-GR6H6: The carried open session counts toward none of `total`, `matching` and `truncated`, and is diffed like any
  entry (arrives, loses the mark, goes as the selection and filter change).
- R-ZXD2P: A selected key that names no session carries nothing.
- R-CTQCG: The open-session read is scoped to its host and subject to that host's 500-session cap; if it finds nothing
  on a cut list, the metadata says `selected_cut`, and `truncated` stays the query's own.

**The seat**

- R-QFYPG: Every terminal attach, first and every reconnect, is the ordinary one under the view's lease, which takes the
  terminal from whoever holds it; the helm serves no non-displacing terminal route.

## Rules

### R-G39MG: Commands run through the existing router

Except for the channel-local session query (R-EJKGK), the helm runs each command through its existing HTTP router in
process, so a command gets the same handlers, validation and authentication middleware as an HTTP request. A route that
genuinely cannot work this way is recorded as a decision with the reason.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_yolo_launch_refused_over_a_real_channel_carries_its_markers, review

### R-EJKGK: The session-list query is channel-local

The channel handles `PUT /ui/session-query` itself and never routes it to the HTTP router. Each accepted PUT replaces
the channel's whole session query—omitted filter, sort, or selected-session fields reset rather than merging with the
prior query (handing sort back to the stored preference when omitted)—while a refused PUT leaves the prior query in
force.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_session_query_filters_the_pushed_list_and_refusals_keep_the_old_one,
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_accepted_session_query_resets_the_fields_it_omits,
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_open_channel_follows_the_stored_order_until_the_gui_names_one,
review

### R-K9Q1A: What a reply carries

A reply relays the response's status and body. Of its headers, only the helm-only ones in `farhelm_proto::http` that the
helm's own code sets from its typed refusals (a YOLO launch to confirm, a busy host, a stale connection and the like)
cross, as markers, found by one lookup over that closed set for every route. A supervisor's error text cannot set a
marker. A route that starts marking a refusal with one of these headers needs no change to the channel; a new helm-only
header needs a new `HelmMarker` variant.

The helm attaches a `DuplicateIdentityRefusal` to the in-process response so the GUI can display the Farhelm ID once
(R-ZTSHZ). Only this extension supplies the reply's `duplicate_identity`. Neither HTTP headers nor body content can set
it. If the response body exceeds the relay limit, the replacement 500 carries no markers or refusal fields.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::each_helm_marker_header_reaches_the_reply_and_nothing_else_does,
test:crates/farhelm-helm/src/ui_channel_tests.rs::duplicate_identity_belongs_only_to_the_relayed_response,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_yolo_launch_refused_over_a_real_channel_carries_its_markers

### R-B39R9: Encoded separators are refused, not reset

A segment holding an encoded `/` or `\` is canonical (a host's id may contain one), so it decodes; the dispatcher
refuses that command with an ordinary reply and the channel continues.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::an_encoded_separator_is_refused_without_being_routed

### R-CS7NM: Other reads are ordinary commands

A directory browse uses POST, and repository and launch history use GET.

enforced_by: review

### R-JZJ55: File stat is not a channel command

File stat is `POST /api/sessions/{id}/files/stat`, beside download. A hover check sent on the channel would keep running
after the pointer left the link and count against the channel's watchdog meanwhile; as its own request, it is cancelled
by dropping it.

Why: a channel command cannot be cancelled on its own, and leaving the link cancels the check.

enforced_by: review

### R-SHJD9: Which collections are pushed

The criterion is the rule: helm-local data the fleet feed already invalidates. Today that is sessions, hosts, templates,
the custom agent catalog (keyed by its immutable launch IDs), preferences, notices, approvals, announcements, host
progress, recipes, recipe places, SSH questions and SSH sign-in completions. How each is read and keyed is R-ZE775.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::every_pushed_collection_round_trips_through_its_proto_type,
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_snapshot_on_open_holds_every_collection_as_served

### R-ZE775: How each collection is read and keyed

Sessions are keyed by their served id, templates by name, the custom agent catalog by its launch IDs, notices by id,
approvals by id, hosts by registry id; preferences and the announcement queue travel as one entry each. Host progress is
`GET /api/provisioning`, every run this helm process retains, keyed by host id (a host with no run is absent, not idle);
that includes the failed environment launches kept under a removed host's id (R-4WPC7). Recipes are
`GET /api/tensorlake/recipes`, keyed by name, and recipe places `GET /api/recipe-places`, keyed by recipe and place
(`RecipePlaceView::key`). SSH questions come from `GET /api/ssh-questions`, keyed by question id, and setup completions
from `GET /api/ssh-sign-in-completions`, keyed by attempt id. Their entry types live in `farhelm-proto` beside the
channel's (the `Collection` variants there).

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::the_snapshot_on_open_holds_every_collection_as_served,
test:crates/farhelm-helm/src/ui_channel_tests.rs::every_pushed_collection_round_trips_through_its_proto_type

### R-DZ3NE: Sessions are pushed before hosts

Why: the status sounds record a host's sessions silently until they see its first list succeed (R-J5VZS). With hosts
first, old news would ring each time a host first connects.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::the_snapshot_on_open_holds_every_collection_as_served

### R-9V3WW: The opening snapshot never waits on a host

enforced_by: review

### R-W9HNJ: Collections carry their metadata

Two Saves can have the same title, and the earlier one can answer last, replacing the later one's notice before a push.
A channel has one Rename editor at a time (R-XRY0V). When its Save passes the reply bound, reserve that command ID
before replying. Only its answer can fill the reservation. Keep the result in memory on this channel alone, separate
from the success numbers and the bell.

The Sessions metadata pairs the ID with success or the bounded reason for failure or an unconfirmed outcome. Sample
before reading the list and the selected session so a new success cannot arrive with an older title. A failed list read
still carries a new failure reason. It cannot establish a fresh title for a success.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::late_rename_keeps_the_last_submitted_save_in_either_reply_order,
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_unavailable_list_can_report_only_a_failed_rename,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_failed_read_marks_the_collection_unavailable_without_removing_anything,
review

### R-EH422: Whole entries, keyed by id

When an SSH answer times out, the change removing it identifies the expired question IDs among the removals. The window
needs both facts together to keep an open question from returning focus to a terminal (R-K0SBY).

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::ssh_expiry_travels_with_the_removal_of_only_the_timed_out_answer_prompt,
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_diff_sends_added_and_replaced_entries_whole_and_names_removed_ones,
review

### R-YAEY1: A failed read deletes nothing

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_failed_read_marks_the_collection_unavailable_without_removing_anything,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_feed_bump_pushes_changes_and_a_failed_read_removes_nothing, review

### R-6XCCZ: Changes arrive before the reply

Beyond R-E2H8W (every change a command causes is on screen when its answer arrives): fleet feed bumps can push changes
while a command is running. When the command completes, the channel checks the collections again, sends any remaining
changes, and immediately sends the reply.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::the_changes_a_command_causes_arrive_before_its_reply,
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_ordinary_preference_patch_reaches_the_connected_ui_before_its_reply

### R-898GY: No optimistic updates

Because the store already shows a command's result when its reply arrives, the GUI needs no optimistic store updates.
What applies before that reply is in `crates/gui/farhelm-gui/src/store/CONTRACT.md`, R-51HMW.

enforced_by: review

### R-TBQ1Z: Automatic picks use the pushed preferences

The helm pushes the preferences together with the session changes that prompt a pick, so the GUI picks from the
preferences as last pushed rather than rereading shared preferences before an automatic pick.

enforced_by: review

### R-7RSVJ: Polled data stays a query

Data the GUI polls stays a query that the GUI issues again; a change does not turn it into a replicated collection.
There are two exceptions, both for work whose progress Settings follows while it runs: the Podman check's readiness,
which rides each local and ssh host's entry so its start and end reach the GUI; and the recipe catalog and recipe
places, so a recipe build's steps reach Settings → Recipes as they move.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_container_check_reaches_the_connected_ui_when_it_starts_and_when_it_ends,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_place_jobs_admission_step_and_end_reach_the_connected_ui, review

### R-HV1DK: Pushed reads start nothing

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_recipe_edit_reaches_the_connected_ui_and_the_reads_start_nothing

### R-W1BBG: Recipe collections do not follow the clock

Known gap: a prepared artifact that passes its freshness window reads stale at the next re-read (any later feed bump or
command), not when it passes.

enforced_by: review

### R-HEVXV: The session list is a query

The filter and sort are this channel's state, set by a command; the cap is the fixed listing cap, which no command sets.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_session_query_filters_the_pushed_list_and_refusals_keep_the_old_one

### R-KT5XZ: A channel opens in the stored order

Most recent activity applies when no order is stored or this build does not serve the stored word. The first snapshot
needs no query from the GUI.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_channel_opens_in_the_stored_list_order_or_most_recent_activity

### R-28GD0: The channel follows the stored order

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_open_channel_follows_the_stored_order_until_the_gui_names_one

### R-4J40Y: The open session rides outside the query

The query also names the session the GUI has open, because a host or status filter, or the cap, can leave that session
out of the list while the selection and its terminal stay. When the list leaves it out, the helm reads that one session
as well (the list route narrowed to its id, so no other filter and not the listing cap applies) and, if that read finds
it, carries it in the collection, named in the metadata (`selected_outside_query`) and kept out of the order, so the
list does not draw it while the store finds it by key.

Why: the open session's pane, header actions, details bar and Rename still need its current state.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_open_session_rides_outside_a_filter_that_leaves_it_out,
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_open_session_rides_outside_the_listing_cap

### R-GR6H6: The carried session is not counted

The counts stay the query's own. The carried session arrives when selected, loses the mark when the filter comes to
match it, and goes when the selection moves or the session is deleted.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_diff_keeps_the_entry_carried_outside_the_query_out_of_the_order

### R-ZXD2P: A key that names nothing carries nothing

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::an_empty_selected_key_selects_nothing, review

### R-CTQCG: The open session on a cut host

Each supervisor lists only its newest 500 sessions, so the one-session read, scoped to the session's host, can still
miss it. When the read finds nothing and its host's list was cut, the metadata says so (`selected_cut`), because an old
session the cap left out and a deleted one look the same there. It is a fact about the open session, not the list, so
`truncated` stays the query's own: under a host filter naming another host the list was read whole, and the list's "list
truncated" would be false.

Why: without the flag, a whole list missing the open session would read as proof that it was deleted.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_open_session_its_capped_host_cut_away_is_marked_cut_and_the_list_is_not

### R-QFYPG: Every terminal attach displaces

Because the app is single-UI, every terminal attach (the first and every reconnect alike) is the ordinary attach under
the session view's lease, which takes the terminal from whoever holds it. The helm serves no non-displacing terminal
route; adding one is a change to this rule.

enforced_by: review
