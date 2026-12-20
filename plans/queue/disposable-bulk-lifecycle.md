# Plan: Grouped bulk Suspend, Resume, and Stop and suspend

## Dependencies

Run only after `unify-session-action-availability.md` and `disposable-visibility-and-vocab.md` have landed on `main`
(`(after unify-session-action-availability.md, disposable-visibility-and-vocab.md)` in `plans/queue/INDEX.md`). This
plan builds on `session_list/availability.rs` from `unify-session-action-availability.md` and on `EnvironmentChanging`,
`ProviderUi`, and retired `HostView.tensorlake` from `disposable-visibility-and-vocab.md`.

## Goal

Deliver Step 1d of the disposable-environments and Tensorlake v1 effort: add grouped bulk **Suspend**, **Resume**, and
**Stop and suspend** to the session list's marked bar and combined marked context menu, backed by a new grouped helm
route `POST /api/hosts/{id}/stop-and-suspend` and existing per-host `/suspend` and `/resume` routes.

The original `TODO.md` request (under `## Plan follow-ups`):

> Step 1d: grouped bulk Suspend, Resume, and Stop and suspend. Part of finishing Wave 1 in one planning sitting (queue
> ahead of 1c; order `(after 1b)` if 1b's shared type renames would cause rebase churn). Support bulk lifecycle actions
> in the session list (updating R-KCWCF's bulk half while keeping its template half until Wave 3) and offer grouped
> **Stop and suspend** for billed rows while keeping them out of plain bulk **Stop**. Group marked sessions by
> environment host, explain mixed selections before dispatch (which sessions stop, which other sessions freeze, and
> which rows are skipped), ask host-wide activity consent once per host (covering unmarked sessions), Suspend/Resume
> once per host, and for grouped Stop and suspend have the helm complete every selected Stop on a host cleanly before
> suspending once (withholding Suspend on any host with a refused, incomplete, or unresolved Stop while keeping other
> hosts independent). Reconcile R-X4PSX, R-G7ACS, R-RY01J, and R-YRP81, and route shared bulk and collective wording
> through `environment_ui.rs`.

### Acceptance criteria

- New helm route `POST /api/hosts/{id}/stop-and-suspend` (`HostStopAndSuspendRequest` / `HostStopAndSuspendOutcome` in
  `crates/farhelm-proto/src/session_requests.rs`, `#[serde(deny_unknown_fields)]`, `Lane::Unordered`) performs upfront
  admission before stopping any session: non-empty `sessions`, unique canonical session IDs resolving to `{id}`
  (`resolve_session_ref`, `R-RZCKS`, `R-15NM7`), session-owned host with `environment_binding()`, connected host
  (`R-85V5V`, 409 naming state), and valid `SessionStopRequest` on every target (`R-B2QVC`).
- Past admission, `POST /api/hosts/{id}/stop-and-suspend` runs selected Stops sequentially on the host (continuing
  remaining selected Stops on that host even if an earlier Stop fails) and calls `environment::lifecycle::change` once
  iff every selected Stop finishes cleanly (`notice.is_none()`). Returns HTTP 200 `HostStopAndSuspendOutcome` with
  `HostSuspendOutcome::{Suspended, SkippedStopFailed, SkippedCleanupIncomplete, Failed { error }}` (where
  `SkippedStopFailed` strictly outranks `SkippedCleanupIncomplete` when a host has both), wrapped in one 20-second
  `within_host_reply_bound_marked(..., HelmMarker::StopAndSuspendReplyBound)` bound that explicitly logs every
  non-`Suspended` outcome so late failures after 20 seconds reach the helm log (`R-SQRNA`, `R-7K26T`).
- Single-session `POST /api/sessions/{id}/stop-and-suspend` (`stop_then_suspend`) stays its own 35-line route preserving
  `R-8SEYK` unchanged; no disjoint third lock map is added to `ConnectionManager` (leaving auto-suspend inhibition to
  Step 1c).
- Marked bar and combined marked context menu show applicable bulk **Stop and suspend**, **Suspend**, and/or **Resume**
  whenever at least one displayed marked row is an eligible session-owned environment (both Tensorlake sandboxes and
  Podman containers; standalone Tensorlake hosts stay excluded). When every non-retired displayed mark is a billed
  sandbox (0 plain-Stop targets and 0 unresolved hosts), disabled plain **Stop** is hidden on **both** the marked bar
  and the combined marked menu (staying visible and disabled when unresolved hosts remain, `R-X4PSX`, `R-RY01J`).
- Bulk **Resume** never asks (mixed selections run immediately, writing per-row skip lines and keeping skipped rows'
  marks). Bulk **Suspend** and **Stop and suspend** run parallel unordered `GET /api/sessions?host=<id>` activity reads
  per unique eligible host and open one combined 620 px host-grouped rewordable modal whenever any row is skipped, any
  host is active/uncertain, or an unskipped open-tabs trigger applies. Quiet homogeneous selections (including unmarked
  confirmed-`Idle` sessions, matching `R-0QQ0X`) dispatch silently; when the modal _does_ open, every unmarked session
  on every included host is listed so the user sees everything that freezes.
- `exclude_running_for` in grouped Stop and suspend exempts only the fresh `Running` status of eligible marked sessions
  being stopped on that host (excluding skipped rows and rows whose frozen `SessionStopRequest` carries
  `refuse_if_agent_running: true`). `Skip session confirmations` skips only open-tabs triggers — never host-wide
  activity consent or mixed-selection disclosure.
- If any marked row on a multi-session host is locally busy (`menu::refused` / `Operations::hold` fails), the entire
  host is withheld with not-started notes while unrelated hosts proceed.
- `bulk_environment.rs` plugs into `bulk.rs`'s single `Bulk.question` slot and `R-Q4DVY` batch-completion path, freezes
  per-row `SessionStopRequest` guards at press/reword, rechecks `host_lifecycle_refusal`/`Marks`/host phase after async
  reads and at dispatch, respects moved-on `focus::Mark` (`R-V4P1S`), closes the modal if all hosts narrow away, and
  records withheld-Suspend notes on cleanly-stopped `SkippedStopFailed` siblings without a misleading `"Stop: "` prefix
  (`R-0GZCQ`, `R-CCZG5`).
- Marks follow `R-Q4DVY` uniformly: skipped/excluded rows keep their marks; admitted rows clear their marks when the
  batch finishes (unless a newer marking choice occurred).
- All provider-specific bulk/collective wording lives in `crates/gui/farhelm-gui/src/environment_ui.rs`.
- Effort reporting: in the plan report, state what was learned and recommend how much of
  `efforts/disposable-environments-and-tensorlake-v1.md` to take on next (or whether to stop), leaving the brief and any
  new TODOs to maintainer review. Remove the Step 1d `TODO.md` entry in PR 3.

## Decisions already made

All product and Category 1 consent decisions settled by the maintainer on 2026-12-20:

- **Marked bar & combined marked menu (Option A):** Adaptive controls; hide disabled plain **Stop** on both surfaces
  when every non-retired displayed mark is a billed sandbox (0 plain targets and 0 unresolved hosts), while keeping
  disabled plain Stop when unresolved hosts remain.
- **Podman containers in bulk Stop and suspend:** **Yes** — Podman session-owned containers (`AllowPlainStop`) are
  eligible for bulk Stop and suspend alongside plain bulk Stop (matching single-session `R-BNK7N`, `R-D683N`).
- **Confirmation modal trigger (Option A):** Mixed **Resume** runs immediately with per-row skip lines (Resume never
  asks); bulk **Suspend** and **Stop and suspend** open the single combined 620 px host-grouped modal on mixed
  selections (any skipped row), active/uncertain hosts, or unskipped open-tabs triggers.
- **Unmarked `Idle` sessions on quiet hosts:** Match single-session `R-0QQ0X` (silent when all unmarked sessions are
  confirmed `Idle` and no other trigger fires; whenever the modal opens for any reason, list all unmarked sessions that
  will freeze).
- **Category 1 destructive-consent rules:** Approved updates to `R-0QQ0X`, `R-N0VYH`, `R-CR7XB`, `R-HXPNJ`, `R-BTHWQ`,
  `R-MVW5B`, `R-X4PSX`, and `R-G7ACS` (exact texts in `## Spec compliance` → `### Must change`).
- **Partial Stop failure within a multi-session host:** Continue stopping remaining selected sessions on that host while
  withholding Suspend (no one-click Suspend recovery button; cleanly-stopped siblings get unprefixed withheld-Suspend
  explanation; other hosts stay independent).
- **Locally busy marked sibling on a multi-session host:** Withhold dispatch for that entire host with not-started
  notes; unrelated hosts proceed.
- **Marks on failed admitted rows:** Keep `R-Q4DVY` uniform (skipped rows keep marks; admitted rows clear marks on
  completion).
- **No third lock map in `ConnectionManager` (planning scope review):** Keep single-session `stop_then_suspend` separate
  from the grouped route and defer cross-window Stop-loop / auto-suspend inhibition to Step 1c rather than adding an
  uncoordinated third lock map beside `provision_locks`.
- **Per-PR review gate:** Single fresh-context agent with the general review charter on **Opus 5.5 high**.
- **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request and maintainer decisions:** Verbatim Step 1d `TODO.md` entry; effort brief constraints in
  `efforts/disposable-environments-and-tensorlake-v1.md`; all ten maintainer decisions recorded above.
- **Binding repository constraints:** `AGENTS.md` ("Code rules", "Tests and validation", "Changelog fragments", "TODO.md
  and FLAKES.md"); `efforts/AGENTS.md`; `plans/AGENTS.md` and `plans/.agents/executing.md`; `farhelm-supervisor`
  untouched (`R-PHRDP`); exhaustive provider dispatch (`R-48XTJ`, `R-C2J4H`); full rule set in `## Spec compliance`.
- **Planner-proposed implementation choices:** 3-PR stack (helm/proto → GUI grouped engine → marked bar/menu + specs);
  placing new GUI-helm HTTP body types in `crates/farhelm-proto/src/session_requests.rs` (`gui_api`-owned); keeping a
  thin single-host `read_activity` wrapper so `hosts/lifecycle.rs` and single-session `environment.rs` stay low-churn
  while adding flat `read_host_activity` returning unmarked session details even for quiet hosts; generalizing
  `Bulk.question` into an enum (`Lifecycle(Asked)` | `Environment(AskedEnv)`) and reusing `Batch` / `finish_batch` mark
  pruning, `environment::Verb`, `Work::{Suspend, Resume, StopAndSuspend}`, `Operations::hold`, and
  `environment::Reading`.

### Existing mechanisms reused

- **Helm:** `do_stop_session`, `environment::lifecycle::change`, `within_host_reply_bound_marked`,
  `HelmMarker::StopAndSuspendReplyBound`, `resolve_session_ref`, `route_active_session` non-connected check,
  `cancellable` router registration (`crates/farhelm-helm/src/lib.rs`, `R-TPNGF`).
- **GUI:** `Bulk.question`, `reconcile_bulk_question`, `Batch` / `finish_batch`, `prompt::ask_rewordable`,
  `environment::Verb`, `environment::Reading`, `environment::read_activity` (generalized via `read_host_activity`),
  `Operations::hold` / `start` / `read_unordered`, `Work::{Suspend, Resume, StopAndSuspend}`,
  `Tone::{Notice, RecoverSuspend, Danger}`, `session_list/availability.rs` per-row classifiers (not blindly
  single-session `is_available()` on `row.stale`, keeping bulk Stop-and-suspend's failed-refresh unresolved check
  aligned with `R-M9ES0` and bulk Suspend/Resume aligned with `R-KJ5VF`), `focus::Mark`, and `ProviderUi` in
  `environment_ui.rs`.

### 3-PR stack

1. **`plan/disposable-bulk-lifecycle/01-helm-grouped-stop-and-suspend`**
   - Add `HostStopAndSuspendRequest`, `HostStopSessionTarget`, `HostStopAndSuspendOutcome`, `HostStopSessionResult`, and
     `HostSuspendOutcome::{Suspended, SkippedStopFailed, SkippedCleanupIncomplete, Failed { error }}` in
     `crates/farhelm-proto/src/session_requests.rs` (`#[serde(deny_unknown_fields)]`, re-exported from `farhelm_proto`).
   - Register `POST /api/hosts/{id}/stop-and-suspend` in `crates/farhelm-helm/src/lib.rs` (beside `/suspend` and
     `/resume` in `cancellable`, documenting server-owned task cancellation per `R-TPNGF`).
   - Implement `stop_sessions_then_suspend` in `crates/farhelm-helm/src/sessions/sandbox.rs` (keeping single-session
     `stop_then_suspend` untouched):
     - Upfront admission checks before stopping any session: non-empty, no duplicate IDs, every ID resolves via
       `resolve_session_ref` to path `{id}`, host is session-owned with `environment_binding()`, host is connected
       (`R-85V5V`, 409 naming state), and every `SessionStopRequest` satisfies
       `!(failed_run.is_some() && refuse_if_agent_running)` (`R-B2QVC`).
     - Sequential `do_stop_session` loop over all targets on that host, continuing remaining Stops even if one fails.
     - Determine `HostSuspendOutcome`: if any Stop failed → `SkippedStopFailed` (strictly outranking
       `SkippedCleanupIncomplete` when both occur on the same host); else if any Stop returned `notice: Some(_)` →
       `SkippedCleanupIncomplete`; else call `environment::lifecycle::change(state, host, false)` once → `Suspended` or
       `Failed { error }`.
     - Wrap in `within_host_reply_bound_marked(..., HelmMarker::StopAndSuspendReplyBound)` and explicitly log every
       non-`Suspended` HTTP 200 outcome so late failures after 20 seconds always reach the helm log (`R-SQRNA`,
       `R-7K26T`).
   - Update `crates/farhelm-proto/src/gui_api/CONTRACT.md` (new rule for grouped HTTP shapes),
     `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-BN33Z`, `R-F4FQM`, `R-G5ZC9`, `R-8SEYK`, new grouped route
     rule, and manifest `implements_rules` adding `"R-RZCKS"` and `"R-15NM7"` so editing `sessions/sandbox.rs` alone
     routes the session-identity rules it enforces), and `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-B2QVC`). Add
     proto decode/round-trip and helm unit/integration tests. Add changelog fragment.
2. **`plan/disposable-bulk-lifecycle/02-gui-bulk-environment-engine`**
   - Generalize `crates/gui/farhelm-gui/src/session_list/environment.rs` with flat
     `read_host_activity(host, exclude_running_for: &HashSet<String>, ...)` returning
     `{ asks: bool, unmarked_sessions, uncertain_reason }` (never discarding unmarked session info on quiet hosts),
     keeping thin single-host `read_activity` wrapper so `crates/gui/farhelm-gui/src/hosts/lifecycle.rs` and
     single-session `environment.rs` keep working cleanly.
   - Add `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs` and wire into `bulk.rs`:
     - Generalize `Bulk.question` into `Lifecycle(Asked)` | `Environment(AskedEnv)` so `bulk_question_open`,
       `reconcile_bulk_question`, `marks.touch()`, and `R-WDCMN` focus-to-`count_focus` enforce mutual exclusion across
       all bulk questions. Share `Batch` / `finish_batch` revision-checked `R-Q4DVY` mark pruning.
     - Group displayed marked rows by `row.host` in display order. Classify eligibility aligned with single-session
       controls (`R-KJ5VF`, `R-M9ES0`): standalone Tensorlake hosts (`!is_session_owned`), ordinary hosts, retired rows,
       incompatible phase, `EnvironmentChanging`, `Deleting`, and `host_lifecycle_refusal` are skipped; failed-refresh
       retained `HostView`s are skipped for Stop and suspend (`StopDisposition::Unresolved`) but remain eligible for
       Suspend/Resume (forcing `Uncertain` confirmation on Suspend).
     - Guard re-entry while `environment::Reading` is active. Capture press-time `focus::Mark::take(cx)` (`R-V4P1S`) and
       frozen `SessionStopRequest` guards (`R-5939G`, `R-9BG71`). For `exclude_running_for`, include only eligible
       marked rows on that host whose frozen request has `refuse_if_agent_running == false`.
     - After parallel unordered `GET /api/sessions?host=<id>` reads settle, clear `environment::Reading`, recheck
       `host_lifecycle_refusal`, host phase, and `Marks` (respecting moved-on `Mark`), and either dispatch immediately
       (quiet homogeneous Suspend/Stop-and-suspend, or any Resume — with per-row skip lines on mixed Resume) or open the
       620 px centered rewordable modal (`prompt::ask_rewordable`, `.scroll_stop`, `.keeps_focus_on_empty_click()`,
       initial focus on the confirming button or Cancel when disabled per `R-YNKQ8`, all untrusted strings via
       `HostText`/`HostSentence`).
     - `reconcile_bulk_question` narrows drop-only from pushed store while keeping the fetched activity snapshot,
       rewords on any host/target/`failed_run`/`agent_ended`/tab change (`R-5939G`, `R-G7ACS`), and closes the modal if
       zero eligible hosts remain (`R-0Q647`).
     - At dispatch, recheck `host_lifecycle_refusal` (`R-ETMN8`) and acquire `Operations::hold` on all eligible marked
       rows of each host; if any marked row on a host is locally busy, release that host's acquired holds and record
       not-started notes across that host's marked rows while unrelated hosts dispatch concurrently (one request per
       host, `R-YRP81`).
     - Outcome settlement:
       - Bulk Suspend/Resume: `200` clears, `504` forgets (`operations.forget`), failure records `Suspend:`/`Resume:` on
         each marked row of that host.
       - Bulk Stop and suspend: `504` + `StopAndSuspendReplyBound` records neutral `Tone::Notice { host }` on each
         marked row of that host; unmarked `504`/non-200 error records Stop failure; structured `200`
         `HostStopAndSuspendOutcome` records `Tone::RecoverSuspend { host }` on `SkippedCleanupIncomplete` and
         clean-Stop + `Failed`, and on `SkippedStopFailed` records `"Stop: ..."` on rows whose Stop failed, surfaces any
         sibling's `notice: Some(...)` cleanup notice alongside the withheld-Suspend explanation (still without a
         Suspend recovery button, `R-PHXYW`, `R-0GZCQ`), and records the unprefixed withheld-Suspend explanation via
         `Tone::Notice { host }` on cleanly-stopped siblings (`R-0GZCQ`, `R-CCZG5`, `R-VFSWX`).
   - Add comprehensive GUI tests in `crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs`. Add changelog
     fragment.
3. **`plan/disposable-bulk-lifecycle/03-marked-bar-menu-and-specs`**
   - Parameterize one `DrawnEnvAction` by `environment::Verb` in `crates/gui/farhelm-gui/src/session_list/marking.rs`
     and wire bulk **Stop and suspend**, **Suspend**, and **Resume** onto both the marked bar and the combined marked
     context menu (`R-XDAA9`, `R-RY01J`, `R-3VDST`, `R-KJ5VF`), omitting disabled plain **Stop** on both surfaces when
     every non-retired displayed mark is a billed environment (0 plain targets and 0 unresolved hosts; keeping disabled
     plain Stop when unresolved hosts remain, `R-X4PSX`), updating plain bulk Stop's skipped-row wording to point billed
     rows to bulk **Stop and suspend**, and routing all provider-neutral collective/caveat copy through
     `crates/gui/farhelm-gui/src/environment_ui.rs` (`R-48XTJ`, `R-C2J4H`, `R-BNK7N`).
   - Apply all remaining product and GUI spec edits in `## Spec compliance` → `### Must change` (plus
     `spec-lore/HISTORY.md` maintainer confirmations per `R-SMCM7`), update marking/bar/menu/golden tests (and
     `crates/gui/farhelm-gui/tests/goldens.txt` if rendered scenes changed), optionally leave a brief pointer note in
     `website/docs-notes.d/` (never edit `website/src/content/docs/`), add changelog fragment, and remove the Step 1d
     `TODO.md` entry.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new lock map in
`ConnectionManager`, unifying single-session `stop_then_suspend` into the grouped wire contract, or adding a second
independent bulk question slot), run a fresh-context review at the executing session's own model and effort with this
charter:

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
- **Resume protocol:** Resolve the plan's working log via `cargo xtask records path plan/disposable-bulk-lifecycle`
  (`plans/.agents/outside-files.md`, "Files outside the repository") and invoke `agent-resumeable` with that directory's
  `log.md`. If `log.md` already exists, cross-check it against GitHub PRs and VCS state per
  `plans/.agents/executing.md`, "Executing one plan", step 7, before continuing.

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
status file `farhelm-plan-disposable-bulk-lifecycle-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/<slug>` record directory). Watch the
executing checkout root, `$HOME`, `/tmp`, the status file's directory, your scratch directory, and any extra
build/workspace filesystem you create, following `scode-build-goal`'s Resource watchdog rules for your harness.

## PR discipline and conventions

- Use `jjstack` per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 9: base on `main@origin` (or the
  plan's own open PRs on resume), bookmarks `plan/disposable-bulk-lifecycle/01-helm-grouped-stop-and-suspend`,
  `02-gui-bulk-environment-engine`, and `03-marked-bar-menu-and-specs`, drafts only (never mark ready, never merge),
  never rebase onto `main@origin` mid-run or before delivery, and restructure in place rather than stacking fixup PRs.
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

All three draft PRs (`01` through `03`) exist on GitHub, satisfy all acceptance criteria and the latest `## Decisions`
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

- `R-48XTJ` (`INTERNALS.md`), `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`, `R-QDM1V`, `R-WC0FH`, `R-JXX48`, `R-QHKRK`
  (`environment/CONTRACT.md`, `environment/INTERNALS.md`): Exhaustive provider dispatch in `ProviderKind`,
  `crates/farhelm-helm/src/environment/`, and `crates/gui/farhelm-gui/src/environment_ui.rs`; no disjoint lock map.
- `R-S6GA7`, `R-CWTPV`, `R-R73TB`, `R-7NVTN` (`INTERNALS.md`), `R-97TAW`, `R-TPNGF`, `R-448M9`, `R-PPPBX`, `R-JC44E`,
  `R-ZAP99`, `R-YFS7C`, `R-CMWST`, `R-DDPSF`, `R-3FF5Q` (`farhelm-helm/CONTRACT.md`, `INTERNALS.md`): Server-owned task
  under `within_host_reply_bound_marked` documented at registration; typed outcome/error mapping without prose parsing.
- `R-85V5V`, `R-JEEEJ`, `R-86HKJ`, `R-TD4PH`, `R-9J13N` (`sessions/CONTRACT.md`, `INTERNALS.md`), `R-RZCKS`, `R-CD77R`,
  `R-15NM7` (`CONTRACT/session-identity.md`): Upfront connected-host refusal (409 naming state) and full
  `resolve_session_ref` validation matching path `{id}` before stopping any session.
- `R-SQRNA` (`CONTRACT/tensorlake-hosts.md`), `R-7K26T` (`environment/CONTRACT.md`), `R-X0VQ2` (`CONTRACT/global.md`):
  Explicitly log every non-`Suspended` HTTP 200 `HostStopAndSuspendOutcome` so late failures after 20 s reach the helm
  log.
- `R-KJ5VF`, `R-0GZCQ`, `R-2N1JJ`, `R-CZJE4` (`CONTRACT/global.md`): Single-session/bulk eligibility consistency
  (including failed-refresh retained hosts), actionable errors with no misleading `"Stop: "` prefix on cleanly-stopped
  siblings, and per-host independence.
- `R-5MTN3`, `R-CHFBM`, `R-C8037`, `R-AF06S` (`farhelm-proto/CONTRACT.md`), `R-YYTPX`, `R-RQCY2`, `R-24ZQS`, `R-D243J`,
  `R-NK265`, `R-6QE7B` (`gui_api/CONTRACT.md`): Strict shared types in `farhelm-proto/src/session_requests.rs` on
  `Lane::Unordered` via `ApiPath`.
- `R-MSEN9`, `R-9BG71`, `R-T55JR`, `R-SBZ3E`, `R-WDCMN`, `R-849X5` (`CONTRACT/destructive-consent.md`): Freeze
  `SessionStopRequest` guards at press/reword; keep marks on Cancel/Escape; focus marked count on Confirm; never lock
  bulk buttons on unrelated work.
- `R-W3T7H`, `R-QNYE5`, `R-J29DE`, `R-4S0RT`, `R-4TF9J`, `R-ZCW1J`, `R-0AT2H`, `R-5Y41Z`
  (`CONTRACT/environments-sandbox-sessions.md`): Resume never asks; `Deleting` excluded; unmarked 504 stays Stop
  failure; `504` + `StopAndSuspendReplyBound` records neutral `Tone::Notice { host }`.
- `R-DJ308`, `R-H5CYA`, `R-0H0EZ`, `R-6BR2C`, `R-SKATX` (`CONTRACT/environments-containers.md`): Retired containerized
  sessions stay Delete-only; Stopped never labelled Suspended.
- `R-MCT2Z`, `R-NJQ00`, `R-DEXZZ`, `R-FYHV7`, `R-B6ZV0`, `R-PHXYW`, `R-Y0HXW`, `R-2VNK1`, `R-VZ9N7`
  (`CONTRACT/sessions-lifecycle.md`): Sibling `Operations::hold` enforces per-session exclusion while leaving unrelated
  sessions/hosts interactive; `do_stop_session` unchanged.
- `R-PTEYX`, `R-83Z5B`, `R-14JB5`, `R-N7VQZ`, `R-7VQSH`, `R-JB2D0`, `R-0CXN2`, `R-0R196`, `R-0SXN6`, `R-5MDE7`,
  `R-H7KEC`, `R-YDSK5` (`CONTRACT/session-list.md`): Displayed marks only; accepted work neither cancelled nor widened
  by filters; unrelated hosts interactive; retired excluded.
- `R-48K13`, `R-8HXRD`, `R-MQH4Q`, `R-D008V`, `R-HBM0E`, `R-655AB`, `R-6HA0W`, `R-8AHAF`, `R-XZHA5`, `R-Y79SG`,
  `R-5A7X4`, `R-B4C16` (`CONTRACT/tensorlake-hosts.md`), `R-S5M76` (`CONTRACT/durability-and-upgrades.md`), `R-EMX7P`,
  `R-V1P6N`, `R-AJH9F`, `R-N7GHQ`, `R-AHFM9` (`CONTRACT/host-operation-waits.md`), `R-1K60C`
  (`CONTRACT/agent-cli-core.md`), `R-PHRDP` (`CONTRACT/security.md`): Reuse existing `/suspend` and `/resume` untagged;
  `farhelm-supervisor` and `farhelm agent stop` untouched.
- `R-X9EF2` (`CONTRACT/launcher-flow.md`): A launch targeting one host does not block bulk environment actions on
  unrelated hosts.
- `R-07RYQ` (`CONTRACT/security.md`), `R-RAYAX` (`prompt/CONTRACT.md`), `R-BHA03` (`components/CONTRACT.md`): Render all
  host/session/recipe/error text in the combined modal via `HostText`/`HostSentence`.
- `R-8E0C9`, `R-V4P1S`, `R-YNKQ8`, `R-FSJA7`, `R-1Q5TH`, `R-RPNXY`, `R-DK175`, `R-W4PPP`, `R-A06TZ`, `R-R6TZG`
  (`CONTRACT/keyboard-focus.md`), `R-4J7VJ`, `R-01W00`, `R-SWD0C` (`CONTRACT/desktop-chrome-and-ui.md`): Press-time
  `focus::Mark`, moved-on suppression after async reads, initial focus on the confirming button (or Cancel when
  disabled, `R-YNKQ8`), 620 px keyboard-trapped modal with `.scroll_stop` and `.keeps_focus_on_empty_click()`.
- `R-12H9H`, `R-M9ES0`, `R-5939G` (`session_list/CONTRACT.md`), `R-2JEE1`, `R-CYFE7`, `R-4V48E`, `R-45WFZ`, `R-16YDR`
  (`prompt/CONTRACT.md`), `R-1ASHS`, `R-6HJWY`, `R-TS3PM`, `R-1ZM6T`, `R-51X61`, `R-RY5HT`, `R-SFGWP`, `R-4NHYT`,
  `R-B756T`, `R-V608W`, `R-JT80P`, `R-XTSRJ` (`store/CONTRACT.md`): Raw supervisor status in activity check; reword on
  `failed_run`/`agent_ended` changes even when words match; reuse `Work::{Suspend, Resume, StopAndSuspend}` and branch
  strictly on typed outcomes and `HelmMarker`.

### Must change

**Maintainer-confirmed rule changes (confirmed on 2026-12-20; record confirmations in `spec-lore/HISTORY.md` per
`R-SMCM7`):**

1. **`R-0QQ0X`** (`CONTRACT/tensorlake-hosts.md`) & **`R-N0VYH`** (`CONTRACT/environments-sandbox-sessions.md`) (PR 3):
   - **Current text:** Stop and suspend excludes only the clicked session's fresh `Running` status from the host
     activity check (`R-N0VYH` summary: "Session Suspend uses the host Suspend activity check and confirmation. Stop and
     suspend excludes only the clicked session's fresh Running status from that check; Unknown/stale status and other
     sessions still prompt.").
   - **Planned new text:** Extend the carve-out so grouped bulk Stop and suspend excludes only the fresh `Running`
     status of the eligible marked sessions being stopped on that host (excluding skipped rows and rows sent with
     `refuse_if_agent_running`). Unknown or stale status (even on selected sessions), every unmarked/other session
     (matching single-session quiet handling for confirmed-`Idle` unmarked sessions), and the connection and listing
     checks still count.
2. **`R-CR7XB`** & **`R-HXPNJ`** (`CONTRACT/destructive-consent.md`) (PR 3):
   - **Current text:** `R-CR7XB` detail: "Where Stop and suspend replaces plain Stop on a billed session-owned
     environment, the switch skips only the clicked session's open-tabs question." `R-HXPNJ` summary: "Skip session
     confirmations never skips YOLO, host, trash or configuration-import questions, the Restart with / Replace with
     launcher, or the host-wide activity confirmation of environment Suspend and Stop and suspend. Only Stop and suspend
     excludes the clicked session's own Running status."
   - **Planned new text:** For single-session and grouped bulk Stop and suspend, `Skip session confirmations` skips only
     the open-tabs trigger; it never skips host-wide activity confirmation or mixed-selection disclosure. Update
     `R-HXPNJ` to list mixed-selection disclosure as never skipped and reflect the grouped marked-stopped-sessions
     carve-out.
3. **`R-BTHWQ`**, **`R-MVW5B`**, & **`R-G7ACS`** (`CONTRACT/destructive-consent.md`) (PR 3):
   - **Current text:** Cover only flat per-row bulk Stop and Delete questions.
   - **Planned new text:**
     - `R-BTHWQ`: Bulk Resume never asks (mixed selections dispatch immediately with per-row skip lines); bulk Suspend
       and Stop and suspend ask once in a combined host-grouped modal whenever rows are skipped, any host is active or
       uncertain, or an unskipped open-tabs trigger applies (tabs trigger skippable; activity and mixed disclosure never
       skipped).
     - `R-MVW5B`: Bulk environment lifecycle questions group eligible targets by environment host (marked sessions
       stopped, unmarked sessions frozen — listed for every included host whenever the modal opens — activity warnings,
       provider billing/memory caveat) plus a Skipped rows section naming why each skipped row keeps its mark.
     - `R-G7ACS`: Host/target/guard changes (`failed_run`, `agent_ended`, tabs, `host_lifecycle_refusal`, phase,
       activity/skipped disclosure) reword the host-grouped modal in place, narrow drop-only (never adding targets), and
       close the modal if zero eligible hosts remain.
4. **`R-X4PSX`** (`CONTRACT/destructive-consent.md`), **`R-XDAA9`**, **`R-RY01J`**, **`R-3VDST`**
   (`CONTRACT/session-list.md`), & **`R-JNWNQ`** (`CONTRACT/environments-sandbox-sessions.md`) (PR 3):
   - **Current text:** Marked bar and combined menu show Stop, Restart/Replace, Delete, metadata `⋯`; plain Stop is
     omitted only for retired-only marks; `R-JNWNQ` covers row menu and header.
   - **Planned new text:** Marked bar and combined marked menu show applicable bulk Stop and suspend, Suspend, and
     Resume whenever at least one marked row is an eligible session-owned environment (Tensorlake or Podman; standalone
     Tensorlake hosts excluded). When every non-retired displayed mark is a billed environment (0 plain-Stop targets and
     0 unresolved hosts), omit disabled plain Stop on both the marked bar and the combined menu (keeping disabled plain
     Stop whenever unresolved hosts remain); plain bulk Stop's skipped-row wording points billed rows to bulk Stop and
     suspend; bulk Stop and suspend hover/menu help states that other sessions freeze until Resume.
5. **`R-Q4DVY`** & **`R-87FAP`** (`CONTRACT/session-list.md`) + **New bulk environment lifecycle rule**
   (`CONTRACT/session-list.md`) (PR 3):
   - **Current text:** `R-Q4DVY` mentions only bulk Stop host exclusions for kept marks; `R-87FAP` covers per-row bulk
     failures only.
   - **Planned new text:**
     - `R-Q4DVY`: Skipped rows of bulk environment lifecycle actions keep their marks; admitted rows clear marks on
       batch completion uniformly (starting a bulk environment activity read counts as a marking choice for earlier
       batches; if marks change before acceptance, only targets still shown and still marked dispatch).
     - `R-87FAP`: Host-scoped bulk environment failures stay on that host's marked rows without affecting other hosts;
       within one host of a grouped Stop and suspend, a failed Stop continues remaining selected Stops on that host
       while withholding Suspend (reporting the failure on failed rows and an unprefixed withheld-Suspend note on
       cleanly-stopped siblings); if any marked row on a multi-session host is locally busy, the entire host is withheld
       with not-started notes while unrelated hosts proceed.
     - New rule in `CONTRACT/session-list.md`: Document bulk Suspend, Resume, and grouped Stop and suspend eligibility
       (session-owned Tensorlake and Podman; standalone Tensorlake excluded), host grouping, per-host dispatch with
       sibling holds, busy-sibling whole-host withholding, and 200/504 outcome + recovery settlement.

**Routine module and feature-level updates (follow directly from settled behavior):**

6. **New rule** (`crates/farhelm-proto/src/gui_api/CONTRACT.md`, PR 1): Specify strict `#[serde(deny_unknown_fields)]`
   `HostStopAndSuspendRequest` / `HostStopAndSuspendOutcome` shapes in `crates/farhelm-proto/src/session_requests.rs` on
   `Lane::Unordered` (`R-5MTN3`, `R-4NHYT`).
7. **`R-BN33Z`**, **`R-F4FQM`**, **`R-G5ZC9`**, **`R-8SEYK`**, **New grouped route rule**, & **Manifest alignment**
   (`crates/farhelm-helm/src/environment/CONTRACT.md`, PR 1): Add `POST /api/hosts/{id}/stop-and-suspend` alongside
   single-session Stop and suspend (20-second `StopAndSuspendReplyBound`, sequential Stops continuing on failure, single
   Suspend iff all clean, HTTP 200 `HostStopAndSuspendOutcome` with `SkippedStopFailed` strictly outranking
   `SkippedCleanupIncomplete`, explicit logging of non-`Suspended` outcomes, and upfront admission checks including
   `R-85V5V` and `R-B2QVC`); add `"R-RZCKS"` and `"R-15NM7"` to `implements_rules` so `sessions/sandbox.rs` routes the
   session-identity rules it enforces.
8. **`R-B2QVC`** (`crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 1): Extend "Both Stop routes" to all three Stop
   routes, noting upfront per-target `SessionStopRequest` validation on `POST /api/hosts/{id}/stop-and-suspend`.
9. **`R-YRP81`** (`CONTRACT/session-list.md`, PR 3): Cover one host-scoped request per unique host concurrently across
   hosts for bulk Suspend, Resume, and grouped Stop and suspend.
10. **`R-KCWCF`**, **`R-CCZG5`**, **`R-KND66`** (`CONTRACT/environments-sandbox-sessions.md`, PR 3): Remove the bulk
    half of `R-KCWCF` (keeping Save as template deferred); extend `R-CCZG5` (noting `SkippedCleanupIncomplete` and
    clean-Stop + `Failed` offer activity-checked Suspend recovery while `SkippedStopFailed` omits the recovery button,
    failed rows show `"Stop: ..."`, siblings with cleanup notices surface their notice plus the withheld-Suspend
    explanation, and cleanly-stopped siblings show an unprefixed withheld-Suspend explanation; record 2026-12-20
    maintainer confirmation in `spec-lore/HISTORY.md` per `R-SMCM7`) and `R-KND66` to grouped Stop and suspend outcomes,
    recovery, and 20-second bound.
11. **`R-BNK7N`**, **`R-D683N`** (`CONTRACT/environments-containers.md`, PR 3): Include containers in bulk Suspend,
    Resume, and grouped Stop and suspend alongside plain bulk Stop (record 2026-12-20 maintainer confirmation for Podman
    in bulk Stop and suspend in `spec-lore/HISTORY.md` per `R-SMCM7`).
12. **`R-5EYGS`** (`CONTRACT/sessions-lifecycle.md`, PR 3): Include bulk Suspend, Resume, and Stop and suspend on the
    marked bar and marked menu.
13. **`R-ETMN8`** (`CONTRACT/launcher-flow.md`, PR 3): Add marked bar, marked menu, bulk modal rewording, and
    post-read/dispatch rechecks to the pending-launch refusal surface list.
14. **`R-VFSWX`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 2/3): Cover structured `200`
    `HostSuspendOutcome` mapping beside `504` + `StopAndSuspendReplyBound` (and unprefixed cleanly-stopped sibling notes
    on `SkippedStopFailed`).
15. **`R-BW9DK`**, **`R-0Q647`** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, PR 2/3): Widen bulk Stop/Delete
    rewording and focus-return wording to cover bulk environment lifecycle questions.

### Planning concern answers

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` No (`farhelm-supervisor` untouched); `R-6D400` No; `R-RDJKN` No;
  `R-ZM4W8` No (no DB schema, stored format, or preference changes); `R-QMPWJ` No; `R-C5698` No.
- **Path-independent checklist:**
  - Wire/protocol/persisted format/snapshot fixture: **Yes** — adds embedded desktop–helm HTTP route
    `POST /api/hosts/{id}/stop-and-suspend` and strict `farhelm-proto` shapes in `session_requests.rs` (no supervisor
    protocol bump). Opened `crates/farhelm-proto/CONTRACT.md` and `crates/farhelm-proto/src/gui_api/CONTRACT.md`.
  - Restart survival / running sessions across update: No (marks, holds, and in-flight requests are transient).
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal view: No (`farhelm agent stop` untouched).
  - Outbound connection / credential flow / trust decision / destructive action: **Yes (destructive/freezing bulk
    actions)** — opened `CONTRACT/destructive-consent.md`, `CONTRACT/environments-sandbox-sessions.md`,
    `CONTRACT/environments-containers.md`, `CONTRACT/sessions-lifecycle.md`, `CONTRACT/tensorlake-hosts.md`,
    `CONTRACT/session-list.md`, `CONTRACT/launcher-flow.md`, `CONTRACT/keyboard-focus.md`, `CONTRACT/security.md`,
    `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, and `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`.
  - Per-harness or per-provider branch outside mapped places: No — exhaustive `ProviderKind` and `ProviderUi` dispatch
    throughout.

## Release note

No release note needed.
