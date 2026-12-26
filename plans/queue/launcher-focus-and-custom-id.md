# Safe launcher focus return and carry required custom agent ID into Add custom agent

NOTE: This is a plan for an unattended run, not a spec. The module spec tree (`AGENTS.md`, "Farhelm agent instructions")
stays authoritative over anything this file says, except where this file carries a spec edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

## Checkout and resume protocol

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at `scode/farhelm` (SSH and
HTTPS URLs both match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and say that the goal must be started from a checkout of `scode/farhelm`. Every project path in this file is
relative to the root of the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan". Once you hold the plan's claim, run
`cargo xtask records path plan/launcher-focus-and-custom-id`; `log.md` in that directory is this plan's working log
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that
`log.md` path. If `log.md` already exists, read all of it and resume where the previous session left off, cross-checking
against VCS state and any open `plan/launcher-focus-and-custom-id/*` PRs rather than starting over. If it does not
exist, this is a fresh start.

## Execution mode, PR discipline, and watchdog

- **No-workhorse mode (explicit maintainer requirement):** Do not send any unit of your own decomposition to a weaker
  model or lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point; if galaxy-brain is already active, stop it (this file is the maintainer's instruction to do so). Sub-agents
  at your own model and effort are allowed whenever they finish work sooner without costing quality (concurrent writers
  use separate worktrees or jj workspaces whose results you merge back). Launch any model you cannot reach natively via
  `scode-harness-shellout`. You own the stack and every PR.
- **Exempt reviews:** The review gate below, scope reassessment (at your own model and effort), and the sub-agents
  listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review,
  user-facing text review) are exempt from any delegation ban.
- **PR discipline:** Build a linear stack of draft PRs using the `jjstack` skill on `main@origin` (or on this plan's own
  open PRs when resuming), never on another plan's PRs. Use the bookmark
  `plan/launcher-focus-and-custom-id/<nn>-<short-name>`. Restructure any PR that needs fixing instead of stacking a
  correction on top. Never mark a PR ready and never merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments", and "Tests and validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`). Never edit
  anything under `plans/`, `website/src/content/docs/` (except `custom-agent-contract.md`), or `scripts/docs-shots/`.
- **Decision logging:** Log every non-trivial design choice as `DECISION` in the working log with the alternatives
  considered.
- **Resource watchdog:** Right after the resume protocol and before any delegation or large build, arm the watchdog
  script `scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` (with symlinks resolved via `realpath`),
  following `scode-build-goal`, "Resource watchdog". Status file:
  `farhelm-plan-launcher-focus-and-custom-id-watchdog.json` in the parent directory of the executing checkout (never
  inside the record directory). Watched paths: the executing checkout root, `$HOME`, `/tmp`, the status file's parent
  directory, your scratch directory, and any worktree/build directory on another filesystem. Interval: 60 seconds,
  default alert levels.

### Scope reassessment

Before implementing a substantial departure from the outline below (a new subsystem, persistent state, compatibility
layer, or duplicate of an existing mechanism), or after repeated corrective reviews of the same component, run a
fresh-context sub-agent at your own model and effort with this charter in full, supplying this file, the current diff,
what changed and why, and the simpler alternative ruled out:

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

### Review gate

Before finishing any PR, run one fresh-context reviewer on **Opus at high effort** (explicit demand; launch natively or
via `scode-harness-shellout`). Supply the checkout root, commit range, output findings path in your scratch directory,
this file's goal/decisions/outline, the full text of `.agents/test-authoring.md` whenever tests or fixtures changed, and
this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before moving on, then run the spec-compliance review per `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11.

### Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, and no turn that ends waiting for a reply (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope yourself and log them as `DECISION`. If a decision only the
maintainer can make is needed (a material scope change, weakened guarantee, omitted behavior, or an unlisted rule change
that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push what is consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things worth knowing and possible follow-ups in the
delivery report as statements.

## Goal

Keep two related launcher/Settings improvements in one 2-PR stack:

1. **Safe non-billing focus return when a focused launcher Settings button disappears:** whenever closing Settings, a
   pushed update while Settings is open, or an async account re-read after Settings closes removes a focused
   `open_setup` (New sandbox setup line) or `open_fix` (launcher refusal alert) button, move focus to a safe non-billing
   control (`Open Settings → Recipes` kept visible for that return in New sandbox, `Cancel` in non-sandbox modes)
   instead of `Build snapshot` or `Launch`, while leaving focus alone if the user clicked without focusing the button
   (`R-DK175`) or moved focus elsewhere (`R-8E0C9`).
2. **Name the exact required custom agent ID in Restart with… and carry it into Add custom agent:** name the exact
   escaped required custom agent ID everywhere Restart with… explains a deleted custom agent (including the greyed
   Restart menu entry for Agent-tab sessions), carry that ID into `Settings → Add custom agent` without marking an
   untouched form dirty (including per-field edit-dot alignment under `R-EV4ZQ`) or overwriting an existing draft, and
   keep `"Supports session resumption"` an explicit unchecked user choice while updating its permanent help text to
   explain that Agent-tab sessions require it (unlike Command-tab sessions).

Original `TODO.md` entry (verbatim):

> **Return launcher focus to a safe non-billing control when a Settings button disappears, and carry the required custom
> agent ID into Add custom agent for Restart with…** Keep both pieces in one plan:
>
> - When closing Settings removes a focused launcher Settings button (`open_setup` on New sandbox's setup line from
>   `sandbox-launcher-polish`, or `open_fix` on a launcher refusal alert from `settings-links-at-control`), send focus
>   to a safe non-billing control (such as Open Settings → Recipes in New sandbox, kept visible for that return if
>   needed, or an existing safe control like Cancel in Restart with…) instead of Build snapshot or Launch, while leaving
>   focus alone if the user moved elsewhere or clicked without focusing the button.
> - Name the exact required custom agent ID everywhere Restart with… explains a deleted custom agent (including the
>   greyed Restart menu entry), carry that ID into Add custom agent without marking an untouched form dirty or
>   overwriting an existing draft, and keep "Supports session resumption" an explicit user choice while explaining that
>   Agent-tab sessions require it (unlike Command-tab sessions).
> - Note: the sandbox/container changed-host-identity wording requested alongside these already landed in `#6416`
>   (`88e5b7bc7`). From plan `settings-links-at-control`.

### Acceptance criteria

- Across all three disappearance timings of `open_setup` and `open_fix` — (1) pushed update while Settings covers the
  launcher (including a same-tick close-save push where `Open Settings → Recipes` was not yet drawn), (2) synchronous
  removal in `settings_closed`, and (3) async removal when `placement::reread_account` settles after Settings closes —
  focus moves to `Open Settings → Recipes` (kept visible for that return in New sandbox, dispatched via `ProviderUi` per
  `R-48XTJ`) or `Cancel` (`cancel_focus`) in non-sandbox modes, never to `Build snapshot` or `Launch`.
- Every disappearance path branches on `layers::top_layer(window, cx) == Some(layer)` (`R-RW94D`), using
  `focus::recover_in_layer_to(..., &Mark::take(cx), ...)` when topmost and `layers::return_instead_to` when covered.
- Clicking `open_setup`/`open_fix` without focusing it (e.g., macOS `set_click_focuses_controls(false)`) leaves focus on
  the original opener (`R-DK175`); moving focus elsewhere before async `reread_account` settles leaves focus where the
  user moved it (`R-8E0C9`).
- Every Restart with… explanation of a deleted custom agent names the exact required ID escaped via
  `HostText::from_host` inside `HostSentence` (`R-07RYQ`):
  1. Greyed Restart with… entry in the Restart menu for Agent-tab sessions (`launcher/entry.rs` ->
     `session_pane/header.rs`), keeping `R-3TSBX` (only lost resumption adds the extra Settings menu entry) and keeping
     `R-GAJC1` (Command-tab sessions stay openable into Restart with… from the Restart menu).
  2. Agent-tab Restart with… refusal alert and Launch button hover help (`launcher/custom_registration.rs` +
     `launcher/view.rs`), stating `"Supports session resumption"` is required.
  3. Agent-tab Restart with… More options status line (`launcher/view/more_options.rs`).
  4. Command-tab Restart with… refusal alert (`launcher/request.rs`), naming the required ID without demanding
     `"Supports session resumption"`.
- Clicking the Settings button (`Link::AddCustomAgent`) carries the required ID into `Settings → Add custom agent`:
  - Prefills `id` and sets `generated_id = None` so typing Display name keeps the carried ID.
  - Never overwrites an existing draft (`!self.dirty(cx)` and all fields empty, `!self.saving`).
  - Treats both an untouched prefilled form (`id == initial_id`, other fields empty) and a manually cleared all-empty
    form as clean: `dirty(cx) == false`, Save/Discard disabled, no unsaved-changes close prompt (`R-NS0X3`), and no
    field or section edited dot (`Editor::render` matches `dirty(cx)`'s baseline per `R-EV4ZQ`).
  - On Discard, restores `initial_id` with `generated_id = None`; after Save succeeds, clears `initial_id` so the form
    resets to a normal blank Add form with `generated_id = Some(String::new())`.
  - Leaves `"Supports session resumption"` unchecked (explicit user choice), while updating permanent `RESUME_HELP` to
    explain that Agent-tab sessions require it to restart (unlike Command-tab sessions, which use their own resume
    command), refreshing any affected settings GUI goldens (`goldens/settings.rs` renders `RESUME_HELP` across
    `AddCustomAgent` scenes and scrolled saved `CustomAgent` scenes) via `scripts/check-gui-goldens.py --update` and
    `scripts/gui-goldens.py publish` after visual inspection.
- `crates/gui/farhelm-gui/src/settings/custom_agents/CONTRACT.md` adds `"R-07RYQ"` to `implements_rules` and documents
  the `Editor::prefill_id` contract; all other specs in `## Spec compliance` are updated; the covered `TODO.md` entry is
  removed in PR 2.

## Decisions already made

### By the maintainer (2026-12-26)

- **New sandbox safe focus target (Option A):** Keep `Open Settings → Recipes` visible for that return in New sandbox
  (extending `R-X40DV` in `CONTRACT/environments-sandbox-sessions.md`), and target `Cancel` in non-sandbox launcher
  modes.
- **Resumption explanation placement:** Update the permanent help text (`RESUME_HELP`) under
  `"Supports session resumption"` in Add custom agent (updating affected `goldens/settings.rs` GUI goldens).
- **Command-tab deleted custom agent in Restart menu:** Keep `entry::custom_agent` Agent-tab only so Command-tab
  sessions stay openable into Restart with… (preserving `R-GAJC1` and keeping the one-click Add custom agent link
  reachable).
- **Review gate:** Single fresh-context reviewer on Opus at high effort.
- **Release note:** `No release note needed.` (no highlight; leave a `kind: fixed` changelog fragment per `AGENTS.md`).

### Repository constraints

- `R-DK175`, `R-KR9GC`, `R-8E0C9`, `R-RW94D`, `R-J71VR`, `R-60DWB`, `R-MGT79`, `R-8GH0R`: Move focus strictly through
  `focus::recover_in_layer_to` and `layers::return_instead_to` (never `window.defer` or raw GPUI focus calls), branching
  on `layers::top_layer(window, cx) == Some(layer)` on every disappearance path, including same-tick close-save pushes
  (`R-MBG7X`, `R-6XCCZ`).
- `R-EV4ZQ`, `R-NS0X3`: Field edit-dot baseline in `Editor::render` must match `dirty(cx)` exactly.
- `R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-3K9DF`: Escape host/session-stored custom agent IDs with `HostText::from_host` in
  `HostSentence` everywhere displayed, hovered, or spoken; pass raw ID into `TextInputState` for editing.
- `R-3TSBX`, `R-GAJC1`: Do not add an extra Settings menu entry for deleted agents, and keep Command-tab Restart with…
  openable in the Restart menu.
- `R-48XTJ`, `R-H9ZJQ`: Determine New sandbox safe-target support through `ProviderUi(target.provider()).build_notice()`
  (matching `recipe_builds()`'s exact gate), never by comparing `EnvironmentProvider::Tensorlake` in shared launcher
  code.
- Test file placement: add custom-agent Settings tests in `crates/gui/farhelm-gui/src/settings/tests.rs` (or inside
  `crates/gui/farhelm-gui/src/settings/custom_agents/`, never an unclaimed file under `settings/`).

## Implementation outline

Two PRs on `main@origin`:

1. **`plan/launcher-focus-and-custom-id/01-safe-focus-on-button-gone`** —
   `fix(gui): return focus to safe control when launcher Settings link goes`
   - `crates/gui/farhelm-gui/src/launcher/view.rs`, `view/placement.rs`, `view/recipe_build.rs`:
     - Pass `window` into `settings_closed` (via `RecipeBuilds`'s existing `AnyWindowHandle`).
     - Reuse `self.recipe_builds.row_went` directly (widening its doc comment or renaming it to `keep_open_settings`)
       rather than adding a parallel keep-visible flag. Gate the New sandbox safe target specifically on
       `self.draft.target.as_ref().is_some_and(|t| ProviderUi(t.provider()).build_notice().is_some())` (matching
       `recipe_builds()`'s exact gate, never comparing a provider enum in shared code): when present, set
       `row_went = true` and choose `self.recipe_builds.open_settings`; in all other modes, choose `self.cancel_focus`.
     - Extract one small private recovery helper on `Launcher` shared by `a_build_row_went`, `_pushed`,
       `settings_closed`, and `placement::reread_account` that computes the safe target, notifies if needed, and
       branches on `layers::top_layer(window, cx) == Some(layer)` (`R-RW94D`) between `focus::recover_in_layer_to` and
       `layers::return_instead_to`.
     - Track `drawn_setup` and `drawn_fix` written **only in `render()`** (do not clear them in `_pushed`). That handles
       all three disappearance timings cleanly with zero race-specific flags:
       - Pushed update while Settings is open: `_pushed` sees `drawn_fix && !has_fix_now` (or
         `drawn_setup && !has_setup_now`) and calls the shared helper (arming `layers::return_instead_to` while
         covered).
       - Synchronous removal in `settings_closed` AND same-tick close-save race (`R-MBG7X` + `R-6XCCZ` where a pushed
         fix removed `open_fix` on the exact tick Settings closed before `Open Settings → Recipes` had been drawn on the
         prior frame): because no `render()` occurred between `_pushed` and `settings_closed`, `settings_closed` still
         sees `drawn_fix && !has_fix_now` and calls the shared helper to keep `Open Settings → Recipes` visible and arm
         `focus::recover_in_layer_to` (or `return_instead_to` if covered by another layer) so the next frame recovers to
         the safe target rather than `Build snapshot` or `Launch`.
       - Async `placement::reread_account`: after updating `self.account`, check `drawn_setup && !has_setup_now` /
         `drawn_fix && !has_fix_now` and call the shared helper.
   - Specs:
     - `CONTRACT/environments-sandbox-sessions.md` (`R-X40DV` — note: NOT `environments-recipes.md`): update **both
       summary and detail** in product terms (no internal names like `open_setup`/`open_fix`) to state that **Open
       Settings → Recipes** also stays visible and receives focus when a focused Settings button on New sandbox's setup
       line or a refusal alert disappears (never **Build snapshot** or **Launch**), plus a dated entry in
       `spec-lore/HISTORY.md` citing `R-X40DV` and `R-9BKQW` (`R-SMCM7`).
     - `CONTRACT/settings-and-preferences.md` (`R-9BKQW`): update **both summary and detail** in product terms to add
       safe non-billing focus return when a focused launcher Settings button disappears across all three timings
       (preserving `R-DK175` and `R-8E0C9`).
     - `crates/gui/farhelm-gui/src/launcher/INTERNALS.md`: add a module rule documenting `open_setup`/`open_fix`
       disappearance recovery across all three timings.
   - Tests in `crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs` and `launcher/restart_with_tests.rs`:
     - All 3 disappearance timings (pushed while Settings open including same-tick close-save with all snapshots ready,
       synchronous `settings_closed`, async `reread_account`), asserting focus lands on `Open Settings → Recipes` in New
       sandbox and `Cancel` in Restart with… (never `Build snapshot` or `Launch`).
     - Non-focused macOS click (`focus::set_click_focuses_controls(false, cx)`) leaves focus on the original control.
     - Moving focus elsewhere before async `reread_account` settles leaves focus where the user moved it.
   - Add a `releasing/changelog.d/` fragment (`kind: fixed`).

2. **`plan/launcher-focus-and-custom-id/02-carry-custom-agent-id`** —
   `fix(gui): name deleted custom agent ID and prefill Add custom agent`
   - `crates/gui/farhelm-gui/src/launcher/custom_registration.rs`, `entry.rs`, `view.rs`, `view/more_options.rs`,
     `request.rs`:
     - Update `restart_refusal(&self, id: &str, element_id: &'static str)` (reusing `Remedy::sentence`'s caller-supplied
       `ElementId` idiom so `more_options.rs` and `view.rs` never collide on the same frame per `R-SAMRN`) to return
       `HostSentence` naming the escaped `id` (`HostText::from_host`) and stating for Agent-tab sessions that
       `"Supports session resumption"` must be enabled to restart; feed this to the greyed Restart with… menu entry
       (`entry.rs` -> `session_pane/header.rs`), Agent-tab refusal alert & Launch hover help (`view.rs`), and More
       options status line (`more_options.rs`).
     - Update Command-tab Restart with… refusal in `request.rs` (`restarting == true`) to return a `HostSentence` naming
       the escaped required `id` (without demanding `"Supports session resumption"`). Keep `entry::custom_agent`
       Agent-tab only (`R-GAJC1`) and keep `R-3TSBX` intact.
     - Carry `String` on `Link::AddCustomAgent(String)` via `restart_fix(id)` (matching
       `Link::CustomAgentResumption(String)` and `Link::Recipe(String)` — there is no `None` caller).
   - `crates/gui/farhelm-gui/src/settings/link.rs`, `settings.rs`, `settings/custom_agents.rs`:
     - In `Link::open`, call `dialog.prefill_add_custom_agent(id, cx)` when `Link::AddCustomAgent(id)` opens
       `Section::AddCustomAgent` (keeping `Target::CustomAgentName` as initial focus).
     - In `Editor` (`settings/custom_agents.rs`): add `initial_id: String` and `prefill_id(id, window, cx)`:
       - Refuse to overwrite with one minimal guard
         (`if self.stored.is_some() || self.saving || self.dirty(cx) || !self.id.text(cx).is_empty() { return; }`).
       - Set `id` text, `initial_id = id`, and `generated_id = None` so typing Display name never overwrites the carried
         ID.
       - Share one small helper
         (`id_edited(&self, draft) -> bool { !draft.id.is_empty() && draft.id != self.initial_id }`) between `dirty(cx)`
         and `Editor::render` (`R-EV4ZQ`) so both an untouched prefilled form (`id == initial_id` with all other fields
         empty) and an all-empty form (`id == ""` with all other fields empty) count as clean with no field or section
         edited dot.
       - On Discard (`restore`), restore `initial_id` (keeping `generated_id = None` when non-empty); on Save success
         (`Outcome::Done`), clear `initial_id` before `restore` so Add resets to a normal blank form with
         `generated_id = Some(String::new())`.
       - Keep `Editor.resumption == false` (explicit unchecked user choice) and update permanent `RESUME_HELP` to
         explain that Agent-tab sessions require `"Supports session resumption"` to restart, unlike Command-tab sessions
         which use their own resume command.
     - Inspect and update affected settings GUI goldens (`crates/gui/farhelm-gui/src/goldens/settings.rs` /
       `crates/gui/farhelm-gui/tests/goldens.txt`) via `scripts/check-gui-goldens.py --update` and
       `scripts/gui-goldens.py publish`.
   - Specs:
     - `CONTRACT/settings-and-preferences.md` (`R-9BKQW`): update **both summary and detail** in product terms to
       document carrying the required custom agent ID into Add custom agent without changing saved settings, dirtying an
       untouched form, or overwriting an existing draft, leaving `"Supports session resumption"` unchecked.
     - `CONTRACT/sessions-lifecycle.md` (`R-0B625`): update detail to state that a known deletion names the exact
       escaped required custom agent ID (`R-07RYQ`) and explains that `"Supports session resumption"` is required for
       Agent-tab sessions (unlike Command-tab sessions).
     - `CONTRACT/harness-custom.md` (`R-H4WEE`, `R-X0YPF`): update **both summary and detail** of `R-H4WEE` (Restart
       with… deletion explanation naming the exact escaped required ID per `R-07RYQ` and Agent-tab resumption
       requirement, with Command-tab exception in detail per `R-XR5J9`) and `R-X0YPF` (explicit unchecked resumption
       switch and permanent Agent-tab vs Command-tab help text); do NOT edit untouched `R-RJFDG`.
     - `crates/gui/farhelm-gui/src/settings/custom_agents/CONTRACT.md`: add `"R-07RYQ"` to `implements_rules`
       (`implements_rules = ["R-G9KB0", "R-07RYQ"]`) and add one module rule documenting `Editor::prefill_id`'s
       cross-module contract (clean baseline, `generated_id = None`, draft preservation, `R-EV4ZQ` edit-dot alignment,
       Discard/Save reset, explicit unchecked resumption) solely in `CONTRACT.md` (not duplicated in `INTERNALS.md`).
     - `spec-lore/HISTORY.md`: dated entry citing `R-9BKQW` / `R-X0YPF` (`R-SMCM7`).
   - Tests in `crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs`, `session_pane/header_tests.rs`, and
     `settings/tests.rs`:
     - Exact escaped custom agent ID across all 4 Restart with… surfaces (menu tooltip/accessible description, Agent-tab
       refusal alert/hover help, More options status line, Command-tab refusal alert); `R-3TSBX` and `R-GAJC1`
       preserved.
     - Opening Add custom agent from Restart with… prefills ID, disables `generated_id` so typing Display name keeps it,
       leaves `dirty() == false`, Save/Discard disabled, no ID or section edited dot (`R-EV4ZQ`), no close prompt
       (`R-NS0X3`), and `"Supports session resumption"` unchecked; clearing ID to all-empty stays clean with no dots;
       Discard restores `initial_id`; Save clears `initial_id`; existing non-empty draft is never overwritten.
   - Remove the covered entry from `TODO.md` and extend PR 1's `releasing/changelog.d/` fragment (or add PR 2's details
     to it).

## Done criterion

Both PRs exist and pass:

- `python3 scripts/record-test-run.py -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::|settings::|session_pane::header/)'`
- `python3 scripts/record-test-run.py -- python3 scripts/check-gui-goldens.py` (with updated `goldens.txt` published via
  `scripts/gui-goldens.py publish` after inspecting the affected `goldens/settings.rs` golden renders)
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-gui-lints.py`, `python -B scripts/check-test-sleeps.py`
- Opus high review gate per PR, step-8/step-11 spec-compliance reviews, and step-11 user-facing text review (since
  Restart with… messages and `RESUME_HELP` change), plus any latest `## Decisions` entry.

## Spec compliance

Planning routing commands:

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/launcher/view/placement.rs crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs crates/gui/farhelm-gui/src/launcher/view/more_options.rs crates/gui/farhelm-gui/src/launcher/custom_registration.rs crates/gui/farhelm-gui/src/launcher/entry.rs crates/gui/farhelm-gui/src/launcher/request.rs crates/gui/farhelm-gui/src/settings.rs crates/gui/farhelm-gui/src/settings/link.rs crates/gui/farhelm-gui/src/settings/custom_agents.rs crates/gui/farhelm-gui/src/session_pane/header_tests.rs`
- `python3 -B scripts/spec-for --part keyboard-focus`
- `python3 -B scripts/spec-for --part settings-and-preferences`
- `python3 -B scripts/spec-for --part harness-custom`
- `python3 -B scripts/spec-for --part environments-sandbox-sessions`

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below, if
it meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-DK175`, `R-KR9GC`, `R-8E0C9`, `R-VHSJ2`, `R-R6TZG`, `R-RBT5F` (`CONTRACT/keyboard-focus.md`), `R-JAXZF`
  (`CONTRACT/settings-and-preferences.md`): Leave focus alone on un-focused clicks or when the user moved on; keep focus
  inside the launcher on safe recovery and Restart with… starting on Cancel; expose warning/status/help text to
  assistive technology; never overwrite an existing custom-agent draft.
- `R-EV4ZQ`, `R-NS0X3`, `R-2743Q`, `R-7HPJ6`, `R-MBG7X` (`CONTRACT/settings-and-preferences.md`), `R-2JC9M`, `R-4ZHP5`
  (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`), `R-6XCCZ` (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`):
  Edited dots match `dirty(cx)` exactly; untouched prefilled and all-empty forms never prompt on close; same-tick
  close-save pushes still recover safely.
- `R-3TSBX`, `R-46TP5`, `R-CTR2H` (`CONTRACT/session-view.md`) & `R-GAJC1` (`CONTRACT/sessions-lifecycle.md`): Only lost
  resumption adds the extra Settings menu entry; Command-tab Restart with… stays openable in the Restart menu.
- `R-07RYQ` (`CONTRACT/security.md`), `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`, `R-N9C6S`, `R-95RYK`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Host-text escaping on all display/tooltip/a11y surfaces; raw ID
  in editable `TextInputState`.
- `R-8TTK1`, `R-XR5J9`, `R-B7AM8` (`CONTRACT/harness-custom.md`), `R-7K330`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`): Full validation on Save; preserve Command-tab's own resume-command
  model (no `"Supports session resumption"` requirement on Command-tab Restart with…); public custom-agent CLI contract
  stays unchanged.
- `R-J71VR`, `R-RW94D`, `R-MGT79`, `R-60DWB`, `R-8GH0R` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): Focus moves
  strictly via `focus::recover_in_layer_to` and `layers::return_instead_to` branching on `layers::top_layer`.
- `R-48XTJ` (`INTERNALS.md`), `R-H9ZJQ` (`crates/farhelm-helm/src/environment/CONTRACT.md`): Dispatch New sandbox safe
  target via `ProviderUi`, custom agents via `uses_custom_catalog()` / `custom_agent`.
- `R-DHHS2`, `R-8N38Y`, `R-B0KFE`, `R-6HFD1`, `R-G9KB0`, `R-NJES0`, `R-XWXS5`, `R-4J7VJ`, `R-01W00`, `R-ZXHK1`.

### Must change

- **`R-X40DV`** (`CONTRACT/environments-sandbox-sessions.md`, summary + detail; **Option A confirmed with the maintainer
  on 2026-12-26**):
  - **Current:** `Open Settings → Recipes` stays and receives focus when a finished snapshot build takes its button
    away.
  - **Planned:** Update both summary and detail (in product terms, no internal names) to state that **Open Settings →
    Recipes** also stays visible and receives focus when a focused Settings button on New sandbox's setup line or a
    refusal alert disappears (never **Build snapshot** or **Launch**). Record in `spec-lore/HISTORY.md` (`R-SMCM7`).
- **`R-9BKQW`** (`CONTRACT/settings-and-preferences.md`, summary + detail; **Option A & resumption-help choices
  confirmed with the maintainer on 2026-12-26**):
  - **Current:** Settings buttons open Settings at the control/page without changing settings and refresh messages on
    close; omits focus redirect on button disappearance and carrying the required custom agent ID.
  - **Planned:** Update both summary and detail (in product terms) to add (1) safe non-billing focus return (**Open
    Settings → Recipes** in New sandbox, **Cancel** elsewhere) when closing Settings, a pushed update while Settings is
    open, or an async account re-read removes a focused launcher Settings button (preserving `R-DK175` and `R-8E0C9`);
    and (2) Restart with…'s deleted-custom-agent Settings button carries the required custom agent ID into Add custom
    agent without dirtying an untouched form, overwriting an existing draft, or checking **Supports session
    resumption**. Record in `spec-lore/HISTORY.md` (`R-SMCM7`).
- **`R-X0YPF`** (`CONTRACT/harness-custom.md`, summary + detail; **permanent help choice confirmed with the maintainer
  on 2026-12-26**):
  - **Current:** Registers a custom agent with separate switches for resumption and reporting.
  - **Planned:** Update both summary and detail to state that **Supports session resumption** stays an explicit user
    choice and its permanent help text explains that Agent-tab sessions require it to restart (unlike Command-tab
    sessions). Record in `spec-lore/HISTORY.md` (`R-SMCM7`).
- **`R-0B625`** (`CONTRACT/sessions-lifecycle.md`, detail; **follows directly from verbatim TODO entry**):
  - **Current:** _"A known deletion of the registration, or its loss of resumption, explains why Restart is unavailable
    and removes the conversation requirement."_
  - **Planned:** Update detail to state that a known deletion names the exact required custom agent ID (escaped per
    `R-07RYQ`) and explains that **Supports session resumption** must be enabled to restart an Agent-tab session (unlike
    a Command-tab session).
- **`R-H4WEE`** (`CONTRACT/harness-custom.md`, summary + detail; **follows directly from verbatim TODO entry**):
  - **Current:** Existing launches keep commands/capabilities when a registration changes; Restart with recompiles using
    the current registration.
  - **Planned:** Update both summary and detail to state that when Restart with… explains a deleted registration, it
    names the exact escaped required custom agent ID (`R-07RYQ`) and, for Agent-tab sessions (not Command-tab,
    `R-XR5J9`), that **Supports session resumption** is required.
- **Manifest fix (`crates/gui/farhelm-gui/src/settings/custom_agents/CONTRACT.md`; routine):** add `"R-07RYQ"` to
  `implements_rules` (`implements_rules = ["R-G9KB0", "R-07RYQ"]`).
- **New module rule (`crates/gui/farhelm-gui/src/launcher/INTERNALS.md`; routine):** document `open_setup` / `open_fix`
  focus recovery across pushed updates while covered, synchronous `settings_closed` (including same-tick close-save),
  and async `placement::reread_account`.
- **New module rule (`crates/gui/farhelm-gui/src/settings/custom_agents/CONTRACT.md`; routine):** document
  `Editor::prefill_id`'s clean-baseline, `generated_id = None`, draft-preservation, `R-EV4ZQ` edit-dot, Discard/Save
  reset, and explicit unchecked resumption contract (single home in `CONTRACT.md`, not duplicated in `INTERNALS.md`).

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No.
- Path-independent concerns: Wire/protocol/format: No (GUI goldens updated for `RESUME_HELP`); Restart survival: No;
  Installer/updater/release site: No; CLI/terminal: No; Outbound/credentials/trust/destructive: Checked — opened
  `CONTRACT/keyboard-focus.md`, `CONTRACT/environments-sandbox-sessions.md` (`R-X40DV`),
  `CONTRACT/settings-and-preferences.md` (`R-9BKQW`), `CONTRACT/harness-custom.md`, `CONTRACT/sessions-lifecycle.md`;
  prevents accidental focus onto paid `Build snapshot` or `Launch` and escapes session-stored custom agent IDs
  (`R-07RYQ`); Per-harness/per-provider outside maps: Checked (`ProviderUi` dispatch and `uses_custom_catalog()` /
  `custom_agent` only, `R-48XTJ`).

## Release note

No release note needed.
