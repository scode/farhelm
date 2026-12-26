# Bring disposable environments and Tensorlake to v1

Status: paused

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
trust in disposable sessions ([#4955](https://github.com/scode/farhelm/pull/4955/changes)). Wave 1's first slice
(billing-safe `Stop and suspend` for session-owned sandboxes and foundational `ProviderKind` Stop/auto-start policies)
landed in
[#5796](https://github.com/scode/farhelm/pull/5796/changes)–[#5799](https://github.com/scode/farhelm/pull/5799/changes).
Separately, [#5221](https://github.com/scode/farhelm/pull/5221/changes) stopped storing and delivering OAuth and
subscription logins, narrowing the final credentials wave to API forwarding and recipe tunnels, and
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

These are candidate directions, not a fixed contract. Size each planning sitting by confidence rather than taking one
TODO per sitting: capture and plan together everything whose design is clear enough to stay current — keeping distinct
pieces as separate focused plans rather than squishing them into large multi-PR plans — and pause to reassess at wave
boundaries where later UI or architecture depends on what earlier waves actually land.

### Wave 1 — Running, stopping, and billing safety

Step 1a (`disposable-billing-safe-stop`,
[#5796](https://github.com/scode/farhelm/pull/5796/changes)–[#5799](https://github.com/scode/farhelm/pull/5799/changes))
landed billing-safe `Stop and suspend` across individual session surfaces, helm refusal of plain UI `Stop`, typed
failure/uncertainty markers, bulk `Stop` exclusion for billed/unresolved hosts, and `ProviderKind` policies for
session-owned `Stop` and automatic start from `Stopped` (fixing `waiting_for_place`, `hosts/offers.rs`, and `Stopped`
wording). Two Step 1a decisions are settled for later bulk/lifecycle work: the clicked agent's own `Running` status is
excluded from `Stop and suspend`'s host activity check (other activity, unknown/stale status, and incomplete info still
prompt), and incomplete cleanup (R-CCZG5) skips suspension while offering one-click `Suspend` recovery with a fresh
activity check (matching confirmed clean Stop + failed Suspend, never repeating Stop). As agreed during Step 1a
planning, adding the `ProviderKind` running-cost policy was deferred to Step 1b where it first has a display consumer.

**Recommended next horizon (finish Wave 1 in one planning sitting):** Now that Step 1a has validated the `ProviderKind`
policy pattern and single-session `Stop and suspend` mechanics, all three remaining Wave 1 pieces (**1b**, **1c**, and
**1d**) are well-understood and high-confidence. Waiting for separate sequential sittings between 1b, 1c, and 1d would
add two extra synchronous human planning/review cycles without teaching us much that we do not already know —
auto-suspend's open product calls (idle signals, default duration, standalone coverage) are ordinary up-front planning
questions, not unknowns that require observing 1b on `main` first.

Capture **1b, 1c, and 1d** together and plan them in **one sitting** (one questions page covering all of Wave 1) as
**three separate focused plans** rather than squishing them into one larger multi-PR plan:

- Queue **1b** first, since retiring `HostView.tensorlake`, moving shared lifecycle/tunnel types, and adding the
  running-cost policy touch shared proto/helm/GUI types.
- Queue **1d** ahead of **1c** (ordered `(after 1b)` if 1b's shared type renames would cause rebase churn, or
  unconstrained if file overlap is minimal). Grouping bulk `Stop and suspend` shares the underlying suspension path with
  auto-suspend: today `Stop and suspend` invokes the same boolean suspension operation with no cause, and an idle timer
  could observe the first stopped agent during a multi-session bulk `Stop and suspend` before the group finishes and
  freeze a host whose next Stop fails.
- Order **1c** `(after 1b)` and `(after 1d)` (or agree on the shared inhibition/cause contract up front in the same
  sitting) so auto-suspend builds directly on 1b's running-cost policy and cleaned-up `HostView` and covers both single
  and grouped Stop-and-suspend paths cleanly, while keeping auto-suspend's safety review self-contained so a block in 1c
  cannot stall 1b or 1d.

Remaining Wave 1 scope:

- **Step 1b — Main-window running/billing visibility, Hosts panel polish, and lifecycle vocabulary.** Per-session
  sandboxes are omitted from the host rail today (R-E8CPJ), leaving no quick count or indicator in the main window of
  running or possibly-billing sandboxes (including failed/zero-session launches, outstanding creates, unconfirmed
  transitions such as `Suspending`, unknown provider observations, and disconnected hosts). Add the explicit
  `ProviderKind` running-cost policy and main-window visibility driven by it and observed provider state (distinct from
  connectivity and without claiming billing ended from a blocked dial alone). Polish Hosts panel entries: friendlier
  display labels derived from `ProviderHandle::name()` + recipe/session while retaining exact resource names for
  diagnosis and deletion, clean up the generic `Settings` menu wording (`Connection, appearance, and permissions` /
  `Edit this host's connection…`) where appropriate, add optional allocated size (sourced from the binding, not today's
  edited recipe) to `EnvironmentHostView`, retire `HostView.tensorlake` and its duplicate `credential_warning`/`tunnels`
  fields (retaining ordinary SSH tunnel fields and exact deletion targets), fix the hardcoded `"Container host:"` label
  in `hosts/identity/phase.rs`, and clean up shared lifecycle/tunnel vocabulary: move `LifecycleDirection`,
  `TunnelView`, and `TunnelState` out of `farhelm_proto::tensorlake`, rename the Rust `TensorlakeChanging` variants to a
  provider-neutral name that also covers Podman's `starting: true`, re-home R-43KJ4 in `environment/CONTRACT.md`, and
  preserve `"tensorlake-changing"` in serialization, diagnostics, and `farhelm agent hosts` discovery unless an explicit
  compatibility change is decided.
- **Step 1c — Auto-suspend idle billed environments.** While the helm is connected, Tensorlake's 30-minute idle timeout
  never fires because the connection counts as activity, so forgotten sandboxes bill indefinitely (accepted for the
  first version on 2026-11-08, wanted for v1, e.g., after the agent has been idle for a while). Reverses R-AM9XZ,
  reconciles R-655AB for covered hosts, and interacts with R-4TF9J (no automatic resume) and R-0AT2H (activity consent),
  so settle these decisions during planning: what host-wide activity signals block auto-suspend (running agent,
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
- **Failed-delete error visibility in sidebar attention (added during Step 1b review, 2026-12-20).** When deleting a
  disposable environment fails, the sidebar attention row currently shows only **Delete failed** and leaves the
  provider's error reason in Hosts despite `R-4S0RT`. Surface the actual failure reason directly in sidebar attention
  without redaction or hiding, keeping Hosts (**Details**) for retry.

### Wave 2 — Recipes, creation consent, and host-vs-session unification

**Horizon:** Wait until Wave 1 lands before planning Wave 2. Wave 2's host-creation unification and consent projection
build directly on the cleaned-up `HostView`, `ProviderKind` policies, and `hosts/` shapes that 1b and 1c establish, and
Wave 2 brings substantial UX decisions of its own that would bloat the Wave 1 planning sitting. Once Wave 1 lands, aim
to plan Wave 2 in **one sitting** as **separate focused plans** (with `(after ...)` ordering where later pieces build on
earlier ones): creation consent projection and the per-place recipe model / `RecipeBuilds` foundation first, then
`Add host` vs. `New sandbox` unification, unbuilt recipes / Prepare visibility, recipe maintenance, and — if settled
enough, otherwise split to a later sitting — recipe-aligned agent selection.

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
- **Simplify idle auto-suspend to check only the actual agent, not extra shell-tab processes (added during Step 1c
  review, 2026-12-21).** Drop extra shell-tab child-process inhibition (`TabInfo.has_running_children` and supervisor
  shell-tab process sampling) so a background loop in an extra shell tab does not keep a sandbox billing and the check
  no longer depends on Linux's `CONFIG_PROC_CHILDREN`. Independent of the other Wave 2 plans.

### Wave 3 — Session launcher polish

**Horizon:** Wait until Wave 2 lands because Wave 2 reshapes the launcher's recipe, Prepare, and agent-selection flow.
Once Wave 2 lands, all of Wave 3 is small and high-confidence enough to plan in **one sitting** as separate focused
plans (launcher UI polish vs. template/CLI/latent placement cleanup); reassess then whether Wave 4's Settings/wizard
work is also settled enough to plan in the same sitting.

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

**Horizon:** Wait until Waves 1–3 simplify the underlying flows (or plan in the same sitting as Wave 3 if Wave 2 leaves
the launcher and recipe flows settled). Plan as one sitting, splitting into separate plans if distinct parts can land
cleanly on their own.

- Rework onboarding and Settings together once Waves 1–3 simplify the underlying flows: consider top-level Settings tabs
  (`General` and `Tensorlake`) and/or a Tensorlake setup wizard covering the six-stop first-time flow (Settings →
  Tensorlake → external `tl sbx ssh keys add` → Credentials → Recipes → Build snapshot → New session), starter recipe
  and inline credential creation in the recipe editor, fixing the crowded Settings → Tensorlake viewport (where the
  experimental banner and plaintext storage box hide the SSH key card below the fold) and dropping/replacing the
  Experimental banner for Tensorlake v1, removing the duplicated Tensorlake API key form from the top of Settings →
  Credentials (updating links that point there), surfacing the provider-neutral environment preferences from Step 1c,
  and updating the welcome card. Keep Settings account/key plumbing and config-bundle secret handling
  provider-extensible.
- **Avoid noisy SSH key creation warnings in Add host (added during `sandbox-create-flows` review, 2026-12-22).** Add
  host currently warns on Continue and Re-run that Farhelm may create its SSH key and require registering a new one even
  when Farhelm already knows the key exists. Stop showing that warning as if a new key might be created when the key is
  already present.

### Wave 5 — Credentials (completes v1)

**Horizon:** Wait until Wave 4's Settings and recipe-editor structure is settled (or plan in the same sitting as Wave 4
if the recipe editor layout is already clear).

- Farhelm no longer ships OAuth or subscription credentials onto hosts, so the only automatic agent authentication it
  sets up is a recipe API endpoint, typically reaching a proxy or load balancer on the helm's side through a recipe
  tunnel. Today the user wires up the agent's base URL, a named endpoint token from Credentials if required (R-M2496),
  and a matching row under Tunnels to your side when the endpoint is reached through the helm (R-Q5RRJ) by hand in the
  recipe editor. Make that credential-plus-tunnel pairing straightforward for recipes shared by many concurrent
  sandboxes (building on the outbound tunnels ordinary SSH hosts now share), keeping direct endpoints and tokenless
  configurations usable, keeping secrets out of build/preparation, templates, and progress, and verifying concurrent
  tunnel isolation and cleanup.

### Reassessment checkpoints

- **Now (after Step 1a, `#5796`–`#5799`):** Step 1a closed plain-Stop billing leaks on individual sessions and validated
  the `ProviderKind` policy pattern (deferring the running-cost policy to 1b as agreed). Recommended next horizon:
  capture **1b, 1c, and 1d** together and plan them in one sitting as three separate focused plans (1b first, 1d ahead
  of 1c so auto-suspend inhibits in-flight grouped Stop and suspend and records cause across both Stop paths) to finish
  Wave 1, rather than spending three separate sittings on well-understood Wave 1 work. Leave Wave 2 until Wave 1 lands.
- **After Wave 1 lands (before Wave 2):** Verify that `HostView.tensorlake` is gone, `ProviderKind` policies cleanly
  cover running cost, Stop, auto-start, and auto-suspend with no new `place_host()`, host-kind, or `state.tensorlake`
  reads in shared code, and main-window visibility + auto-suspend + bulk lifecycle hold together cleanly. Fix any gap
  first; otherwise capture and plan Wave 2 in one sitting as separate focused plans, checking whether recipe-dependent
  agent installation is settled enough to include or should wait for a later sitting.
- **After Wave 2 lands (before Wave 3/4):** Verify the unified creation flow, per-place recipe model, and launcher
  Prepare/agent behavior. Capture Wave 3 in one sitting as separate focused plans and decide whether Wave 4's
  Settings/wizard work is ready to plan in the same sitting or right after, followed by Wave 5 once the recipe-editor
  layout is settled.

## Review of disposable-billing-safe-stop

- **Landed PRs:** [#5796](https://github.com/scode/farhelm/pull/5796/changes),
  [#5797](https://github.com/scode/farhelm/pull/5797/changes),
  [#5798](https://github.com/scode/farhelm/pull/5798/changes),
  [#5799](https://github.com/scode/farhelm/pull/5799/changes) (plus desktop golden reference refresh
  [#5804](https://github.com/scode/farhelm/pull/5804/changes)).
- **What was learned:** Step 1a closed every silent plain-Stop path on session-owned Tensorlake sandboxes across row
  menu, open-session header, bulk Stop, unresolved hosts, and the helm HTTP stop route, while keeping standalone
  sandboxes, Podman containers, ordinary hosts, and the agent CLI unchanged. Every Stop and `Stopped`-host decision now
  routes through exhaustive `ProviderKind` policies (`session_owned_stop`, `on_stopped`) with zero new `place_host()`,
  host-kind, or `state.tensorlake` proxies in shared code (`ProviderKind::running_cost` was deferred to Step 1b as
  agreed). Settled product behavior for later Wave 1 steps: Stop and suspend discounts only the clicked agent's own
  `Running` status in the host activity check, and incomplete cleanup skips suspension while offering one-click
  activity-checked `Suspend` recovery (matching failed Suspend). Review also surfaced a pre-existing menu-vs-header Stop
  availability discrepancy on stale ordinary hosts (captured separately in `TODO.md` under `## Immediate`).
- **Decision (2026-12-20):** **Continue** (`Status: open`). Capture all three remaining Wave 1 items together in
  `TODO.md` (`## Plan follow-ups`) to be planned in one sitting as three separate focused plans, leaving Wave 2 in the
  brief until Wave 1 lands:
  - **Step 1b: main-window running/billing visibility, Hosts panel polish, and shared lifecycle vocabulary.**
    (`## Plan follow-ups`, queue first.)
  - **Step 1d: grouped bulk Suspend, Resume, and Stop and suspend.** (`## Plan follow-ups`, queue ahead of 1c, ordered
    `(after 1b)` if shared type renames overlap.)
  - **Step 1c: auto-suspend idle billed environments.** (`## Plan follow-ups`, ordered `(after 1b)` and `(after 1d)`.)

## Review of disposable-visibility-and-vocab

- **Landed PRs:** [#5813](https://github.com/scode/farhelm/pull/5813/changes),
  [#5815](https://github.com/scode/farhelm/pull/5815/changes),
  [#5816](https://github.com/scode/farhelm/pull/5816/changes),
  [#5817](https://github.com/scode/farhelm/pull/5817/changes).
- **What was learned:** Step 1b retired `HostView.tensorlake`, `TensorlakeHostView`, and duplicate
  `EnvironmentHostView.credential_warning`, moved shared lifecycle/tunnel types out of `tensorlake`, renamed the
  changing phase to `"environment-changing"`, added exhaustive `ProviderKind::running_cost()` and honest
  `EnvironmentRunningState` (separating provider-reported `Suspending` from confirmed `Suspended`), added the
  main-window running/billing gauge in the rail footer, and polished Hosts display labels and per-kind `Settings`
  wording. Because the main-window gauge conservatively counts disconnected or zero-session hosts as potentially billing
  so leftovers are not missed, it cannot authorize auto-suspension by itself — confirming that Step 1c must recheck live
  activity at the helm and inhibit its idle timer while a grouped Stop and suspend is partway through. Review also
  clarified that `OwnedElsewhere` on a Tensorlake sandbox requires going behind Farhelm's back outside supported usage,
  so no further complexity or UI workarounds should be added for `OwnedElsewhere` + `Suspending`/ `Suspended` sandbox
  states. A pre-existing failing launcher test (from `#5797`) was captured under `## Immediate`, and the pre-existing
  failed-delete sidebar error reason gap (`R-4S0RT`) was brought into this effort (`#5818`).
- **Decision (2026-12-20):** **Continue** (`Status: open`). Keep Step 1d (`disposable-bulk-lifecycle`, in flight)
  moving, with two unplanned effort TODOs in `TODO.md` (`## Plan follow-ups`) ready for the next planning sitting, and
  keep Wave 2 in the brief until Wave 1 lands:
  - **Step 1c: auto-suspend idle billed environments.** (`## Plan follow-ups`, ordered after Step 1d.)
  - **Show the actual provider error reason on failed environment deletes in sidebar attention.** (`## Plan follow-ups`,
    surface the actual failure reason directly with no redaction or hiding.)

## Review of disposable-bulk-lifecycle

- **Landed PRs:** [#5819](https://github.com/scode/farhelm/pull/5819/changes),
  [#5824](https://github.com/scode/farhelm/pull/5824/changes),
  [#5827](https://github.com/scode/farhelm/pull/5827/changes).
- **What was learned:** Step 1d delivered grouped bulk `Suspend`, `Resume`, and `Stop and suspend` across the marked bar
  and combined marked right-click menu for session-owned Tensorlake sandboxes and Podman containers (hiding disabled
  plain `Stop` when every non-retired marked row is a billed sandbox with no unresolved hosts, grouping activity reads
  and confirmations by host, and completing every selected Stop on a host sequentially before suspending once only if
  every Stop finished cleanly). Keeping single-session and grouped `Stop and suspend` separate avoided introducing an
  uncoordinated third lock map in `ConnectionManager`, and because a grouped Stop can outlive the desktop's 20-second
  reply wait, Step 1c's helm-owned idle auto-suspend timer must account for in-flight Stop work on both the
  single-session and grouped paths while recording suspension timestamp and cause in provider-neutral columns. Review
  also noted that bulk `Stop and suspend` stays offered for an offline host and fails at the helm with row errors
  (matching bulk plain `Stop`), while single-session `Stop and suspend` disables offline rows upfront; no change was
  requested.
- **Decision (2026-12-20):** **Continue** (`Status: open`). No new TODOs needed; keep the two remaining Wave 1 TODOs
  already captured in `TODO.md` (`## Plan follow-ups`) to plan together in the next planning sitting as two separate
  focused plans, leaving Wave 2 in the brief until Wave 1 lands and passes its checkpoint:
  - **Step 1c: auto-suspend idle billed environments.** (`## Plan follow-ups`.)
  - **Show the actual provider error reason on failed environment deletes in sidebar attention.**
    (`## Plan follow-ups`.)

## Review of sidebar-delete-error-reason

- **Landed PRs:** [#5832](https://github.com/scode/farhelm/pull/5832/changes).
- **What was learned:** Both Tensorlake and Podman already delivered the concrete deletion failure reason to the desktop
  app through `HostStateView::Deleting { failure }`, so displaying it directly in the sidebar's Hosts attention row
  (escaped via `HostText`, wrapping cleanly with keyboard scrolling when long, and keeping **Details** to open Hosts for
  Retry) needed no provider-specific logic and no change to deletion itself. Together with `disposable-auto-suspend`
  (#5834, #5837, #5840), this finishes Wave 1's planned scope.
- **Decision (2026-12-21):** **Continue** (`Status: open`). Capture five focused Wave 2 TODOs in `TODO.md`
  (`## Plan follow-ups`) to be planned in one sitting as separate plans, leaving recipe-aligned agent installation in
  this brief for a later sitting until custom-image and software-install rules are settled:
  - **Wave 2: provider-neutral creation consent and proposed-work projection.** (`## Plan follow-ups`.)
  - **Wave 2: unified per-place recipe read model and registry cleanup.** (`## Plan follow-ups`.)
  - **Wave 2: unify standalone (`Add host`) and per-session (`New sandbox`) creation flows.** (`## Plan follow-ups`,
    ordered after creation consent and the per-place recipe read model.)
  - **Wave 2: handle unbuilt recipes and surface Prepare progress in the session launcher.** (`## Plan follow-ups`.)
  - **Wave 2: reduce recipe maintenance friction (labels/retirement, deletion with referencing sandboxes, disk
    shrinks).** (`## Plan follow-ups`.)

## Review of disposable-auto-suspend

- **Landed PRs:** [#5834](https://github.com/scode/farhelm/pull/5834/changes),
  [#5837](https://github.com/scode/farhelm/pull/5837/changes),
  [#5840](https://github.com/scode/farhelm/pull/5840/changes).
- **What was learned:** Helm-owned idle auto-suspend for both session-owned and standalone Tensorlake sandboxes (default
  30 minutes, configurable or off in **Settings → Hosts**, leaving Podman containers out) and provider-neutral
  suspension timestamp/cause persistence (`environment_suspended_at`, `environment_suspend_cause`) complete Wave 1
  alongside `sidebar-delete-error-reason` (#5832). Reviewing the Linux shell-tab child-process check
  (`/proc/<pid>/task/<tid>/children`, which requires `CONFIG_PROC_CHILDREN` and fails closed as busy when missing)
  surfaced a simpler product call: users do not expect a background loop in an extra shell tab to keep a billed sandbox
  awake, and dropping shell-tab child sampling removes both that surprise and the supervisor process-sampling complexity
  and kernel dependency.
- **Decision (2026-12-21):** **Continue** (`Status: open`). Fold the shell-tab simplification into Wave 2 (rather than
  reopening Wave 1, since neither Wave 1's shared abstractions nor the other five Wave 2 plans depend on it) as an
  independent sixth Wave 2 TODO in `TODO.md` (`## Plan follow-ups`), alongside the five Wave 2 TODOs already captured
  under `## Review of sidebar-delete-error-reason`:
  - **Wave 2: base idle auto-suspend on the agent, not extra shell-tab child processes.** (`## Plan follow-ups`,
    independent of the other Wave 2 plans.)

## Review of sandbox-idle-shells

- **Landed PRs:** [#5879](https://github.com/scode/farhelm/pull/5879/changes).
- **What was learned:** Connected idle auto-suspend on standalone and session-owned Tensorlake sandboxes now ignores
  commands running in extra shell tabs and drops supervisor shell-tab child-process sampling (protocol 111), while
  keeping typing in those tabs as activity and warning in Settings → Hosts that commands in extra shell tabs can pause
  until Resume. The change stayed cleanly isolated from the Wave 2 recipe and consent work.
- **Decision (2026-12-22):** **Approval alone** (`Status: open`, no new TODOs added yet while `recipe-place-readiness`
  remains open for review and `recipe-maintenance` lands).

## Review of environment-create-consent

- **Landed PRs:** [#5892](https://github.com/scode/farhelm/pull/5892/changes).
- **What was learned:** Provider-neutral proposed-work projection and creation-time resource binding now disclose
  potential billed temporary sandboxes (including expired snapshot preparation, plus builds in Add host and Copy plan)
  and enforce approved resource limits across launcher drafts, retries, and agent approvals.
- **Decision (2026-12-22):** **Approval alone** (`Status: open`, no new TODOs added yet while `recipe-place-readiness`
  remains open for review and `recipe-maintenance` lands).

## Review of sandbox-create-flows

- **Landed PRs:** [#5899](https://github.com/scode/farhelm/pull/5899/changes).
- **What was learned:** Add host and New sandbox now share consistent disclosures for recipe, resources, billed work,
  pricing, connected and disconnected idle limits, and deletion responsibility, warn before SSH key creation on Continue
  and Re-run, and reveal scrolled-away confirmation buttons before accepting Enter or Space. Review noted that Add host
  still shows the SSH key creation warning even when Farhelm already knows the key exists; that cleanup was folded into
  Wave 4 of this brief.
- **Decision (2026-12-22):** **Approval alone** (`Status: open`, no new TODOs added yet while `recipe-place-readiness`
  remains open for review and `recipe-maintenance` lands). Incorporate the Add host SSH key warning cleanup into this
  effort brief.

## Review of launcher-recipe-build

- **Landed PRs:** [#5901](https://github.com/scode/farhelm/pull/5901/changes),
  [#5904](https://github.com/scode/farhelm/pull/5904/changes),
  [#5905](https://github.com/scode/farhelm/pull/5905/changes).
- **What was learned:** New sandbox now exposes explicit billed Build snapshot and Retry buttons on unbuilt recipes
  using the per-place readiness model (reusing a just-finished build instead of paying twice, keeping the draft intact,
  and linking to Settings when Farhelm's SSH key is missing), Settings → Recipes disables build buttons without a
  readable SSH key, and snapshot preparation is surfaced before and during launch with elapsed time and reason.
- **Decision (2026-12-22):** **Approval alone** (`Status: open`, no new TODOs added yet while `recipe-place-readiness`
  remains open for review and `recipe-maintenance` lands).

## Review of recipe-place-readiness

- **Landed PRs:** [#5878](https://github.com/scode/farhelm/pull/5878/changes),
  [#5880](https://github.com/scode/farhelm/pull/5880/changes),
  [#5881](https://github.com/scode/farhelm/pull/5881/changes).
- **What was learned:** Tracking recipe readiness per `(recipe, Place)` cleanly handles both the Tensorlake account and
  eligible container hosts under Settings → Recipes, names each provider still holding resources after a partial
  deletion, and hides sandbox Size for container-only recipes while preserving dormant allocations. Moving the shared
  job registry (`RecipeBuilds`) to `environment/build.rs` keeps deletion and config-import admission barriers
  provider-agnostic; keeping it there with the landing monitor's rule-ID comments for spec routing is acceptable without
  splitting the Tensorlake handles back out.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Wait until `recipe-maintenance`
  finishes landing before capturing and planning Wave 3.

## Review of recipe-maintenance

- **Landed PRs:** [#5917](https://github.com/scode/farhelm/pull/5917/changes),
  [#5920](https://github.com/scode/farhelm/pull/5920/changes),
  [#5921](https://github.com/scode/farhelm/pull/5921/changes).
- **What was learned:** Editable display labels (up to 64 characters) alongside immutable recipe names, pre-delete and
  refusal host lists, and non-billing smaller-disk saves with explicit readiness warnings and Rebuild snapshot guidance
  complete all six planned Wave 2 pieces. Per-place recipe readiness held up cleanly for disk-too-small refusals across
  Add host, New sandbox, and quick launch shortcuts while leaving container hosts unaffected. Recipe-aligned agent
  selection stays in the brief pending trust and cost decisions for installing missing harnesses.
- **Decision (2026-12-22):** **Continue** (`Status: open`). Capture two focused Wave 3 TODOs in `TODO.md`
  (`## Plan follow-ups`) to plan together in one sitting as separate plans, keeping Wave 4 (Settings tabs, setup wizard,
  exiting Experimental, and Add host's redundant SSH-key warning) and Wave 5 (credentials) in the brief until after Wave
  3:
  - **Wave 3: session launcher polish.** (`## Plan follow-ups`, remove the permanent `tl sbx ssh keys add` block in
    favor of a Settings/setup link, restore `Save as template` for sandbox launches saving `(recipe, place)`, and
    surface Tensorlake sandboxes in the launcher before setup is complete.)
  - **Wave 3: provider-neutral template placement, CLI defaults, and latent launch cleanup.** (`## Plan follow-ups`,
    replace binary `container_hosts` vs. `TensorlakeAccount` placement in templates, `last_container_host`, and agent
    CLI `--container-host` defaults, and clean up the remaining latent admission/launch leaks.)

## Review of sandbox-launcher-polish

- **Landed PRs:** [#6075](https://github.com/scode/farhelm/pull/6075/changes),
  [#6083](https://github.com/scode/farhelm/pull/6083/changes).
- **What was learned:** New sandbox now appears in the launcher's Host menu before setup completes, replaces the
  permanent SSH-key command block with a single setup line linking to Settings → Tensorlake, and restores Save as
  template for new sandboxes and containers. To stop a stray Enter from launching a billed sandbox right after a
  snapshot build finishes, the change broadened the keyboard-focus rule so background updates can name a safe fallback
  control inside the same dialog when the focused control disappears; that broadened rule stands. When closing Settings
  removes the focused setup button itself, focus still falls back to the closest remaining control (which can be Build
  snapshot or Launch); that focus recovery is captured as a standalone `## Immediate` TODO combined with the sibling
  `settings-links-at-control` launcher focus issue.
- **Decision (2026-12-26):** **Pause** (`Status: paused`, shared with `sandbox-template-places`). Capture no Wave 4
  effort TODOs now.

## Review of sandbox-template-places

- **Landed PRs:** [#6091](https://github.com/scode/farhelm/pull/6091/changes),
  [#6092](https://github.com/scode/farhelm/pull/6092/changes).
- **What was learned:** Templates, last-used placement memory, and agent CLI defaults now use provider-neutral
  placements across Tensorlake sandboxes and container hosts instead of binary host-vs-Tensorlake fields, and the
  remaining latent launch/admission leaks were cleaned up with no leftovers.
- **Decision (2026-12-26):** **Pause** (`Status: paused`, shared with `sandbox-launcher-polish`). No remaining linked
  TODOs, queued plans, or unapproved reports exist for this effort, so the brief moves to `Status: paused`.
