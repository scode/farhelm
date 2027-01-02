+++
summary = "Consent before acting: the in-memory pending-approval table keyed by arriving connection (resolve, ask, recheck), what a card shows is what approval does, per-host and own-host standing grants with identity binding, the YOLO guard on every create path, browser-request classification, Delete refusing waiting requests."
depends = ["crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/client","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-helm/src/ui_channel","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch"]
implements = ["agent-cli-approvals","launch-agent-options","destructive-consent","open-url-and-tunnels","terminal-links","session-identity","agent-cli-launch","agent-cli-core"]
implements_rules = ["R-HCTK3","R-Z3TQ4","R-NQMYN","R-AM9XZ","R-655AB","R-J2P84","R-4DZPF","R-D5TWK","R-NDD3T","R-AW509","R-A2A3P","R-ZXCRA","R-3N5WK","R-RSKP3","R-ZKTPS"]

[[owns]]
path = "crates/farhelm-helm/src/approvals.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/browser.rs"
tag = "move"
reason = "browser request classification before approval"

[[owns]]
path = "crates/farhelm-helm/src/yolo_guard.rs"
tag = "move"
reason = "YOLO confirmation on every create path"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about thirty consumer rules for the approval table, standing grants, the YOLO guard and links; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "35 rule summaries come to 5.8 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Agent approvals

What the helm's verb handlers, the session teardown and the GUI may rely on and must do when an agent's `farhelm`
command needs the user's consent: the pending-approval table (`crates/farhelm-helm/src/approvals.rs`), the standing
per-host grants, the agent YOLO guard (`crates/farhelm-helm/src/yolo_guard.rs`) and the classification of link requests
(`crates/farhelm-helm/src/browser.rs`). What each card says to the user is in the agent-cli-approvals part.

## Summary

**The pending table**

- R-BYAJ2: Pending approvals live only in a helm in-memory table; a helm restart drops them and the asking CLI gets the
  relay's "helm went away" ending.
- R-98CDX: The GUI gets pending approvals as the UI channel's pushed collection (re-read on every feed bump) and answers
  by POST, which returns 410 once the request no longer waits. Refresh Stop facts independently of the sidebar query.
  Only an affirmative Stop answer may carry a zero-tab guard. Send and honor it for zero shown at answer time, including
  either eligible Always allow. Reject misplaced guards before taking the card or granting permission. Never retry
  unguarded.
- R-H5JWD: An approval entry leaves exactly once (answer, session deleted, asking agent replaced, connection gone, or
  9-minute expiry), always through one drop guard, so no card outlives its request. A pending card inhibits idle
  suspension on the asking host alone and restarts its idle interval on settlement (R-AM9XZ).
- R-E3YXW: Approval card ids are random, not sequential.

**Who decides, and the window that is asked**

- R-RH764: The approval decision lives in the helm and is keyed by the host connection a request arrived on, never by
  anything the request claims.
- R-XC261: Each acting verb resolves exactly what it will do, then asks, then rechecks that the request's connection
  still serves its host before acting.
- R-E332F: "A GUI is connected" means a window holds the helm's UI seat; with the seat given up (displaced or channel
  dropped) an approval request is refused at once.
- R-FFHBA: The open-window check is not a feed-subscriber count: the helm's own subscriptions to the fleet feed never
  count as a window.

**Standing grants**

- R-E3PN2: "Run farhelm commands from this host without asking" is stored per host, off by default, and reset to off
  whenever the row adopts a different install.
- R-KVKSP: "Always allow" stores the grant only if the card's connection is still live and the host row still has the
  install identity the request came from.
- R-FBNMB: A grant and its request can race: the setting may be stored while the request is refused (410); the GUI
  notice says the answer did not take effect and the setting may be on (known gap).
- R-Q6BTW: "Manage sessions on this host without asking" is a separate per-host flag, off by default for every host
  (Tensorlake included), reset on identity adoption with the others.
- R-5V5T8: Covered verbs pass a same-host fact computed from helm-resolved host IDs; a card is skipped when fleet-wide
  authority is on, or this fact and the own-host grant are both true (exceptions in detail).
- R-P5Y0N: A pending entry keeps its own-host eligibility (masked off for direct-Allow actions) and exposes it in a
  serde-defaulted card field.
- R-9FSRY: The answer handler refuses an ineligible own-host grant without taking the card, then checks the live origin
  and writes only for the recorded install under the host write lock.
- R-YTKRE: The own-host and fleet-wide switches write independent stored values through their own routes; the own-host
  switch stays editable while the fleet-wide grant is on.

**A card shows what approval does**

- R-6CE4M: What a card shows is what an approval does: launches are fully resolved before the card, and the dispatched
  launch is the one shown. A Restart that may start fresh shows the start command too. Its heading and waiting-list
  label say that resuming depends on a saved conversation. With no launch details, neither promises to resume.
- R-W22M9: Stop, Delete and Replace cards get the target's optional program category (no command text) from
  `ApprovalSession.launch_kind`; omitted or unknown means "main program".
- R-2RM4X: A Delete or Replace card describes the same live target snapshot that sets its liveness guard.
- R-CPAAY: A Stop card uses the cached description, or waits two seconds for the supervisor's listing on a cache miss;
  failure or expiry leaves neutral heading words.
- R-VRPSF: An approved launch is refused if the target host's connection changed while the card waited; the helm keeps
  that connection through final checks and dispatch.
- R-DCZBK: A lifecycle verb routes its target before asking, so a session no host knows is refused without a card.
- R-YART0: Refuse an agent-requested Stop if its target's connection changed between describing the session and
  dispatch, or if the agent changed before Stop acts. Only a card that couldn't describe its target in time skips the
  agent check.
- R-QK3AE: An agent restart carries the cached launch as `expected_launch`, the agent's ID and any required goal
  inspection. The supervisor refuses a mismatch before stopping anything.

**The agent YOLO guard**

- R-P9FQE: On a host that asks before YOLO, the agent YOLO rule runs before the card, after it and at dispatch, allowing
  only exactly recomposed non-YOLO structured agent launches.
- R-GYDYA: On a host that asks before YOLO, an exact non-YOLO agent launch with an agent-supplied wrapper gets an
  approval-dependent verdict that only the direct Allow card satisfies.
- R-REJAN: A template's wrapper prefix counts as user-approved only after the template's write card was shown, even on a
  host that normally skips command cards.

**Links**

- R-PHHHK: Link requests use the same approval table, presence check, wait and answers, with `OpenUrl` carrying the full
  URL, its local-network category and whether it is preapproved.
- R-JH9EB: Public and local-network link grants are two default-off per-host columns, independent of command authority
  and of each other; their routes take an explicit `allowed` boolean.
- R-9GCE9: Always allow on a link card grants only that card's category, with the command grants' live-connection and
  identity preconditions; identity adoption clears both link columns.
- R-9MT3V: The helm validates and approves before calling the native opener on a blocking worker, and returns its result
  without exposing error details.
- R-TRH3Z: A matching link grant skips the card only when the native opener exists; a helm without one (tests only)
  raises a preapproved Open/Dismiss card instead.

**Deletes and the limits of consent**

- R-2K7GT: Deleting a session refuses its waiting requests first and keeps refusing new ones until the delete (or a
  replacement's teardown) finishes. A Delete for an agent the helm knows has been replaced denies nothing.
- R-1AR5E: Agent permission prompts check agents acting through the `farhelm` CLI; they are not a sandbox against
  same-account processes or a compromised supervisor (accepted gap).
- R-SZDSW: Acting on another host, or on the helm's own state, still goes through the helm even when a same-account
  process bypasses the prompts locally.

## Rules

### R-BYAJ2: Pending approvals are not persisted

The table is `approvals::Approvals`; the parked requests go with it on a helm restart.

enforced_by: review

### R-98CDX: How the GUI sees and answers approvals

The helm re-reads the collection from its own `GET /api/approvals` whenever the fleet invalidation feed is bumped, as
every insert and removal does. The GUI answers with `POST /api/approvals/{id}` through the same channel. The served Stop
facts follow the full target reference without changing the pending request. Absence of the guard makes no zero claim.
Never drop a supplied guard.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::approvals_follow_the_seat_through_connect_disconnect_and_takeover,
test:crates/farhelm-helm/src/ui_channel_tests.rs::stop_approval_follows_its_unselected_target_outside_the_query,
test:crates/farhelm-helm/src/approvals.rs::misplaced_stop_guards_leave_cards_and_grants_untouched,
test:crates/farhelm-proto/src/approvals.rs::stop_facts_are_optional_but_a_supplied_guard_cannot_be_ignored,
test:crates/gui/farhelm-gui/src/approvals/answers_tests.rs::only_affirmative_answers_to_a_displayed_zero_guard_stop,
test:crates/farhelm-helm/src/approvals.rs::an_ordinary_answer_losing_to_expiry_is_gone

### R-H5JWD: An entry leaves exactly once

Beyond R-DKHMF (a request waits at most nine minutes before its card disappears), R-S3KVR (deleting a session denies its
waiting requests) and R-YB868 (an approval holds only for the arriving connection): the requesting connection going away
is checked on every feed change and at least every 5 seconds, and the wait is `farhelm_proto::approvals::APPROVAL_WAIT`.
The drop guard removes the entry if it is still there and bumps the feed.

Pending approval inhibits idle suspension on the asking host alone (R-AM9XZ). The entry keeps an activity guard until
settled, so even an approval that comes and goes between timer wakes starts a fresh idle interval.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::an_unanswered_request_expires_and_its_card_goes,
test:crates/farhelm-helm/src/approvals.rs::pending_approval_keeps_only_the_asking_host_awake,
test:crates/farhelm-helm/src/approvals.rs::a_card_goes_with_its_connection_and_grants_nothing,
test:crates/farhelm-helm/src/approvals.rs::a_dropped_wait_removes_its_card,
test:crates/farhelm-helm/src/approvals.rs::a_delete_in_flight_denies_and_refuses_the_sessions_requests

### R-E3YXW: Random card ids

enforced_by: test:crates/farhelm-helm/src/approvals.rs::card_ids_are_not_a_process_local_count

### R-RH764: The helm decides, by connection

Beyond R-TFNPP (the helm decides, by the host connection): the per-host setting, the check that a GUI is there to ask,
and the wait for the answer are all keyed by the arriving connection (`agent_requests::AgentOrigin`).

Why: the requesting host and its supervisor are untrusted.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::a_card_goes_with_its_connection_and_grants_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::a_superseded_connection_is_refused

### R-XC261: Resolve, ask, recheck

Beyond R-YB868 (an approval holds only for the connection the request arrived on): the handler resolves the launch, the
target session or the whole template before asking (`approvals::ask`), and after an `Ok` the caller still rechecks that
the origin is live before acting.

Why: so an approval never carries over to whatever replaced that connection during the wait.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_withdrawn_connection_never_delivers_its_parked_answer,
test:crates/farhelm-helm/src/agent_requests.rs::a_superseded_connection_is_refused,
test:crates/farhelm-helm/src/agent_requests.rs::an_approved_create_is_refused_when_its_asking_host_goes_away

### R-E332F: A connected GUI is the seat holder

Beyond R-6AHKM (no open window means an immediate refusal): `gui_connected` reads the seat. The seat is what a window
holds for its whole connected life, and the UI channel that holds it is what pushes the card to it. A request with no
seat holder is refused as having no window to ask in rather than waiting on a card nobody can see.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::with_no_gui_a_request_is_refused_at_once,
test:crates/farhelm-helm/src/ui_channel_tests.rs::approvals_follow_the_seat_through_connect_disconnect_and_takeover

### R-FFHBA: Feed subscribers are not windows

The helm's own subscriptions (approval waits, automatic updates) never count as windows. A refactor of the check to a
subscriber count would break this.

enforced_by: review

### R-E3PN2: The per-host command grant

Beyond R-M77NW (a host with the setting on is not asked about commands): it is `hosts.commands_without_asking` in
`helm.db` (schema 40), reset on adoption exactly as the YOLO setting is.

enforced_by: test:crates/farhelm-helm/src/store.rs::adoption_resets_the_host_to_asking_before_farhelm_commands,
test:crates/farhelm-helm/src/approvals.rs::a_host_set_to_run_commands_without_asking_is_not_asked

### R-KVKSP: Always allow is bound to the asking install

Beyond R-J5RH7 (Always allow turns the host's setting on, then approves): the identity check runs under the host write
lock (`allow_commands_for_identity`).

Why: so a card raised by a replaced installation cannot grant its successor the setting.

enforced_by: test:crates/farhelm-helm/src/store.rs::allowing_commands_is_conditional_on_the_identity_that_asked,
test:crates/farhelm-helm/src/approvals.rs::always_allow_turns_the_host_setting_on_and_approves

### R-FBNMB: A grant can outlive its request

When the request expires between the setting being stored and the request being taken, the answer gets 410 and the
setting stays on; after an "Always allow" the GUI's notice also says that the host's setting may still have been turned
on. The liveness check is not repeated once the host write lock is held, so a connection that ends while the answer
waits for that lock is the same race: the setting the user chose is stored for that install, the request is refused, and
the same notice applies. This holds for every setting a card's "Always allow" stores, including the own-host and link
grants.

Known gap: a grant stored while its request is refused, for expiry or for a connection ending while the answer waits for
the host write lock.

enforced_by: review

### R-Q6BTW: The own-host grant

Beyond R-050NV (what the permission waives, for same-host targets): it is `hosts.own_sessions_without_asking` (schema
80), and its reset on identity adoption happens in the same write as the other permissions.

enforced_by:
test:crates/farhelm-helm/src/store.rs::schema_80_adds_default_off_own_session_permission_and_preserves_rewinds, review

### R-5V5T8: When a card is skipped

Beyond R-0HEFD (what the own-host permission never covers): the fact is true when the destination is the origin and, for
clone, its source also belongs to the origin. Prompt, templates, host changes and links pass false. Direct-Allow actions
never bypass their card. This includes a Restart or named create (spawn included) that can resume an active or unknown
goal, even when both command permissions are on (R-Q6W9B).

enforced_by: test:crates/farhelm-helm/src/approvals.rs::own_session_permission_requires_both_scope_and_grant,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_covers_each_resolved_session_verb,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_keeps_template_and_host_changes_carded,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_cannot_approve_an_agent_supplied_wrapper,
test:crates/farhelm-helm/src/approvals.rs::goal_cards_cannot_be_waived_by_either_command_permission

### R-P5Y0N: Cards carry own-host eligibility

An older UI ignores the field. On a goal card the helm sets it to false even for a same-host request. Refuse either
Always allow answer without taking the card. Only Allow approves this one resume.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::own_host_card_metadata_is_optional_and_compatible,
test:crates/farhelm-helm/src/approvals.rs::own_host_answers_leave_ineligible_cards_pending,
test:crates/farhelm-helm/src/approvals.rs::goal_cards_cannot_be_waived_by_either_command_permission

### R-9FSRY: Answering with the own-host grant

Beyond R-1G8HH (an ineligible grant is refused without settling the card): the live-origin check comes before the
identity-bound write, and approval only after it.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::own_host_answers_leave_ineligible_cards_pending,
test:crates/farhelm-helm/src/approvals.rs::own_host_answer_refuses_a_replaced_install_without_spending_the_card

### R-YTKRE: Two independent switches

Beyond R-532BN (both switches always show their own stored values): each writes through its own per-field route.

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::own_session_permission_route_is_independent_and_requires_an_explicit_value

### R-6CE4M: The card is the approval

Beyond R-6QGPK (an agent's acting commands run only with the user's approval or a standing grant): resolution is
complete before the card is built, and dispatch uses that resolved launch. A plain Restart of an agent that can fall
back to a fresh start (`CONTRACT/sessions-restart.md`, R-KFY26) may run the start command instead of the resume command,
which is decided only after the old agent has stopped. Its card shows both, the start command labelled as what runs only
if no saved conversation is found. Its heading and waiting-requests label also say that resuming depends on a saved
conversation, and a Restart card with no launch details does not promise to resume. For an agent that can start fresh,
the card shows both commands even for a session that would only resume, since the helm cannot tell when it builds the
card and the conversation can change while the card waits.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::initial_prompt_create_cards_show_and_dispatch_the_same_message,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_restart_that_may_start_fresh_shows_both_commands,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::restart_heading_and_waiting_label_follow_the_launch,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_restart_with_a_resume_command_shows_only_that_command,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::restarts_that_can_start_fresh_are_the_ones_cards_name, review

### R-W22M9: Program category on Stop, Delete and Replace cards

Beyond R-C5WEG (the cards name the shell, the agent, or the main program): the field travels on the helm-to-GUI
interface.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::target_program_kind_is_optional_and_forward_compatible,
test:crates/farhelm-proto/src/approvals.rs::lifecycle_program_kind_comes_from_the_saved_launch

### R-2RM4X: Delete and Replace are held to what their cards say

Beyond R-WEFWM (deletion is held to the displayed state): what the card says can be stopped is what deletion is held to.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_preserves_the_card_guard_and_checkout_notice,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_holds_both_steps_to_the_card,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_guard_covers_ended_tabs_live_and_unknown_states

### R-CPAAY: How a Stop card describes its target

The two-second wait is for the routed supervisor's listing. Expiry removes the pending correlation so a late answer is
ignored without retiring the link.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::approval_cards_name_uncached_running_and_ended_shells,
review

### R-VRPSF: An approval is for the machine the card named

Beyond R-YB868 (an approval holds only for the arriving connection), this covers the target host's connection.

Why: the approval was for the machine the card named.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_create_keeps_the_approved_connection_through_dispatch,
test:crates/farhelm-helm/src/agent_requests.rs::agent_restart_keeps_the_approved_connection_through_dispatch

### R-DCZBK: Unknown targets get no card

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_stop_waits_for_approval_and_an_unknown_target_gets_no_card

### R-YART0: Stop is held to the connection it described

A card that couldn't describe its target in time (R-CPAAY) has no agent to compare, so only the connection counts. A
described target without an agent ID means the session's first agent. The supervisor still has to check for that agent
before stopping anything.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_waiting_stop_never_reaches_a_removed_entries_replacement,
test:crates/farhelm-helm/src/agent_requests.rs::agent_stop_refuses_a_target_reconnected_while_approval_waited, review

### R-QK3AE: A plain restart is held to the launch its card showed

A plain restart re-runs the session's stored launch. A restart whose cached copy the helm cannot read is refused before
any card, since there would be nothing to show or to hold it to. The copy travels as `RestartSession::expected_launch`
(protocol 41). The supervisor compares under the session's lifecycle claim, which every Restart with also takes, so a
Restart with from the GUI while the card waited cannot make the approval resume a launch the card did not show. The helm
also refuses up front when its cache already shows the change, which only gives a clearer message. Compare the agent ID
as well. Two successive agents can have identical launches.

For Codex (Farhelm) the supervisor must match the stored launch to the authorized one before starting the inspection.
Even if the launch stays the same, the thread or its goal can change during the wait. Keep the original inspection for
the supervisor's check (R-C5P91), including when an inactive goal and a standing permission let Restart proceed without
a card.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_restart_whose_launch_cannot_be_read_is_refused_without_a_card,
test:crates/farhelm-supervisor/src/service/core.rs::a_restart_expecting_another_launch_is_refused_before_anything_stops

### R-P9FQE: The agent YOLO rule

Beyond R-8C1PK (on ask-before-YOLO hosts, YOLO and command launches are refused without asking): the rule is
`yolo_guard::check_agent_wrapper` before the card and `yolo_guard::check_agent_approved` after the wait and at dispatch.
On a host that asks before YOLO launches it refuses every agent launch except one it can vouch for: a structured agent
launch whose effective permission is not YOLO and whose start and resume argv equal what `launches::recompose` makes of
its selection (composition without the wrapper size limits, so a copy of an older session with a longer wrapper still
passes, R-NQHRB). That last condition is what keeps a clone honest.

Why: a clone copies its launch from the untrusted source supervisor, which could pair non-YOLO choices with a YOLO
command line.

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::the_agent_rule_vouches_only_for_launches_farhelm_composed,
test:crates/farhelm-helm/src/agent_requests.rs::the_agent_yolo_rule_refuses_without_a_card,
test:crates/farhelm-helm/src/agent_requests.rs::the_yolo_rule_is_applied_again_after_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_clone_checks_forged_source_before_trust_normalization

### R-GYDYA: Agent-supplied wrappers need the direct Allow

Beyond R-YT3VF (a prefix Allow satisfies the later guard checks for that launch): the launch still undergoes exact
recomposition (its start and resume argv must equal what `launches::recompose` makes of its selection), but that
comparison cannot establish who chose the prefix. The guard therefore returns an approval-dependent verdict rather than
vouching, and the direct Allow card satisfies it at the later guard checks (after the card and at dispatch).

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::agent_wrapper_needs_an_explicit_answer_on_a_guarded_host,
test:crates/farhelm-helm/src/agent_requests.rs::a_cloned_wrapper_forces_a_card_before_dispatch

### R-REJAN: A template prefix is approved by its write card

Beyond R-XBBYS (a template write that leaves a wrapper prefix always shows its card): only then does a launch from that
template count the prefix as user-configured. This holds on a host that runs `farhelm` commands without asking.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::wrapper_template_write_requires_a_direct_allow

### R-PHHHK: Links share the approval table

The action is `ApprovalAction::OpenUrl`.

enforced_by:
test:crates/farhelm-helm/src/approvals.rs::browser_web_cards_keep_category_grants_independent_and_wait_for_a_click,
test:crates/farhelm-helm/src/approvals.rs::with_no_gui_a_request_is_refused_at_once

### R-JH9EB: Two link grants

Beyond R-1CB8C (link grants and command authority grant nothing of each other): the columns are
`hosts.links_without_asking` and `hosts.local_links_without_asking` (schema 45).

enforced_by: test:crates/farhelm-helm/src/store.rs::browser_permissions_are_independent_and_default_off,
test:crates/farhelm-helm/src/store.rs::schema_45_adds_durable_default_off_browser_permissions

### R-9GCE9: Link grants from a card

Beyond R-SFYZQ (Always allow grants only the card's category, for the asking installation): the write goes through
`allow_browser_for_identity`.

enforced_by:
test:crates/farhelm-helm/src/approvals.rs::browser_always_allow_refuses_a_changed_identity_for_either_category,
test:crates/farhelm-helm/src/store.rs::browser_permissions_are_identity_bound_and_reset_on_adoption

### R-9MT3V: Opening a link

enforced_by:
test:crates/farhelm-helm/src/approvals.rs::browser_native_failure_is_reported_and_invalid_urls_never_reach_the_opener

### R-TRH3Z: A grant needs the native opener

Only tests start a helm without an opener, now that the standalone helm is gone.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::browser_native_opening_uses_only_the_matching_host_permission,
review

### R-2K7GT: Delete refuses the session's requests

Beyond R-S3KVR (deleting a session first denies its waiting requests): `Approvals::deny_session` is held for the delete
and for a replacement's teardown.

Why: so a card for a session that is going away cannot be allowed into acting for it.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::a_delete_in_flight_denies_and_refuses_the_sessions_requests,
test:crates/farhelm-helm/src/approvals.rs::a_delete_in_flight_refuses_requests_with_standing_permissions,
test:crates/farhelm-helm/src/approvals.rs::deleting_a_session_over_rest_denies_its_cards_first

### R-1AR5E: Prompts are not a sandbox

Beyond R-0T985 (the Unix account is the boundary): any process running as the session's user, an agent included, can
open the supervisor's socket with full authority and act on that host without asking, and a compromised supervisor can
act on its own host.

Accepted gaps: same-user processes bypassing the prompts through the supervisor socket; a compromised supervisor acting
on its own host.

enforced_by: review

### R-SZDSW: Other hosts and the helm stay behind the helm

The helm's checks still apply to anything that reaches beyond the local supervisor.

enforced_by: review
