+++
kind = "area"
scope = "Agents inside sandboxes and containers act only within their environment; listings scoped; new-environment requests always get their own Allow/Deny card"
+++

# Agent CLI: environments

This part is what the agent CLI allows an agent in a sandbox or container session (an environment) to do, what agents on
ordinary hosts may do to environment sessions, and how an agent asks for a new environment. The verbs are in the
agent-cli-core part and the ordinary approval rules in agent-cli-approvals; this part only narrows them or adds the
new-environment card.

## Summary

**Agents inside an environment**

- R-53E06: An agent in a sandbox or container session acts through Farhelm only within its own environment: no other
  host, no template or host changes, no new environment.
- R-JGA9J: The helm confines an agent request by the session-owned host entry it arrived on, with the same rules for
  every provider.
- R-C772H: That confinement is enforced in the ordinary owning-helm relay, with no supervisor-local policy and no
  notification of its own.
- R-1XG83: All agent-request policy for environment sessions is the owning helm's; the relay fails closed when no owning
  helm is connected.
- R-N4TKJ: The environment scope leaves local help and conversation reporting unchanged, and the turned-off agent prompt
  keeps its refusal's precedence.
- R-A0TVB: Within its environment an agent gets the ordinary rules: approval, the YOLO rule, idempotency keys and the
  environment host's own permission settings.
- R-Y05PR: An environment host starts with a new Tensorlake or container host's defaults: YOLO launches allowed without
  asking, and every acting command from its agents asks.
- R-8WQ9G: From an environment, spawn and an agent create naming no host or the environment's own host create there; any
  other host, a template that sets a host or a recipe target, and `--recipe` are refused.
- R-CH25D: From an environment, rename, stop, restart, replace and delete act only on sessions in the same environment;
  a session still cannot delete or replace itself.
- R-G6MD5: An agent deleting or replacing another session in its environment removes only that session, through the
  ordinary teardown, never the environment.
- R-J62NK: From an environment, `farhelm agent hosts` lists only the environment's own host entry, under its own name,
  and `farhelm agent sessions` only that environment's sessions.
- R-6FCWV: From an environment, `farhelm agent agents` lists the same launch choices as for an ordinary session.
- R-YJGVF: An agent in a sandbox or container session cannot clone any session, whatever the target.
- R-DFYFM: An agent in a sandbox or container session cannot use the template verbs (the listing and the writes) or any
  host verb.
- R-FCT4G: From an environment, `farhelm agent open-url` keeps its ordinary rules, under the environment host's own link
  permissions.
- R-S521F: Every environment-scope refusal says exactly "Agents in sandbox and container sessions can only act within
  their own sandbox or container."
- R-G8KPB: An environment-scope refusal adds no notification; with no helm connected, the ordinary no-helm refusal
  applies instead.

**Agents on other hosts and environment sessions**

- R-JQA2H: Agents on other hosts keep their ordinary approval rules for sessions in sandbox or container environments,
  except the refusals of R-2YMN1 and the new-environment card a Clone of such a session gets (R-NEFS8).
- R-2YMN1: Agents on other hosts cannot delete or replace a sandbox or container session or target a session-owned host
  entry.
- R-Y6BQB: For agents on other hosts, no create or template may place a session into an existing environment's host
  entry; such entries are absent from those agents' host listings and refused as their `--host`.
- R-E9HP7: Ordinary creates from the GUI or from other hosts' agents cannot target an environment's disposable host;
  only its initial launch, Restart, Replace and its own agents' creates use it.
- R-NEFS8: An agent's clone of a sandbox or container session creates a new environment, like Clone in the GUI, behind
  the new-environment card.
- R-CPHK4: Recipe templates are GUI-only for listing and writing: agents cannot list, read or write them, and only
  `farhelm agent create --template` from an ordinary host launches one.

**Asking for a new environment**

- R-VZRF9: `farhelm agent create --recipe <name>` launches in a new environment: a Tensorlake sandbox, or with
  `--container-host <host>` a container on that host. A container-only recipe without that flag is refused before any
  card, whatever the Tensorlake account's state, naming the flag.
- R-7M02H: `--recipe` is exclusive with `--host`, and `--container-host` requires `--recipe`.
- R-V8Z4G: Apply named templates in order. If their final target is a recipe, refuse a separate `--host` before approval
  or launch and explain how to create without `--host` or an idempotency key. Without that conflict a recipe target
  launches a new environment. An explicit `--recipe` replaces a template's target.
- R-9BKGJ: A new-environment agent launch follows the launcher's destination rules: a folder is the environment's home,
  and `--gh` clones the repository inside it.
- R-PQX7A: `farhelm agent clone` of a sandbox or container session takes no `--host` or `--cwd` and targets the source's
  recipe at the source's place, never copying its disk; the copy starts in the new environment's home, or in its own
  checkout of the source's repository, not in the source's directory.
- R-Q83K2: `--conversation` is refused when the final placement creates a new environment, whether `--recipe` or a
  template selected it.
- R-KEW1Q: A new-environment agent launch with an idempotency key is refused, before anything else.

**The new-environment card**

- R-4DZPF: Every agent request that creates a new environment shows its own card with only Allow and Deny, whatever the
  requesting host's permissions say.
- R-GHTWC: The new-environment card names the recipe and where the environment is created; for a Tensorlake sandbox it
  shows the bound machine size (CPU, memory, disk), bills-while-running and Suspend/last-session Delete consequences,
  and possible billed snapshot preparation (without building a missing snapshot); unbilled container cards omit size,
  billing, and preparation wording.
- R-VC2HW: The card's Allow is the creation confirmation, with no separate Tensorlake billing question even when
  automatic creation is off; Deny creates nothing.
- R-YKJJ5: The new-environment card uses a card kind an older UI cannot decode, including UIs predating bound size and
  conditional billed preparation disclosure.
- R-9C0RS: The YOLO rule judges a new-environment launch by the new environment host's defaults, which allow YOLO, so it
  refuses none of them.
- R-003Z9: After Allow, the helm runs the same launch task as the launcher, with named progress in the host's attention
  area.
- R-J2P84: The command waits for the launch and prints the new session's ID; the launch gets up to thirty minutes and
  approval nine, and a wait that ends while the launch is still running reports an unknown outcome (the launch carries
  on).
- R-6Y7V6: If an agent's approved new-environment launch fails when the helm no longer has anyone to answer, and cleanup
  removed the environment, a notice in the rail's notices bell reports it (which endings count, and the gap, in detail).

## Rules

### R-53E06: Agents act only within their environment

An agent in a sandbox or container session can ask Farhelm to act, but only within its own environment. It reaches no
other host through Farhelm any further than a process anywhere else could, cannot change templates or hosts, and cannot
create another environment. Agents elsewhere can launch environments only behind a card that always asks (R-4DZPF).

Why: so a disposable environment does not become a way into the rest of the fleet.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment,
test:crates/farhelm-helm/src/agent_requests.rs::confined_prompts_reach_only_their_own_environment

### R-JGA9J: Confinement by the arrival entry

The helm decides this as it decides everything else about an agent request.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment,
test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments

### R-C772H: Where confinement is enforced

Beyond R-JGA9J (the helm confines by the arrival entry): the helm enforces the scope in the ordinary owning-helm relay
and adds neither a supervisor-local policy nor a notification for it.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment, review

### R-1XG83: The relay fails closed

Beyond R-C772H (enforcement in the ordinary relay): when no owning helm connection exists, the relay refuses. No
supervisor-local agent restriction is stored.

enforced_by:
test:crates/farhelm-supervisor/src/service/agent_relay.rs::a_request_with_no_helm_link_is_refused_as_no_helm_connected,
review

### R-N4TKJ: What the scope leaves alone

The turned-off agent prompt is R-JWP00.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_prompts_reach_only_their_own_environment, review

### R-A0TVB: Ordinary rules inside the environment

Approval and the environment host's own permission settings apply as on any host.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_requests_still_ask_on_the_environment_hosts_card

### R-Y05PR: An environment host's defaults

The defaults hold until the user changes that host's settings.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_requests_still_ask_on_the_environment_hosts_card,
review

### R-8WQ9G: Creating from inside an environment

`farhelm spawn` creates in the asking session's environment, as it does on any host. `farhelm agent create` creates
there when it names no host, or names the environment's own host by the name its hosts listing reports.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-CH25D: Acting on sessions from inside an environment

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-G6MD5: Deleting a neighbour keeps the environment

Why: the asking session is still in the environment, so the target cannot be its last session.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_delete_with_other_sessions_left_keeps_the_environment,
review

### R-J62NK: Listings from inside an environment

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-6FCWV: Launch choices from inside an environment

The caller can then choose an agent for spawn or create within its environment.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-YJGVF: No clone from inside an environment

The refusal is R-S521F's sentence.

Why: copying a session out of an environment creates a new environment, and a session in the same environment is what
spawn and create are for.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-DFYFM: No template or host verbs from inside an environment

The template verbs are `farhelm agent templates` and the template write verbs. The refusal is R-S521F's sentence.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-FCT4G: Opening links from inside an environment

The environment scope does not restrict it.

enforced_by: review

### R-S521F: The one refusal sentence

The sentence is **Agents in sandbox and container sessions can only act within their own sandbox or container.** It is
the same for every verb, for every refusal of a request that reaches outside the asking agent's own environment.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment

### R-G8KPB: The refusal's surroundings

The ordinary no-helm refusal is R-5910C.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment, review

### R-JQA2H: Ordinary rules from other hosts

Other supported targeted operations keep their existing approval rules. Operations the user starts on such sessions
follow the environments-sandbox-sessions and environments-containers parts.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments,
review

### R-2YMN1: What agents on other hosts cannot do

Only the user deletes or replaces a sandbox or container session from outside that environment.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments

### R-Y6BQB: Environment host entries are out of reach

The entries are session-owned host entries.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments

### R-E9HP7: The disposable host is the environment's own

Restart and Replace here are the internal paths that relaunch the environment's sessions.

enforced_by: review

### R-NEFS8: Cloning an environment session from outside

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing

### R-CPHK4: Recipe templates are the GUI's

Agent template verbs that name a recipe template are refused.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments,
review

### R-VZRF9: Creating with a recipe

The environment is built from that recipe. The container host is named by the display name `farhelm agent hosts`
reports.

Without `--container-host`, a recipe whose base cannot run in a Tensorlake sandbox (R-88WM4) is refused before any card,
whatever state the Tensorlake account is in, and the refusal names that flag and `farhelm agent hosts`.

enforced_by: test:crates/farhelm/src/main.rs::recipe_flags_send_the_environment_verb_and_refuse_placement_mixes,
test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::a_container_only_recipe_without_a_host_names_the_missing_flag

### R-7M02H: Recipe flag combinations

enforced_by: test:crates/farhelm/src/main.rs::recipe_flags_send_the_environment_verb_and_refuse_placement_mixes

### R-V8Z4G: Recipe-target templates

A later template that sets a host replaces an earlier recipe. One that sets only a title leaves the recipe in force. The
refusal applies even on a trusted host and even if the request carries a retry key (R-RWJSJ).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::a_host_flag_cannot_bypass_a_recipe_template,
test:crates/farhelm-helm/src/agent_requests.rs::a_host_template_replaces_a_sandbox_template_below_it

### R-9BKGJ: Where a new-environment launch starts

enforced_by: review

### R-PQX7A: Cloning an environment session

`farhelm agent clone` of a sandbox or container session accepts no `--host` or `--cwd`. It targets the source's recipe
at the source's place (the same Tensorlake or container host), carrying the source's launch and repository intent, and
never a copy of the source's disk. The copy starts in the new environment's home, or in its own checkout of the source's
repository when the source has one. Clone's existing-directory behavior (R-06X43) covers sessions on ordinary hosts
only.

Why: the new environment does not hold the source's disk, so the source's directory need not exist there.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_refuse_what_they_cannot_honor_without_a_card,
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_clone_keeps_a_launch_todays_catalog_would_refuse

### R-Q83K2: No conversation in a new environment

This covers agent create and clone.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_refuse_what_they_cannot_honor_without_a_card

### R-KEW1Q: No keyed environment launches

Why: the key's record would live inside the environment the first attempt created (held by a supervisor that does not
exist until the launch has run), where a retry could not find it before creating a second environment.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_refuse_what_they_cannot_honor_without_a_card

### R-4DZPF: Every new environment asks

The requests that create a new environment are `create --recipe`, a recipe-target template, and a clone of a sandbox or
container session.

Why: it starts a new machine and, for Tensorlake, bills.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing

### R-GHTWC: What the new-environment card shows

The place is Tensorlake or the container host. Otherwise the card shows what any launch card shows (R-PQBQ7). For a
Tensorlake sandbox, the card shows the exact bound machine size (CPU, memory, and disk) enforced at admission, states
that the sandbox bills while running and explains Suspend and last-session Delete consequences, and discloses that
Farhelm may use a billed temporary sandbox at those limits to prepare a snapshot if needed (without building a missing
software snapshot, R-8N38Y). Unbilled container places show neither machine size nor billing/preparation wording.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::an_environment_launch_card_names_the_new_machine_and_its_cost,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::every_kind_shows_exactly_the_old_cards_content,
test:crates/farhelm-helm/src/agent_requests.rs::agent_allow_refuses_a_changed_size_even_with_skip_enabled

### R-VC2HW: Allow is the creation confirmation

The setting is **Create Tensorlake sandboxes without asking**.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task,
test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_tensorlake_launch_needs_no_second_confirmation

### R-YKJJ5: Older UIs cannot show the card

Every new-environment launch (Tensorlake sandbox or container) uses a distinct card kind that windows from before bound
machine size and conditional billed preparation disclosure cannot decode, so an older UI fails closed rather than
offering Allow without showing them.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::environment_launch_cards_fail_an_older_decoder_and_force_allow

### R-9C0RS: The YOLO rule and new environments

enforced_by: review

### R-003Z9: The launch task after Allow

Its progress appears like any other environment launch's.

Coverage: the test pins entry into the launch task after Allow; named progress in the host's attention area is review.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task, review

### R-J2P84: Waiting for the launch

After Allow the helm gives the registered launch task up to thirty minutes to return a result. The command's own relay
budget starts when the request is queued for the helm and includes the ordinary reply allowance, nine minutes for
approval and thirty minutes for the launch. If either wait (the helm's or the command's) ends while the launch is still
running, as the helm's does when the user deletes or replaces the asking session, the command reports an unknown
outcome; the task carries on and the session appears in listings once it exists.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task,
test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_container_launch_answers_with_the_new_session, review

### R-6Y7V6: A launch that fails with nobody waiting

The helm has nobody to answer once the user deletes or replaces the asking session, the asking host's connection to the
helm ends, or thirty minutes pass (R-J2P84). R-W070H says what the notice shows. An environment whose cleanup failed
stays in Hosts with the reason and posts nothing in the bell. Neither does a launch started from the launcher.

Accepted gap: the helm cannot see that the command itself was killed (R-HFCDH), that its wait ran out before the helm's,
or that the connection ended with the answer already on its way. A failure then appears only in host progress and the
log. A helm that quits, or a launch task that crashes, during the launch posts nothing either.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::retiring_the_asking_connection_ends_the_wait_for_an_environment_launch,
test:crates/farhelm-helm/src/agent_requests.rs::a_users_delete_or_replace_ends_the_wait_for_an_environment_launch,
test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::the_environment_route_answers_202_and_a_refused_launch_ends_its_run,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::a_launch_task_that_panics_ends_its_run_without_a_result,
review
