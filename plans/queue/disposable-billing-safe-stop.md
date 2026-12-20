# Goal: Billing-safe Stop and foundational lifecycle policies for disposable environments

Implement Step 1a of effort `efforts/disposable-environments-and-tensorlake-v1.md`: replace plain UI **Stop** with
**Stop and suspend** on session-owned billed disposable environments (Tensorlake sandboxes) across every single-session
surface even when no extra terminal tabs are open, exclude them and unresolved hosts from plain bulk **Stop** until
grouped bulk lifecycle lands in Step 1d, distinguish Stop-and-suspend non-success outcomes with typed helm markers and
activity-checked recovery, and clean up `Stopped` host automatic-start gating, Hosts panel offers, and provider wording.

## Checkout, resume protocol, execution mode, and watchdog

### Checkout check

This plan runs inside the checkout the executing session runs in, identified by its GitHub repository `scode/farhelm`
(never by a fixed path). The checkout is the nearest Git worktree or jj workspace containing the session's working
directory (a `.git` file counts as well as a `.git` directory); do not fall back to an enclosing checkout if the nearest
one fails. Confirm first that a remote of that nearest checkout points at `scode/farhelm` (comparing host, owner, and
name across SSH/HTTPS with or without `.git`). If it does not, stop before touching any log or file and report the
mismatch. Every repository path in this goal is relative to that checkout's root.

### Resume protocol

Immediately after confirming the checkout, obtain the plan's working log directory by running
`cargo xtask records path plan/disposable-billing-safe-stop` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"). The working log is `log.md` inside that directory. Invoke the `agent-resumeable` skill
with that resolved absolute path: if `log.md` already exists, read it in full and resume where the earlier session left
off after cross-checking against VCS state and open `plan/disposable-billing-safe-stop/*` PRs on GitHub; if it does not
exist, start fresh. Never create a log file beside the checkout.

### Execution mode (no-workhorse)

This goal runs in explicit **no-workhorse** mode:

- Never send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, treat this as the maintainer's express instruction to stop it.
- Same-model sub-agents at your own model and effort are allowed whenever they help finish sooner without costing
  quality, at your judgment (using separate worktrees or jj workspaces if concurrent writers might otherwise conflict,
  with you owning the `jjstack` stack and every PR).
- The mandatory checks listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from any delegation ban
  and never routed through galaxy-brain: the resume check, cold reads of Blocked questions and reports, the
  spec-compliance review (one fresh-context read-only sub-agent per shard at your own model), and the single final
  holistic user-facing text review at step 11 (hard-coded to `gemini-4-neon` at `high` effort via Antigravity per
  `.agents/user-facing-text-review.md`).
- Launch any sub-agent whose demanded model is unavailable natively through `$scode-harness-shellout`.

### Resource watchdog

Right after the resume protocol and before launching any sub-agent or heavy build, start the `scripts/watchdog` Deno
script bundled with the `scode-build-goal` skill (resolve its path with `realpath` at run time). Put its status file at
`farhelm-plan-disposable-billing-safe-stop-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/disposable-billing-safe-stop` record directory). Watch
the executing checkout root, `$HOME`, `/tmp`, the status file's directory, your scratch directory, and any extra
worktree or build filesystem you create (restarting the sampler when adding one) at a 60-second interval with default
thresholds. Follow `scode-build-goal`'s verification, harness delivery (Claude Code Monitor, Codex
`skillette-codex-wake-on-exit`, or background fallback), `check` before launches and at boundaries, shortage response,
and cleanup rules.

## Requirement sources

### Source TODO entry (verbatim, `TODO.md` → `## Tensorlake` → `### v1`)

> - **Step 1a: billing-safe Stop and foundational lifecycle policies for disposable environments.** First step of
>   bringing disposable environments and Tensorlake to v1; later Wave 1 steps (main-window running/billing visibility
>   and Hosts polish, auto-suspend, and grouped bulk lifecycle) and Waves 2–5 live in the effort brief. Plain Stop on a
>   per-session sandbox currently stops the agent immediately with no warning when no extra terminal tabs are open,
>   leaving the sandbox running and billing.
>   - Add explicit exhaustive `ProviderKind` policies (running cost, session-owned Stop behavior, and automatic start
>     when `Stopped` — publishing `waiting_for_place` from place availability alone so manual start never hides
>     `Resume`). Fix `hosts/offers.rs` to suppress `Update` and `Rerun` on `Stopped` hosts, and route helm `Stopped`
>     text through `environment/mod.rs` and GUI `Stopped` text through `environment_ui.rs`. Keep the current wire and
>     agent phase vocabulary (`tensorlake-changing`) unchanged in this step.
>   - Use the session-owned Stop policy on every surface (row, menu, open-session header) to replace plain `Stop` with
>     `Stop and suspend` even when no extra terminal tabs are open, with the same clicked-session Stop guards and fresh
>     host activity check (saying that other sessions freeze even when the quiet-host rule permits proceeding without a
>     question, per R-W3T7H, R-N0VYH, R-HXPNJ, and R-8WQ9G). Decide with the maintainer during planning whether the
>     clicked session's own `Running` status counts in that activity check (today it does, so stopping a working agent
>     always prompts even with session confirmations skipped; update R-N0VYH/R-0QQ0X or R-CR7XB/R-0CP42 accordingly). If
>     ownership or provider is unresolved (missing or pending host view), withhold plain `Stop` and explain why; recheck
>     at dispatch and refuse an ineligible plain UI `Stop` at the helm while keeping shared `do_stop_session`, Podman,
>     standalone sandboxes, and single-session agent `Stop` (R-CH25D / R-1K60C) unchanged. Exclude affected rows from
>     plain bulk `Stop` with an explicit explanation until grouped bulk lifecycle lands (narrowing R-RY01J's Stop half).
>   - Distinguish Stop-and-suspend non-success outcomes with typed helm markers rather than error text: offer `Suspend`
>     alone with fresh activity consent only after a confirmed clean Stop and failed suspension; treat incomplete
>     cleanup as suspension skipped (R-CCZG5 — decide during planning whether to offer one-click Suspend); show
>     uncertainty on a marked 20-second reply-bound timeout (R-KND66 / R-QNYE5) until settled without inferring clean
>     Stop or retrying either stage; and treat an unmarked supervisor timeout as Stop failure (R-J29DE). Updates
>     R-5Y41Z, R-JNWNQ, R-WK9P2, R-HE14H, R-RY01J, R-JXX48, R-3B3G0, and `environment/mod.rs` module docs (plus R-CCZG5,
>     R-KND66, R-QNYE5, R-J29DE, and R-N0VYH/R-0QQ0X or R-CR7XB/R-0CP42 as decided).
>
>   Effort: `efforts/disposable-environments-and-tensorlake-v1.md`.

### Settled maintainer decisions (do not silently reverse)

1. **Clicked session's own `Running` status in Stop-and-suspend's host activity check (Q1):** Exclude only the clicked
   session's own `Running` status from Stop-and-suspend's host-wide activity check. Clicking **Stop and suspend** on a
   working agent with no open terminal tabs on a connected, fresh, otherwise-quiet sandbox stops the agent and suspends
   the sandbox in one click with no prompt (even when _Skip session confirmations_ is off). Every _other_ session on
   that host (`Running`, `Unknown`, or stale), the clicked session's own `Unknown` or stale status, a disconnected or
   non-refreshed host, an incomplete (`truncated`) listing, and open terminal tabs (unless _Skip session confirmations_
   is on) still prompt. Standalone **Suspend** is unchanged. Confirmed spec updates: `R-0QQ0X`, `R-N0VYH`, `R-HXPNJ`,
   `R-CR7XB` (record in `spec-lore/HISTORY.md`; `R-0CP42` stays unchanged).
2. **Incomplete cleanup recovery affordance (Q2):** Offer the one-click **Suspend** recovery button on incomplete Stop
   cleanup too, matching the confirmed clean-Stop + failed-Suspend recovery button. Both outcomes emit distinct typed
   helm markers (`StopAndSuspendSuspendFailed` and `StopAndSuspendCleanupIncomplete`), drop the misleading `"Stop: "`
   prefix on post-Stop errors, show the helm's explanation (including what cleanup could not finish), and render an
   activity-checked **Suspend** button beside the failure line on the session row and open-session header banner
   (omitted inside the row menu, where **Suspend** already sits directly above the outcome line). Clicking that recovery
   button runs ordinary **Suspend** through the fresh host activity check (never retrying Stop) and clears when the host
   becomes `Suspended` or `Deleting`, or when another session action starts. Confirmed spec update: `R-CCZG5` (record in
   `spec-lore/HISTORY.md`).
3. **Open-session header toolbar label and suspended controls (Q3):** On billed session-owned environments, replace the
   header's **Stop** button in place with **Stop and suspend** at ordinary width, condensing to **Stop & suspend** when
   the header condenses so `R-57121`'s 650-pixel pane floor with a tunnel pill stays whole and keyboard-reachable. Keep
   **Suspend** (or filled primary **Resume** while suspended) immediately left of it. While suspended, **Stop and
   suspend** (condensed **Stop & suspend**), **Restart**, and **Replace** are disabled while **Clone** and **Delete**
   stay available; the row menu keeps **Stop and suspend** disabled while suspended as well to mirror the header
   (`R-KJ5VF`). When host ownership or provider metadata is unresolved (pending, failed, or missing host view, or
   session-owned without environment metadata), the header and row menu disable plain **Stop** with hover help
   explaining that Farhelm cannot verify whether the session runs in a billed sandbox yet. Confirmed spec updates:
   `R-WK9P2`, `R-HE14H` (record in `spec-lore/HISTORY.md`).
4. **Bulk Stop exclusion and destructive-consent rule (Q4):** Exclude billed session-owned environments and unresolved
   hosts from plain bulk **Stop** until grouped bulk lifecycle lands in Step 1d, rechecking live host state at draw,
   press, confirmation, and dispatch. In a mixed selection, eligible rows (ordinary hosts, standalone Tensorlake
   sandboxes, Podman containers) stop normally while excluded rows stay marked and show a clear per-row explanation
   ("Stop: skipped — use Stop and suspend on this sandbox session so it doesn't keep billing." or unresolved-host
   wording). When every marked Stop target is excluded (deleting, billed session-owned, or unresolved), disable bulk
   **Stop** on the marked bar and marked context menu with hover help explaining why. Confirmed spec update: `R-X4PSX`
   (record in `spec-lore/HISTORY.md`).
5. **Defer `ProviderKind::running_cost` to Step 1b (Q5):** Do not add an unconsumed `running_cost` method in Step 1a;
   keep `R-M46JE` honored unchanged. Step 1a adds exhaustive `ProviderKind::session_owned_stop()` and
   `ProviderKind::on_stopped()`. Note this deferral in the reassessment report so Step 1b adds `running_cost` when
   main-window billing visibility consumes it.
6. **Per-PR review gate (Q6):** Fresh-context **Opus 5.5** agent at **high** effort with the general review charter
   below.
7. **Release note (Q7):** `No release note needed.` (still leave normal PR changelog fragments per `AGENTS.md`,
   "Changelog fragments").

### Binding repository and effort constraints

- `AGENTS.md`, "Code rules", `R-48XTJ`, `crates/farhelm-helm/src/environment/mod.rs`, and
  `crates/gui/farhelm-gui/src/environment_ui.rs`: never compare individual providers, use `matches!` over providers, or
  add wildcard `_` arms in shared code; keep helm provider text in `crates/farhelm-helm/src/environment/` and GUI
  provider wording in `crates/gui/farhelm-gui/src/environment_ui.rs`; never hardcode `"sandbox"`, `"container"`, or
  `"sandbox or container"` outside exhaustive provider homes.
- `efforts/disposable-environments-and-tensorlake-v1.md`:
  - Keep `farhelm-supervisor` completely free of disposable-provider lifecycle logic (do not modify
    `crates/farhelm-supervisor`).
  - Keep wire and agent phase vocabulary (`tensorlake-changing`) unchanged in Step 1a.
  - Do not pull in later Wave 1 steps (main-window billing visibility, Hosts panel display polish, auto-suspend, grouped
    bulk Suspend/Resume/Stop and suspend) or Waves 2–5.
  - Specify provider-neutral behavior in `crates/farhelm-helm/src/environment/CONTRACT.md`, not only in the
    Tensorlake-scoped `CONTRACT/environments-sandbox-sessions.md`.
  - Order the stack so the billed-Stop change lands first without waiting on `Stopped`-host cleanup.
  - Leave `efforts/disposable-environments-and-tensorlake-v1.md` untouched during execution; do not pre-file any
    successor TODO. In the plan report, explicitly answer Step 1a's reassessment questions from the brief (whether every
    Stop- and `Stopped`-dependent decision flows through exhaustive `ProviderKind` policies with no new `place_host()`,
    host-kind, or `state.tensorlake` reads in shared code; whether after tabless Stop, failed Suspend, incomplete
    cleanup, and 20s timeout the user can tell what may still bill and recover safely; whether any path remains where a
    billed session-owned environment stops its agent silently; and recommend the next step or stopping, noting
    `running_cost` was deferred to Step 1b).
- Regular code/spec plans never edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Optionally drop a brief factual pointer note in
  `website/docs-notes.d/` noting that `tensorlake-sandboxes.md`, `stop-restart-resume.mdx`, and `session-list.mdx` need
  updating on the next docs refresh.
- Never edit `plans/` in code PRs.

## Implementation outline and acceptance criteria

### Existing mechanisms to reuse (avoid duplication)

- `ProviderKind` in `crates/farhelm-proto/src/environment.rs` (exhaustive `#[warn(clippy::wildcard_enum_match_arm)]`
  methods beside `asks_before_creating` and `when_status_unanswered`).
- `HelmMarker` and `HelmMarker::ALL` in `crates/farhelm-proto/src/ui_channel.rs` + `crates/farhelm-proto/src/http.rs`
  (generic forwarding in `crates/farhelm-helm/src/ui_channel.rs`; attach Stop-and-suspend headers directly inside
  `crates/farhelm-helm/src/sessions/sandbox.rs::stop_and_suspend` rather than adding wrappers to global
  `lib.rs::http_error`, matching `within_host_reply_bound_marked`, `recipes.rs`, and `provisioning/http.rs`).
- `crates/farhelm-helm/src/sessions.rs::do_stop_session` (untouched shared Stop implementation for `agent_requests.rs`
  and `stop_then_suspend`; enforce the plain-UI-Stop 409 refusal solely in `stop_session`).
- `crates/farhelm-helm/src/environment/mod.rs::suspended_refusal` pattern for `stopped_refusal`.
- `crates/gui/farhelm-gui/src/environment_ui.rs::ProviderUi` (extend for Stop-and-suspend descriptions removing
  `menu.rs`'s duplicate 4-arm `match stops`, bulk Stop exclusion wording, and `Stopped` evidence text).
- One pure Stop-eligibility / unresolved-host classifier in `crates/gui/farhelm-gui/src/session_list/environment.rs`
  (e.g., `StopDisposition::{Plain, StopAndSuspend(Environment), Unresolved(&'static str)}`) shared across `menu.rs`,
  `header.rs`, `stop.rs`, and `bulk.rs` so all four surfaces stay in lockstep.
- `crates/gui/farhelm-gui/src/session_list/environment.rs::read_activity` generalized with
  `exclude_running_for: Option<&str>` (`None` for host/session Suspend; `Some(&target.key)` for `Verb::StopAndSuspend`).
- `crates/gui/farhelm-gui/src/operations.rs`'s host-settlement slot (`Tone` / `host_notices` /
  `environment::forget_settled_notices`) extended with a typed recovery variant (e.g.,
  `Tone::DangerWithSuspend { host }` or an optional `suspend_host: Option<i64>` on `Failure`) so recovery controls clear
  automatically when the host becomes `Suspended` or `Deleting` (even when the session is filtered out of the list) or
  when the next session action starts — without adding a second global store.
- One shared live-checked Suspend helper extracted from `environment::begin_shown` so the row/header recovery button
  does not have to fabricate an `ActionFrame` snapshot.
- `crates/gui/farhelm-gui/src/session_list/bulk.rs::DrawnAction` generalized to
  `unavailable(&self) -> Option<&'static str>` matching `DrawnStart::unavailable`.

### Linear PR stack (4 PRs)

#### PR 1 (`plan/disposable-billing-safe-stop/01-helm-stop-policy-and-markers`): Provider Stop policy, helm plain-Stop 409 guard, and typed Stop-and-suspend markers

- **Code changes:**
  - `crates/farhelm-proto/src/environment.rs`: add `SessionOwnedStop` (`ReplaceWithStopAndSuspend` for `Tensorlake`,
    `AllowPlainStop` for `Podman`) and `ProviderKind::session_owned_stop(self) -> SessionOwnedStop`.
  - `crates/farhelm-proto/src/http.rs` and `crates/farhelm-proto/src/ui_channel.rs`: add two distinct helm-only HTTP
    headers and `HelmMarker` variants (distinct header names so `HelmMarker::ALL` tests set all headers without
    collision):
    - `HelmMarker::StopAndSuspendSuspendFailed` (`STOP_AND_SUSPEND_SUSPEND_FAILED_HEADER` / value)
    - `HelmMarker::StopAndSuspendCleanupIncomplete` (`STOP_AND_SUSPEND_CLEANUP_INCOMPLETE_HEADER` / value) Update
      `HelmMarker::ALL`, `HelmMarker::header`, and the `ui_channel.rs` / `ui_channel_tests.rs` marker pin tests.
  - `crates/farhelm-helm/src/environment/mod.rs`: add provider-worded plain-Stop refusal helper (so `sessions.rs` never
    hardcodes `"sandbox"`) and update module docs to name `SessionOwnedStop`.
  - `crates/farhelm-helm/src/sessions.rs`: in `stop_session` only (never `do_stop_session`), read the host row via
    `hosts::registry_row(&state, key.host).await?`; if `row.is_session_owned()`, fail closed if its environment binding
    is missing or if `binding.provider().session_owned_stop() == SessionOwnedStop::ReplaceWithStopAndSuspend`, returning
    `409 Conflict` directing the caller to Stop and suspend. Keep `do_stop_session`, `agent_requests.rs`
    (`farhelm agent stop`, `R-CH25D` / `R-1K60C`), Podman (`AllowPlainStop`), standalone Tensorlake sandboxes
    (`!is_session_owned`), and ordinary hosts unchanged.
  - `crates/farhelm-helm/src/sessions/sandbox.rs`: have `stop_then_suspend` return a local failure carrying
    `Option<HelmMarker>` so `stop_and_suspend` attaches `StopAndSuspendCleanupIncomplete` (409) when Stop left a cleanup
    notice and skipped Suspend, and attaches `StopAndSuspendSuspendFailed` (preserving the Suspend error's underlying
    status/kind, including `HostBusy` 409 or provider 504) only after a confirmed clean Stop followed by failed Suspend.
    Keep `StopAndSuspendReplyBound` on the 20-second bound 504 and keep Stop failures / unmarked supervisor timeouts
    unmarked. Do not touch `crates/farhelm-helm/src/lib.rs::http_error`.
- **Spec edits in this PR:**
  - `crates/farhelm-helm/src/environment/CONTRACT.md`: add the two new module contract rules (provider-neutral
    `SessionOwnedStop` policy & HTTP `stop_session` 409 refusal, including failing closed when a session-owned row lacks
    a provider binding; typed `HelmMarker` contract for Stop-and-suspend non-success outcomes, cross-referenced from
    `R-G5ZC9`). (`crates/farhelm-proto/CONTRACT.md` and `crates/farhelm-proto/src/gui_api/CONTRACT.md` do not enumerate
    `ProviderKind` static policies or `HelmMarker` variants and need no edit.)
  - `crates/farhelm-helm/src/sessions/CONTRACT.md`: update `R-B2QVC` summary and detail for the HTTP `stop_session` 409
    refusal.
- **Validation:** unit tests in `crates/farhelm-proto`, `crates/farhelm-helm` (`sessions_tests`, `ui_channel_tests`,
  `tensorlake/hosts_tests`), plus `python3 -B scripts/spec-for check`.

#### PR 2 (`plan/disposable-billing-safe-stop/02-gui-stop-and-suspend-recovery`): GUI single-session Stop replacement, unresolved-host withholding, Q1 activity check, and typed recovery

- **Code changes:**
  - `crates/gui/farhelm-gui/src/session_list/environment.rs`:
    - Add one pure `stop_disposition(row, collections)` classifier returning `Plain`, `StopAndSuspend(Environment)`, or
      `Unresolved(&'static str)` (covering `HostLookup::Pending`, `HostLookup::Failed`, `HostLookup::Absent`, and
      `Known(host)` with `is_session_owned && environment.is_none()`).
    - Generalize `read_activity` / `activity_asks` with `exclude_running_for: Option<&str>` so `Verb::StopAndSuspend`
      passes `Some(&target.key)` (excluding only the clicked session's own `Running` status while keeping `Unknown`,
      stale, other sessions, connected host, and non-truncated listing checks intact) and standalone `Suspend` (both
      session Suspend and `crates/gui/farhelm-gui/src/hosts/lifecycle.rs`) passes `None`.
    - Extract a shared live-checked Suspend helper used by both `begin_shown` and the post-Stop recovery button (reads
      fresh host/session state, respects `R-ETMN8` launch wait and `R-DEXZZ` session exclusion, never retries Stop).
    - In `settle`: check `HelmMarker::StopAndSuspendSuspendFailed` and `HelmMarker::StopAndSuspendCleanupIncomplete`
      **before** the HTTP 504 reply-bound branch so a post-Stop Suspend 504 is never confused with either the 20s reply
      bound or an unmarked Stop timeout. Record both markers onto the session's operation key with the host-bound
      `Suspend` recovery metadata (unless `notice_settled` already holds, clearing on `Suspended`/`Deleting` via
      `forget_settled_notices` or on the next session action). Keep `StopAndSuspendReplyBound` 504 as neutral
      uncertainty (`R-KND66` / `R-QNYE5`) with no recovery button, and unmarked Stop failures / supervisor timeouts as
      plain Stop failures (`R-J29DE`) with no recovery button.
  - `crates/gui/farhelm-gui/src/operations.rs` and `crates/gui/farhelm-gui/src/session_list/outcome.rs`:
    - Carry typed post-Stop recovery metadata (`host: i64`, suppressing `"Stop: "` prefix on post-Stop errors) on
      `Failure` / `Tone` so `host_notices()` and `forget_settled_notices()` clear recovery buttons automatically on host
      `Suspended`/`Deleting` even when the session is filtered out.
    - Render the one-click **Suspend** recovery button beside the failure text in `outcome::row_line` (wired in
      `row.rs`) and `outcome::pane_line` / `header_lines` (wired in `header.rs`, omitted on interrupted cards), and
      **not** inside `outcome::menu_line` (`RowMenu` already shows **Suspend** right above it). Disable the recovery
      button while `host_lifecycle_refusal` or `menu::refused` holds, with clear hover help.
  - `crates/gui/farhelm-gui/src/environment_ui.rs`:
    - Provide exhaustive `ProviderUi` wording for Stop-and-suspend tooltips/descriptions (explicitly noting that other
      sessions freeze even when a quiet host proceeds without asking), deleting `menu.rs`'s duplicate 4-arm
      `match stops` and hardcoded `"sandbox or container"` strings.
  - `crates/gui/farhelm-gui/src/session_list/menu.rs` and `crates/gui/farhelm-gui/src/session_list/stop.rs`:
    - Drive row menu Stop rendering and `stop::begin` / dispatch recheck from `stop_disposition`.
    - For `StopAndSuspend(env)`: render **one** **Stop and suspend** danger item in the menu (no separate plain **Stop**
      item, no duplicate between `environment_items` and the Stop slot), disabled while frozen/suspended/busy so the
      suspended row menu mirrors the header (`R-KJ5VF`).
    - For `Unresolved(reason)`: draw **Stop** disabled with `reason` as description/hover help, and refuse at dispatch
      if host metadata became unresolved between draw and click.
    - For `Plain` (ordinary host, standalone sandbox, Podman container): keep existing plain **Stop** (and Podman's
      **Stop and suspend** in the Stop question and row menu).
  - `crates/gui/farhelm-gui/src/session_pane/header.rs`:
    - Reuse `Control::Action(Action::Stop)` when `stop_disposition` is `StopAndSuspend(env)`: label **Stop and suspend**
      at ordinary width and **Stop & suspend** when condensed (preserving `R-57121`'s 650px pane floor with a tunnel
      pill), routing click to `environment::begin_shown(target, true, ...)`.
    - Reconcile `Work::StopAndSuspend` spinner ownership between `environment_button` and `Action::Stop` so the **Stop
      and suspend** button (not **Suspend**) shows `"Stopping…"` while `Work::StopAndSuspend` is in flight.
    - While `Unresolved(reason)`: disable **Stop** with `reason` as hover help and refuse at dispatch.
    - Keep **Suspend** (or filled primary **Resume** while suspended) immediately left of it (`R-WK9P2`, `R-HE14H`).
- **Spec edits in this PR:**
  - `CONTRACT/environments-sandbox-sessions.md`: update `R-5Y41Z`, `R-JNWNQ`, `R-WK9P2`, `R-HE14H`, `R-N0VYH`, `R-CCZG5`
    (with `R-KND66`, `R-QNYE5`, `R-J29DE` verified consistent).
  - `CONTRACT/tensorlake-hosts.md`: update `R-0QQ0X` with the Stop-and-suspend clicked-session carve-out.
  - `CONTRACT/destructive-consent.md`: update `R-HXPNJ` and `R-CR7XB`.
  - `CONTRACT/environments-containers.md`: update `R-BNK7N` so Podman explicitly keeps plain `Stop` alongside
    `Stop and suspend`.
  - `CONTRACT/launcher-flow.md`: update `R-ETMN8` detail for top-bar `Stop and suspend`, post-Stop `Suspend` recovery
    control, and container Stop question.
  - `crates/gui/farhelm-gui/src/store/CONTRACT.md`: update `R-4NHYT` detail and add
    `implements_rules = ["R-QNYE5", "R-CCZG5"]`.
  - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: add the two new module rules (unresolved-host Stop
    withholding/recheck; typed Stop-and-suspend marker branching and recovery clearing).
  - `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`: add `"crates/gui/farhelm-gui/src/desktop"` to `depends`, add
    `"R-ETMN8"` to `implements_rules`, and align header Stop-and-suspend docs if needed.
  - `spec-lore/HISTORY.md`: record maintainer confirmations (`R-SMCM7`) for `R-0QQ0X`, `R-N0VYH`, `R-HXPNJ`, `R-CR7XB`,
    `R-CCZG5`, `R-WK9P2`, `R-HE14H`.
- **Validation:** GUI unit/layout tests (`session_list/environment_tests`, `menu_tests`, `lifecycle_tests`,
  `session_pane/header_tests` including 650px tunnel-pill layout in running and suspended states,
  `session_pane/environment_tests`, `operations_tests`), plus `python3 -B scripts/spec-for check`.

#### PR 3 (`plan/disposable-billing-safe-stop/03-bulk-stop-exclusions`): Exclude billed session-owned environments and unresolved hosts from plain bulk Stop

- **Code changes:**
  - `crates/gui/farhelm-gui/src/environment_ui.rs`: add exhaustive `ProviderUi` bulk-Stop exclusion wording.
  - `crates/gui/farhelm-gui/src/session_list/bulk.rs` and `crates/gui/farhelm-gui/src/session_list/marking.rs`:
    - Use `environment::stop_disposition` in `DrawnAction::capture`, `bulk_lifecycle`, and `confirm_bulk` / `advance`
      live rechecks for `Lifecycle::Stop`.
    - Generalize `DrawnTarget.deletion_refusal` to a general per-target exclusion reason and replace
      `DrawnAction::all_being_deleted()` with `unavailable(&self) -> Option<&'static str>` (matching
      `DrawnStart::unavailable`), collapsing homogeneous vs mixed exclusions into one disabled-button hover help for
      both the marked bar (`marking.rs`) and marked context menu (`marking.rs`).
    - Exclude `StopDisposition::StopAndSuspend(_)` and `StopDisposition::Unresolved(_)` rows from plain bulk `Stop`
      (keeping them out of the bulk Stop question and batch, keeping their marks, and leaving each row its explanation
      line via `leave_line`). Keep ordinary hosts, standalone Tensorlake sandboxes, and Podman containers in plain bulk
      `Stop`.
- **Spec edits in this PR:**
  - `CONTRACT/session-list.md`: update `R-RY01J`.
  - `CONTRACT/destructive-consent.md`: update `R-X4PSX`.
  - `spec-lore/HISTORY.md`: record maintainer confirmation (`R-SMCM7`) for `R-X4PSX`.
- **Validation:** `session_list/bulk_tests` (homogeneous and mixed exclusions, unresolved host, late transition while
  bulk Stop question is open, Podman and standalone sandbox still included), plus `python3 -B scripts/spec-for check`.

#### PR 4 (`plan/disposable-billing-safe-stop/04-stopped-policy-offers-wording`): `Stopped` auto-start policy, Hosts offers fix, provider `Stopped` wording, and TODO removal

- **Code changes:**
  - `crates/farhelm-proto/src/environment.rs`: add `StoppedStartPolicy` (`ManualResume` for `Tensorlake`,
    `AutoStartOnce` for `Podman`) and `ProviderKind::on_stopped(self) -> StoppedStartPolicy`.
  - `crates/farhelm-helm/src/manager.rs`: in `AttemptOutcome::Stopped` (both `self.set_state(HostState::Stopped { .. })`
    sites), decouple `place_connected` (from `binding.handle.place_host()`) from `auto_start` (from
    `binding.provider().on_stopped()`): publish `waiting_for_place: !place_connected` so a `ManualResume` provider never
    publishes `waiting_for_place: true` and never hides **Resume** in the GUI, and spawn the one automatic start only
    when `!stopped.attempted && auto_start && place_connected`.
  - `crates/farhelm-helm/src/environment/mod.rs` and `crates/farhelm-helm/src/sessions.rs`: add
    `environment::stopped_refusal(provider, start_failed)` alongside `suspended_refusal` and replace the hardcoded
    `"the host's container is stopped; use Resume to start it"` in `sessions.rs`; update `environment/mod.rs` module
    docs (`Stopped` auto-start and `stopped_refusal`).
  - `crates/gui/farhelm-gui/src/hosts/offers.rs`: suppress `Update` and `Rerun` on `HostStateView::Stopped` (matching
    `Suspended`, `TensorlakeChanging`, and the helm's existing refusal).
  - `crates/gui/farhelm-gui/src/environment_ui.rs`, `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, and
    `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`: add `ProviderUi::stopped_evidence(waiting_for_place)`,
    dispatch `HostStateView::Stopped` through `phase::host_evidence`, give providerless `phase::evidence` a neutral
    fallback without hardcoding `"Container"`, and switch `session_pane/unavailable.rs`'s `HostStateView::Stopped` arm
    from `phase::evidence` to `phase::host_evidence`.
  - `TODO.md`: remove the completed Step 1a entry together with its `Effort:` and `Plan:` lines (leave
    `efforts/disposable-environments-and-tensorlake-v1.md` untouched).
- **Spec edits in this PR:**
  - `crates/farhelm-helm/src/environment/CONTRACT.md`: update `R-JXX48`. (`crates/farhelm-proto/CONTRACT.md` does not
    enumerate `ProviderKind` static policies and needs no edit.)
  - `crates/farhelm-helm/src/manager/CONTRACT.md`: update `R-SKZ9H` detail.
  - `crates/farhelm-helm/src/provisioning/CONTRACT.md`: update `R-C4QBW` summary and detail to cover `Stopped` and
    `TensorlakeChanging` alongside `Suspended` (resume-first for `Suspended`/`Stopped`; wait-for-operation for
    `TensorlakeChanging`).
  - `crates/gui/farhelm-gui/src/settings/CONTRACT.md`: add `"tensorlake-hosts"` to `implements` so single-file routing
    of `environment_ui.rs` routes `CONTRACT/tensorlake-hosts.md`.
  - `CONTRACT/environments-containers.md`: optionally cross-reference `R-JXX48` from `R-3B3G0` if helpful (keeping
    Podman's confirmed behavior unchanged).
- **Validation:** manager `Stopped` auto-start tests (both `ManualResume` and `AutoStartOnce`), `sessions` refusal text
  tests, `hosts/offers/tests.rs` `Stopped` suppression tests, `hosts/identity/phase/tests.rs` and
  `session_pane/unavailable_tests.rs` `Stopped` wording tests, `python3 -B scripts/todo-picker.py check`, and
  `python3 -B scripts/spec-for check`.

### Acceptance criteria

- On a session-owned Tensorlake sandbox, plain UI **Stop** is gone from the row menu and open-session header (replaced
  by **Stop and suspend** / condensed **Stop & suspend** even with no open terminal tabs), plain HTTP
  `POST /api/sessions/{id}/stop` refuses with 409, and plain bulk **Stop** excludes it with a per-row explanation.
- Unresolved host metadata withholds plain **Stop** across single-session and bulk surfaces with an explanation and
  rechecks live state at dispatch.
- Shared `do_stop_session`, `farhelm agent stop`, Podman containers, standalone Tensorlake hosts, and ordinary hosts
  retain plain **Stop** unchanged.
- `Stop and suspend` excludes only the clicked session's own `Running` status from the host-wide activity check while
  preserving all other host-activity and clicked-session guard checks, and discloses whole-sandbox freezing on the
  control even when a quiet host proceeds without asking.
- All four Stop-and-suspend non-success outcomes branch strictly on typed `HelmMarker`s: both
  `StopAndSuspendSuspendFailed` and `StopAndSuspendCleanupIncomplete` suppress the `"Stop: "` prefix and surface an
  activity-checked **Suspend** recovery button on row and header banner (not duplicated in row menu), clearing on
  `Suspended`, `Deleting`, or next session action; marked 504 shows neutral uncertainty (`R-KND66`/`R-QNYE5`); unmarked
  Stop failures and supervisor timeouts stay plain Stop failures (`R-J29DE`).
- `Stopped` automatic start is driven by `ProviderKind::on_stopped`, `waiting_for_place` reflects place availability
  alone, `hosts/offers.rs` suppresses `Update`/`Rerun` on `Stopped` hosts, and all helm/GUI `Stopped` wording routes
  through exhaustive provider homes.
- All tests and checks selected per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
  `.agents/validation.md` pass (including `python -B scripts/check-test-sleeps.py` for changed Rust tests and
  `python3 -B scripts/spec-for check`), with zero new hardcoded provider branches or nouns in shared code.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, introducing a new persistence layer,
wire protocol bump, recovery state store, or duplicating/generalizing a mechanism the outline did not plan) — or if the
same component requires repeated corrective review rounds — run one fresh-context review at your own model and effort
with this exact charter, supplying the original request, settled decisions, outline, current diff, and proposed
departure:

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

Resolve close reuse-versus-duplication forks within the agreed scope after reassessment and log them as `DECISION`. If a
departure requires expanding scope, weakening a guarantee, or changing an unlisted maintainer-gated rule, block instead.

## PR discipline, conventions, and review gate

- Build the linear stack using the `jjstack` skill on top of `main@origin` (or the plan's own open PRs on resume, never
  another plan's PRs; stay on the step-6 base without rebasing mid-stack or before delivery per
  `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/disposable-billing-safe-stop/01-helm-stop-policy-and-markers`,
  `plan/disposable-billing-safe-stop/02-gui-stop-and-suspend-recovery`,
  `plan/disposable-billing-safe-stop/03-bulk-stop-exclusions`, and
  `plan/disposable-billing-safe-stop/04-stopped-policy-offers-wording`.
- Keep all PRs as drafts; never mark one ready and never merge. Restructure existing PRs in the stack rather than
  stacking fixups on top.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (each PR leaves its own fragment in
  `releasing/changelog.d/`; the plan's `## Release note` section is for release curation, not a PR step), and "Tests and
  validation" (plus `.agents/test-authoring.md`, `.agents/test-evidence.md`, and `.agents/validation.md`).
- **Mandatory per-PR review gate:** Before finishing any PR (and before running that PR's step-8 spec-compliance review
  so code fixes do not invalidate spec review), run a fresh-context **Opus 5.5** agent at **high** effort (launched
  natively or via `$scode-harness-shellout`; do not hardcode a CLI command) with the following charter, supplying the
  executing checkout root, the PR's commit range/bookmark, and a findings file in your scratch directory (plus the full
  text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures):
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address what it finds before moving on.

## Decision logging, unattended fallback, and done criterion

- Log consequential implementation decisions in the working log (`plan/disposable-billing-safe-stop`) with a scannable
  `DECISION` label and the alternatives considered.
- **Unattended execution — never ask questions in conversation (`plans/AGENTS.md`, "Unattended means no questions"):**
  You are running unattended; nobody is watching this conversation. Never ask the maintainer anything in conversation —
  not a direct question, not a harness question prompt, not an optional offer or closing "should I...?" prompt. Every
  fork goes one of two ways: resolve routine implementation choices within the agreed scope and spec rules, log them as
  `DECISION`, and carry on; or, if a required decision can only be made by the maintainer (a material scope change, a
  weakened guarantee, or an unlisted rule change that meets `.agents/spec-compliance-review.md`, "Rules that need the
  maintainer"), block via `plans/.agents/executing.md`, "Executing one plan", step 10 (after cold-reading the Blocked
  question). Put observations, effort reassessment answers, and possible follow-ups in the closing report as statements.
- **Done criterion:** Every PR in the 4-PR stack exists as an open draft PR and has passed its Opus 5.5 high review
  gate, all applicable validation and spec-compliance reviews (steps 8 and 11) and the single final holistic user-facing
  text review (step 11) are complete, and the latest `## Decisions` entry (if any) is satisfied. Delivering the report
  is the executor's closing step (step 11), not part of this goal.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

During execution, run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and resolve follow-ups strictly under `.agents/spec-compliance-review.md`, "Repeating a review" (Tier 0 / Tier 1a / Tier
1b `--since` / Tier 2). Verified local wording, comment, and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks. Any rule change not listed under `### Must change` below that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10).

### Must honor

- `R-48XTJ` (`INTERNALS.md`), `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H` (`crates/farhelm-helm/src/environment/CONTRACT.md`),
  `R-J4KHV`, `R-EF34G`, `R-M46JE` (`crates/farhelm-helm/src/environment/INTERNALS.md`): exhaustive provider dispatch in
  named homes; zero provider comparisons, `matches!` over specific providers, wildcards, or hardcoded provider nouns in
  shared code; add `ProviderKind` static methods only when consumed in this work (`running_cost` stays deferred to Step
  1b).
- `R-S6GA7`, `R-CWTPV`, `R-R73TB` (`INTERNALS.md`), `R-97TAW`, `R-T9M0P`, `R-YFS7C` (`crates/farhelm-helm/CONTRACT.md`),
  `R-VZZNA`, `R-CMWST` (`crates/farhelm-helm/INTERNALS.md`), `R-K9Q1A`
  (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`): server-owned bounded execution; preserve shared `do_stop_session`;
  emit new `StopAndSuspend*` markers solely from helm control flow in `stop_and_suspend` via distinct
  `farhelm_proto::http` headers forwarded by `HelmMarker::ALL`, preserving underlying Suspend error statuses/kinds.
- `R-KJ5VF`, `R-0GZCQ`, `R-765KA`, `R-DA25B`, `R-BN9KY` (`CONTRACT/global.md`): identical behavior and shared state
  across row menu, open-session header, and recovery controls; concrete actionable errors on every failure; never trust
  supervisor error text to steer client branches.
- `R-5MTN3`, `R-399SH` (`crates/farhelm-proto/CONTRACT.md`), `R-RQCY2` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`):
  single-sourced wire types and `SessionStopRequest` guards in `farhelm-proto`; unordered-lane host activity reads.
- `R-BN33Z`, `R-865W8`, `R-A4G88`, `R-F4FQM`, `R-G5ZC9`, `R-YVY2M`, `R-K6QAM`
  (`crates/farhelm-helm/src/environment/CONTRACT.md`): `farhelm-supervisor` stays free of provider lifecycle logic;
  single 20s reply bound on Stop and suspend with `StopAndSuspendReplyBound` distinct from unmarked supervisor Stop
  timeouts; Suspend runs only after clean Stop.
- `R-JEEEJ`, `R-85V5V` (`crates/farhelm-helm/src/sessions/CONTRACT.md`): uniform non-connected host refusals and 20s
  reply bound on eligible plain Stops.
- `R-W3T7H`, `R-KND66`, `R-QNYE5`, `R-J29DE`, `R-0AT2H`, `R-4TF9J`, `R-AM9XZ`, `R-KCWCF`, `R-14BD4`, `R-N6RSX`,
  `R-VX6TW`, `R-39JPZ` (`CONTRACT/environments-sandbox-sessions.md`): whole-sandbox freeze disclosure even on quiet
  hosts; 20s reply-bound neutral uncertainty without inferring clean Stop or auto-retrying; unmarked supervisor timeout
  as Stop failure; no auto-resume; auto-suspend and grouped bulk lifecycle remain deferred.
- `R-48K13`, `R-MQH4Q`, `R-D008V`, `R-HBM0E`, `R-655AB`, `R-XZHA5`, `R-SQRNA`, `R-Y79SG`
  (`CONTRACT/tensorlake-hosts.md`), `R-43KJ4` (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`): standalone Tensorlake
  sandboxes keep plain Stop; recovery Suspend uses ordinary Suspend confirmation and 20s late-failure rules; no
  auto-suspend; `"tensorlake-changing"` wire vocabulary unchanged.
- `R-3B3G0`, `R-0H0EZ`, `R-ESEV3`, `R-D683N`, `R-H5CYA`, `R-27AG8`, `R-XNR62`, `R-DJ308`, `R-ADKGZ`
  (`CONTRACT/environments-containers.md`): Podman keeps `AutoStartOnce`, `AllowPlainStop`, separate `Stopped` state, and
  existing container wording.
- `R-MSEN9`, `R-9BG71`, `R-T55JR`, `R-SBZ3E`, `R-KZ5JW`, `R-0CP42`, `R-BTHWQ`, `R-MVW5B`, `R-G7ACS`, `R-WDCMN`,
  `R-849X5` (`CONTRACT/destructive-consent.md`): clicked-session Stop guards (`refuse_if_tabs_open`,
  `refuse_if_agent_running`, `failed_run`), environment Delete always asks, bulk question rewording/admission/focus
  rules, existing Settings help (`R-0CP42` unchanged under Q1 Option A).
- `R-XDAA9`, `R-3VDST`, `R-YRP81`, `R-7VQSH`, `R-87FAP`, `R-Q4DVY`, `R-JB2D0` (`CONTRACT/session-list.md`): bulk Stop
  visible on marked bar and marked context menu (disabled when all targets excluded), live recheck before queuing,
  excluded rows keep their marks with row explanations, accepted queues unaffected by listing failures.
- `R-1K60C`, `R-NP5JC` (`CONTRACT/agent-cli-core.md`), `R-CH25D`, `R-8WQ9G`, `R-A0TVB`
  (`CONTRACT/agent-cli-environments.md`), `R-1QASV` (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`):
  `farhelm agent stop` and inside-environment agent Stop stay unchanged.
- `R-57121`, `R-81NFE`, `R-3TSBX`, `R-3VXG8`, `R-C4V0D` (`CONTRACT/session-view.md`): 650px top-row floor with tunnel
  pill and keyboard reachability.
- `R-B6ZV0`, `R-94YRK`, `R-PHXYW`, `R-3QQC4`, `R-5EYGS`, `R-2VNK1`, `R-Y0HXW`, `R-DEXZZ`
  (`CONTRACT/sessions-lifecycle.md`), `R-5939G`, `R-P529B`, `R-12H9H`, `R-EQYJ5`, `R-1WSEW`
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), `R-B403W`, `R-JXQ38`, `R-RY5HT`, `R-SFGWP`
  (`crates/gui/farhelm-gui/src/store/CONTRACT.md`), `R-DT3YT`, `R-TS3VJ`, `R-2TZ5M`, `R-CYFE7`, `R-2JEE1`
  (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`), `R-JGQCF`, `R-2ABHP`, `R-EY962`, `R-R9KTJ`
  (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`), `R-YNKQ8`, `R-4PAGG`, `R-M8STH`, `R-R6TZG`, `R-4J7VJ`,
  `R-01W00`, `R-NBDPZ`, `R-B6TC1`, `R-2CZJV`, `R-JPHQX` (`CONTRACT/keyboard-focus.md`,
  `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/hosts-ui.md`).

### Must change

Each edit below is an explicit step in the PR whose code makes the old rule false.

#### Confirmed with the maintainer on the planning questions page (record in `spec-lore/HISTORY.md` per `R-SMCM7`)

- **`R-0QQ0X`** (`CONTRACT/tensorlake-hosts.md`, PR 2 — confirmed Q1):
  - Current: "Suspend asks first unless the host is connected and a complete, fresh listing shows no session working or
    of unknown status (conditions in detail)."
  - Planned: "Suspend asks first unless the host is connected and a complete, fresh listing shows no session working or
    of unknown status (Stop-and-suspend carve-out and conditions in detail)." Detail adds: "For Stop and suspend, the
    clicked session's own Running status does not trigger this confirmation because Stop ends that session first; every
    other session on the host, the clicked session's own Unknown or stale status, a connected host, and a fresh complete
    listing still apply (R-N0VYH)."
- **`R-N0VYH`** (`CONTRACT/environments-sandbox-sessions.md`, PR 2 — confirmed Q1):
  - Current: "Session Suspend reuses the ordinary host Suspend activity check and confirmation."
  - Planned: "Session Suspend reuses the ordinary host Suspend activity check and confirmation; Stop and suspend applies
    the same check while excluding only the clicked session's own Running status." Detail explains that connected host,
    complete fresh listing, all other sessions, clicked session `Unknown`/stale, and open-tab prompts (unless skipped)
    still apply.
- **`R-HXPNJ`** (`CONTRACT/destructive-consent.md`, PR 2 — confirmed Q1):
  - Current: "Skip session confirmations never skips YOLO, host, trash or configuration-import questions, the Restart
    with / Replace with launcher, or the host-wide activity confirmation of environment Suspend and Stop and suspend."
  - Planned: "Skip session confirmations never skips YOLO, host, trash or configuration-import questions, the Restart
    with / Replace with launcher, or the host-wide activity confirmation of environment Suspend and Stop and suspend
    (which excludes only the clicked session's own Running status on Stop and suspend)." Detail adds that Stop and
    suspend's open-tabs question remains subject to Skip session confirmations.
- **`R-CR7XB`** (`CONTRACT/destructive-consent.md`, PR 2 — confirmed Q1):
  - Current: "The off-by-default Skip session confirmations switch skips exactly the listed Stop, Delete, Replace,
    Restart and tab Close prompts (list and exceptions in detail)."
  - Planned: keep summary accurate; add to Detail's Exceptions: "On a session-owned billed environment (where Stop and
    suspend replaces plain Stop), the switch skips only the clicked session's open-tabs question; the host-wide activity
    check of R-HXPNJ still applies."
- **`R-CCZG5`** (`CONTRACT/environments-sandbox-sessions.md`, PR 2 — confirmed Q2):
  - Current: "Stop and suspend completes ordinary Stop before requesting host Suspend; a failed or incomplete Stop means
    the sandbox is not suspended."
  - Planned: "Stop and suspend completes ordinary Stop before requesting host Suspend; incomplete cleanup skips
    suspension and, like a failed Suspend after a clean Stop, offers an activity-checked Suspend recovery control."
    Detail documents the typed helm markers (`StopAndSuspendSuspendFailed` and `StopAndSuspendCleanupIncomplete`), the
    row and open-session header banner **Suspend** recovery button (omitted from the row menu, which already shows
    **Suspend** directly above), fresh host activity consent, and automatic clearing on `Suspended`, `Deleting`, or the
    next session action.
- **`R-WK9P2`** (`CONTRACT/environments-sandbox-sessions.md`, PR 2 — confirmed Q3):
  - Current: "A sandbox session's toolbar offers Suspend immediately left of Stop, with a pause glyph."
  - Planned: "A sandbox session's toolbar offers Suspend immediately left of Stop and suspend (condensed to Stop &
    suspend when narrow so R-57121's 650px floor holds), with a pause glyph."
- **`R-HE14H`** (`CONTRACT/environments-sandbox-sessions.md`, PR 2 — confirmed Q3):
  - Current: "While suspended, Resume is the filled primary control with a play glyph; Stop, Restart and Replace are
    disabled; Clone and Delete stay available."
  - Planned: "While suspended, Resume is the filled primary control with a play glyph; Stop and suspend (condensed to
    Stop & suspend when narrow), Restart and Replace are disabled; Clone and Delete stay available." Detail notes the
    row menu keeps Stop and suspend disabled while suspended to mirror the header (`R-KJ5VF`).
- **`R-X4PSX`** (`CONTRACT/destructive-consent.md`, PR 3 — confirmed Q4):
  - Current: "Bulk Stop rows name the agent and tabs ended (sandbox rows also continued billing); a target shown with no
    tabs carries a separate no-tabs precondition."
  - Planned: "Bulk Stop rows name the agent and tabs ended (eligible container rows also note the container stays
    running; billed session-owned environments and unresolved hosts are excluded from plain bulk Stop); a target shown
    with no tabs carries a separate no-tabs precondition." Detail notes excluded rows stay marked with a row explanation
    and live host state is rechecked at dispatch.

#### Follow directly from the settled behavior and TODO entry

- **`R-5Y41Z`** (`CONTRACT/environments-sandbox-sessions.md`, PR 2):
  - Current: "Plain Stop ends the agent and tabs but keeps the sandbox running and billing; its inline question says so
    and also offers Stop and suspend."
  - Planned: "Session-owned sandboxes replace plain UI Stop with Stop and suspend on every surface (even with no open
    tabs), withhold plain Stop when host ownership or provider is unresolved, and refuse plain UI Stop at the helm;
    single-session agent Stop (R-CH25D) and standalone sandboxes keep plain Stop."
- **`R-JNWNQ`** (`CONTRACT/environments-sandbox-sessions.md`, PR 2):
  - Current: "The sandbox row menu always offers Stop and suspend, so it stays reachable when ordinary confirmations are
    skipped."
  - Planned: "Stop and suspend is the single stop control in both the sandbox row menu and open-session header, whether
    or not ordinary confirmations are skipped."
- **`R-RY01J`** (`CONTRACT/session-list.md`, PR 3):
  - Current: "Bulk Stop and Delete apply to every marked row displayed at acceptance."
  - Planned: "Bulk Delete applies to every marked row displayed at acceptance (except environments being deleted); plain
    bulk Stop applies to every eligible marked row displayed at acceptance, excluding session-owned environments whose
    Stop policy replaces plain Stop and rows whose host ownership or provider is unresolved (exclusions in detail)."
- **`R-BNK7N`** (`CONTRACT/environments-containers.md`, PR 2):
  - Current: "Container suspend controls, card, rows and Stop and suspend follow the sandbox pattern, saying freezing
    frees CPU while memory stays in use on the host."
  - Planned: "Container suspend controls, card, rows and Stop and suspend outcomes follow the sandbox pattern (saying
    freezing frees CPU while memory stays in use on the host), except that containers keep plain Stop alongside Stop and
    suspend (R-D683N)."
- **`R-ETMN8`** (`CONTRACT/launcher-flow.md`, PR 2):
  - Current (detail): names "a sandbox session's row, top bar or Stop question (Stop and suspend)".
  - Planned (detail): names an environment session's row menu, top bar (Suspend, Resume, or Stop and suspend), post-Stop
    Suspend recovery control, and a container's Stop question (Stop and suspend).
- **`R-4NHYT`** (`crates/gui/farhelm-gui/src/store/CONTRACT.md`, PR 2):
  - Current (detail): "The key keeps only the words."
  - Planned (detail): "The key keeps the words and any typed presentation or recovery metadata the completion attaches
    (such as a host-scoped Stop-and-suspend deadline notice or a post-Stop Suspend recovery host id), never raw error
    prose parsed back into branches." Also add `implements_rules = ["R-QNYE5", "R-CCZG5"]` to the module manifest.
- **`R-B2QVC`** (`crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 1):
  - Current: "HTTP Stop defaults omitted tab guard to true and agent guard to allow-stop; desktop sends both explicitly
    (pinning failed run on non-ended direct Errors), Stop-and-suspend shares the request, and helm refuses ended-agent
    plus failed-run together (detail)."
  - Planned: "HTTP Stop defaults omitted tab guard to true and agent guard to allow-stop, refuses session-owned
    environments whose Stop policy replaces plain Stop (and session-owned rows with a missing provider binding) with 409
    Conflict, and refuses ended-agent plus failed-run together; desktop sends both guards explicitly (pinning failed run
    on non-ended direct Errors), and Stop-and-suspend shares the request (detail)." Detail notes `do_stop_session`,
    `farhelm agent stop`, Podman, standalone sandboxes, and ordinary hosts keep plain Stop.
- **New rule (mint ID in PR 1)** (`crates/farhelm-helm/src/environment/CONTRACT.md`, PR 1):
  - Current: no current rule.
  - Planned: "Stop and suspend marks non-success outcomes with distinct helm-only markers:
    StopAndSuspendCleanupIncomplete (409) when Stop left cleanup incomplete and skipped suspension,
    StopAndSuspendSuspendFailed (preserving the Suspend error's status) only after a confirmed clean Stop followed by a
    failed Suspend, and StopAndSuspendReplyBound on the helm's 20-second bound (R-F4FQM); Stop failures and supervisor
    timeouts carry none of these markers." Cross-reference from `R-G5ZC9`.
- **New rule (mint ID in PR 1)** (`crates/farhelm-helm/src/environment/CONTRACT.md`, PR 1):
  - Current: no current rule.
  - Planned: "ProviderKind::session_owned_stop decides exhaustively whether session-owned environments replace plain UI
    Stop with Stop and suspend (ReplaceWithStopAndSuspend for Tensorlake, AllowPlainStop for Podman); plain HTTP POST
    /api/sessions/{id}/stop refuses ReplaceWithStopAndSuspend session-owned hosts (and session-owned rows with a missing
    provider binding, failing closed) with 409 Conflict while leaving do_stop_session, agent Stop, Podman, and
    standalone sandboxes unchanged."
- **New rule (mint ID in PR 2)** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 2):
  - Current: no current rule.
  - Planned: "When a session's host ownership or provider is unresolved (missing, pending or failed host lookup, or
    session-owned without environment metadata), single-session and bulk plain Stop withhold dispatch with an
    explanation and recheck live host state at dispatch."
- **New rule (mint ID in PR 2)** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 2):
  - Current: no current rule.
  - Planned: "Stop-and-suspend non-success outcomes branch solely on typed helm markers (checked before the HTTP 504
    reply-bound branch): StopAndSuspendSuspendFailed and StopAndSuspendCleanupIncomplete suppress the Stop prefix and
    attach an activity-checked Suspend recovery control on the row and open-session header banner (not duplicated in the
    row menu), clearing on Suspended, Deleting or next session action; marked 504 shows neutral uncertainty; unmarked
    timeouts stay plain Stop failures."
- **Manifest fixes**:
  - `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` (PR 2): add `"crates/gui/farhelm-gui/src/desktop"` to
    `depends` and `"R-ETMN8"` to `implements_rules`.
  - `crates/gui/farhelm-gui/src/settings/CONTRACT.md` (PR 4): add `"tensorlake-hosts"` to `implements`.
- **`R-JXX48`** (`crates/farhelm-helm/src/environment/CONTRACT.md`, PR 4):
  - Current: "A Stopped Podman container gets one automatic start while its container host is connected; a failure shows
    its reason and Resume, with no timed retry; a Suspended environment never auto-resumes on any provider."
  - Planned: "Automatic start from Stopped is decided exhaustively by ProviderKind::on_stopped (AutoStartOnce for Podman
    while its place host is connected, ManualResume for Tensorlake); waiting_for_place reflects place availability alone
    so manual-resume providers still offer Resume; a failure shows its reason and Resume with no timed retry, and a
    Suspended environment never auto-resumes on any provider."
- **`R-SKZ9H`** (`crates/farhelm-helm/src/manager/CONTRACT.md`, PR 4):
  - Current (detail): describes `stopped` as Podman's distinct stopped/start-failed state.
  - Planned (detail): describes `stopped` as a provider-policy-governed environment state (`ProviderKind::on_stopped`,
    `waiting_for_place` from place availability alone, `R-JXX48`).
- **`R-C4QBW`** (`crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 4):
  - Current: "Update and setting a host up again are refused for a host shown suspended, before probing and again before
    a confirmed run's preflight; the panel offers neither then." Detail: "The refusal comes with a resume-first
    message."
  - Planned: "Update and setting a host up again are refused for an environment host shown suspended, stopped, or
    changing state, before probing and again before a confirmed run's preflight; the panel offers neither then." Detail:
    "Stopped and suspended refusals come with a resume-first message, and changing-state refusals tell the user to wait;
    the Hosts panel withholds Update and setup/Update reruns in all of those states."

### Planning checklist of concerns

- **`R-3BX7G`** (helm–supervisor wire protocol / hello / streams / stored launches): **No.** `farhelm-supervisor` and
  the helm–supervisor wire protocol are untouched.
- **`R-6D400`** (running terminal/agent hosts, client tags, adoption/replay, snapshots/checkpoints): **No.**
- **`R-RDJKN`** (get.farhelm.io / farhelm.io / feedback): **No.**
- **`R-ZM4W8`** (what survives restart, DB schema, file formats, state layout, stored defaults): **No.**
- **`R-QMPWJ`** (older session / resumed conversation compatibility): **No.**
- **`R-C5698`** (installer / updater / uninstall / release site): **No.**
- **Path-independent concerns:**
  1. Wire / persisted format / snapshot fixtures: **Yes (embedded desktop–helm UI channel only)** — adds two
     `HelmMarker` variants and HTTP headers in `crates/farhelm-proto` (opened `CONTRACT/helm-connection.md`,
     `CONTRACT/global.md` `R-D81RN`/`R-B9WN9`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`, and
     `crates/farhelm-proto/src/gui_api/CONTRACT.md`; desktop embeds same-build helm; pin tests updated in PR 1). **No**
     for helm–supervisor protocol or persisted state.
  2. What survives restart / running session after update: **No** (recovery metadata lives in transient UI-session
     operation state and clears on reset).
  3. Installer / updater / Mac bundle / release site: **No.**
  4. CLI surface agents are taught / what an agent sees: **No** (opened `CONTRACT/agent-cli-core.md` `R-1K60C` and
     `CONTRACT/agent-cli-environments.md` `R-CH25D`, `R-8WQ9G`; `do_stop_session` and `farhelm agent stop` unchanged).
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes (destructive-action consent)** —
     opened `CONTRACT/destructive-consent.md`, `CONTRACT/environments-sandbox-sessions.md`,
     `CONTRACT/environments-containers.md`, `CONTRACT/tensorlake-hosts.md`, `CONTRACT/session-list.md`,
     `CONTRACT/sessions-lifecycle.md`, `CONTRACT/launcher-flow.md`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`; all
     Category 1 / Category 3 consent changes confirmed by the maintainer on Q1–Q4 above.
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** — all per-provider behavior goes
     through `ProviderKind`, `crates/farhelm-helm/src/environment/mod.rs`, or
     `crates/gui/farhelm-gui/src/environment_ui.rs`.

## Release note

No release note needed.
