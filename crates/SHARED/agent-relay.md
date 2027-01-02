+++
participants = ["crates/farhelm/src/agent","crates/farhelm-supervisor/src/service","crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/approvals","crates/farhelm-helm/src/client","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/sessions","crates/farhelm-supervisor/src/store","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-helm","crates/farhelm-helm/src/tensorlake"]
parts = ["agent-cli-core","agent-cli-approvals","agent-cli-launch","agent-cli-environments","sessions-delete","sessions-lifecycle","session-identity","session-creation","open-url-and-tunnels","notifications-alerts"]
+++

# The agent relay

How an agent's `farhelm agent` or `farhelm spawn` request travels from the asking session to its supervisor, up to the
owning helm, and back, and what each of the three parties (the CLI, the supervisor, the helm) may rely on along the way:
the one upward request shape, the two failure kinds, the time budgets, the fence that keeps a mutation and a Delete of
its asker apart, and how far the relay matches the REST surface. What the agent commands do for the user is in the
agent-cli parts, and in open-url-and-tunnels for links.

## Summary

**One upward request**

- R-7MK1E: An agent's request goes to its own supervisor with the per-session credential, and the supervisor relays it
  upward to the helm as `AgentRequest`, answered by `AgentResponse`.
- R-N9EVV: The supervisor authenticates the per-session credential. The helm accepts the forwarded session ID, agent ID,
  launch number and host-by-connection claim without re-verifying.
- R-V4HZN: The helm learns about sessions by drain; there is no supervisor-edge push channel apart from agent requests,
  tunnel acceptances and the content-free change hint.
- R-FVFYT: The supervisor sends an agent request to the owning helm's newest admitted upward link (R-96PYD).
- R-96PYD: Agent requests route to the newest upward link admitted for the owning helm; an old half-open link may
  linger.
- R-3Y589: Upcall eligibility comes from the hello's `helm` object, which a host connection marks as answering agent
  requests and a provisioning probe does not, not from connection role; `role` is diagnostic text only.
- R-J8027: Change hints go to the same upward links agent requests use.
- R-1SNC2: Request ids are per connection: each leg is numbered by its own sender, and the relay maps them for one round
  trip.

**Failure kinds**

- R-8K281: `ErrorKind::Unavailable` normally permits a free retry (cases in detail). After queueing, losing the helm
  connection gives a mutation `Timeout` instead. Listings keep `Unavailable` and are safe to repeat. Links and notify
  also keep `Unavailable`, but retrying can open a page or send a blocked alert twice.
- R-56C4C: A `Timeout` on relay answer expiry means the request was queued and no answer came in time. Never claim
  delivery. For listings say nothing changed and how to retry (steps in detail). For every other verb warn that a retry
  may repeat the request. For mutations also tell the caller to check first. Other `Timeout` endings are in the detail.
- R-JMKA8: No per-frame transmission receipt exists, so a queued-but-unsent request reads as `Timeout` (accepted gap).
- R-PR9D0: Both the relay and the helm emit `Unavailable` and `Timeout`.

**Time budgets**

- R-87DJZ: The relay's delivery leg has a 5 s budget separate from the helm's 30 s answer budget (plus approval wait);
  both live on the supervisor and the CLI has none.
- R-657YV: Verbs that may wait for the user (every acting verb, no listing) get the relay's ordinary upcall timeout plus
  `APPROVAL_WAIT`.
- R-VG710: Verbs that may launch an environment (create-environment, create, clone) add `ENVIRONMENT_LAUNCH_WAIT` (30
  min) to the relay's budget plus the approval wait, in one span.
- R-B227N: The CLI has no deadline of its own and, for a verb that may wait for the user, prints R-M5C5G's one waiting
  line after the request has waited two seconds.
- R-AWNXH: The relay's extra 30 seconds is an allowance, not a guarantee: slow helm resolution before the wait can still
  time out at the relay, and the CLI then reports the outcome unknown (known gap).

**The mutation fence**

- R-4TE2D: For a mutating agent verb the supervisor claims the asking session's delete fence before checking its
  credential. A user's Delete or Replace waits on that fence, while an agent's refuses at once if it is held (R-3GFG3).
  After the wait the supervisor also refuses a request whose asking agent changed meanwhile.
- R-MZC01: Create and clone take the same `agent_request_locks` fence as the lifecycle verbs.
- R-XMMNT: The mutation fence is held until the helm answers or the connection dies, not released when the CLI's answer
  budget expires.
- R-ZTKTN: Fence retention has a ten-minute last resort whose expiry retires the helm link rather than dropping the
  guard. Queued requests still waiting for a reply follow R-66SF7. For a lost launch reply see the session check below.
- R-091E8: A response for a `req_id` never issued retires the link immediately, on both legs of the relay.
- R-J2N01: After the asking link dies, a delete of the asking session can proceed while a mutation it asked for still
  lands (accepted gap).
- R-AHEN3: `AgentVerb::is_mutating` is the single exhaustive match deciding which verbs are mutating, read by both
  supervisor and helm.
- R-Z74K5: A session's acting requests are serialized behind its delete fence, so a second change while the first waits
  is refused once the fence's ordinary wait runs out.
- R-QDESX: `farhelm agent notify` relays `AgentVerb::Notify` over the authenticated relay and takes no session change
  fence, since it is not a mutating verb.
- R-3GFG3: An agent's Delete or Replace tries the target's agent-request fence without waiting and is refused with
  Conflict when it is held. Replace checks before creating and again at removal. A user's Delete and Replace still wait.
- R-568QD: Self-delete and self-replace are refused at both relay and helm before any card or dispatch. Only the helm
  can identify full-ID self targets (R-DSG87).

**Outcome unknown**

- R-66SF7: A connection lost after a mutating request was queued is reported as `Timeout` with a look-before-retrying
  remedy (for Replace, check for a second session as detailed below). A non-mutating request (a listing, a link request,
  a notify) keeps `Unavailable`.
- R-MBTTZ: Once a mutation is handed on, only the expected success or a peer-authored refusal speaks plainly; every
  other ending is outcome-unknown (list in detail).
- R-XKS48: When the helm cannot enqueue a refusal of an agent answer to a target supervisor, it closes that connection
  instead of dropping the refusal.
- R-VS22Y: A wrong-shape reply is named in errors by its `ControlMsg` variant only, never by its full rendering.
- R-HPPNW: The frame size backstop keeps an outcome-unknown verdict's kind and remedy when it drops oversized prose.

**The relay and the REST surface**

- R-9972H: The phase rule applies only on the agent path (`agent_requests::transport_outcome`); REST keeps mapping the
  same transport failure to `Internal`, except that an ordinary create, Replace's included, whose answer was lost or
  unusable after it was sent gets the host timeout's status (R-JEEEJ).
- R-KC3RE: Agent/REST equivalence covers only the shared operation; acting agent verbs also pass user approval and, for
  create/clone/spawn/replace, the YOLO rule.
- R-QYJS7: The relay has its own doorway check (`validate_agent_verb`) with no REST counterpart; its refusals are
  relay-specific. It bounds every text field an agent's request carries upward. It refuses a link over R-VNDSJ's byte
  limit and leaves every other link check to the helm.
- R-MT5QX: Before relaying an agent create or replace, the supervisor checks only bounds and shape (launch flags 64 KiB,
  host name, templates, intent key, `--conversation`, no `--host` on spawn, no destination flags on replace) and refuses
  legacy/unflagged spawn inheritance. The helm decides launchability (exact bounds in detail).
- R-N51DP: The relay bounds an agent request's host name separately (non-empty, without control characters, at most 1024
  bytes), never against the create-field allowance, which covers only what a create carries (for an agent create, the
  launch flags' JSON, R-MT5QX).
- R-7HJGB: The supervisor only relays HostAdd's Tailscale bit; it cannot validate it because the parser lives in the
  helm.
- R-ZZ53A: The supervisor relay only bounds a notify reason's byte length; cleaning it and refusing an empty one or one
  whose cleaned character length is too long are the helm's (R-AW5H3).
- R-9XYYK: The agent doorway accepts the asking session's own bare ID and points other bare or malformed targets to
  `farhelm agent sessions`; REST requires full IDs.
- R-6DFVM: The agent CLI escapes and caps a refusal before printing it: a shared operation's wording is the UI's except
  where R-1QASV or R-64YSH says otherwise, but bytes may be escaped and the tail cut.
- R-716X2: The relay's bounds may refuse before the shared operation but never relax that operation's own checks.

**Creating sessions through the relay**

- R-BE7NZ: Every spawn is an agent `create` on the asking session's own host routed through the helm; there is no
  offline spawn.
- R-N7W3Q: With `--inherit-agent` the asking session's supervisor substitutes that session's exact stored launch. When
  the launch is eligible to be inherited, the helm reapplies destination workspace trust (R-89YGK), keeping the saved
  permission arguments.
- R-XBTEJ: A session-authenticated `CreateSession` sent straight to a supervisor is refused; the relay is a session's
  only way to create.

## Rules

### R-7MK1E: The one upward request

`ControlMsg::AgentRequest`, answered by `AgentResponse`, is the one shape on the helm-supervisor wire that travels
upward as a request (since protocol 13). Both legs of its journey carry the same pair. An agent inside a session dials
its own supervisor's socket with the per-session credential, exactly as `farhelm spawn` does, and the supervisor
forwards the request to the helm.

Why: the session has no route, address or credential back to the machine the helm runs on.

enforced_by:
test:crates/farhelm/tests/e2e/agent_relay.rs::an_agent_request_from_an_unattached_session_is_answered_by_the_owning_helm,
test:crates/farhelm-proto/src/lib.rs::agent_relay_pair_is_classified_as_request_and_reply

### R-N9EVV: Who authenticates the session

The relay identifies the origin host by its connection. The supervisor authenticates the per-session credential and
refuses a peer asking as a session it is not. The helm never sees the credential, so there is nothing on its side to
check against.

enforced_by: test:crates/farhelm/tests/e2e/agent_relay.rs::a_peer_may_not_ask_as_another_session, review

### R-V4HZN: Nothing else travels upward unprompted

The helm learns about sessions by drain, so protocol 10's "no supervisor-edge push channel" holds for everything except
agent requests, tunnel acceptances (`TcpTunnelAccepted`: only the helm can pick the destination of a connection accepted
on the host, R-37Z8X) and the change hint (`SessionsChanged`, protocol 33), which carries no session data. An event on a
channel the helm opened, such as `Detached`, is not a push in this sense.

enforced_by: review

### R-FVFYT: The owning helm's newest connection

R-96PYD says which connection that is.

enforced_by: test:crates/farhelm-supervisor/src/service/agent_relay.rs::the_newest_registered_link_is_the_one_asked

### R-96PYD: The newest admitted link

Beyond R-FVFYT: the link is the newest upward link admitted for the owner (the one owning helm per supervisor). A
reconnect may leave the old link half-open, while the new link can handle requests.

enforced_by: test:crates/farhelm-supervisor/src/service/agent_relay.rs::the_newest_registered_link_is_the_one_asked,
review

### R-3Y589: Eligibility comes from the hello

Beyond R-P57RP (the hello's optional `helm` object carries the helm's owner id and display tag): a provisioning probe
can connect while the host connection is up, so upcall eligibility comes from the hello's `helm` object. Both kinds of
connection carry that object; what tells them apart is its `answers_agent_requests` field, which only the host
connection sets (R-SJNQK). Its `role` is diagnostic text.

enforced_by: test:crates/farhelm/tests/e2e/agent_relay.rs::with_only_non_declaring_connections_the_request_is_refused

### R-J8027: Change hints share the links

`SessionsChanged` change hints go to these same upward links (the owner's admitted host connections).

enforced_by: review

### R-1SNC2: Request ids are per connection

Request ids are per connection on this protocol and stay that way: the asking process numbers its own leg, the
supervisor numbers the upcall from a counter it keeps per helm connection, and the relay holds the mapping for one round
trip.

enforced_by:
test:crates/farhelm/tests/e2e/agent_relay.rs::two_peers_using_the_same_request_id_are_relayed_and_answered_apart

### R-8K281: When Unavailable can mean a repeated action

`ErrorKind::Unavailable` normally means nothing is holding the request: no helm is connected to the host, its connection
died before or during the request, the request could not be delivered onto that connection at all, or the helm itself is
not in a state to answer (still starting up, shutting down, or serving a connection with no fleet behind it). A target
host's supervisor also answers with it when it refuses before doing anything because every management slot is taken or,
for a Restart or a new create, because a Linux host's systemd user manager is not usable. The helm passes that on. For a
mutating verb, a connection lost after the request was queued is `Timeout` instead (R-66SF7). A link request is
non-mutating (R-RNE2D), so it is `Unavailable` even when the connection is lost after the page opened, and a retry can
open the page a second time. Accepted: a page opened twice loses nothing. A notify's retry can likewise send the blocked
alert again, because every report sends one (`CONTRACT/notifications-alerts.md`, R-0880Z).

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_request_with_no_helm_link_is_refused_as_no_helm_connected,
review

### R-56C4C: Timeout means queued, outcome unknown

`ErrorKind::Timeout` means the opposite of `Unavailable` and only that: the request was queued for delivery on the
helm's connection and no answer arrived within the supervisor's budget. It may or may not have reached the helm, because
the supervisor observes its own writer queue accepting the frame, never the writer transmitting it, so the message never
claims a delivery nobody watched. For read-only listings (`Hosts`, `Sessions`, `Agents`, `Templates`), nothing can be
changed by repeating the call, so the message states that nothing was changed and tells the caller to make sure
Farhelm's computer is awake, open Farhelm, and check that this host is connected before trying again. For every other
verb (a link request, a notify and the mutating verbs), a retry is neither provably free nor provably duplicative, so
the message says so, and mutating verbs add the look-before-retrying remedy.

This is the case of the supervisor's answer budget running out. `Timeout` also reports a mutation's connection lost
after queueing (R-66SF7), the other outcome-unknown endings of the phase rule (R-MBTTZ), the helm's own bound on an
approved environment launch (R-GX2TV), and a browser opener that has not accepted a tunnel's page in time (R-WD0ER);
each of those has its own rule.

enforced_by: test:crates/farhelm/tests/e2e/agent_relay.rs::a_helm_that_never_answers_times_the_request_out,
test:crates/farhelm-supervisor/src/service/agent_relay.rs::an_unanswered_listing_says_nothing_changed_and_other_verbs_keep_the_doubt,
test:crates/farhelm-helm/src/tunnels.rs::an_opener_that_blocks_is_given_up_and_the_tunnel_stays_open

### R-JMKA8: No transmission receipt

Accepted gap: a frame accepted by the writer queue but never transmitted is reported as `Timeout` rather than
`Unavailable`. Closing it needs a per-frame transmission receipt from the connection's writer, with the answer budget
starting at the receipt and a write failure before it reported as `Unavailable`. That refinement is deferred because the
queue is one `mpsc::Sender<Frame>` shared by every attachment site in the supervisor, and a receipt changes that type at
all of them.

enforced_by: review

### R-PR9D0: Both kinds come from the relay and the helm

Why: the helm has its own transient states, and a bare `Internal` would tell a caller nothing about retrying.

enforced_by: review

### R-87DJZ: The delivery and answer budgets

The delivery leg (waiting for room on the helm connection's writer queue) gets its own short budget, 5 seconds
(`AGENT_DELIVER_TIMEOUT`), separate from the helm's answer budget of 30 seconds (`AGENT_UPCALL_TIMEOUT`), plus the
approval wait for a verb that may wait for the user (R-657YV). A request that spent its whole budget waiting for room on
a full writer queue was never sent, and reporting that as `Timeout` would invert the one thing the two kinds exist to
say. Both budgets live on the supervisor because it is the only party that can tell them apart; the asking CLI blocks
with no deadline of its own so that the specific answer reaches it.

Why: to keep the Unavailable/Timeout distinction honest; only the supervisor can tell the two legs apart.

enforced_by: review

### R-657YV: The approval wait extends the budget

Waiting needs time budgets that outlast the wait. `AgentVerb::may_wait_for_user` names the verbs that can wait (every
acting verb, no listing); the supervisor's relay gives those an answer budget of its ordinary agent upcall timeout plus
`APPROVAL_WAIT` (nine minutes).

enforced_by:
test:crates/farhelm/tests/e2e/agent_relay.rs::an_acting_verb_waits_for_the_users_answer_past_the_ordinary_budget

### R-VG710: The environment launch wait extends the budget

Beyond R-J2P84 (the command waits up to 30 minutes for the launch and 9 for approval): the supervisor relay's answer
budget starts when it forwards the request and knows nothing of the approval, and only the helm knows whether a create's
template or a clone's source leads to a new environment. So `AgentVerb::may_launch_environment` (true for the
create-environment verb, create and clone) adds `ENVIRONMENT_LAUNCH_WAIT` (thirty minutes) to the ordinary budget plus
the approval wait, in one span.

enforced_by: test:crates/farhelm-proto/src/lib.rs::create_environment_has_its_own_tag_and_the_launch_wait,
test:crates/farhelm-proto/src/lib.rs::agent_replace_carries_consent_and_both_results, review

### R-B227N: The CLI waits and says so

Beyond R-M5C5G (the CLI says once on stderr, after a couple of seconds, that it is waiting for approval): the CLI has no
deadline of its own, and the line comes once a request of a verb that may wait for the user
(`AgentVerb::may_wait_for_user`: every acting verb, no listing) has waited two seconds (`APPROVAL_NOTICE_DELAY`).

The CLI picks the line's wording from the verb alone. Only the helm knows whether a create's templates or a clone's
source lead to a new environment (R-VG710), so for a non-spawn create that names templates and no host, or a clone that
names no host, the line says that one may be built.

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::a_slow_answer_prints_one_waiting_line_on_stderr,
test:crates/farhelm/src/agent_client.rs::approval_notice_depends_on_possible_environment_build

### R-AWNXH: The extra 30 seconds is an allowance

Known gap: the relay's extra 30 seconds (its ordinary upcall timeout) is an allowance for the work the helm does before
and after the wait, not a guaranteed ordering. The approval wait starts only once the helm has resolved the request, so
a request whose resolution is slow (a clone reading its source from a busy supervisor, say) can still time out at the
relay, and the CLI then reports the outcome as unknown rather than as unanswered.

enforced_by: review

### R-4TE2D: The mutation fence is claimed first

A mutating verb is fenced against its own asker being deleted mid-flight. The credential that admits an `AgentRequest`
is validated once, but a rename, stop or restart stays in flight to the helm and back for as long as the user takes to
answer its card, up to nine and a half minutes, ample room for a `DeleteSession` to revoke that very credential
underneath it. So the supervisor claims a per-asking-session fence (`Supervisor::agent_request_locks`) before it checks
the credential, and `handle_delete_session` waits on the same key before tearing anything down. It does not wait out an
environment launch: a user's Delete or Replace ends the helm's wait for one, and the helm's answer releases the fence
(R-XMMNT). An agent's Delete or Replace does not wait. It tries the fence and is refused with Conflict when it is held
(R-3GFG3).

Checking first and claiming after leaves a gap a whole delete fits inside. The credential belongs to the session, so it
alone can't tell two agents in that session apart. Note the asking agent's ID on arrival and compare under the fence. If
it changed, even a command typed in one of the session's tabs during the change is refused and can be repeated.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::the_delete_fence_is_claimed_before_the_credential_is_checked,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_mutating_agent_request_claims_the_delete_fence_and_a_listing_does_not,
test:crates/farhelm-supervisor/src/service/handlers.rs::restricted_delete_waits_for_an_in_flight_agent_request_fence,
test:crates/farhelm-supervisor/src/service/handlers.rs::agent_deletes_refuse_crossing_request_fences_without_waiting

### R-MZC01: Creating verbs take the fence

Beyond R-4TE2D: this is the same per-asking-session fence (`Supervisor::agent_request_locks`).

Why: a create that completes while the asking credential is being invalidated would otherwise leave a session running
that nobody was told about. An environment launch is the exception when the asking session is deleted: it carries on,
and its host and session appear in the lists like any other.

enforced_by: review

### R-XMMNT: The fence ends with the mutation

The fence is released when the mutation ends, not when the CLI's answer budget does: a budget expiring says nothing
about whether the helm is still working, so the guard is held until the helm answers or the connection dies. For an
environment launch the helm answers with an unknown outcome as soon as a user's Delete or Replace of the asking session
needs the fence. The launch runs on its own task and carries on. An agent's Delete or Replace does not cause this.

enforced_by: test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_mutations_fence_outlives_the_answer_budget

### R-ZTKTN: The fence's last resort retires the link

Bounding the fence by the link's life is only a bound if the link can be counted on to end, and it cannot: a response
naming no pending entry is dropped (right for an ordinary late answer, indistinguishable from a helm answering under an
id it already used). So retention has a last resort of its own, ten minutes (`AGENT_FENCE_RETAIN_TIMEOUT`), and its
expiry retires the link rather than dropping the guard. Dropping the guard would be the same budget-shaped release on a
longer clock, still guessing the mutation ended, whereas retiring the link ends the wait for other queued requests under
R-66SF7. Mutations get `Timeout` with an unknown outcome and advice to check first. Listings, links and notify get
`Unavailable`. Listings are safe to repeat. A retry can open a page or send a blocked alert twice.

After a lost launch reply, check `farhelm agent sessions` for the new session before retrying. Its presence can't show
that the agent read the prompt. Its absence needn't mean the launch failed. A blind retry can start a second session.
The usual keyed retry rules still apply.

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_retained_fence_is_released_when_its_last_bound_expires

### R-091E8: A never-issued request id retires the link

A response correlated to a `req_id` that was never issued retires the link the same way (R-ZTKTN), immediately, on both
legs of the relay: it cannot be a late answer, so the only readings are a broken peer and a hostile one, and on a
connection that stays healthy the waiter it strands has nothing else to end it. A response naming a pending entry that
has already gone, an ordinary late answer, is dropped.

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_response_under_a_never_issued_id_retires_the_link, review

### R-J2N01: A mutation can outlive its asker's link

Accepted gap: the fence's "until the connection dies" lets a delete race a mutation. The helm owns a mutation it has
started and may still be carrying it out after the link that asked is gone, so a delete of the asking session can
proceed while, for example, a create it asked for still lands. Nothing is lost when it does: the new session appears in
the list like any other.

enforced_by: test:crates/farhelm-helm/src/client.rs::a_started_mutation_finishes_after_its_connection_is_retired, review

### R-AHEN3: One classification of mutating verbs

Which verbs are mutating is `AgentVerb::is_mutating`, one exhaustive match in the protocol crate that both the
supervisor and the helm read, so a verb added later cannot be fenced on one side and not the other.

enforced_by: review

### R-Z74K5: One acting request at a time per session

Beyond R-3C414 (the asking session's next change is refused while an earlier one waits): the supervisor serializes a
session's acting requests behind its delete fence, so a second change from one session while the first waits is refused
once that fence's ordinary wait runs out.

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_second_mutation_from_one_asker_waits_for_the_first,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_mutating_agent_request_stops_waiting_for_a_retained_fence

### R-QDESX: Notify takes no fence

Beyond R-RJET0 (`agent notify` tells the user the asking session is blocked): `farhelm agent notify` relays
`AgentVerb::Notify` (protocol 93) over the authenticated agent relay. It is not a mutating verb, so it takes no session
change fence.

Why: an agent blocked on its own change still waiting for an approval card can report it, and a retry after a lost
answer refreshes the same mark, at worst repeating the alert (`CONTRACT/notifications-alerts.md`, R-0880Z).

enforced_by: test:crates/farhelm-proto/src/lib.rs::notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags

### R-3GFG3: An agent's Delete or Replace does not wait on a fence

Beyond R-91RPV (agent delete and replace refuse a target with an agent command in flight): `AgentVerb::Delete`,
`AgentReply::Deleted` and `DeleteSession::refuse_if_agent_request_in_flight` (protocol 52). An agent delete sets the
flag, and the target supervisor tries its existing agent-request fence without waiting, refusing with Conflict when it
is held. Replace tries the fence before its create and again at the removal. The app's Delete and Replace keep their
ordinary waiting behavior.

Why: two sessions' crossing deletes would otherwise each wait on the other's retained relay fence.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::agent_deletes_refuse_crossing_request_fences_without_waiting

### R-568QD: Self-delete and self-replace are refused twice

Beyond R-1SZ6C, the relay refuses a Delete or Replace naming the asking session's exact bare ID. The helm checks both
bare and full IDs before any card or dispatch. Comparing only the session part of a full ID could refuse a different
session on another host (R-DSG87).

Why: the relay holds that same fence for its own request, and deletion would revoke its credential before returning.

enforced_by: test:crates/farhelm/tests/e2e/agent_relay.rs::agent_delete_relay_preserves_consent_and_refuses_self,
test:crates/farhelm-supervisor/src/service/handlers.rs::replace_relay_refuses_only_the_exact_bare_self_target,
test:crates/farhelm-helm/src/agent_requests.rs::full_self_targets_cannot_enter_delete_or_prompt_request_fences

### R-66SF7: A lost connection after queueing is outcome-unknown for a mutation

A connection lost after the request was queued is reported to a mutating caller as `Timeout` (queued, outcome unknown —
never claiming confirmed delivery, per R-56C4C and R-JMKA8) rather than `Unavailable`, with a remedy that says to look
at the session before retrying (for a Replace, to check `farhelm agent sessions` for a replacement in the same folder,
allowing for a resolved folder path (R-YMJV2), treat only "old session gone and replacement listed" as finished, and
otherwise stop and report to the user without retrying Replace or deleting the old session). The change may already have
taken effect, and `Unavailable` would invite applying a mutation twice. A listing keeps `Unavailable`, having nothing to
double-apply. So do a notify, whose repeat refreshes the same mark (R-QDESX) but can send the blocked alert again
(`CONTRACT/notifications-alerts.md`, R-0880Z), and a link request (R-RNE2D), although its retry can open the page a
second time, which is accepted (R-8K281).

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_connection_lost_after_queueing_is_unknown_only_for_a_mutation,
test:crates/farhelm/tests/agent_cli.rs::a_supervisor_dying_after_reading_a_mutation_says_the_outcome_is_unknown,
test:crates/farhelm-proto/src/lib.rs::browser_requests_wait_without_mutating_session_state,
test:crates/farhelm-proto/src/lib.rs::notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags

### R-MBTTZ: The phase rule

The mutation vocabulary is a rule about a phase, not a list of failures, and every hop applies it the same way: once a
mutation has been handed to the next hop, the only endings that may speak plainly are the expected success reply and a
refusal the peer itself authored. Everything else is queued-outcome-unknown (`Timeout`, R-56C4C) for a mutating verb:

- the link dying;
- a frame that will not decode;
- a reply correlated to another request;
- a well-formed reply of the wrong shape;
- a reply of the right shape whose payload this side has to refuse (a created session id that breaks the ingress rule:
  empty, past the cap, carrying control characters, or `.` or `..`);
- a refusal that could not be enqueued.

Each leaves the same question unanswered, and a peer broken enough to produce one is not thereby proof that nothing
happened. The refused-payload case is where "the peer probably did it" is strongest: the target answered with the very
reply that says the session was started, and the id that could address it afterwards is precisely what got thrown away.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_wrong_lifecycle_reply_is_outcome_unknown_for_a_mutation_only,
test:crates/farhelm-helm/src/agent_requests.rs::an_unusable_created_session_id_is_outcome_unknown_for_every_shape,
test:crates/farhelm-helm/src/client.rs::a_create_reply_of_the_wrong_variant_is_reported_as_sent,
test:crates/farhelm/tests/agent_cli.rs::an_untrustworthy_answer_to_a_mutation_says_the_outcome_is_unknown, review

### R-XKS48: An undeliverable refusal ends the connection

The helm's own connection to a target supervisor enforces the phase rule by ending rather than by guessing: an agent
answer it cannot even refuse (its writer queue full) closes the connection instead of dropping the refusal.

Why: the link dying is the terminal event a mutation's retained fence is waiting for; a silent drop on a link that then
recovers holds that fence until the retention's last-resort bound (R-ZTKTN) expires.

enforced_by: test:crates/farhelm-helm/src/client.rs::an_undeliverable_refusal_retires_the_connection

### R-VS22Y: Wrong-shape replies are named by variant

A wrong-shape reply is named by its `ControlMsg` variant and nothing else, not by its full rendering: a full rendering
can overflow the frame and carry a session's invocation and cwd into an agent-facing error.

enforced_by: test:crates/farhelm-helm/src/client.rs::delete_session_names_a_wrong_reply_by_variant_only,
test:crates/farhelm-helm/src/client.rs::list_sessions_redacts_session_details_from_wrong_reply_errors

### R-HPPNW: The size backstop keeps the verdict

The size backstop preserves an outcome-unknown verdict's kind and remedy when it has to drop oversized prose: a size
check must not be able to revoke a claim about durable state.

enforced_by: test:crates/farhelm-helm/src/client.rs::the_oversized_answer_backstop_preserves_an_unknown_outcome,
test:crates/farhelm-helm/src/client.rs::a_near_frame_limit_wrong_reply_still_reports_a_small_error

### R-9972H: The phase rule stays on the agent path

The phase rule is confined to the agent path (`agent_requests::transport_outcome`) rather than folded into `error_kind`,
so the REST surface keeps mapping the same transport failure to `Internal`. The one exception is an ordinary create that
was sent and got no usable answer: the helm marks that failure at the create itself, and `http_error` gives it the host
timeout's status (R-JEEEJ). A create that was never sent, a new environment's launch (R-0NTQR) and every other request
keep what they had.

Why: an HTTP caller has its own idempotency story, and most requests need no status for this. A create does, because the
launcher would otherwise say "Not launched." about a session that may still start.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::only_a_create_that_was_sent_may_still_start,
test:crates/farhelm-helm/src/agent_requests.rs::an_unusable_created_session_id_is_outcome_unknown_for_every_shape,
review

### R-KC3RE: How far agent verbs equal REST routes

The equivalence between agent verbs and REST routes covers the shared path and stops there, deliberately. Besides it,
every acting agent verb first passes the user's approval, and create, clone, spawn and replace also pass the stricter
agent YOLO rule (the agent-cli-approvals part).

enforced_by: review

### R-QYJS7: The relay's own doorway check

The relay adds a doorway check of its own (`validate_agent_verb`) that the REST surface has no counterpart for, since
only the relay puts an attacker-chosen target, title, directory, host name and link onto two byte-unbounded queues
before anything downstream can look at them. Its refusals are relay-specific by construction. A link is held only to
R-VNDSJ's 4096 bytes here. Everything else about it is the helm's to judge.

Every text field is bounded, down to a template write's number key, because the relay does not check the size of the
frame it sends: one over the frame ceiling (R-069ZK) would end the host's connection for every session on it.

enforced_by: test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_targets_and_titles,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_the_creating_verbs,
test:crates/farhelm-supervisor/src/service/handlers.rs::dispatch_refuses_an_invalid_agent_verb_as_an_agent_response,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_a_link,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_template_writes,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_a_named_conversation,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_the_host_verbs,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_the_notify_reason,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_the_environment_verb, review

### R-MT5QX: Checks before relaying a create

The doorway (`validate_agent_verb`) refuses a create that names `--host` on a spawn, since a spawn always creates on its
own host. It holds a create to at most 64 template names, each at most 128 bytes and without control characters, and a
`--conversation` value to a non-empty literal of at most 4096 printable ASCII characters, with no space, quote or
backslash, that no harness could read as an option (a leading dash) and Farhelm could not read as one of its
placeholders or captured-restart locators (`pi:`, `omp:`, `codex:`, `grok:`, `claude:`). When the launch flags name the
agent, the doorway uses that agent's field name and applies the built-in agent's own limit (R-Q5V18). For a catalog ID
the helm applies the narrower limit after checking the ID, so a typo still gets the list of choices (R-Z7720). With no
agent named the helm applies the limit once it has resolved the agent. Neither checks that such a conversation exists.
The host name is bounded on its own (R-N51DP), as is the intent key, which must be non-empty and at most 512 bytes. The
launch flags' JSON must fit the 64 KiB create cap. A replace's templates and launch flags get the same bounds, and a
destination in its flags is refused.

The supervisor checks inheritance separately. With `--inherit-agent`, it refuses a spawn from a legacy session
(R-EY4Z6). Without `--inherit-agent`, it refuses a spawn if the CLI filled in `SpawnPlacement::inherited_launch`.

enforced_by: test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_the_creating_verbs,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_replace_and_refuses_destination_flags,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_a_named_conversation,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_forged_or_legacy_inheritance_is_refused_before_relaying,
review

### R-N51DP: The agent host name bound

The relay's own doorway bound treats the host name separately from the create payload (`AGENT_HOST_NAME_CAP`, 1024
bytes), and refuses an empty one or one with control characters. This wire bound is independent of the helm's 40-byte
bare session-ID admission limit. A host name is routing metadata the helm consumes and no supervisor ever sees, so it is
not charged against the product's 64 KiB create-field allowance. What that aggregate covers is exactly what a create
carries, summed (for an agent create, the launch flags' JSON, which R-MT5QX holds to the same 64 KiB cap; template
names, the `--conversation` value and the intent key are bounded separately).

Why: charging the host name against the create-field allowance would let a long registered host name make an
otherwise-legal create fail through the agent surface alone.

enforced_by: review

### R-7HJGB: The supervisor relays the Tailscale bit

The supervisor's crate does not depend on the helm, where the parser lives; the helm validates (R-8BN70).

enforced_by: review

### R-ZZ53A: The relay only bounds a notify reason's bytes

Beyond R-QYJS7 (the relay's own doorway check): the supervisor bounds only the byte length of `AgentVerb::Notify`'s
reason. It does not clean the reason or judge its character length; the helm cleans it and refuses an empty reason or
one whose cleaned character length is too long (R-AW5H3).

enforced_by: test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_the_notify_reason

### R-9XYYK: Bare targets at the agent doorway and on REST

Beyond R-JTDPH (agents use full targets except their own exact bare `$FARHELM_SESSION_ID` on their requesting entry):
the helm's agent doorway accepts the exact asking session's bare ID on its requesting entry and points other bare or
malformed targets to `farhelm agent sessions`; REST requires a full ID, and its refusal says to reload Farhelm to
refresh session references.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::target_references_bind_the_entry_and_own_bare_equality_wins_first,
review

### R-6DFVM: Refusals printed to a terminal

The agent CLI escapes and caps a refusal before printing it, because the destination is a terminal rather than the
desktop app. So a shared operation's wording is the UI's (exception: R-1QASV), while the bytes may be escaped and the
tail cut. Template and launch-flag refusals use the command line's own words (R-64YSH).

enforced_by: test:crates/farhelm/tests/agent_cli.rs::a_refused_lifecycle_verb_is_escaped_and_bounded_on_stderr,
test:crates/farhelm/tests/spawn_cli.rs::a_refusal_is_printed_escaped

### R-716X2: The relay's bounds never relax the operation

enforced_by: review

### R-BE7NZ: Every spawn is a relayed create

Beyond R-96QQ9 (spawn requires `--cwd`, and its launch is `--inherit-agent` or `agent create`'s launch flags): every
spawn is an agent `create` placed on the asking session's own host and goes through the helm, so the user can be asked
first; there is no offline spawn.

enforced_by: review

### R-N7W3Q: An inherited launch is the session's stored one

Beyond R-89YGK (`--inherit-agent` reuses the asking session's stored launch, supplied by its own supervisor): the
supervisor fills in that session's exact stored launch (`SpawnPlacement::inherited_launch`), overwriting whatever the
CLI sent, before relaying it (for refusals before relay see R-MT5QX). The helm checks eligibility and applies
destination trust to the relayed launch without resolving templates and flags. It recomputes only the workspace-trust
arguments (R-89YGK, R-VP1QF) and keeps every other argument, the saved permission arguments included.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::an_inheriting_spawn_is_relayed_with_the_sessions_own_launch

### R-XBTEJ: Sessions create only through the relay

A session-authenticated `CreateSession` sent straight to the supervisor is refused outright (since protocol 41), so the
relay is the only way a session creates one.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::restricted_dispatch_refuses_an_off_list_message_and_any_create
