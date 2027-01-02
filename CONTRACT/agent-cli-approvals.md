+++
kind = "area"
scope = "Approval for acting agent verbs: per-host-connection decisions, same-host manage permission, card UI and Always allow, waits and refusals, YOLO guard on ask-before-YOLO hosts, wrapper prefix cards, host add/edit/remove always explicit, no cross-host bypass"
+++

# Agent CLI: approvals

This part is when an agent's `farhelm` command asks the user first, who decides, what the approval card shows and
offers, how long a request waits and what it is told, and the YOLO and wrapper-prefix rules that refuse or force a card.
The verbs themselves are in the agent-cli-core part, their launch flags in agent-cli-launch, and the limits on agents
inside a sandbox or container in agent-cli-environments.

## Summary

**Who is asked, and who decides**

- R-RS4TZ: Every acting verb of `farhelm spawn` and `farhelm agent` (list in detail) is carried out only after the user
  approves it in the GUI, even when an agent acts on its own session (exceptions in detail).
- R-1CJPZ: The read-only verbs (listings, `farhelm agent instructions`), `farhelm agent notify` and Farhelm's own
  in-session plumbing such as the identity hooks never ask.
- R-F92RS: Farhelm does not try to tell an agent from a person: whoever runs a command in a session asks as that
  session.
- R-TFNPP: The helm makes the approval decision by the host connection the request arrived on, never by what the request
  or its supervisor claims.
- R-M77NW: Requests from a host whose "Run farhelm commands from this host without asking" setting is on are not asked
  about for commands (exceptions in detail).
- R-1CB8C: Opening links has its own two permissions; neither grants command authority, and command authority grants
  neither.
- R-KA084: A compromised supervisor could carry out a spawn on its own host without asking, show a different launch than
  it starts, or ignore the YOLO rule; this is accepted.
- R-3C414: Waiting for approval holds nothing other operations wait on, except that the asking session's next change is
  refused while an earlier one waits.
- R-RNE2D: A link request takes no session-change lock: it neither blocks another session command nor waits for one.

**Authority across hosts**

- R-6QGPK: An agent's acting commands other than opening links, on whichever host they reach, run only with the user's
  approval or under the requesting host's "Run farhelm commands from this host without asking" setting (exceptions in
  detail).
- R-2AJ7R: Turning that setting on for a host grants its sessions exactly that authority over the fleet, including
  changing what later launches from templates run anywhere.
- R-EQS6E: A retried agent create is a new request and is asked about like one; the managed-checkout retry of R-CZKAR
  completes only that exact approved request, for the session on the host that asked.
- R-E5YEC: Manage sessions on this host without asking grants no cross-host or template authority and waives neither a
  direct Allow nor the YOLO checks.
- R-X4TWQ: Both agent command permissions are helm decisions, independent of what the requesting supervisor asserts.
- R-S1HJ8: None of the agent-authority rules waives the correctness of user-initiated GUI requests.
- R-M5KBT: An agent's host add, edit and remove always need the user's own Allow, never the connection's authority, and
  an approved edit changes only a host's alias, icon and color.
- R-BEJTJ: No way may be added for one host to cause execution on another that bypasses the user's approval or that
  host's setting.
- R-DBDD3: Card-less agent orchestration on another host needs an explicitly authorized launch policy; today's templates
  are not one.

**Manage sessions on this host**

- R-050NV: "Manage sessions on this host without asking" waives the card for create, spawn, clone, rename, stop,
  restart, replace and delete only when the target (and a clone's source) is on the requesting host; direct-Allow cards
  and the YOLO rule still apply (R-0HEFD, R-PSRNR).
- R-YB8NV: The same-host check compares host IDs the helm resolved, never display names or an owner the requesting
  supervisor claims.
- R-0HEFD: The same-host permission never covers other hosts, template writes and deletes, host changes, links, the
  dormant `prompt` verb, or actions that need their own Allow.
- R-PSRNR: The YOLO rule for create, clone, replace and spawn still applies under the same-host permission; plain
  restart is exempt from it, even of a YOLO session.
- R-BHNCX: The same-host permission needs a reachable helm to decide; it gives no supervisor-side or offline authority.
- R-4WE27: Host settings place "Manage sessions on this host without asking" between the YOLO and the commands switches,
  with help explaining the covered actions, which requests still ask and how the commands switch already covers those
  actions when on.
- R-532BN: The same-host and fleet-wide command switches always show and change their own stored values, even when the
  narrower one is redundant.
- R-M9ZA5: A qualifying session card adds "Always allow on <host> only", which grants only the same-host permission to
  the requesting install and approves that request.
- R-Q0PSB: The on-host button names the requesting host as peer text. Before the choice, the card explains that only
  eligible session actions there are covered, excluding other hosts and templates, and how to revoke access in that
  host's settings. Ineligible and direct-Allow cards omit the button.
- R-1G8HH: The helm refuses an on-host grant answer on an ineligible card without settling the card, and grants only to
  the install identity that asked.
- R-8W504: If storing the on-host grant fails, the request stays answerable; cards already waiting still need their own
  answers.
- R-CBXAC: An older UI ignores the on-host eligibility and keeps its buttons; an older helm rejects the on-host answer,
  never treating it as a fleet-wide grant.

**Where cards appear**

- R-PMH0P: While requests wait, one expanded card sits centered at the top of the main area, below an open session's
  tabs, clear of the sidebar and the terminal's prompt.
- R-8H1WV: The oldest request opens first and the others are headers below it, each naming its action, its target if it
  has one, the asking session and that session's host. Use quoted titles or, when absent, shortened bare IDs. Keep the
  end of an environment host's exact name visible and give the whole values and complete entry-prefixed IDs in the
  accessible name. A selected header stays expanded until its request is answered or expires. The card shows how many
  wait and the shortcut that focuses it.
- R-TV19V: Every card kind uses the same width and top anchor and one aligned list of labelled facts; labels may stack
  above values in a narrow pane.
- R-NXJE0: On a card, identifiers stay on one line and scroll sideways, URLs and permission flags wrap in full, and long
  texts get bounded scrollable boxes (list in detail). A box or a sideways-scrolling fact that doesn't fit says how much
  more there is.
- R-J2DEK: The request region takes at most about three quarters of the main pane and the space below its anchor; the
  card's header and answer bar stay visible (short-viewport exception in R-AVDHZ).
- R-ZGZWJ: Text boxes shrink to about two lines before the fact list scrolls. Every card reserves a line above the
  answers. It says about how many lines remain below the visible part of the card and stays blank when nothing is hidden
  or the region scrolls as a whole (R-AVDHZ). Stop cards pin the live tab count or its unavailability directly above the
  answers and say whether Stop will close all open tabs or refuse if any are open. When the region scrolls as a whole,
  each change in count, availability or freshness brings the summary into view once without moving focus. Other requests
  scroll in their own short list below the card, about three one-line headers tall. A late-answer notice stays above it.
  When an answer is refused, as much of the reason as fits comes into view on the card.
- R-ZT5HP: Deny sits apart at the right of the answer bar, and the buttons wrap in narrow panes without scrolling out of
  reach.
- R-AVDHZ: When session chrome leaves too little room, the region uses the whole viewport; when even that is too short,
  the region scrolls as a whole.
- R-WSGMQ: At ordinary sizes the rest of the app stays usable while cards wait (except that a direct agent's ask bar or
  form is treated as covered while a card waits, R-N40W8, R-YC4WY), and cards stay answerable over open dialogs and
  reachable from the keyboard with one shortcut (R-54J4H).
- R-6DGH0: The answer buttons pause for 700 ms whenever the waiting list or the expanded request changes, or the buttons
  move or change size on screen (not by scrolling of the region), and always ignore the second and later clicks of a
  double-click.

**What a card shows**

- R-FAE6X: A card names the requesting session and its host, the action, and its target. While the registry lists a
  requesting session's sandbox or container, the card gives both its environment label and its exact resource name or
  alias.
- R-PQBQ7: Launch, Restart and Replace cards use the agent's product name, including when a command declares the agent.
  If the request names a custom agent ID, show that ID and, while registered, the current display name as separate
  facts. A launch card shows target host, folder or previewed checkout, agent and its choices with its full start
  command and its full resume command or protocol-resume note (for a command launch, the full start and resume
  commands), and YOLO. Every approval for a launch naming a conversation (initial-prompt and wrapper approvals included)
  shows the full, labelled, escaped conversation ID, and a window unable to show it cannot approve (detail). Before
  checking a Codex (Farhelm) goal, authorize the command and any wrapper under the ordinary rules. The command card
  explains that the check runs that exact command and that only an inactive goal permits resume without another
  question. Even on plain Restart or with a command grant, an active or unknown goal needs a separate Allow/Deny card
  showing the goal state and warning that work and spending may start before the first message (R-D5TWK). Both questions
  share one deadline (R-DKHMF).
- R-Z7K9Q: A template write card shows the whole resulting template, command text included, and any ⚡ or number-key
  moves. A template delete card shows the template. Both name the agent as a launch card does (R-PQBQ7).
- R-V4DS0: Text an agent controls is shown as labelled data, never so it could pass for Farhelm's own wording; link
  cards show the entire URL as data.
- R-XERM0: Asking, target and clone-source session IDs stay distinct from titles and host names.
- R-3PVQA: The From line shows the host, a quoted ellipsized title and the shortened bare ID; hover and the accessible
  name carry the complete entry-prefixed ID, spelled distinctly, and Copy ID copies the full raw reference (detail).
  Keep the end of an environment's exact name visible and give the whole host on hover and in its accessible name.
- R-AWCHE: Launch, restart and Replace cards show one Permissions row using the session list's classification; shell
  launch and Replace cards name the shell and have no such row.
- R-BT402: The Permissions row shows a warning YOLO chip, the vendor's guarded mode name, Approve, Smart approve, Chat,
  or Unknown for a launch predating classification.
- R-6FZ3Q: A command launch's Asserted YOLO or Asserted not YOLO is shown as the agent's unchecked claim, never as
  Farhelm's verdict.
- R-HMFAM: Workspace trust has its own Trusted workspace or Not trusted chip. For Codex (Farhelm) without an override
  the chip says Codex decides. Explain trust and the consequences of letting Codex decide on launch, Restart and Replace
  cards. On Claude (Farhelm) launch, Restart and Replace cards, show the pinned folder, name the required current Claude
  Code folder trust switch and warn that project hooks, commands and servers can run without asking. On a Grok Build
  launch, Restart or Replace card, show trusted workspace for Farhelm's trust or for a Custom `--trust` or
  `--trust-folder` option before a bare `--` (R-NGR7Y). Explain that Grok keeps the trust outside Farhelm. When only the
  Custom flag grants it, name the flags as the source. When a trusted Restart keeps a saved Custom `--cwd`, say that the
  trust goes to that folder.
- R-KFTC9: Permission flags stay a separate, fully wrapped fact; prompt cards use the permission chip.
- R-2SP52: Template cards show the permission field when present (a reset resolved to the agent's default when the
  template names an agent), keep explicit mode names, mark a mode the named agent does not offer, and keep YOLO
  assertions.

**Answers**

- R-KWAT6: A card offers Allow, Always allow from the requesting host, and Deny, or Open and Dismiss for a preapproved
  web link (exceptions in detail).
- R-J5RH7: Before Always allow, the card explains the scope (eligible session actions across hosts and template changes,
  subject to confinement, or just the link category) and how to revoke it in the requesting host's settings. Always
  allow turns the setting on, then approves only that request. If the setting fails, nothing is approved and the card
  stays.

**Waits and refusals**

- R-6AHKM: With no Farhelm window holding the helm's seat, a request that needs approval is refused at once, telling the
  user to open Farhelm and retry.
- R-DKHMF: A request waits at most nine minutes for an answer, then is refused as not answered and its card disappears.
- R-23SV0: Declined, not answered and no GUI are distinct stderr messages with a nonzero exit, and nothing is carried
  out after any of them.
- R-M5C5G: While it waits, the CLI says once on stderr, after a couple of seconds, that it is waiting for the user to
  approve in Farhelm. For a request that creates, or may create, a new sandbox or container, the line adds that Farhelm
  waits up to 30 more minutes for it after approval, that an approved build continues if the command stops, and to check
  `farhelm agent sessions` once it is built (or before retrying).
- R-S3KVR: Deleting a session first denies the approval requests it has waiting.
- R-YB868: An approval holds only for the host connection the request arrived on; a request whose host was replaced or
  re-identified while it waited is refused.
- R-HFCDH: An approval that arrives after the asking CLI was killed still carries out exactly what the card showed.
- R-EAHTC: A host's sessions can keep only a few cards waiting; a host that keeps asking is handled by denying its cards
  or removing it (accepted nuisance).

**Retries**

- R-CZKAR: While its session exists, an approved managed-checkout create's keyed retry returns or finishes that
  attempt's session, or answers with the recorded failure when that create failed and kept its session, without another
  card; a request never approved asks as usual.
- R-MPB3Y: Other retries are new requests under the ordinary approval rules (R-RS4TZ); approving one that carries the
  first key while its session exists returns that session, or the recorded failure when that create failed and kept its
  session, instead of creating another.
- R-SGV7M: After Delete of the created session, every keyed retry is a fresh request under the ordinary approval rules.
- R-HNG9K: A completed managed-checkout attempt returns its recorded result without another card.

**The YOLO rule**

- R-8C1PK: On a host that asks before YOLO launches, the helm refuses without asking an agent's create, clone, replace
  or spawn whose launch is YOLO or is any command launch.
- R-KMZV5: The YOLO rule is applied again when the user approves, judging the host's setting as it is then.
- R-KWDGS: The YOLO refusal names the host and says why the launch was refused. It suggests a safer launch first where
  one exists, then says that turning on "Start YOLO sessions without asking" for the whole host lets agents start this
  launch unchanged (exception in detail). For an agent's Replace it instead says that the old session is unchanged and
  tells the agent to ask the user to choose between that setting and a non-YOLO mode, never to pick the weaker one
  itself (a copy that isn't YOLO is in detail).
- R-8TVE4: Plain restart, non-YOLO agent launches (as R-6HYAQ counts them) and Bash or Zsh launches pass the YOLO rule
  and get the ordinary card unless a command permission waives it; an agent-chosen wrapper prefix can still need its own
  Allow (R-H87KX). Resuming an active or unknown Codex (Farhelm) goal always needs one (R-PQBQ7).
- R-6HYAQ: On a host that asks before YOLO launches, a structured agent launch counts as non-YOLO only when its command
  lines are exactly what this version composes for its choices; otherwise it is refused like a command launch.
- R-HB607: Agents have no YOLO override: the CLI refuses any `--confirm-yolo`, and the helm ignores one in any request
  from a session.

**Wrapper prefixes**

- R-A6DQV: A wrapper prefix from a named template is part of the composed agent command and counts as user-configured.
- R-H87KX: On a host that asks before YOLO launches, a wrapper prefix the agent chose needs its own Allow or Deny card
  (no Always allow), even when that host's commands run without asking. This covers prefixes the agent supplies in its
  own flags or inherits from a source session through clone, replace or `--inherit-agent`. The card shows the complete
  command and labels the prefix as the agent's.
- R-YT3VF: A prefix Allow satisfies the later guard checks for that launch; YOLO and command launches stay refused on
  that host.
- R-3G11V: A host allowed to start YOLO sessions without asking has no prefix approval gate.
- R-XBBYS: An agent's template write that leaves a wrapper prefix in the template always shows an Allow or Deny card,
  even on a host that runs commands without asking.
- R-811C1: A keyed managed-checkout retry rechecks the retained command and checkout, and an agent prefix without an
  Allow on a host that now asks before YOLO gets a card first.
- R-6EGPM: A prior prefix Allow for an attempt stays valid across further interrupted retries; a launch accepted while
  the host allowed YOLO without asking has none to reuse.

## Rules

### R-RS4TZ: Acting verbs ask first

The command permissions below never waive the goal question on a Codex (Farhelm) restart, create or spawn (R-D5TWK).

The acting verbs are `farhelm spawn` in every form, `farhelm agent create` (including `--recipe` new-environment
launches, R-4DZPF), `clone`, `rename`, `stop`, `restart`, `replace`, `delete`, `prompt` and `open-url`, the template
writes, and `farhelm agent host add`, `edit` and `remove` (R-P0GA9, R-M5KBT). Each goes through the helm and waits for
the user's approval.

Exceptions:

- a host whose "Run farhelm commands from this host without asking" setting is on is not asked about for commands
  (R-M77NW);
- "Manage sessions on this host without asking" waives same-host session actions (R-050NV);
- an approved managed-checkout create's keyed retry completes or returns its recorded result without asking again while
  its session exists (R-EQS6E, R-CZKAR, R-HNG9K);
- with the matching link permission on, a link opens without a card (R-CQK03); link and command permissions stay
  separate (R-1CB8C);
- `prompt` is refused without asking while it is turned off (R-JWP00).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_agent_create_waits_for_approval_and_a_denial_sends_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::a_stop_waits_for_approval_and_an_unknown_target_gets_no_card,
test:crates/farhelm/tests/e2e/agent_relay.rs::an_acting_verb_waits_for_the_users_answer_past_the_ordinary_budget, review

### R-1CJPZ: What never asks

The read-only verbs are the hosts, sessions, agents and templates listings and `farhelm agent instructions`.
`farhelm agent notify` only tells the user something. Farhelm's own plumbing that runs in a session, such as the hooks
that report a conversation's identity, is not an agent verb.

enforced_by: test:crates/farhelm-proto/src/lib.rs::notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags,
test:crates/farhelm-proto/src/lib.rs::agent_discovery_relays_choices_without_commands_or_approval, review

### R-F92RS: An agent and a person ask alike

Farhelm cannot tell an agent from a person typing in a session's shell.

enforced_by: review

### R-TFNPP: The helm decides, by connection

Why: the requesting host and its supervisor are not trusted to decide.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::a_card_goes_with_its_connection_and_grants_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::a_superseded_connection_is_refused,
test:crates/farhelm/tests/e2e/agent_relay.rs::a_peer_may_not_ask_as_another_session

### R-M77NW: The run-commands-without-asking setting

The setting is per host, in that host's settings. Actions that require their own direct Allow still ask: host changes
(R-M5KBT), agent-supplied wrapper prefixes and template writes that keep one (R-H87KX, R-XBBYS), resuming an active or
unknown goal (R-D5TWK), and new environments (the agent-cli-environments part).

enforced_by: test:crates/farhelm-helm/src/approvals.rs::a_host_set_to_run_commands_without_asking_is_not_asked,
test:crates/farhelm-helm/src/approvals.rs::goal_cards_cannot_be_waived_by_either_command_permission

### R-1CB8C: Link permissions and command authority are separate

enforced_by: test:crates/farhelm-helm/src/approvals.rs::browser_native_opening_uses_only_the_matching_host_permission,
test:crates/farhelm-helm/src/approvals.rs::browser_web_cards_keep_category_grants_independent_and_wait_for_a_click,
review

### R-KA084: A compromised supervisor and spawn

Spawn is the one action the requesting host's own supervisor carries out, and the launch `--inherit-agent` reuses comes
from that supervisor.

Accepted gap: a compromised supervisor could carry out a spawn without asking, show a different launch on the card than
the one it starts, or ignore the YOLO rule.

Why: spawn acts only on its own host, which the threat model already trusts.

enforced_by: review

### R-3C414: What waiting holds

enforced_by: review

### R-RNE2D: Link requests take no session-change lock

An open-url request is non-mutating but may wait for the user: neither the supervisor's delete fence nor the helm's
per-session change lock is held while its card waits.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::browser_link_cli_waits_without_fencing_and_reports_each_answer

### R-6QGPK: Acting across hosts needs the user

Creating, cloning, renaming, stopping, restarting, replacing and deleting sessions across hosts, sending prompts to
running agents, and writing and deleting the templates any host may launch from are authorized by the user, not by the
request.

Exceptions: "Manage sessions on this host without asking" waives the card for same-host session actions (R-050NV); an
approved managed-checkout create's keyed retry completes without asking again (R-EQS6E); and actions that need their own
Allow ask even under the fleet-wide setting (R-M77NW).

Why: that is what keeps a session on one host from gaining execution on another through Farhelm.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::initial_prompt_create_cards_show_and_dispatch_the_same_message,
test:crates/farhelm-helm/src/agent_requests.rs::an_agent_create_waits_for_approval_and_a_denial_sends_nothing, review

### R-2AJ7R: What the fleet-wide setting grants

The user who turns "Run farhelm commands from this host without asking" on for a host grants that host's sessions
exactly that authority over the fleet.

enforced_by: review

### R-EQS6E: A retried create is a new request

How long agent-originated retry records are kept is therefore not a security question. The one exception is R-CZKAR's: a
create into a managed checkout whose created session still exists, retried with the same idempotency key, returns or
finishes the attempt the user already approved, without asking again. That replay can only complete that exact approved
request, and only for the session, on the host, that asked. Delete removes that approval's retry record, so reusing the
key afterwards needs the approval any new request needs (R-SGV7M).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::managed_checkout_recovery_cannot_borrow_another_hosts_approval,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::keyed_agent_create_and_clone_need_fresh_approval_after_delete

### R-E5YEC: The limits of the same-host permission

Beyond R-050NV (what the permission waives, for same-host targets): both the target and a clone's source must belong to
the requesting host. The permission grants no cross-host or template authority and waives neither a direct Allow nor the
launch YOLO checks.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::own_session_permission_requires_both_scope_and_grant,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_keeps_template_and_host_changes_carded,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_cannot_approve_an_agent_supplied_wrapper

### R-X4TWQ: Both permissions are the helm's

The permissions are "Run farhelm commands from this host without asking" and "Manage sessions on this host without
asking".

enforced_by: review

### R-S1HJ8: User requests stay correct

enforced_by: review

### R-M5KBT: Host changes always need the user's Allow

The "Run farhelm commands from this host without asking" setting never covers changes to the hosts themselves. An
agent's `farhelm agent host add`, `host edit` or `host remove` always needs the user's own Allow on its card (R-P0GA9
states the cards), never the connection's authority: neither the requesting host's setting nor an Always allow answer
covers it, so turning the setting on for a host does not let its sessions add, rename, restyle or remove any host. Even
an approved edit reaches only a host's alias, icon and color, never its permissions or destination.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_cards_refuse_always_allow_and_a_denial_changes_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::host_edit_always_asks_and_writes_only_the_cards_fields,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_keeps_template_and_host_changes_carded

### R-BEJTJ: No new path around the user

This holds whether the new path is by analogy with the existing agent commands or otherwise.

enforced_by: review

### R-DBDD3: Card-less orchestration needs a policy

Future agent-driven orchestration, such as setting up several sessions on another host without a card for each, is
wanted, with an explicitly authorized launch policy. Trusted templates are a possible design, not a security property
established for the current template catalog.

enforced_by: review

### R-050NV: The same-host permission

"Manage sessions on this host without asking" is a narrower, independent permission on the requesting host. Create
counts with or without an initial prompt. Clone also requires its source session to be on that host. Even on this host,
a named start or Restart can need its own Allow for a goal (R-PQBQ7).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_covers_each_resolved_session_verb,
test:crates/farhelm-helm/src/approvals.rs::own_session_permission_requires_both_scope_and_grant

### R-YB8NV: Same host means the same resolved ID

enforced_by: test:crates/farhelm-helm/src/approvals.rs::own_session_permission_requires_both_scope_and_grant, review

### R-0HEFD: What the same-host permission never covers

An active or unknown goal makes the request ineligible for this grant, even if every session named is on this host.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_keeps_template_and_host_changes_carded,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_does_not_authorize_agent_prompts,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_cannot_approve_an_agent_supplied_wrapper

### R-PSRNR: The YOLO rule under the same-host permission

The launch-only YOLO guard stays separate from the same-host permission, and a plain restart does not acquire a YOLO
check.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_preserves_yolo_refusals_and_plain_restart

### R-BHNCX: No offline authority

enforced_by: review

### R-4WE27: The switch in host settings

The host settings Permissions section places **Manage sessions on this host without asking** between **Start YOLO
sessions without asking** and **Run farhelm commands without asking**. Its help explains the covered session actions,
the requests that still ask, and that the fleet-wide permission already covers these actions.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::each_permissions_help_follows_its_switch, review

### R-532BN: Each switch shows its own value

The switches are Manage sessions on this host without asking and Run farhelm commands without asking.

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::own_session_permission_route_is_independent_and_requires_an_explicit_value,
review

### R-M9ZA5: The on-host Always allow

A qualifying session card offers Allow, **Always allow on <host> only**, **Always allow from <host>**, and Deny.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::own_host_answer_grants_only_local_session_authority,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::session_cards_offer_the_own_host_grant_only_when_eligible

### R-Q0PSB: The on-host button's wording and presence

The button sits beside the fleet-wide Always allow and names the requesting host as the From line does (R-FAE6X),
escaped, as peer text. The explanation distinguishes this permission from the broader one even when a request would
qualify for either.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::session_cards_offer_the_own_host_grant_only_when_eligible,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_long_host_stays_whole_inside_both_always_allow_buttons_in_a_narrow_pane,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::the_card_paints_its_badge_heading_count_from_line_facts_and_answers

### R-1G8HH: Ineligible on-host answers

The helm checks the requesting install's identity under the same host write lock as the fleet-wide grant (R-KVKSP).

enforced_by: test:crates/farhelm-helm/src/approvals.rs::own_host_answers_leave_ineligible_cards_pending,
test:crates/farhelm-helm/src/approvals.rs::own_host_answer_refuses_a_replaced_install_without_spending_the_card

### R-8W504: A failed on-host grant

enforced_by: review

### R-CBXAC: The on-host answer across versions

The on-host answer is a distinct variant, so an older helm rejects it rather than interpreting it as a fleet-wide grant.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::own_host_answer_is_distinct_and_rejected_by_older_helms,
test:crates/farhelm-proto/src/approvals.rs::own_host_card_metadata_is_optional_and_compatible

### R-PMH0P: Where the card sits

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_region_is_centered_below_the_terminal_area_and_capped,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::with_a_session_open_the_region_starts_below_its_tabs

### R-8H1WV: Which request is expanded

Selecting a header expands that request instead; after the selected request is answered or expires, the oldest remaining
request opens. Requests from other hosts are among the headers. Each waiting header shows the action, a short labelled
target when the action has one, the asking session and its host. A session is named by its quoted title or, without one,
by its shortened bare ID. The row may cut long values, keeping the end of an environment host's exact name visible. The
header's accessible name carries them whole, including any complete entry-prefixed ID (R-9KBGZ). All of these values are
labelled data (R-V4DS0). The shortcut is shown beside the waiting count, in this platform's form.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::waiting_targets_distinguish_every_kind_of_request,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::waiting_headers_distinguish_requesters_targets_and_sites,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::untitled_waiting_sessions_draw_short_ids_and_speak_full_references,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::waiting_headers_keep_the_end_of_each_environment_name_visible,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::the_oldest_request_opens_until_the_user_chooses_another_while_it_waits,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_open_card_shows_the_approval_shortcut,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_oldest_opens_and_a_chosen_header_stays_until_its_request_ends,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::the_card_paints_its_badge_heading_count_from_line_facts_and_answers

### R-TV19V: One card shape

The facts are one aligned list instead of narrow columns.

enforced_by: test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::a_narrow_card_stacks_labels_above_values,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::every_kind_keeps_its_heading_and_answers_inside_the_region_at_the_old_pane_widths

### R-NXJE0: How card values lay out

Paths, repository names, SSH destinations, session IDs and conversation IDs stay on one line and scroll sideways within
their own values. URLs and permission flags wrap in full. Commands, prompts, resume commands and wrapper text each get a
bounded, keyboard-scrollable box that keeps all of their text.

A box with lines below its visible part says how many ("N more lines", wrapped rows counted), and a fact whose value
runs past its right edge says how many more characters. The From line isn't a fact and has no marker (R-3PVQA). The
marker counts down as the user scrolls and is gone at the end. It never moves the card's answers. Why: an approval
certifies that the user agrees to what they are looking at, so text out of view must not go unsaid.

enforced_by: test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::facts_keep_their_layout_contracts,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::named_launch_cards_show_the_full_conversation_with_prompt_and_wrapper,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_box_says_how_many_lines_are_out_of_view,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_sideways_value_says_how_many_characters_are_out_of_view,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::long_boxes_give_way_before_the_body_scrolls_and_then_the_answers_stay

### R-J2DEK: The region's size cap

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_region_is_centered_below_the_terminal_area_and_capped,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::long_boxes_give_way_before_the_body_scrolls_and_then_the_answers_stay

### R-ZGZWJ: What gives way inside the cap

Except in a viewport too short for them (R-AVDHZ), the card's header and answer bar are pinned, apart from the fact list
and its individually scrollable long-text boxes.

The line that says how much more there is is pinned with the answers. Every card keeps its height, blank when nothing is
hidden, so it never moves the answers or the region. When the region scrolls as a whole (R-AVDHZ) it is blank too: the
answers then come after all of the card's text.

A Stop card pins a compact live summary between that line and the answer bar. Even after scrolling down to read the
Always allow notes, the user can see whether Stop will close all open terminal tabs or refuse if any tab is open
(R-1K60C). The summary counts toward the pinned height (R-AVDHZ, R-83KZX). When the region scrolls as a whole, the
summary stays directly above the answers. Each change in the tab count, its availability or its freshness brings the
summary into view once without moving focus. The user can then scroll away. Resizing the window or a change in session
status alone doesn't bring it back.

The reason for a refused answer ends the card's text, directly above the parts pinned with the answers. The card scrolls
to it once, when it appears. After that the user can scroll away. When the pinned parts leave the text almost no room,
little or none of the reason fits, and the line above the answers says that there is more. When the region scrolls as a
whole (R-AVDHZ), the refusal itself causes no scrolling. The reason still ends the card's text.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::long_boxes_give_way_before_the_body_scrolls_and_then_the_answers_stay,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::scroll_keys_reach_the_stop_grants_from_copy_id,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_with_more_below_says_so_directly_above_its_answers,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_scrolled_stop_card_shows_an_opened_tab_before_allow_rearms,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_tiny_stop_card_reveals_each_new_tab_reading_once,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_wrapped_stop_summary_reveals_when_the_region_starts_scrolling,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_narrow_stop_card_wraps_the_summary_and_rearms_allow,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_line_above_the_answers_never_moves_the_region_back_and_forth,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_long_queue_scrolls_in_its_own_list_below_the_card_and_the_notice,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_late_notice_shows_in_the_region_until_dismissed,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_refusal_comes_into_view_once,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_later_refusal_on_the_same_card_comes_into_view_too,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_refusal_shows_beside_the_answers_where_the_region_scrolls_as_a_whole

### R-ZT5HP: The answer bar

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::every_kind_keeps_its_heading_and_answers_inside_the_region_at_the_old_pane_widths,
review

### R-AVDHZ: When the pane is too short

Too little room means less than the pinned header, the line above the answers (R-ZGZWJ), the tab summary on Stop cards
and the answer bar need. The region may then cover the session chrome. If the viewport itself is shorter than those
pinned parts, the region scrolls as a whole so every control stays reachable.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_short_pane_gives_the_region_the_window_and_a_tiny_one_scrolls_it,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_short_window_gives_the_region_the_whole_window_without_waiting,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::scroll_keys_reach_the_stop_grants_from_copy_id,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_window_too_short_for_the_line_above_the_answers_scrolls_as_a_whole,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::in_a_tiny_window_the_wheel_scrolls_the_region_to_deny_and_deny_answers

### R-WSGMQ: The app stays usable

While a request waits, the approval-card shortcut moves the keyboard to the open card from anywhere in the window,
without closing a dialog or losing a draft, and Escape goes back without answering. R-54J4H and R-P1QYF have the
exceptions.

While any approval card waits, a direct agent's permission ask bar is treated as covered and accepts no answers until
all waiting cards clear, even when the card does not overlap the bar (R-N40W8). A form the agent asks the user to fill
in (R-YC4WY) is covered the same way: it takes no Submit, Decline or Cancel question and doesn't open by itself until
then. Filling in one that is already in use still works.

enforced_by: test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_is_answerable_over_an_open_dialog,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::approval_shortcut_from_dialog,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_arriving_request_takes_no_focus_and_enter_answers_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_guard_starts_over_when_an_approval_card_goes,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_cover_restarts_the_forms_guard

### R-6DGH0: The answer pause

Why: so a click already aimed at the previous request, or at a button that has since moved, cannot give another answer,
and so the second click of a slow double-click (which can outlast 700 ms under accessibility settings) never answers a
card that appeared under the pointer.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/answers_tests.rs::the_answer_bar_pauses_after_every_change_and_only_the_newest_pause_arms_it,
test:crates/gui/farhelm-gui/src/approvals/answers_tests.rs::a_press_during_the_pause_sends_nothing,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_answers_pause_after_the_list_changes,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_double_click_never_answers_an_approval_card,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_answers_pause_when_the_card_moves,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_moved_approval_needs_a_fresh_press_after_the_pause,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_answers_stay_armed_while_they_stand_still,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::in_a_tiny_window_the_wheel_scrolls_the_region_to_deny_and_deny_answers,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::scrolling_the_region_by_part_of_a_pixel_starts_no_pause,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_taller_window_pauses_the_answers_of_a_scrolled_region

### R-FAE6X: What every card names

While the host registry lists it, a session-owned sandbox or container that asks reads `<recipe> sandbox (<exact>)` or
`<recipe> container on <host> (<exact>)`. The exact name is the one the request carries, the alias the environment had
when it asked or else its resource name (R-3YMM2). This covers the From line, the waiting header, the loopback note, and
the Always allow buttons and their help. Fact rows keep the exact name or alias alone. Two environments can share a
recipe.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::the_from_line_keeps_the_end_of_each_sandbox_name_visible,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::the_from_tooltips_keep_the_end_of_escaped_aliases_and_ids,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::waiting_headers_keep_the_end_of_each_environment_name_visible,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::environment_requests_keep_their_exact_name_and_target_facts,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::environment_names_reach_grants_help_and_loopback_warnings,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::the_card_paints_its_badge_heading_count_from_line_facts_and_answers,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::every_kind_shows_exactly_the_old_cards_content

### R-PQBQ7: The launch card

Checking a Codex (Farhelm) goal runs a command on the destination host. Apply the ordinary command and wrapper approval
rules before the check (R-8TVE4, R-BEJTJ). The command card explains that the shown launch checks the goal and can
proceed without another question only if the goal is inactive. Both questions share the request's time limit (R-DKHMF).

An agent request to resume a Codex (Farhelm) conversation with an active or unknown goal, even a plain Restart, needs a
dedicated card with Allow and Deny only. Show the host, full escaped conversation ID, goal state and warning in R-D5TWK.
Keep all ordinary launch disclosures, including any initial prompt and agent-supplied wrapper prefix. A window that
cannot show this kind of card cannot approve the request.

For a managed checkout the folder is the exact previewed directory and the source-qualified repository.

An agent's card shows the agent and its choices (model, effort, custom agent, permission flags) with the full start
command. It also shows the full resume command, or `none` when there is none. For an agent that resumes over its
protocol, it says instead that Restart runs the start command and resumes the conversation. A command launch's card
shows the full start command and the full resume command (or `none`). A shell launch's card shows the shell and its
command (R-AWCHE).

Launch, Restart and Replace cards name the agent by its product name, such as `Antigravity (Farhelm)`, including when a
command declares the agent. When the request names a custom agent ID, show the current display name and the ID as
separate facts because the name can change or be shared. When the registration is gone, the ID stands alone.

Why: a later plain Restart normally runs what this card shows (the resume command, or the start command for an agent
that resumes over its protocol) without another YOLO check, because the user approved it here.

Every approval for a launch naming a conversation, including one with an initial prompt or an agent-supplied wrapper
prefix, shows the full, labelled, escaped conversation ID. A window unable to show that target cannot approve the launch
(R-Q6W9B). The conversation ID gets its own label even when it also appears in the command. For Antigravity (Farhelm)
and Codex (Farhelm), the command is the same for a fresh start and a named start (R-JE2Q9, R-93YG7). The ID tells you
which conversation will receive the first message, if any (R-2Q33Z).

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_command_launch_card_shows_both_commands_and_its_claim,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::an_agent_launch_names_its_permission_in_one_line,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::launch_cards_name_agents_by_product,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::custom_launch_and_restart_cards_keep_the_registration_id,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::custom_agent_names_are_escaped_and_ids_use_identity_spelling,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::every_kind_shows_exactly_the_old_cards_content,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::launch_chips_follow_the_session_lists_shield_for_every_mode,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::direct_agent_cards_show_the_start_command_and_explain_protocol_resume,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::an_agent_wrapper_card_names_the_agents_prefix,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::named_launch_cards_show_the_full_conversation_with_prompt_and_wrapper,
test:crates/farhelm-helm/src/agent_requests.rs::named_launch_cards_show_and_dispatch_the_same_conversation,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::resuming_a_goal_warns_before_the_commands_and_only_offers_direct_allow,
test:crates/farhelm-helm/src/agent_requests.rs::named_spawn_approval_keeps_the_inspected_goal,
test:crates/farhelm-helm/src/agent_requests.rs::template_base_checkout_names_are_previewed_before_approval_and_replayed,
review

### R-Z7K9Q: Template write and delete cards

The write card includes the command and resume command text that the templates listing withholds from agents. When the
write changes ⚡ or a number key, the card shows each assignment or removal and names the template a moved mark or key
leaves. The card names the template's agent and custom agent as a launch card does (R-PQBQ7).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_template_write_card_shows_the_whole_template,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_template_card_names_the_custom_agent_registration,
test:crates/farhelm-helm/src/agent_requests.rs::a_shortcut_card_shows_moves_and_refuses_stale_bindings,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_template_card_shows_every_field_it_sets,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_shortcut_card_shows_every_move

### R-V4DS0: Agent text is data

Agent-controlled text includes session titles, folders and command lines.

enforced_by: test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::host_names_on_the_card_are_escaped_host_text,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_link_card_names_the_site_it_opens, review

### R-XERM0: Session IDs stay distinct

enforced_by: test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::session_references_stay_raw_copyable_identities

### R-3PVQA: The From line

The compact From line shows the host as in R-FAE6X, isolated and whole on hover and in its accessible name. It keeps the
end of an environment's exact name visible. It shows the session title, quoted and ellipsized, with its text on hover
(cut at eight lines; whole in the accessible name); and the start and end of the requester's bare ID, never splitting an
escape spelling. Its hover and accessible name carry the complete entry-prefixed ID, with spaces, formatting characters
and literal escape notation spelled distinctly. Copy ID copies that full raw reference.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::the_from_line_keeps_the_end_of_each_sandbox_name_visible,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::the_from_line_keeps_its_parts_apart_and_the_full_reference_raw,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::copy_id_copies_the_raw_full_reference,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::a_requester_title_is_cut_to_one_line_in_a_narrow_card_with_the_whole_title_on_hover

### R-AWCHE: The Permissions row

Shell launch and Replace cards name the shell and show the command.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_shell_launch_card_names_the_shell_and_its_full_command,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::launch_chips_follow_the_session_lists_shield_for_every_mode

### R-BT402: Permission chips

The YOLO chip covers Custom launches set to YOLO.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::launch_chips_follow_the_session_lists_shield_for_every_mode

### R-6FZ3Q: A command launch's claim

enforced_by: test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::permission_chips_say_what_farhelm_did_not_check,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_command_launch_card_shows_both_commands_and_its_claim

### R-HMFAM: Workspace trust on cards

For Claude (Farhelm), these cards show the pinned folder (the bound session folder on Restart, the old session's
recorded folder on Replace), name the Claude Code folder trust setting, say it is required even on Restart and warn that
project hooks, commands and servers can run without asking. No sandbox or container qualifies.

For other agents a trusted launch or Replace card names the agent's Settings switch and automatic trust in a session's
own sandbox or container. A trusted Restart card says the choice was saved with the session's launch. All say repository
hooks, settings and commands can run without asking. A trusted Grok card adds that Grok keeps trusting the folder, or
its whole git repository, after the session ends and outside Farhelm (R-NGR7Y).

A literal `--trust` or `--trust-folder` in the Custom permission flags of a Grok Build launch, before any bare `--`,
trusts the folder for good with the switch off too. Launch, Restart and Replace cards then show the same chip and the
same explanation, but say that the trust comes from the launch's own flags and not from Settings.

A Grok session saved with its own `--cwd` (R-QTED7) keeps it on Restart. With trust from either source, Grok trusts that
folder, and the Restart card says that the trust goes to the folder given by `--cwd` in the flags it shows, which may
not be the session's. Farhelm doesn't resolve a relative one.

Both Codex agents use the Codex switch. On hosts that follow Settings, off means Farhelm supplies no trust override. On
a Codex (Farhelm) launch, Restart or Replace with no override, show **Codex decides** and explain that Codex can save
trust before the first message and affect later sessions (R-ZED3J).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::claude_restart_needs_the_bound_folder_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::claude_restart_checks_policy_before_and_after_approval,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::launch_and_restart_cards_explain_stored_workspace_trust,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::cards_explain_the_users_own_lasting_trust_flag,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_restart_card_says_when_saved_flags_name_the_trusted_folder,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::codex_direct_warns_before_starting_without_a_trust_override

### R-KFTC9: Permission flags and prompt cards

enforced_by: test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::an_agent_launch_names_its_permission_in_one_line,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_prompt_card_shows_the_message_the_targets_shield_and_its_caveats

### R-2SP52: Permissions on template cards

The permission field is shown when present, and a reset resolves to the agent's default when the template names an
agent. An explicit command YOLO assertion stays on the card.

enforced_by: test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_template_card_shows_every_field_it_sets,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_shell_template_card_names_its_incompatible_stored_permissions,
review

### R-KWAT6: The answers a card offers

Exceptions:

- direct-Allow cards (agent wrapper prefixes, template writes that keep a prefix, host add, edit and remove, environment
  launches, resuming an active or unknown goal) offer no Always allow (R-H87KX, R-XBBYS, R-M5KBT, R-PQBQ7 and the
  agent-cli-environments part);
- qualifying same-host session cards also offer Always allow on <host> only (R-M9ZA5).

For a remote session's loopback link with a nonzero effective port requiring approval, Linux offers Open and Deny
(R-HEH9R). The Mac offers Tunnel and open first, then Open and Deny (R-34JY5).

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::link_cards_offer_the_answers_their_kind_and_platform_allow,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::host_cards_offer_allow_or_deny_only_and_say_why,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_template_write_leaving_a_prefix_offers_allow_or_deny_only

### R-J5RH7: Always allow

The scope is the permission the user would leave on for agents on the requesting host, even when the current request
concerns a single session. A sandbox or container session confined to its own host stays confined (R-JGA9J). For links,
explain only the category the user would allow (R-SFYZQ).

When turning the setting on fails, the card stays up with the reason. Other cards already waiting from that host stay
until they are answered.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::always_allow_turns_the_host_setting_on_and_approves,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::the_card_paints_its_badge_heading_count_from_line_facts_and_answers,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::link_cards_offer_the_answers_their_kind_and_platform_allow,
review

### R-6AHKM: No window, no wait

No window is open to show the card when no UI holds the helm's seat. The message says there is no Farhelm window to ask
in, and to open Farhelm and retry.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::with_no_gui_a_request_is_refused_at_once

### R-DKHMF: Nine minutes

Why: nine rather than ten, so an agent whose shell commands are cut off at ten minutes, as Claude Code's are, still sees
the answer.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::an_unanswered_request_expires_and_its_card_goes

### R-23SV0: How a refusal reaches the agent

enforced_by: test:crates/farhelm-helm/src/approvals.rs::a_denied_card_refuses_the_request,
test:crates/farhelm/tests/spawn_cli.rs::supervisor_error_replies_exit_nonzero_with_empty_stdout, review

### R-M5C5G: The CLI says it is waiting

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::a_slow_answer_prints_one_waiting_line_on_stderr,
test:crates/farhelm/src/agent_client.rs::approval_notice_depends_on_possible_environment_build

### R-S3KVR: Delete denies the session's requests

enforced_by: test:crates/farhelm-helm/src/approvals.rs::deleting_a_session_over_rest_denies_its_cards_first,
test:crates/farhelm-helm/src/approvals.rs::a_delete_in_flight_denies_and_refuses_the_sessions_requests

### R-YB868: An approval is bound to its connection

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_withdrawn_connection_never_delivers_its_parked_answer,
test:crates/farhelm-helm/src/agent_requests.rs::agent_create_keeps_the_approved_connection_through_dispatch,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_refuses_a_target_reconnected_while_approval_waited,
test:crates/farhelm-helm/src/agent_requests.rs::an_approved_create_is_refused_when_its_asking_host_goes_away

### R-HFCDH: A killed CLI does not cancel its approval

enforced_by: review

### R-EAHTC: A few cards per host

A misbehaving host that keeps asking is answered by denying its cards or removing the host.

Accepted gap: that nuisance is accepted.

Coverage: the test pins the per-connection answer cap; handling a host that keeps asking (denying its cards, removing
the host) is review.

enforced_by: test:crates/farhelm-helm/src/client.rs::concurrent_agent_answers_are_capped_per_connection, review

### R-CZKAR: An approved checkout retry

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_kept_checkout_session_replays_its_failure_and_deletes_with_its_checkout,
test:crates/farhelm-helm/src/agent_requests.rs::managed_checkout_recovery_cannot_borrow_another_hosts_approval,
test:crates/farhelm-helm/src/agent_requests.rs::template_base_checkout_names_are_previewed_before_approval_and_replayed,
review

### R-MPB3Y: Other retries follow ordinary approval rules

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm/tests/e2e/create_idempotency.rs::a_retried_create_returns_the_same_session_across_a_supervisor_restart,
review

### R-SGV7M: After Delete, a retry is fresh

A keyed create, clone or spawn re-run after its created session was deleted creates a new session from the request as it
resolves now, because its reservation is pruned with that session.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::keyed_agent_create_and_clone_need_fresh_approval_after_delete,
test:crates/farhelm/tests/e2e/create_idempotency.rs::a_retry_after_delete_creates_a_fresh_session

### R-HNG9K: A completed checkout attempt

enforced_by: review

### R-8C1PK: The agent YOLO rule

On such a host an agent may only start what runs the way the user already approved. The rule covers `--inherit-agent`
and a replace that copies the old session's launch. A command launch is refused whatever its YOLO assertion says.

Why: Farhelm does not read commands, so it cannot check a command launch's YOLO assertion.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_agent_yolo_rule_refuses_without_a_card,
test:crates/farhelm-helm/src/yolo_guard.rs::custom_flags_require_the_yolo_gate_and_cannot_be_agent_preapproved

### R-KMZV5: The YOLO rule at approval

A host whose setting changed during the wait is judged as it is then.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_yolo_rule_is_applied_again_after_approval

### R-KWDGS: The YOLO refusal's words

A safer launch is a permission mode the agent offers that is not YOLO, a different agent that offers one, or a fresh
launch in place of a copy Farhelm cannot verify. For a session with no saved launch choices the refusal says that the
setting does not help, because an agent cannot copy it either way.

For an agent's Replace the refusal names `farhelm agent replace`, never `farhelm agent create`, which would leave the
old agent running beside a new one. When the launch isn't YOLO and only its copied command can't be verified, nothing
has to be weakened: it tells the agent to repeat the replace with the same agent and choices as launch flags, and to ask
the user if it doesn't know them.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_agent_yolo_rule_refuses_without_a_card,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_never_recommends_a_second_session,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_refuses_unverifiable_guarded_copies_without_weakening_permissions,
test:crates/farhelm-helm/src/yolo_guard.rs::yolo_advice_names_the_agents_usable_modes,
test:crates/farhelm-helm/src/yolo_guard.rs::yolo_only_and_legacy_launches_need_different_remedies, review

### R-8TVE4: What passes the YOLO rule

A plain restart re-runs the session's own stored launch, which the user approved or a host setting allowed when the
session was created (sessions agents created before these approval cards existed included). An agent launch whose
permission is not YOLO passes only under R-6HYAQ. Either applicable command permission (R-M77NW, R-050NV) can waive the
ordinary card. Neither can waive the goal warning and direct Allow (R-PQBQ7).

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::shell_launches_do_not_require_yolo_confirmation,
test:crates/farhelm-helm/src/agent_requests.rs::spawning_a_shell_needs_only_the_ordinary_approval,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_preserves_yolo_refusals_and_plain_restart

### R-6HYAQ: Only an exactly composed launch is non-YOLO

Why: a clone copies its source's launch as the source's supervisor reports it, which the helm does not trust, and a
session started by an older Farhelm may have been composed differently.

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::the_agent_rule_vouches_only_for_launches_farhelm_composed,
test:crates/farhelm-helm/src/yolo_guard.rs::old_no_flag_launches_and_their_copies_require_confirmation

### R-HB607: No YOLO override for agents

The command line keeps `--confirm-yolo` (and its older name `--allow-yolo-on-sensitive-host`) on `farhelm spawn`,
`farhelm agent create`, `farhelm agent replace` and `farhelm agent clone` only as a hidden flag that refuses every use
with a message saying why; no agent can pass a working override.

enforced_by: test:crates/farhelm/src/main.rs::the_yolo_override_is_refused_under_both_names, review

### R-A6DQV: Template prefixes are the user's

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::wrapper_provenance_follows_the_request_flag, review

### R-H87KX: An agent-chosen prefix needs its own card

A prefix is the agent's own choice when the agent supplies it in its own flags, or inherits it through clone, replace or
`--inherit-agent` from a source session. The card shows the complete command and labels the prefix as the agent's.

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::agent_wrapper_needs_an_explicit_answer_on_a_guarded_host,
test:crates/farhelm-helm/src/agent_requests.rs::a_cloned_wrapper_forces_a_card_before_dispatch,
test:crates/farhelm-helm/src/agent_requests.rs::an_inherited_wrapper_forces_a_card_before_dispatch,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::an_agent_wrapper_card_names_the_agents_prefix

### R-YT3VF: What a prefix Allow covers

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::agent_wrapper_needs_an_explicit_answer_on_a_guarded_host,
review

### R-3G11V: No prefix gate on a YOLO-allowed host

enforced_by: review

### R-XBBYS: A template write that keeps a prefix

The card offers Allow or Deny only. The host's run-commands-without-asking setting waives neither this card nor the
wrapper card of R-H87KX.

Why: a later launch from that template counts the prefix as user-configured.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::wrapper_template_write_requires_a_direct_allow,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_template_write_leaving_a_prefix_offers_allow_or_deny_only

### R-811C1: A retried checkout create with an agent prefix

An interrupted attempt may still start its original command, so Farhelm checks that retained command and checkout before
recovery, and the card shows those original details.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::guarded_wrapper_checkout_retry_cards_the_retained_launch,
test:crates/farhelm-supervisor/src/service/core.rs::checkout_inspection_binds_wrapper_approval_to_original_pending_attempt

### R-6EGPM: A prefix Allow across retries

enforced_by: review
