# Launches: internals

Rules for changing how the helm stores checkout configuration and trust switches, folds workspace trust into a launch,
compiles each harness's argv, keeps the model and custom agent catalogs, stores templates, and keeps composer and
repository history. Most of the code is in `crates/farhelm-helm/src/launches.rs`,
`crates/farhelm-helm/src/checkout_config.rs`, `crates/farhelm-helm/src/workspace_trust.rs`,
`crates/farhelm-helm/src/custom_agents.rs` and `crates/farhelm-helm/src/templates.rs`; composer history's tables live in
the helm store (`crates/farhelm-helm/src/store.rs`, `crates/farhelm-helm/src/store/repository_history.rs`).

## Summary

**Checkout configuration storage**

- R-0ME9H: Checkout settings are global with per-host overrides and a monotonically increasing revision; effective
  settings are read in one SQLite snapshot.
- R-C20VT: On adoption, checkout configuration stays with the registry row and history stays with the installation
  identity.
- R-5CHCC: Setup eligibility, destination preview and checkout creation use the same effective checkout settings for a
  host.
- R-SS01H: A session-owned host with no configured root uses `~`, expanded by the target supervisor.
- R-2AWF0: Revision checks and frozen supervisor launch specs keep an accepted preparation and its retries on the
  post-clone command accepted with it.
- R-R7YAP: The serving future owns one serial three-second checkout-revision observer, started before readiness; a
  change publishes fleet invalidations and a failed read keeps the last observation.
- R-Q87WE: The revision watcher publishes invalidations for both HTTP and CLI checkout-configuration writes.
- R-7D4TV: A fresh managed checkout freezes the whole resolved launch, trust included, in its create fingerprint.
- R-CHPVY: The global `checkout_config.keep_spare` defaults to true for fresh and upgraded databases and is resolved
  with root, hook and trust settings in one read, then frozen per create.

**Trust switch storage**

- R-VGJG0: The helm stores `checkout_config.claude_trust` (default false) and the nullable
  `preferences.claude_trust_hint_dismissed`.
- R-AWZFT: Retained checkout requests keep serializing `claude_trust` (a fingerprint input); new requests omit it and
  the supervisor takes trust from the launch.
- R-YW7E3: The Claude trust setting does not bump the checkout preview revision; its writes publish ordinary
  invalidation hints.
- R-RPWDP: Trust switches save through their own configuration routes and hint dismissals as sparse preference writes;
  the GUI queues neither, and a pending dismissal shows only as R-8WHZV says.

**Workspace trust in a compiled launch**

- R-XAPXM: For a new composition the helm resolves destination trust in the selection, and in the commands where trust
  is a flag, before approval or dispatch. The compiler can reproduce a built-in launch from that selection without
  reading settings. Trust edits on saved launches preserve the other arguments (R-JW1F1).
- R-X4VC4: The helm derives workspace trust when composing: disposable destinations enable it where the harness supports
  it, other destinations use the agent's Settings switch. The Codex variants share one switch and the Claude variants
  share another. Claude (Farhelm) requires an eligible host and the switch on (R-MGFDA).
- R-416A7: Before enabling automatic trust, the helm checks Custom words for the harness's own trust options and, if it
  finds one, omits its own trust override (best effort; recognized forms in detail).
- R-SQ1VK: Pi's trust classifier covers selections that carry Custom words; fresh structured Pi launches only offer
  YOLO.
- R-HZQNR: Terminal Codex gets trust through the per-session profile. Codex (Farhelm) gets a `-c` override for the
  resolved cwd. Omitted trust adds neither override. Codex can then save trust for a project with no saved choice.
- R-NCWN2: Muse trust true adds `--trust-workspace`; false adds no flag and cannot undo trust granted by `--yolo` or
  vendor settings (accepted gap).
- R-K0V5Y: Pi trust true adds `--approve` and false adds `--no-approve`, independent of Pi's YOLO tool mode.
- R-Q3STY: The trust-false compile branches remain only for old stored launches (plain Restart and Replace included);
  new composition uses true or omits the field. An earlier helm's terminal Codex marker is recognized only to remove it
  when a stored launch's trust changes, or to refuse that change when the marker disagrees with the recorded choice.
- R-BK5AV: Antigravity (TUI) trust true adds `--settings` with a canonical-directory JSON slot the supervisor fills, for
  plain folders and managed checkouts alike.
- R-72T7N: The compiler puts trust options, the conversation selector and `{farhelm_args}` before a bare `--` in Custom
  flags, on every harness.
- R-B6R2W: Editing a stored launch's trust choice keeps its literal Custom tail and the placement of the selector and
  `{farhelm_args}` already saved for that session. Codex (Farhelm) requires the whole saved command to be reproducible.

**Per-harness compilation**

- R-YC8TH: OpenCode is structured-only: a verified Zen catalog, an omitted model means its configured default, bare
  custom names become `opencode/<model>`, and YOLO is `--auto`.
- R-BW4QS: OpenCode has an empty effort vocabulary, the generic activity classifier and no resume template, so Farhelm
  claims no effort or conversation-lifecycle contract for it.
- R-S701A: A saved Cursor launch retains the Generic integration with no resume or capture. The helm refuses new Cursor
  choices and declarations before compilation.
- R-KAHKF: Bash and Zsh run `bash`/`zsh` from PATH after the ordinary launch setup; their Farhelm argument slot stays
  empty and they get no resume command or agent option.
- R-EQPCN: Grok's dedicated agent kind keeps its ownership policy across helm and supervisor storage; status comes from
  the generic classifier and conversation capture from its reporter.
- R-YPZ4N: Antigravity (TUI) launches `agy` with optional `--model`/`--effort`, new requests default to `--mode auto`,
  YOLO is `--dangerously-skip-permissions`, Custom uses the submitted words, and named starts and Restart use
  `--conversation`.
- R-TW6AZ: Antigravity (Farhelm) compiles to `agy acp` after any wrapper prefix, plus `--dangerously-skip-permissions`
  for YOLO; model, effort and Guarded mode stay in the stored selection, an initial prompt or named conversation travels
  with the create and is never stored in the launch, and the supervisor applies all of them over the protocol.
- R-ZH1FF: Codex (Farhelm) compiles to `codex --no-daemon app-server --listen stdio://` after any wrapper prefix, plus
  the trust override when enabled. Model, effort, permission mode and reviewer stay in the selection. Before approval
  and at admission, refuse a Farhelm Codex endpoint on the host or its recipe. Claude endpoints and GitHub tokens have
  no bearing on this check. The supervisor checks delivered settings again at spawn.
- R-T1NJW: Claude (Farhelm) compiles to `node -- {claude_adapter}` after the wrapper prefix for both Guarded and YOLO.
  Only the supervisor fills the single adapter argument. Model, effort and permissions stay in the selection.
- R-Y5W0R: An explicit OMP model compiles to `omp --provider openrouter --model <id>` with the ID as one verbatim argv
  element; an omitted model passes no model or provider flag (accepted gap in detail).
- R-RW6WD: An omitted OMP permission means Guarded for new launches; older stored OMP launches without one keep their
  historical YOLO meaning.
- R-DQ8F0: Muse's resume command adds `resume {conversation}`, keeping the composed permission flags and wrapper prefix.
- R-JXPGW: Older stored Muse agent launches gain hooks through their existing `{farhelm_args}` (except with a bare `--`
  in Custom flags, R-Q6EV7) but keep their missing resume command and offer `NoResumeCommand` until recreated; there is
  no backfill or migration.

**Named starts**

- R-5JQT6: The helm validates a named selector with the same per-agent check as the supervisor (an ID, or a session file
  with its longer limit, R-Q5V18) and fills the ordinary resume templates through `fill_slots`, without parsing captured
  locator provenance. A direct launch keeps its start argv. The supervisor checks Codex (Farhelm) capture.
- R-DV4XK: Muse named starts use its ordinary `resume <uuid>` template; a Muse fallback suffix remains only for older
  stored launches with no resume command.
- R-96WEK: OpenCode gets a one-time `--session` named-start suffix in the helm only. Its ordinary resume stays absent.
- R-XZ82Q: Exhaustive per-harness facts say whether a named start is offered, takes a session file, can report
  afterwards, and what its identifier field is called; surrounding UI copy stays in the UI composer.
- R-VFZYM: A custom agent's named start takes the one-time `AgentVerb::Create.conversation` selector and the same resume
  flag as its stored resume argv.

**The model catalog**

- R-KPES3: When a family gets a new model, move the latest marker to it on that harness and keep the previous row and
  its efforts; removing an obsolete ID is an explicit catalog edit.
- R-T25SQ: Model-only templates and CLI flag edits fold against the whole catalog: a foreign latest model reserves its
  spelling, a foreign older one stays usable as a custom spelling; a borrowed catalog is folded as the lender's.

**Custom agent catalog**

- R-BRQ2H: Custom agent registrations are keyed by a never-reused `registration_seq`, so a registration deleted and made
  again under the same `id` is a different row.
- R-AM9K5: The helm drops a legacy `custom` key from the wrapper-prefix map when it reads the map and when it next
  writes it.
- R-5F6K3: The remembered-prefix write is fenced on the launch's registration (ID plus `registration_seq`); a deleted or
  re-registered agent's late launch updates nothing.
- R-N6NV5: A lost-reply acceptance of a fresh-checkout create compiles nothing, so it remembers no custom agent prefix.
- R-68J0J: Helms older than schema 103 refuse a database at that schema.

**Templates storage**

- R-ZRHPM: Each template is one row of helm.db's `launch_templates` table: a unique name and its fields as one
  `TemplateFields` JSON value.

**Composer history**

- R-6AHDZ: Per host installation, composer history keeps the user's newest 100 own agent or shell launches, which the
  recent setups are grouped from (R-SDCQG), and one window of the newest 100 creates and Replace-with launches. Each
  session enters once when created and once more for each agent the user gives it with Replace with. The window
  recognizes repeats. A kept launch's row stays past those 100.
- R-4G3AJ: Folder suggestions are bounded separately, at 100 canonical destinations.
- R-VBKH2: Creates sort by `creation_seq` until a sequence-less legacy create enters, which switches the whole partition
  and its cutoff to `(created_at, session_id)` order. A Replace-with entry sorts right after the newest entry there was
  when it was recorded, in either order. Its tie number comes before the session ID, including for folders.
- R-2BTA1: The eviction cutoff stores the full active key and creation time, plus, from the start, a monotonic
  timestamp/ID frontier that a later legacy switch uses. Both frontiers include the tie number.
- R-V8Z0H: An evicted identity never reappears: a new legacy create that sorts behind an evicted clock-ahead row is
  refused, and replays stay rejected after eviction and reopen.
- R-P31HZ: Adoption purges every composer history partition of the host that does not match the new recorded identity,
  in the identity-change transaction.
- R-MBK41: Each structured launch stores its accepted canonical destination beside the submitted spelling; browse may
  refine legacy unknown paths but never an accepted-create destination.
- R-S3MJX: Apart from a confirmed configuration import replacing the helm-wide repository history (R-YQD2C), only the
  helm's bounded create-admission transaction records an accepted repository; a peer's display metadata cannot supply
  one.
- R-FHEFS: A fresh checkout keeps its actual cwd in history for diagnostics only; the folder-suggestion projection skips
  it.
- R-SDCQG: Structured recent setups group by destination kind, canonical repository and the complete agent selection,
  ignoring a checkout's ephemeral cwd.

**Repository history**

- R-8RHAP: The helm-wide repository history is bounded; new entries need a user-initiated checkout, follow create
  admission order, and survive host removal and adoption; a confirmed configuration import replaces the whole history
  with the bundle's (R-YQD2C).
- R-V97RC: Later creates and replacements inside an existing session-owned environment record no history.

## Rules

### R-0ME9H: Global settings, host overrides and a revision

Beyond R-CNYS2 (checkout settings are global with per-host overrides): the revision increases monotonically and the
effective settings are read in one SQLite snapshot.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::checkout_host_overrides_win_per_field_while_null_inherits,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_revision_bumps_only_on_real_changes_seen_from_a_second_connection,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_config_snapshot_reads_one_consistent_view

### R-C20VT: What adoption keeps where

enforced_by: test:crates/farhelm-helm/src/store.rs::retargeted_host_starts_with_empty_create_history, review

### R-5CHCC: One effective configuration per host

enforced_by: review

### R-SS01H: A session-owned host's default root

Beyond R-04S18 (a session's own sandbox or container uses its configured checkout folder, with its home as the
fallback): with no configured root the helm sends `~`, and the target supervisor expands it. A session-owned host is a
session's own sandbox or container.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_recipe_checkout_uses_its_environment_home_without_setup

### R-2AWF0: An accepted preparation keeps its command

Beyond R-M0BRM (configuration changes affect new attempts, not an accepted attempt or its retries): this holds even if
the post-clone setting changes after the preparation was accepted.

enforced_by: review

### R-R7YAP: The checkout revision observer

The observer is initialized before readiness and HTTP serving, and reads serially. The code documents the loop's
ownership and failed-read behavior on `watch_revision` in `crates/farhelm-helm/src/checkout_config.rs`.

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::checkout_revision_feed_observes_external_changes_and_preserves_failed_reads,
review

### R-Q87WE: HTTP and CLI writes are both observed

Beyond R-R7YAP: the same watcher covers writes made through the checkout-config command, which never pass through the
HTTP handlers.

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::checkout_revision_feed_observes_external_changes_and_preserves_failed_reads,
review

### R-7D4TV: A fresh checkout freezes its whole launch

Beyond R-Q301Y (an accepted fresh-checkout retry keeps its original trust choice): the freeze uses the existing create
fingerprint and covers the whole resolved launch.

enforced_by: review

### R-CHPVY: The keep-spare setting

Beyond R-JC0B6 (each create freezes the spare switch with the root and post-clone command): the default is a constrained
true for fresh and upgraded databases, the configuration snapshot resolves it with the checkout root, hook and trust
settings in one read, and the create constructor copies it into the retained payload.

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::spare_schema_upgrade_defaults_on_and_preserves_a_saved_opt_out,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_config_snapshot_reads_one_consistent_view

### R-VGJG0: Claude trust storage

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::claude_trust_schema_upgrade_and_persistence

### R-AWZFT: Retained checkout requests keep the Claude trust field

`ResolvedGithubCheckout` carries a `claude_trust` bool beside `post_clone`. Retained requests still serialize it,
because the value is part of their create fingerprints. New requests omit it, and the supervisor takes the trust choice
from the launch.

enforced_by: review

### R-YW7E3: Claude trust and the preview revision

The setting changes no destination. Both its write and the sparse dismissal patch publish ordinary invalidation hints.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::claude_trust_http_setting_and_shared_hint_contract, review

### R-RPWDP: How trust settings are written

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::cancelled_trust_saves_still_publish_the_committed_choice,
review

### R-XAPXM: Reproducing the resolved launch

The helm can compile a draft to validate it before it knows the destination. It resolves trust before compiling the
trust arguments. Terminal Codex has none since protocol 106. Its trust lives only in the selection, which the supervisor
turns into the launch's per-session profile (R-46AQ9). A newly composed built-in launch must agree with what the pure
compiler would produce from the resolved selection (R-NZB2S), so the YOLO guard can reproduce it exactly. A saved launch
whose trust arguments were recomputed (agent clone, a copied agent replace, inherited spawn) keeps its other arguments
and can differ from a fresh compile; the YOLO rule judges such a copy (R-6HYAQ).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::create_normalizes_workspace_trust_at_destination_dispatch,
review

### R-X4VC4: Where workspace trust comes from

Beyond R-3WWNF (trust for Codex, Muse and Pi comes from the destination policy and off-by-default Settings switches):
the helm derives `workspace_trust` while composing. It captures session ownership together with the destination
connection, or knows the destination is disposable before approving a recipe launch. Codex (Farhelm) gets automatic
trust in a session-owned environment and uses the terminal Codex setting elsewhere. Refuse Claude (Farhelm) before
granting automatic trust in a session-owned environment.

enforced_by: test:crates/farhelm-helm/src/workspace_trust.rs::disposable_launches_grant_each_supported_harness_trust,
test:crates/farhelm-helm/src/sessions_tests.rs::a_persistent_sandbox_uses_its_workspace_trust_setting

### R-416A7: Custom trust options suppress automatic trust

The check looks at the Custom option words before a bare `--`. It recognizes Antigravity `--settings` and
`--settings=...`; Pi `--approve` and `--no-approve`; and Codex `-c` or `--config` assignments to the `projects` table,
to one project's inline table, or to a dotted project `trust_level` key. When it finds one, the resolved selection omits
Farhelm's own trust override (for Codex, the trust its per-session profile would carry) and the approval card omits its
trust indicator.

Accepted gap: the check is best effort; Custom words outside these forms are not detected.

enforced_by: test:crates/farhelm-helm/src/workspace_trust.rs::codex_custom_trust_option_suppresses_automatic_trust,
test:crates/farhelm-helm/src/launches.rs::custom_trust_detection_respects_option_boundaries,
test:crates/farhelm-helm/src/workspace_trust.rs::antigravity_trust_preserves_custom_settings_and_positional_words

### R-SQ1VK: Pi's trust classifier

enforced_by: review

### R-HZQNR: Codex trust

For terminal Codex, trust true and false add nothing to either command. The selection records the choice. The supervisor
writes it into the launch's per-session profile (R-46AQ9) after any GitHub checkout has fixed the final cwd, as a
trusted or untrusted project entry for the cwd resolved on the target host. Codex deprecated the `-c` override that
helms before protocol 106 compiled here, a whole-argument `{codex:trusted-cwd}` or `{codex:untrusted-cwd}` marker, and a
supervisor older than 106 would drop the choice (R-AM8G7). Saved launches that still carry the marker keep it, and the
supervisor still fills it (R-B4ZCE), until their trust changes (R-Q3STY).

Codex (Farhelm) takes `-c {codex:trusted-cwd}` when trust is enabled. The supervisor fills the same whole argument after
resolving the cwd. With trust omitted Farhelm passes no override and makes no edits to saved settings. When starting a
thread with an explicit cwd and write access, Codex itself can save trust before the first message if the project has no
recorded choice. Later sessions can then load the project's settings.

enforced_by: test:crates/farhelm-helm/src/launches.rs::workspace_trust_compiles_only_for_supported_harnesses,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_launch_carries_its_overrides_in_a_per_session_profile,
review

### R-NCWN2: Muse trust

Accepted gap: trust false cannot undo trust that comes from `--yolo` or from Muse's own vendor settings.

enforced_by: test:crates/farhelm-helm/src/launches.rs::workspace_trust_compiles_only_for_supported_harnesses

### R-K0V5Y: Pi trust

enforced_by: test:crates/farhelm-helm/src/launches.rs::workspace_trust_compiles_only_for_supported_harnesses

### R-Q3STY: Trust-false branches are for old launches

A change of trust on a saved terminal Codex launch that an earlier helm composed takes its `-c {codex:trusted-cwd}` or
`-c {codex:untrusted-cwd}` off both commands and adds nothing, so the new choice reaches Codex only through its
per-session profile; a `-c` override outranks the profile, so a marker left in place would keep the old answer. The
launch's other words stay, including an earlier helm's `-c model_reasoning_effort=...`, which repeats the effort the
selection still records. A marker for a choice other than the recorded one means the command and the selection disagree,
and the edit is refused. An unchanged choice leaves the saved launch as it is.

enforced_by: test:crates/farhelm-helm/src/launches.rs::stored_trust_replacement_preserves_historical_nontrust_words,
test:crates/farhelm-helm/src/launches.rs::stored_trust_replacement_strips_an_earlier_helms_codex_markers,
test:crates/farhelm-helm/src/launches.rs::stored_trust_replacement_refuses_unrecognized_boundaries,
test:crates/farhelm-helm/src/sessions_tests.rs::plain_replace_retains_stored_workspace_trust_and_historical_words

### R-BK5AV: Antigravity (TUI) trust

Where trust follows the Settings switch, it applies to structured launches in plain folders as well as in managed
checkouts. The supervisor resolves the directory when it fills the slot.

enforced_by: test:crates/farhelm-helm/src/launches.rs::workspace_trust_compiles_only_for_supported_harnesses, review

### R-72T7N: Compiled options stay before `--`

Every harness that offers Custom reads the words after `--` as operands. Putting the selector or Farhelm's arguments
there could turn a request to resume a conversation into prompt text, or start the agent without its hooks. The initial
prompt isn't part of the compiled command. The supervisor appends it last (R-Y27QW). Launches saved before this applied
to every harness keep their layout (R-B6R2W).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::custom_delimiter_keeps_every_farhelm_argument_in_options,
test:crates/farhelm-helm/src/launches.rs::antigravity_custom_delimiter_keeps_both_conversation_selectors_in_options,
test:crates/farhelm-helm/src/launches.rs::grok_build_custom_delimiter_never_turns_the_selector_into_prompt_text

### R-B6R2W: Editing a stored trust choice

A trust option that the edit adds goes before a bare `--` in Custom flags, even where an older Farhelm had saved one
after it. Turning trust off and on again therefore doesn't restore that older order.

Codex (Farhelm) has no argument slot or Custom tail. When a clone or inherited spawn changes trust, require the saved
launch to match the command compiled from its selection before recompiling with the destination's trust. Refuse an
unknown layout so the edit cannot discard other arguments.

enforced_by: test:crates/farhelm-helm/src/launches.rs::stored_trust_replacement_keeps_custom_words_and_command_launches,
test:crates/farhelm-helm/src/launches.rs::stored_trust_replacement_accepts_every_delimiter_layout,
test:crates/farhelm-helm/src/workspace_trust.rs::antigravity_trust_accepts_the_historical_custom_resume_boundary

### R-YC8TH: OpenCode

Beyond R-5Y3MN (for an explicit OpenCode model, Farhelm suggests seven `opencode/` Zen models): OpenCode is a structured
harness only, and its release catalog holds verified Zen model IDs.

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_default_and_explicit_zen_model_keep_distinct_argv,
test:crates/farhelm-helm/src/launches.rs::opencode_custom_qualification_preserves_one_literal_argument

### R-BW4QS: What Farhelm does not claim for OpenCode

Beyond R-Y8VWY (OpenCode offers no effort choices) and R-ZMSBZ (OpenCode has no hooks, conversation capture or resume):
these are deliberate.

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_refuses_an_unsupported_effort, review

### R-S701A: Saved Cursor launches

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::saved_cursor_launches_stay_generic_but_cannot_be_compiled_or_named

### R-KAHKF: Bash and Zsh

Beyond R-XSBCZ (shell sessions): both harnesses use the Generic kind. The compiler leaves the Farhelm argument slot in
the stored launch, and the Generic integration supplies no arguments there.

enforced_by: test:crates/farhelm-helm/src/launches.rs::shell_launches_compile_to_plain_programs_with_no_permission_mode

### R-EQPCN: Grok's agent kind

Beyond R-4JAN2 (Grok has conversation-identity integration): the configured reporter supplies ownership-proven
conversation capture.

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_compiles_native_launch_and_resume_template, review

### R-YPZ4N: Antigravity (TUI)

Beyond R-BEGHB (Antigravity's flags): both named starts and Restart use `--conversation {conversation}` with a literal
ID.

enforced_by:
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation

### R-TW6AZ: Antigravity (Farhelm)

Beyond R-GXK7M and R-X38P6 (the product's `agy acp` and its permissions), Antigravity (Farhelm)'s start command holds
only the wrapper prefix, the program, its protocol subcommand and the YOLO flag. The model, effort and Guarded choice
stay in the stored selection, validated against the lender's catalog rows. An initial prompt or a named conversation
travels with the create and is never stored in the launch (R-EA1D2, R-0BF8P). The supervisor applies all of them over
the protocol; no `{farhelm_args}` and no resume command are composed, and the launch still counts as resumable
(`SessionLaunch::resumable_without_cli_template`).

enforced_by: test:crates/farhelm-helm/src/launches.rs::antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data

### R-ZH1FF: Codex (Farhelm)

Both Guarded and YOLO use the same command. The supervisor supplies the permission policy, model and effort over the
protocol. No terminal profile, hook arguments or CLI resume selector belong in this command. Before approval and at
admission, refuse a Farhelm Codex endpoint on the destination host or its recipe. Claude endpoints and GitHub tokens do
not affect admission. The supervisor checks delivered settings independently at spawn.

enforced_by: test:crates/farhelm-helm/src/launches.rs::codex_direct_compiles_and_replaces_only_the_trust_override,
test:crates/farhelm-helm/src/launches.rs::codex_endpoint_admission_checks_host_and_prepared_environment_launch,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::saved_codex_endpoint_tracks_host_and_recipe_edits_before_delivery,
review

### R-T1NJW: Claude (Farhelm)

The supervisor checks the same command before substituting the host's adapter path (R-9GVWJ). A wrapper containing the
same whole argument would make the substitution ambiguous. Reject it. The SDK takes the launch choices, so neither
Claude's terminal arguments nor a resume selector belong in the command. Reproducing the command establishes no
authority to run it (R-MGFDA).

enforced_by: test:crates/farhelm-helm/src/launches.rs::claude_direct_keeps_policy_in_the_selection,
test:crates/farhelm-proto/src/launch.rs::claude_adapter_command_reserves_one_whole_argument

### R-Y5W0R: OMP models

Beyond R-4DPD7 (OMP's models): OMP is a structured harness only at launch time, and its release catalog holds the same
OpenRouter model IDs as Pi's. Naming the provider makes the provider intent explicit; a literal custom ID stays one argv
element and is stored verbatim.

Accepted gap: provider qualification does not promise literal upstream routing for unknown IDs. OMP's own resolution
still applies alias, fuzzy and `:suffix` interpretations to the ID it receives, as
`website/src/content/docs/docs/agents/omp.md` documents.

enforced_by:
test:crates/farhelm-helm/src/launches.rs::omp_compiles_its_native_openrouter_contract_with_an_explicit_approval_mode,
test:crates/farhelm-helm/src/launches.rs::omp_vocabulary_is_closed_and_model_optional

### R-RW6WD: OMP's omitted permission

Beyond R-Z7D9B (OMP's permission choices).

enforced_by:
test:crates/farhelm-helm/src/launches.rs::omp_compiles_its_native_openrouter_contract_with_an_explicit_approval_mode,
review

### R-DQ8F0: Muse's resume command

enforced_by: test:crates/farhelm-helm/src/launches.rs::every_agent_type_composes_start_and_resume_with_farhelm_args,
review

### R-JXPGW: Older Muse launches

Such launches derive the Muse kind from their saved harness and gain hooks at their next start, with the same exception.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::older_muse_launches_keep_named_start_without_backfilling_resume

### R-5JQT6: Validating and filling a named selector

The named `conversation` is checked with `validate_launch_conversation`, which the supervisor applies too, and the helm
fills the existing ordinary resume templates through `fill_slots` (in `crates/farhelm-proto/src/session_launch.rs`). A
directly integrated launch has no template to fill: its named start keeps the start argv, and the supervisor opens the
conversation over the protocol. For Codex (Farhelm), passing the selector check says nothing about whether this host
captured the root. Only the target supervisor can check that against its durable records, both at goal inspection
(R-C5P91) and at resume.

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::a_named_selector_fills_whole_conversation_slots_only,
test:crates/farhelm-helm/src/launches.rs::named_start_refuses_flag_and_placeholder_inputs,
test:crates/farhelm-helm/src/launches.rs::named_start_holds_ids_and_session_files_to_their_own_limits,
test:crates/farhelm-helm/src/launches.rs::named_start_uses_resume_argv_without_storing_the_selector

### R-DV4XK: Muse named starts

enforced_by: test:crates/farhelm-helm/src/launches.rs::older_muse_launches_keep_named_start_without_backfilling_resume,
test:crates/farhelm-helm/src/launches.rs::named_start_uses_resume_argv_without_storing_the_selector

### R-96WEK: OpenCode named starts

enforced_by: test:crates/farhelm-helm/src/launches.rs::named_start_uses_resume_argv_without_storing_the_selector, review

### R-XZ82Q: Named-start facts per harness

These facts are answered per harness, in the places the per-harness map in
`crates/farhelm-supervisor/src/agent_kind/mod.rs` names.

enforced_by: test:crates/farhelm-proto/src/conversation.rs::a_refused_selector_names_the_agents_field,
test:crates/farhelm-helm/src/launches.rs::named_start_holds_ids_and_session_files_to_their_own_limits, review

### R-VFZYM: A custom agent's named start

enforced_by: test:crates/farhelm-helm/src/launches.rs::custom_agent_compiler_pins_the_wrapper_contract,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::a_custom_named_start_uses_the_catalog_and_restarts_after_removal

### R-KPES3: Adding a model to the catalog

enforced_by: test:crates/farhelm-helm/src/launches.rs::each_catalog_family_has_one_latest_per_harness,
test:crates/farhelm-helm/src/launches.rs::grok_family_keeps_the_older_id_and_uses_its_successor,
test:crates/farhelm-helm/src/launches.rs::an_older_astra_keeps_its_efforts_and_custom_claude_spelling

### R-T25SQ: Folding models against the whole catalog

An explicit harness uses its own row when it has one. A foreign latest model (another harness's latest) reserves its
spelling, while a foreign older entry allows the same explicit custom spelling the harness accepted before that model
was recognized. The GUI and the helm compiler apply the same rule to typed models and launches. An agent type that
borrows another's rows treats those models as its own without reserving them against the lender. Codex (Farhelm) borrows
terminal Codex's rows and Antigravity (Farhelm) borrows Antigravity (TUI)'s. A model alone still selects the lender.

enforced_by: test:crates/farhelm-helm/src/launches.rs::an_older_astra_keeps_its_efforts_and_custom_claude_spelling,
test:crates/farhelm-helm/src/launches.rs::shared_models_keep_owner_and_goose_modes_do_not_cross_harnesses,
test:crates/farhelm-proto/src/launcher.rs::a_direct_variant_shares_its_drivers_models_without_owning_them, review

### R-BRQ2H: Registrations are never reused

The catalog is the strict `custom_agents` table: each row has a unique `id` that an edit never changes, a serialized
definition and creation and update timestamps, keyed by `registration_seq`.

enforced_by: test:crates/farhelm-helm/src/custom_agents.rs::schema_102_numbers_registrations_that_are_never_reused,
test:crates/farhelm-helm/src/custom_agents.rs::the_catalog_keeps_registration_ids_stable

### R-AM9K5: The legacy shared custom prefix

Why: the registration the legacy key belonged to cannot be recovered.

enforced_by: test:crates/farhelm-helm/src/store.rs::a_legacy_shared_custom_wrapper_is_ignored_and_retired

### R-5F6K3: The remembered prefix is fenced on the registration

Beyond R-9ADRH (deleting a custom agent forgets its prefix, and a launch that finishes after its agent was deleted
remembers nothing): `registration_seq` is `AUTOINCREMENT`. The helm reads it with the definition when it compiles the
launch, and the update matches both the ID and that number. Deleting the row drops its prefix; a launch that finishes
after its agent was deleted, or deleted and registered again under the same ID, updates nothing.

Why: the ID alone cannot tell a re-registration from the original, `created_at` has one-second resolution, and SQLite
reuses a plain rowid once the largest row is deleted.

enforced_by: test:crates/farhelm-helm/src/store.rs::deleting_a_custom_agent_forgets_its_wrapper_and_fences_late_launches

### R-N6NV5: Lost-reply acceptances remember no prefix

enforced_by: review

### R-68J0J: The schema 103 fence

enforced_by: review

### R-ZRHPM: How templates are stored

The table is `launch_templates` in `helm.db`; the fields are the JSON of `farhelm_proto::launcher::TemplateFields`, kept
as one value rather than a column each.

Why: a template is applied whole and never queried by field, and the set of launcher fields is the wire crate's to grow.

enforced_by: test:crates/farhelm-helm/src/store.rs::migrating_from_v37_adds_the_launch_templates_table, review

### R-6AHDZ: The create window and the recent launches

Only the user's own agent and shell launches count toward recent setups (R-0S4WZ, R-B94ZK), and on one installation only
newer ones of those push an older one out and remove its frequency weight. Command launches and sessions that agents
start use up the window and never such a launch. A launch's admission row stays as long as the launch does, because it
holds a fresh checkout's repository (R-S3MJX). Keeping it does not change which repeated creates are refused: when it
leaves the newest 100, it counts for the eviction cutoff like any other row (R-2BTA1). Recent folders have a bound of
their own, which every create that records a folder counts against. Setups for new environments are bounded separately
(R-A5HE0). R-VBKH2 orders each Replace-with entry.

enforced_by: test:crates/farhelm-helm/src/store.rs::create_history_admits_each_structured_session_once,
test:crates/farhelm-helm/src/store.rs::replace_with_remembers_each_new_agent_in_the_same_session,
test:crates/farhelm-helm/src/store.rs::migrating_from_v121_preserves_launch_admissions,
test:crates/farhelm-helm/src/store.rs::other_creates_leave_recent_setups,
test:crates/farhelm-helm/src/store.rs::the_users_own_101st_setup_pushes_out_the_oldest,
test:crates/farhelm-helm/src/store.rs::a_checkout_setup_keeps_its_repository_behind_the_window,
test:crates/farhelm-helm/src/store.rs::replays_behind_the_window_record_nothing_beside_a_kept_setup,
test:crates/farhelm-helm/src/store.rs::setups_behind_the_window_survive_the_switch_to_time_order

### R-4G3AJ: Folders are bounded separately

Why: folders answer a different question; they stay useful after several sessions in the same place have left the create
window.

enforced_by: review

### R-VBKH2: Durable admission order

A create with `creation_seq` sorts by its sequence until a sequence-less create enters the partition. That accepted
legacy record switches the whole retained partition and its cutoff to the protocol fallback `(created_at, session_id)`,
where an equal timestamp sorts the lexically smaller session ID newer. No arrival counter or zero-valued synthetic
sequence is used.

A Replace-with entry is the one exception, since its session's own values are as old as the session. It copies the
sequence and the creation time that are highest in the partition at that moment, its eviction frontiers included (its
session's own if there are none), and gets a tie number one higher than any entry or frontier with that sequence or that
time, and at least 1. Ordinary creates have tie number 0. A higher tie number sorts newer, and the session ID decides
after that. Recent folders keep the tie number of the entry that ordered them and compare it before the session ID too,
in their order, their refinement and their eviction. A Replace-with entry never switches the order. The host's next
create has a higher sequence and sorts after it in sequence order.

Why: the switch avoids a pairwise "sequence when available" comparator, which could be non-transitive when clocks and
sequence order disagree.

enforced_by: test:crates/farhelm-helm/src/store.rs::create_history_evicts_by_creation_sequence_before_arrival_order,
test:crates/farhelm-helm/src/store.rs::replace_with_remembers_each_new_agent_in_the_same_session,
test:crates/farhelm-helm/src/store.rs::replace_with_includes_the_evicted_clock_frontier,
test:crates/farhelm-helm/src/store.rs::legacy_observation_switches_mixed_history_to_timestamp_order,
test:crates/farhelm-helm/src/store.rs::legacy_history_uses_timestamp_and_id_order_across_reopen,
test:crates/farhelm-helm/src/store.rs::legacy_equal_timestamp_cutoff_uses_the_sql_id_direction

### R-2BTA1: Both eviction frontiers are kept

While sequence order is active the cutoff also keeps a separate timestamp/ID frontier for every eviction. A later legacy
switch uses that monotonic fallback frontier rather than reinterpreting the timestamp on the latest sequence cutoff, so
it never has to reconstruct one. Both frontiers include the tie number of a Replace-with entry (R-VBKH2).

Why: sequence order and wall-clock order can disagree.

enforced_by: test:crates/farhelm-helm/src/store.rs::replace_with_includes_the_evicted_clock_frontier,
test:crates/farhelm-helm/src/store.rs::fallback_switch_rejects_a_clock_disordered_evicted_replay_after_reopen

### R-V8Z0H: An evicted identity never reappears

The frontier is deliberately conservative: after a clock-ahead row has been evicted, a newly observed legacy create that
sorts behind it is refused even if it might fit among the rows currently retained. That refusal is the price of the
guarantee.

Why: an evicted identity must not reappear when the partition changes order.

enforced_by: test:crates/farhelm-helm/src/store.rs::evicted_create_replay_stays_rejected_after_reopen,
test:crates/farhelm-helm/src/store.rs::fallback_switch_rejects_a_clock_disordered_evicted_replay_after_reopen

### R-P31HZ: Adoption purges stale partitions

enforced_by: test:crates/farhelm-helm/src/store.rs::repeated_adoption_purges_all_retired_history_partitions

### R-MBK41: Accepted destinations are never refined

Folder history stays a bounded suggestion projection.

enforced_by: test:crates/farhelm-helm/src/store.rs::accepted_canonical_cwd_separates_folder_identity_from_display_path,
test:crates/farhelm-helm/src/store.rs::legacy_folder_update_cannot_downgrade_a_proven_destination

### R-S3MJX: Only admission records a repository

A peer's display metadata is what a supervisor lists or reports.

enforced_by: test:crates/farhelm-helm/src/store.rs::repository_history_preserves_trusted_intent_and_replay_boundary

### R-FHEFS: A fresh checkout's cwd is diagnostics only

enforced_by: test:crates/farhelm-helm/src/store.rs::repository_history_preserves_trusted_intent_and_replay_boundary,
review

### R-SDCQG: Grouping recent setups

enforced_by: review

### R-8RHAP: Helm-wide repository history

The history is helm-wide, not per host. A confirmed configuration import replaces the whole history with the bundle's
(R-YQD2C).

enforced_by:
test:crates/farhelm-helm/src/store.rs::global_checkout_repository_history_uses_new_admissions_and_survives_host_removal,
test:crates/farhelm-helm/src/store.rs::global_repository_history_survives_ordinary_create_aging_and_adoption,
test:crates/farhelm-helm/src/sessions_tests.rs::only_user_checkouts_teach_global_repository_history

### R-V97RC: Creates inside an environment record no history

Why: such creates must not age the environment's original setup in the history.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::only_user_checkouts_teach_global_repository_history,
test:crates/farhelm-helm/src/sessions_tests.rs::an_agent_environment_create_updates_the_cache_without_teaching_history
