+++
summary = "The helm control plane embedded in the desktop app: its one HTTP client, the loopback guard and device auth, router-owned accepted actions and bounded replies, the fleet invalidation feed, the build stamp, the supervisor-to-HTTP error mapping, the feedback route; INTERNALS holds how its ~25 children fit together."
depends = ["crates/farhelm-common","crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/approvals","crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch"]
wire_depends = ["crates/farhelm-supervisor","website"]
exports = ["crates/farhelm-helm/src/launches"]
implements = ["helm-connection","durability-and-upgrades","security","destructive-consent","notifications-alerts","feedback-announcements-help","sessions-lifecycle","hosts-connection","environments-credentials","notifications-notices"]
implements_rules = ["R-RAVMJ","R-Z0J91","R-09A25","R-VCJH0","R-5YFKT","R-818J3","R-AM9XZ","R-655AB","R-C5RDQ","R-Q8HQG","R-W9PAV","R-Z6GFB","R-N3XXK","R-QHC43"]
mixed = ["crates/farhelm-helm/src","crates/farhelm-helm/src/ssh","crates/farhelm-helm/src/ssh_sign_in","crates/farhelm-helm/tests/fixtures/release","crates/farhelm-helm/tests/fixtures/release/variants/legacy-signature","crates/farhelm-helm/tests/fixtures/release/variants/other-version","crates/farhelm-helm/tests/fixtures/release/variants/two-member","crates/farhelm-helm/tests/fixtures/release/variants/without-linux-aarch64","crates/farhelm-helm/units"]

[[owns]]
path = "crates/farhelm-helm/src/auth.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/config_routes.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/config_routes_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/diagnostic.rs"
tag = "permanent"
reason = "Shared formatting for connection failures from the transport, environment probes and host manager."

[[owns]]
path = "crates/farhelm-helm/src/connection_failure.json"
tag = "permanent"
reason = "The helm produces this example of the diagnostic the GUI renders."

[[owns]]
path = "crates/farhelm-helm/src/feed.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/feedback.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/http_contract_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/lib.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/local_time.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/middleware.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/ownership.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/precondition.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/rest_harness.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[owns]]
path = "crates/farhelm-helm/src/test_capture.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "24 rule summaries come to 3.9 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "18.5 KB including the Delete confirmations and their tests in R-YFS7C, the embedding app's quit duty in R-TV26A and the tests covering the router's ownership and deadlines"
+++

# The helm

What the helm's consumers may rely on: the desktop app that embeds it through `run_embedded`, the GUI that talks to it
over loopback HTTP and the UI channel, and the command line and agents that reach it through the supervisor relay. How
the helm's own parts fit together is in this module's INTERNALS; each child module (the UI channel, approvals, the agent
requests, the store and so on) has its own contract.

## Summary

**Who talks to the helm, and how**

- R-T9M0P: The helm's HTTP API has one client, the GUI (plus terminal streams and file transfers); the command line and
  agents reach the helm through the supervisor relay and the shared `do_*` handler functions.
- R-A4NRA: The loopback guard accepts a request only with `Host` `127.0.0.1:<port>` (bare `127.0.0.1` on port 80), no
  `Origin` header, and no `Sec-Fetch-Site` of `cross-site` or `same-site`.
- R-FV91W: `Host` values `localhost` and `[::1]` are refused; the helm binds only IPv4 loopback and does not also bind
  `[::1]`.
- R-B9YV9: Every loopback-guard refusal is a plain 403 with no redirect.
- R-D7KA1: The embedded helm mints the desktop's credential in memory at startup, hands it over through `run_embedded`,
  and keeps only its SHA-256 digest, in memory.
- R-EF11J: The desktop has no re-authentication path: a 401 from the helm is reported as an error.
- R-QR62Q: Only the embedded helm receives the native link opener; no HTTP route exposes it.

**Accepted actions**

- R-97TAW: For authenticated helm HTTP routes, server ownership of the work is the router's default for methods other
  than GET and HEAD, starting after authentication and before typed request parsing.
- R-TPNGF: Routes whose cancellation is intentional (read-only POSTs, transfers, routes with narrower boundaries) live
  outside the ownership layer.
- R-EZEH0: GET, its implicit HEAD companion and WebSocket upgrades keep their own (cancellable) lifetimes.

**Bounded replies and the accepted form**

- R-MBRDM: A host timeout is an ordinary reply ("the host timed out"); supervisor links stay fallible and visible to the
  user, but never leak into the UI channel transport.
- R-JC44E: Only provisioning, host update and uninstall runs (R-SX9JE), recipe builds, environment session creates,
  Podman probe refreshes and a pending setup sign-in (R-V13MW) use the accepted form; every other command bounds its
  host wait, including environment lifecycle and Delete (R-BN33Z, R-6EA17), which carry on after a bounded reply.
- R-FECK4: An ordered command waits only for preceding ordered commands' bounded replies.
- R-2SENP: "Accepted" settles the transport watchdog; it does not mean the work succeeded.

**The fleet feed**

- R-Q2CWP: The fleet feed is a data-free invalidation hint, and stays one: no typed per-mutation events are added.

**The build stamp**

- R-KSKBX: Every HTTP reply carries the helm's build in the `x-farhelm-build` header, failures included; no Farhelm
  client reads it today.

**Errors from supervisors**

- R-DDPSF: A supervisor's `Unauthorized` becomes HTTP 502 at the helm, never 401.
- R-YFS7C: HTTP signals that make a client act on its own state come only from the helm's own reasoning, never from a
  supervisor's message body (list in detail). Only the helm can mark a sent Restart whose answer it lost.
- R-WFG7C: The helm honors a supervisor's `create_unaccepted` only on a `CreateSession` reply, translating it to its
  definitely-unaccepted HTTP marker; a flag on a failed Delete cannot retire a successful replacement's identity.

**Feedback**

- R-AMY06: Feedback goes through one protected UI route, `POST /api/feedback`, with ordinary device authentication and
  no agent request verb.
- R-XB4S7: The helm validates feedback against the shared request type and forwards it as JSON unchanged: it adds, trims
  and stores nothing.
- R-B0G9T: The feedback route stores nothing; preference validation uses the same contact cap and never puts the contact
  in a refusal or log.
- R-ZHYZF: Any feedback send failure becomes one plain-text route error the dialog shows; the helm logs the failure
  without the message or the contact.

**Configuration export and import**

- R-TV26A: `/api/config/*` are device-authenticated UI routes with no agent verb; export and inspect are cancellable,
  import is owned and checks the confirmed digest and version before any live-state lock; bundle bodies are capped at 64
  MiB; the embedding app's quit path must remove active private transfer copies and refuse new ones (detail).

## Rules

### R-T9M0P: One HTTP client

The command line and agents come with their own credentials and approvals.

enforced_by: review

### R-A4NRA: What the loopback guard accepts

Beyond R-PDQWA (every helm refuses browser-sent requests), the guard accepts a request only when all hold: its `Host` is
the IPv4 literal `127.0.0.1:<port>` (bare `127.0.0.1` on port 80, where clients omit the default port); it carries no
`Origin` header; and its `Sec-Fetch-Site`, if present, is neither `cross-site` nor `same-site`.

Why: `Sec-Fetch-Site` catches browser requests that carry no `Origin`, such as a top-level navigation from a hostile
page or from a page on another loopback port.

enforced_by: test:crates/farhelm-helm/src/middleware.rs::a_loopback_host_without_browser_headers_is_allowed,
test:crates/farhelm-helm/src/middleware.rs::any_origin_is_refused,
test:crates/farhelm-helm/src/middleware.rs::port_80_accepts_the_portless_loopback_literal,
test:crates/farhelm-helm/src/middleware.rs::cross_site_and_same_site_fetches_are_refused

### R-FV91W: No `localhost`, no IPv6 loopback

The helm binds only IPv4 loopback, leaving `[::1]:<port>` free for another local account to bind, and a client resolving
`localhost` to `::1` would talk to that account's server. Binding `[::1]` as well was rejected.

Why: IPv6 loopback can be enabled after the helm starts, so the helm cannot hold that address reliably.

enforced_by: test:crates/farhelm-helm/src/middleware.rs::hosts_other_than_this_helms_ipv4_loopback_literal_are_refused,
review

### R-B9YV9: Refusals are a plain 403

Why: the helm serves no page, so there is nothing to redirect to.

enforced_by: test:crates/farhelm-helm/src/lib.rs::foreign_host_is_rejected_but_still_carries_build_stamp_header,
test:crates/farhelm-helm/src/lib.rs::the_helm_serves_no_page_and_no_sign_in

### R-D7KA1: The desktop's credential

Beyond R-0RTR8 (the window reaches its helm over loopback only, with that launch's in-memory credentials): the
credential reaches the desktop process through `run_embedded`'s readiness channel. Keeping only the digest, in memory,
means only the current launch can authenticate.

enforced_by: test:crates/farhelm-helm/src/auth.rs::credentials_are_scoped_to_the_minting_process,
test:crates/farhelm-helm/src/auth.rs::a_device_row_left_by_an_older_helm_does_not_authenticate,
test:crates/farhelm-helm/src/auth.rs::minted_credentials_decode_to_exactly_128_bits

### R-EF11J: No re-authentication

Beyond R-8EG9Z (the desktop app never signs in: its credentials are minted for each launch): with nothing to revoke, the
desktop has no re-authentication path, and a 401 from the helm is reported as an error rather than prompting a sign-in
(the window's refused-credential state is R-ZN7G5).

enforced_by: test:crates/farhelm-helm/src/lib.rs::the_helm_serves_no_page_and_no_sign_in, review

### R-QR62Q: The native link opener

Only `run_embedded` receives the `LinkOpener` callback, which the desktop shell registers through `webbrowser::open`. No
HTTP route exposes it.

enforced_by: review

### R-97TAW: The router owns accepted work

This is how the helm's HTTP routes meet R-S6GA7 (the server owns accepted work). Because ownership begins after
authentication and before typed request parsing, a valid request can finish parsing and take effect after its caller
disconnects. Invalid requests still receive their existing rejection responses.

enforced_by: test:crates/farhelm-helm/src/lib.rs::authenticated_mutation_finishes_parsing_after_its_caller_is_cancelled,
test:crates/farhelm-helm/src/lib.rs::unauthenticated_mutation_is_refused_without_polling_its_body,
test:crates/farhelm-helm/src/middleware.rs::ownership_layer_finishes_mutation_after_caller_cancellation,
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_open_after_disconnect_lists_the_tab_and_advances_its_number

### R-TPNGF: Routes outside the ownership layer

The routes outside the layer are read-only POSTs, transfers, and handlers with narrower admission or owned-work
boundaries documented at their registrations.

enforced_by: review

### R-EZEH0: Reads and upgrades keep their lifetimes

The ownership layer does not apply to them.

enforced_by: test:crates/farhelm-helm/src/middleware.rs::ownership_layer_keeps_get_and_implicit_head_cancellable, review

### R-MBRDM: A host timeout is an ordinary reply

Beyond R-E2H8W (the helm answers each window command promptly): the helm's links to supervisors stay fallible, and the
user sees that, but the failure never leaks into the transport (the UI channel).

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_reply_bound_answers_a_slow_host_with_a_timeout_and_keeps_the_work

### R-JC44E: Which commands answer "accepted"

The accepted form is for commands that admit background work or whose normal duration can exceed the host-wait bound. A
Podman probe refresh (`POST /api/hosts/{id}/podman-probe`, R-EKE6Y) only schedules a background check. A pending
sign-in's 202 only hands the sign-in over; nothing has been planned or saved, and the repeated request gets a bounded
reply. Environment Suspend, Resume and Stop and suspend (R-BN33Z), environment Delete and its retry (R-6EA17), leftover
cleanup and Delete (R-7XK88, R-A7P8K) and recipe Delete (R-4PAYJ) also carry on in the background, but answer with a
bounded reply, which the maintainer prefers (R-6EA17).

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::launcher_routes_answer_within_the_bound_when_the_host_never_answers,
test:crates/farhelm-helm/src/ui_channel_tests.rs::stalled_tab_requests_reply_before_the_ui_watchdog, review

### R-FECK4: Ordered commands wait only on bounded replies

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::unordered_work_answers_with_its_changes_while_ordered_commands_stay_fifo,
review

### R-2SENP: "Accepted" is not success

enforced_by: review

### R-Q2CWP: The feed is a hint

The feed carries a revision and no data; a client re-reads what it shows when the revision moves.

enforced_by: test:crates/farhelm-helm/src/feed.rs::a_lagged_subscriber_collapses_every_missed_bump_into_one_re_read,
review

### R-KSKBX: Every reply carries the build stamp

The stamp is added by the outermost layer of the router (`stamp_build` in `crates/farhelm-helm/src/middleware.rs`), so
replies no handler produced carry it too: the loopback guard's 403 and the authentication 401 included. The header name
is `farhelm_proto::http::BUILD_STAMP_HEADER`.

enforced_by: test:crates/farhelm-helm/src/lib.rs::successful_response_carries_build_stamp_header,
test:crates/farhelm-helm/src/lib.rs::foreign_host_is_rejected_but_still_carries_build_stamp_header,
test:crates/farhelm-helm/src/auth.rs::unauthenticated_rest_is_structured_401_with_a_build_stamp,
test:crates/farhelm-helm/src/terminal.rs::every_reply_carries_the_helms_build_stamp, review

### R-DDPSF: A supervisor's `Unauthorized` is a 502

The supervisor's `ErrorKind::Unauthorized` reply is mapped at the helm's HTTP boundary (R-CMWST).

enforced_by: test:crates/farhelm-helm/src/lib.rs::http_error_never_maps_a_supervisor_unauthorized_to_401

### R-YFS7C: Client-steering signals are the helm's own

- The device-authentication 401 comes only from the auth middleware.
- The definitely-unaccepted create outcome comes only from a local failure, a supervisor's `CheckoutConflict` (the
  supervisor owns the mkdir), or the narrowly scoped create-refusal proof (`create_unaccepted`, protocol 53).
- The stale-connection precondition comes only as a header from the helm's own precondition check.
- Only the dispatch result for Restart itself can supply `RestartUnconfirmed`. It means the helm sent the request and
  lost the answer or could not use it before the reply deadline (R-JEEEJ).
- The definitely-unpublished upload outcome comes only from the helm knowing that it sent no commit, or from the
  supervisor's `UploadAborted` for that upload (R-69QAJ).
- The reply-bound markers (`HostReplyBound`, `StopAndSuspendReplyBound`, `RemovalContinues`) come only from the helm's
  own reply deadline expiring, never from a supervisor's timeout or message body.
- The two Delete-override markers come only from a supervisor's `DeleteNeedsUnconditional` or `DeleteNeedsForce` reply
  to the user's ordinary Delete of one session, and only when that request was not already at that level. On any other
  route those kinds carry no marker.

None of them ever comes from anything a supervisor wrote in a message body.

enforced_by: test:crates/farhelm-helm/src/lib.rs::http_error_never_maps_a_supervisor_unauthorized_to_401,
test:crates/farhelm-helm/src/sessions_tests.rs::only_a_dispatched_restart_without_a_usable_reply_is_unconfirmed,
test:crates/farhelm-proto/src/ui_channel.rs::each_marker_is_one_helm_header_and_value_with_its_own_wire_word,
test:crates/farhelm-helm/src/lib.rs::bare_delete_override_kinds_are_unmarked_conflicts,
test:crates/farhelm-helm/src/sessions_tests.rs::standalone_delete_only_offers_stronger_consent,
test:crates/farhelm-helm/src/sessions_tests.rs::replace_and_stop_never_offer_a_delete_override,
test:crates/farhelm-helm/src/sessions_tests.rs::environment_delete_points_to_hosts_instead_of_offering_force,
test:crates/farhelm-helm/src/lib.rs::a_supervisor_conflict_never_carries_the_stale_create_header,
test:crates/farhelm-helm/src/ui_channel_tests.rs::lifecycle_routes_answer_504_when_the_host_never_answers,
test:crates/farhelm-helm/src/ui_channel_tests.rs::launcher_routes_answer_within_the_bound_when_the_host_never_answers,
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands,
test:crates/farhelm-helm/src/agent_requests.rs::a_whole_environment_delete_answers_at_the_bound_and_carries_on,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_answers_at_the_reply_bound_and_suspends_after,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_waiting_for_a_create_answers_at_the_reply_bound_and_finishes_after,
test:crates/farhelm-helm/src/sessions_tests.rs::a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_slow_forget_publishes_progress_then_the_result,
test:crates/farhelm-helm/src/sessions_tests.rs::timely_session_problems_stay_in_the_reply,
test:crates/farhelm-helm/src/lib.rs::supervisor_checkout_conflict_exposes_unaccepted_outcome,
test:crates/farhelm-helm/src/uploads.rs::a_failure_is_marked_unpublished_only_when_that_is_known,
test:crates/farhelm-helm/src/client.rs::a_commit_that_was_never_sent_published_nothing, review

### R-WFG7C: Where the create-refusal proof counts

Beyond R-YFS7C (the definitely-unaccepted outcome is the helm's own signal): `create_unaccepted` is a host-local
statement on the supervisor's `Error` reply. The helm accepts it only when the request it answers was a `CreateSession`.
On any other reply the flag is ignored, so a supervisor cannot attach it to the failed Delete of a Replace and make the
successful replacement look unaccepted to the client.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_retried_with_the_same_intent_key_after_a_delete_failure_creates_only_once,
review

### R-AMY06: One feedback route

The route sits behind the same device authentication as every other UI route and is absent from the agent request verbs.

enforced_by: test:crates/farhelm-helm/src/feedback.rs::an_unauthenticated_request_sends_nothing, review

### R-XB4S7: Feedback is forwarded unchanged

Why: forwarding through the helm rather than posting from the app gives one place where the feedback connection lives.

enforced_by: test:crates/farhelm-helm/src/feedback.rs::forwards_the_submission_unchanged_and_answers_204,
test:crates/farhelm-helm/src/feedback.rs::an_invalid_submission_is_refused_before_any_outbound_call

### R-B0G9T: The contact is never kept or echoed by the route

Remembering the contact is the separate preference write.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::feedback_contact_is_bounded_private_and_clearable, review

### R-ZHYZF: A failed send

Beyond R-6M9NX (the Send feedback dialog): a failure is the endpoint being unreachable, timing out, or answering any
non-success status.

enforced_by: test:crates/farhelm-helm/src/feedback.rs::an_endpoint_refusal_is_a_502_naming_its_status,
test:crates/farhelm-helm/src/feedback.rs::an_unreachable_endpoint_is_a_502,
test:crates/farhelm-helm/src/feedback.rs::a_stalled_endpoint_times_out_as_a_502,
test:crates/farhelm-helm/src/feedback.rs::a_failed_send_logs_without_the_message_or_contact

### R-TV26A: The configuration routes

The routes are `POST /api/config/export`, `/api/config/import/inspect` (changes nothing) and
`/api/config/import?expected_sha256=<hex>&allow_version_mismatch=<bool>` (R-GTD84). Import is owned (R-97TAW, R-DRTZS)
and refuses a digest other than `expected_sha256` (R-D49ES) and an unaccepted version mismatch before any live-state
lock. Refusals are plain text: 400 for an unreadable request, 422 for a file this build cannot import or an export it
could not import again, 409 for an unconfirmed digest or version or named blockers, 500 for storage (fixed text,
R-TD045), a non-UTF-8 state folder (R-039HR) or a commit not yet reconciled (R-DRTZS).

A hard exit runs no destructors, so the app embedding the helm calls `cleanup_config_bundle_scratch` when it quits. That
removes the private copies of an export, inspection or import still running, which may hold credentials, and refuses new
ones (R-JVDBW, R-NVVVC).

enforced_by: test:crates/farhelm-desktop/src/lib.rs::desktop_quit_closes_configuration_bundle_scratch,
test:crates/farhelm-helm/src/config_routes_tests.rs::the_configuration_routes_need_the_desktop_apps_session,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_of_a_file_other_than_the_inspected_one_is_refused_before_any_lock,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_version_mismatch_imports_only_when_the_request_accepts_it,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_export_round_trips_through_inspect_and_import, review
