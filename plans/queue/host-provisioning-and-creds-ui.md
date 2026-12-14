# Fix host provisioning cap, sign-in freezes, and SSH credential UI

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `host-provisioning-and-creds-ui`
- Dependencies: none.

## The goal

Execute the 7 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/host-provisioning-and-creds-ui/01-provisioning-run-cap-blocks`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-provisioning-run-cap-blocks-other-hosts.md`
   (`review_feedback_queue/trailing-provisioning-run-cap-blocks-other-hosts.md`)
2. PR 02 (`plan/host-provisioning-and-creds-ui/02-recipe-launch-combined-budget`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-recipe-launch-combined-budget-checked-after-billing.md`
   (`review_feedback_queue/trailing-recipe-launch-combined-budget-checked-after-billing.md`)
3. PR 03 (`plan/host-provisioning-and-creds-ui/03-sign-in-refusal-overwrites`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-sign-in-refusal-overwrites-retarget.md`
   (`review_feedback_queue/trailing-sign-in-refusal-overwrites-retarget.md`)
4. PR 04 (`plan/host-provisioning-and-creds-ui/04-tailscale-hold-clears-sign`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tailscale-hold-clears-sign-in-freeze.md`
   (`review_feedback_queue/trailing-tailscale-hold-clears-sign-in-freeze.md`)
5. PR 05 (`plan/host-provisioning-and-creds-ui/05-ssh-creds-replacement-stale`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ssh-creds-replacement-stale-host-alias.md`
   (`review_feedback_queue/trailing-ssh-creds-replacement-stale-host-alias.md`)
6. PR 06 (`plan/host-provisioning-and-creds-ui/06-ssh-creds-ui-draft`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ssh-creds-ui-draft-and-save-glitches.md`
   (`review_feedback_queue/trailing-ssh-creds-ui-draft-and-save-glitches.md`)
7. PR 07 (`plan/host-provisioning-and-creds-ui/07-ssh-creds-warning-masks`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ssh-creds-warning-masks-attention-and-update.md`
   (`review_feedback_queue/trailing-ssh-creds-warning-masks-attention-and-update.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 6 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-provisioning-run-cap-blocks-other-hosts.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6). `crates/farhelm-helm/src/provisioning/service.rs:74-75` defines
  `MAX_CONCURRENT_RUNS = 4` (`run_slots`, lines 306, 811, 851) and `MAX_CONCURRENT_PLANS = 4` (`plan_slots`, lines 314,
  813, 853). `run_slots` is acquired fleet-wide by `launch_claimed_run` (`service.rs:2748`, covering Add/Setup
  confirmation, manual and automatic Update, and Uninstall), `start_session_environment`
  (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:506`, new sandbox and container session launches), and
  `execute_tensorlake_add` (`tensorlake_add.rs:1029`, Tensorlake host setup). `plan_slots` is acquired fleet-wide by
  probes (`service.rs:968, 1800, 2157`, `tensorlake_add.rs:731`). `CONTRACT/host-operation-waits.md` R-AHFM9 ("Other
  hosts never wait on one host's management operations, install or update, or other slow work") and R-N7GHQ forbid
  cross-host waits, and none of the accepted waits (R-EMX7P, R-F39XV, R-V1P6N, R-AJH9F, R-R4XDT) accept a fleet-wide
  cap. `crates/farhelm-helm/src/tensorlake/CONTRACT.md` R-DMA03 mentions "the fleet-wide run limit" without accepting
  cross-host blocking or naming the bound. Furthermore, R-R4XDT states automatic updates may run "one host at a time",
  whereas automatic updates currently use `launch_claimed_run` and can occupy all four slots concurrently. Source
  analysis only; real wait durations depend on link speed. Not covered by `BUGS.md`, `review_feedback_queue/FILTER.md`,
  `TODO.md` Planned, or `plans/queue/`.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: The helm legitimately wants some concurrency bound,
  but automatic updates should not be able to fill all four slots and stall interactive setups or new sandbox launches;
  separating or capping background updates and documenting the remaining fleet bound resolves both the user pain and the
  spec contradiction cleanly.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update `CONTRACT/host-operation-waits.md` (R-AHFM9 / a new exception rule) and
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md` (R-DMA03) to record the chosen fleet concurrency policy, and align
  `crates/farhelm-helm/src/provisioning/service.rs` and `tensorlake_add.rs` with it (e.g., cap automatic updates to one
  slot per R-R4XDT or give interactive environment launches/manual runs their own budget so background updates cannot
  starve them, with regression tests covering cross-host progress while updates occupy their budget). Remove
  `review_feedback_queue/trailing-provisioning-run-cap-blocks-other-hosts.md` and its index entry. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-recipe-launch-combined-budget-checked-after-billing.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6). `CreateReq::prepare_sandbox_launch`
  (`crates/farhelm-helm/src/sessions.rs:1197-1279`) checks only
  `title.len() > farhelm_proto::text::MAX_SESSION_TITLE_BYTES` (64 KiB, lines 1218-1222) and
  `launch.validate_initial_prompt` (lines 1267-1269), with no combined 64 KiB budget check. Meanwhile, the supervisor
  (`crates/farhelm-supervisor/src/service/handlers.rs:393-414`) enforces `CREATE_FIELD_CAP` (64 KiB, line 86) across the
  sum of `parent + cwd + create_launch_field_bytes(&mode) + named_start + prompt + checkout_bytes + title` per
  `CONTRACT/session-creation.md` R-34SJ0 ("A create's text (directory, commands, title and the rest of the launch) must
  fit in 64 KiB together"). Both `/api/environment-sessions` (`crates/farhelm-helm/src/lib.rs:602`, no custom
  `DefaultBodyLimit`, calling `provisioning/tensorlake_add.rs:359`) and agent-requested environment launches
  (`crates/farhelm-helm/src/agent_requests.rs:4807`, before the approval card, reachable when template merging or
  compiled launch pushes the total past 64 KiB despite the asking supervisor's 64 KiB `edits` cap) call only
  `prepare_sandbox_launch`, then register and allocate/bill the sandbox or container before the new host's supervisor
  rejects session creation and tears it down. No module spec rule explicitly requires helm-side enforcement of the
  combined 64 KiB cap before allocation, so this is not `clearly_settled`. Not covered by `BUGS.md`,
  `review_feedback_queue/FILTER.md`, `TODO.md` Planned, or `plans/queue/`.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The helm already does pre-billing validation for individual
  fields; sharing the supervisor's combined byte calculation is small, avoids drift between helm and supervisor, and
  prevents wasting a billed sandbox or showing an unfulfillable approval card.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Share the supervisor's combined 64 KiB create-field byte calculation in `farhelm-proto` and run
  it inside `CreateReq::prepare_sandbox_launch` (`crates/farhelm-helm/src/sessions.rs`) covering `cwd` (`"~"`), compiled
  launch, prompt, named start, checkout fields, and title, so both REST and agent-requested environment launches refuse
  before host registration, billing, or approval cards. Add regression tests for combined >64 KiB inputs on both paths
  and remove `review_feedback_queue/trailing-recipe-launch-combined-budget-checked-after-billing.md` and its index
  entry. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain
  the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-sign-in-refusal-overwrites-retarget.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) and clearly settled by `crates/farhelm-helm/src/manager/CONTRACT.md`
  R-H7FQC. In `crates/farhelm-helm/src/manager.rs:4454-4466`, `HostActor::set_refusal` calls
  `self.publish_refresh(..., PublishGuard::Always, ...)`, ignoring `incarnation` bumps from concurrent
  `ConnectionManager::sync_registry` retargets (`manager.rs:2221-2227`), unlike `AttemptOutcome::Skew`
  (`manager.rs:4721`, `PublishGuard::WhileIncarnation(incarnation)`) and `AttemptOutcome::Duplicate` (`manager.rs:4778`,
  re-checking `taken_nudge`). Two confirmed failure routes: (1) restored freeze (`manager.rs:4532-4573`): `incarnation`
  is read before `reload_row().await`, so a retarget or `retry_now` during `reload_row().await` leaves
  `set_refusal(HostState::SignInNeeded, 0)` publishing `SignInNeeded` over the retargeted row's `Connecting` state; (2)
  live refusal (`manager.rs:4612-4647, 4729-4769`): between `take_settled_outcome` and `set_refusal`, a concurrent
  retarget on another worker thread gets overwritten with `SignInNeeded` or the old host's `OwnedElsewhere`. On
  `OwnedElsewhere`, the overwritten state does not self-correct: the next loop pass reloads destination B without
  clearing `self.status.state`, re-reads `known_owner_refusal = Some(OwnedElsewhere)` (`manager.rs:4596-4599`),
  suppresses `Connecting` publication (`manager.rs:4604`), and whenever B fails to immediately complete a supervisor
  hello, re-publishes A's `OwnedElsewhere` and parks indefinitely—Retry (`nudge_now`) does not clear `status.state`, and
  provisioning refuses Probe, Setup, and Update until helm restart or another host edit. Directly contradicts
  `crates/farhelm-helm/src/manager/CONTRACT.md` R-H7FQC: "Publishing the non-connected state together with the new row
  means a hosts list can never pair an edited destination with the old connection's state" (no `open-question:`). Does
  not match `review_feedback_queue/FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics" because the
  `OwnedElsewhere` state persists across Retry and blocks Setup/Update/Probe until restart or re-edit. Not covered by
  `BUGS.md`, `TODO.md` Planned, or `plans/queue/`. Basis: Clearly settled under
  `review_feedback_queue/.agents/triage.md`: (a) `crates/farhelm-helm/src/manager/CONTRACT.md` R-H7FQC states with no
  `open-question:`: "Publishing the non-connected state together with the new row means a hosts list can never pair an
  edited destination with the old connection's state." (b) Confirmed in
  `crates/farhelm-helm/src/manager.rs:4454-4466, 4567-4573, 4635, 4730, 4747, 4758, 4764` that `set_refusal` uses
  `PublishGuard::Always`, allowing a concurrent retarget's `Connecting` state to be overwritten with the old
  destination's `SignInNeeded` or sticky `OwnedElsewhere`. (c) Guarding `set_refusal` with the existing
  `PublishGuard::WhileIncarnation(incarnation)` pattern (already used by `AttemptOutcome::Skew` at line 4721) and
  checking for a pending non-preserving nudge before restoring the sign-in freeze follows directly with no design
  choice, no spec change, and overturns no deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Enforce `crates/farhelm-helm/src/manager/CONTRACT.md` R-H7FQC in
  `crates/farhelm-helm/src/manager.rs`: guard `HostActor::set_refusal` with
  `PublishGuard::WhileIncarnation(incarnation)` (returning whether publication applied) and skip
  `wait_out_sign_in_freeze` / `next_nudge` when overtaken by an incarnation bump; before restoring a persisted sign-in
  freeze at `HostActor::run` (`manager.rs:4567-4573`), also check for a pending non-preserving nudge (without letting a
  preserving provisioning nudge lift the freeze) so a concurrent `retry_now` does not publish a spurious `SignInNeeded`.
  Add focused unit tests covering both a concurrent retarget during startup `reload_row` and a concurrent retarget
  racing `OwnedElsewhere` refusal publication so the new destination never inherits sticky `OwnedElsewhere`. Remove
  `review_feedback_queue/trailing-sign-in-refusal-overwrites-retarget.md` and its index entry. Size gate: block and
  return to the maintainer if the implementation diff exceeds ~100 lines (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment). If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-tailscale-hold-clears-sign-in-freeze.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) and clearly settled by `CONTRACT/hosts-connection.md` R-K0SBY,
  `crates/farhelm-helm/src/client/CONTRACT.md` R-MX1T3, and `crates/farhelm-helm/src/manager/CONTRACT.md` R-SKZ9H. In
  `crates/farhelm-helm/src/hosts.rs:1181-1203` (`set_tailscale`), toggling Tailscale SSH mode calls
  `state.manager.hold_connection(host, HostState::Connecting { .. }).await` before committing
  `state.podman_places.set_ssh_tailscale(&state.store, &old, spec.tailscale).await`.
  `ConnectionManager::hold_connection` (`crates/farhelm-helm/src/manager.rs:1941-1960`) sets `status.hold = Some(hold)`
  and calls `handle.nudge(false, None)` (a non-preserving nudge). When the host actor is parked in
  `HostActor::wait_out_sign_in_freeze` (`manager.rs:4423-4440`), `wait_after_sign_in_stopped(nudge)` wakes immediately
  and unconditionally runs `self.store.clear_sign_in_needed(self.id).await` (`manager.rs:4437`), setting
  `hosts.sign_in_needed = 0` in SQLite before `set_ssh_tailscale` even begins. If `set_ssh_tailscale` then fails (for
  example, `podman::refuse_referenced_place` at `store.rs:8650` after a concurrent `register_pending_session_container`
  or `update_recipe_place_state`, neither of which takes `host_provision_lock` or `host_write_lock`, or a SQLite error),
  `hosts.rs:1219` calls `release_hold(host, true)`, and because `sign_in_needed` was already cleared (and
  `restore_sign_in_freeze` was already consumed), the actor immediately dials the unchanged host and opens an
  unsolicited sign-in prompt—and the durable freeze is gone even across a helm restart. Directly contradicts R-K0SBY
  ("it does not try the host, or ask again, until the user presses Sign in or edits the host's connection settings"),
  R-MX1T3, and R-SKZ9H (no `open-question:`). Outside `review_feedback_queue/FILTER.md`, "Rare, self-correcting glitches
  and imprecise diagnostics" because it mutates durable SQLite state (`hosts.sign_in_needed = 0`). Not covered by
  `BUGS.md`, `TODO.md` Planned, or `plans/queue/`. Basis: Clearly settled under
  `review_feedback_queue/.agents/triage.md`: (a) `CONTRACT/hosts-connection.md` R-K0SBY ("it does not try the host, or
  ask again, until the user presses **Sign in** or edits the host's connection settings"),
  `crates/farhelm-helm/src/client/CONTRACT.md` R-MX1T3, and `crates/farhelm-helm/src/manager/CONTRACT.md` R-SKZ9H
  explicitly state with no `open-question:` that only an explicit retry or connection-settings edit lifts the sign-in
  freeze. (b) Confirmed in `hosts.rs:1181-1219` and `manager.rs:1959, 4436-4439` that `hold_connection` wakes
  `wait_out_sign_in_freeze` and clears `hosts.sign_in_needed` in SQLite before `set_ssh_tailscale` commits. (c) Leaving
  `sign_in_needed` intact when woken by a hold (since `store.rs:8655` clears it on commit) and re-checking
  `row.sign_in_needed` after release follows directly with no design choice, no spec change, and overturns no deliberate
  code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Enforce `CONTRACT/hosts-connection.md` R-K0SBY, `crates/farhelm-helm/src/client/CONTRACT.md`
  R-MX1T3, and `crates/farhelm-helm/src/manager/CONTRACT.md` R-SKZ9H in `crates/farhelm-helm/src/manager.rs`: when
  `HostActor::wait_out_sign_in_freeze` (`manager.rs:4423-4440`) wakes while `self.status.borrow().hold.is_some()`, park
  under the hold without calling `clear_sign_in_needed` (a committed `set_ssh_tailscale` already clears
  `sign_in_needed = 0` in its own transaction at `store.rs:8655`), and after `release_hold` re-read the row and
  keep/restore the `SignInNeeded` freeze if `row.sign_in_needed` is still true. Add a focused regression test verifying
  that a `hold_connection` + `release_hold` without a committed settings change preserves `hosts.sign_in_needed = 1` and
  does not dial the unchanged host. Remove `review_feedback_queue/trailing-tailscale-hold-clears-sign-in-freeze.md` and
  its index entry. Size gate: block and return to the maintainer if the implementation diff exceeds ~100 lines (code,
  tests, and docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment). If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-ssh-creds-replacement-stale-host-alias.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) and clearly settled by `CONTRACT/hosts-connection.md` R-SD8RV and
  `crates/farhelm-helm/src/manager/CONTRACT.md` R-FP9RZ. `CredentialDelivery::reported_host`
  (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1562-1581`) formats `DeliveryFailure::host` from
  `live.binding`'s cached `HostRow` (`row.alias`, falling back to environment name or `row.destination`), which is
  cloned when the connection registers or caches bindings (`register` line 920, `record_saved_choices` line 1139,
  `read_and_cache` line 2275). Meanwhile, editing a host's alias via `POST /api/hosts/{id}/alias` ->
  `write_alias_locked` (`crates/farhelm-helm/src/hosts.rs:1305-1317`) updates SQLite and calls
  `ConnectionManager::sync_registry`, which updates `handle.row` in place without reconnecting
  (`crates/farhelm-helm/src/manager.rs:2242-2245`) and never updates `CredentialDelivery`'s cached row. Thus any alias
  set, edit, or clear on a connected SSH (or environment) host leaves subsequent credential-replacement failure reports
  showing the old alias or raw destination until the host reconnects. Directly contradicts
  `CONTRACT/hosts-connection.md` R-SD8RV ("A host's optional alias replaces its destination everywhere except host
  details") and `crates/farhelm-helm/src/manager/CONTRACT.md` R-FP9RZ ("The alias rides the connection manager's host
  snapshot, so session rows, single-session reads and agent relay views derive one coherent host name"), neither
  carrying an `open-question:`. Does not match `review_feedback_queue/FILTER.md`, "Rare, self-correcting glitches and
  imprecise diagnostics" because the trigger is ordinary (renaming any connected host, then later failing a credential
  replacement push), not a rare race or crash. Not covered by `BUGS.md`, `TODO.md` Planned, or
  `plans/queue/host-credentials-and-cleanup.md` (PRs 01-09 do not update `reported_host` or refresh cached aliases in
  `CredentialDelivery`). Basis: Clearly settled under `review_feedback_queue/.agents/triage.md`: (a)
  `CONTRACT/hosts-connection.md` R-SD8RV states with no `open-question:`: "A host's optional alias replaces its
  destination everywhere except host details", reinforced by `crates/farhelm-helm/src/manager/CONTRACT.md` R-FP9RZ ("one
  coherent host name"). (b) Confirmed in `credential_delivery.rs:1562-1581`, `hosts.rs:1305-1317`, and
  `manager.rs:2242-2245` that live alias edits never update `CredentialDelivery`'s cached `HostRow`, so
  `DeliveryFailure.host` reports the old alias or destination until reconnect. (c) Using the host's current display name
  follows directly with no design choice, no spec change, and overturns no deliberate choice in code.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Enforce `CONTRACT/hosts-connection.md` R-SD8RV and `crates/farhelm-helm/src/manager/CONTRACT.md`
  R-FP9RZ so `CredentialDelivery::reported_host`
  (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1562-1581`) reports the host's current alias/display
  name after a live alias edit (either by updating `CredentialDelivery`'s cached alias from
  `ConnectionManager::sync_registry` when `handle.row.alias` changes, or by reading the host's current display name from
  `ConnectionManager`/`HelmStore` when building `DeliveryFailure`). Add a focused test that edits a connected SSH host's
  alias and verifies a subsequent failing credential replacement reports the new alias. Remove
  `review_feedback_queue/trailing-ssh-creds-replacement-stale-host-alias.md` and its index entry. Size gate: block and
  return to the maintainer if the implementation diff exceeds ~100 lines (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment). If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-ssh-creds-ui-draft-and-save-glitches.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): all 4 bundled sub-items in
  `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` still hold (4/4 open; none fixed or covered by
  `plans/queue/host-credentials-and-cleanup.md`, except one minor sub-detail noted below): 1. `g06/l1` (stale untouched
  drafts after refused save + undecodable 200 fallback): `pushed()` (`credentials.rs:346-349`) returns early while
  `self.saving` is true, and `settled()` (`credentials.rs:529-558`) clears `self.saving` on `Outcome::Refused` (and
  `Outcome::Accepted`) without re-syncing untouched drafts from `session::current_store(cx)`, violating `R-67WK1` and
  `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` R-VJ0D4 ("a host push replaces the choices the user has not touched
  and keeps the ones they have"). At `credentials.rs:545`, an undecodable 200 reply also hardcodes `connected = false`
  instead of reading the store's state (note: PR 08 in `plans/queue/host-credentials-and-cleanup.md` will replace
  `connected`-inferred wording with explicit delivery confirmation, superseding that minor fallback detail, while
  neither PR 06 nor PR 08 fixes untouched drafts staying stale after a refused save). 2. `g06/f5` (skipped redraw of
  Save credentials): `pushed()` (`credentials.rs:358-371`) computes `changed` only from `self.github.follow(...)`,
  `fields.mode.follow(...)`, and `fields.token.follow(...)`; `fields.url.follow(...)` returns `()` and never sets
  `changed`, and a push matching a touched draft returns `false`, so `cx.notify()` is skipped and `render()`
  (`credentials.rs:793-809`) leaves Save credentials showing the wrong active/busy state. 3. `g06/l2` (controls editable
  while catalog is pending/failed, Save permanently busy): `save()` (`credentials.rs:468`) and `render()`
  (`credentials.rs:809`) block Save when `!self.catalog.is_loaded()`, yet `agent_block()`
  (`credentials.rs:644, 666-674`) only disables mode radios and URL inputs during `self.saving`, allowing edits that
  Save silently ignores while closing triggers the discard confirmation (`unsaved()` at line 309). Has a genuine design
  choice: allow Save while catalog is unloaded (matching `RecipeEditor::save`) vs lock mode radios and URL inputs until
  loaded. 4. `g06/l3` (stale/contradictory error alerts): `self.error` (`credentials.rs:146`) is a bare
  `Option<HostText>` cleared only when a new save request starts (`credentials.rs:515`), never on edits (`pick`,
  `choose_mode`, URL edits, `pushed`), so reverting to stored leaves the red error stuck permanently with Save inactive;
  and alternating between validation errors (`self.error`) and busy-key refusals (`self.refused`) renders both alerts
  simultaneously (`credentials.rs:708-732`). Not covered by `BUGS.md`, `review_feedback_queue/FILTER.md`, or `TODO.md`
  Planned. Per `review_feedback_queue/AGENTS.md`, "Priority buckets", the `highest` escalation noted for `g06/l1` (a
  second client or CLI adopting/clearing credentials concurrently) is not established in the shipped single-UI
  embedded-helm build.
- Decision: Accepted Q3 per-item recommendation (`fix code`: All four are small, concrete UI defects in the same editor
  file, and letting Save work when switching an agent to None or editing a base URL even if the credential catalog
  failed to load matches the recipe editor and avoids stranding a user who wants to turn off an endpoint.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all four glitches in `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` with GPUI
  regression tests in `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`: (1) in `settled()` on
  `Outcome::Refused`/`Outcome::Accepted`, re-sync untouched drafts from `session::current_store(cx)` via `pushed()` (and
  coordinate any undecodable-200 fallback with PR 08 of `plans/queue/host-credentials-and-cleanup.md`); (2) in
  `pushed()`, always notify when the host's stored `credentials` changed so Save credentials redraws for URL-only
  changes and pushes matching touched drafts; (3) apply the chosen catalog-loading policy (recommended: allow Save
  credentials when `!self.catalog.is_loaded()`, matching `RecipeEditor::save`, since token pickers stay disabled until
  loaded and the helm validates retained names; alternatively lock mode radios and URL inputs until loaded); (4) pair
  `self.error` with the drafted snapshot so edits clear stale validation/refusal errors, and clear `self.refused` on
  validation error and `self.error` on `NotStarted::Busy`. Remove
  `review_feedback_queue/trailing-ssh-creds-ui-draft-and-save-glitches.md` and its index entry. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-ssh-creds-warning-masks-attention-and-update.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6): both bundled sub-items still hold (2/2 open): 1. `g06/f6`
  (`phase::host_tone` downgrades red `Tone::Attention` to amber `Tone::Advisory`): in
  `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:161-166`, `host_tone(host)` returns `Tone::Advisory` whenever
  `credential_warning(host).is_some() || tunnels_failed(host)`, without checking whether `tone(&host.state)` is
  `Tone::Attention`. Unlike `tunnels_failed(host)` (line 208, gated on `HostStateView::Connected`),
  `credential_warning(host)` (lines 176-189) reads top-level `HostView::credential_warning` unconditionally, so blocking
  red states (`IdentityMismatch`, `OwnedElsewhere`, `IdentityUnverified`, `Duplicate`, `Retired`, `VersionSkew`,
  `Stopped`, `Deleting { failure: Some(_) }`) are downgraded from red to amber on the host rail dot and Hosts panel
  status dot + text (`hosts.rs:1241-1259, 1304-1320`), conflicting with `Tone::Attention` (`phase.rs:119-121`) and
  `CONTRACT/hosts-ui.md` R-X5SGW ("A connection dot keeps the phase's meaning"). Note that `Connecting` turning amber is
  explicitly tested (`phase/tests.rs:762-764`). 2. `g06/f7` (attention list drops `'Needs update'` and required `Update`
  action when `VersionSkew` also has `credential_warning`): in
  `crates/gui/farhelm-gui/src/session_list/attention.rs:233-246`, `classify` checks `problem(host, status)` before
  `Kind::Update` (per `CONTRACT/hosts-ui.md` R-2CZJV). Inside `problem()` (lines 275-289), `phase_problem()` (lines
  319-325) returns `(None, None)` for `HostStateView::VersionSkew` when `status.update == Some(Urgency::Required)` on
  the assumption that the `Kind::Update { required: true }` branch will render it (`CONTRACT/hosts-ui.md` R-JPHQX: "A
  protocol skew whose required Update is on offer is an Update row (R-X9NQB), not a problem"). When `credential_warning`
  (or `status.warned`) is also present, `problem()` returns `Some(("Credentials not delivered", None))`, emitting
  `Kind::Problem` with only `"Credentials not delivered"` and `Details`—omitting `"Needs update"`/`"Update required"`,
  omitting R-X9NQB's warning that sessions stay unreachable until updated, and dropping the host from `Update`,
  `Update all`, and `Always update` (R-KNYCP, R-4NQ49), even though the host cannot reconnect to deliver credentials
  until it is updated. Not covered by `BUGS.md`, `review_feedback_queue/FILTER.md`, `TODO.md` Planned, or
  `plans/queue/host-credentials-and-cleanup.md`. Requires a product/spec decision on how `R-2CZJV`, `R-JPHQX`, and
  `R-X9NQB` prioritize a required protocol-skew update alongside a non-blocking credential warning.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Blocking red conditions should never look like amber
  advisories, and a host stuck in protocol skew literally cannot reconnect to deliver credentials until it is updated—so
  keeping the required Update action visible and updating the attention precedence rule is the cleanest fix for users.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: (1) Update `phase::host_tone` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:161-166`) to
  preserve `Tone::Attention` (red) over amber `Tone::Advisory` when `credential_warning` is present, keeping existing
  amber behavior for `Connecting` and `Connected`, with tests in `phase/tests.rs`. (2) Clarify `CONTRACT/hosts-ui.md`
  R-2CZJV, R-JPHQX, and R-X9NQB for a required protocol-skew update combined with a credential (or setup) warning, and
  update `crates/gui/farhelm-gui/src/session_list/attention.rs` (recommended: keep `Kind::Update { required: true }`—or
  show `"Needs update; Credentials not delivered"` per maintainer's choice—so required version-skew updates are never
  hidden and the host stays updatable) with tests in `attention/tests.rs`. Remove
  `review_feedback_queue/trailing-ssh-creds-warning-masks-attention-and-update.md` and its index entry. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

All 7 PRs map cleanly to settled triage outcomes with no unresolved user decisions and no need for new subsystems. Four
concrete reuse/simplification findings were identified: (1) PR 05 should read the host display name synchronously from
`ConnectionManager` via existing `aggregate::host_display_name` at `CredentialDelivery::push` time (called from
`credentials.rs:516`) instead of duplicating alias sync across `live.binding` and `live.supervisors` or doing async
SQLite I/O after the 20 s reply bound; (2) PR 02 should move `CREATE_FIELD_CAP`, `create_launch_field_bytes`, and a
single check helper into `farhelm-proto` alongside existing `SessionLaunch::field_bytes()` /
`RESUME_TEMPLATE_ELEMENT_CAP` and include the lower-bound `fresh_create_request_identity` checkout bytes in
`prepare_sandbox_launch`; (3) PR 06 must preserve prerequisite `host-credentials-and-cleanup` PR 08's
unconfirmed-delivery fallback on undecodable 200 replies, track `last_stored` locally instead of generalizing
`DraftInput::follow`, and reuse `RecipeEditor`'s `(HostText, Snapshot)` error pairing plus `Refused::clear`; (4) PR 01
should use a single 1-permit `automatic_run_slots` semaphore in `launch_claimed_run` and document `plan_slots` (4)
alongside `run_slots` (4) and automatic updates (1) in `CONTRACT/host-operation-waits.md`. PRs 03, 04, and 07 cleanly
reuse existing mechanisms with minimal changes.

- PR 01 (`trailing-provisioning-run-cap-blocks-other-hosts.md`): Extend `ProvisioningService`
  (`crates/farhelm-helm/src/provisioning/service.rs`) with a 1-permit `automatic_run_slots` semaphore acquired in
  `launch_claimed_run` when `automatic` is true instead of `run_slots`, keeping `run_slots` (4, shared with
  `provisioning/tensorlake_add.rs`) and `plan_slots` (4) for interactive runs and probes; document all three fleet
  bounds as an accepted exception to R-AHFM9 in `CONTRACT/host-operation-waits.md` and cross-reference from
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md` R-DMA03. No queueing UI or per-provider pools.
- PR 02 (`trailing-recipe-launch-combined-budget-checked-after-billing.md`): Move `CREATE_FIELD_CAP`
  (`crates/farhelm-supervisor/src/service/handlers.rs:86`), `create_launch_field_bytes`
  (`crates/farhelm-supervisor/src/service/core.rs:1831-1834`), and a shared combined-byte/resume-element check helper
  into `crates/farhelm-proto` alongside existing `SessionLaunch::field_bytes()` (`session_launch.rs:757`) and
  `RESUME_TEMPLATE_ELEMENT_CAP` (`lib.rs:1571`). Reuse it from both `handlers.rs:393-426` and
  `CreateReq::prepare_sandbox_launch` (`crates/farhelm-helm/src/sessions.rs:1197-1279`), including the lower-bound
  serialized checkout bytes from `fresh_create_request_identity(self)`, parsed `repo`, and `checkout_basename` when
  `github_checkout` is present.
- PR 03 (`trailing-sign-in-refusal-overwrites-retarget.md`): In `crates/farhelm-helm/src/manager.rs`, return `bool` from
  `HostActor::publish_refresh` (exposing its existing `applied` flag) and `HostActor::set_refusal`, guarding
  `set_refusal` with existing `PublishGuard::WhileIncarnation(incarnation)` and skipping `wait_out_sign_in_freeze` /
  `next_nudge` / `hold` when overtaken; before restoring the persisted sign-in freeze at `HostActor::run`
  (`manager.rs:4567`), check `taken_nudge(&mut nudge)` for `!request.preserves_sign_in()` (letting existing
  `lift_stale_sign_in_freeze` clear SQLite). Reuse existing `refusal_gate` (`manager.rs:4404`) in tests.
- PR 04 (`trailing-tailscale-hold-clears-sign-in-freeze.md`): In `crates/farhelm-helm/src/manager.rs`, have
  `HostActor::wait_out_sign_in_freeze` (`manager.rs:4423-4440`) return early without calling `clear_sign_in_needed` when
  `self.status.borrow().hold.is_some()`, and re-arm `restore_sign_in_freeze = true` at its call sites (`4570`, `4640`,
  `4759`) before continuing so the loop parks at `4549` and re-checks `row.sign_in_needed` after `release_hold` (reusing
  `store.rs:8655`'s transactional clear on committed edits). No edits to `hosts.rs`, `store.rs`, or `Nudge`.
- PR 05 (`trailing-ssh-creds-replacement-stale-host-alias.md`): Add a synchronous
  `ConnectionManager::host_display_name(host, entry_uuid)` helper in `crates/farhelm-helm/src/manager.rs` delegating to
  existing `crate::aggregate::host_display_name` (`crates/farhelm-helm/src/aggregate.rs:120-153`), and pass
  `Option<&ConnectionManager>` from the sole production caller (`crates/farhelm-helm/src/credentials.rs:516`) into
  `CredentialDelivery::push` -> `reported_host`
  (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1562-1581`), falling back to `live.binding`'s cached
  `HostRow` only when `None` (standalone tests). Avoids duplicating alias sync across `live.binding` and
  `live.supervisors`, closes the mid-dial alias race, and avoids async SQLite reads after the 20 s reply bound.
- PR 06 (`trailing-ssh-creds-ui-draft-and-save-glitches.md`): In
  `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` (built on top of `host-credentials-and-cleanup.md` PRs 06 &
  08): (1) in `settled()` on `Outcome::Refused`/`Outcome::Accepted`, call `self.pushed(&store, window, cx)` via
  `session::current_store(cx)` and keep PR 08's unconfirmed-delivery fallback on undecodable 200 rather than
  re-introducing `connected` inference; (2) track `last_stored: HostCredentialsView` on `HostCredentialsSection` so
  `pushed()` calls `cx.notify()` on any stored-credentials change without changing shared `DraftInput::follow`; (3) drop
  `!self.catalog.is_loaded()` from `save()` and `render()`, matching `RecipeEditor::save`; (4) pair `self.error` as
  `Option<(HostText, HostCredentialsView)>` (matching `settings/recipes/editor.rs:463-468`), clear `self.refused` via
  existing `Refused::clear(SAVE)` (`settings/refused.rs:65`) on validation error (and when `!dirty`), and clear
  `self.error` on `NotStarted::Busy`.
- PR 07 (`trailing-ssh-creds-warning-masks-attention-and-update.md`): In
  `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:161-166`, return `Tone::Attention` early from `host_tone` before
  checking `credential_warning(host) || tunnels_failed(host)`. In
  `crates/gui/farhelm-gui/src/session_list/attention.rs:233-246`, classify `status.update == Some(Urgency::Required)`
  ahead of `problem(host, status)` (keeping `problem` ahead of `Urgency::Optional` and reusing
  `Kind::Update { required: true }` and `Row.warning` with no hybrid `Kind`), and update `CONTRACT/hosts-ui.md` R-2CZJV,
  R-JPHQX, and R-X9NQB.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/host-provisioning-and-creds-ui` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/host-provisioning-and-creds-ui/*` PRs exist on GitHub, read the entire log, all open
`plan/host-provisioning-and-creds-ui/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub
(GitHub is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`,
"Executing one plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/host-provisioning-and-creds-ui/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/host-provisioning-and-creds-ui/<nn>-<short-name>` (for example
  `plan/host-provisioning-and-creds-ui/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/host-provisioning-and-creds-ui/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/host-provisioning-and-creds-ui executor -m 'push <bookmark>'`), then push
  the bookmark, and log the pushed commit ID in `plan/host-provisioning-and-creds-ui`'s `log.md`
  (`plans/.agents/executing.md`, step 9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-host-provisioning-and-creds-ui-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/host-provisioning-and-creds-ui`
  record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/host-provisioning-and-creds-ui`'s `log.md` as they happen with a
scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/host-provisioning-and-creds-ui/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/host-operation-waits.md CONTRACT/hosts-connection.md CONTRACT/hosts-ui.md CONTRACT/session-creation.md crates/farhelm-helm/src/agent_requests.rs crates/farhelm-helm/src/client/CONTRACT.md crates/farhelm-helm/src/hosts.rs crates/farhelm-helm/src/lib.rs crates/farhelm-helm/src/manager.rs crates/farhelm-helm/src/manager/CONTRACT.md crates/farhelm-helm/src/provisioning/credential_delivery.rs crates/farhelm-helm/src/provisioning/service.rs crates/farhelm-helm/src/provisioning/tensorlake_add.rs crates/farhelm-helm/src/sessions.rs crates/farhelm-helm/src/tensorlake/CONTRACT.md crates/farhelm-supervisor/src/service/handlers.rs crates/gui/farhelm-gui/src/hosts/INTERNALS.md crates/gui/farhelm-gui/src/hosts/identity/phase.rs crates/gui/farhelm-gui/src/hosts/settings/credentials.rs crates/gui/farhelm-gui/src/hosts/settings/tests.rs crates/gui/farhelm-gui/src/session_list/attention.rs
python3 -B scripts/spec-for --part hosts-provisioning
python3 -B scripts/spec-for --part hosts-connection
python3 -B scripts/spec-for --part hosts-ui
python3 -B scripts/spec-for --part environments-credentials
python3 -B scripts/spec-for --part environments-sandbox-sessions
```

### Must honor

- R-R4XDT (CONTRACT/hosts-provisioning.md): Background automatic updates run at most one host at a time with bounded
  waits without starving other hosts' interactive service.
- R-67TBP (CONTRACT/hosts-provisioning.md): Update all updates each available remote host independently so one failure
  does not hide or delay others.
- R-8R68W (CONTRACT/hosts-provisioning.md): Automatic-update SSH sign-in waits must not stall other hosts or hold
  run/planning slots.
- R-NNKM3 (CONTRACT/hosts-provisioning.md): A user-started Update or Uninstall sharing a sign-in question takes
  precedence over automatic updates.
- R-39HEM (CONTRACT/hosts-provisioning.md): Automatic updates skip local, busy, newer-build and dev-build hosts and
  reconsider busy hosts when work ends.
- R-VCJH0 (CONTRACT/hosts-provisioning.md): Turning automatic updates off stops new automatic starts and auto-only
  sign-ins while leaving accepted runs intact.
- R-AZHTV (CONTRACT/hosts-provisioning.md): Provisioning transfers keep stall-only timeouts without adding a fixed
  overall time limit.
- R-320WH (crates/farhelm-helm/src/provisioning/CONTRACT.md): Manual Update confirmation takes the host provisioning
  lock without waiting; automatic update waits.
- R-HDW0V (crates/farhelm-helm/src/provisioning/CONTRACT.md): Existing-entry setup confirmation takes the host
  provisioning lock without waiting before modifying paths or connections.
- R-MQHGT (crates/farhelm-helm/src/provisioning/CONTRACT.md): Planning releases its slot before waiting on interactive
  SSH sign-in; detached work after a 504 never opens a question.
- R-ZEAR5 (crates/farhelm-helm/src/provisioning/INTERNALS.md): Automatic update sign-in preflight runs after planning
  releases its slot, with one attempt per host incarnation.
- R-E9DEE (crates/farhelm-helm/src/tensorlake/CONTRACT.md): Tensorlake Add probes stay local and free of API calls and
  must not stall behind background automatic updates.
- R-0YV8G (crates/farhelm-helm/src/tensorlake/CONTRACT.md): Tensorlake setup rerun confirmation takes the host lock
  without waiting and refuses immediately when busy.
- R-74FT7 (crates/farhelm-helm/src/environment/CONTRACT.md): Admitted environment session creates answer 202 with
  {host_id, run_id} and report outcomes on pushed host progress.
- R-HGDWZ (crates/farhelm-helm/src/environment/CONTRACT.md): Invalid environment launches (including combined >64 KiB
  creates) refuse before admission with nothing registered.
- R-TQM8X (crates/farhelm-helm/src/agent_requests/CONTRACT.md): Agent environment creates and clones run launcher
  validation (including combined 64 KiB cap) before showing an approval card.
- R-4M20R (crates/farhelm-helm/src/agent_requests/CONTRACT.md): Environment session clones validate through the same
  environment-launch path before approval.
- R-HTJXG (CONTRACT/agent-cli-launch.md): Initial prompts share the 64 KiB launch budget across REST and agent-requested
  environment launches.
- R-64YSH (CONTRACT/agent-cli-launch.md): CLI environment launches are validated identically to GUI launches.
- R-708AY (CONTRACT/environments-sandbox-sessions.md): No session-owned sandbox row is recorded or billed before
  pre-launch validation passes.
- R-A0W0N (CONTRACT/environments-containers.md): No session-owned container row is recorded or created before pre-launch
  validation passes.
- R-2MM5W (crates/farhelm-helm/src/sessions/INTERNALS.md): Initial prompts travel beside the launch and are counted in
  the combined 64 KiB budget check.
- R-H7FQC (crates/farhelm-helm/src/manager/CONTRACT.md): Connection-field edits publish non-connected state with the new
  row; stale refusal or sign-in publications never overwrite a retarget.
- R-AGKEP (crates/farhelm-helm/src/manager/CONTRACT.md): Explicit retry makes one attempt and lifts a sign-in freeze
  without a preserving provisioning nudge doing so.
- R-SKZ9H (crates/farhelm-helm/src/manager/CONTRACT.md): Refusal states stay distinct from unreachable, and SignInNeeded
  lifts only on explicit retry or a committed connection-settings edit.
- R-ZE16Y (crates/farhelm-helm/src/manager/CONTRACT.md): An existing OwnedElsewhere refusal stays in place when SSH asks
  a question.
- R-Y54PP (crates/farhelm-helm/src/manager/INTERNALS.md): IdentityMismatch, Duplicate, OwnedElsewhere and SignInNeeded
  never re-probe on a timer.
- R-PGBW2 (crates/farhelm-helm/src/manager/INTERNALS.md): Stage and refusal publications guard against retargeting via
  incarnation checks.
- R-K0SBY (CONTRACT/hosts-connection.md): Persisted sign-in freeze survives restarts and failed Tailscale mode edits
  until explicit retry or committed connection-settings edit.
- R-MX1T3 (crates/farhelm-helm/src/client/CONTRACT.md): Sign-in freeze persists across helm restart and is never cleared
  by a connection hold whose edit fails to commit.
- R-J6JCW (CONTRACT/hosts-connection.md): Committed Tailscale mode edit reconnects the host while preserving manual
  sign-in questions.
- R-ZX0VF (crates/farhelm-helm/src/client/INTERNALS.md): Tailscale mode edit parks the host actor and releases old
  masters before committing.
- R-E8182 (crates/farhelm-helm/src/manager/INTERNALS.md): Holding an actor interrupts and parks it with no dial or
  publication until released.
- R-TYBE0 (crates/farhelm-helm/src/manager/INTERNALS.md): A failed removal releases its hold with a fresh retry without
  overriding a persisted SSH sign-in freeze.
- R-SD8RV (CONTRACT/hosts-connection.md): A host's alias replaces its destination everywhere except host details,
  including credential replacement failure reports.
- R-FP9RZ (crates/farhelm-helm/src/manager/CONTRACT.md): Host display names stay coherent across consumers from the
  connection manager's host snapshot after live alias edits.
- R-GS2BM (CONTRACT/environments-recipes.md): Credential replacement commits first, waits at most 20 s, and reports
  Saved; not delivered to <host>: <reason> with the current display name.
- R-4TX2C (crates/farhelm-helm/src/credentials/CONTRACT.md): SavedCredential reports committed metadata and fixed
  per-host failure reasons using current host names.
- R-M6FBY (crates/farhelm-helm/src/credentials/CONTRACT.md): PUT /api/hosts/{id}/credentials validates shapes and
  references transactionally under the host write lock before delivering after release.
- R-3W8WF (crates/farhelm-helm/src/credentials/CONTRACT.md): Host credential saves validate named credentials' existence
  and kind transactionally, protecting saves made while the GUI catalog is unloaded.
- R-WTKZZ (CONTRACT/environments-credentials.md): Ordinary SSH host Credentials settings keep explicit Save credentials,
  mode/draft behavior (R-4GJDX, R-R7KJH), and nonfatal warning surfacing in ordinary operation.
- R-JP9V3 (CONTRACT/environments-recipes.md): In ordinary non-blocking phases (Connected, Connecting), failed credential
  delivery still turns status and rail mark amber and keeps the sanitized reason in Host details.
- R-8E8QE (CONTRACT/hosts-connection.md): Blocking red connection states stay visibly red on the host rail avatar even
  when a credential warning is present.
- R-0GZCQ (CONTRACT/global.md): Failed credential saves and invalid launches surface concrete, actionable errors without
  closing dialogs as though they succeeded.
- R-48XTJ (INTERNALS.md): No per-provider or per-harness branching outside the exhaustive dispatch homes (R-0GR9Q,
  R-H9ZJQ, R-C2J4H).
- R-7NVTN (INTERNALS.md): No startup sweeps or inter-process locking added.
- R-STXSN (INTERNALS.md): Product parts govern observable behavior; surface conflicts rather than silently resolving
  them.
- R-SMCM7 (INTERNALS.md): Respect maintainer-confirmed status of R-AHFM9 and R-N7GHQ.
- R-F64VS (INTERNALS.md): Raise conflicts with maintainer-confirmed rules (R-AHFM9, R-N7GHQ) before changing them.
- R-4DGJ9 (INTERNALS.md): Reconcile detailed contracts (R-DMA03, R-R4XDT) when R-AHFM9/R-N7GHQ change.
- R-48XTJ (INTERNALS.md): Keep per-harness and per-provider dispatch exhaustive with no shared-code branching.
- R-S6GA7 (INTERNALS.md): Keep accepted provisioning runs, host-actor transitions, and credential delivery on
  server-owned tasks.
- R-CWTPV (INTERNALS.md): Keep server-owned task execution rather than per-step disconnect cleanup.
- R-PKF9T (INTERNALS.md): Preserve single-owning-helm semantics per supervisor.
- R-KT45S (INTERNALS.md): Keep trust in supervisors scoped to their own host.
- R-R73TB (INTERNALS.md): Do not blanket-map error codes across abstraction layers.
- R-RVEBF (INTERNALS.md): Keep SQLite state updates transactionally consistent (e.g., hosts.sign_in_needed).
- R-7NVTN (INTERNALS.md): Add no unapproved startup sweeps or inter-process locks.
- R-0GZCQ (CONTRACT/global.md): Surface concrete, actionable errors on every failure; never drop an active error
  silently.
- R-KJ5VF (CONTRACT/global.md): Keep Hosts panel and attention-list Update controls consistent for the same host.
- R-2N1JJ (CONTRACT/global.md): One slow host must never stop the helm serving other hosts.
- R-CZJE4 (CONTRACT/global.md): Remote host failures must stay contained and not disrupt unrelated hosts.
- R-BN9KY (CONTRACT/global.md): Treat host display names and supervisor messages as untrusted text.
- R-RCF9H (CONTRACT/global.md): Never accept, store, or deliver agent vendor OAuth or consumer subscription credentials.
- R-C3KTG (crates/INTERNALS.md): GUI crates must not depend on farhelm-helm.
- R-07KG1 (crates/INTERNALS.md): GUI learns about helm only over the UI channel, terminal stream, or plain HTTP.
- R-8F135 (crates/INTERNALS.md): Share helm/supervisor create-budget code via farhelm-proto, never by linking crates.
- R-WKWRY (crates/INTERNALS.md): Keep cargo clippy --all-targets -- -D warnings green.
- R-6CE4M (crates/farhelm-helm/src/approvals/CONTRACT.md): Resolve and validate environment creates before raising an
  approval card.
- R-XC261 (crates/farhelm-helm/src/approvals/CONTRACT.md): Resolve, ask, and recheck live connection before acting on
  agent requests.
- R-RH764 (crates/farhelm-helm/src/approvals/CONTRACT.md): Key approval decisions by arriving host connection.
- R-VRPSF (crates/farhelm-helm/src/approvals/CONTRACT.md): Refuse approved launches if target connection changed during
  wait.
- R-WK3VG (crates/farhelm-helm/src/store/CONTRACT.md): Keep helm SQLite state coherent; clear hosts.sign_in_needed only
  on committed edits or explicit retries.
- R-ZVRRD (crates/farhelm-helm/src/store/CONTRACT.md): Preserve WAL/NORMAL durability policy on helm.db.
- R-KYHFQ (crates/farhelm-helm/src/store/CONTRACT.md): Preserve hosts.credentials_json and delivery-record storage and
  adoption rules.
- R-5MTN3 (crates/farhelm-proto/CONTRACT.md): Keep shared UI-channel wire types solely in farhelm-proto.
- R-GHG95 (crates/farhelm-proto/CONTRACT.md): Make no incompatible wire changes without a protocol bump.
- R-BHMV9 (crates/farhelm-proto/CONTRACT.md): Keep PR 02 helper pure with no wire or semantic protocol change.
- R-62WE3 (crates/farhelm-proto/CONTRACT.md): Do not add tagged variants or required wire fields without a protocol
  bump.
- R-X5DJ0 (crates/farhelm-proto/CONTRACT.md): Show Needs update (or Too new) for incompatible protocol even alongside a
  credential warning.
- R-YRX91 (crates/farhelm-proto/CONTRACT.md): Keep SyncCredentialFile wire contract unchanged.
- R-595EX (crates/farhelm-proto/CONTRACT.md): Keep endpoint base URL validation intact when saving credentials.
- R-KRECB (crates/farhelm-proto/src/gui_api/CONTRACT.md): Keep host credential wire shapes and delivery-warning
  semantics intact (coordinated with host-credentials-and-cleanup.md).
- R-59V36 (crates/farhelm-proto/src/gui_api/CONTRACT.md): Keep UI channel pushed collections and command replies on one
  stream.
- R-17MA0 (crates/farhelm-proto/src/gui_api/CONTRACT.md): Keep UI channel commands ordered by default.
- R-89FMC (crates/farhelm-proto/src/launch/CONTRACT.md): Keep SessionLaunch as the single end-to-end launch type.
- R-Q543M (crates/farhelm-proto/src/launch/CONTRACT.md): Validate compiled SessionLaunch once and store whole.
- R-JQWJZ (crates/farhelm-proto/src/launch/CONTRACT.md): Only the helm composes commands for agent selections.
- R-KXF2K (crates/farhelm-proto/src/launch/CONTRACT.md): Keep absent permission flags omitted when serialized so
  fingerprints do not change.
- R-TNCXY (crates/farhelm-supervisor/src/service/CONTRACT.md): Keep helm_owner_refusal wire behavior intact.
- R-J9RA4 (crates/farhelm-supervisor/src/service/CONTRACT.md): Keep host identity binding on takeover hellos intact.
- R-Q8FVZ (crates/farhelm-supervisor/src/service/CONTRACT.md): Keep owner revision monotonic on ownership changes.
- R-4FXJF (crates/farhelm-supervisor/src/service/CONTRACT.md): Keep supervisor SyncCredentialFile admission and ordering
  rules intact.
- R-PZPBN (crates/farhelm/src/agent/CONTRACT.md): Keep agent CLI create/clone flag validation and refusal behavior
  intact.
- R-ZZXEG (crates/farhelm/src/agent/CONTRACT.md): Keep taught agent CLI surface cross-version compatible.
- R-09A25 (CONTRACT/host-operation-waits.md): Host removal must respond promptly and never wait on provisioning run or
  probe slots.
- R-R9RPJ (CONTRACT/host-operation-waits.md): Terminal I/O, attach, detach, and resize must never wait on provisioning
  runs or probes.
- R-1QVQG (CONTRACT/host-operation-waits.md): Session status and listing must never wait on provisioning runs or probes.
- R-F7JYD (CONTRACT/host-operation-waits.md): Long work (installs, updates, clones) must never block another session's
  terminal I/O.
- R-F39XV (CONTRACT/host-operation-waits.md): Preserve per-host registration edit waiting rules.
- R-34SJ0 (CONTRACT/session-creation.md): Enforce the 64 KiB combined create-text bound before allocating an environment
  host or session.
- R-WN0VK (CONTRACT/session-creation.md): Precondition failures must fail create visibly with no session or billed
  environment.
- R-KY4QV (CONTRACT/session-creation.md): Keep initial prompt bound into create requests and retry identity.
- R-Q5V18 (CONTRACT/session-creation.md): Keep conversation selector validation intact.
- R-Y27QW (CONTRACT/session-creation.md): Keep initial prompt delivery unchanged.
- R-7H7DZ (CONTRACT/durability-and-upgrades.md): Incompatible protocol versions must surface a clear, actionable error
  without silent degradation.
- R-HECB1 (CONTRACT/durability-and-upgrades.md): Older-protocol supervisors must clearly show they need an update even
  when a credential warning is present.
- R-0BJ2W (CONTRACT/checkouts.md): Validate recipe-target display title and first checkout directory name before
  starting the environment.
- R-Q5FB2 (crates/SHARED/agent-credentials.md): Keep mode-0600 agent-credentials host file contract unchanged.
- R-EAJ19 (crates/SHARED/agent-credentials.md): Keep mode-0600 github-token host file contract unchanged.
- R-5XH5Y (crates/SHARED/agent-credentials.md): Keep empty credential snapshot unlinking behavior unchanged.
- R-6XCCZ (crates/farhelm-helm/src/ui_channel/CONTRACT.md): Deliver collection changes before command replies (relied on
  by Credentials editor settled() re-sync).
- R-898GY (crates/farhelm-helm/src/ui_channel/CONTRACT.md): Keep GUI free of optimistic updates on host/credential
  mutations.
- R-SHJD9 (crates/farhelm-helm/src/ui_channel/CONTRACT.md): Keep pushed host and progress collections unchanged.
- R-ZE775 (crates/farhelm-helm/src/ui_channel/CONTRACT.md): Keep collection routes and keys unchanged.
- R-AR07K (crates/farhelm-supervisor/src/service/core/CONTRACT.md): Keep supervisor 64 KiB stored-JSON create and
  Restart with bounds identical.
- R-TM4A8 (crates/farhelm-supervisor/src/service/core/CONTRACT.md): Count named-start transient serialized inputs in the
  64 KiB create bound.
- R-DC0AK (crates/farhelm-supervisor/src/store/CONTRACT.md): Preserve the two-byte legacy-YOLO deduction in the shared
  create-field byte helper.
- R-W1XCE (crates/farhelm-supervisor/src/store/CONTRACT.md): Keep all existing request fingerprint encodings frozen.
- R-3374B (crates/farhelm-supervisor/src/store/CONTRACT.md): Keep prompt-free create fingerprints unchanged byte for
  byte.
- R-F64VS (INTERNALS.md): Obtain maintainer approval before changing maintainer-confirmed decisions (R-JPHQX, R-AHFM9).
- R-4DGJ9 (INTERNALS.md): Reconcile detailed contracts (R-EQYJ5; R-DMA03/R-R4XDT) when a maintainer-confirmed decision
  changes.
- R-48XTJ (INTERNALS.md): Keep per-harness and per-provider behavior in exhaustive dispatch tables with no ad-hoc shared
  branching.
- R-S6GA7 (INTERNALS.md): Run state-changing helm and supervisor work on server-owned tasks.
- R-CWTPV (INTERNALS.md): Fix concurrency and cancellation hazards structurally rather than by adding per-step cleanup
  patches.
- R-0GZCQ (CONTRACT/global.md): Surface concrete, actionable errors for every failed operation.
- R-2N1JJ (CONTRACT/global.md): Keep one slow host from stopping the helm serving other hosts without slow-host
  workarounds.
- R-CZJE4 (CONTRACT/global.md): Keep remote host failures contained from unrelated hosts and ordinary controls.
- R-RCF9H (CONTRACT/global.md): Never store or deliver agent vendor OAuth or consumer subscription credentials onto
  hosts.
- R-X5SGW (CONTRACT/hosts-ui.md): Preserve the connection dot's phase meaning so blocking red phases are never
  downgraded to amber by a credential warning.
- R-CF9KE (CONTRACT/hosts-ui.md): Show each host's accurate current connection state without leaking a prior
  destination's refusal onto a retargeted host.
- R-9ZQ3Y (CONTRACT/hosts-ui.md): Keep Sign-in needed rows intact until explicit Sign in or a committed
  connection-settings edit.
- R-KNYCP (CONTRACT/hosts-ui.md): Include every displayed Update row (including required updates with a credential
  warning) in Update all.
- R-4NQ49 (CONTRACT/hosts-ui.md): Offer Always update whenever automatic updates are off and at least one displayed row
  offers Update.
- R-Y6P3D (CONTRACT/hosts-ui.md): Keep required Update rows undismissable by the attention list's close control.
- R-XJVWX (CONTRACT/hosts-ui.md): Keep the amber left edge on attention rows that have an unacknowledged setup or Update
  warning.
- R-M37S7 (CONTRACT/hosts-ui.md): Close open session menus below the attention list when row kinds or visible words
  change.
- R-R6TZG (CONTRACT/keyboard-focus.md): Expose all warning and status text (including SETUP_WARNING on required Update
  rows with status.warned and clean single alerts in Credentials settings) to assistive technology.
- R-RBT5F (CONTRACT/keyboard-focus.md): Never overwrite user-touched credential drafts on background host pushes.
- R-GF2M4 (CONTRACT/keyboard-focus.md): Never interrupt the user with an unsolicited sign-in popup after a failed
  Tailscale toggle.
- R-D2FPQ (CONTRACT/security.md): Keep recipe tunnel failure amber dot gated on connected hosts.
- R-07RYQ (CONTRACT/security.md): Escape all host-supplied text (aliases, delivery failure reasons) outside raw
  terminals.
- R-VJ0D4 (crates/gui/farhelm-gui/src/hosts/INTERNALS.md): Re-sync untouched credential drafts after refused/accepted
  saves, hold dialog close during save, ask once before discarding unsaved edits, and preserve dependency PR 08's
  explicit delivery wording.
- R-67WK1 (crates/gui/farhelm-gui/src/store/CONTRACT.md): Keep touched drafts and update untouched drafts from host
  pushes, including after a save settles as Refused or Accepted.
- R-68T9A (crates/gui/farhelm-gui/src/store/CONTRACT.md): Report failed credential saves without retrying or treating
  them as saved.
- R-X11XS (crates/gui/farhelm-gui/src/store/CONTRACT.md): Leave touched drafts touched on Outcome::Accepted.
- R-7P3DR (crates/gui/farhelm-gui/src/store/CONTRACT.md): Keep Save credentials busy (never disabled) while a save is in
  flight or nothing is dirty.
- R-NY4Y2 (crates/gui/farhelm-gui/src/store/CONTRACT.md): Notify and redraw HostCredentialsSection whenever stored
  HostView.credentials changes, including URL-only or matching pushes.
- R-DBKX9 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Keep the close discard-confirmation check consistent with
  what Save credentials can save.
- R-C5M7F (crates/gui/farhelm-gui/src/settings/CONTRACT.md): Keep token pickers gated on catalog load while allowing
  mode/URL edits to save before catalog load.
- R-7KPFS (crates/gui/farhelm-gui/src/components/CONTRACT.md): Keep host-supplied strings wrapped in HostText /
  HostSentence.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-DMA03` in `crates/farhelm-helm/src/tensorlake/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-DMA03: Confirming writes the host row before any billed work, then uses the host provisioning lock and the
  >   fleet-wide run limit.

- **Approved / planned new text:**

  > - R-DMA03: Confirming writes the host row before any billed work, then uses the host provisioning lock and the
  >   interactive provisioning run limit (kept separate from background automatic updates).

#### 2. `R-4GSEC` in `crates/farhelm-helm/src/tensorlake/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-4GSEC: A sandbox launch composes the prepared-snapshot, Tensorlake add-run and session-create facilities under
  >   the existing progress and run limits, with no new launch machinery.

- **Approved / planned new text:**

  > - R-4GSEC: A sandbox launch composes the prepared-snapshot, Tensorlake add-run and session-create facilities under
  >   the existing progress and interactive run limits (separate from background automatic updates), with no new launch
  >   machinery.

#### 3. `NEW (crates/farhelm-helm/src/provisioning/CONTRACT.md)` in `crates/farhelm-helm/src/provisioning/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > Provisioning bounds concurrent runs and planning probes across the fleet with background automatic updates kept in a
  > separate 1-host-at-a-time budget (R-R4XDT) so automatic updates cannot starve interactive setups, manual updates,
  > uninstalls, probes or environment session launches.

#### 4. `R-B3HPR` in `crates/farhelm-helm/src/credentials/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-B3HPR: Delivery warning changes invalidate the host feed and show in host details, rail color and attention
  >   grouping regardless of connection phase.

- **Approved / planned new text:**

  > - R-B3HPR: Delivery warning changes invalidate the host feed and show in host details regardless of connection
  >   phase, and turn rail color amber and surface in the attention list when no blocking host condition or required
  >   update takes precedence.

#### 5. `R-AHFM9` in `CONTRACT/host-operation-waits.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-AHFM9: Other hosts never wait on one host's management operations, install or update, or other slow work.

- **Approved / planned new text:**

  > - R-AHFM9: Other hosts never wait on one host's management operations, install or update, or other slow work, except
  >   for the helm's fleet-wide provisioning concurrency limits (NEW).
  >
  > ### R-AHFM9: Other hosts never wait
  >
  > Session operations, terminals, session status and listing, and host removal on another host never wait on any
  > provisioning run or probe; only concurrent provisioning runs, probes and automatic background updates across hosts
  > are bounded by the fleet-wide concurrency limits in NEW.

#### 6. `R-N7GHQ` in `CONTRACT/host-operation-waits.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-N7GHQ: Terminals, session status and the list, other hosts and host removal (R-R9RPJ, R-1QVQG, R-AHFM9, R-09A25)
  >   never wait on session-management operations, a host install or update, or other slow work (exception R-NX4XQ).
  >
  > ### R-N7GHQ: The paths that never wait
  >
  > Other slow work includes release downloads and clipboard writes. "Must not wait" concerns the length of those
  > operations; brief bounded local work under a shared lock is permitted (R-NX4XQ).

- **Approved / planned new text:**

  > - R-N7GHQ: Terminals, session status and the list, other hosts and host removal (R-R9RPJ, R-1QVQG, R-AHFM9, R-09A25)
  >   never wait on session-management operations, a host install or update, or other slow work (exceptions: R-NX4XQ and
  >   the fleet-wide provisioning concurrency limits in NEW).
  >
  > ### R-N7GHQ: The paths that never wait
  >
  > Other slow work includes release downloads and clipboard writes. "Must not wait" concerns the length of those
  > operations; brief bounded local work under a shared lock is permitted (R-NX4XQ), and concurrent provisioning runs,
  > probes and automatic updates across hosts follow the fleet-wide limits in NEW.

#### 7. `NEW` in `CONTRACT/host-operation-waits.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > - NEW: Provisioning runs, provisioning probes and automatic background updates are each bounded fleet-wide: up to
  >   four interactive host setups, manual updates, uninstalls or new environment launches may run at once, up to four
  >   host probes or planning checks may run at once, and automatic background updates run one host at a time in their
  >   own slot so they never delay interactive provisioning or new environment launches; extra operations of the same
  >   kind wait for a slot (accepted).
  >
  > ### NEW: Fleet-wide provisioning concurrency limits
  >
  > Interactive provisioning runs (host setup, manual Update, uninstall, Tensorlake host setup, and new sandbox or
  > container session launches) share a four-slot limit, and host probes and planning checks share a separate four-slot
  > limit. Automatic background updates run one host at a time (R-R4XDT) using their own budget rather than consuming
  > interactive provisioning slots, so background updates cannot starve interactive host actions or new environment
  > launches. Waiting behind a full provisioning limit of the same kind is accepted and not a defect; terminals, session
  > status and listing, session management on existing hosts, and host removal (R-09A25) never wait on these limits.

#### 8. `NEW` in `crates/farhelm-proto/src/launch/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > - NEW: The 64 KiB combined create-field byte budget (parent, directory, stored-JSON launch bytes with R-DC0AK's
  >   legacy-YOLO allowance, named start, initial prompt, checkout fields and title) is computed by one shared helper in
  >   farhelm-proto used by both helm pre-launch environment validation and supervisor create admission.
  >
  > ### NEW: Shared 64 KiB create-field budget
  >
  > Beyond R-34SJ0 and R-AR07K: sharing the byte accounting in farhelm-proto prevents helm pre-billing /
  > pre-approval-card recipe checks (`prepare_sandbox_launch`) and supervisor create admission from drifting apart,
  > while preserving R-DC0AK's two-byte deduction for legacy-YOLO-stamped stored launches on the supervisor path.

#### 9. `R-2CZJV` in `CONTRACT/hosts-ui.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: For other hosts, live setup, update or uninstall progress shows ahead of a problem, then an available
  > update. Detail: For a host with no SSH sign-in row, the row shows live setup, update or uninstall progress in
  > preference to a problem, and a problem in preference to an available update.

- **Approved / planned new text:**

  > Summary: For other hosts, live setup, update or uninstall progress shows ahead of a required update or a problem,
  > and a problem shows ahead of an optional update (a required protocol-skew update takes precedence over a credential
  > or setup/Update warning). Detail: For a host with no SSH sign-in row, the row shows live setup, update or uninstall
  > progress in preference to anything else, a required protocol-skew update in preference to an undelivered-credentials
  > or setup/Update warning, and any problem in preference to an optional update.

#### 10. `R-JPHQX` in `CONTRACT/hosts-ui.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: Problem rows offer Details for a fixed set of host conditions, an environment host's own trouble included
  > (list in detail); an environment being destroyed is a working Deleting row. Detail: Problem rows offer **Details**.
  > The problem conditions are: Unreachable (worded **Unreachable, retrying**), Identity mismatch, Identity unverified,
  > Duplicate, Retired, Unrecognized, a protocol skew without an available Update or with the host's higher protocol,
  > **Credentials not delivered** on any host Farhelm delivers credentials to (an ordinary SSH host or an environment
  > host), an environment host's own trouble (**Resume failed**, **Stopped**, **Deleting failed**, **Tunnels failed**),
  > and an unacknowledged setup or Update warning, which reads **Setup or update needs attention**. A protocol skew
  > whose required Update is on offer is an Update row (R-X9NQB), not a problem. An environment being destroyed is a
  > working **Deleting** row, with no button (R-EQYJ5).

- **Approved / planned new text:**

  > Summary: Problem rows offer Details for a fixed set of host conditions, an environment host's own trouble included
  > (list in detail); a protocol skew with a required Update stays an Update row even alongside a credential or
  > setup/Update warning, and an environment being destroyed is a working Deleting row. Detail: Problem rows offer
  > **Details**. The problem conditions are: Unreachable (worded **Unreachable, retrying**), Identity mismatch, Identity
  > unverified, Duplicate, Retired, Unrecognized, a protocol skew without an available Update or with the host's higher
  > protocol, **Credentials not delivered** on any host Farhelm delivers credentials to (an ordinary SSH host or an
  > environment host), an environment host's own trouble (**Resume failed**, **Stopped**, **Deleting failed**, **Tunnels
  > failed**), and an unacknowledged setup or Update warning, which reads **Setup or update needs attention**. A
  > protocol skew whose required Update is on offer is an Update row (R-X9NQB), not a problem, even if **Credentials not
  > delivered** or an unacknowledged setup or Update warning is also present; those warnings stay visible in Hosts
  > details (and an unacknowledged setup or Update warning still keeps the row's amber edge and accessible status). An
  > environment being destroyed is a working **Deleting** row, with no button (R-EQYJ5).

#### 11. `R-X9NQB` in `CONTRACT/hosts-ui.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: Update rows use the rail's update-badge test and offer Update; a required update says the host's sessions
  > stay unreachable until updated. Detail: Update rows use the rail's update badge test, not the Hosts heading's Update
  > all list (R-X1ZRS): an available Update and either an older build (an optional update) or a lower peer protocol (a
  > required one). They offer **Update** for that host. Required updates say that sessions on the host stay unreachable
  > until it is updated.

- **Approved / planned new text:**

  > Summary: Update rows use the rail's update-badge test and offer Update; a required update says the host's sessions
  > stay unreachable until updated and stays an Update row even if undelivered credentials or a setup/Update warning is
  > also present. Detail: Update rows use the rail's update badge test, not the Hosts heading's Update all list
  > (R-X1ZRS): an available Update and either an older build (an optional update) or a lower peer protocol (a required
  > one). They offer **Update** for that host (and participate in **Update all** and **Always update**). Required
  > updates say that sessions on the host stay unreachable until it is updated; when **Credentials not delivered** or an
  > unacknowledged setup or Update warning is also present on that host, the row remains a required Update row (showing
  > **Update required** and the unreachable-sessions line, with the warning kept in Hosts details and, for a setup or
  > Update warning, the row's amber edge and accessible status) rather than turning into a Problem row.

#### 12. `R-EQYJ5` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > Summary: For a sandbox and a container alike, a failed resume, a stopped or failed-to-delete environment and failed
  > tunnels are problem rows, and an environment being destroyed is a working "Deleting" row; undelivered credentials
  > are a problem row on a sandbox, a container or an ordinary SSH host. Detail: Beyond R-JPHQX and R-4S0RT: classify
  > and problem_words in attention.rs classify a sandbox or container host's own trouble. "Resume failed", "Stopped",
  > "Deleting failed", "Credentials not delivered" and "Tunnels failed" are problem rows; an environment being destroyed
  > is a working "Deleting" row with an empty bar and no button. A sandbox's deletion that R-4S0RT has the sidebar show
  > is therefore a "Deleting" row, and its failure a "Deleting failed" row.
  >
  > "Credentials not delivered" is not environment-only: an ordinary SSH host whose last credential delivery failed (the
  > host's own credential warning, which the host phase reads before the environment's) is the same problem row.

- **Approved / planned new text:**

  > Summary: For a sandbox and a container alike, a failed resume, a stopped or failed-to-delete environment and failed
  > tunnels are problem rows, and an environment being destroyed is a working "Deleting" row; undelivered credentials
  > are a problem row on a sandbox, a container or an ordinary SSH host unless a required protocol-skew Update takes
  > precedence (R-2CZJV, R-JPHQX). Detail: Beyond R-JPHQX and R-4S0RT: classify and problem_words in attention.rs
  > classify a sandbox or container host's own trouble. "Resume failed", "Stopped", "Deleting failed", "Credentials not
  > delivered" and "Tunnels failed" are problem rows; an environment being destroyed is a working "Deleting" row with an
  > empty bar and no button. A sandbox's deletion that R-4S0RT has the sidebar show is therefore a "Deleting" row, and
  > its failure a "Deleting failed" row.
  >
  > "Credentials not delivered" is not environment-only: an ordinary SSH host whose last credential delivery failed (the
  > host's own credential warning, which the host phase reads before the environment's) is the same problem row, except
  > that when the host is in protocol skew with a required Update on offer, the required Update row takes precedence
  > (R-2CZJV, R-JPHQX, R-X9NQB).

### Planning spec-compliance findings carried into execution

- PR 01: Update R-DMA03 in crates/farhelm-helm/src/tensorlake/CONTRACT.md to reference the separated interactive
  provisioning run limit instead of an undifferentiated fleet-wide run limit shared with background automatic updates.
- PR 01: Update R-4GSEC in crates/farhelm-helm/src/tensorlake/INTERNALS.md so environment session launches reflect the
  separated interactive run budget rather than a pool background automatic updates can saturate.
- PR 01: Add a new concurrency-policy rule (no ID minted) in crates/farhelm-helm/src/provisioning/CONTRACT.md specifying
  the separated run-slot and plan-slot budgets for background automatic updates (1 host at a time per R-R4XDT) vs
  interactive runs, probes, and environment launches.
- PR 07: Update R-B3HPR in crates/farhelm-helm/src/credentials/CONTRACT.md so delivery warnings still invalidate the
  host feed and appear in host details regardless of connection phase, while rail color and attention grouping defer to
  blocking red phases and required protocol-skew updates per CONTRACT/hosts-ui.md.
- Add an explicit step in PR 02 to record a new module rule in crates/farhelm-proto/src/launch/CONTRACT.md documenting
  the single shared 64 KiB combined create-field byte calculation used by both helm pre-launch recipe validation and
  supervisor create admission (preserving R-DC0AK's two-byte legacy-YOLO allowance).
- Add an explicit step in PR 01 to update R-N7GHQ alongside R-AHFM9 and the new fleet-wide provisioning concurrency rule
  in CONTRACT/host-operation-waits.md (once the maintainer approves their wording), and reconcile
  crates/farhelm-helm/src/tensorlake/CONTRACT.md (R-DMA03) and CONTRACT/hosts-provisioning.md (R-R4XDT) per R-4DGJ9.
- PR 07: Reconcile crates/gui/farhelm-gui/src/session_list/CONTRACT.md R-EQYJ5 (and
  spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md) with the amended maintainer-confirmed decision R-JPHQX
  per INTERNALS.md R-4DGJ9 (currently omitted from outcomes.md and draft.md).
- PR 07: In crates/gui/farhelm-gui/src/session_list/attention.rs, ensure that if a required Update row also carries
  status.warned, its accessible label still includes SETUP_WARNING per CONTRACT/keyboard-focus.md R-R6TZG (currently
  gated on Kind::Working only), and update host_tone/classify/problem docstrings so they cite R-2CZJV/R-JPHQX/R-X9NQB
  instead of restating outdated prose.
- PR 01 (manifest honesty): Add "host-operation-waits" and "environments-containers" to implements in
  crates/farhelm-helm/src/provisioning/CONTRACT.md, and add "environments-containers" to implements in
  crates/farhelm-helm/src/tensorlake/CONTRACT.md (since service.rs owns MAX_CONCURRENT_RUNS/MAX_CONCURRENT_PLANS and
  tensorlake_add.rs hosts start_session_environment for both sandboxes and Podman containers).
- PR 02 (manifest honesty): Add "session-creation" to implements in crates/farhelm-supervisor/src/service/CONTRACT.md
  (since handlers.rs enforces CREATE_FIELD_CAP / R-34SJ0), and place the shared 64 KiB budget helper in a file owned by
  crates/farhelm-proto/src/launch (which already implements session-creation) or add "session-creation" to
  crates/farhelm-proto/CONTRACT.md's implements (plus an [[owns]] entry if adding a file under mixed dir
  crates/farhelm-proto/src).
- PR 06: Update the save() docstring in crates/gui/farhelm-gui/src/hosts/settings/credentials.rs (which currently states
  Save does nothing before the catalog is read) and keep settled() compatible with dependency plan
  host-credentials-and-cleanup.md PR 08's explicit delivery confirmation wording.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — None of the 7 PRs changes helm-supervisor wire messages, framing, hello,
  grid/direct-agent streams, or stored launch formats; PR 02 shares the existing 64 KiB CREATE_FIELD_CAP calculation in
  farhelm-proto without changing any wire type, field, or protocol version.
- **R-6D400 (terminal and agent host wire):** no — No terminal-host or agent-host wire protocol, client tag, hello
  negotiation, adoption/replay, snapshot, or checkpoint format is touched.
- **R-RDJKN (release site and web):** no — No change to what the app or helm fetches from get.farhelm.io or farhelm.io,
  or to feedback submission.
- **R-ZM4W8 (persisted state):** yes — PR 04 changes when hosts.sign_in_needed in helm.db is cleared during
  hold_connection / set_ssh_tailscale so a failed Tailscale toggle preserves the sign-in freeze across restarts; no
  schema version, table layout, or default changes. Already caught by crates/farhelm-helm/src/manager's manifest
  (hosts-connection, durability-and-upgrades, depends on store).
- **R-QMPWJ (running sessions / upgrade continuity):** no — No running session, resumed conversation, or path expected
  by an older build is moved, deleted, or newly rejected.
- **R-C5698 (installer and updater layout):** no — No change to install.sh, Mac app bundle layout, uninstall layout, or
  release-site artifacts.
- **Wire message, protocol version, persisted row/format, field meaning or default, or snapshot fixture:** no — No wire
  message, protocol version, schema, persisted format, field meaning, default, or snapshot fixture changes; PR 04 only
  stops prematurely clearing hosts.sign_in_needed before commit.
- **What survives a restart of helm, supervisor, or desktop app, or what a running session needs after an update:** yes
  — PR 04 restores durability of hosts.sign_in_needed = 1 across helm restarts when a Tailscale SSH toggle fails,
  matching R-K0SBY and R-SKZ9H; already caught by crates/farhelm-helm/src/manager's manifest.
- **Installer/updater layout, Mac bundle, or release site:** no — No installer, updater, Mac bundle, or release-site
  layout change.
- **CLI surface agents are taught, or what an agent sees in its terminal:** yes (narrowly) — PR 02 refuses
  agent-requested environment launches exceeding the 64 KiB combined field cap before showing an approval card or
  allocating an environment; no CLI syntax, flag, or JSON output format changes. Already caught by
  crates/farhelm-helm/src/agent_requests implementing session-creation and agent-cli-launch.
- **Outbound connection, credential flow, trust decision, or destructive action:** yes — PR 05 and PR 06 touch SSH host
  credential delivery reporting and settings UI, and PR 01 touches provisioning/update concurrency; no new outbound
  connection, trust boundary, vendor OAuth/subscription shipping (R-RCF9H), or destructive action is added. Caught by
  credentials/hosts/provisioning manifests except crates/farhelm-helm/src/provisioning missing host-operation-waits
  (flagged under manifest honesty).
- **Per-harness or per-provider branch outside AGENTS.md Code rules (R-48XTJ):** no — All 7 PRs remain provider- and
  harness-agnostic or use existing exhaustive methods (HostKind::offers_credentials).

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.

## Decisions

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-13 (claim 0785fb).
>
> ### Automatic updates one host at a time: what happens to a sign-in the user answered while another host updates?
>
> **What this plan is fixing.** With automatic updates on, background updates could take all four of the helm's
> provisioning slots at once. A host setup, a manual Update or Uninstall, or a new sandbox or container session launch
> that the user started then waited behind them, on hosts that had nothing to do with those updates. You decided at
> triage to keep a fleet-wide limit but stop automatic updates from filling it. At planning you approved spec wording
> saying automatic updates run one host at a time, in a slot of their own beside the four, so the four shared slots are
> left for work the user started (setups, manual Updates and Uninstalls, and environment launches).
>
> **What execution found.** Some SSH hosts need a sign-in (a password or a second factor) before an automatic update can
> run. The specs already say Farhelm then shows an **Answer** row for that host and keeps updating the other hosts, and
> that answering lets Farhelm plan and run that host's update automatically. With a single automatic slot, those two
> promises collide. Take host X, which needs a sign-in, and host Y, which does not:
>
> - Farhelm opens X's sign-in question. Because the other hosts must keep updating while X waits for the user, X does
>   not hold the one automatic slot, and in the same moment Farhelm starts Y's automatic update in it. (Holding the slot
>   for X instead would stall every other automatic update until the user comes back.)
> - The user answers X's question. X's update cannot start until Y's finishes.
> - An answered sign-in stays usable for about a minute. If Y's update takes longer, which is common on a slow link, X's
>   sign-in has lapsed by the time the slot frees, and Farhelm asks the user to sign in to X again. With several hosts
>   ahead of X, that can happen once per host.
>
> Before this plan, X's update started as soon as the user answered, unless all four shared slots were busy. As pushed
> now, the plan's first PR (#5425), which gives automatic updates their own one-at-a-time slot and changes the spec
> wording to match, behaves as option 3 below, but its spec wording does not yet mention the repeat sign-in. Whatever
> you choose, that PR is revised before the plan is delivered: for option 3 only its wording, for options 1 and 2 its
> behavior too. The other six PRs (#5428, #5432, #5438, #5440, #5444 and #5447) do not depend on this answer.
>
> **The question.** Which behavior do you want for an automatic update whose sign-in the user has answered while another
> host's automatic update holds the slot?
>
> 1. **Start the answered host's update right away.** It runs beside the other automatic update, still without taking
>    one of the four shared slots, so interactive work is no more delayed than now. Automatic updates can then overlap:
>    the one the background scan started, plus one for each sign-in the user answered meanwhile. The code change is
>    small. The approved wording that automatic updates run one host at a time (R-R4XDT, and the new rule this plan adds
>    limiting provisioning work across all hosts) would gain an exception: "except an update whose sign-in the user has
>    just answered".
> 2. **Keep strictly one at a time, and let the answered host go next.** Farhelm would hold X's signed-in connection
>    open while it waits and start X before any other host when the slot frees. No spec wording changes, but Farhelm has
>    no way today to keep a sign-in alive past its minute, so this means new connection-keeping code and a waiting order
>    for the slot. That is more machinery than this plan set out to build.
> 3. **Accept a repeat sign-in.** Keep one at a time and let the sign-in lapse. The promise that answering lets Farhelm
>    run the update automatically (R-8R68W) would gain a caveat: an answer given while another host's automatic update
>    runs may have to be given again. The host docs and the release note would say so.
>
> **Recommendation: option 1.** The user is at the keyboard and has just answered, so starting that update right away is
> what they expect. The overlap it allows is bounded by how many sign-ins a person answers while one update runs, and it
> never touches the four shared slots this plan exists to protect. Option 2 costs new machinery for a narrow case, and
> option 3 asks the user the same question twice.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under the delegation for blocks that are not huge
(`plans/.agents/landing.md`, "Answering blocks"). A later change of mind is a follow-up, not a reason to stop the plan.

Decision: option 1. When the user answers an automatic update's sign-in while another host's automatic update holds the
automatic slot, the answered host's update starts right away, beside the running one. It still never takes one of the
four shared slots, so setups, manual Updates and Uninstalls, and environment launches the user starts are no more
delayed than with strict one-at-a-time updates. Revise the first PR (#5425) so it behaves that way, and give the
approved wording that automatic updates run one host at a time (R-R4XDT, and the plan's new rule limiting provisioning
work across all hosts) the exception the question names: an update whose sign-in the user has just answered may run
beside it. The promise that answering lets Farhelm run the update automatically (R-8R68W) keeps its current wording,
with no repeat sign-in caveat.

Why: the user has just answered and is at the keyboard, so starting the update then is what they expect, and asking the
same sign-in question again (option 3) is worse for them than a bounded overlap of automatic updates. The overlap is
bounded by how many sign-ins a person answers while one update runs, and it never touches the four shared slots this
plan exists to protect, which is what was decided at triage. Option 2 would add connection-keeping machinery and a
waiting order this plan did not set out to build.

Cover the exception with a test: a sign-in answered while another host's automatic update runs starts that host's update
without waiting for the first to finish, and without taking a shared slot. The other six PRs are unaffected, as the
question says.

### 2026-12-14: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-14 (claim 01faea).
>
> ### Landing blocked: may an automatic update start early when a sign-in check succeeds without being answered?
>
> The landing monitor blocked this plan at landing. None of its PRs merged, and main holds none of its work. The monitor
> rebased the whole stack onto the current main and pushed it (#5425 to #5447), with two small reviewed fixes to spec
> wording that need no action. The next executor should build on the pushed stack and not rebase again. One question is
> left.
>
> #### Background
>
> Automatic background updates run one host at a time, in a slot of their own, so the helm's background update work
> stays at one host at a time and never takes a slot needed by work the user starts. When an SSH host needs the user to
> sign in before its update can run, the planning Decision of 2026-12-13 lets that host's update start straight away
> once the user answers the sign-in question, beside any automatic update already running on another host. Without that
> exception, the answered sign-in's connection would lapse (after about a minute) while the host waited its turn, and
> the user would be asked the same question again. The rule text the plan delivered (R-R4XDT) and the related rules
> about update slots name only that case: a sign-in the user has just answered.
>
> #### What the landing found
>
> The code is wider than that. Every successful sign-in check on such a host takes the early path, including one where
> nobody was asked because the SSH key had become usable in the meantime (for example, the user loaded it into their SSH
> agent while the check was waiting). That host's update then also starts beside the running one. Each waiting host has
> one sign-in check at a time, so each such host adds at most one extra update; if several hosts' checks succeed while
> one update runs, several updates run at once, just as several answered sign-ins already can under the Decision. This
> is rare, and the executor's report already mentions it. The landing's spec review flagged it, because widening the
> exception beyond what the Decision approved is a product call.
>
> #### Options
>
> Note what the two options really trade. With no question asked, the original reason for the exception (not asking the
> user twice) mostly falls away: if the connection lapses while the host waits, the next check would normally succeed
> without asking again, as long as the key is still usable. So for this case the choice is between a little extra
> background work and a little delay, not about extra prompts.
>
> - **A. Accept the wider behavior (recommended).** The update uses the connection it already has instead of waiting and
>   connecting again. The cost: in this rare case more than one automatic update runs at once, which is more background
>   work on the helm at that moment than the one-at-a-time rule allows. The landing found no other risk from that
>   overlap, and answered sign-ins already cause the same overlap. Work the user starts is not delayed, since the early
>   update takes none of its slots. The executor rewords the update rules and their summaries to say "an update whose
>   sign-in check has just succeeded (normally on the user's answer)", and records the decision in the spec's change
>   log. It may add a test for the unanswered case. No code changes, which is the main reason to prefer A.
> - **B. Keep the approved scope.** The executor changes the code so that an unanswered success waits for the slot like
>   any other update, and narrows the code comments and the helm's description of how updates are scheduled to match.
>   The executor would first need to check whether the sign-in result can tell an answered check from an unanswered one,
>   which may take more plumbing than the rest of this fix. The cost to the user: in this rare case the host's update
>   starts later. A new sign-in question appears only if the key stopped being usable in the meantime.
>
> Separately, the landing found that two helm tests for Tensorlake installs fail on main as well, on a second machine
> (recorder run `ed4a1c32` on main, and run `af32ef9d` on this stack). They are not caused by this plan, and they do not
> block it; the landing monitor is reporting them to the maintainer separately.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". The question is not huge: it drops no requested behavior, risks no data, does not weaken security, and is easy
to reverse.

Decision: option A, accept the wider behavior. When a sign-in check for a host waiting on an automatic update succeeds,
that host's update may start straight away beside an automatic update already running on another host, whether or not
the user had to answer a sign-in question. Unanswered successes are rare, the extra overlap is the same kind answered
sign-ins already cause, and keeping the approved scope would need new code to tell the two apart. Automatic updates can
therefore overlap once for each sign-in check that succeeds while another host's update runs.

For the executor:

- Build on the pushed stack (#5425 to #5447), which the monitor already rebased onto main; do not rebase it again.
- Make the rule text match the code. In the rule on automatic updates running one host at a time (R-R4XDT), the detail
  says the exception also covers a sign-in check that succeeds without being answered (a key that became usable
  meanwhile), and the summary reads "an update whose sign-in check has just succeeded (normally on the user's answer)
  may run beside it (in detail)". Reword the plan's rule on the automatic-update slot the same way, summary and detail,
  so it says that such a check is admitted the same way. Add a sentence to the plan's 2026-12-13 history entry for these
  rules, citing this decision. Leave the code as it is.
- A test for the unanswered case is welcome but not required.

If the maintainer later prefers the approved scope (only an answered sign-in starts early), that is a follow-up, not a
reason to stop this plan.
