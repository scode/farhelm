# Plan: Unify session-action availability across UI surfaces

## Goal

Eliminate availability and dispatch-gating drift across single-session UI surfaces in `farhelm-gui` by introducing one
shared pure availability evaluator (`crates/gui/farhelm-gui/src/session_list/availability.rs`) and replacing the
boolean-parameterized dispatch check (`Actionable::allows_active(bool, cx)`) with a typed exhaustive action check
(`Actionable::allows_action(SessionAction, cx)`).

The original `TODO.md` request (under `## Immediate`, from plan `disposable-billing-safe-stop`):

> Unify duplicated session-action availability logic across UI surfaces (row menu vs. header Stop drift). When an
> ordinary host is offline (session state is stale), the open-session header disables **Stop** (`header.rs` checks
> `row.stale`), while the session row menu still shows **Stop** as clickable (`menu.rs` omits `row.stale`, so clicking
> it silently refuses at dispatch). Do not just paper over this one `row.stale` check: during planning, examine why
> availability and dispatch gating drifted across surfaces and look for the systematic fix — auditing where the same
> session action (Stop, Restart, Replace, Clone, Delete, environment Suspend/Resume, and bulk equivalents) duplicates
> rules across the row menu, open-session header, interrupted card, and bulk controls, and establishing a mandatory
> shared-logic pattern so multiple UI elements controlling the same action cannot drift apart.

(Code audit note: `menu.rs` currently passes `must_reach_host = false` to `allows_active`, so clicking row-menu Stop on
an offline host dispatches to the helm and surfaces the helm's error rather than silently refusing. Either way, the two
surfaces disagree in violation of `R-KJ5VF`.)

### Acceptance criteria

- Every shared single-session lifecycle and launch action (`Stop`, `StopAndSuspend`, `Restart`, `RestartWith`,
  `Replace`, `ReplaceWith`, `Clone`, `Delete`, `Suspend`, `Resume`) derives both drawn availability and initial
  (pre-confirmation) live dispatch gating from `session_list::availability` via exhaustive `SessionAction` and
  `Actionable::allows_action`; standalone-host `"Resume host"` on the unavailable card (`R-HBM0E`) uses
  `session_list::availability`'s standalone-host availability and live-recheck helper.
- When a session's host is offline (`row.stale == true`), both plain **Stop** and **Stop and suspend** are disabled with
  an offline explanation in both the open-session header and the row menu. Plain **Suspend** and **Delete** keep their
  provider paths (`R-5Z5D9`, `R-MQH4Q`); **Restart**, **Replace**, **Rename**, and plain bulk **Stop** keep their
  existing behavior.
- Inline **Rename** (`rename.rs`) and the row status dot (`seen.rs`) reuse `menu::refused(key, cx)` alongside
  `retired::is`, closing their missing-guard drifts without breaking row-less quick-launch naming (`R-4THBT`) or adding
  per-row frame overhead (`R-WA74T`).
- All ten cross-surface drifts found during planning are fixed:
  1. Offline Stop / Stop and suspend parity across header and row menu.
  2. `rename::open_returning` honoring `card::asks`, `environment::held`, and `wake_owns_source` while preserving
     row-less `Mode::Naming` (`R-4THBT`).
  3. `seen::dot` honoring `menu::refused` on both render (keeping the status dot visible but non-interactive) and click.
  4. `Blocker` precedence preserving permanent `RestartUnavailable` / `RestartWithUnavailable` explanations over
     transient `EnvFrozen`, `LaunchWait`, and `LauncherWait`, while `Deleting` outranks everything (`R-4S0RT`,
     `R-46TP5`, `R-1DHJ0`, `R-CTR2H`).
  5. Factually accurate unavailability copy on suspended and deleting controls (never showing
     `"Wait for this host to connect"` on suspended or deleting environments, with provider/phase text supplied by
     `ProviderUi` in `crates/gui/farhelm-gui/src/environment_ui.rs` so a stopped container is never called suspended per
     `R-C2J4H`, `R-0H0EZ`, `R-EGQGR`, `R-4TF9J`, `R-4S0RT`).
  6. Row menu `Replace with…` honoring `!permits_launch_preparation` reason and `Replace` honoring `launch_wait` in
     `.description`.
  7. Interrupted recovery card (`card.rs`) checking `frozen` on both draw and `replace_from_card`.
  8. `RowMenu` collapsing its two `ActionFrame`s into one `ActionFrame<Actionable, OfferSnapshot>` that also covers
     `launcher_item` (adding `!retired::is(row)` on `launcher_item` dispatch).
  9. Unavailable card (`unavailable.rs`) guarding Resume (`"Resume"` for session environments and `"Resume host"` for
     standalone resumable hosts) with `ActionFrame` and live recheck (`menu::refused`, `hosts::offers::resumable`,
     `host_lifecycle_refusal`).
  10. `environment::begin_shown` delegating its repeated live checks to `Actionable::allows_action`.
- Already-open confirmation callbacks (`stop::confirm`, `replace::confirm`, `restart::confirm`, `replace_yolo`,
  `environment::confirm`) keep surfacing visible refusal notes (`menu::refuse_for_host_change`, `stop::plain_allowed`)
  instead of silently closing on state change (`R-0GZCQ`, `R-M9ES0`).
- A pure state-matrix unit test in `availability.rs` and a cross-surface GPUI parity test prove agreement across Row
  Menu, Header, Caret Menus, Recovery Card, Unavailable Card, and Shortcuts.
- The `TODO.md` entry is removed in the PR, and the spec/manifest edits in `## Spec compliance` are included.

## Decisions already made

- **Offline Stop and Stop and suspend (maintainer decision, 2026-12-20):** Disable **both** plain **Stop** and **Stop
  and suspend** with an offline explanation in both the open-session header and the row menu when `row.stale == true`.
  Plain **Suspend** and **Delete** keep their provider paths (`R-5Z5D9`, `R-MQH4Q`); **Restart**, **Replace**,
  **Rename**, and plain bulk **Stop** keep their existing helm-refusal behavior.
- **Scope trimmed to 1 PR (planning scope review):** Drop the wrapper-only bulk PR because `session_list/bulk.rs`
  already calls `environment::deleting_reason`, `environment::stop_disposition`, `Environment::frozen`, and
  `retired::is` directly (and `Target::stop_exclusion` intentionally looks up by captured `host: i64` for filtered
  queued targets, `R-M9ES0`, `R-7VQSH`). Leave grouped bulk environment lifecycle work to
  `disposable-bulk-lifecycle.md`.
- **10 shared lifecycle/launch actions in `SessionAction` (planning scope review):** Keep `Rename`, `Seen`, `Pin`,
  `MoveGroup`, and `Mute` out of `SessionAction`. Fix `rename.rs` and `seen.rs` directly with existing
  `menu::refused(key, cx)` so `Mode::Naming` before row arrival (`R-4THBT`) and per-row frame cost (`R-WA74T`) stay
  unaffected.
- **Surface visibility and rich `HostSentence` reasons stay outside `availability.rs` (planning scope review):**
  `SessionAvailability` answers `Available` vs `Unavailable(Blocker)` (no surface-layout `NotOffered` variant), and rich
  `ElementId`-bearing `HostSentence` explanations for `Restart`/`RestartWith` stay in `restart.rs` and
  `launcher/entry.rs` rather than being forced into `Copy` `OfferSnapshot`.
- **Per-PR review gate (maintainer decision, 2026-12-20):** Single fresh-context agent with the general review charter
  on **Opus 5.5 high**.
- **Release note (maintainer decision, 2026-12-20):** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request and maintainer decisions:** Verbatim `TODO.md` Immediate entry above; disabling both plain **Stop** and
  **Stop and suspend** when `row.stale == true` across header and row menu; Opus 5.5 high review gate; no release note.
- **Binding repository constraints:** `AGENTS.md` ("Code rules", "Tests and validation", "Changelog fragments", "TODO.md
  and FLAKES.md"); `plans/AGENTS.md` and `plans/.agents/executing.md`; `R-KJ5VF`, `R-0GZCQ`, `R-48XTJ`, `R-C2J4H`,
  `R-0H0EZ`, `R-46TP5`, `R-1DHJ0`, `R-CTR2H`, `R-4S0RT`, `R-MQH4Q`, `R-4THBT`, `R-DT3YT`, `R-2TZ5M`, `R-M9ES0`,
  `R-WA74T` (full list in `## Spec compliance`).
- **Planner-proposed implementation choices:** Pure `SessionAvailability` + `Blocker` + `OfferSnapshot` module in
  `crates/gui/farhelm-gui/src/session_list/availability.rs`; exhaustive 10-variant `SessionAction` with
  `#[warn(clippy::wildcard_enum_match_arm)]`; keeping single-action `ActionFrame`s (`outcome::recovery`,
  `unavailable::resume_button`) keyed only on their own action's availability; retiring duplicated availability fields
  on `header::Choices`, `header::EnvironmentShown`, `header::ActionOffer`, `RowMenu::environment_frame`, and
  `environment::begin_shown`.

### Existing mechanisms reused and retired

- **Reuse:** `menu::refused(key, cx)`, `retired::is`, `environment::Environment::of`, `environment::stop_disposition`,
  `environment::deleting_reason`, `hosts::offers::resumable`, `launcher::launch::host_lifecycle_refusal`,
  `restart::offered` / `restart::hover_help` / `restart::menu_description`, `replace::unavailable`,
  `entry::restart_with_unavailable` / `entry::new_available`, `ProviderUi` in `environment_ui.rs`, and `ActionFrame`.
- **Retire (do not leave parallel copies behind):**
  - `Actionable::allows_active(bool, cx)` → replaced by `Actionable::allows_action(SessionAction, cx)`, with
    standalone-host `"Resume host"` on `unavailable.rs` using `session_list::availability`'s standalone-host helper.
  - Duplicated availability/reason booleans in `header::Choices`, `header::EnvironmentShown`, and `header::ActionOffer`.
  - `RowMenu`'s second `ActionFrame` (`environment_frame`) and duplicate `Actionable::drawn` call.
  - Repeated live rechecks in `environment::begin_shown`.

### Single-PR plan (`plan/unify-session-action-availability/01-unify-session-action-availability`)

1. **Add `crates/gui/farhelm-gui/src/session_list/availability.rs`:**
   - Exhaustive `SessionAction`: `Stop`, `StopAndSuspend`, `Restart`, `RestartWith`, `Replace`, `ReplaceWith`, `Clone`,
     `Delete`, `Suspend`, `Resume` (with `#[warn(clippy::wildcard_enum_match_arm)]`).
   - `SessionAvailability::of(key, row, collections, launcher_wait, cx)` and
     `SessionAvailability::for_live_dispatch(key, cx)` returning `Availability::{Available, Unavailable(Blocker)}`.
   - Delegate environment phase checks to `Environment` methods (do not match `HostStateView::TensorlakeChanging`
     directly so this plan stays conflict-free with `disposable-visibility-and-vocab.md`).
   - Action-aware `Blocker` precedence: `Deleting` outranks everything (`R-4S0RT`); permanent `RestartUnavailable` (on
     `Restart`) and `RestartWithUnavailable` (on `RestartWith`) outrank transient `EnvFrozen`, `LaunchWait`, and
     `LauncherWait` (`R-46TP5`, `R-1DHJ0`, `R-CTR2H`); on `Stop` and `StopAndSuspend`, `Deleting`, `EnvFrozen`, and
     `StopUnresolved` (`R-M9ES0`, `R-5Y41Z`) outrank `HostOffline` (`row.stale == true`); `HostOffline` blocks `Stop`
     and `StopAndSuspend` with an offline explanation while leaving `Suspend`, `Resume`, `Delete`, `Restart`, `Replace`,
     `Clone`, `RestartWith`, and `ReplaceWith` governed by their existing rules.
   - `Blocker::is_focusable_wait()` returns `true` for `LaunchWait`, `LauncherWait`, `CannotCopy`, `RestartUnavailable`,
     and `RestartWithUnavailable` (`Button::busy` so tooltips remain keyboard-reachable); split caret stays enabled
     whenever `!busy && permits_launch_preparation()` (`R-CTR2H`, `R-6J06Y`).
   - Provider/phase unavailability text for `EnvFrozen` and `Deleting` comes from exhaustive methods on `ProviderUi` in
     `crates/gui/farhelm-gui/src/environment_ui.rs` (distinguishing suspended sandboxes from stopped containers per
     `R-C2J4H`, `R-0H0EZ`). Fix wrong/missing unavailability copy without overturning pinned Clone/Delete descriptions
     in `environment_tests.rs:1710` unless required by `R-4S0RT`.
   - Compact `Copy + PartialEq + Eq` `OfferSnapshot` for multi-action `ActionFrame`s (`RowMenu`, `Header`, `CaretMenu`),
     preserving control-meaning discriminators (`StopDisposition`, `Suspend` vs `Resume`, `environment_delete` lane,
     `asking`, `offers_replace_with`). Single-action `ActionFrame`s (`outcome::recovery`, `unavailable::resume_button`)
     key only on their own action's availability.
   - Support standalone resumable hosts (`HostLookup::Known(host)` with
     `!host.is_session_owned && hosts::offers::resumable(&host.state)`) via a dedicated standalone-host helper in
     `session_list::availability` for `unavailable.rs`'s `"Resume host"` without breaking session-owned
     `Environment::of` visibility in `RowMenu` and `Header` (`R-HBM0E`).
2. **Migrate callers and fix `rename.rs` / `seen.rs`:**
   - Migrate `crates/gui/farhelm-gui/src/session_list/menu.rs`, `environment.rs`, `outcome.rs`, and
     `crates/gui/farhelm-gui/src/session_pane/header.rs`, `card.rs`, `unavailable.rs` onto `SessionAvailability` and
     `Actionable::allows_action`.
   - Preserve `R-0GZCQ` on already-open confirmation callbacks (`stop::confirm`, `replace::confirm`, `restart::confirm`,
     `replace_yolo`, `environment::confirm`): never silently drop confirmed callbacks via `allows_action` — keep
     `menu::refuse_for_host_change` and `stop::plain_allowed` refusal notes intact.
   - Fix `rename.rs` (`Mode::Ordinary` gates on `retired::is` + `menu::refused`; `Mode::Naming` allows absent store row
     per `R-4THBT` and gates on `menu::refused` when absent or `retired::is` + `menu::refused` when present) and
     `seen.rs` (render status dot non-interactively when `retired::is || menu::refused`, rechecking live on click).
3. **Specs, tests, goldens, changelog fragment, TODO cleanup:**
   - Apply every spec and manifest edit in `## Spec compliance` → `### Must change` (plus `spec-lore/HISTORY.md`
     confirmation entry per `R-SMCM7`).
   - Add the state-matrix unit test in `availability.rs` and the cross-surface GPUI parity test. Run
     `python3 -B scripts/spec-for check`, `python3 -B scripts/check-test-sleeps.py`, narrow GPUI tests via
     `python3 scripts/record-test-run.py`, and GUI goldens check (updating `crates/gui/farhelm-gui/tests/goldens.txt`
     only if rendered scenes intentionally changed).
   - Add changelog fragment in `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments") and remove the covered
     `TODO.md` Immediate entry.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new cross-surface framework,
changing bulk-action dispatch contracts, or adding a second PR), run a fresh-context review at the executing session's
own model and effort with this charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure. A close
reuse-versus-duplication call within agreed scope is decided after reassessment and logged as `DECISION`. Material scope
changes follow the unattended fallback below.

## The checkout and resume protocol

- **Checkout check:** Confirm first that the nearest Git worktree or jj workspace containing the working directory has a
  remote pointing at `scode/farhelm` (never falling back to an enclosing checkout). If not, stop before touching any
  record or file and report the mismatch. Every project path in this goal file is relative to the checkout the executing
  session runs in.
- **Resume protocol:** Resolve the plan's working log via
  `cargo xtask records path plan/unify-session-action-availability` (`plans/.agents/outside-files.md`, "Files outside
  the repository") and invoke the `agent-resumeable` skill with that directory's `log.md`. If `log.md` already exists,
  read it in full and cross-check it against GitHub PRs and VCS state per `plans/.agents/executing.md`, "Executing one
  plan", step 7, before continuing.

## Execution mode

- **No-workhorse mode (explicit):** Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
  point; if galaxy-brain is already active, stop it immediately. Do not delegate any unit of decomposition to a weaker
  model or lower effort.
- Same-model sub-agents at the executing session's own model and effort are allowed at your judgment (including parallel
  work in separate workspaces if helpful), while you keep ownership of `jjstack` and every PR.
- The mandatory sub-agents named in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads,
  spec-compliance review, and step-11 holistic user-facing text review) are exempt and run per `plans/AGENTS.md`.
- Launch any sub-agent whose demanded model is not natively available through `scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md`, resolved with `realpath` at run time) using
status file `farhelm-plan-unify-session-action-availability-watchdog.json` in the parent directory of the executing
checkout (derived per `scode-build-goal`, "Placing the files" — never inside the `plan/<slug>` record directory). Watch
the executing checkout root, `$HOME`, `/tmp`, the status file's directory, your scratch directory, and any extra
build/workspace filesystem you create, following `scode-build-goal`'s Resource watchdog rules for your harness.

## PR discipline and conventions

- Use `jjstack` per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 9: base on `main@origin` (or the
  plan's own open PRs on resume), bookmark
  `plan/unify-session-action-availability/01-unify-session-action-availability`, drafts only (never mark ready, never
  merge), never rebase onto `main@origin` mid-run or before delivery, and restructure in place rather than stacking
  fixup PRs.
- Never edit `plans/` or user-facing docs pages under `website/src/content/docs/` (`website/AGENTS.md`; optional note in
  `website/docs-notes.d/` only for non-obvious gotchas).
- Follow `AGENTS.md` for Conventional Commits, changelog fragments, code rules, docstrings/comments (`scode-voice`), and
  validation (`.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`).

## Review gate

Before finishing the PR, run an independent review by a **single fresh-context agent on Opus 5.5 high** (explicit model
and effort demand; native sub-agent if available at that exact model/effort, otherwise via `scode-harness-shellout`).
Supply the repo root, the commit range/bookmark, and a private findings output path in your scratch directory, with this
complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve findings before running the spec-compliance review (step 8 / step 11).

## Unattended fallback

Follow `plans/AGENTS.md`, "Unattended means no questions", and `plans/.agents/executing.md`, "Executing one plan", step
10: never ask the maintainer anything in conversation (no direct questions, no question tools, no offers of extra work).
Decide routine implementation forks within settled decisions and specs, log each as `DECISION`, and continue. Put things
to know and optional follow-ups in the report. If progress requires a maintainer decision (an unapproved
maintainer-gated spec change, an ambiguous conflict, or an impossible requirement), push consistent work and block via
`queue block`.

## Done criterion

The PR `plan/unify-session-action-availability/01-unify-session-action-availability` exists as a draft on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), and has passed its Opus 5.5 high review
gate, spec-compliance review, user-facing text review (if user-visible wording changed), and applicable validation
checks. Delivering the report is the executor's closing step, not part of this goal.

## Spec compliance

Run the execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11
(for this 1-PR plan, a single review commissioned for both step 8 and step 11 scopes satisfies both steps), and follow
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below that
needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

### Must honor

- `R-KJ5VF` (`CONTRACT/global.md`): Same-operation controls across row menu, header, caret menus, cards, shortcuts, and
  row status dot behave identically and share state.
- `R-0GZCQ` (`CONTRACT/global.md`): Failed operations surface a concrete error; already-open confirmations
  (`stop::confirm`, `replace::confirm`, `restart::confirm`, `replace_yolo`, `environment::confirm`) keep visible refusal
  notes (`refuse_for_host_change`, `plain_allowed`) and never silently close as though they succeeded.
- `R-48XTJ` (`INTERNALS.md`) & `R-C2J4H`, `R-0GR9Q`, `R-H9ZJQ` (`crates/farhelm-helm/src/environment/CONTRACT.md`):
  Exhaustive per-provider dispatch; all provider-specific unavailability wording lives in `ProviderUi`
  (`crates/gui/farhelm-gui/src/environment_ui.rs`).
- `R-1CA9Z` (`crates/gui/INTERNALS.md`): Single enforced owner (`session_list::availability`) for single-session
  lifecycle/launch availability.
- `R-46TP5`, `R-1DHJ0`, `R-CTR2H` (`CONTRACT/session-view.md`): Permanent `RestartUnavailable` /
  `RestartWithUnavailable` explanations outrank transient `LaunchWait`/`LauncherWait`/`EnvFrozen`; toolbar buttons stay
  focusable (`Button::busy`); split carets stay openable on frozen-resumable environments.
- `R-5Z5D9`, `R-08DR0`, `R-ZW3YM`, `R-PWN9D`, `R-3VXG8`, `R-TB8SP` (`CONTRACT/session-view.md`): Unreachable-host
  refusals for non-Stop lifecycle actions, recovery card rules, header Delete always asking, skip-confirmations rules,
  and split-menu keyboard rules.
- `R-DEXZZ`, `R-NJQ00`, `R-MCT2Z`, `R-3QQC4`, `R-SPGRC`, `R-2RVX3`, `R-0B625`, `R-GAJC1`
  (`CONTRACT/sessions-lifecycle.md`): Per-session mutual exclusion, non-blocking other sessions, retired Delete-only,
  Restart with / Replace with availability.
- `R-3XDE5`, `R-C5FE4`, `R-2DFP2` (`CONTRACT/sessions-restart.md`, `CONTRACT/durability-and-upgrades.md`): Restart only
  when resumable; interrupted card Restart/Replace/Replace-with swap.
- `R-K3WPG`, `R-PAD9D` (`CONTRACT/sessions-delete.md`): Delete in any state; open-tab single Delete always asks.
- `R-MSEN9`, `R-9BG71`, `R-CR7XB`, `R-KZ5JW`, `R-HXPNJ`, `R-BTHWQ`, `R-FMMJV`, `R-X4PSX`, `R-G7ACS`
  (`CONTRACT/destructive-consent.md`): Frozen-screen consent, supervisor preconditions, skip-confirmations limits, plain
  bulk Stop exclusions (keeping known offline ordinary hosts eligible for plain bulk Stop).
- `R-4S0RT`, `R-WK9P2`, `R-HE14H`, `R-N6RSX`, `R-39JPZ`, `R-5Y41Z`, `R-JNWNQ`, `R-CCZG5`, `R-KCWCF`, `R-4TF9J`
  (`CONTRACT/environments-sandbox-sessions.md`): Deleting disables all session actions with reason; suspended
  toolbar/menu/card controls; Stop and suspend as sole sandbox stop control; post-Stop Suspend recovery; no automatic
  resume.
- `R-ADKGZ`, `R-BNK7N`, `R-D683N`, `R-0H0EZ`, `R-27AG8`, `R-6BR2C`, `R-SKATX` (`CONTRACT/environments-containers.md`):
  Stopped container never labelled Suspended; Podman keeps both plain Stop and Stop and suspend; retired containerized
  sessions Delete-only.
- `R-HBM0E`, `R-MQH4Q`, `R-Y79SG`, `R-6J06Y`, `R-EGQGR` (`CONTRACT/tensorlake-hosts.md`): Standalone Tensorlake hosts
  keep `"Resume host"` on the unavailable card (`R-HBM0E`); Suspend stays available on unreachable hosts (`R-MQH4Q`); no
  competing actions mid-transition; suspended sandboxes never dialed.
- `R-0762X`, `R-ETMN8`, `R-S5F31`, `R-G2CDR` (`CONTRACT/launcher-flow.md`): Host-change/launch exclusion; pending-launch
  host holds Suspend/Resume/Stop-and-suspend; Clone stays available for unopened launch notice.
- `R-X848T`, `R-EFWC2`, `R-4J7VJ`, `R-84SW3`, `R-JV4T2`, `R-X3S14` (`CONTRACT/session-status-row.md`,
  `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/hosts-ui.md`): Status dot stays rendered (non-clickable when
  unavailable); accurate disabled hover help; header `New` handoffs return from Hosts; shortcuts follow live
  availability.
- `R-DT3YT`, `R-TS3VJ`, `R-2TZ5M`, `R-CYFE7`, `R-G9KB0`, `R-NX2GG` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`,
  `CONTRACT/helm-connection.md`): Complete `OfferSnapshot` in `ActionFrame`; shown-frame gate + live dispatch recheck;
  frozen confirmation state.
- `R-M9ES0`, `R-5939G`, `R-VFSWX`, `R-P529B` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): Unresolved-host
  plain Stop withholding and recheck; Stop/Delete/Replace guards; post-Stop Suspend recovery markers.
- `R-4THBT`, `R-WA74T` (`crates/gui/farhelm-gui/src/session_list/INTERNALS.md`): Quick-launch `rename::open_naming`
  still opens when the new session's row has not arrived yet; virtualized row rendering stays lightweight.
- `R-A8JR4`, `R-CA47T` (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`): Interrupted card one-click Restart and
  inline Replace confirmation.
- `R-RY01J`, `R-6WZNJ`, `R-3V5KZ`, `R-QJK5S`, `R-T6SEX` (`CONTRACT/session-list.md`): Bulk Stop/Delete/metadata and
  Restart/Replace eligibility unchanged.
- `R-HPYP7`, `R-FYFY9`, `R-EY4Z6`, `R-C6P0Z` (`CONTRACT/harness-cursor.md`, `CONTRACT/harness-grok.md`,
  `CONTRACT/durability-and-upgrades.md`): Legacy/Cursor/old Grok Replace-with restrictions.

### Must change

1. **New companion product rule — Offline single-session Stop and Stop and suspend** (`CONTRACT/session-view.md` beside
   `R-5Z5D9`, cross-referenced in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`; **confirmed with the maintainer
   on 2026-12-20**, record confirmation in `spec-lore/HISTORY.md` per `R-SMCM7`):
   - **Current text:** No current rule (`R-5Z5D9` states: "Lifecycle operations on an unreachable host are refused with
     a clear error and never queued (environment Suspend/Resume and Delete excepted).").
   - **Planned new text:** Keep `R-5Z5D9` intact and add a companion rule: "While a session's host is unreachable,
     single-session Stop and Stop and suspend are disabled in both the open-session top bar and the row menu with an
     offline explanation (except where a more specific environment phase — deleting, suspended, stopped, or changing —
     or an unresolved host lookup `R-M9ES0` supplies the reason); environment Suspend, Resume, and Delete follow their
     provider paths, and other single-session lifecycle actions (plus plain bulk Stop, `R-RY01J`) keep `R-5Z5D9`'s helm
     refusal."
2. **New module rule — Single-source session-action availability**
   (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md` for the cross-module `session_list`/`session_pane` boundary,
   with a one-line cross-reference in `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` intro prose; **follows
   directly from settled behavior**):
   - **Current text:** No current rule.
   - **Planned new text:**
     - Summary: "For the ten shared single-session lifecycle and launch actions (Stop, Stop and suspend, Restart,
       Restart with, Replace, Replace with, Clone, Delete, Suspend, Resume), every surface (row menu, open-session
       header, caret menus, recovery card, unavailable card, post-Stop recovery, and the Delete shortcut) derives drawn
       availability and pre-confirmation live dispatch gating from `session_list::availability` via exhaustive
       `SessionAction` and `Actionable::allows_action` (standalone-host Resume host on the unavailable card uses
       `availability`'s standalone-host helper, Rename and status-dot Seen reuse `menu::refused`, and already-open
       confirmation callbacks keep `R-0GZCQ` visible refusal notes instead of silent drops; detail); no surface invents
       private availability booleans or boolean-parameterized dispatch checks."
     - Detail: Document the intentional product-specified surface differences (header Delete asking when row Delete does
       not per `R-PWN9D`; row menu omitting Restart/Restart with; recovery card visibility and Replace-with swap per
       `R-ZW3YM`/`R-2DFP2`; toolbar `Button::busy` focusability vs `MenuItem::disabled` per `R-46TP5`/`R-CTR2H`;
       standalone-host `"Resume host"` on the unavailable card using `session_list::availability`'s standalone-host
       helper per `R-HBM0E`; `rename.rs`/`seen.rs` reusing `menu::refused` for `R-4THBT`/`R-WA74T`; already-open
       confirmation callbacks keeping visible refusal notes per `R-0GZCQ`/`R-M9ES0` instead of silently dropping through
       `allows_action`; bulk eligibility in `bulk.rs` per `R-RY01J`/`R-X4PSX`), enforced by the state-matrix unit test
       and cross-surface parity test.
3. **Manifest alignment** (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`; **follows directly from settled
   behavior**):
   - **Current text:** `implements_rules = ["R-07RYQ", "R-SD8RV", "R-9AFPY", "R-1DB87", "R-ETMN8"]`
   - **Planned new text:** Add `"R-0762X"`, `"R-S5F31"`, and `"R-G2CDR"` to `implements_rules` (matching the
     `CONTRACT/launcher-flow.md` rules `header.rs` and `card.rs` already enforce). Refresh `session_list/CONTRACT.md`'s
     existing `[[allowance]]` summary size note if needed so `spec-for check` stays clean.

### Planning concern answers

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` No (GUI only); `R-6D400` No; `R-RDJKN` No; `R-ZM4W8` No; `R-QMPWJ`
  No (legacy/Cursor/old Grok Replace-with rules preserved); `R-C5698` No.
- **Path-independent checklist:**
  - Wire/protocol/persisted format/snapshot fixture: No.
  - Restart survival / running sessions across update: No.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal view: No.
  - Outbound connection / credential flow / trust decision / destructive action: **Yes (destructive-action UI guards)**
    — opened `CONTRACT/destructive-consent.md`, `CONTRACT/sessions-lifecycle.md`, `CONTRACT/sessions-restart.md`,
    `CONTRACT/sessions-delete.md`, `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/environments-containers.md`,
    `CONTRACT/tensorlake-hosts.md`, `CONTRACT/session-view.md`, `CONTRACT/session-list.md`, and
    `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`.
  - Per-harness or per-provider branch outside mapped places: **Yes (prevented)** — route frozen/deleting provider text
    through exhaustive `ProviderUi` in `crates/gui/farhelm-gui/src/environment_ui.rs` (`R-48XTJ`, `R-C2J4H`, `R-0H0EZ`)
    and delegate harness checks to existing `restart`/`replace`/`entry` helpers.

## Release note

No release note needed.
