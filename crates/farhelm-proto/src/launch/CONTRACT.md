+++
summary = "Launch vocabulary both sides must agree on exactly: LaunchSelection and LaunchHarness capability methods, SessionLaunch as one resolved value end to end, launcher template application and catalog families, command placeholder filling, conversation selectors, YOLO classification, custom-agent catalog entries."
implements = ["launcher-composer","launch-agent-options","templates","session-creation","sessions-restart","agent-cli-core","agent-cli-launch","agent-cli-approvals","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-cursor","harness-opencode","harness-custom","harness-shells","templates-quick-launch","durability-and-upgrades","direct-agents","environments-containers","notifications-notices","session-view","sessions-lifecycle","agent-integration"]
implements_rules = ["R-43XN2","R-GTD84","R-RHA5A","R-V8Z4G","R-VZRF9","R-9BKGJ","R-A9P49","R-JH3ZF","R-S6C04","R-E7RV8","R-GY219","R-FEC0R"]

[[owns]]
path = "crates/farhelm-proto/src/command_shell.rs"
tag = "move"
reason = "placeholder filling over Bash source"

[[owns]]
path = "crates/farhelm-proto/src/conversation.rs"
tag = "move"
reason = "conversation selector validation"

[[owns]]
path = "crates/farhelm-proto/src/custom_agents.rs"
tag = "move"
reason = "custom-agent catalog entry type"

[[owns]]
path = "crates/farhelm-proto/src/launch.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-proto/src/launcher.rs"
tag = "move"
reason = "template application, catalog row type, eligibility fold"

[[owns]]
path = "crates/farhelm-proto/src/session_launch.rs"
tag = "move"
reason = "SessionLaunch end-to-end type and legacy conversions"

[[owns]]
path = "crates/farhelm-proto/src/yolo.rs"
tag = "move"
reason = "YOLO admission classification"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 36 atomic rules about shared launch types and functions (resolved launch, permissions, custom words, template folds); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "36 rule summaries come to 5.8 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# The launch vocabulary

The launch types and pure functions the GUI, the helm, the CLI and the supervisor must agree on exactly: one resolved
launch carried end to end, the per-harness permission facts, custom permission words, and template application. Each
rule here names the shared type or function every side uses, so no side keeps its own copy of the decision.

## Summary

**One resolved launch**

- R-89FMC: Launch kinds are one type end to end, `farhelm_proto::SessionLaunch`: an agent launch, a command launch, or a
  legacy launch (list in detail).
- R-Q543M: The helm resolves every create to a `SessionLaunch`; the supervisor validates it (refusing legacy), stores it
  whole, and every later operation reads that stored value, never re-deriving it.
- R-CWSC0: A directly integrated agent's launch carries no `{farhelm_args}` or `{conversation}` and no resume command;
  it resumes through its protocol, which is derived from its agent kind's stream and never stored, so existing create
  fingerprints keep their bytes (R-KXF2K).
- R-JQWJZ: For an agent create or replace from launch flags, the helm resolves launcher edits (R-H2DPE) into a
  `LaunchRequest`. The agent never supplies composed argv. For inheritance the supervisor supplies the stored launch
  (R-N7W3Q).
- R-CDEEH: No client supplies the structured launch snapshot as compiler input. The supervisor reads the stored
  selection and checks Claude (Farhelm)'s command and choices (detail). Claude and Codex each have distinct terminal and
  direct identities. Old sessions without a selection stay without one.
- R-1JE66: A supervisor keeps the structured launch snapshot beside the resolved invocation, so an older peer that
  cannot decode a new enum value in it refuses the connection rather than silently losing the selection.
- R-5XAQR: Stored `ContainerConfig`, including legacy `image_file`, stays decodable so sessions, templates, recent
  setups and history remain readable.
- R-0HJQN: `LaunchSelection.workspace_trust` stays on the wire and in stored selections, and selection JSON without it
  still decodes. Both Codex integrations share the trust switch. With it off, Codex (Farhelm) can still cause Codex to
  save trust for a project with no recorded choice. For Claude (Farhelm), require both the original trusted selection
  and current destination trust on every start or resume (R-83Q6H).
- R-NQHRB: `LaunchSelection.wrapper_prefix` stores optional raw shell words before both composed commands (capped at 16
  KiB total UTF-8 bytes and 256 words on newly composed launches, templates, remembered prefixes, and configuration
  bundles; supervisor launch preparation checks shape only); it is omitted when absent, and the protocol bump refuses
  older peers rather than translating.
- R-D11RG: The 64 KiB combined create-field byte budget (directory, stored-JSON launch bytes with R-DC0AK's legacy-YOLO
  allowance, named start, initial prompt, checkout fields and title) is computed by one shared helper in farhelm-proto
  used by both helm pre-launch environment validation and supervisor create admission; the helm counts what the new
  environment will decide at its smallest, so it never refuses a create the supervisor would accept.

**Permissions**

- R-4W7XQ: `LaunchHarness::omitted_permission` is the only per-harness source of default permissions; no second default
  table or preference provenance exists.
- R-MH24P: The helm fills an omitted permission before validation and still refuses an explicit permission the harness
  does not support.
- R-Q190K: Stored launches classify a missing or unsupported agent mode as YOLO for the host guard and the shield, even
  on older wire or cached rows.
- R-50PZM: `LaunchHarness::guarded_flags` is the single source for both the compiled Guarded argv and the launcher's
  help text; a directly integrated agent's Guarded is a protocol mode with no flags.
- R-NW17G: Only Guarded Codex (Farhelm) takes a reviewer. Omission means automatic review. Refuse an unavailable
  reviewer even when automatic review would work.
- R-EQTSB: A Guarded resume copies the Guarded flags before its conversation selector, including before Codex's resume
  subcommand.
- R-MWNX1: The helm's remembered permission discards a permission equal to the harness's omitted mode; explicit YOLO on
  a non-YOLO-default harness is kept. Ordinary New reads this memory. Direct template launches ignore it.
- R-05AM3: Switching harnesses through a default-YOLO harness drops earlier explicit-YOLO provenance, so switching back
  selects that harness's real default.
- R-S9TBB: Remembered-permission words written before the omitted-mode discard (R-MWNX1) keep their value until the next
  structured launch; the word does not record its source harness (accepted gap).
- R-B94ZK: Bash and Zsh launches leave the remembered agent permission untouched; they still update recent setups and
  per-shell wrapper memory.

**Custom permission words**

- R-2NW45: `permission_flags` is present exactly with Custom: Custom needs a nonempty word vector, and flags with any
  other permission are refused.
- R-XT5P6: Custom has no downgrade path: older peers refuse the protocol and older releases cannot read custom sessions
  or templates (accepted gap).
- R-KXF2K: Absent permission flags stay absent when serialized, so existing create fingerprints and `agent_create_v1`
  digests are unchanged.
- R-63DTB: Custom flag text is split by one shared `shell_words::split` in editors and the helm: quotes and backslashes
  group, a `#` starting a word begins a comment, nothing expands.
- R-EC7RJ: The compiler refuses the reserved supervisor placeholders (`RESERVED_PLACEHOLDERS`) as whole custom words,
  and the harness-reserved option words R-QTED7 names before a bare `--`. Custom option words go where YOLO flags go,
  before any trust flags, the resume selector and `{farhelm_args}`. On every harness, a bare `--` and any following
  words come after all of those.
- R-XTVNJ: Templates store custom words explicitly paired with Custom; editing the permission to anything else clears
  them.
- R-JY8JV: Custom is never the remembered permission (read, write validation, create projection), while recent setups
  keep the whole selection.

**Templates and the catalog**

- R-AZKKN: Template application is one pure function shared by UI and helm, giving a new launcher state or a refusal
  naming the field, in launch kind, agent type, rest order. Each side words the refusal for its own surface.
- R-4WMR6: `apply_template` alone combines a template's YOLO answer with the current one (R-GGHZ4). Callers never replay
  a template's own answer, and only an explicit `--yolo` or `--no-yolo` (R-RWJSJ) replaces the result.
- R-53JY9: Choosing an agent type runs the shared `reconcile_harness_selection`, so a click, a search result and a
  template reconcile alike.
- R-TZYXB: Model changes drop unsupported efforts; on an agent-type change a matching catalog entry keeps the model,
  else the old type's custom model clears; a borrowed catalog is read but never owned, and a model survives a switch
  between a borrower and its lender (list in detail).
- R-Q9RWS: The fold refuses inapplicable fields, retired agent choices or declarations (R-WQSFF and R-SN1KA), ownerless
  agent choices, model IDs the catalog reserves, unsupported effort/permission, an initial prompt while the selected
  agent type is retired, undeclarable command agents, fixed or unknown hosts, and a recipe or place the caller did not
  list (every caller but `farhelm spawn` lists every existing place, the Tensorlake account included). Any refusal
  leaves the launcher unchanged (list in detail).
- R-1Z1R5: The helm's `farhelm spawn` keeps its strict host flag (no equal-value removal there).
- R-M72RW: The protocol crate's eligibility fold judges ⚡ marking, hints, and agent writes from the active kind only,
  except any retired agent choice or declaration on either kind fails even if overridden later (R-WQSFF, R-SN1KA;
  detail).
- R-4AVYG: The eligibility fold keeps the Agent tab's custom registration choice across tab switches; an explicit null
  ID or a switch to a built-in agent on that tab clears it.
- R-JGKYE: Saving a template that chooses the custom agent type or names a custom registration checks its literal model
  against custom syntax.
- R-5EZHH: Which agent a model-only template fits is decided when it is applied. Its model text is still checked on
  save.
- R-A2R2Q: The app and the helm check template saves with `check_template_save_values`, which returns an issue for every
  failing field. It infers a missing launch kind, leaves retired agents to their own refusals and shares the model
  ownership check with `apply_template`. The store shape check (R-MDN9D) and stored-template check (R-XQSR9) leave it
  out.
- R-0MJYJ: Catalog family names are the shorthand words; the latest marker picks each harness's current model, and the
  catalog sends family and marker with each row.
- R-HX6HR: Before the catalog arrives the launcher waits on an exact family word in `CATALOG_FAMILIES` rather than
  treating it as custom, except an unlabelled exact agent name with no agent selected (R-5N5HH says which chosen agents
  count as none); a helm test pins that list.
- R-YMH1Y: Desktop and CLI take a launch's YOLO answer from `effective_command_yolo`. A custom declaration supplies YOLO
  for its command without itself discarding the draft's explicit answer (a template's unanswered command line can,
  R-GGHZ4).

**Custom agent IDs**

- R-7K330: Custom agent ID word reservations apply only at registration creation, CLI `--agent` parsing and Restart
  with…'s offer to register a deleted agent again; stored launches, templates, and registrations validate shape only so
  older IDs keep working (R-8TTK1 exception in detail).

**Conversation selectors**

- R-DG88S: One exhaustive `LaunchHarness` method names each harness's conversation field: "session ID" for Goose and
  OpenCode, "session file" for Pi and OMP, "conversation ID" for every other harness. The launcher shows that name
  (R-QD59H), and `validate_launch_conversation`'s errors use it, adding "path" for a session file.
  `validate_named_conversation` keeps "conversation ID" for the public custom-agent contract, and
  `validate_selector_for_any_agent` keeps "conversation ID or session file path" for a check that cannot tell the agent
  (R-MT5QX).

## Rules

### R-89FMC: One launch type

The three kinds are an agent launch (the agent type's selection with the start and resume argv the helm composed from
it), a command launch (`CommandLaunch`: the command, YOLO assertion, optional declared agent type and resume command, as
written), and a legacy launch (a pre-existing session's stored invocation, agent kind and resume template, untouched).

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::launch_json_is_tagged_and_strict,
test:crates/farhelm-proto/src/session_launch.rs::pre_launch_kind_rows_convert_by_shape

### R-Q543M: Resolved once, read everywhere

The helm resolves before contacting a supervisor. The supervisor validates with `SessionLaunch::validate_new`, which
refuses a legacy launch, and stores the value whole in the `sessions.session_launch` JSON column. Every later operation
reads that value: restart and Restart with, clone and replace, inheritance, the YOLO guard and mark, and the integration
snapshot capture uses (`IntegrationSnapshot::of`, the kind and resume argv, derived and never re-guessed).

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::legacy_is_refused_and_agent_commands_are_checked,
test:crates/farhelm-proto/src/session_launch.rs::yolo_and_kind_come_from_the_launch, review

### R-CWSC0: A direct agent's launch resumes over its protocol

The composed launch has nothing for a CLI template to fill: the agent's instructions and its conversation travel in the
protocol, so `validate_new` refuses either placeholder and any resume command on such a launch, and Restart and Restart
with count it as having a resume path anyway. Restart still needs a conversation the session captured, and a run known
to continue none cannot resume it. A PTY agent's launch keeps its placeholders and its resume command.

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::direct_agent_launches_resume_over_their_protocol, review

### R-JQWJZ: Who supplies an agent's launch

The relay carries template names and launcher edits for ordinary creates, non-inheriting spawns and replaces that
describe a launch. Only the helm composes the commands for an agent selection.

enforced_by: review

### R-CDEEH: The launch snapshot is provenance

The durable optional structured launch snapshot travels with a create and with `SessionInfo`, beside the resolved
invocation. Old sessions stay without one rather than being reconstructed from a command. The supervisor reads the
stored selection wherever its own work needs it (for example the custom program, `{farhelm_args}` and terminal Codex's
per-launch profile, R-46AQ9), and no client supplies it as compiler input.

`claude` continues to mean terminal Claude. Reserve `claude-direct` for Claude (Farhelm), without invalidating stored
custom IDs. Refuse command declarations, containers and named starts. Check the exact wrapped adapter command, an
explicit Guarded or YOLO mode, the shape of any model ID and the effort against Claude's five choices (R-01MKA). The
command alone cannot establish what the supervisor will ask the SDK to do.

`codex` continues to mean terminal Codex. Both the launch harness and the session kind reserve `codex-direct` for Codex
(Farhelm), an experimental direct agent offered alongside terminal Codex. Its structured launch carries the protocol
choices. There is no command declaration, CLI resume template or Custom permission mode. A configured Farhelm Codex
endpoint precludes using this integration because it uses the host's own sign-in.

enforced_by: test:crates/farhelm-proto/src/lib.rs::old_shape_session_info_rows_decode_with_defaulted_new_fields,
test:crates/farhelm-proto/src/launch.rs::claude_direct_has_its_own_launch_word,
test:crates/farhelm-proto/src/session_launch.rs::claude_checks_the_adapter_command_and_the_choices_it_cannot_show,
test:crates/farhelm-proto/src/session_launch.rs::codex_direct_has_a_separate_launch_identity,
test:crates/farhelm-proto/src/session_launch.rs::command_launches_refuse_direct_agents, review

### R-1JE66: The snapshot is kept so old peers refuse

A supervisor retains the structured launch snapshot alongside the resolved invocation (today the selection an agent
launch stores beside its start and resume commands). A new enum value in it, such as a newly added structured harness,
is then something an older peer cannot decode, so that peer refuses the connection rather than silently losing the
selection.

enforced_by: review

### R-5XAQR: Stored container choices stay readable

enforced_by: test:crates/farhelm-proto/src/launch.rs::container_archive_settings_decode_as_an_empty_local_image,
test:crates/farhelm-proto/src/launcher.rs::container_archive_template_decodes_and_refuses_application,
test:crates/farhelm-proto/src/session_launch.rs::only_a_stored_container_choice_marks_a_launch_retired

### R-0HJQN: Workspace trust stays in selections

Why: supervisors persist selections, and their strict decoding must still accept older fields.

Both Codex integrations record `true` when the Codex trust switch is on or the session owns its disposable environment.
Otherwise the field is absent and Farhelm supplies no override. For Codex (Farhelm), starting a writable thread with an
explicit working directory can cause Codex itself to save trust for a project with no recorded choice before the first
message. Later sessions can load the project's settings. Leave explicit saved choices alone. Farhelm makes no edits to
Codex's settings.

For Claude (Farhelm), the stored choice alone cannot authorize a start. Keep the approved canonical folder through
dispatch and refuse a changed target before running project code.

enforced_by: test:crates/farhelm-helm/src/launches.rs::claude_admission_rechecks_both_switches,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_readiness_binds_the_wrapped_command,
test:crates/farhelm-proto/src/launch.rs::older_selection_without_workspace_trust_decodes_as_unset,
test:crates/farhelm-proto/src/launch.rs::explicit_workspace_trust_values_serialize

### R-NQHRB: The wrapper prefix

The raw words keep their quotes and escapes. They precede all compiler-supplied words, including Goose's leading `env`
words.

Newly composed launches, template saves and application, remembered prefixes, and configuration bundles enforce a 16 KiB
total UTF-8 byte cap and 256-word cap via `check_wrapper_prefix`; supervisor launch preparation (`prepare_launch`,
`wrapped_agent_shell_line`) checks shape only (non-empty, no NUL, no Farhelm placeholders) so existing stored sessions
keep restarting (R-75ND8) and same-protocol older helms keep interoperating (R-BHMV9, R-JS9B1). An exact copy of a
stored launch (`farhelm agent clone`, `farhelm agent replace` without launch flags or a template, plain Replace,
`--inherit-agent`) keeps its prefix unchecked by these caps (R-P3M2C, R-89YGK).

The 64-word limit on a composed resume command, and on the command a named start runs, counts only the words after the
prefix, which has its own limit.

enforced_by: test:crates/farhelm-proto/src/launch.rs::wrapper_prefix_preserves_raw_spelling_and_join_roundtrips,
test:crates/farhelm-proto/src/session_launch.rs::wrapper_words_do_not_count_toward_the_resume_commands_length,
test:crates/farhelm-supervisor/src/service/core.rs::restart_with_and_named_starts_leave_wrapper_words_out_of_the_length,
test:crates/farhelm-helm/src/launches.rs::wrapper_prefix_surrounds_every_agent_start_and_resume,
test:crates/farhelm-proto/src/launch.rs::wrapper_prefix_limits_apply_to_new_values_but_not_to_the_shape_check,
test:crates/farhelm-supervisor/src/service/core.rs::a_stored_wrapper_prefix_over_the_limits_still_restarts,
test:crates/farhelm-helm/src/yolo_guard.rs::a_copy_with_a_wrapper_over_the_limits_is_still_vouched_for

### R-D11RG: Shared 64 KiB create-field budget

Beyond R-34SJ0 and R-AR07K: sharing the byte accounting in farhelm-proto (`CreateFields`) prevents helm pre-billing /
pre-approval-card recipe checks (`prepare_sandbox_launch`) and supervisor create admission from drifting apart, while
preserving R-DC0AK's two-byte deduction for legacy-YOLO-stamped stored launches on the supervisor path. Before the new
environment exists the helm counts what it cannot know yet (the new host's checkout paths) at its smallest, so it never
refuses a create the supervisor would accept. A managed-checkout launch that fits that count can still exceed the bound
once the new host has resolved its paths; the new host's supervisor then refuses it, as it did before the helm checked.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_launch_over_the_combined_create_bound_is_refused_before_rest_provisioning,
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_launch_over_the_combined_create_bound_gets_no_card,
test:crates/farhelm-helm/src/sessions_tests.rs::a_recipe_checkout_binds_its_new_machine_preview_before_one_create,
review

### R-4W7XQ: One source of default permissions

It decides the permission a new request gets when it names none. No preference provenance (which harness supplied a
remembered word) is recorded.

enforced_by: test:crates/farhelm-proto/src/launch.rs::stored_omissions_remain_distinct_from_request_defaults, review

### R-MH24P: Omissions are filled, explicit choices checked

Filling omissions never rewrites an explicit choice.

enforced_by: test:crates/farhelm-helm/src/launches.rs::request_defaults_compile_to_guarded_flags,
test:crates/farhelm-helm/src/launches.rs::custom_permissions_refuse_unsupported_modes_and_placeholder_words, review

### R-Q190K: Stored omissions classify as YOLO

Draft reconciliation uses `request_permission`; stored launches use `stored_permission`.

enforced_by: test:crates/farhelm-proto/src/launch.rs::stored_omissions_remain_distinct_from_request_defaults,
test:crates/farhelm-proto/src/yolo.rs::structured_selections_are_classified_by_permission_and_sole_mode

### R-50PZM: Guarded flags have one source

Why: so the compiled command and the help shown to the user cannot describe different flags.

Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm) return an empty slice. The supervisor selects Guarded over
the agent's protocol (R-X38P6 for Antigravity).

enforced_by: test:crates/farhelm-helm/src/launches.rs::guarded_modes_pin_fresh_and_resume_argv,
test:crates/farhelm-helm/src/launches.rs::claude_direct_keeps_policy_in_the_selection,
test:crates/farhelm-helm/src/launches.rs::antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data, review

### R-NW17G: The reviewer belongs to one Guarded launch

`LaunchSelection.guarded_reviewer` is optional. Leave it out when unset so earlier selections keep their exact
serialized create fingerprints. On Guarded Codex (Farhelm), omission and `auto_review` both select automatic review.
Decode `user` but refuse it at admission because Farhelm cannot verify that Codex reports every requested permission and
available decision. Reject an explicit reviewer on any other harness or permission mode. Clear it when switching
harnesses. Templates and the remembered permission do not supply it.

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::guarded_reviewer_is_specific_to_direct_codex,
test:crates/farhelm-proto/src/session_launch.rs::codex_direct_has_a_separate_launch_identity, review

### R-EQTSB: Permission flags precede the resume selector

Beyond R-ANTM3 (every supported resume keeps the Guarded flags): this is where a Guarded resume puts them.

enforced_by: test:crates/farhelm-helm/src/launches.rs::guarded_modes_pin_fresh_and_resume_argv

### R-MWNX1: Remembering a permission

Beyond R-RMC2Y (a harness default or forced YOLO clears the memory instead of setting it): the helm compares the
permission of a successful launch against the harness's omitted mode and discards an equal one. The desktop app keeps no
local mirror. Ordinary New starts from the helm's remembered word. Every direct template launch outside New uses
intrinsic defaults and keeps that base if it has to open New (R-JAC03).

Why: a harness's default or forced YOLO must not become another harness's preselection.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_successful_structured_launch_remembers_its_permissions_choice, review

### R-05AM3: Harness switching applies the same boundary

Beyond R-RMC2Y: in the launcher, passing through a harness whose default is YOLO loses any earlier explicit YOLO
provenance, so switching back to the earlier harness selects its real default rather than YOLO.

enforced_by:
test:crates/farhelm-proto/src/launcher.rs::custom_templates_and_harness_switches_preserve_the_permission_contract,
test:crates/farhelm-proto/src/launcher.rs::explicit_yolo_does_not_survive_a_switch_through_a_default_yolo_harness

### R-S9TBB: Older remembered words

Accepted gap: because the stored word does not say which harness supplied it, it cannot be reinterpreted retroactively.

enforced_by: review

### R-B94ZK: Shells have no permission to remember

Bash and Zsh have no permission mode. Their omitted permissions have no admission (YOLO guard) or shield meaning.

enforced_by: test:crates/farhelm-helm/src/launches.rs::shell_launches_compile_to_plain_programs_with_no_permission_mode,
review

### R-2NW45: Custom and its words go together

`LaunchSelection::permission_flags` is an optional vector; the shared shape check enforces the pairing.

enforced_by: test:crates/farhelm-proto/src/launch.rs::custom_flags_preserve_literal_words_and_require_a_complete_choice

### R-XT5P6: No downgrade from Custom

Accepted gap: the missing downgrade path is accepted.

enforced_by: review

### R-KXF2K: Absent flags keep old digests

enforced_by: review

### R-63DTB: One splitter for custom words

Beyond R-QTED7 (the launcher splits quotes and escapes into literal words and evaluates no expansions): the splitter is
`split_permission_flags`, shared between the editors and the helm's shape check; a `#` at the start of a word begins a
comment.

enforced_by: test:crates/farhelm-proto/src/launch.rs::custom_flags_preserve_literal_words_and_require_a_complete_choice

### R-EC7RJ: Where custom words go

Codex has no trust flags since protocol 106: its trust travels in the launch's per-session profile, so its custom option
words sit right before the resume selector, or before `{farhelm_args}` in a start command. The compiler also refuses the
harness-reserved options R-QTED7 names before a bare `--`.

enforced_by:
test:crates/farhelm-helm/src/launches.rs::custom_permissions_refuse_unsupported_modes_and_placeholder_words,
test:crates/farhelm-helm/src/launches.rs::custom_permission_words_replace_flags_on_every_supported_harness,
test:crates/farhelm-helm/src/launches.rs::custom_delimiter_keeps_every_farhelm_argument_in_options,
test:crates/farhelm-helm/src/launches.rs::antigravity_custom_delimiter_keeps_both_conversation_selectors_in_options,
test:crates/farhelm-helm/src/launches.rs::grok_build_custom_delimiter_never_turns_the_selector_into_prompt_text,
test:crates/farhelm-helm/src/launches.rs::codex_custom_flags_refuse_a_profile_option_before_the_delimiter

### R-XTVNJ: Templates keep custom words with Custom

Beyond R-P2C21 (custom words persist in templates and recent setups): the template stores the pairing explicitly.

enforced_by:
test:crates/farhelm-proto/src/launcher.rs::custom_templates_and_harness_switches_preserve_the_permission_contract,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::custom_words_are_cleared_by_a_later_templates_permission

### R-JY8JV: Custom is never remembered

Beyond R-P2C21: the remembered-permission read, its write validation and the successful-create projection all exclude
Custom; recent setups keep Custom and its words.

enforced_by: review

### R-AZKKN: One template application function

Beyond R-94924 (a template that does not apply is refused naming the field and applies nothing): the function is
`farhelm_proto::launcher::apply_template`, compiled into both the UI and the helm; a launcher state plus a template
gives a new launcher state or a refusal naming the field.

The refusal carries the template and the field, and carries the reason as data wherever the two surfaces word it
differently. The app words it with the names its forms show. The command line names a refused flag by its flag and a
refused template by its name and field, using command-line values where the two surfaces differ (shared reasons kept
verbatim, such as a retired agent type's, keep their shared wording). Neither side validates the template a second time.
Either may look at what the templates set to choose the next step it suggests.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::a_template_applies_kind_then_agent_type_then_the_rest,
test:crates/farhelm-proto/src/launcher.rs::a_field_that_does_not_apply_refuses_the_template_naming_it,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::template_refusals_use_the_forms_labels_and_the_command_lines_words_respectively

### R-4WMR6: Combining YOLO answers

The app's replay sets the draft from the folded state. The helm applies command-line flags through the same function,
then lets an explicit `--yolo` or `--no-yolo` replace the result (R-RWJSJ). An answer the user gives in the form is a
later edit.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_yolo_answers_cover_both_command_lines,
test:crates/farhelm-helm/src/agent_launch.rs::stacked_command_templates_need_an_answer_for_every_command_line,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::command_templates_combine_yolo_in_a_batch_across_picks_and_over_hand_edits,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::restart_with_combines_yolo_with_the_stored_command, review

### R-53JY9: One reconciliation

`reconcile_harness_selection` lives in the same module as `apply_template`, together with the model-catalog row type.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::setting_a_model_reconciles_as_choosing_it_by_hand

### R-TZYXB: Reconciling model and effort

Beyond R-CYK8Y (a known model ID with a single owner supplies the agent type): setting a model drops an effort the new
model does not offer. On a change of agent type, a matching destination catalog entry takes ownership of the model,
including an older entry; otherwise a custom model owned by the old agent type is cleared. With no agent type chosen, a
model only one agent type offers picks that type. Models are compared in the agent type's own catalog spelling, as the
launcher and the helm's compiler compare them. An agent type that borrows another's catalog rows
(`LaunchHarness::model_catalog`) is compared against those rows but never owns them, so a model alone still picks the
lending type and a model survives a switch between the two. Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm)
each borrow their terminal counterpart's rows.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::setting_a_model_reconciles_as_choosing_it_by_hand,
test:crates/farhelm-proto/src/launch.rs::antigravity_acp_borrows_antigravity_models_and_is_experimental,
test:crates/farhelm-proto/src/launcher.rs::older_catalog_models_pick_their_agent_for_templates_and_flags,
test:crates/farhelm-proto/src/launcher.rs::a_direct_variant_shares_its_drivers_models_without_owning_them,
test:crates/farhelm-proto/src/launcher.rs::a_custom_model_survives_switching_between_a_direct_variant_and_its_driver

### R-Q9RWS: What the fold refuses

Beyond R-94924, `apply_template` refuses a field that does not apply to the active launch kind, a retired agent type on
either tab, an agent-launch choice with no agent type (except a single-owner model), an ID reserved by the model
catalog, an effort or permission the agent type does not offer, an initial prompt while the agent type in effect after
the template's own agent choice is retired (the launcher shows no prompt box for a retired selection, so the prompt
would go unseen), a host the caller holds fixed, or a host no known install has (a host row in the identity-mismatch
phase does not count, exactly as for the create default). On the Command tab it also refuses a shell or directly
integrated agent such as Antigravity (Farhelm) as a declaration (R-YHNGN). `apply_template` also refuses a new
environment whose recipe or place the caller did not list. The Tensorlake account is a place like any other, so every
caller but `farhelm spawn`, which keeps its own host (R-1Z1R5), lists every place that exists, ready or not. That
includes a create that ends on an installed host, since an earlier template in its stack may name a new environment
(R-GGHZ4).

enforced_by: test:crates/farhelm-proto/src/launcher.rs::a_field_that_does_not_apply_refuses_the_template_naming_it,
test:crates/farhelm-proto/src/launcher.rs::a_cursor_template_requires_repair_before_save_or_application,
test:crates/farhelm-proto/src/launcher.rs::an_old_grok_template_requires_repair_before_save_or_application,
test:crates/farhelm-proto/src/launcher.rs::a_command_template_cannot_declare_a_direct_agent,
test:crates/farhelm-proto/src/launcher.rs::a_template_prompt_is_refused_while_a_retired_agent_is_selected,
test:crates/farhelm-proto/src/launcher.rs::a_template_for_the_account_needs_it_listed,
test:crates/farhelm-helm/src/agent_requests.rs::a_host_template_replaces_a_sandbox_template_below_it, review

### R-1Z1R5: Spawn's fixed host stays strict

Beyond R-4FDET (spawn refuses a template that sets a host): the removal of template assignments equal to held values is
the desktop launcher's, and `farhelm spawn` still treats any template host as a refusal of its fixed host.

enforced_by: review

### R-M72RW: The eligibility fold

Beyond R-W7W3F (which templates may be marked or launched directly): the fold lives in the protocol crate and judges a
single template for ⚡ marking, its hints and agent writes.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::quick_launch_requires_the_active_kinds_choice,
test:crates/farhelm-proto/src/launcher.rs::a_shell_template_is_eligible_and_only_applies_on_the_agent_tab,
test:crates/farhelm-proto/src/launcher.rs::a_cursor_template_requires_repair_before_save_or_application,
test:crates/farhelm-proto/src/launcher.rs::an_old_grok_template_requires_repair_before_save_or_application

### R-4AVYG: The Agent tab keeps its registration

enforced_by: test:crates/farhelm-proto/src/launcher.rs::stacked_quick_launch_tracks_order_and_dormant_choices

### R-JGKYE: Custom models are checked on save

Beyond R-HBESS (the save-time check against the custom agent grammar): the shared shape check applies it even when the
template gets its agent type from a draft or another template.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::a_custom_agent_template_checks_its_model_at_save_time

### R-5EZHH: Model-only templates are judged when applied

Beyond R-HBESS, a model-only template sets a model without choosing an agent type. No agent accepts a blank model ID or
one with whitespace, so both the app and the helm refuse those without knowing the agent.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_save_checks_text_without_tightening_storage,
test:crates/farhelm-proto/src/launcher.rs::template_save_checks_model_ownership,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval, review

### R-A2R2Q: One value check for template saves

Adding the value check (R-V8RAK) to the store's shape check or the stored-template check would break Delete with Undo or
configuration import for templates stored before it. The check returns every issue, so each caller can word its own
remedies. It judges a template stored without a launch kind by the kind its fields imply (R-43G42), and leaves a retired
agent type to the refusals that name it. It shares its test for another agent's model with `apply_template`.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_save_checks_agent_choices,
test:crates/farhelm-proto/src/launcher.rs::template_save_checks_model_ownership,
test:crates/farhelm-proto/src/launcher.rs::template_save_checks_text_without_tightening_storage,
test:crates/farhelm-helm/src/store/config_bundle.rs::every_grandfathered_template_shape_survives_a_move,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval, review

### R-0MJYJ: Catalog families

The catalog's versionless `family` names are the shorthand words. The `latest` marker selects the current model for each
harness even when older rows share that family.

enforced_by: test:crates/farhelm-helm/src/launches.rs::each_catalog_family_has_one_latest_per_harness,
test:crates/farhelm-helm/src/launches.rs::grok_family_keeps_the_older_id_and_uses_its_successor

### R-HX6HR: Family words wait for the catalog

The list is `CATALOG_FAMILIES` in `crates/farhelm-proto/src/launcher.rs`, and the helm test pins it to the set the helm
serves. An unlabelled exact agent name with no agent selected, such as `grok`, already has a meaning and need not wait;
a chosen shell or an agent no longer offered counts as none (R-5N5HH).

enforced_by: test:crates/farhelm-helm/src/launches.rs::catalog_families_match_the_launchers_reserved_words,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::agent_and_model_words_work_over_a_retired_agent_or_a_shell

### R-YMH1Y: The effective YOLO answer

Beyond R-3R2PJ (a custom agent declaration supplies the YOLO answer): the draft's explicit answer stays available to a
later built-in command, unless a template that gave a command line without an answer dropped it (R-GGHZ4).

enforced_by:
test:crates/farhelm-proto/src/launcher.rs::template_custom_declaration_only_drops_an_answer_with_a_new_line,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::generic_custom_command_template_clears_an_old_registration,
review

### R-7K330: The ID reservation guards new IDs only

`custom_agents::validate_id` (the shape plus the reservation) guards creating a registration (`CustomAgent::validate`)
and the agent CLI's `--agent`, which tries the built-in words first. Restart with… also asks it before offering to
register a deleted agent again, since Save would refuse the ID. Everything else that meets an ID checks only
`validate_id_shape`: an edit of an existing registration and a launch compiled from one (`CustomAgent::validate_saved`),
a stored session launch, and a template when it is saved or applied. An edit cannot introduce a reserved word, because
it keeps the ID of the row it rewrites.

Why: every new built-in agent type reserves its word, and a registration, session or template saved while that word was
a valid custom ID must keep loading; one stored session row that fails validation fails the supervisor's whole session
load.

For such a registration, `--agent <word>` names the built-in type, so the agent CLI cannot reach it by its ID, and the
agents listing can show a built-in row and a custom row with the same ID. R-8TTK1 states this as the product's
exception, and R-4R0NA and R-WF3TF point to it.

enforced_by: test:crates/farhelm-proto/src/custom_agents.rs::a_reserved_id_is_refused_for_writes_but_keeps_its_shape,
test:crates/farhelm-proto/src/session_launch.rs::a_stored_custom_launch_keeps_an_id_a_later_built_in_reserved,
test:crates/farhelm-supervisor/src/store.rs::a_custom_agent_row_whose_id_became_a_built_in_word_still_loads,
test:crates/farhelm-helm/src/custom_agents.rs::a_registration_whose_id_became_a_built_in_word_stays_editable,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_registration_whose_id_became_a_built_in_word_saves_edits_but_is_not_registered_again

### R-DG88S: One name for the field and its refusals

The launcher has no match of its own (R-48XTJ), so a refusal and the field it is about cannot drift apart. The name goes
with the limit: a session file has a path's, every other selector has the conversation ID's. The public contract's
wording and limit (R-3QHX9, R-B7AM8) do not follow the per-harness names.

enforced_by: test:crates/farhelm-proto/src/conversation.rs::a_refused_selector_names_the_agents_field,
test:crates/farhelm-proto/src/conversation.rs::named_conversation_ids_keep_the_custom_agent_contract,
test:crates/farhelm-helm/src/launches.rs::named_start_holds_ids_and_session_files_to_their_own_limits,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_a_named_conversation,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::restart_with_asks_for_what_the_agent_calls_its_conversation,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_hidden_character_in_a_conversation_is_visible_and_removable,
review
