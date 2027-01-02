+++
summary = "Turning launch intent into a launch: the release-owned model catalog and argv compiler (start and resume), workspace-trust policy, custom agents compiled at admission, the templates catalog, conversation-hook consent, composer history; and checkout configuration (where fresh checkouts go, post-clone command, preview resolution, compare_on_save, per-harness agent-trust switches, repository history, the checkout-config CLI)."
depends = ["crates/farhelm-common","crates/farhelm-helm/src/client","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-proto","crates/farhelm-proto/src/launch"]
wire_depends = ["crates/farhelm-helm/src/ui_channel","crates/farhelm-supervisor","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/checkouts"]
implements = ["launcher-flow","launch-agent-options","templates","templates-quick-launch","session-creation","sessions-lifecycle","sessions-restart","agent-integration","checkouts","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-cursor","harness-opencode","harness-custom","harness-shells","agent-cli-core","agent-cli-launch","durability-and-upgrades","direct-agents","agent-cli-approvals"]
implements_rules = ["R-JWFRY","R-SD8RV","R-3YMM2","R-AHFM9","R-09A25","R-AM9XZ","R-C4076"]

[[owns]]
path = "crates/farhelm-helm/src/agent_hook_setup.rs"
tag = "move"
reason = "helm-wide consent attached to each start"

[[owns]]
path = "crates/farhelm-helm/src/checkout_config.rs"
tag = "move"
reason = "(from checkout_config) checkout configuration routes and CLI"

[[owns]]
path = "crates/farhelm-helm/src/custom_agents.rs"
tag = "move"
reason = "custom agent catalog"

[[owns]]
path = "crates/farhelm-helm/src/launches.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/store/repository_history.rs"
tag = "permanent"
reason = "(from checkout_config) repository history table; persistence stays under store/"

[[owns]]
path = "crates/farhelm-helm/src/templates.rs"
tag = "move"
reason = "launch templates API"

[[owns]]
path = "crates/farhelm-helm/src/workspace_trust.rs"
tag = "move"
reason = "workspace-trust policies for launches"

[[owns]]
path = "crates/farhelm/tests/checkout_config_cli.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "docs/github-checkouts.md"
tag = "permanent"
reason = "user documentation of managed-checkout configuration; stays in docs/"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 43 consumer rules (checkout configuration routes, trust and hook switches, the checkout-config command, the compiled launch, custom agents, templates); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "43 rule summaries come to 7.1 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 59 rules (checkout configuration storage, workspace trust, per-harness compilation, catalogs, composer and repository history); splitting needs a module redesign, composer history being the obvious child"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "59 rule summaries come to 9.3 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Launches: intent, compilation and checkout configuration

What the GUI, the command line, the helm's session routes and the supervisors may rely on from the helm's launch side:
the checkout configuration routes and their compare-on-save protocol, the per-agent trust and hook-setup switches, the
`farhelm helm checkout-config` command, the launch the helm compiles and hands to a supervisor, the custom agent catalog
and the templates catalog. The product behavior is in the parts this module implements; a rule here that starts "Beyond
R-..." adds only what this module promises on top of that product rule.

## Summary

**Checkout configuration routes**

- R-8MTQZ: `GET`/`PUT /api/checkout-root` is an ordinary protected route for the nullable global checkout `root`.
- R-HE1RY: `GET`/`PUT /api/hosts/{id}/checkout-root` answers 404 for an unknown host; GET returns the host's `root` and
  the global `default`; PUT compares and writes only the host override.
- R-4DY22: Both checkout-root routes validate only the shape of a path, without contacting a host.
- R-TA02J: `GET`/`PUT /api/checkout-post-clone` takes a required nullable `command`: null unsets, an empty string
  disables, nonempty text is stored verbatim.
- R-EHXBD: The post-clone handler enforces the shared 16 KiB cap before writing and refuses with a visible 400 that does
  not quote the command.
- R-1WJR2: Folder and command GETs advertise `compare_on_save`; a client then sends `expected`, and the helm validates
  the proposal first and returns 409 if comparison then fails, leaving value and revision intact.
- R-84YGE: A PUT without the comparison is the original unconditional write, so older clients and older helms stay
  compatible.
- R-T3Q5M: The helm compares the exact stored field and writes in one SQLite transaction, so a CLI write cannot land in
  between.
- R-A4ATZ: Only the saved field is compared: a change elsewhere in checkout configuration does not invalidate its base.
- R-XVKZ7: Host settings expose only the checkout root override; the effective root resolves from the current global
  default at launch and is never copied when a host is added.
- R-CJ6D3: Configuration reads for Settings and the command line report the stored values and their inheritance, not the
  session-owned `~` fallback.
- R-XQDY3: `POST /api/github-checkout-preview` has the target supervisor expand the root and propose the exact
  destination without writing; replies carry the revision and claim, never the post-clone command.
- R-8X4TX: A launch into a new environment can be admitted before the environment has a host row or a checkout folder.
- R-0BE97: The launch history reply carries the authenticated checkout configuration revision and an effective
  checkout-folder setup flag for the verified destination.
- R-HZ6W7: `GET /api/github-repositories` returns the helm's 100 most recent distinct managed-checkout repositories in
  admission order, with no destination parameter and no supervisor request.

**Agent trust and hook-setup switches**

- R-P8B0C: The Codex, Muse, Pi, Antigravity (TUI) and Grok Build trust switches are independent checkout settings that
  default off and leave the path-preview revision unchanged. Both Codex variants use the same switch.
- R-FTYYM: `GET /api/checkout-claude-trust` returns `enabled` and `hint_dismissed`; its PUT takes only an `enabled`
  bool.
- R-F6ZGS: Protected `GET`/`PUT /api/checkout-agent-trust/{harness}` exposes one harness's switch and its dismissal. The
  two Codex variants share both, as do the two Claude variants. The original Claude route keeps its exact request body
  and reply.
- R-VX02Y: `GET`/`PUT /api/checkout-spare` exposes only an explicit `enabled` boolean through the protected
  owned-mutation router. Writes announce invalidation and keep the path-preview revision. Turning it off starts a
  best-effort discard on connected hosts without delaying the reply (parallel sends, recheck on re-enable and failure
  logging in detail).
- R-A8EQ9: `POST /api/hosts/{id}/checkout-cache/clear` clears one connected host's cached repositories as a protected
  owned mutation with no agent verb. It answers 404 for an unknown host and 409 naming any non-connected state, without
  dialing or resuming, and waits at most `HOST_REPLY_BOUND`. At the bound it answers 504 saying the cache may still be
  cleared (late failures and dispatch checks in detail).
- R-1MZQ5: The helm stores an off-by-default hook-setup switch per agent (Grok, Antigravity (TUI)) behind
  `GET`/`PUT /api/agent-hook-setup/{kind}`; the shared dismissal is a separate preference.
- R-RFSYZ: A supervisor older than protocol 51 applies a Claude launch's trust in a fresh checkout without recording it,
  so archiving that checkout leaves the trust entry behind (known gap).

**The checkout-config command**

- R-XXY10: The checkout configuration command opens only an existing database at the current schema; it never creates
  missing state or migrates a database another process owns.
- R-YBCRR: Beyond R-XXY10 (no new state, no migration), `farhelm helm checkout-config` never creates target directories
  or runs the post-clone command.
- R-QCSJ1: An empty post-clone command set for a host through checkout-config explicitly disables inheriting the global
  command.

**The compiled launch**

- R-NZB2S: Launch compilation is a function of the selection alone, so the YOLO guard can reproduce stored commands
  exactly.
- R-JB7V7: Nothing derives a resume command: the helm composes an agent launch's start and resume, a command launch
  carries its own, and a legacy session keeps its stored one.
- R-DHX8N: The helm composes an agent start command with `{farhelm_args}` last and, for agent types with conversation
  reporting, a resume command of the start choices, the resume selector, then `{farhelm_args}`; in both, only a bare
  `--` in Custom flags and the words after it follow `{farhelm_args}`, so Restart sends those words again (accepted,
  detail). OpenCode gets no resume command. A directly integrated agent's start command has no `{farhelm_args}` and it
  gets no resume command (detail).
- R-KXBBT: `{farhelm_args}` sits where the previous release appended Farhelm's arguments, so an upgraded session and a
  new one spawn alike, except that a new launch puts it before a bare `--` in Custom flags (R-DHX8N).
- R-0BF8P: A named conversation start travels as a transient `NamedConversationStart { conversation, argv }`; the raw
  conversation stays out of `LaunchSelection`, composer history and templates.
- R-X51GJ: The helm serves the release model catalog at `GET /api/launch-catalog`: each model's family, harness, latest
  marker and accepted efforts.
- R-6YCB0: One JSON string representation covers built-in effort levels and custom effort text.

**Custom agents**

- R-128QJ: Authenticated CRUD under `/api/custom-agents` updates the pushed `Collection::CustomAgents`, which the
  desktop uses for the editor and the agent's current name; a create refuses a reserved ID, and a save of an existing
  registration checks only the ID's shape (detail).
- R-8B4V6: A registered custom agent (`LaunchHarness::Custom`) is compiled once, at launch admission, as literal argv
  with its optional model and effort.
- R-H36J6: The custom agent ID travels with the launch selection, and a template may store it as part of its agent
  choice.
- R-1V5XT: A custom agent's remembered wrapper prefix lives on its catalog row; its launch writes only that
  registration's prefix, in the transaction that records the launch.

**Templates catalog**

- R-HQ281: GUI template writes are `PUT /api/templates/{name}` (create or replace, last write wins, no version check)
  and DELETE, both with a stored name holding `/` or `\` in the query instead (detail). `POST /api/template-rename`
  saves the draft and moves the quick-launch mark and number key atomically. It refuses equal names, an invalid new name
  or an invalid draft shape (400), then a missing source (404) or a taken destination (409). `GET /api/templates` lists
  templates by name.
- R-TQZ9Q: Template JSON omits untouched fields; an explicit null resets model, effort, permissions or resume command
  and means no wrapper prefix; agent type, host, destination and session name have no reset.
- R-E1FN4: A session name's `name_kind` is `base` or `fixed` (absent means base); writers refuse a kind without a name
  and never store or reply base; a name-only agent edit keeps the kind.
- R-4X5BZ: Template field decoding refuses unknown fields, so a misspelled field is an error rather than a silently
  ignored edit, and an older peer's decoder refuses a template carrying a field it does not know.
- R-2ZF2Q: The retired `workspace_trust` template field stays readable but is ignored on apply, dropped on every save,
  cleared by the editor and never offered by Save as template.
- R-MDN9D: The template store's shape check covers a non-empty name of at most 128 bytes without surrounding spaces or
  control characters, fields within 64 KiB, and standalone unquoted placeholders. A field selecting or declaring Cursor
  or old Grok (R-WQSFF, R-SN1KA), or a command template declaring an undeclarable agent (a shell per R-8TXJ4 or a
  directly integrated agent per R-YHNGN), fails it. Save-time value checks run ahead of it (detail).
- R-QWZHF: An agent's template writes use the same store path as the GUI's, with a precondition and refusals of their
  own. Before approval the merged template must pass the shape check and the shared value check, even for a
  shortcut-only edit, so one that still holds Cursor, old Grok or a setting that does not fit is refused (R-WQSFF,
  R-SN1KA, R-WVMVV).
- R-Y9CTY: New-name checks (whitespace, `/` and `\`) are separate from the stored-shape check, which stays permissive so
  historical names holding them still save and delete undo can recreate them (where each check runs in detail).

## Rules

### R-8MTQZ: The global checkout-root route

The route is ordinary in that it is protected by device authentication like any other configuration route, and it reads
and writes only the nullable global `root`.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::get_exposes_only_global_root,
test:crates/farhelm-helm/src/checkout_config.rs::route_requires_authentication_and_explicit_root,
test:crates/farhelm-helm/src/checkout_config.rs::put_sets_clears_and_invalidates_changed_values

### R-HE1RY: The per-host checkout-root route

The route checks that the host exists (404 if it does not). Its GET returns the host's stored `root` alongside the
global `default`; its PUT compares and writes only the host override.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::unknown_host_get_and_put_return_not_found,
test:crates/farhelm-helm/src/checkout_config.rs::get_separates_override_from_default_and_hides_hooks,
test:crates/farhelm-helm/src/checkout_config.rs::host_folder_save_and_clear_compare_only_the_override

### R-4DY22: Checkout-root routes validate shape only

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::put_sets_and_clears_disconnected_host_without_changing_other_settings,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_root_validation_rejects_relative_and_tilde_user_paths

### R-TA02J: The post-clone command route

The all-hosts post-clone command has its own protected route with a required nullable `command`. Null means unset, an
empty string means explicitly disabled, and nonempty text is stored verbatim.

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::states_round_trip_without_exposing_or_changing_host_overrides,
test:crates/farhelm-helm/src/checkout_config.rs::post_clone_compares_unset_and_disabled_as_distinct_values,
test:crates/farhelm-helm/src/checkout_config.rs::authentication_and_exact_body_are_required

### R-EHXBD: The post-clone cap

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::cap_refusal_preserves_configuration_revision_and_feed,
review

### R-1WJR2: Compare on save

The checkout folder and post-clone command GET replies advertise `compare_on_save`. When it is advertised, the client
includes `expected` in the matching PUT beside the proposed `root` or `command`; a null base expects an unset field. The
helm validates the proposed value first, then returns 409 if the comparison fails. A refusal leaves the value and the
revision intact.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::a_stale_global_folder_save_cannot_overwrite_a_cli_edit,
test:crates/farhelm-helm/src/checkout_config.rs::put_refusal_preserves_root_and_revision,
test:crates/farhelm-helm/src/checkout_config.rs::post_clone_compares_unset_and_disabled_as_distinct_values

### R-84YGE: Saves without the comparison

The embedded helm and the desktop app come from the same build.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::put_sets_clears_and_invalidates_changed_values, review

### R-T3Q5M: Compare and write in one transaction

For these saves the helm compares the exact stored field against the base and writes within the same SQLite transaction,
so a command-line write cannot slip between the check and the save.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::a_stale_global_folder_save_cannot_overwrite_a_cli_edit,
review

### R-A4ATZ: Only the saved field is compared

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::host_folder_save_and_clear_compare_only_the_override

### R-XVKZ7: Host settings show only the root override

Beyond R-78J8P (the default checkout folder resolves at launch and is never copied into a host when it is added) and
R-CNYS2 (per-host post-clone overrides are command-line only): a host's settings expose only the checkout root override,
and the effective root keeps resolving from the current global default at launch.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::get_separates_override_from_default_and_hides_hooks,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_host_overrides_win_per_field_while_null_inherits

### R-CJ6D3: Reads report what is stored

The session-owned `~` fallback (R-SS01H) is a resolution default, not a stored value, so reads do not report it.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::get_separates_override_from_default_and_hides_hooks,
review

### R-XQDY3: The checkout preview route

Beyond R-1NYXP (configuration and preview create nothing): `POST /api/github-checkout-preview` asks the target
supervisor to expand and canonicalize the configured root and propose the exact destination, without writing it. Replies
include the configuration revision and the installation/incarnation claim, and never the post-clone command.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_preview_resolves_the_stored_root_and_passes_the_supervisor_answer_through,
test:crates/farhelm-helm/src/sessions_tests.rs::a_preview_with_a_stale_incarnation_is_refused_before_any_frame, review

### R-8X4TX: Environment launches before a host exists

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_recipe_checkout_binds_its_new_machine_preview_before_one_create

### R-0BE97: Launch history carries the checkout revision

The GUI launcher relies on both fields.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::launch_history_reports_the_effective_checkout_folder_requirement,
test:crates/farhelm-helm/src/sessions_tests.rs::a_launch_history_reply_decodes_on_the_client

### R-HZ6W7: The repository list

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::github_repository_rest_preserves_recents_offline,
test:crates/farhelm-helm/src/store/repository_history.rs::github_repo_history_evicts_the_oldest_distinct_repository

### R-P8B0C: Per-agent trust switches

Beyond R-83YSA (the Codex, Muse and Pi Settings pages each offer their own off-by-default trust switch): the helm stores
independent `codex_trust`, `muse_trust`, `pi_trust`, `antigravity_trust` and `grok_trust` checkout settings (Antigravity
(TUI) and Grok Build also have a nullable hint dismissal) beside the existing per-agent preferences. Each defaults off,
and changing one leaves the path-preview revision unchanged. Terminal Codex and Codex (Farhelm) both read `codex_trust`.

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::agent_trust_routes_are_independent_and_keep_claude_compatibility,
test:crates/farhelm-helm/src/checkout_config.rs::agent_trust_schema_upgrade_persists_and_tolerates_rewound_fixtures,
test:crates/farhelm-helm/src/checkout_config.rs::grok_trust_and_hint_migrate_from_schema_121

### R-FTYYM: The Claude trust route

The route is protected.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::claude_trust_http_setting_and_shared_hint_contract

### R-F6ZGS: The per-harness trust route

`codex` and `codex-direct` address the same setting and hint dismissal. So do `claude` and `claude-direct` for Claude.
Only terminal Codex and terminal Claude show their respective hints.

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::agent_trust_routes_are_independent_and_keep_claude_compatibility

### R-VX02Y: The spare-checkout route

The helm asks the hosts at the same time, so a slow one does not hold up the others (R-AHFM9). It checks the switch
again just before each send and skips the host if the switch is on. A change after that check can still meet a discard
already on its way, which costs only the ready checkout. For the reason R-9D6XX gives, a failed request is only logged,
bounded and escaped (R-BN9KY). What a host could not remove is in its own log (R-FMJAG).

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::spare_http_choice_is_global_typed_and_invalidates_without_changing_paths,
test:crates/farhelm-helm/src/checkout_config.rs::switch_off_reaches_each_connected_host_without_waiting,
test:crates/farhelm-helm/src/checkout_config.rs::reenable_skips_discard_and_clear_bounds_host_errors, review

### R-A8EQ9: Clearing a host's cached repositories

Past the bound the helm answers 504 and says the cache may still be cleared. The helm logs a request that then fails,
bounded and escaped (R-BN9KY). Repositories a late sweep could not clear are in that host's supervisor log (R-FMJAG).
Neither raises a bell notice. The request takes no provisioning lock (R-09A25). There is no host incarnation check as
for Trash (R-P28Q5), since this names no entries from an earlier listing and what it removes can be downloaded again. A
session-owned host is accepted. Only Settings leaves it out.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::cache_clear_requires_a_connected_host,
test:crates/farhelm-helm/src/checkout_config.rs::cache_clear_timeout_keeps_activity_until_the_reply,
test:crates/farhelm-helm/src/checkout_config.rs::reenable_skips_discard_and_clear_bounds_host_errors, review

### R-1MZQ5: Hook-setup switches

Beyond R-KPPX6 (hook setup for Grok and Antigravity (TUI) is opt-in per agent): the helm saves an off-by-default switch
for each of the two agents in `checkout_config` and exposes one `GET` and `PUT /api/agent-hook-setup/{kind}` setting per
agent. Antigravity (Farhelm) needs no hooks. The launcher prompt's and session hint's shared dismissal is a separate
sparse preference per agent.

enforced_by:
test:crates/farhelm-helm/src/agent_hook_setup.rs::hook_setup_routes_keep_each_agent_and_its_dismissal_independent,
test:crates/farhelm-helm/src/agent_hook_setup.rs::hook_setup_schema_95_requires_new_consent_and_persists_it

### R-RFSYZ: Old supervisors leave a Claude trust entry

A supervisor older than protocol 51 reads the missing post-clone trust field as no trust and still applies a structured
Claude launch's trust, but without recording it for removal. Until that supervisor updates, a Claude launch into a fresh
checkout on it leaves a trust entry that archiving the checkout does not remove.

enforced_by: review

### R-XXY10: The command opens only a current database

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::checkout_open_existing_refuses_older_schema_without_migrating,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_open_existing_never_creates_the_database,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_config_refuses_newer_schema_for_show_and_mutation

### R-YBCRR: What checkout-config never does

enforced_by:
test:crates/farhelm/tests/checkout_config_cli.rs::checkout_config_absent_state_dir_fails_without_creating_it,
test:crates/farhelm/tests/checkout_config_cli.rs::checkout_config_absent_database_fails_without_creating_it,
test:crates/farhelm/tests/checkout_config_cli.rs::checkout_config_refuses_older_schema_without_migrating, review

### R-QCSJ1: An empty host post-clone command disables inheritance

It does not mean unset.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::checkout_empty_post_clone_override_disables_a_global_hook

### R-NZB2S: Compilation depends only on the selection

Compilation of a launch depends only on the selection, with the derived trust field filled in (R-XAPXM), and reads no
settings.

enforced_by: test:crates/farhelm-helm/src/launches.rs::stored_trust_replacement_matches_current_composition, review

### R-JB7V7: Nothing derives a resume command

No component derives a resume command from a start command.

enforced_by: test:crates/farhelm-helm/src/launches.rs::every_agent_type_composes_start_and_resume_with_farhelm_args,
review

### R-DHX8N: Composed start and resume commands

Each harness's resume selector is R-Q5K2X's: OMP's resume command, for example, is the start command's choices followed
by `--resume <verified-absolute-file>`. Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm) speak their
protocols on their standard streams. Their start commands have no `{farhelm_args}` and they have no resume command.
Farhelm sends instructions and the conversation to resume over the protocol (R-TW6AZ, R-T1NJW, R-ZH1FF).

Accepted: words after a bare `--` in Custom flags, such as a standing first instruction, are part of the launch, so
every Restart passes them to the agent again, normally together with the conversation it resumes. The agent may take
them as a new message or refuse to resume. They are the user's own words, and Farhelm passes them on without
interpreting them. A session's initial prompt is separate and never repeated (R-P62NG).

enforced_by: test:crates/farhelm-helm/src/launches.rs::every_agent_type_composes_start_and_resume_with_farhelm_args,
test:crates/farhelm-helm/src/launches.rs::custom_delimiter_keeps_every_farhelm_argument_in_options,
test:crates/farhelm-helm/src/launches.rs::antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data,
test:crates/farhelm-helm/src/launches.rs::codex_direct_compiles_and_replaces_only_the_trust_override

### R-KXBBT: Where Farhelm's arguments go

Beyond R-XMAS1 (a legacy session's Farhelm arguments go where the previous release added them): the placeholder's
position matches what the previous release appended. The exception is a new launch whose Custom flags contain a bare
`--`: there it goes before the `--` (R-DHX8N).

enforced_by: test:crates/farhelm-helm/src/launches.rs::custom_delimiter_keeps_every_farhelm_argument_in_options, review

### R-0BF8P: Named starts are transient input

`NamedConversationStart` is a transient input beside `with` and the ordinary create inputs. The client's raw
`conversation` never enters `LaunchSelection`, composer history or templates.

enforced_by: test:crates/farhelm-helm/src/launches.rs::named_start_uses_resume_argv_without_storing_the_selector,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_create_runs_once_and_reports_identity_without_changing_saved_launch

### R-X51GJ: The release model catalog

The catalog is owned by `crates/farhelm-helm/src/launches.rs` and ships with the release.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::composer_catalog_and_history_routes_serve_helm_owned_choices,
test:crates/farhelm-helm/src/launches.rs::each_catalog_family_has_one_latest_per_harness

### R-6YCB0: One representation for efforts

enforced_by: review

### R-128QJ: The custom agent catalog routes

A create refuses a reserved ID; a save of an existing registration checks only the ID's shape (R-7K330).

enforced_by: test:crates/farhelm-helm/src/custom_agents.rs::the_catalog_keeps_registration_ids_stable,
test:crates/farhelm-helm/src/custom_agents.rs::a_registration_whose_id_became_a_built_in_word_stays_editable, review

### R-8B4V6: Custom agents compile at admission

Plain Restart and capture use the saved launch even after the helm edits or deletes its registration; Restart with
recompiles using the current registration (R-H4WEE).

enforced_by: test:crates/farhelm-helm/src/launches.rs::custom_agent_compiler_pins_the_wrapper_contract,
test:crates/farhelm-helm/src/sessions_tests.rs::a_recipe_create_carries_the_admitted_custom_agent_snapshot

### R-H36J6: The custom agent ID in selections and templates

enforced_by: review

### R-1V5XT: A custom agent's remembered wrapper prefix

Beyond R-XTM9M (a wrapper prefix is remembered separately for each registered custom agent): the prefix lives in
`custom_agents.remembered_wrapper_prefix`, not in the `remembered_wrapper_prefixes` map, whose one `custom` key every
registration shared. A launch of a custom agent writes only that registration's prefix, in the same transaction that
records the launch, and leaves the built-in entries alone. The preferences projection lists the rows' prefixes as
`remembered_custom_wrapper_prefixes`, keyed by ID.

enforced_by: test:crates/farhelm-helm/src/store.rs::custom_agent_wrappers_are_remembered_per_registration,
test:crates/farhelm-helm/src/sessions_tests.rs::a_custom_agent_create_remembers_its_wrapper_for_that_registration

### R-HQ281: Template routes

Beyond R-RDBA3 (last write wins for `PUT` and `DELETE`), the GUI creates or replaces a template with `PUT` (no version
check) and deletes it with `DELETE /api/templates/{name}`. A name holding `/` or `\`, which only an older or imported
template can have (R-G1759), travels as `PUT` or `DELETE /api/templates?name=`, because the UI channel refuses a path
segment that encodes a separator (R-B39R9). Both forms do the same.

Renaming uses `POST /api/template-rename` with a strict JSON `RenameTemplateRequest { from, to, fields }`, so historical
`from` names holding `/` or `\` need no query form. The route refuses `from == to`, an invalid new name (R-Y9CTY), or an
invalid template shape (R-MDN9D) with 400. It strips retired `workspace_trust` (R-2ZF2Q) and explicit `base` `name_kind`
(R-E1FN4). In one immediate SQLite transaction it requires `from` to exist (404) and `to` to be unused (409), writes
`to`, deletes `from`, and moves `from`'s quick-launch mark and number key to `to` (freeing any stale key on `to` when a
key moves, R-W02KS). It replies 200 with the normalized `LaunchTemplate`.

enforced_by: test:crates/farhelm-helm/src/templates.rs::templates_are_put_listed_and_deleted_by_name,
test:crates/farhelm-helm/src/templates.rs::a_name_with_a_separator_is_put_listed_and_deleted_by_query,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_template_name_with_a_slash_passes_the_channel_in_the_query,
test:crates/farhelm-helm/src/templates.rs::template_rename_saves_the_normalized_draft_even_from_a_legacy_name,
test:crates/farhelm-helm/src/templates.rs::template_rename_refuses_invalid_requests_and_stale_names,
test:crates/farhelm-helm/src/templates.rs::template_rename_leaves_the_name_rename_usable,
test:crates/farhelm-helm/src/ui_channel_tests.rs::template_rename_pushes_the_catalog_and_shortcuts_before_reply,
test:crates/farhelm-helm/src/ui_channel_tests.rs::template_rename_over_http_reaches_an_idle_connected_ui,
test:crates/farhelm-helm/src/store.rs::rename_frees_a_stale_key_on_the_destination,
test:crates/farhelm-helm/src/store.rs::rename_rolls_back_when_moving_the_key_fails

### R-TQZ9Q: Absent, set and null template fields

Beyond R-ATHWC (the wrapper prefix's three states): a field a template leaves out is absent from the JSON. For the
agent-launch choices that have a default (model, effort, permissions) and for the resume command, an explicit `null`
means "reset to the default", which is how a template clears a choice rather than only setting one. The wrapper prefix
follows the same absent/set/null shape, but its `null` means no prefix, overriding a remembered one. The agent type,
host, destination and session name have no reset: a template sets them or leaves them alone.

enforced_by:
test:crates/farhelm-proto/src/launcher.rs::template_json_keeps_absent_and_null_apart_and_refuses_unknown_fields,
test:crates/farhelm-helm/src/launches.rs::a_saved_opencode_template_can_reset_to_explicit_yolo, review

### R-E1FN4: The session name's kind

Beyond R-FVC4K (the saved name kind, and refusal of a kind without a session name): writers validate that a kind has a
name, then omit base from both storage and the save reply, which keeps existing JSON valid without a database migration.
Only fixed adds a stored field. The shared application function carries name and kind together.

enforced_by: test:crates/farhelm-helm/src/templates.rs::template_name_base_is_absent_in_reply_and_storage, review

### R-4X5BZ: Template fields are strict

Template fields travel inside agent control replies, so an older peer's strict decoder refuses a new field rather than
ignoring it; a template card carrying a prompt likewise fails an older decoder without a new kind.

enforced_by:
test:crates/farhelm-proto/src/launcher.rs::template_json_keeps_absent_and_null_apart_and_refuses_unknown_fields,
test:crates/farhelm-helm/src/templates.rs::a_template_write_with_a_bad_name_or_field_is_refused

### R-2ZF2Q: The retired workspace-trust field

Beyond R-5YPHQ (an older template's trust field is ignored and omitted on every save, duplicate and delete undo
included): the field remains in `TemplateFields`. The Templates editor clears it in its draft and on delete undo.

Why: old records stay usable without their trust choices bypassing the trust setting on the agent's Settings page.

enforced_by: test:crates/farhelm-helm/src/templates.rs::template_saves_drop_legacy_trust_from_reply_and_storage, review

### R-MDN9D: The template save check

Beyond R-1EEKC, the store's shape check validates name, field size and placeholder placement (refusing quoted
placeholders or placeholders joined to other text), refuses any field selecting or declaring a retired agent (Cursor,
R-WQSFF; old Grok, R-SN1KA), and refuses a command template (explicit Command kind or any command field set) declaring
an agent type that cannot be declared on a command launch (shells per R-8TXJ4 and directly integrated agents such as
Antigravity (Farhelm) per R-YHNGN). The app and agent writes check other field values before this (R-QWZHF, R-A2R2Q).
The store does not, so Delete with Undo can restore a template stored before those checks, as R-Y9CTY does for names.
Whether a partial template fits the launch it ends up in is decided on application. Placeholder counts and requirements
that depend on the assembled launch belong to launch admission.

enforced_by: test:crates/farhelm-helm/src/templates.rs::a_template_write_with_a_bad_name_or_field_is_refused,
test:crates/farhelm-proto/src/launcher.rs::template_save_checks_text_without_tightening_storage,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_stored_template_with_bad_save_values_is_deleted_with_undo,
test:crates/farhelm-helm/src/templates.rs::template_put_refuses_bad_placeholder_placement_without_writing,
test:crates/farhelm-helm/src/templates.rs::saved_cursor_templates_stay_readable_until_repaired_or_deleted,
test:crates/farhelm-helm/src/templates.rs::saved_grok_templates_stay_readable_until_repaired_or_deleted,
test:crates/farhelm-proto/src/launcher.rs::the_save_check_refuses_what_a_command_template_cannot_declare,
test:crates/farhelm-helm/src/templates.rs::template_put_refuses_an_undeclarable_command_agent_without_writing,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_writes_refuse_an_undeclarable_command_agent_before_any_card,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval

### R-QWZHF: Agent template writes

Beyond R-EAS4J (an agent's template write lands only on the template its approval card showed): the precondition and the
agent-only refusals sit on top of the GUI's store path.

`agent template edit` accepts `--no-quick-launch`, `--no-key` or a field clear alone (R-2AB7P, R-WVMVV), but saves the
template and its bindings together (R-M2T0G). Omitting `--agent` keeps the saved choice, so a Cursor or old Grok
template still fails (R-WQSFF, R-SN1KA). Clicking the lit bolt in Templates clears only the preference (R-KXXMT,
R-W7W3F).

enforced_by: test:crates/farhelm-helm/src/store.rs::conditional_template_writes_refuse_any_other_template,
test:crates/farhelm-helm/src/templates.rs::conditional_template_save_keeps_raw_legacy_precondition,
test:crates/farhelm-helm/src/agent_requests.rs::clearing_a_cursor_templates_quick_launch_mark_requires_a_valid_agent_edit,
test:crates/farhelm-helm/src/agent_requests.rs::clearing_an_old_grok_templates_quick_launch_mark_requires_a_valid_agent_edit,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_clear_only_the_requested_choices

### R-Y9CTY: Where new names are checked

Beyond R-G1759 (creating or renaming refuses whitespace, `/` and `\` while existing names holding them stay usable): the
Templates editor checks only when the name changes, Save as template always checks, `POST /api/template-rename` checks
`to` (leaving `from` permissive so historical names can be renamed away), and the agent template-create branch checks
before approval. The shared store and collision checks stay permissive.

Why: so historical names holding them still save unchanged and delete undo can recreate them.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::new_template_names_are_words_without_rejecting_stored_names,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_create_refuses_whitespace_but_edit_preserves_legacy_names,
test:crates/farhelm-helm/src/templates.rs::template_rename_refuses_invalid_requests_and_stale_names, review
