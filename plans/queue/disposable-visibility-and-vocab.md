# Plan: Main-window running/billing visibility, Hosts panel polish, and shared lifecycle vocabulary

## Goal

Deliver Step 1b of the disposable-environments and Tensorlake v1 effort: clean up shared lifecycle/tunnel vocabulary,
retire duplicate `HostView.tensorlake` and nested credential warnings, project honest running/billing state (separating
provider-reported `Suspending` from confirmed `Suspended`), polish Hosts panel labels and host-kind `Settings` menu
copy, and add a main-window running/billing indicator driven by an explicit exhaustive `ProviderKind::running_cost()`
policy.

The original `TODO.md` request (under `## Plan follow-ups`):

> Step 1b: main-window running/billing visibility, Hosts panel polish, and shared lifecycle vocabulary. Part of
> finishing Wave 1 of disposable environments and Tensorlake v1 in one planning sitting (queue first, ahead of 1d and
> 1c). Add the explicit exhaustive `ProviderKind::running_cost` policy (deferred from Step 1a) and main-window
> visibility of running or possibly-billing environments (including failed/zero-session launches, outstanding creates,
> unconfirmed transitions such as `Suspending`, unknown provider observations, and disconnected hosts — distinct from
> connectivity and without claiming billing ended from a blocked dial alone). Polish Hosts panel entries (friendlier
> display labels from `ProviderHandle::name()` + recipe/session while retaining exact resource names for diagnosis and
> deletion, cleaner `Settings` menu wording where appropriate, optional allocated size sourced from the binding on
> `EnvironmentHostView`, fixing hardcoded `"Container host:"` in `hosts/identity/phase.rs`), retire
> `HostView.tensorlake` and its duplicate `credential_warning`/`tunnels` fields (retaining ordinary SSH tunnel fields
> and exact deletion targets), and clean up shared lifecycle/tunnel vocabulary (move `LifecycleDirection`, `TunnelView`,
> and `TunnelState` out of `farhelm_proto::tensorlake`, rename Rust `TensorlakeChanging` variants to a provider-neutral
> name that also covers Podman's `starting: true`, re-home R-43KJ4 in `environment/CONTRACT.md`, and preserve
> `"tensorlake-changing"` in serialization, diagnostics, and `farhelm agent hosts` unless an explicit compatibility
> change is decided).

### Acceptance criteria

- `LifecycleDirection`, `TunnelView`, and `TunnelState` live in `farhelm_proto::environment` (re-exported from
  `farhelm_proto`); `HostState::TensorlakeChanging` and `HostStateView::TensorlakeChanging` are renamed to
  `EnvironmentChanging` and serialize / report phase `"environment-changing"` across the wire, diagnostics, and
  `farhelm agent hosts` (maintainer-confirmed compatibility change). `R-43KJ4` moves to
  `crates/farhelm-helm/src/environment/CONTRACT.md` without retiring its ID.
- Provider-reported `SandboxStatus::Suspending` is separated from confirmed `Suspended` in `EnvironmentStatus`. It maps
  to provider-observed `HostState::EnvironmentChanging` (`requested_at: None`, `observed_at: Some(ts)`), never dials,
  closes both shared SSH masters on first entry (`R-7KD19`), produces no attention row (`R-9Z36J`, `R-1WSEW`), withholds
  Suspend/Resume/Update/Setup Rerun (`R-MQH4Q`, `R-Y79SG`, `R-C4QBW`, `R-VH3G7`), displays neutrally as `"Suspending…"`
  without claiming Farhelm asked Tensorlake (`R-VX6TW`, `R-6HA0W`), counts as `Uncertain`, and reconnects cleanly if the
  sandbox returns to `Running`.
- `EnvironmentHostView` carries `running_state: EnvironmentRunningState` (`Running` / `Uncertain` / `NotRunning`) and
  binding-sourced `size: Option<RecipeSize>` (via exhaustive `ProviderHandle` / `HostKind` methods, never reading
  `row.tensorlake` directly in `hosts.rs` and never reading today's edited recipe). `HostView.tensorlake`,
  `TensorlakeHostView`, and duplicate `EnvironmentHostView.credential_warning` are retired while preserving
  `HostView.credential_warning`, ordinary SSH `outbound_tunnels`/`tunnels`, and `EnvironmentHostView.tunnels`
  (`R-KRECB`, `R-1Z8ZE`).
- `EnvironmentRunningState` never marks an environment `NotRunning` from a blocked dial alone, marks a latest unanswered
  status check `Uncertain` even after an earlier `Running` observation, and marks confirmed `Missing`/`Terminated` rows
  `NotRunning` (compute stopped while Hosts/attention still prompt Delete).
- Unaliased environment `HostView.name` derives from `ProviderHandle::name()` consistently across `hosts.rs`,
  `aggregate.rs`, `store.rs`, and `agent_requests.rs`. In Hosts (and sidebar attention), unaliased session-owned
  environments show provider-exhaustive `<recipe> <provider> · <short suffix>` (via `environment_ui::target_label` /
  `ProviderUi`, never hardcoded `"sandbox"`), while explicit aliases win (`R-SD8RV`), Host settings' Alias editor edits
  only raw `host.alias` (`R-G409B`), and Details, diagnostics, Delete confirmation (`R-8ZHNE`), and
  `farhelm agent hosts` keep the exact resource name.
- Hardcoded `"Container host:"` moves from `hosts/identity/phase.rs` into `ProviderUi` in `environment_ui.rs`.
  `hosts/menu.rs` tailors `Settings` wording exhaustively across all five `HostKind` variants (`Ssh` keeps connection
  wording; `Local | Tensorlake | Podman` read `"Name, appearance, checkouts, and permissions"`; `Unrecognized` omits
  appearance per `R-G6A1Q`).
- `ProviderKind::running_cost()` (`RunningCost::{BilledWhileRunning, Unbilled}` — Tensorlake billed, Podman unbilled) is
  added in the PR that introduces its first consumer (`R-M46JE`).
- Main-window running/billing indicator appears in the host rail footer **below the notices bell and above Hosts**
  (preserving `R-MQG5A`), counts all billed environments (session-owned and standalone) with
  `running_state != NotRunning`, hides at 0, stays distinct from host connectivity dots, turns amber when any counted
  host is `Uncertain`, `Deleting { failure: Some(_) }`, or `Connected` with 0 sessions
  (`RefreshView::Ok { sessions: 0 }`), shows a hover breakdown (and last-read status on failed registry refresh per
  `R-7M61P`), and clicking opens Hosts (revealing the first uncertain/running billed host). Expanded rail shows a label
  (`R-S9E1X`), and dynamic `FOOT_HEIGHT` keeps the scrolling rail unclipped (`R-RAXFJ`).
- Effort reporting: in the plan report, state what was learned and recommend how much of
  `efforts/disposable-environments-and-tensorlake-v1.md` to take on next (or whether to stop), leaving
  `efforts/disposable-environments-and-tensorlake-v1.md` and any new TODOs to maintainer review. Remove the covered
  `TODO.md` entry in the last code PR.

## Decisions already made

All product choices settled by the maintainer on 2026-12-20:

- **Main-window indicator (Option A):** Dedicated rail footer icon **below the notices bell and above Hosts** — hover
  shows breakdown, clicking opens Hosts (no 360px popover and no duplicate quick-Suspend control outside Hosts).
- **Indicator scope:** Count **all billed environments** (both session-owned and standalone).
- **Confirmed `Missing` / `Terminated` rows:** Classify as **`NotRunning`** (excluded from the running/billing count
  while Hosts and the attention list prompt Delete; actor retains latest provider observation so confirmed `Missing` is
  distinguished from unreachable/unanswered, while a later unanswered status check overrides earlier `Running` to
  `Uncertain`).
- **Provider-observed `SandboxStatus::Suspending`:** Display neutrally as **`"Suspending…"`** in Hosts (no
  `"Asked Tensorlake"` claim, no `"asked Tensorlake Ns ago"`, no attention error row, non-dialing with shared-master
  close, `Uncertain` in the billing indicator, reconnects cleanly if it returns to `Running`).
- **Friendly Hosts panel labels (Option A):** Provider-exhaustive `<recipe> <provider> · <short suffix>` from
  `ProviderHandle::name()` (no session-title projection onto `HostView`, no `session_cache` reads in `host_views()`, no
  `Collection::Hosts` churn on session renames).
- **Wire and `farhelm agent hosts` phase spelling:** Rename `"tensorlake-changing"` to **`"environment-changing"`** now
  across wire JSON, diagnostics, and `farhelm agent hosts` (explicit compatibility change).
- **Per-PR review gate:** Single fresh-context agent with the general review charter on **Opus 5.5 high**.
- **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request and maintainer decisions:** Verbatim Step 1b `TODO.md` entry; effort brief constraints in
  `efforts/disposable-environments-and-tensorlake-v1.md`; all eight maintainer decisions recorded above.
- **Binding repository constraints:** `AGENTS.md` ("Code rules", "Tests and validation", "Changelog fragments", "TODO.md
  and FLAKES.md"); `efforts/AGENTS.md`; `plans/AGENTS.md` and `plans/.agents/executing.md`; provider exhaustiveness
  (`R-48XTJ`, `R-0GR9Q`, `R-C2J4H`, `R-M46JE`); `farhelm-supervisor` remains untouched (`R-PHRDP`); no new per-provider
  `hosts` DB columns; full rule set in `## Spec compliance`.
- **Planner-proposed implementation choices:** 4-PR stack ordered so each PR compiles, tests, and keeps every new
  `ProviderKind` method consumed (`R-M46JE`); carrying `requested_at: Option<i64>` and `observed_at: Option<i64>` on
  `HostState::EnvironmentChanging` / `HostStateView::EnvironmentChanging` instead of inventing a new `HostState`
  variant; deriving binding-proof (`ProviderHandle::has_created_or_pending_resource`) from durable `id` +
  `pending_create_at` without coupling `host_views()` to `state.provisioning`; recording latest provider status
  observation on `ActorStatus` (invalidating the fleet feed on change) so confirmed `Missing` maps to `NotRunning` while
  an unanswered check overrides earlier `Running` to `Uncertain`.

### Existing mechanisms reused

- `environment_ui::target_label` and `ProviderUi` (`crates/gui/farhelm-gui/src/environment_ui.rs`) for all provider
  nouns, recipe labels, and place-host labels.
- `SessionList::show_hosts` / `HostsPanel::reveal` when clicking the rail footer billing indicator.
- `HostView.credential_warning` (already backed by the single shared `Arc<CredentialDelivery>`, `R-2VEEA`) and
  `EnvironmentHostView.tunnels` (`R-1Z8ZE`).
- `hosts/offers.rs` `HostKind` exhaustiveness (`edits_destination`, `supports_appearance`, `R-G6A1Q`).
- Durable `pending_create_at` (`R-TR650`) on provider bindings for created/pending resource proof.

### 4-PR stack

1. **`plan/disposable-visibility-and-vocab/01-shared-lifecycle-vocab`**
   - Move `LifecycleDirection`, `TunnelView`, and `TunnelState` from `crates/farhelm-proto/src/tensorlake.rs` to
     `crates/farhelm-proto/src/environment.rs` (re-exported from `farhelm_proto`).
   - Rename `HostState::TensorlakeChanging` and `HostStateView::TensorlakeChanging` to `EnvironmentChanging`, changing
     serde rename and `phase()` from `"tensorlake-changing"` to `"environment-changing"` across `farhelm-proto`,
     `farhelm-helm` (including `agent_requests.rs` and `hosts.rs` tests), and `farhelm-gui` (including `row_tests.rs`).
   - Move `R-43KJ4` (keeping ID `R-43KJ4`, no `retired:` entry) from `crates/farhelm-helm/src/tensorlake/CONTRACT.md` to
     `crates/farhelm-helm/src/environment/CONTRACT.md`, updating its text for `EnvironmentChanging`,
     `requested_at: i64`, `starting: bool`, and `"environment-changing"`, and recording the move and maintainer
     confirmation in both modules' `HISTORY.md`, `spec-lore/crates/farhelm/src/agent/HISTORY.md`, and
     `spec-lore/HISTORY.md` (`R-SMCM7`, `R-V6CP2`, `R-ZZXEG`).
   - Add changelog fragment in `releasing/changelog.d/`.
2. **`plan/disposable-visibility-and-vocab/02-running-state-and-retire-tensorlake-view`**
   - Separate `SandboxStatus::Suspending` from confirmed `Suspended` in `EnvironmentStatus`
     (`crates/farhelm-helm/src/environment/mod.rs`, `tensorlake/hosts.rs`, `manager.rs`). Represent provider-observed
     `Suspending` as
     `HostState::EnvironmentChanging { direction: Suspending, requested_at: None, observed_at: Some(ts), starting: false }`
     (and wire equivalent on `HostStateView::EnvironmentChanging`), closing both shared SSH masters on first entry
     (`R-7KD19`), never dialing, re-probing until settled, withholding Suspend/Resume/Update/Setup Rerun, producing no
     attention row (`R-9Z36J`, `R-1WSEW`), and rendering neutral `"Suspending…"` evidence in `hosts/identity/phase.rs`
     (`R-VX6TW`, `R-6HA0W`).
   - Track latest provider status observation on `ActorStatus` / `HostSnapshot` (bumping the fleet feed on observation
     changes that alter `running_state`). Add exhaustive `ProviderHandle::has_created_or_pending_resource()` and
     `ProviderHandle::allocated_size()` (from `TensorlakeBinding.resources`; `None` for Podman) in
     `crates/farhelm-helm/src/environment/`.
   - Add `EnvironmentRunningState::{Running, Uncertain, NotRunning}` and `size: Option<RecipeSize>` on
     `EnvironmentHostView`:
     - `Running`: `HostState::Connected`, or latest provider status answered `Running` (even if dial/handshake/skew
       failed).
     - `NotRunning`: confirmed `Suspended` (including `ResumeFailed`), confirmed `Stopped`, confirmed `Missing`
       (`SandboxStatus::Terminated`), or never-created row (`!has_created_or_pending_resource()`).
     - `Uncertain`: every other state with a created or pending resource (including `EnvironmentChanging`, provider
       `Suspending`, `Pending`, `Snapshotting`, `Unknown`, a latest unanswered status check even after an earlier
       `Running` observation, `Deleting`, unfinished setup blocked from dialing `R-W601X`, and disconnected/skew/
       mismatch/retired hosts without a confirmed non-running status).
   - Retire `HostView.tensorlake`, `TensorlakeHostView`, and `EnvironmentHostView.credential_warning` (keeping
     `HostView.credential_warning`, `HostView.outbound_tunnels`/`tunnels`, and `EnvironmentHostView.tunnels`). Update
     `crates/farhelm-helm/http-contract/host-list.json` (both host 11 and host 12, populating `environment` on host 12),
     `http_contract_tests.rs`, `crates/farhelm-desktop/src/local_host.rs`, `agent_requests.rs`,
     `hosts/identity/phase.rs`, `hosts/remove.rs`, `goldens/hosts.rs`, stale doc comments (`ui_channel.rs`, `hosts.rs`,
     `phase.rs`), and tests.
   - Apply spec updates for `R-43KJ4` (`requested_at: Option<i64>` and `observed_at: Option<i64>`), `R-K6QAM`,
     `R-7KD19`, `R-SKZ9H`, `R-EGQGR`, `R-6HA0W`, `R-KRECB`, `R-EQYJ5`, and the new `EnvironmentRunningState` rule in
     `environment/CONTRACT.md` (recording the `Missing`/`Terminated` → `NotRunning` maintainer confirmation in
     `spec-lore/crates/farhelm-helm/src/environment/HISTORY.md` and `spec-lore/HISTORY.md` per `R-SMCM7`). Add changelog
     fragment.
3. **`plan/disposable-visibility-and-vocab/03-hosts-polish-and-provider-labels`**
   - Thread `environment_name: Option<String>` (from `ProviderHandle::name()`) through `HostSnapshot` /
     `aggregate::host_display_name` and `store.rs::update_alias` so `hosts.rs`, `aggregate.rs`, `store.rs`, and
     `agent_requests.rs` share one environment host name.
   - Display unaliased session-owned environment rows in Hosts (and sidebar attention) as provider-exhaustive
     `environment_ui::target_label` + short suffix from `EnvironmentHostView.name` (escaped via `HostText`, `R-07RYQ`),
     while explicit `alias` wins (`R-SD8RV`), Host settings Alias stays raw (`R-G409B`), and Details (`R-NBDPZ`,
     `R-D5WNZ`), diagnostics, Delete confirmation (`R-8ZHNE`, `R-E05H7`), and `farhelm agent hosts` (`R-J62NK`,
     `R-W3J69`) keep the exact resource name.
   - Move hardcoded `" · Container host: "` out of `hosts/identity/phase.rs` into `ProviderUi` in `environment_ui.rs`.
   - Tailor `hosts/menu.rs` `Settings` description/tooltip exhaustively across all five `HostKind` variants (`Ssh`,
     `Local | Tensorlake | Podman`, and `Unrecognized` without appearance per `R-G6A1Q`).
   - Update `crates/farhelm-helm/src/session_list/CONTRACT.md` manifest (`depends` + `implements_rules = ["R-J62NK"]`),
     add the friendly Hosts display-label rule in `CONTRACT/hosts-ui.md`, and add unit/GUI tests (refreshing GUI goldens
     if rendered scenes change). Add changelog fragment.
4. **`plan/disposable-visibility-and-vocab/04-main-window-billing-visibility`**
   - Add `RunningCost::{BilledWhileRunning, Unbilled}` and exhaustive `ProviderKind::running_cost()` in
     `crates/farhelm-proto/src/environment.rs` (Tensorlake -> `BilledWhileRunning`, Podman -> `Unbilled`), consumed
     immediately by the indicator (`R-M46JE`).
   - Add the running/billing indicator control in `crates/gui/farhelm-gui/src/session_list/host_rail.rs` in the rail
     footer **below the notices bell and above Hosts** (`R-MQG5A`), updating dynamic `FOOT_HEIGHT` (hidden at 0 so the
     scrolling rail never clips, `R-RAXFJ`) and expanded-rail label (`R-S9E1X`).
   - Count all registered environments whose `ProviderKind::running_cost() == RunningCost::BilledWhileRunning` and
     `running_state != NotRunning` (both session-owned and standalone). Turn amber when any counted host is `Uncertain`,
     `Deleting { failure: Some(_) }`, or `Connected` with `RefreshView::Ok { sessions: 0 }`. Hover shows breakdown
     (disclosing last-read status on failed host-registry refresh per `R-7M61P`, and never claiming zero unowned account
     cost or zero snapshot-storage cost per `R-ZCW1J`, `R-D3VYB`). Click opens Hosts and reveals the first
     uncertain/running billed host.
   - Update `R-PKRT6` (`CONTRACT/environments-sandbox-sessions.md`), add the main-window visibility rule in
     `CONTRACT/hosts-ui.md`, add `ProviderKind::running_cost()` to the new rule in `environment/CONTRACT.md`, pin the
     new main-window visibility rule's ID (and `R-NBDPZ` if desired) in `environment/CONTRACT.md`'s `implements_rules`
     beside `"R-CC2S1"`, verify `website/CONTRACT.md` `[[docs]]` mappings (`session-list.mdx`, `manage-hosts.mdx`,
     `tensorlake-sandboxes.md`), optionally leave a brief pointer note in `website/docs-notes.d/` (never edit
     `website/src/content/docs/`), add GUI tests and goldens if changed, add changelog fragment, and remove the Step 1b
     `TODO.md` entry.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a popover or second management
surface, coupling `host_views()` to `state.provisioning` or `session_cache`, or adding a new `HostState` variant), run a
fresh-context review at the executing session's own model and effort with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the original request, settled decisions, outline, current diff, and proposed departure.

## The checkout and resume protocol

- **Checkout check:** Confirm first that the nearest Git worktree or jj workspace containing the working directory has a
  remote pointing at `scode/farhelm`. If not, stop before touching any record or file and report the mismatch. Every
  project path in this goal file is relative to the checkout the executing session runs in.
- **Resume protocol:** Resolve the plan's working log via
  `cargo xtask records path plan/disposable-visibility-and-vocab` (`plans/.agents/outside-files.md`, "Files outside the
  repository") and invoke `agent-resumeable` with that directory's `log.md`. If `log.md` already exists, cross-check it
  against GitHub PRs and VCS state per `plans/.agents/executing.md`, "Executing one plan", step 7, before continuing.

## Execution mode

- **No-workhorse mode (explicit):** Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
  point; if galaxy-brain is already active, stop it immediately. Do not delegate any unit of decomposition to a weaker
  model or lower effort.
- Same-model sub-agents at the executing session's own model and effort are allowed at your judgment while you own
  `jjstack` and every PR. Mandatory exempt sub-agents per `plans/AGENTS.md`, "Sub-agents this file requires", run as
  required. Launch any non-native demanded model via `scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md`, resolved with `realpath` at run time) using
status file `farhelm-plan-disposable-visibility-and-vocab-watchdog.json` in the parent directory of the executing
checkout (derived per `scode-build-goal`, "Placing the files" — never inside the `plan/<slug>` record directory). Watch
the executing checkout root, `$HOME`, `/tmp`, the status file's directory, your scratch directory, and any extra
build/workspace filesystem you create, following `scode-build-goal`'s Resource watchdog rules for your harness.

## PR discipline and conventions

- Use `jjstack` per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 9: base on `main@origin` (or the
  plan's own open PRs on resume), bookmarks `plan/disposable-visibility-and-vocab/01-shared-lifecycle-vocab` through
  `04-main-window-billing-visibility`, drafts only (never mark ready, never merge), never rebase onto `main@origin`
  mid-run or before delivery, and restructure in place rather than stacking fixup PRs.
- Never edit `plans/`, `efforts/`, or user-facing docs pages under `website/src/content/docs/` (`website/AGENTS.md`).
- Follow `AGENTS.md` for Conventional Commits, changelog fragments, code rules, docstrings/comments (`scode-voice`), and
  validation (`.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`).

## Review gate

Before finishing each PR, run an independent review by a **single fresh-context agent on Opus 5.5 high** (explicit model
and effort demand; native sub-agent if available at that exact model/effort, otherwise via `scode-harness-shellout`).
Supply the repo root, the commit range/bookmark, and a private findings output path in your scratch directory, with this
complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve findings before running step-8 spec-compliance review.

## Unattended fallback

Follow `plans/AGENTS.md`, "Unattended means no questions", and `plans/.agents/executing.md`, "Executing one plan", step
10: never ask the maintainer anything in conversation. Decide routine implementation forks within settled decisions and
specs, log each as `DECISION`, and continue. Put things to know, effort reassessment recommendations, and optional
follow-ups in the report. If progress requires a maintainer decision, push consistent work and block via `queue block`.

## Done criterion

All four draft PRs (`01` through `04`) exist on GitHub, satisfy all acceptance criteria and the latest `## Decisions`
entry (if any), and have passed their Opus 5.5 high review gates, step-8 and step-11 spec-compliance reviews, holistic
step-11 user-facing text review, and applicable validation checks. Delivering the report (with the effort reassessment)
is the executor's closing step, not part of this goal.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

Run the execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
below that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block (step
10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
runtime checks.

### Must honor

- `R-48XTJ` (`INTERNALS.md`), `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`, `R-QDM1V` (`environment/CONTRACT.md`), `R-J4KHV`,
  `R-EF34G`, `R-M46JE` (`environment/INTERNALS.md`): Exhaustive provider/host-kind dispatch;
  `ProviderKind::running_cost()` added only in PR 4 where consumed; binding proof and `size` extraction live behind
  `ProviderHandle`/`HostKind`; all provider nouns/labels live in `environment_ui.rs`.
- `R-5MTN3`, `R-GHG95`, `R-BHMV9`, `R-62WE3` (`crates/farhelm-proto/CONTRACT.md`): Single wire type definitions in
  `farhelm-proto`; helm–supervisor protocol messages and hello untouched.
- `R-1Z8ZE`, `R-59V36`, `R-17MA0`, `R-YYTPX`, `R-RQCY2`, `R-24ZQS` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`):
  Ordinary SSH retains `HostView.outbound_tunnels`/`tunnels`; environments keep `EnvironmentHostView.tunnels`; host
  changes ride `Collection::Hosts`.
- `R-07RYQ`, `R-BN9KY`, `R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-95RYK`, `R-RAYAX` (`CONTRACT/security.md`,
  `CONTRACT/global.md`, `components/CONTRACT.md`, `prompt/CONTRACT.md`): Escape and direction-isolate all host-supplied
  text (recipe names, sandbox names, place host names, errors).
- `R-DP4DG`, `R-D2FPQ`, `R-RXATZ`, `R-PHRDP`, `R-JP9V3` (`CONTRACT/security.md`, `CONTRACT/environments-recipes.md`):
  Keep `farhelm-supervisor` untouched/host-kind blind and preserve SSH tunnels and credential warnings.
- `R-2VEEA`, `R-RACCN`, `R-6X9Q3`, `R-B3HPR`, `R-WTKZZ` (`credentials/CONTRACT.md`,
  `CONTRACT/environments-credentials.md`): Preserve credential delivery warnings on `HostView.credential_warning`.
- `R-MQG5A`, `R-FVDZW` (`CONTRACT/notifications-notices.md`): Keep the notices bell at the top of the rail footer (the
  running/billing indicator sits below it) and keep billing visibility separate from notices.
- `R-PQK43`, `R-X215H`, `R-E2SJQ`, `R-DQE51` (`CONTRACT/session-list.md`): Keep session-owned hosts off the rail avatar
  list; preserve sort-order heading and fleet count.
- `R-SD8RV`, `R-0380F`, `R-8E8QE`, `R-72Z0W`, `R-Q9DND`, `R-G8CKR`, `R-35CEX` (`CONTRACT/hosts-connection.md`): Explicit
  alias wins; billing indicator stays visually distinct from rail connectivity dots; `Settings` copy matches per-kind
  dialog sections; SSH tunnels preserved.
- `R-9Z36J`, `R-F1PHB`, `R-RAXFJ`, `R-S9E1X`, `R-39AY2`, `R-JNBM8`, `R-Q4HRN`, `R-84SW3`, `R-TK8NV`, `R-VQBJT`,
  `R-NBDPZ`, `R-E05H7`, `R-JPHQX`, `R-QSNZS`, `R-7M61P`, `R-8NRSF` (`CONTRACT/hosts-ui.md`) & `R-1WSEW`
  (`session_list/CONTRACT.md`): Provider-observed `Suspending` produces no attention row; collapsed rail width stays 56
  px; dynamic footer height never clips the rail; expanded rail labels footer controls; Hosts never auto-opens; Details
  and Delete retain exact `environment.name`; failed registry refresh is disclosed honestly.
- `R-VX6TW`, `R-E8CPJ`, `R-9V9W1`, `R-ZCW1J`, `R-0AT2H`, `R-W3T7H`, `R-N0VYH`, `R-14BD4`, `R-HE14H`, `R-N6RSX`,
  `R-CCZG5`, `R-9953G`, `R-4S0RT`, `R-7EY82` (`CONTRACT/environments-sandbox-sessions.md`): Never invent who suspended a
  sandbox; never claim zero snapshot-storage cost; keep confirmed Suspended surfaces waiting on confirmation.
- `R-2XF7D`, `R-ADKGZ`, `R-G5AX6`, `R-45WQF`, `R-0RC7R`, `R-0H0EZ`, `R-27AG8`, `R-ESEV3`, `R-3B3G0`
  (`CONTRACT/environments-containers.md`): Podman is `Unbilled` (excluded from billing indicator), uses
  `<recipe> container on <host>`, and keeps `"Starting…"` / `Stopped` distinct from `Suspended`.
- `R-W34RE`, `R-KRYVV` (`CONTRACT/environments-recipes.md`): `EnvironmentHostView.size` reads allocated binding
  resources (`None` for Podman), never today's edited recipe.
- `R-5BZGG`, `R-JGN2F`, `R-MB905`, `R-8HXRD`, `R-MQH4Q`, `R-Y79SG`, `R-0QQ0X`, `R-D008V`, `R-8ZHNE`, `R-D5WNZ`,
  `R-NA0CR`, `R-48K13`, `R-SQ526`, `R-2GEDF`, `R-D3VYB`, `R-655AB`, `R-RHMWC`, `R-V9CHH`
  (`CONTRACT/tensorlake-hosts.md`), `R-C4QBW`, `R-WP8W5` (`provisioning/CONTRACT.md`), `R-VH3G7`, `R-4KYSS`, `R-7N8FT`,
  `R-EKMKD`, `R-PDTPC`, `R-DWY61` (`tensorlake/CONTRACT.md`), `R-W1SVV`, `R-YZ5FS`, `R-Z8CBT`, `R-W601X`, `R-HMYCS`,
  `R-ATE0W`, `R-D7QJJ`, `R-689P5` (`tensorlake/INTERNALS.md`): No status polling while connected; withhold
  Suspend/Resume/Update/Setup Rerun while suspending; blocked dial stays `Uncertain`; honest registered-host scope.
- `R-T7Y68`, `R-F9GHF`, `R-C8CWB`, `R-QPZ8A`, `R-BJG4Y`, `R-3RFY3`, `R-JXS9S`, `R-98BXK`, `R-WC0FH`, `R-JXX48`,
  `R-BN33Z`, `R-865W8` (`environment/CONTRACT.md`): Hosts + attention remain the single diagnostic and management
  surface.
- `R-PBV73`, `R-S6C8B`, `R-4V6T5`, `R-FP9RZ`, `R-VDBMV`, `R-VHDXM` (`manager/CONTRACT.md`), `R-SHJD9`, `R-ZE775`,
  `R-9V3WW`, `R-EH422`, `R-HV1DK` (`ui_channel/CONTRACT.md`), `R-3FF5Q` (`farhelm-helm/INTERNALS.md`): One derived
  environment name across `hosts.rs`, `aggregate.rs`, `store.rs`, and `agent_requests.rs`; `host_views()` stays
  helm-local and invalidates on fleet bumps.
- `R-93YW1`, `R-G98D3` (`CONTRACT/agent-cli-core.md`), `R-4A9TZ`, `R-K8HYX` (`CONTRACT/session-identity.md`), `R-J62NK`,
  `R-Y6BQB` (`CONTRACT/agent-cli-environments.md`), `R-M0J81`, `R-BKQQT`, `R-R1PFW` (`agent_requests/CONTRACT.md`),
  `R-ZZXEG`, `R-W3J69`, `R-WH3TY`, `R-RMDS0`, `R-59EY3` (`crates/farhelm/src/agent/CONTRACT.md`), `R-A2BX8`, `R-V6CP2`,
  `R-6TQQR` (`SHARED/running-sessions.md`): Preserve schema 8, exact untruncated `ProviderHandle::name()` host names,
  session-owned confinement, and taught CLI compatibility (only the maintainer-approved `"tensorlake-changing"` →
  `"environment-changing"` phase string changes).
- `R-G6A1Q`, `R-G409B`, `R-VJ0D4`, `R-0J824`, `R-H0YYR` (`hosts/INTERNALS.md`): `HostKind::Unrecognized` does not
  advertise Appearance; Alias editor stays raw `host.alias`.
- `R-4J7VJ`, `R-PFT7C`, `R-WN3S5`, `R-SNKGA`, `R-SWD0C`, `R-R6TZG`, `R-1AA63`, `R-GF2M4`, `R-RPNXY`, `R-DK175`,
  `R-60DWB`, `R-KR9GC`, `R-2805S`, `R-W4PPP`, `R-A06TZ`, `R-4PAGG`, `R-ZXHK1` (`CONTRACT/desktop-chrome-and-ui.md`,
  `CONTRACT/keyboard-focus.md`, `components/CONTRACT.md`): Theme tokens, hover help, AT exposure, focus rules, and
  goldens.
- `R-92SCR`, `R-VDPNA`, `R-KYHFQ`, `R-GRY51` (`store/CONTRACT.md`), `R-S5M76`, `R-X1JQC`, `R-FZ8NX`, `R-CC2S1`
  (`CONTRACT/durability-and-upgrades.md`): No DB schema migration or new `hosts` columns.

### Must change

1. **`R-43KJ4` — Re-home and rename wire/CLI phase** (`crates/farhelm-helm/src/tensorlake/CONTRACT.md` →
   `crates/farhelm-helm/src/environment/CONTRACT.md`, plus both modules' `HISTORY.md`,
   `spec-lore/crates/farhelm/src/agent/HISTORY.md`, and `spec-lore/HISTORY.md`; **wire/CLI rename to
   `"environment-changing"` confirmed with the maintainer on 2026-12-20**; keep ID `R-43KJ4`, do not add `retired:`):
   - **Current text:** Summary: "The transient Suspend/Resume host state carries its direction and request time under
     wire phase `tensorlake-changing`." Detail: "`HostState::TensorlakeChanging` and its UI projection carry
     `LifecycleDirection` (suspending or resuming) and the request's unix-ms time under wire phase
     `tensorlake-changing`."
   - **Planned new text (PR 1):** Summary: "The transient environment lifecycle host state carries its direction,
     request time and start-from-stopped flag under wire phase `environment-changing`." Detail:
     "`HostState::EnvironmentChanging` and its UI projection carry `LifecycleDirection` (suspending or resuming), the
     request's unix-ms time (`requested_at: i64`), and `starting: bool` (true only for starting a stopped container)
     under wire phase `environment-changing` (used across the UI channel, diagnostics, and `farhelm agent hosts`)."
   - **Planned new text (PR 2):** Summary: "The transient environment lifecycle host state carries its direction,
     request or observation time and start-from-stopped flag under wire phase `environment-changing`." Detail:
     "`HostState::EnvironmentChanging` and its UI projection carry `LifecycleDirection` (suspending or resuming),
     `requested_at: Option<i64>` (for Farhelm-initiated transitions), `observed_at: Option<i64>` (for provider-observed
     external `Suspending`, `R-VX6TW`), and `starting: bool` (true only for starting a stopped container) under wire
     phase `environment-changing` (used across the UI channel, diagnostics, and `farhelm agent hosts`)."
2. **`R-K6QAM`** (`crates/farhelm-helm/src/environment/CONTRACT.md`; **follows directly from settled behavior**, PR 2):
   - **Current text:** "Environment status distinguishes Running, Changing, Suspended, Stopped, Missing and an unknown
     provider state (Tensorlake mapping in detail)." Detail groups Tensorlake `Suspended`, `Suspending`, and
     resume-failed as `Suspended` (and carries the stale phrase "Suspended carries the time it was noticed").
   - **Planned new text:** Summary: "Environment status distinguishes Running, Changing, Suspending, Suspended, Stopped,
     Missing and an unknown provider state (Tensorlake mapping in detail)." Detail: "Changing carries a reason;
     Suspending represents provider-reported suspension not yet confirmed stopped; Suspended carries any resume-failure
     detail; Missing carries the deletion remedy; the unknown state carries its reason. Tensorlake's Suspended and
     resume-failed states read as Suspended, Suspending reads as Suspending, and Missing includes a terminated sandbox."
3. **`R-7KD19`** (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`; **follows directly from settled behavior**, PR 2):
   - **Current text:** "Sandbox status decides the attempt: Running dials, suspended states show `suspended` without
     dialing, transient states retry, gone states advise delete (list in detail)." Detail puts `Suspending` into
     `suspended`.
   - **Planned new text:** Update summary and detail so `Suspended` and `resume-failed` publish `suspended` without
     dialing, while `Suspending` publishes provider-observed `EnvironmentChanging` (`requested_at: None`) without
     dialing; first entry into either closes both shared SSH masters (`ssh -O exit`, 5 s each, best effort).
4. **`R-SKZ9H`** (`crates/farhelm-helm/src/manager/CONTRACT.md`; **follows directly from settled behavior**, PR 2):
   - **Current text (detail):** "Environment hosts add **suspended** (the provider reports suspension or a failed
     resume, and nothing is dialed), a reason-bearing changing state during a lifecycle transition, and **stopped** with
     any start failure."
   - **Planned new text (detail):** "Environment hosts add **suspended** (the provider confirms suspension or reports a
     failed resume, and nothing is dialed), a lifecycle **changing** state (`R-43KJ4`, carrying direction,
     request/observation time and start-from-stopped flag during Suspend, Resume, container start, or provider-observed
     `Suspending`), and **stopped** with any start failure."
5. **`R-EGQGR` and `R-6HA0W`** (`CONTRACT/tensorlake-hosts.md`; **confirmed with the maintainer on 2026-12-20**, record
   in `spec-lore/HISTORY.md` per `R-SMCM7`, PR 2):
   - **Current text:** `R-EGQGR`: "A suspended sandbox shows its host as grey **Suspended** and Farhelm does not dial
     it; details show when it was suspended (detail)." `R-6HA0W`: "Suspend shows **Suspending…** with a spinner and
     elapsed time until Tensorlake confirms, then **Suspended**; an early failure shows its error and reconnects. The
     elapsed time is how long ago Tensorlake was asked."
   - **Planned new text:** Update both summary and detail of `R-EGQGR` (in product terms, keeping shared-master teardown
     mechanics in `R-7KD19`) so confirmed `Suspended` (and resume-failed) shows grey **Suspended** without dialing,
     while provider-reported `Suspending` also does not dial, produces no attention error row, counts as possibly
     billing in the running-environments indicator, and shows **Suspending…** until Tensorlake confirms **Suspended**
     (or reconnects if it returns to `Running`). Update both summary and detail of `R-6HA0W` so Farhelm-initiated
     Suspend shows elapsed time since Tensorlake was asked, while provider-observed external `Suspending` shows neutral
     wording (`"Found suspending at <time>. Waiting for confirmation."`, no `"asked Tensorlake"` claim, `R-VX6TW`).
6. **`R-KRECB`** (`crates/farhelm-proto/src/gui_api/CONTRACT.md`; **follows directly from settled behavior**, PR 2):
   - **Current text (detail):** "`HostView.credential_warning` covers ordinary SSH hosts and environment hosts alike;
     the environment and Tensorlake views keep their nested copies of the same warning for their existing readers."
   - **Planned new text (detail):** "`HostView.credential_warning` is the single delivery-warning field for ordinary SSH
     hosts and environment hosts alike; neither `EnvironmentHostView` nor any provider-specific view duplicates it."
     (Summary unchanged.)
7. **`R-EQYJ5`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`; **follows directly from settled behavior**, PR
   2):
   - **Current text (detail):** "The host phase reads the host's own warning and tunnel status before the
     environment's."
   - **Planned new text (detail):** "The host phase reads the host's credential warning and reads the host's tunnel
     status before the environment's." (Summary unchanged.)
8. **New rule — `ProviderKind::running_cost` and `EnvironmentRunningState`**
   (`crates/farhelm-helm/src/environment/CONTRACT.md`; `Missing` -> `NotRunning` **confirmed with the maintainer on
   2026-12-20** — record confirmation in `spec-lore/crates/farhelm-helm/src/environment/HISTORY.md` and
   `spec-lore/HISTORY.md` per `R-SMCM7` in PR 2; rest follows directly from settled behavior; `EnvironmentRunningState`
   added in PR 2, `ProviderKind::running_cost()` added in PR 4):
   - **Current text:** No current rule.
   - **Planned new text:** "`ProviderKind::running_cost` decides exhaustively whether running an environment incurs
     ongoing charges (`BilledWhileRunning` for Tensorlake, `Unbilled` for Podman), and
     `EnvironmentHostView.running_state` projects `Running`, `Uncertain`, or `NotRunning` from actor state, latest
     provider observation, and exhaustive `ProviderHandle` binding ownership; a blocked dial alone never marks an
     environment `NotRunning`, a latest unanswered status check overrides an earlier `Running` observation to
     `Uncertain`, and confirmed `Missing`/`Terminated` projects `NotRunning` while Hosts/attention prompt Delete."
9. **New rule — Friendly Hosts display labels for unaliased session-owned environments** (`CONTRACT/hosts-ui.md`,
   cross-referenced from `CONTRACT/environments-sandbox-sessions.md` and `CONTRACT/environments-containers.md`;
   **confirmed with the maintainer on 2026-12-20**, record in `spec-lore/HISTORY.md` per `R-SMCM7`, PR 3):
   - **Current text:** No current rule.
   - **Planned new text:** "In Hosts (and sidebar attention), an unaliased session-owned environment shows its
     provider-formatted recipe label plus a short suffix from its resource name (via `ProviderUi`, escaped via
     `HostText`), while an explicit alias wins (`R-SD8RV`), Host settings' Alias editor edits only the raw stored alias
     (`R-G409B`), and Details, diagnostics, Delete confirmation (`R-8ZHNE`) and `farhelm agent hosts` (`R-J62NK`,
     `R-W3J69`) keep the exact resource name."
10. **`R-PKRT6`** (`CONTRACT/environments-sandbox-sessions.md`) + **New main-window running/billing visibility rule**
    (`CONTRACT/hosts-ui.md`; **confirmed with the maintainer on 2026-12-20**, record in `spec-lore/HISTORY.md` per
    `R-SMCM7`, PR 4):
    - **Current text (`R-PKRT6`):** "Hosts lists a sandbox with ordinary diagnostics and controls; sidebar attention and
      updates include it; no separate management surface is needed."
    - **Planned new text (`R-PKRT6`):** "Hosts lists a sandbox with ordinary diagnostics and controls; sidebar attention
      and updates include it; the main window's aggregate running/billing indicator surfaces active or uncertain billed
      environments and links to Hosts rather than creating a separate management surface."
    - **Planned new rule (`CONTRACT/hosts-ui.md`):** "When one or more registered billed environments (session-owned or
      standalone, decided by `ProviderKind::running_cost`) are running or possibly billing
      (`running_state != NotRunning`), the rail footer shows a running-environments indicator below the notices bell and
      above Hosts (distinct from host connectivity, hidden at 0, amber when any counted host is `Uncertain`,
      failed-delete, or connected with 0 sessions, labelled when expanded per `R-S9E1X`); hover gives the breakdown
      (disclosing failed registry refreshes per `R-7M61P`) and clicking opens Hosts. A blocked dial alone never marks an
      environment not running, and wording never claims zero unowned account cost or zero snapshot-storage cost
      (`R-ZCW1J`, `R-D3VYB`)."
11. **Manifest alignments** (**follows directly from settled behavior**):
    - `crates/farhelm-helm/src/session_list/CONTRACT.md` (PR 3): add `"crates/farhelm-helm/src/environment"` to
      `depends` and `"R-J62NK"` to `implements_rules`.
    - `crates/farhelm-helm/src/environment/CONTRACT.md` (PR 4): pin the newly minted main-window running/billing
      visibility rule's ID (and `R-NBDPZ` if desired) in `implements_rules` beside `"R-CC2S1"` (rather than adding
      whole-part `"hosts-ui"` to `implements`).
    - `website/CONTRACT.md` (PR 4): verify `[[docs]]` mappings for `session-list.mdx`, `manage-hosts.mdx`, and
      `tensorlake-sandboxes.md` cover the changed parts (do not edit docs prose under `website/src/content/docs/`).

### Planning concern answers

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` No (no helm–supervisor wire message or stored launch change;
  `AgentHost.state` stays `String` carrying the renamed `"environment-changing"` value); `R-6D400` No; `R-RDJKN` No;
  `R-ZM4W8` No (reads existing persisted `hosts.tensorlake_resources`, adds no migration or preference); `R-QMPWJ` No
  (no input handed by an older session is rejected and no path moves/deletes; `farhelm agent hosts` changes its `state`
  phase string from `"tensorlake-changing"` to `"environment-changing"`, which was not literally named in
  `crates/farhelm/src/agent_instructions.rs` and was explicitly approved by the maintainer on 2026-12-20 per
  `R-V6CP2`/`R-ZZXEG`); `R-C5698` No.
- **Path-independent checklist:**
  - Wire/protocol/persisted format/snapshot fixture: **Yes** — changes embedded desktop–helm `HostView`,
    `EnvironmentHostView`, `HostStateView`, and pinned `crates/farhelm-helm/http-contract/host-list.json` (also decoded
    by `crates/farhelm-desktop/src/local_host.rs`). Opened `crates/farhelm-proto/CONTRACT.md`,
    `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `crates/farhelm-desktop/CONTRACT.md`, and
    `crates/farhelm/src/agent/CONTRACT.md`.
  - Restart survival / running sessions across update: No (`size` reads existing persisted column; `running_state` is
    recomputed live).
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal view: **Yes (maintainer-approved)** — `farhelm agent hosts` changes phase string
    `"tensorlake-changing"` to `"environment-changing"` while keeping schema 8 and exact untruncated
    `ProviderHandle::name()` host names (`R-G98D3`, `R-R1PFW`, `R-W3J69`, `R-J62NK`).
  - Outbound connection / credential flow / trust decision / destructive action: **Checked** — preserves
    `HostView.credential_warning` (`R-KRECB`), immutable `environment.name` in Delete confirmation (`R-8ZHNE`,
    `R-E05H7`), and `HostText` escaping (`R-07RYQ`).
  - Per-harness or per-provider branch outside mapped places: **Yes (prevented)** — `running_cost()`,
    `has_created_or_pending_resource()`, `allocated_size()`, and all UI provider nouns/labels live in exhaustive
    `ProviderKind`, `ProviderHandle`, `HostKind`, and `ProviderUi` homes (`R-48XTJ`).

## Release note

No release note needed.
