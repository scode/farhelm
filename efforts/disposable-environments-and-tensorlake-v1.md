# Bring disposable environments and Tensorlake to v1

Status: open

Bring Farhelm's disposable-environment support — especially session-owned Tensorlake sandboxes — to a non-experimental
v1 release while removing the Tensorlake-vs-Podman binary assumptions that leaked into the shared abstraction. Today
session-owned sandboxes can keep billing silently after a stop or when forgotten, the onboarding and recipe flows have
multi-step friction, and Tensorlake is still marked Experimental; fixing those on top of clean provider abstractions
avoids compounding rework for Podman and future providers (such as Fly.io). Podman remains separately experimental
(R-2XF7D); exiting Experimental in this effort applies to Tensorlake.

A historical walkthrough of the earlier Tensorlake experience (23 screenshots from isolated runs with placeholder
credentials; login and shared-card screens predate subsequent changes) is at
`https://snippets.scode.org/s/farhelm-tensorlake-e2e-current/`. The first non-UX fixes (Wave 0) have already landed:
hiding unavailable places on shared recipe cards ([#4934](https://github.com/scode/farhelm/pull/4934/changes)), global
Managed checkout history across hosts ([#4938](https://github.com/scode/farhelm/pull/4938/changes)), skipping Claude
Code's first-run setup on recipe hosts ([#4943](https://github.com/scode/farhelm/pull/4943/changes)), and auto workspace
trust in disposable sessions ([#4955](https://github.com/scode/farhelm/pull/4955/changes)). Separately,
[#5221](https://github.com/scode/farhelm/pull/5221/changes) stopped storing and delivering OAuth and subscription
logins, narrowing the final credentials wave to API forwarding and recipe tunnels, and
[#5778](https://github.com/scode/farhelm/pull/5778/changes) /
[#5782](https://github.com/scode/farhelm/pull/5782/changes) brought outbound tunnels to ordinary SSH hosts.

## Audit findings (2026-12-19)

A codebase audit before starting Wave 1 confirmed that `farhelm-supervisor` has no disposable-provider lifecycle
dispatch (`service/sweep/podman.rs` and `service/teardown.rs` cover scoped Podman cleanup and legacy containerized-
session teardown) and that core approval, lifecycle dispatch, and confirmed destruction stay behind provider boundaries.
It also found a binary "Tensorlake (single cloud account) vs. Podman (host-backed)" split across the helm and GUI:

- **Cost and lifecycle proxies:** `ProviderKind` has no explicit policies for running cost, Stop behavior on
  session-owned environments, auto-suspend eligibility, or automatic start from `Stopped`. `manager.rs`'s
  `AttemptOutcome::Stopped` opens the auto-start gate whenever `place_host().is_none()` (latent today because Tensorlake
  reports `Suspended`, not `Stopped`, and making the gate false alone also sets `waiting_for_place: true`, which hides
  `Resume` in the GUI). `hosts/offers.rs` omits `Stopped` from the `Update`/`Rerun` exclusion even though the helm
  refuses it. Generic `Stopped` text hardcodes `"container"` in helm `sessions.rs` and GUI `hosts/identity/phase.rs`.
- **Legacy Tensorlake wire and host views:** `HostState::TensorlakeChanging` / `HostStateView::TensorlakeChanging`
  (`"tensorlake-changing"`, R-43KJ4) and `farhelm_proto::tensorlake::{LifecycleDirection, TunnelView, TunnelState}` are
  shared across providers. `HostView` still carries a parallel `tensorlake: Option<TensorlakeHostView>` beside
  `environment` (which is why `phase.rs` reads size from `host.tensorlake` and `credential_warning`/`tunnels` are
  duplicated).
- **Split creation consent and recipe state:** `sessions/sandbox.rs`, `provisioning/tensorlake_add.rs`, `hosts/add.rs`,
  `hosts/setup.rs`, `launcher/`, and `ProviderUi` couple billed-create consent directly to
  `farhelm_proto::tensorlake::Settings` (`create_without_asking`) and conditionally required `RecipeSize`.
  `RecipeBuilds` lives inside `src/tensorlake/build.rs`, `RecipeView`/`RecipeState` carry flat top-level Tensorlake
  snapshot fields while `settings/recipes/places.rs` drops any `RecipePlaceView` without a `host()`, and
  `settings/recipes.rs` references `Place::TensorlakeAccount` directly. `tensorlake/recipes.rs` maps any remaining
  Podman cleanup refusal to a Tensorlake snapshot error.
- **Latent/signature leaks:** `remove_host_for_agent` (`agent_requests.rs`, unreachable for Podman today because
  `resolve_host` drops session-owned hosts), `probe_owned` checking `row.tensorlake.is_some()`
  (`provisioning/service.rs`), `ProviderHandle::preflight_agent_launch(place, &Tensorlake)`, helm `agent_requests.rs`
  defaulting an explicit `--recipe` without `--container-host` to Tensorlake, and hardcoded `"sandbox or container"`
  strings outside `environment_ui.rs`.

## Constraints

Every increment follows the provider-exhaustiveness rules (`AGENTS.md`, "Code rules";
`crates/farhelm-helm/src/environment/mod.rs`; `crates/gui/farhelm-gui/src/environment_ui.rs`):

- Keep `farhelm-supervisor` free of disposable-provider lifecycle logic.
- Decide cost- and lifecycle-dependent behavior (running cost, Stop behavior on session-owned machines, auto-suspend
  eligibility, automatic start from `Stopped`, creation consent) through explicit exhaustive `ProviderKind` policies —
  never through `place_host()`, `is_session_owned`, or host kind as a proxy for "billed".
- Keep helm-written provider text in `crates/farhelm-helm/src/environment/` (beside `suspended_refusal`) and GUI
  provider wording in `crates/gui/farhelm-gui/src/environment_ui.rs`. Never hardcode provider nouns (`"sandbox"`,
  `"container"`, `"Container host:"`) or `"sandbox or container"` outside exhaustive provider homes.
- Do not read `state.tensorlake.settings()` or pass `farhelm_proto::tensorlake::Settings` through provider-generic helm
  or GUI signatures. Any setting introduced before Wave 4 (such as an auto-suspend duration) lives in a provider-neutral
  home, not in `tensorlake::Settings`.
- Add no new per-provider columns to `hosts`; new durable environment facts (such as suspension timestamp and cause) get
  provider-neutral columns, and any new stored field respects config-bundle export/reset and import-blocking rules.
- Keep `"Prepare"` provider-internal (never expose systemd/snapshot preparation as a shared user concept), place any new
  shared recipe endpoints under `/api/recipes/...` rather than adding to `/api/tensorlake/recipes`, and keep persisted
  `state_json` backwards-compatible when reshaping `RecipeState`.
- Each step updates the product and module rules it changes; specify provider-neutral behavior in
  `crates/farhelm-helm/src/environment/CONTRACT.md`, not only in the Tensorlake-scoped `environments-sandbox-sessions`
  part.
- Keep Waves 1–4 focused on sandboxes working smoothly with an API endpoint or load balancer; broader credentials and
  API-forwarding setup wait for Wave 5 (still excluding vendor OAuth and subscription logins per R-RCF9H).
- Defer heavy structural migrations until a third provider is actually being built: normalizing `hosts` off
  `kind = 'ssh'` and flat columns, collapsing `HostKind`'s parallel provider variants, widening `RemoteRoute` beyond
  `ssh` / `podman exec` child processes, non-systemd / non-snapshot preparation, loosening `apt`/systemd recipe
  requirements, and renaming the active `/api/tensorlake/recipes` CRUD URLs.
- Keep post-v1 items (`## Tensorlake` → `### v2` in `TODO.md`) and the live Tensorlake SSH-gateway channel investigation
  (`lore/2026-11-07-tensorlake-gateway-forwarded-channels.md`) outside this effort.

## Direction and reassessment

These are candidate directions, not a fixed contract; reassess after each independently useful step before scheduling
the next.

### Wave 1 — Running, stopping, and billing safety

Split into small, independently reviewable steps so high-risk safety decisions (auto-suspend) do not hold up safer Stop
controls:

- **Step 1a — Billing-safe Stop and foundational lifecycle policies.** Add explicit exhaustive `ProviderKind` policies
  (running cost, session-owned Stop behavior, and automatic start when `Stopped` — publishing `waiting_for_place` from
  place availability alone so manual start never hides `Resume` in the GUI). Fix `hosts/offers.rs` to suppress
  `Update`/`Rerun` on `Stopped` hosts and move helm `Stopped` text into `environment/mod.rs` and GUI `Stopped` text into
  `environment_ui.rs`. Keep the current wire and agent phase vocabulary (`tensorlake-changing`) out of this step. On
  session-owned environments whose Stop policy replaces plain `Stop`, offer `Stop and suspend` across the row, menu, and
  open-session header even when no extra terminal tabs are open, using the same clicked-session Stop guards and fresh
  host activity check on every surface (saying that other sessions freeze even when the quiet-host rule permits
  proceeding without a question, per R-W3T7H, R-N0VYH, R-HXPNJ, and R-8WQ9G). Decide with the maintainer during planning
  whether the clicked session's own `Running` status counts in that activity check (today it does, so stopping a working
  agent always asks even with session confirmations skipped; update R-N0VYH/R-0QQ0X or R-CR7XB/R-0CP42 accordingly). If
  ownership or provider is unresolved (missing or pending host view), withhold plain `Stop` and explain why rather than
  falling back to the ordinary path; recheck at dispatch and refuse an ineligible plain UI `Stop` at the helm while
  keeping shared `do_stop_session`, Podman, standalone sandboxes, and single-session agent `Stop` (R-CH25D / R-1K60C)
  unchanged. Exclude affected rows from plain bulk `Stop` with an explicit explanation until Step 1d lands (narrowing
  R-RY01J's Stop half). Distinguish the Stop-and-suspend outcomes with typed helm markers rather than error strings:
  confirmed clean Stop + failed Suspend (offer `Suspend` alone with fresh activity consent), incomplete cleanup
  (suspension deliberately skipped per R-CCZG5 — decide during planning whether to offer one-click Suspend or leave to
  ordinary Suspend), marked 20-second reply-bound timeout (R-KND66 / R-QNYE5 — both stages uncertain, show uncertainty
  until settled and never infer clean Stop or auto-retry), and unmarked supervisor timeout (R-J29DE, Stop failure).
  Updates R-5Y41Z, R-JNWNQ, R-WK9P2, R-HE14H, R-RY01J, R-JXX48, R-3B3G0, and `environment/mod.rs` module docs (plus
  R-CCZG5, R-KND66, R-QNYE5, R-J29DE, R-N0VYH/R-0QQ0X or R-CR7XB/R-0CP42 as decided). Order the stack so the billed-Stop
  change does not wait on unrelated cleanup.
- **Step 1b — Main-window running/billing visibility, Hosts panel polish, and lifecycle vocabulary.** Per-session
  sandboxes are omitted from the host rail today (R-E8CPJ), leaving no quick count or indicator in the main window of
  running or possibly-billing sandboxes (including failed/zero-session launches, outstanding creates, unconfirmed
  transitions such as `Suspending`, unknown provider observations, and disconnected hosts). Add main-window visibility
  driven by the running-cost policy and observed provider state (distinct from connectivity and without claiming billing
  ended from a blocked dial alone). Polish Hosts panel entries: friendlier display labels derived from
  `ProviderHandle::name()` + recipe/session while retaining exact resource names for diagnosis and deletion, clean up
  the generic `Settings` menu wording (`Connection, appearance, and permissions` / `Edit this host's connection…`) where
  appropriate, add optional allocated size (sourced from the binding, not today's edited recipe) to
  `EnvironmentHostView`, retire `HostView.tensorlake` and its duplicate `credential_warning`/`tunnels` fields (retaining
  ordinary SSH tunnel fields and exact deletion targets), fix the hardcoded `"Container host:"` label in
  `hosts/identity/phase.rs`, and clean up shared lifecycle/tunnel vocabulary: move `LifecycleDirection`, `TunnelView`,
  and `TunnelState` out of `farhelm_proto::tensorlake`, rename the Rust `TensorlakeChanging` variants to a
  provider-neutral name that also covers Podman's `starting: true`, re-home R-43KJ4 in `environment/CONTRACT.md`, and
  preserve `"tensorlake-changing"` in serialization, diagnostics, and `farhelm agent hosts` discovery unless an explicit
  compatibility change is decided.
- **Step 1c — Auto-suspend idle billed environments.** While the helm is connected, Tensorlake's 30-minute idle timeout
  never fires because the connection counts as activity, so forgotten sandboxes bill indefinitely (accepted for the
  first version on 2026-11-08, wanted for v1, e.g., after the agent has been idle for a while). Reverses R-AM9XZ,
  reconciles R-655AB for covered hosts, and interacts with R-4TF9J (no automatic resume) and R-0AT2H (activity consent),
  so settle these decisions before planning: what host-wide activity signals block auto-suspend (running agent,
  foreground shell processes, extra tabs, pending user or agent-initiated work, zero-session launch leftovers), default
  duration, whether standalone sandboxes are covered, provider-neutral preference storage (not `tensorlake::Settings`),
  and helm-owned timer + recheck + cancel semantics. Persist suspension timestamp and cause (user, Stop and suspend,
  idle, unknown) in provider-neutral `hosts` columns (replacing `tensorlake_suspended_at`), preserving unknown cause for
  migrated legacy rows and externally observed suspensions and never overwriting a known cause on an idempotent request
  (R-VX6TW).
- **Step 1d — Grouped bulk `Suspend`, `Resume`, and `Stop and suspend`.** Support bulk lifecycle actions in the session
  list (updating R-KCWCF's bulk half while keeping its template half until Wave 3). Offer grouped `Stop and suspend` for
  billed rows while keeping them out of plain bulk `Stop`. Group marked sessions by environment host, explain mixed
  selections (which sessions stop, which other sessions freeze, and which rows are skipped) before dispatch, ask
  host-wide activity consent once per host (covering unmarked sessions), Suspend/Resume once per host, and for grouped
  Stop and suspend have the helm complete every selected Stop on a host cleanly before suspending once (withholding
  Suspend on any host with a refused, incomplete, or unresolved Stop while keeping other hosts independent). Reconcile
  R-X4PSX, R-G7ACS, R-RY01J, and R-YRP81, and route shared bulk and collective wording through `environment_ui.rs`.

### Wave 2 — Recipes, creation consent, and host-vs-session unification

- **Provider-neutral creation consent and proposed-work projection first.** Move billed-create consent and proposed-work
  projection ahead of Wave 2 UX changes (not Wave 3), because unifying `Add host` and `New sandbox` and making recipe
  size optional both touch `sessions/sandbox.rs`, `provisioning/tensorlake_add.rs`, `hosts/add.rs`, `hosts/setup.rs`,
  `launcher/`, and `ProviderUi`. Project proposed work for `(recipe, place, ownership)` (prerequisites, needed build/
  prepare, billing, applicable resources, confirmation), keep account reads and skip authorization with the provider,
  bind consent to the disclosed work at admission, and preserve the launcher's one-use stale-skip guard and separate
  agent approvals (preserving R-8N38Y, R-NHF77, and R-H5QV0 until deliberately revised).
- **Unified per-place recipe read model and registry cleanup.** Key recipe readiness by `(recipe, Place)` with typed
  provider details so non-host-backed places render alongside host-backed places in `settings/recipes/places.rs`, remove
  the `Place::TensorlakeAccount` special case in `settings/recipes.rs`, move `RecipeBuilds` and shared recipe/build
  helpers out of `src/tensorlake/` (fixing `tensorlake/recipes.rs`'s Podman deletion misattribution), make recipe sizing
  optional/provider-scoped, and verify port-22 bind constraints before relaxing them.
- **Unify standalone sandbox hosts (`Add host`) and per-session sandboxes (`New sandbox`).** Reconcile auto-build vs.
  refuse-if-unbuilt, Tensorlake's 24 h Usage Credits rule (`timeout_secs: 0`) vs. Farhelm's 30-minute session timeout,
  rail icon vs. hidden, and five-step creation plan vs. inline confirmation, while preserving intentional ownership
  differences (cleanup, trust, agent access, last-session deletion). Decouple `AddHostDialog` and `hosts/setup.rs` from
  hardcoded `SSH | Tensorlake`.
- **Unbuilt recipes and Prepare visibility.** Handle unbuilt recipes in the session launcher (saving a recipe does not
  build a snapshot, and the launcher currently disables it as `No snapshot yet` with no inline Build action or link to
  Recipes). Eliminate or surface the two-stage Build plus hidden ~1-minute Prepare stall (on first launch, after >24 h,
  or after a Farhelm update) with no combined Build + Prepare or explicit "Prepare now" action — while keeping Prepare
  provider-internal in the shared model.
- **Align launcher agent selection with recipes.** Managed Ubuntu installs only Claude Code and Codex while the launcher
  presents all built-in agents as selectable; distinguish Farhelm-installed harnesses from custom-base software and
  design recipe-dependent selection (likely installing the chosen harness on demand, once availability, trust, and
  credential rules are settled).
- **Recipe maintenance friction.** Address immutable recipe names (considering a display label or explicit retirement
  before changing keys referenced by hosts/templates/credentials), deletion blocked by referencing/suspended sandboxes
  (preserving transactional credential safety on Resume), and disk shrinks below the existing snapshot size failing
  until a manual snapshot rebuild.

### Wave 3 — Session launcher polish

- Remove the permanent `tl sbx ssh keys add` registration command block from the session launcher (which currently
  pushes the Agent section below the fold when Managed checkout is selected); move SSH key registration exclusively into
  Settings / setup wizard with an easy jump from the launcher, preserving the registration-failure remedy.
- Restore `Save as template` in the launcher footer for sandbox launches (currently omitted, forcing manual rebuild in
  the Templates dialog; reverses R-KCWCF's template half), saving `(recipe, place)` rather than a disposable host ID.
- Surface Tensorlake sandboxes in the session launcher before setup is complete (today `New sandbox` is hidden entirely
  until a Tensorlake API key is saved), linking into Wave 4's setup flow.
- Replace binary `container_hosts` vs. `TensorlakeAccount` placement in templates (`apply_template` skipping
  `known_places` for non-host places), `Preferences::last_container_host`, and the agent CLI's `--container-host`
  default (coordinate with v2's agent-requested hosts so the CLI changes once). Clean up the latent admission/launch
  leaks (`ProviderHandle::preflight_agent_launch`, `remove_host_for_agent` wording, and `probe_owned`'s synthetic-
  destination / copied-state guard).

### Wave 4 — Holistic Settings tabs, setup wizard, and exiting Experimental

- Rework onboarding and Settings together once Waves 1–3 simplify the underlying flows: consider top-level Settings tabs
  (`General` and `Tensorlake`) and/or a Tensorlake setup wizard covering the six-stop first-time flow (Settings →
  Tensorlake → external `tl sbx ssh keys add` → Credentials → Recipes → Build snapshot → New session), starter recipe
  and inline credential creation in the recipe editor, fixing the crowded Settings → Tensorlake viewport (where the
  experimental banner and plaintext storage box hide the SSH key card below the fold) and dropping/replacing the
  Experimental banner for Tensorlake v1, removing the duplicated Tensorlake API key form from the top of Settings →
  Credentials (updating links that point there), surfacing the provider-neutral environment preferences from Step 1c,
  and updating the welcome card. Keep Settings account/key plumbing and config-bundle secret handling
  provider-extensible.

### Wave 5 — Credentials (completes v1)

- Farhelm no longer ships OAuth or subscription credentials onto hosts, so the only automatic agent authentication it
  sets up is a recipe API endpoint, typically reaching a proxy or load balancer on the helm's side through a recipe
  tunnel. Today the user wires up the agent's base URL, a named endpoint token from Credentials if required (R-M2496),
  and a matching row under Tunnels to your side when the endpoint is reached through the helm (R-Q5RRJ) by hand in the
  recipe editor. Make that credential-plus-tunnel pairing straightforward for recipes shared by many concurrent
  sandboxes (building on the outbound tunnels ordinary SSH hosts now share), keeping direct endpoints and tokenless
  configurations usable, keeping secrets out of build/preparation, templates, and progress, and verifying concurrent
  tunnel isolation and cleanup.

### Reassessment after Step 1a

After Step 1a lands, reassess: is every cost- and Stop-dependent decision answered by the new `ProviderKind` policies
with no new `place_host()`, host-kind, or `state.tensorlake` reads in shared code? After a tabless Stop, a failed
Suspend, and a 20-second timeout, can the user tell from the row, header, and Hosts panel which machines may still bill
and recover without stopping or silently freezing another session (main-window visibility is Step 1b)? Did dropping
plain Stop leave any path (row, menu, header, bulk, or unresolved host metadata) where a session-owned billed
environment stops its agent and keeps running without warning? If any gap remains, fix that first; otherwise confirm
whether Step 1b (main-window visibility and Hosts polish) or Step 1c (auto-suspend, once its decisions are settled) is
the right next step.
