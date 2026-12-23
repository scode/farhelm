# Rename Antigravity (ACP) to Antigravity (Farhelm)

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended inside a checkout of `scode/farhelm`.

## Goal

Rename the user-facing display name of the experimental directly integrated Antigravity agent from `Antigravity (ACP)`
to `Antigravity (Farhelm)` throughout the desktop UI and human-readable CLI output, while keeping the wire/CLI selector,
saved launches, `agy acp` subcommand, experimental marking, `Antigravity (TUI)`, and all other terminal agent names
unchanged.

Acceptance criteria:

- `LaunchHarness::AntigravityAcp.display_name()`, `AgentKind::AntigravityAcp.display_name()`, and
  `launcher::draft::harness_label(LaunchHarness::AntigravityAcp)` return `"Antigravity (Farhelm)"`.
- `LaunchHarness::initial_prompt_arguments`, `farhelm-supervisor`'s `prompt_session` refusal message, and
  `crates/farhelm/src/agent_instructions.rs` (human-readable initial-prompt agent list) say `Antigravity (Farhelm)`
  while keeping `--agent antigravity-acp` unchanged.
- `EXPERIMENTAL_NOTICE` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`) and `main_tab_words`
  (`crates/gui/farhelm-gui/src/terminal/set.rs`) use harness-neutral static wording that names no specific harness
  (`R-MVNCQ`, `R-48XTJ`).
- `ORIGIN_WIDTH` in `crates/gui/farhelm-gui/src/direct_agent/slash.rs` is widened just enough for
  `"Antigravity (Farhelm)"` so `every_origin_name_fits_the_pill_slot` and narrow-menu layout tests pass under the real
  text system.
- Narrow-width UI fit tests (launcher chips, narrow search, recents, Settings sidebar) pass with the longer label.
- Wire and CLI selector `"antigravity-acp"`, `agy acp` argv, `LaunchHarness::AntigravityAcp` /
  `AgentKind::AntigravityAcp`, SQLite stored values, Settings nav ID `"settings-section-antigravity-acp"`, reserved
  custom-agent ID `"antigravity-acp"`, drift harness key `antigravity_acp`, `Antigravity (TUI)`, and all other terminal
  harness names remain untouched.
- Every spec rule and manifest gap listed under `## Spec compliance` is updated, along with
  `docs/harness-drift-tests.md`, the two `"Antigravity (ACP)"` entries in `website/EDITORIAL_RULES.md`, all comment-only
  Rust files mentioning `Antigravity (ACP)` (including the line-wrapped comment in
  `crates/gui/farhelm-gui/src/permission.rs`), the docstring comment in `scripts/test-gui-agent.py`, and a brief pointer
  note in `website/docs-notes.d/` for user-facing docs pages under `website/src/content/docs/`.
- Remove `review_feedback_queue/trailing-experimental-direct-agent-hardcodes-antigravity.md` and its entry in
  `review_feedback_queue/INDEX.md` (both findings — `EXPERIMENTAL_NOTICE` and `main_tab_words` hardcoding
  `"Antigravity (ACP)"` behind `is_experimental` — are fully resolved by PR 1; no `TRIAGE_OUTCOMES.md` entry exists to
  graduate).
- Affected GUI golden scenes (`goldens/foundations.rs`, `goldens/launcher.rs`) and
  `crates/gui/farhelm-gui/tests/goldens.txt` are updated and published after inspecting the rendered changes.
- The covered `TODO.md` entry is removed and a `changed` changelog fragment is added.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Rename Antigravity (ACP) to Antigravity (Farhelm).** Use the new display name throughout the UI and in
  > human-readable CLI output. Update the display-name contract and tests. Keep the experimental marking, existing CLI
  > selectors, saved launches and ACP behavior intact. Leave Antigravity (TUI) and all other terminal names alone. See
  > [the naming decision](efforts/direct-agent-experience.md#what-to-call-the-two-interfaces).

- **The maintainer's decisions** (settled on the planning questions page, 2026-12-22):
  - `EXPERIMENTAL_NOTICE` and `main_tab_words` use **harness-neutral static wording** rather than hardcoding a harness
    name or adding dynamic formatting:
    - `EXPERIMENTAL_NOTICE`:
      `"Experimental: Farhelm renders this session directly instead of in a terminal. Behavior may still change."`
    - `main_tab_words`: `"Show the session's agent view (experimental)"`
  - Update the two `"Antigravity (ACP)"` entries in `website/EDITORIAL_RULES.md` (lines 125 and 144) in this PR, while
    leaving user-facing docs pages under `website/src/content/docs/` to the next docs refresh via a pointer note in
    `website/docs-notes.d/`.
  - Also update comments across all 23 comment-only Rust files mentioning `Antigravity (ACP)`.
  - Review gate: single fresh-context agent on `opus` at `high` reasoning effort.
  - Release note: `No release note needed.` (no highlight; folded full list comes from the changelog fragment).
- **Repository rules**: see `## Spec compliance`, `AGENTS.md`, "Code rules" and "Frozen material", and
  `website/AGENTS.md` (read `website/AGENTS.md` and `website/EDITORIAL_RULES.md` in full before editing
  `website/EDITORIAL_RULES.md`).
- **Planner's choices**, open to challenge:
  - Delegate `AgentKind::display_name` (`crates/farhelm-proto/src/lib.rs`) and `launcher::draft::harness_label`
    (`crates/gui/farhelm-gui/src/launcher/draft.rs`) to `LaunchHarness::display_name()` (matching the adjacent
    `GrokBuild` delegation), and interpolate `self.display_name()` in `LaunchHarness::initial_prompt_arguments`, so one
    literal owns the display name without merging those three functions' distinct contracts.
  - Keep `crates/farhelm-supervisor/src/service/core.rs`'s `prompt_session` refusal and
    `crates/farhelm/src/agent_instructions.rs` as literal edits rather than introducing list-joining helpers.
  - Do not add an `"acp"` search synonym in `launcher/search.rs`: launcher search matches `harness_label`
    (`"antigravity (farhelm)"`).

## Out of scope

- Editing user-facing docs pages under `website/src/content/docs/` or screenshot specs under `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Touching frozen material (`lore/`, `spec-lore/frozen/`, `spec-lore/ledger/`, published `CHANGELOG.md` sections,
  `website/src/release-notes/`, published release shots, `TRIAGE_OUTCOMES*.md`, `FLAKES*.md`, `plans/`,
  `docs/design/direct-agent-turn/index.html`, or existing historical entries in `spec-lore/**/HISTORY.md`).
- Renaming `Antigravity (TUI)`, any other terminal agent name, wire/CLI selector `"antigravity-acp"`, `agy acp`, Rust
  enum variants (`AntigravityAcp`), Settings section ID `"settings-section-antigravity-acp"`, reserved custom-agent ID
  `"antigravity-acp"`, or drift harness key `antigravity_acp`.
- Editing unreleased changelog fragments from earlier PRs under `releasing/changelog.d/`.

## Implementation outline

Single PR (`plan/rename-antigravity-farhelm/01-rename-antigravity-farhelm`,
`feat: rename Antigravity (ACP) to Antigravity (Farhelm)`):

1. **Display-name sources and runtime strings:**
   - `crates/farhelm-proto/src/launch.rs`: change `LaunchHarness::AntigravityAcp.display_name()` to
     `"Antigravity (Farhelm)"`, and interpolate `self.display_name()` in `LaunchHarness::initial_prompt_arguments`.
   - `crates/farhelm-proto/src/lib.rs`: delegate
     `AgentKind::AntigravityAcp => Some(LaunchHarness::AntigravityAcp.display_name())` (matching `Grok`).
   - `crates/gui/farhelm-gui/src/launcher/draft.rs`: delegate `LaunchHarness::AntigravityAcp => harness.display_name()`
     (matching `Grok | GrokBuild`).
   - `crates/farhelm-supervisor/src/service/core.rs`: update the dormant `prompt_session` refusal literal to
     `"Antigravity (Farhelm)"`.
   - `crates/farhelm/src/agent_instructions.rs`: update the human-readable agent list to `Antigravity (Farhelm)` while
     keeping `--agent antigravity-acp` intact.
   - `crates/gui/farhelm-gui/src/direct_agent/view.rs`: update `EXPERIMENTAL_NOTICE` to
     `"Experimental: Farhelm renders this session directly instead of in a terminal. Behavior may still change."`.
   - `crates/gui/farhelm-gui/src/terminal/set.rs`: update `main_tab_words` experimental hover help to
     `"Show the session's agent view (experimental)"`.
   - `crates/gui/farhelm-gui/src/direct_agent/slash.rs`: widen `ORIGIN_WIDTH` (currently `124.0`) just enough for
     `"Antigravity (Farhelm)"` to pass `every_origin_name_fits_the_pill_slot` under the real text system while keeping
     narrow-menu layout tests green, and update its doc comment.
2. **Tests and code comments:**
   - Update display-name assertions and label-derived element IDs (`launcher-harness-Antigravity (Farhelm)`,
     `launcher-model-option-Antigravity (Farhelm)-...`) across `farhelm-proto`, `farhelm-supervisor`, `farhelm-helm`,
     `farhelm` (including drift compile test `crates/farhelm/tests/e2e/real_agent_capture/drift/declared_command.rs`),
     and `farhelm-gui` (`launcher/`, `templates/`, `settings/`, `session_list/`, `session_pane/`, `direct_agent/`,
     `terminal/set/`).
   - Add unit test coverage in `direct_agent/tests.rs` and `terminal/set/tests.rs` verifying the harness-neutral
     experimental notice and Agent tab tooltip (citing the `direct_agent/tests.rs` test on `R-MVNCQ` and the
     `terminal/set/tests.rs` test on `CONTRACT/direct-agents.md` `R-X7A0R`).
   - Sweep all comment-only Rust files mentioning `Antigravity (ACP)` (the 23 single-line files plus the line-wrapped
     comment in `crates/gui/farhelm-gui/src/permission.rs`) and the docstring comment in `scripts/test-gui-agent.py` so
     code comments use `Antigravity (Farhelm)` (preserving mentions of `antigravity-acp`, `agy acp`, and
     `Antigravity (TUI)`).
   - Verify narrow-width layout tests (`launcher/view_tests.rs`, `search_view_tests.rs`, `recents_view_tests.rs`,
     `settings/tests.rs`) pass with the longer label.
3. **GUI goldens:**
   - Update literal `"Antigravity (ACP)"` strings in `crates/gui/farhelm-gui/src/goldens/foundations.rs`
     (`radio-group-variants`) and `crates/gui/farhelm-gui/src/goldens/launcher.rs` (`launcher-experimental-agent*`).
   - Run `scripts/check-gui-goldens.py --update`, visually inspect every changed golden image (foundations, launcher,
     direct-agent, settings), and publish via `scripts/gui-goldens.py publish` so
     `crates/gui/farhelm-gui/tests/goldens.txt` stays green on `main`.
4. **Specs, manifests, editorial rules, docs note, changelog, and TODO:**
   - Apply every rule edit and manifest edit listed under `## Spec compliance` `### Must change`, plus the new dated
     `spec-lore/HISTORY.md` entry for `R-GXK7M` and `R-4DGJ9` reconciliation.
   - Update `docs/harness-drift-tests.md`.
   - Read `website/AGENTS.md` and `website/EDITORIAL_RULES.md` in full, then update the two `"Antigravity (ACP)"`
     entries in `website/EDITORIAL_RULES.md` (lines 125 and 144) to `"Antigravity (Farhelm)"` (noting `antigravity-acp`
     stays the CLI selector).
   - Add a brief factual pointer note under `website/docs-notes.d/` flagging the rename from `Antigravity (ACP)` to
     `Antigravity (Farhelm)` for the next docs refresh (noting `--agent antigravity-acp` and published release shots
     stay unchanged, and that the launcher chip element ID changed).
   - Remove `review_feedback_queue/trailing-experimental-direct-agent-hardcodes-antigravity.md` and its entry in
     `review_feedback_queue/INDEX.md` (both findings are resolved by PR 1; no `TRIAGE_OUTCOMES.md` entry exists).
   - Add a `changed` changelog fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").
   - Remove the covered TODO entry from `TODO.md`.

## Expected complexity

- **Extends:** Existing exhaustive display-name functions and `ORIGIN_WIDTH` sizing constant.
- **Adds:** No new types, fields, wire messages, settings, or abstractions.
- **Touches:** Display-name strings, tests, GUI goldens, live specs/manifests, `website/EDITORIAL_RULES.md`,
  `docs/harness-drift-tests.md`, `website/docs-notes.d/`, `releasing/changelog.d/`, and `TODO.md`.

## Validation

Choose narrow validation per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
`.agents/validation.md` (running runtime tests through `python3 scripts/record-test-run.py`):

- Targeted unit tests across `farhelm-proto`, `farhelm-supervisor` (`service::core`), `farhelm-helm` (`custom_agents`,
  `templates`, `agent_requests`), `farhelm` (`agent_instructions`), and `farhelm-gui` (`launcher`, `templates`,
  `settings`, `session_list`, `session_pane`, `direct_agent`, `terminal::set`, including real-text-system
  `every_origin_name_fits_the_pill_slot`).
- Workspace `--all-targets` compile / `cargo clippy --all-targets -- -D warnings` (ensuring live drift tests like
  `declared_command.rs` still compile without running live vendor turns).
- `scripts/check-gui-goldens.py` (update + visual inspection + `scripts/gui-goldens.py publish` + clean verify).
- `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` (required because `R-X38P6` and `R-TW6AZ`
  headings change), `python3 releasing/check-changelog.py format`, `python3 -B scripts/check-test-sleeps.py` (when
  changing Rust tests), and `dprint check`.
- User-visible in-app wording changes, so step 11's holistic user-facing text review
  (`.agents/user-facing-text-review.md`) applies.

## How to run this goal

- **Checkout.** Confirm the nearest Git worktree or jj workspace containing your working directory belongs to
  `scode/farhelm` (checking remotes by host, owner, and name). If not, stop before touching anything (including the log)
  and report it. Every project path here is relative to that checkout's root.
- **Resuming.** Your working log is the record `plan/rename-antigravity-farhelm`: find its `log.md` with
  `cargo xtask records path plan/rename-antigravity-farhelm` once you hold the claim. If it exists, read it, cross-check
  against VCS and open PRs, and resume; otherwise start fresh. Follow the `agent-resumeable` skill with that log path.
- **Setup, blocking, and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Explicit **no-workhorse mode**: do the work at your own model and effort. Never invoke, load, or
  follow `scode-galaxy-brain` or `scode-model-routing` (if galaxy-brain is active, stop it). Same-model sub-agents at
  your own effort are fine at your judgment where they save time; separate worktrees or jj workspaces are fine if
  needed, while you own the `jjstack` stack and every PR. The sub-agents required by `plans/AGENTS.md`, "Sub-agents this
  file requires" (resume check, cold reads, spec-compliance review, user-facing text review) are exempt from any
  delegation restriction.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin` (or on this plan's own open PRs when resuming,
  never on another plan's). Bookmark is `plan/rename-antigravity-farhelm/01-rename-antigravity-farhelm`. PRs stay
  drafts; never mark ready and never merge. Restructure a PR that needs fixing rather than stacking a fixup PR on top.
  Do not rebase onto `main@origin` mid-run or before delivery.
- **Review gate.** Before finishing the PR, delegate a review to a single fresh-context agent on **opus** at **high**
  reasoning effort (launched natively or via `scode-harness-shellout`), with this exact charter: review the PR's changes
  for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against this goal's acceptance
  criteria), design (whether the shape of the change fits the codebase and the goal, and whether a simpler shape would),
  and idiomatic code for the languages involved; report findings to a named file, most severe first, with the file, the
  quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Supply the checkout root, the
  commit range, this goal file, the findings path, and `.agents/test-authoring.md` verbatim for test changes. Address
  findings before moving on.
- **Scope reassessment.** Before implementing a substantial departure from the outline — or after repeated corrective
  reviews on the same component — run a fresh-context review at your own model and effort with this charter:
  > Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
  > has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing
  > facility or narrower supported behavior would suffice. Where the plan builds something that does substantially the
  > same job as an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve
  > both uses, or whether keeping them separate is better because sharing would blur two different contracts, and what
  > generalizing would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against
  > each other: a plan is not simpler for copying a mechanism, and not better for generalizing one nobody else needs.
  > Propose the smallest coherent design that avoids needless duplication. Challenge planner-authored requirements;
  > identify any simplification that would change an explicit user requirement or repository constraint, and mark any
  > reuse-versus-duplication choice that is a close judgment call rather than clear-cut. Report concrete findings and
  > alternatives, or say no unnecessary complexity or duplication was found. Do not manufacture objections, add
  > safeguards to justify an unnecessary subsystem, or add abstraction to justify a generalization. Write findings to
  > the supplied private file; change no product files or VCS state.
- **Resource watchdog.** Right after the resume protocol and before the first delegation or heavy build, start the
  `scode-build-goal` skill's `scripts/watchdog` per `scode-build-goal`, "Resource watchdog" (including its startup
  verification), placing its status file at `farhelm-plan-rename-antigravity-farhelm-watchdog.json` in the parent
  directory of the executing checkout (never inside the record directory). Run `watchdog check` before heavy launches
  and at natural boundaries, act on shortages, and stop the monitors when done.
- **Decisions.** Log consequential implementation choices in the working log with a `DECISION` label and the
  alternatives considered.
- **Unattended fallback & no questions.** Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the
  maintainer anything in conversation, not even an optional question or offer. Resolve routine forks within scope and
  log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule
  change that needs the maintainer is a block per `plans/.agents/executing.md`, "Executing one plan" (step 10). Put
  things worth knowing and possible follow-ups in the delivery report.
- **Conventions.** Commit messages, changelog fragments, code rules, docstrings/comments, and validation follow
  `AGENTS.md`. Do not edit `website/src/content/docs/`.

## Done

The PR above exists as a draft, has passed its review gate and spec-compliance / user-facing text checks, and meets all
acceptance criteria (with the latest `## Decisions` entry, if any, satisfied). Delivering the report is the executor's
closing step, not part of this goal.

## Spec compliance

Checked during execution per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review" (for this one-PR plan, a single combined step-8/step-11 spec
review covering the final candidate satisfies both). Any unlisted rule change that needs the maintainer under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-48XTJ` (`INTERNALS.md`) & `R-MVNCQ` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Keep per-harness
  dispatch in the harness map; `EXPERIMENTAL_NOTICE` and `main_tab_words` name no specific harness in shared code.
- `R-B9WN9` (`CONTRACT/global.md`) & `R-K9N6P` (`INTERNALS.md`): Keep raw terminal mode, `Antigravity (TUI)`, all other
  terminal names, and ACP protocol behavior intact.
- `R-4DGJ9`, `R-SMCM7`, `R-F64VS`, `R-JF35D` (`INTERNALS.md`): Reconcile every spec file naming the old display name,
  record the display-name change in `spec-lore/HISTORY.md`, and keep CLI flags/selectors unchanged.
- `R-EJJFQ`–`R-F9NYV` (`CONTRACT/harness-antigravity.md`): Leave `Antigravity (TUI)` options, trust, hooks, and model
  ownership unchanged.
- `R-X7A0R`, `R-QHC43` (`CONTRACT/direct-agents.md`), `R-51AQN` (`direct_agent/INTERNALS.md`), `R-44AXK`, `R-VE9DD`,
  `R-SAMRN` (`farhelm-gui/INTERNALS.md`), `R-QXVGM` (`CONTRACT/launcher-composer.md`): Keep prominent launcher
  experimental badges/callout and quiet open-session marks intact; keep `ORIGIN_WIDTH` computed with `flex_none()` and
  tested under the real text system; keep `(component, domain id)` element IDs.
- `R-A2BX8`, `R-ZD671`, `R-V6CP2` (`SHARED/running-sessions.md`), `R-AF6SM`, `R-GHG95`, `R-BHMV9`, `R-62WE3`
  (`farhelm-proto/CONTRACT.md`), `R-CWSC0`, `R-1JE66`, `R-KXF2K`, `R-7K330` (`farhelm-proto/src/launch/CONTRACT.md`),
  `R-FZ8NX`, `R-7J8AC`, `R-W79B6` (`CONTRACT/durability-and-upgrades.md`): Keep `"antigravity-acp"` wire/storage
  serialization, `agy acp` argv, create fingerprints, and custom-agent ID reservation (`R-8TTK1`) unchanged; no protocol
  bump.
- `R-WF3TF`, `R-Z7720`, `R-G98D3` (`CONTRACT/agent-cli-core.md`), `R-M69AZ`, `R-YHNGN` (`CONTRACT/agent-cli-launch.md`),
  `R-V03Z5`, `R-Y95TV` (`farhelm-helm/src/agent_requests/CONTRACT.md`), `R-RH61W`, `R-ZZXEG`, `R-RMDS0`
  (`farhelm/src/agent/CONTRACT.md`): Keep CLI selector `--agent antigravity-acp`, `farhelm agent agents` ID
  `"antigravity-acp"`, `farhelm agent sessions` `agent` column `"antigravity-acp"`, and JSON schema version 8 unchanged
  while updating human-readable display names.
- `R-EYQVX`, `R-T7A0N` (`CONTRACT/launcher-composer.md`), `R-0WA5C`, `R-QTED7`, `R-AB9VF`
  (`CONTRACT/launch-agent-options.md`), `R-GY219` (`CONTRACT/notifications-alerts.md`), `R-G7VND`, `R-TSY1J`, `R-57121`,
  `R-HD5JQ` (`CONTRACT/session-view.md`), `R-4J7VJ`, `R-DQXPF`, `R-01W00`, `R-KBCWJ`
  (`CONTRACT/desktop-chrome-and-ui.md`), `R-XK5ZE` (`harness/CONTRACT.md`): Preserve launcher search, TUI hints,
  notifications wording, tab fit, hover help, and accessible names.
- `R-N0Z5E`–`R-ACCKR` (`farhelm-supervisor/src/direct_agent/CONTRACT.md`) & `R-BWH48`–`R-RG0ME`
  (`farhelm-supervisor/src/service/core/CONTRACT.md`): Keep supervisor direct-agent and lifecycle mechanics untouched.

### Must change

All edits below follow directly from the maintainer's verbatim TODO entry and
`efforts/direct-agent-experience.md#what-to-call-the-two-interfaces` (none required a separate maintainer spec-authority
gate). Apply every one in PR 1:

- **`CONTRACT/harness-antigravity.md`**:
  - Manifest `scope`, intro prose, and `**Antigravity (ACP)**` summary heading: replace `Antigravity (ACP)` with
    `Antigravity (Farhelm)`.
  - **``R-GXK7M``** (summary & detail): Current: ``Antigravity (ACP) is an experimental agent type...`` /
    ``the display name \``Antigravity (ACP)\```. New: ``Antigravity (Farhelm) is an experimental agent type...``/``the
    display name \`Antigravity (Farhelm)\```(keep``antigravity-acp``and``agy
    acp``; optionally add ``antigravity_acp_has_its_hyphenated_wire_word``to``enforced_by`).
  - **`R-X38P6`** (summary & heading `### R-X38P6: Antigravity (ACP) permissions`): replace `Antigravity (ACP)` with
    `Antigravity (Farhelm)`.
  - **`R-JE2Q9`**, **`R-CGZ9J`**, **`R-C30Z4`** (summary & detail), **`R-7SXR6`** (summary): replace `Antigravity (ACP)`
    with `Antigravity (Farhelm)`.
  - **`spec-lore/HISTORY.md`**: append a dated entry for `R-GXK7M` recording the display-name change from
    `Antigravity (ACP)` to `Antigravity (Farhelm)` and the `R-4DGJ9` reconciliation across the spec tree, citing the
    TODO entry and `efforts/direct-agent-experience.md#what-to-call-the-two-interfaces` (preserve existing historical
    entries verbatim).
- **`CONTRACT/direct-agents.md`**:
  - Manifest `scope`, intro prose, **`R-X7A0R`** detail (``display name (`Antigravity (ACP)`)``), and **`R-ATSYP`**
    detail (`(Antigravity (ACP): R-7SXR6)`): replace `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`CONTRACT/launch-agent-options.md`**: **`R-GGZXH`** detail, **`R-ANTM3`** detail, **`R-98DHP`** detail: replace
  `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`CONTRACT/launcher-composer.md`**: **`R-5N5HH`** detail: replace `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`CONTRACT/notifications-alerts.md`**: **`R-E7RV8`** summary and detail: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)` (leave `Antigravity (TUI)` unchanged).
- **`CONTRACT/agent-cli-launch.md`**: **`R-26DT9`** summary and **`R-CYK8Y`** detail: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)`.
- **`CONTRACT/agent-integration.md`**: **`R-WZ1M0`** summary & detail, **`R-0QJFB`**, **`R-FN3KM`**, **`R-KPPX6`**
  details: replace `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`CONTRACT/agent-cli-approvals.md`**: **`R-PQBQ7`** detail: replace `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`CONTRACT/notifications-notices.md`**: **`R-FYSQJ`** detail: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)`.
- **`CONTRACT/session-creation.md`**: **`R-QD59H`** and **`R-Q5K2X`** details: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)`.
- **`CONTRACT/session-status-row.md`**: **`R-X3YRS`** detail: replace `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`CONTRACT/sessions-restart.md`**: **`R-4JAN2`** summary, **`R-K9YVJ`** and **`R-JCVYT`** details: replace
  `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`crates/farhelm-proto/src/launch/CONTRACT.md`**: **`R-50PZM`**, **`R-TZYXB`**, **`R-Q9RWS`** details: replace
  `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`crates/farhelm-helm/src/launches/CONTRACT.md`**: **`R-1MZQ5`**, **`R-DHX8N`**, **`R-MDN9D`** details: replace
  `Antigravity (ACP)` with `Antigravity (Farhelm)`.
- **`crates/farhelm-helm/src/launches/INTERNALS.md`**: **`R-TW6AZ`** summary & heading
  (`### R-TW6AZ: Antigravity (Farhelm)`) and **`R-T25SQ`** detail: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)`.
- **`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`**: manifest `summary`, intro prose, **`R-A6JEC`**,
  **`R-3CZP5`** (both occurrences), **`R-BWGME`**, **`R-HCKBW`** details: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)`.
- **`crates/farhelm-supervisor/src/service/capture/CONTRACT.md`**: **`R-X4A5H`** detail: replace `Antigravity (ACP)`
  with `Antigravity (Farhelm)`.
- **`crates/farhelm/src/agent/CONTRACT.md`**: **`R-7XYR0`** detail: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)` (keep wire word `antigravity-acp`).
- **`crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`**: **`R-AVXBQ`** detail: replace `Antigravity (ACP)` with
  `Antigravity (Farhelm)`.
- **Manifest honesty fixes (PR 1):**
  - `crates/farhelm-proto/CONTRACT.md`: add `"harness-antigravity"` to `implements`.
  - `crates/farhelm/src/agent/CONTRACT.md`: add `"harness-antigravity"` to `implements` and
    `implements_rules = ["R-X7A0R"]`.
  - `website/CONTRACT.md`: add `"harness-antigravity"` and `"direct-agents"` to `[[docs]]` for `agent-wrappers.md` and
    `custom-commands.md`, and add `"harness-antigravity"` to `[[docs]]` for `using/settings.md`,
    `using/work-in-a-session.mdx`, `using/session-list.mdx`, and `using/start-a-session.mdx`.

### Concern checklist

- Supervisor wire (`R-3BX7G`): no — wire word `"antigravity-acp"` and protocol stay unchanged.
- Terminal and agent host wire (`R-6D400`): no.
- Release site and web (`R-RDJKN`): no.
- Persisted state (`R-ZM4W8`): no — stored launches/templates/preferences use `"antigravity-acp"`, unchanged.
- Running sessions (`R-QMPWJ`): no.
- Installer and updater layout (`R-C5698`): no.
- Snapshot fixtures: yes — GUI golden scenes (`goldens/foundations.rs`, `goldens/launcher.rs`, `tests/goldens.txt`)
  update and are visually inspected (`CONTRACT/harness-antigravity.md`, `CONTRACT/direct-agents.md`).
- CLI surface agents are taught: yes — `crates/farhelm/src/agent_instructions.rs` prose list and `farhelm agent agents`
  display name update while `--agent antigravity-acp`, `farhelm agent sessions`, and JSON schema stay unchanged
  (`crates/farhelm/src/agent/CONTRACT.md`, `CONTRACT/harness-antigravity.md`, `CONTRACT/direct-agents.md`).
- Outbound connection, credential flow, trust decision, or destructive action: no.
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": resolved — pre-existing hardcoded
  `"Antigravity (ACP)"` in `direct_agent/view.rs` and `terminal/set.rs` is replaced with harness-neutral static wording
  (`INTERNALS.md` `R-48XTJ`, `direct_agent/CONTRACT.md` `R-MVNCQ`).

## Release note

No release note needed.
