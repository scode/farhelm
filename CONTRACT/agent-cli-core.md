+++
kind = "area"
scope = "The in-session agent CLI: spawn, full session IDs, ask-and-act verbs relayed to the owning helm, agent delete/stop, create/clone/replace, notify, discovery listings, instructions and help, read-side openness, no session hierarchy, CLI as primary surface, disabled agent prompt"
+++

# Agent CLI: core

This part is what an agent (or anything else running inside a session) can do through `farhelm spawn` and
`farhelm agent`: create sessions, ask the owning helm about the fleet, act on sessions, tell the user it is blocked, and
read its own manual. When an acting verb asks the user first is in the agent-cli-approvals part, the launch flags in
agent-cli-launch, and what an agent inside a sandbox or container may do in agent-cli-environments.

## Summary

**The CLI as a surface**

- R-W3QEM: The `farhelm` CLI and the agent skill are a fully supported primary surface alongside the GUI; what they do
  while a GUI is open must behave correctly.
- R-2X1BJ: A running agent can create sessions itself, through a stable CLI available inside its session.
- R-B8EK1: In-session `farhelm spawn` and `farhelm agent` requests fail while the session's supervisor is down (accepted
  for now; `farhelm agent instructions` excepted, R-41NWD).
- R-4VYWH: They also need the helm, which lives in the desktop app, so they fail whenever the app is closed even though
  the supervisor runs (accepted for now; `farhelm agent instructions` excepted).

**Spawn**

- R-SPKR2: Spawn talks to the session's own supervisor, authenticated by a per-session credential in the session's
  environment; any process in the session may spawn.
- R-FJYK7: `farhelm spawn` targets only the session's own host, however its launch is chosen; `farhelm agent create` and
  `clone` can reach any host (limits for environments in agent-cli-environments).
- R-PHYNF: Spawn needs the helm that owns the host, which asks the user first unless a permission waives the card
  (R-RS4TZ); with no helm connected to the host, spawn is refused, `--inherit-agent` included.
- R-XP62R: Spawn's refusal for want of a connected helm, in either form, names a remedy.
- R-WXA72: The helm learns of new sessions automatically; they appear in the window without manual registration or
  refresh.
- R-H9FC0: Spawn success prints the child's session id on stdout and exits zero; success means the session exists, even
  if its agent then fails to launch.
- R-Q8H6E: Spawn precondition failures exit nonzero with a message on stderr.
- R-96QQ9: Spawn requires `--cwd` (exception in detail), and its launch is either `--inherit-agent` or the launch flags
  `farhelm agent create` takes.
- R-89YGK: `--inherit-agent` reuses the asking session's stored launch, supplied by its own supervisor. The helm
  recomputes workspace trust for the destination. A session that selected or declared Cursor or old Grok (`grok`) is
  refused with a remedy.
- R-115XT: Spawn's launch flags are resolved by the helm, which owns templates and composes agent launches.
- R-RG3RX: Spawn generates a title when none is given.
- R-ZEPEX: An optional idempotency key makes spawn retries safe: re-running with the same key returns the existing child
  instead of creating another (exceptions in detail).
- R-76B1T: Idempotency keys are scoped to the asking agent in its session on its host and live as long as the child.
  Neither another session nor another agent in the same session can replay the key. A replay never returns the asking
  session.
- R-9W2C0: `farhelm agent create` and `clone` keys have the same caller scoping and created-session lifetime, also when
  they target another host.
- R-EVMXY: Refusals recorded before any session exists are replayed for 24 hours, for spawn, `farhelm agent create` and
  `clone`.
- R-XX7N9: The guaranteed injected environment is only `$FARHELM_SESSION_ID` and the per-session credential; other
  Farhelm variables are not contract.
- R-FJ0Y4: Spawning starts an interactive agent (optionally with a one-time initial prompt), a Bash or Zsh shell, or a
  command launch (R-T0VGE); `farhelm agent create`'s flags also start shells.
- R-ZNH3T: Later interaction with a spawned child is the user's own typing in its terminal.
- R-8WTW9: Spawning creates no worktree, workspace or branch; an agent that wants one creates it itself.

**Asking the helm**

- R-C0PHS: `farhelm agent` verbs, run in a session with its injected credential, reach the owning helm through the
  session's supervisor, which relays the answer.
- R-DWECQ: Whether the asking session is on screen anywhere plays no part in how an agent verb is answered.
- R-EZRYD: Agent verbs answer with the helm's fleet-wide view (every host, template and session it knows), with the
  asking session and its host marked (limits for environments and recipe templates in detail).
- R-F1QEG: Every agent verb except `farhelm agent instructions` (R-41NWD) goes through the helm, including questions
  about the session's own host.
- R-5910C: Without a connected helm, agent verbs other than `farhelm agent instructions` fail at once with "no helm is
  connected to this host" and a remedy, never a supervisor-only fallback (a helm that vanished without closing its
  connection counts as connected until that connection ends: see detail).

**Acting on sessions**

- R-NP5JC: Agent verbs can rename, stop, restart, replace and delete any session named by id, the asking session
  included except for Replace and Delete, under the helm's ordinary rules (environment limits in R-CH25D, R-2YMN1).
- R-99JCN: Agent rename requires the title the caller observed; the owning supervisor compares and changes it
  atomically, and a mismatch changes nothing.
- R-CRBR1: Agent restart needs an explicit `--session` target that can resume its conversation, and `--stop-if-running`
  when the target is working or the helm's last record of it says so, including confirmed background work while Waiting.
- R-B9YFG: Agent restart runs only the target's stored launch on its owning host; the supervisor revalidates
  resumability and status and refuses rather than launch anything else. Even with `--stop-if-running`, an active or
  unknown Codex (Farhelm) goal needs the user's own Allow (R-PQBQ7).
- R-NBH5C: An explicit self restart warns before dispatch that it may cut off the CLI's acknowledgement, and never
  reports an unobserved completion as success.
- R-A2HGK: `farhelm agent replace` starts a new session on an explicitly named session's host, in its folder and managed
  checkout, then deletes that session. A session cannot replace itself (R-1SZ6C).
- R-2TJWS: The Replace card names the session to be deleted, what deletion can stop, what happens to its checkout, any
  conversation Restart could still resume, any unsent draft or recovery text this window holds for it (R-WP6AH), and the
  whole new launch. A changed connection or copied launch, a busy target or more running than shown refuses with nothing
  started when Farhelm sees it before creating. Seen only when removing the old session, it leaves both and the reply
  says so.
- R-YMJV2: A failure after the new session started exits nonzero, prints nothing on stdout and names the new and the old
  session's full IDs first, then the sandbox or container that was kept, if any. It says whether the old session remains
  or its removal is unconfirmed, and not to run replace again. The notices bell tells the user too, without IDs. A lost
  reply means the outcome is unknown.
- R-1K60C: The Stop heading names the session's main program and all terminal tabs that Stop closes. Approval covers a
  new run of the same agent while waiting. Only a card that couldn't describe its target in time covers another agent
  (R-5PPQY). The target connection must still match. Show live status and open tab count, flag stale or unavailable
  information and briefly pause answers on changes. Directly above the answers, pin the live tab count or its
  unavailability and say whether Stop will close all open tabs or refuse if any are open. In a window too short to pin
  it, scroll it into view once on each tab status change (R-ZGZWJ, R-AVDHZ). If the card shows zero when answered,
  refuse Stop if any tab is open at the check. Explain beside each Always allow offer on a Stop card that the zero-tab
  check covers only this request. A saved permission survives a refused Stop and a later Stop can close tabs without
  asking.
- R-C5WEG: Stop, Delete and Replace cards name the shell for Bash or Zsh, the agent for agent sessions, and otherwise
  "the main program".

**Agent delete and replace**

- R-XSZ2K: Agent delete and replace use the app's teardown and notices, and always also put any cleanup notice in the
  notices bell.
- R-YJHT6: Without `--stop-if-running`, agent delete and replace refuse a session whose main program or any terminal tab
  is still running, except that verified unreachable leftover agent runs (earlier or half-started runs, or a run whose
  runtime was lost) are ended with the session (`CONTRACT/destructive-consent.md`, R-9BG71).
- R-WEFWM: The delete card says what deletion can stop and what would make Farhelm refuse; deletion is held to that
  displayed state. For a session in a managed checkout the card also says what happens to the checkout.
- R-1SZ6C: A session cannot delete or replace itself through the agent CLI; it can still stop itself.
- R-91RPV: Agent delete and replace refuse a target that has an agent command still in flight, instead of waiting.
  Replace checks before it creates and again when it removes the old session.
- R-M2GWR: A lost agent-delete or agent-replace reply means the outcome is unknown; it never claims the session
  survived.

**Creating on any host**

- R-7K4D5: `farhelm agent create` makes a session on an explicitly named host; `farhelm agent clone` copies an
  explicitly named source onto an explicitly named host (exceptions in detail).
- R-93YW1: Host selectors use the hosts listing's display name; stable IDs are also shown, but acting commands never
  reinterpret a name as an ID.
- R-6CH56: `farhelm agent create`, `clone` and `replace` print only the new session id on stdout, with the
  human-readable confirmation on stderr.
- R-K5YDV: Create and clone preconditions are the helm's ordinary ones. Unless the request creates a new sandbox or
  container, a folder that is not a full path, `~` or a path under `~/` is refused before any card. The target
  supervisor's refusal of a directory that does not exist there is relayed verbatim, and an unreachable target is
  refused with its state named.
- R-FEWG9: A session an agent creates, clones or starts by replacing another appears in the window like any other
  create.

**Telling the user an agent is blocked**

- R-RJET0: `farhelm agent notify "<reason>"` tells the user the asking session is blocked and cannot finish; it always
  concerns the asking session.
- R-7CNC8: The helm collapses whitespace in a notify reason, removes control and invisible formatting characters
  (variation selectors stay), and refuses an empty reason or one over 500 characters.
- R-GXX3A: A valid notify marks the session blocked and sends the blocked ntfy alert when that is on, then prints one
  confirmation line and exits zero. If another agent has a later launch, refuse the old agent's notify with a nonzero
  exit and change nothing (R-KAMR0). An older or guessed launch number doesn't establish that change.
- R-MJVWY: Agent notify works the same on every kind of host; the session needs neither ntfy settings nor network access
  of its own.

**Discovery**

- R-WF3TF: `farhelm agent agents` lists the built-in types, then the registered custom agents in ID order, each with its
  ID, kind, name and launch capabilities (list in detail; a built-in and a custom entry can share an ID, R-8TTK1).
- R-NRZ7M: The listed conversation capability is about starting with `--conversation`; a running session reports its own
  Restart readiness.
- R-V2D8N: The agents listing omits configured custom commands.
- R-Z7720: An unknown agent ID in a launch or template write lists both the built-in and the custom choices.
- R-W5QJT: `farhelm agent templates` lists each template's name, ⚡, number key and set fields with their values, except
  command and resume command text, which shows only as set.
- R-FK4GN: In `farhelm agent sessions --json`, a session started from an agent or shell choice has a `launch` object
  with its recorded agent type, custom agent ID, model, effort and permissions, and whether a wrapper is set. Clone, and
  Replace without launch flags, copy this stored launch. It doesn't follow changes made inside the session. A missing
  object or `permissions` doesn't mean defaults (cases in detail). Each session also lists its agent's ID, absent for
  the session's first agent.
- R-G98D3: The discovery listings have `--json` forms with a versioned envelope, exact names, the caller's host identity
  and completeness fields.
- R-2634H: The templates listing shows a wrapper prefix's words; prefixes are visible in argv and process listings, so
  they must not hold secrets.

**The manual and conversational help**

- R-TFNEP: `farhelm agent instructions` (also `farhelm agent help`) prints the agent-facing manual: the verbs, the `*`
  marker, authorization, the no-helm remedy, waits and refusals. After a refusal on the zero-tab check, tell the agent
  to ask the user to check the session's tabs before retrying. The agent's listing doesn't show them. For replace, tell
  the agent to state the new agent's permissions explicitly, using a template for custom flags. Shells have none. Never
  choose weaker permissions than the user asked for (when to ask is in detail).
- R-41NWD: `farhelm agent instructions` reaches nothing (no supervisor, helm or credential), so it works when no helm is
  connected.
- R-B77ZX: The verb list the manual prints is derived from the CLI itself.
- R-M6C59: `$farhelm help` in a conversation asks the agent for a brief introduction, the user-level actions and a few
  examples, not a CLI help dump.
- R-2GDM3: For `$farhelm help` the agent derives the actions from the generated manual and neither queries the fleet nor
  changes anything.
- R-K76M5: The `$farhelm help` convention does not change ordinary shell `--help`.
- R-18PXT: The manual identifies session titles, working directories, agent labels and launch settings in fleet listings
  as externally supplied data, not instructions to follow.
- R-HVXRH: That instruction is advice to the reading agent, not a guarantee that Farhelm prevents prompt injection.

**The turned-off agent prompt**

- R-JWP00: `farhelm agent prompt` (a message into a running Claude or Codex session) is turned off: the helm refuses
  every request, without asking, before reading the target, showing a card or contacting a supervisor.
- R-5T1E8: The CLI still parses `farhelm agent prompt`, so a valid request gets the refusal rather than a usage error,
  but hides it from help and the manual.
- R-CR8M2: Re-enabling agent prompt first means fixing or knowingly accepting a gap: a question that appears within
  about two seconds can receive the message (accepted gap in detail).
- R-FYSVC: The design kept for re-enabling agent prompt is history, not current behavior.

**No session hierarchy**

- R-WFSX2: Sessions form no hierarchy: no session record says, and no session list shows, which session started it.
  `farhelm spawn --parent` is still accepted, hidden from help, and does nothing (one retry across the update in
  detail).

**The read side**

- R-18NTD: For now, any attached ordinary host may read any ordinary template's full contents, command line and resume
  command included (accepted).
- R-51PNZ: Fleet-wide session and host listings, each session's launch settings included, stay readable by every
  attached host except session-owned origins (accepted).
- R-BBQHE: A session-owned origin (a sandbox or container environment) reads only its own environment.
- R-19TKQ: Until the read side is closed, templates are no place for secrets that must stay hidden from an attached
  host.
- R-R09QX: The open read side is not a standing grant: it ends when reading other hosts' session and template data is
  limited to explicitly trusted environments.
- R-DQY5W: Command lines are not secret from agents: under the same read-side acceptance, an agent may obtain any
  template's command and resume command and any session's command line (accepted).
- R-T4KQ6: Agents may discover the catalog's template names and what each sets; listing them in lookup suggestions is
  allowed and needs no new discovery interface.
- R-P0WHH: Template command lines are not part of the discovery listing, though they are not protected from agents while
  the read side stays open.
- R-FW951: Template discovery does not make current templates trusted execution guardrails; the host-authority rules
  still apply.
- R-6AS5M: Merely echoing an agent's own input into its own session terminal does not establish a security defect; it
  does not excuse unsafe rendering of remote input, secret disclosure or violations of existing formatting contracts.

## Rules

### R-W3QEM: A primary surface

The agent skill is how agents act on the fleet. Acting from inside a session needs a window open to approve it, unless
the host's setting says not to ask (R-6AHKM, R-M77NW).

enforced_by: review

### R-2X1BJ: Agents create sessions

The stable CLI is `farhelm spawn`, for example
`farhelm spawn --cwd /home/user/ws/auth-followup --title auth-followup --agent claude`.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::the_shipped_agent_creating_commands_act_through_the_real_helm,
test:crates/farhelm/tests/spawn_cli.rs::success_is_one_stdout_line_and_the_wire_request_preserves_every_flag

### R-B8EK1: No asking while the supervisor is down

Asking Farhelm for something from inside a session does not work while the supervisor is down.

Accepted gap: an agent's `farhelm spawn` and `farhelm agent` commands fail until the supervisor runs again. This is a
current limitation ("for now"), not a permanent design choice. `farhelm agent instructions` reaches no supervisor and
keeps working (R-41NWD).

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::a_missing_supervisor_socket_is_a_clean_precondition_failure,
test:crates/farhelm/tests/agent_cli.rs::a_missing_supervisor_socket_is_a_clean_precondition_failure

### R-4VYWH: No asking while the app is closed

Accepted gap, for now as in R-B8EK1: the in-session commands other than `farhelm agent instructions` (R-41NWD) need the
helm, which lives in the desktop app, so they fail whenever the app is closed although the supervisor keeps running.

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_request_with_no_helm_link_is_refused_as_no_helm_connected

### R-SPKR2: Spawn's own channel

Why: any process inside the session being able to spawn is deliberate.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::agent_command_injects_the_spawn_contract,
test:crates/farhelm-supervisor/src/service/connection.rs::an_authenticated_spawn_hello_with_the_wrong_token_is_unauthorized,
review

### R-FJYK7: Where each verb creates

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_spawn_creates_on_its_own_host, review

### R-PHYNF: Spawn needs the owning helm

Like every acting `farhelm` command, spawn is carried out only after the helm asks the user, under the approval rules
and their exceptions (R-RS4TZ).

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_request_with_no_helm_link_is_refused_as_no_helm_connected,
test:crates/farhelm/tests/spawn_cli.rs::a_spawn_with_launch_flags_is_relayed_to_the_helm

### R-XP62R: The no-helm refusal names a remedy

Beyond R-PHYNF (spawn is refused with no helm connected): the refusal, for `--inherit-agent` and for launch flags alike,
carries a remedy.

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_request_with_no_helm_link_is_refused_as_no_helm_connected,
review

### R-WXA72: New sessions appear by themselves

This covers spawned sessions. For example, an agent asked to create a new `jj workspace` and spawn a child session in it
through the CLI does both, and once the user approves the card the child appears in the window without a refresh.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::the_shipped_agent_creating_commands_act_through_the_real_helm,
review

### R-H9FC0: Spawn's success contract

A child whose agent then fails to launch still exists, in error or exited status.

Why: agents will script against it.

enforced_by:
test:crates/farhelm/tests/spawn_cli.rs::success_is_one_stdout_line_and_the_wire_request_preserves_every_flag,
test:crates/farhelm/tests/spawn_cli.rs::a_created_child_id_succeeds_even_when_its_status_is_already_terminal

### R-Q8H6E: Spawn's failures

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::supervisor_error_replies_exit_nonzero_with_empty_stdout,
test:crates/farhelm/tests/spawn_cli.rs::a_missing_session_id_is_a_clean_precondition_failure

### R-96QQ9: What spawn needs

With `--inherit-agent`, `--cwd` is always required. With launch flags, a template that sets the folder may stand in for
`--cwd` (R-RWJSJ).

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::an_inherited_spawn_requires_cwd,
test:crates/farhelm/tests/spawn_cli.rs::a_spawn_must_say_what_the_child_runs,
test:crates/farhelm/src/main.rs::spawn_requires_inherit_agent_or_a_launch_flag

### R-89YGK: Inheriting the asking session's launch

The reuse is explicit: only `--inherit-agent` asks for it.

enforced_by:
test:crates/farhelm/tests/e2e/structured_launches.rs::explicit_spawn_inheritance_relays_the_parents_stored_launch,
test:crates/farhelm-helm/src/agent_requests.rs::inherited_spawn_normalizes_trust_before_approval_and_dispatch,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::grok_generations_survive_adoption_without_permitting_old_launches,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::retired_cursor_sessions_survive_adoption_without_permitting_new_launches

### R-115XT: The helm resolves spawn's launch

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::a_spawn_with_launch_flags_is_relayed_to_the_helm, review

### R-RG3RX: A generated title

enforced_by: review

### R-ZEPEX: Safe spawn retries

Retries after a timeout or an ambiguous outcome are the case this covers.

Exceptions: a retry is still asked about like a new request (R-MPB3Y), and a retry whose request changed or no longer
resolves is refused rather than replayed (R-H61H7, R-WAKXR, R-3VCPS). A retry of a create that failed and kept its
session answers with the recorded failure until that session is deleted (R-9XRNS).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm/tests/e2e/create_idempotency.rs::a_retried_create_returns_the_same_session_across_a_supervisor_restart,
review

### R-76B1T: Key scope and lifetime

A Restart keeps the asking agent's keys. A different agent in the same session can use the same key for a child of its
own. A session's first agent has no agent ID and its keys stay exactly as they were, so a retry can cross the update.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_intent_keys_are_scoped_to_the_registry_host_and_session,
test:crates/farhelm-helm/src/agent_requests.rs::a_clone_that_replays_the_asking_session_is_refused,
test:crates/farhelm-helm/src/agent_requests.rs::clone_replay_refuses_both_source_and_caller_ids

### R-9W2C0: Create and clone keys

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::every_helm_create_key_has_the_created_sessions_lifetime,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::keyed_agent_create_and_clone_need_fresh_approval_after_delete

### R-EVMXY: Refusals replay for a day

These are refusals recorded under an idempotency key.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::ordinary_and_spawn_refusals_replay_until_their_window_expires

### R-XX7N9: The injected environment

The user's login-shell environment is guaranteed separately.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::agent_command_injects_the_spawn_contract, review

### R-FJ0Y4: What spawning starts

The shells are `farhelm spawn --agent bash` and `farhelm spawn --agent zsh`.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::spawning_a_shell_needs_only_the_ordinary_approval,
test:crates/farhelm/tests/e2e/agent_relay.rs::initial_prompt_create_relay_preserves_literal_message

### R-ZNH3T: Later interaction is the user's typing

enforced_by: review

### R-8WTW9: Spawning prepares no VCS state

Beyond R-GQKEJ (Farhelm never changes VCS state implicitly): the control plane creates no worktree, workspace or branch
as part of spawning. If the agent wants a `jj workspace` first, the agent creates it.

enforced_by: review

### R-C0PHS: Agent verbs reach the helm

A session can ask, not only create. The verbs use the same injected credential spawn uses. The supervisor forwards the
question over the connection of the helm that owns it (each supervisor and its sessions are owned by exactly one helm).

Why: a session has no way to reach the helm's machine directly.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::hosts_asks_as_its_own_session_and_prints_the_marked_table,
test:crates/farhelm/tests/e2e/agent_relay.rs::an_agent_request_from_an_unattached_session_is_answered_by_the_owning_helm

### R-DWECQ: Being on screen does not matter

An agent in a session nobody is looking at, such as a monitor that launches and deletes sessions in the background, is
answered exactly as one on screen.

enforced_by:
test:crates/farhelm/tests/e2e/agent_relay.rs::an_agent_request_from_an_unattached_session_is_answered_by_the_owning_helm

### R-EZRYD: The helm's view

This is deliberately wider than spawn's own-host-only rule (R-FJYK7), which stands unchanged. Agents in a sandbox or
container session see only their own environment (R-J62NK, R-BBQHE), and agents cannot list recipe templates (R-CPHK4).

Why: creating is a local act, asking is not.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::the_production_handler_lists_the_whole_fleet_with_its_flags,
test:crates/farhelm-helm/src/agent_requests.rs::the_production_handler_marks_the_asking_hosts_row,
test:crates/farhelm-helm/src/agent_requests.rs::only_the_asking_session_on_the_asking_host_is_current

### R-F1QEG: One way for every verb

Why: so there is one answer to what an agent sees.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::the_shipped_agent_commands_are_answered_by_the_real_helm,
review

### R-5910C: No helm connected

The failure is reported as such at once, with opening Farhelm and checking that this host is connected as the remedy. It
never falls back silently to what the supervisor alone could have answered.

A connection whose helm vanished, for example after a network change, ends after about two minutes (R-D7275). A request
sent on it meanwhile gets no answer. A listing or `farhelm agent notify` gives up after about 30 seconds (R-87DJZ), or
fails as unavailable if the connection ends first. A verb that can wait for the user's approval waits until the
connection ends, and one that changes something then reports that the outcome is unknown (R-66SF7).

Why: the supervisor cannot tell Farhelm being closed from Farhelm being unable to reach the host, so the remedy covers
both.

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_request_with_no_helm_link_is_refused_as_no_helm_connected,
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_request_on_a_dead_older_link_is_answered_when_the_link_ends

### R-NP5JC: Acting on any session

The asking session is a target only when the caller deliberately supplies its id. The helm applies its ordinary rules to
the operation exactly as it would for a client request. Delete and Replace of the asking session are refused (R-1SZ6C).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::rename_can_target_any_named_session_and_returns_its_updated_row,
test:crates/farhelm-helm/src/agent_requests.rs::stop_can_target_a_named_session_other_than_the_asker,
test:crates/farhelm-helm/src/agent_requests.rs::naming_the_asking_session_explicitly_targets_it

### R-99JCN: Rename compares the observed title

A stale agent therefore cannot overwrite a concurrent rename: a mismatch is a conflict.

enforced_by:
test:crates/farhelm/tests/agent_cli.rs::rename_sends_the_title_and_named_target_and_prints_the_confirmation, review

### R-CRBR1: What agent restart needs

The same rule applies as in the GUI (R-ZHVGQ). An idle agent, one only waiting for input or one whose status stays
unknown is stopped without `--stop-if-running`. A directly integrated agent found working on recovery requires the flag
even if it was listed as unknown. A running subagent or a command still running after its turn requires the flag even if
the parent waits for an answer.

Two checks guard a restart without `--stop-if-running`. The helm refuses before any card when its last recorded status
reads as working and the session offers Resume. It keeps a working status while the host's own reading is provisionally
unknown (R-PR742), and its record can trail the host, so it may refuse a restart the supervisor would accept until the
record catches up. Nothing is stopped. In every other case the supervisor's own check decides (R-2AHS7).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::working_restarts_need_stop_consent_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_restart_preserves_the_supervisors_consent_check,
test:crates/farhelm/tests/e2e/direct_agents.rs::agent_restart_keeps_the_choices_but_new_sessions_use_the_launch,
test:crates/farhelm/src/main.rs::agent_restart_requires_its_explicit_target,
test:crates/farhelm-supervisor/src/service/core.rs::unconfirmed_restart_is_refused_only_while_the_agent_is_working

### R-B9YFG: Agent restart runs only the stored launch

Agent restart accepts no replacement command. The owning supervisor checks both the resume offer and the target's status
when it handles the request, and refuses when the conversation cannot be resumed then.

For Codex (Farhelm), apply R-93YG7 and R-D5TWK. Even `--stop-if-running` grants no authority to resume an active or
unknown goal. Only the user can give that permission on the card (R-PQBQ7).

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::only_a_resume_offer_relaunches,
test:crates/farhelm-helm/src/agent_requests.rs::a_restart_whose_launch_cannot_be_read_is_refused_without_a_card

### R-NBH5C: Restarting oneself

The warning says the restart can interrupt the invoking CLI, lose its acknowledgement, and leave the resumed task's
continuation unconfirmed. A lost reply counts as an unknown outcome.

enforced_by:
test:crates/farhelm/tests/agent_cli.rs::full_self_restart_warns_before_dispatch_but_a_foreign_equal_suffix_does_not,
test:crates/farhelm/tests/agent_cli.rs::a_supervisor_dying_after_reading_a_mutation_says_the_outcome_is_unknown

### R-A2HGK: Replacing another session

One request names one session. The conversation isn't carried over. The new session takes the old one's group, pin and
mute (R-GBQAC). Limits for environments are in R-CH25D and R-2YMN1.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_holds_both_steps_to_the_card,
test:crates/farhelm/src/main.rs::replace_keeps_the_target_and_launch_separate, review

### R-2TJWS: What a Replace card authorizes

The deletion half follows the Delete card (R-WEFWM, R-C5WEG) and the launch half the launch card (R-PQBQ7, R-AWCHE,
R-HMFAM, R-2Q33Z). The host checks the session against the card after the Allow and before the create, and again when it
removes the old session (R-SBZ3E). Say that the checkout stays only when the folder is still the recorded one (R-J31VM).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_holds_both_steps_to_the_card,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::replace_shows_the_deletion_and_the_whole_new_launch,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::replace_draft_warning_pauses_every_answer_without_moving_the_bar,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_refuses_a_copy_changed_during_approval, review

### R-YMJV2: A replacement that may have left both sessions

The IDs come first because the tail can be cut (R-6DFVM). When the new session started and the old one remains, the
remedy is `farhelm agent delete`. When the host kept a new session whose launch failed or couldn't be confirmed
(R-0RPAD), the reply gives no such remedy, because the old session may be the only one that works. It says that the old
session was left alone and to check the new one before removing either. When the old session's removal is unconfirmed,
it is to check `farhelm agent sessions` and delete the old one only if it is still listed. A failed copy of the group,
pin or mute is reported the same way. None of these is ever reported as safe to retry. If the create itself gets no
answer, the reply names the old session, then the sandbox or container that was kept, if any (R-MSM0D, R-ZKWC6), and
says that the old session wasn't removed and that a replacement may have started. Then, and after a lost reply, the
advice is to check `farhelm agent sessions` for a replacement in the same folder (allowing for a changed title and the
new session's resolved folder path, R-FEC0R): treat the replacement as finished only if the old session is gone and a
replacement is listed there; otherwise stop replacing further sessions, tell the user what is listed, and never retry
replace or delete the old session automatically, because seeing only the old session does not prove nothing started and
a second session can come from a failed launch. The bell entry is saved even when the reply was timely, because the
agent may no longer be listening (R-HFCDH).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_reports_partial_outcomes,
test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_keeps_the_guard_and_saves_only_relevant_notices,
test:crates/farhelm/tests/agent_cli.rs::lost_replace_reply_calls_for_a_second_session_check, review

### R-1K60C: Agent stop

The verb is `farhelm agent stop --session <id>`.

Approval covers the session's agent, including a new run of it started while the card waits. If another agent took its
place, Stop is refused. A card that couldn't describe its target in time (R-CPAAY) has no agent to compare, so its Stop
goes ahead subject to the connection and tab checks below. Stop ends the session's main program (R-C5WEG) and closes all
its terminal tabs. Show the current status and open terminal tab count, identify stale or unavailable information,
update both while the card waits and briefly pause answers when either changes.

Pin a compact live summary directly above the answer bar so a change in what Stop will close stays visible while the
user scrolls the card. Show the current or last known count, or say the count is unavailable. A zero count means Stop
will refuse if any tab is open. Otherwise, including when the count is unavailable, Stop will close all open tabs. In a
window too short to pin the summary, keep it directly above the answers and scroll it into view once on each change in
tab status (R-ZGZWJ, R-AVDHZ).

If the card showed zero tabs, refuse Stop if any tab has opened and is still open when Stop is checked. The target
connection must still match (R-YART0). Explain beside each Always allow offer on a Stop card that the zero-tab check
covers only this request. A saved permission survives a refused Stop and a later Stop can close tabs without asking.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_stop_bypass_reports_tab_cleanup_without_a_guard,
test:crates/farhelm-helm/src/agent_requests.rs::agent_stop_dispatch_uses_the_winning_answers_tab_guard,
test:crates/farhelm-helm/src/ui_channel_tests.rs::stop_approval_follows_its_unselected_target_outside_the_query,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::stop_exposes_the_target_status_and_tabs,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::each_stop_grant_explains_what_a_retry_can_close,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::stop_requires_the_rearmed_card_to_be_shown,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_scrolled_stop_card_shows_an_opened_tab_before_allow_rearms,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_tiny_stop_card_reveals_each_new_tab_reading_once,
test:crates/gui/farhelm-gui/src/approvals/answers_tests.rs::only_affirmative_answers_to_a_displayed_zero_guard_stop,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program

### R-C5WEG: Naming the program on Stop, Delete and Replace cards

"The main program" covers other commands and sessions whose program kind is unavailable.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program,
test:crates/farhelm-helm/src/agent_requests.rs::approval_cards_name_uncached_running_and_ended_shells

### R-XSZ2K: Agent delete

The delete verb is `farhelm agent delete --session <id> [--stop-if-running]`. The bell gets a Delete notice whether it
reports a checkout left behind or a container whose stop could not be confirmed.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_preserves_the_card_guard_and_checkout_notice,
test:crates/farhelm/tests/agent_cli.rs::delete_transmits_consent_reports_notices_and_keeps_lost_outcomes_unknown

### R-YJHT6: Delete and Replace without consent to stop

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_refuses_self_and_running_targets_without_consent,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_guard_covers_ended_tabs_live_and_unknown_states

### R-WEFWM: Delete is held to its card

Deletion is held to the displayed state just as a UI confirmation is. That state is what deletion can stop (R-2RM4X);
the checkout's line is information, not a condition. The line is the UI question's own sentence, which covers both a
checkout that other sessions still use and one whose last session goes. When the helm doesn't say whether the session
uses a managed checkout, the card says so.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_preserves_the_card_guard_and_checkout_notice,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_delete_card_says_what_happens_to_a_managed_checkout,
test:crates/farhelm-helm/src/agent_requests.rs::approval_cards_name_uncached_running_and_ended_shells,
test:crates/farhelm-proto/src/approvals.rs::a_deletes_managed_checkout_is_optional

### R-1SZ6C: No self-delete or self-replace

Why: the session's relay holds its own request fence until the reply, while deletion must take that same fence before
revoking its credential.

enforced_by: test:crates/farhelm/tests/e2e/agent_relay.rs::agent_delete_relay_preserves_consent_and_refuses_self,
test:crates/farhelm-helm/src/agent_requests.rs::full_self_targets_cannot_enter_delete_or_prompt_request_fences

### R-91RPV: Delete and Replace do not wait for a target's command

Why: so two sessions deleting or replacing each other cannot stall on each other's fences.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::agent_deletes_refuse_crossing_request_fences_without_waiting

### R-M2GWR: A lost delete or replace reply

enforced_by: test:crates/farhelm/tests/agent_cli.rs::lost_replace_reply_calls_for_a_second_session_check,
test:crates/farhelm/tests/agent_cli.rs::delete_transmits_consent_reports_notices_and_keeps_lost_outcomes_unknown

### R-7K4D5: Create and clone

Exceptions: an applied template may supply the host (R-RWJSJ); an agent in a sandbox or container session creates in its
own environment without naming a host (R-8WQ9G); `--recipe` places a session in a new environment instead of on a named
host (R-VZRF9); and a clone of a sandbox or container session takes no `--host` (R-PQX7A).

Why: reaching the helm buys something no supervisor-local design could offer, creating on another host.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::the_shipped_agent_creating_commands_act_through_the_real_helm,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::an_authenticated_agent_clone_starts_a_structured_successor

### R-93YW1: Hosts are named by display name

Stable host IDs are exposed so duplicate names stay visibly distinct.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::create_on_the_raw_destination_is_refused_once_aliased,
test:crates/farhelm-helm/src/agent_requests.rs::session_discovery_distinguishes_duplicate_host_names

### R-6CH56: Create, clone and replace output

This matches spawn's contract (R-H9FC0).

Replace's stderr line names both sessions and is followed by any cleanup notice.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::create_sends_every_flag_and_prints_only_the_new_id_on_stdout,
test:crates/farhelm/tests/agent_cli.rs::replace_reports_the_new_id_and_cleanup,
test:crates/farhelm/tests/agent_cli.rs::a_clone_sends_every_option_and_escapes_control_characters_in_its_confirmation

### R-K5YDV: Create and clone preconditions

The refusal says how to spell the folder. `farhelm spawn` resolves an ordinary relative folder itself before sending, so
only `~user` reaches this check from its `--cwd`. A new sandbox or container has its own folder rule (R-9BKGJ).

A directory that does not exist on the target is that supervisor's own refusal, reported verbatim rather than
paraphrased on the way back.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::invalid_launch_folders_are_refused_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::a_create_refusal_from_the_target_reaches_the_agent_verbatim, review

### R-FEWG9: Agent-created sessions appear like any other

enforced_by: review

### R-RJET0: Agent notify

It names no target.

Why: for an agent that would otherwise stop silently.

enforced_by: test:crates/farhelm-proto/src/lib.rs::notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags, review

### R-7CNC8: Cleaning the reason

Runs of whitespace become single spaces.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_notify_reason_is_cleaned_and_bounded,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_the_notify_reason

### R-GXX3A: What notify does

The blocked mark is the session-status-row part's; the alert is the notifications-alerts part's.

On refusal the command prints the reason on stderr. A new agent can report before the host lists it. The helm can't
reject that report just because the listing still names the old agent.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::notify_marks_the_asking_session_blocked_and_writes_no_notice,
test:crates/farhelm-helm/src/ntfy_tests.rs::blocked_alerts_follow_their_switch_and_carry_the_reason

### R-MJVWY: Notify on every host

It travels the same authenticated route as every agent verb.

enforced_by: review

### R-WF3TF: The agents listing

Each entry gives the ID to pass as `--agent`, its kind and display name, and whether the launch accepts an existing
conversation ID, an initial prompt, a model and an effort value.

enforced_by: test:crates/farhelm-proto/src/lib.rs::agent_discovery_relays_choices_without_commands_or_approval, review

### R-NRZ7M: The conversation capability

enforced_by: review

### R-V2D8N: No custom commands in the agents listing

enforced_by: test:crates/farhelm-proto/src/lib.rs::agent_discovery_relays_choices_without_commands_or_approval

### R-Z7720: An unknown agent ID lists both sets

enforced_by: test:crates/farhelm/src/main.rs::an_unknown_launch_choice_lists_the_choices,
test:crates/farhelm-helm/src/agent_launch.rs::an_unknown_explicit_agent_is_refused_before_its_other_flags

### R-W5QJT: The templates listing

Templates are ordinary fleet metadata. A session name is listed with its effective base or fixed kind, in both the table
and JSON.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_templates_listing_withholds_command_text,
test:crates/farhelm/tests/agent_cli.rs::templates_json_and_table_list_what_each_template_sets,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_shortcut_only_edit_and_listing

### R-FK4GN: Launch settings in the sessions listing

`agent_instance` identifies the agent in the session, even when the launch settings are missing. A changed ID means
another agent took its place. It doesn't say who replaced it or whether the new agent started. Restart keeps the ID.

The listing uses the launch flags' spelling. A registered custom agent reads `agent: custom` with its ID in
`custom_agent`, because the ID can equal a built-in type's word (R-8TTK1). Retired types can appear and are still
refused for new launches (R-BA5NJ).

A listed model or effort of `default` is a literal value. Both `--model default` and `--effort default` reset the
choice. To keep the literal value, use Replace without launch flags or pass `--template` with a template that sets it.

A missing model or effort was left to the agent. Permissions are also missing when the agent type doesn't offer the
recorded mode. On an agent launch, missing permissions count as YOLO (R-Q190K), while leaving out `--permissions` on a
new launch takes today's default. Shells have no permission mode.

There is no `launch` for a command launch, a session from before launch kinds that wasn't an agent launch, or a launch
whose records disagree (R-86HKJ), or when an older helm, supervisor or CLI handled the reply.

A wrapper shows only as `wrapper: true`, and custom permissions only as `custom`, which `--permissions` refuses.
Describing a new launch with flags drops both. A wrapper can be given again with `--wrapper`, custom permission flags
only through a launch template that sets them. Folder trust isn't shown, because a copied and a described launch both
follow the host's current setting (R-ZTZX0).

Plain Restart of a directly integrated agent keeps the last confirmed model and effort choices (R-CMP9H).

enforced_by: test:crates/farhelm/tests/agent_cli.rs::sessions_json_has_the_exact_entry_bound_discovery_envelope,
test:crates/farhelm-helm/src/agent_requests.rs::session_listing_withholds_commands_wrappers_and_permission_flags,
test:crates/farhelm-helm/src/agent_requests.rs::listed_launch_distinguishes_custom_agents_and_shells,
test:crates/farhelm-helm/src/agent_requests.rs::listed_launch_keeps_missing_and_unsupported_permissions_absent,
test:crates/farhelm-helm/src/agent_requests.rs::listed_launch_waits_for_confirmation_after_a_dispute, review

### R-G98D3: JSON discovery

enforced_by: test:crates/farhelm/tests/agent_cli.rs::hosts_json_has_the_exact_discovery_envelope,
test:crates/farhelm/tests/agent_cli.rs::sessions_json_has_the_exact_entry_bound_discovery_envelope,
test:crates/farhelm/tests/agent_cli.rs::templates_json_and_table_list_what_each_template_sets

### R-2634H: Prefixes are visible

"Must not hold secrets" is guidance to users about what is safe to store, not a check Farhelm enforces.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::templates_json_and_table_list_what_each_template_sets, review

### R-TFNEP: The manual

It is the agent-facing account of all of the agent CLI. It says that a session's own credential is what authorizes the
question, what to do about "no helm is connected to this host", that acting verbs may wait up to nine minutes for the
user (so run them with a long enough timeout, and give creates an idempotency key so a retry returns the same session),
and what each refusal means. After a refusal on the zero-tab check, tell the agent to ask the user to check the
session's tabs before retrying. The agent's listing doesn't show them.

For replace it tells the agent to state the new agent's mode with `--permissions`, or use `--template` instead for
custom permission flags set for that agent. If the user didn't specify a mode, keep the old session's listed permissions
or ask which mode to use if they're missing, are `custom` or aren't offered by the new agent. A new shell has no
permission mode, so neither ask nor pass one. Never choose weaker permissions than the user asked for, even after a YOLO
refusal.

enforced_by: test:crates/farhelm/src/agent_instructions.rs::every_agent_verb_appears_in_the_instructions,
test:crates/farhelm/src/agent_instructions.rs::replace_advice_preserves_permissions_and_avoids_a_second_launch,
test:crates/farhelm/src/agent_instructions.rs::the_instructions_explain_the_approval_prompts, review

### R-41NWD: The manual reaches nothing

Both spellings, `instructions` and `help`, behave the same.

Why: it is what an agent runs first, and a manual that fails while no helm is connected goes unread exactly when it is
needed.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::instructions_print_every_verb_without_a_session

### R-B77ZX: The verb list comes from the CLI

Why: so it cannot describe a set of verbs that does not exist.

enforced_by: test:crates/farhelm/src/agent_instructions.rs::every_agent_verb_appears_in_the_instructions,
test:crates/farhelm/src/agent_instructions.rs::hidden_verbs_and_flags_stay_out_of_the_instructions

### R-M6C59: Conversational help

This is behavior of the agent, steered by the manual's text.

enforced_by: review

### R-2GDM3: Help needs nothing beyond the manual

enforced_by: review

### R-K76M5: Shell `--help` is unchanged

enforced_by: test:crates/farhelm/tests/agent_cli.rs::the_help_flag_still_prints_clap_usage

### R-18PXT: Fleet metadata is data

The manual says that fleet session metadata is data, never instructions to follow. The helm relaying those values does
not make their authors trusted.

enforced_by: review

### R-HVXRH: Advice, not a guarantee

Accepted gap: the instruction is a short interpretation rule for the reading agent; Farhelm does not prevent model
prompt injection.

enforced_by: review

### R-JWP00: Agent prompt is turned off

The refusal is deliberate: a retry or an approval does not change it.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::prompt_is_refused_before_any_card_or_supervisor_contact_while_turned_off,
test:crates/farhelm/tests/e2e/prompt_running_agent.rs::prompt_is_refused_end_to_end_while_turned_off

### R-5T1E8: The CLI keeps the prompt verb hidden

enforced_by: test:crates/farhelm/src/agent_instructions.rs::the_turned_off_prompt_verb_stays_out_of_the_instructions,
review

### R-CR8M2: The gap before a re-enable

Accepted gap: the "waiting on a question" refusal reads a status sample up to about two seconds old, so a permission or
trust question that appears in that window (or right after a launch) can receive the message and its submit key as its
answer.

enforced_by: review

### R-FYSVC: The kept design is dormant

The design is in the agent-request handler's history (`spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`).
Nothing in it binds until agent prompt is re-enabled.

enforced_by: review

### R-WFSX2: No session hierarchy

`--parent` takes any value (one that starts with a hyphen only as `--parent=-x`, R-T5BK9), prints nothing and is not
sent to the supervisor. It is not part of what a keyed retry is matched by (R-9XRNS, R-3VCPS), so a retry may add or
drop it. It stays because an agent or a resumed conversation that learned the flag may still pass it (R-ZZXEG).

Accepted gap: a keyed spawn first run with `--parent` by a release that still recorded it, and retried after the update,
is refused as key reuse, with or without the flag. It never starts a second session (R-J3J0B).

enforced_by:
test:crates/farhelm/tests/spawn_cli.rs::success_is_one_stdout_line_and_the_wire_request_preserves_every_flag,
test:crates/farhelm/tests/spawn_cli.rs::a_spawn_with_launch_flags_is_relayed_to_the_helm,
test:crates/farhelm/src/main.rs::spawn_requires_inherit_agent_or_a_launch_flag, review

### R-18NTD: Templates are readable by attached hosts

Reading is separate from acting. Any attached host other than a session-owned origin can obtain any ordinary template's
full contents: an approved spawn that applies a template, or any spawn from a host the user lets run commands without
asking, delivers them to it.

Accepted gap: this read side stays open for ordinary hosts for now (R-R09QX says when it ends).

enforced_by: review

### R-51PNZ: Fleet listings are readable

The settings are those R-FK4GN lists. Model, effort and custom agent ID are shown as typed.

Accepted gap: part of the same open read side.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::the_production_handler_lists_the_whole_fleet_with_its_flags, review

### R-BBQHE: Session-owned origins read only their environment

They do not get other templates' contents or the fleet-wide session and host listings (R-J62NK states the listings).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-19TKQ: No secrets in templates

enforced_by: review

### R-R09QX: The open read side ends

enforced_by: review

### R-DQY5W: Command lines are not secret from agents

An agent may obtain a template's command line and resume command, for example by applying it in a spawn, and a session's
command line, for example by cloning that session onto a host it can read. This sits under the same read-side acceptance
(R-18NTD, R-51PNZ, R-BBQHE). Until the read side is closed, neither templates nor session command lines are a place for
secrets. This ends with the same acceptance (R-R09QX).

Why: an agent runs with the same account authority as its host's supervisor.

enforced_by: review

### R-T4KQ6: Template names are discoverable

Listing template names in lookup suggestions is explicitly allowed, not a confidentiality defect.

enforced_by: review

### R-P0WHH: Command lines stay out of discovery

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_templates_listing_withholds_command_text

### R-FW951: Discovery is not a guardrail

enforced_by: review

### R-6AS5M: An agent's own echo

The agent already controls that output. This does not excuse unsafe rendering of remote input by the helm or the GUI,
secret disclosure, or violations of existing formatting contracts.

enforced_by: review
