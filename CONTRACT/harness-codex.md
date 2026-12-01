+++
kind = "harness"
scope = "Codex: flags, report pinning and ancestor correction, /clear confirmation, no shared background server, trust switch"
+++

# Codex

Codex's launch behavior, credentials, workspace trust and the Codex-specific rules of conversation tracking. Codex's
Guarded flags are listed with every harness's in R-ANTM3 (the launch-agent-options part). R-83YSA, R-ZED3J and R-C8CGS
cover the Muse and Pi trust switches too.

## Summary

**Launch**

- R-RA9ED: Farhelm-launched Codex sessions run without Codex's shared background server, even with hooks off, so their
  commands keep the session's environment and process ownership (legacy-session and running-process exceptions in
  detail).
- R-07Q6M: A Codex command launch gets `--no-daemon` through `{farhelm_args}` even with hooks off.
- R-SDCTZ: Custom Codex commands that put `{farhelm_args}` after `exec`, pass `--remote`, or run `codex agents` or
  `codex queue` fail; Farhelm neither detects them nor parses commands to make the flag fit.
- R-TYPC1: A custom Codex command that cannot accept `--no-daemon` where it placed `{farhelm_args}` fails visibly
  (accepted).
- R-0VWHZ: Farhelm passes `--no-daemon` without probing Codex's version (legacy sessions aside, R-RA9ED); Codex before
  0.156.0 refuses it and fails to start.
- R-AFG7P: Codex trust markers `{codex:trusted-cwd}` and `{codex:untrusted-cwd}` are filled wherever one is a whole
  argument of a command launch's start or resume command.

**Credentials on recipe hosts**

- R-V0VJX: Codex API endpoint supplies Farhelm's provider (ID `farhelm`) whenever Farhelm starts or resumes a Codex
  session, including Restart and opening a saved conversation by ID.
- R-QRTWV: The Codex endpoint's optional bearer is kept in the private state file with Claude's credentials and goes
  into the environment of new sessions and terminal tabs.
- R-0CBN3: A Codex command the user types into a tab uses the shell's ordinary Codex configuration, not Farhelm's
  endpoint provider.
- R-XM628: On upgrade, a stamp from an earlier Farhelm endpoint authorizes one cleanup of Farhelm's entries in
  ~/.codex/config.toml; afterwards delivery leaves that file alone; whether R-AHMF8's list of allowed agent
  configuration changes permits this cleanup is undecided (open question).
- R-0ZXXC: A tokenless Codex endpoint sends no Authorization header on a clean host or one whose only previous bearer
  was Farhelm's (not promised otherwise).
- R-B45ZG: Codex Subscription writes the selected login atomically to ~/.codex/auth.json (mode 0600), only when its name
  or revision differs from the last successful delivery.
- R-ZTN67: After delivery, Codex owns and refreshes auth.json; Farhelm never reads it.
- R-THQ98: The remembered Codex login survives switching to Endpoint or None, so returning to the same login does not
  overwrite Codex's refreshed file.
- R-EPPK8: Switching away from Codex Subscription leaves auth.json on the host; signing out in Codex removes it.
- R-FWND6: The Codex login editor explains that copies share a rotating refresh token (use one login per host),
  recommends a proxy, and makes the user responsible for the provider's terms.

**Workspace trust**

- R-83YSA: The Codex, Muse and Pi Settings pages each offer their own off-by-default trust switch for hosts that follow
  Settings.
- R-ZED3J: Granting trust to Codex, Muse or Pi leaves the agent's saved configuration unchanged.
- R-C8CGS: The Codex, Muse and Pi trust help explains that the repository's hooks, settings and commands may run as if
  the user had approved them.

**Hooks on injected launches**

- R-V4SDY: On injected Codex launches only, Codex prints a hook-trust warning above its composer, and any untrusted user
  hook in that configuration home also runs (accepted only until hook installation is an explicit, user-accepted step,
  R-TNYV2).
- R-40RP3: On an injected Codex launch, a trusted project's `.codex/` hooks run without Codex's per-hook review
  (accepted only until hook installation is an explicit, user-accepted step, R-TNYV2).
- R-MV6RX: Codex reports its conversation at the first prompt, not at process start, so a Codex session's identity
  arrives only after the user types.

**Conversation tracking**

- R-RA2K6: A reporting credential alone does not establish which Codex conversation is in the foreground.
- R-33R2M: Codex uses the positional corridor: the reporter spells the installed hook invocation, and the first process
  above it past narrow shell trampolines, under the agent terminal, is the emitter.
- R-X97H8: Once a Codex process is pinned, a later selection from a descendant leaves its conversation in place; with no
  pin, a shell or nested Codex can report first and become the pinned process (known gap).
- R-5BT5N: A proven-dead Codex pin releases for a fresh emitter only if absent from the new report's chain; unavailable
  process evidence never releases it.
- R-BT2N4: A recorded ancestor's verified Codex report corrects the pin and resume target and posts one notification per
  launch saying what Restart could have resumed; unverified reports change nothing.
- R-WB6GW: Codex runtime metadata must match the report; once bound, a different persistent thread cannot replace the
  file's identity; Resume uses the persistent thread ID.
- R-DJSKB: The Codex pin survives a supervisor restart, clears on every relaunch, and is not restored by an aborted
  relaunch.
- R-F4K1G: An unrelated rejected Codex report leaves the foreground identity untouched.
- R-PBPAY: A legitimate reported Codex `/clear` switches identity at once: the old conversation stops being offered and
  only the new one's exact file can make it resumable.
- R-EFH4B: A source-less Codex `Stop` from the pinned process only confirms an ownership-proven unready locator of the
  same runtime (exceptions in detail).
- R-CFPB4: Codex compaction preserves the conversation; a verified new conversation replaces it.
- R-WVNE3: Codex selection and confirmation reports both survive a supervisor outage and are applied in that order.
- R-GJ39Y: Codex sessions launched before the `Stop` subscription must be relaunched before conversations begun with
  `/clear` can become resumable (known gap).
- R-MDMWV: Custom Codex homes work through the exact reported path; Farhelm does not scan, infer another home or choose
  a newer file.
- R-E5EFM: Unverifiable historical bare Codex IDs remain stored but are not offered as resume targets, and are never
  guessed into a locator.
- R-BBB1K: Missing or changed Codex transcript evidence refuses Resume rather than launching fresh or selecting a
  different historical conversation.

## Rules

### R-RA9ED: No shared background server

A Codex session's commands must inherit that Farhelm session's environment and stay under its process ownership.

Exceptions: legacy sessions keep their old injection, which does not carry `--no-daemon`, so a legacy session can still
use the shared server when hooks are off or its hook injection is skipped. An already-running Codex process keeps its
old command until its next start, restart or resume (R-FMHBT).

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision, review

### R-07Q6M: `--no-daemon` in command launches

This applies to a command launch whose declared agent type is Codex.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision, review

### R-SDCTZ: Commands that cannot take `--no-daemon`

Codex refuses the flag in those positions. These are documented limitations, not shape checks added to Farhelm.

enforced_by: review

### R-TYPC1: A misplaced `{farhelm_args}` fails visibly

enforced_by: review

### R-0VWHZ: No version probing for `--no-daemon`

Older harnesses follow the support window (R-J5SR4) rather than getting compatibility code.

enforced_by: review

### R-AFG7P: Codex trust markers in command launches

This is the one exception to a command launch running as written, and it fills the markers exactly as a composed Codex
agent launch does (R-B4ZCE).

enforced_by: review

### R-V0VJX: Farhelm's Codex provider

This applies when a recipe selects Codex API endpoint.

enforced_by:
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_recipe_endpoint_is_independent_of_hooks

### R-QRTWV: The Codex endpoint's bearer

enforced_by: test:crates/farhelm-supervisor/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot,
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer,
review

### R-0CBN3: A typed `codex` is the user's

enforced_by: review

### R-XM628: One cleanup of Farhelm's old Codex settings

The stamp authorizes clearing `model_provider` when it selects `farhelm`, and `experimental_bearer_token` from that
provider table. The table itself and unrelated settings are preserved.

open-question: P0433.12 (R-AHMF8) says "Farhelm may change an agent's configuration only for the opt-in Claude trust
edit and the opt-in Grok and Antigravity hook files". P0060.4 lets a stamp for an earlier Farhelm endpoint authorize
"one cleanup of `model_provider`" and `experimental_bearer_token` in `~/.codex/config.toml`, which is not opt-in and not
on that list; today's code makes the cleanup. Does P0433.12's "only" cover this edit too, or only the capture and launch
paths its paragraph describes? The other side is R-AHMF8 (see also R-9MA1H), and R-BEPWX, R-DJAXT and R-3TB7V carry the
same question. Under I0001.2 (now R-STXSN) the product spec governs observable behavior, but both passages are product
spec, so the old precedence picks neither.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_none_cleans_legacy_endpoint_once_without_touching_auth,
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::codex_cleanup_keeps_provider_tables_and_unrelated_settings,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_absent_stamp_preserves_later_user_settings

### R-0ZXXC: A tokenless endpoint

Accepted gap: a host that had some other bearer configured is not covered.

enforced_by: review

### R-B45ZG: Delivering the Codex login

The file is the host's usual ~/.codex/auth.json.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_refresh_survives_reconnect_and_mode_changes_until_replacement,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::recreated_codex_login_is_delivered_after_none_preserved_the_old_seed,
review

### R-ZTN67: Codex owns auth.json after delivery

enforced_by: review

### R-THQ98: The remembered login survives mode switches

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_refresh_survives_reconnect_and_mode_changes_until_replacement

### R-EPPK8: auth.json stays until sign-out

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_none_cleans_legacy_endpoint_once_without_touching_auth,
review

### R-FWND6: The Codex login editor's warning

When one copy of a login renews, the other copies cannot renew and need a fresh sign-in, so the editor says to use one
login per host. It recommends a proxy or load balancer through an API endpoint for shared inference access and makes the
user responsible for following the provider's terms of service.

enforced_by: review

### R-83YSA: Codex, Muse and Pi trust switches

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::trust_agents_are_listed_at_their_own_numbers, review

### R-ZED3J: Trust per launch

enforced_by: review

### R-C8CGS: The trust switches' help

enforced_by: review

### R-V4SDY: The costs of injected Codex hooks

Beyond R-T520N (a documented vendor line is the accepted exception to hook invisibility): both costs are accepted
deliberately and scoped to the launches that carry the injected flags, not to Codex launches in general. On those, Codex
prints a hook-trust warning line above its composer, and with trust bypassed any hook the user has in that same
configuration home but has not trusted runs too. This is accepted only until hook installation becomes an explicit step
surfaced to the user, where the user is told what is being installed and accepts specific hooks; after that, launches no
longer pass the per-launch bypass (R-TNYV2).

enforced_by: review

### R-40RP3: Trusted project hooks on injected launches

Codex loads a project's hooks only once the folder is trusted (by Farhelm's Codex trust setting or the user's own answer
to Codex's trust prompt). This is accepted only until hook installation becomes an explicit step surfaced to the user,
where the user is told what is being installed and accepts specific hooks; after that, launches no longer pass the
per-launch bypass (R-TNYV2).

Why: trusting a workspace already hands its Codex configuration, MCP servers included, the ability to run commands, and
skipping injection there would drop conversation identity, and so resume, for trusted checkouts.

enforced_by: review

### R-MV6RX: Codex identity arrives at the first prompt

Beyond R-K9YVJ (Codex, Muse and Antigravity report at the first prompt): Codex fires `SessionStart` at the first prompt
rather than at process start, where Claude's report arrives at startup.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_never_prompted_codex_restart_says_when_restart_becomes_available,
review

### R-RA2K6: The credential is not foreground proof

Codex admission needs process and record proofs as well (R-33R2M, R-X97H8, R-BT2N4).

enforced_by:
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation

### R-33R2M: The Codex corridor

The hook records its own process ancestry, which the supervisor anchors at the session's agent terminal's root process.
The reporter must spell the installed invocation (`<farhelm> internal hook …`). An interactive shell or a script that
invokes the hook reports for its own process. Renamed Codex executables work. Resident launchers, scripts, shells and
package managers above the emitter are launch ancestry and work with this rule.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_renamed_codex_image_can_emit_the_hook,
test:crates/farhelm-supervisor/src/procs.rs::a_package_wrapper_above_codex_is_launch_ancestry,
test:crates/farhelm/tests/e2e/codex_identity.rs::resident_codex_launcher_captures_and_resumes_its_child

### R-X97H8: The Codex pin

A child that runs a valid hook before Codex reports can become the first pinned process. Once the parent has a pin, a
descendant cannot take over its conversation.

Known gap: with no pin, a shell or a nested Codex can report first.

enforced_by:
test:crates/farhelm/tests/e2e/codex_identity.rs::a_shell_child_can_report_first_until_its_codex_parent_reports,
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation

### R-5BT5N: Releasing a dead Codex pin

A pin whose process is gone, reused or non-running releases for a fresh emitter only if the pin is absent from the new
report's chain, after ancestor correction is considered. Descendants cannot inherit authority after its exit: a
descendant whose report still contains the pinned process stays refused even after that process exits.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain

### R-BT2N4: Ancestor correction

The notification explains what a Restart before the correction could have resumed. An ancestor's source-less `Stop` can
make this correction too. An unverified record or ancestor changes nothing, and a not-yet-resumable ancestor `Stop` is
acknowledged without effect.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_ancestor_correction_is_verified_and_notified_once,
test:crates/farhelm/tests/e2e/codex_identity.rs::child_first_codex_capture_corrects_and_resumes_the_parent

### R-WB6GW: Codex runtime and thread identity

Farhelm verifies the exact reported transcript's root-session metadata. The durable locator keeps the runtime session
identity separate from the persistent thread identity, and Resume substitutes the persistent thread ID.

Why: process ancestry alone cannot distinguish threads sharing a process.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::codex_rejects_internal_metadata_even_when_its_runtime_id_matches,
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_verified_codex_locator_resumes_its_persistent_thread_not_its_runtime_session

### R-DJSKB: The pin's lifetime

enforced_by: review

### R-F4K1G: Unrelated rejected reports

enforced_by: review

### R-PBPAY: `/clear` switches identity

The switch happens even when the new transcript is not yet persisted.

enforced_by: review

### R-EFH4B: What a Codex `Stop` may do

Beyond R-BT2N4: a source-less `Stop` from the pinned process can confirm only an ownership-proven, unready locator with
no established thread, for the same runtime and a compatible exact path, once the file exists; it may fill an absent
path. Its ready or already withdrawn bindings return before vendor I/O, and it cannot select another conversation or
recheck an already resumable binding.

Exception: a recorded ancestor's `Stop` instead verifies its own record as a selection and corrects only when resumable.

A `Stop` acknowledged without effect writes no pin.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_pending_clear_promotes_only_its_exact_unchanged_transcript,
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs::drift_codex, review

### R-CFPB4: Compaction

enforced_by: review

### R-WVNE3: Reports across a supervisor outage

Selection is the `SessionStart` report and confirmation the `Stop` report; both are applied when the supervisor returns.

enforced_by: review

### R-GJ39Y: Sessions from before the `Stop` subscription

enforced_by: review

### R-MDMWV: Custom Codex homes

No directory scan or home inference takes part, so a configured custom home works without becoming a second source of
truth.

enforced_by: review

### R-E5EFM: Historical bare Codex IDs

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_legacy_bare_codex_thread_never_offers_resume,
test:crates/farhelm-supervisor/src/service/core.rs::a_historical_codex_row_without_provenance_offers_no_resume_after_reload

### R-BBB1K: Missing or changed evidence refuses Resume

enforced_by: review
