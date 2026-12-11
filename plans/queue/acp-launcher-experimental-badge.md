# Goal: Mark Antigravity (ACP) clearly as experimental in the launcher

## The goal

Make experimental directly integrated agents (currently `Antigravity (ACP)`, driven generically by
`LaunchHarness::is_experimental()` per `R-48XTJ`) unmistakably marked as experimental everywhere the user selects,
searches, or reviews them in the session launcher, while keeping open sessions quiet with zero steady-state height cost
(`R-X7A0R`, `R-HD5JQ`) and keeping red in the launcher reserved for permission danger (`R-QXVGM`).

### Acceptance criteria

1. **Agent chip treatment (Option A):** Experimental harnesses stay in place in `HARNESS_PICKER_ORDER` beside their
   siblings, keep `RadioOption` key = `harness_label` so element ID `launcher-harness-Antigravity (ACP)` stays stable
   (`R-SAMRN`), display an amber `Experimental` pill badge inside the chip (switching to white/translucent `on_fill`
   styling when selected on `accent_fill`), and show a subtle `1px solid warn_border` outline when unselected while
   keeping neutral `button_rest`/`button_hover`/`button_held` fills (no `warn_chip_bg` fill). The chip's accessible name
   and hover tooltip both clearly state that the integration is experimental (`R-R6TZG`, `R-4J7VJ`, `R-01W00`,
   `R-NJES0`).
2. **Prominent amber warning callout directly below the harness row:** Move the experimental warning out from below the
   Initial prompt up to **directly below the harness chip row** (and directly below `held_harness` in `Restart with`),
   above Model / Effort / Permissions, covering New, Clone, Replace with, and Restart with. Style it with existing theme
   tokens (`warn_bg_dim`, `1px solid warn_border`, a `3px solid warn` left accent bar, decorative `⚠`, and `warn_bright`
   prose), expose the warning text to assistive technology (`Role::Note` or `Role::Label` with `aria_label`, never
   `Role::Alert`, and no Tab stop per `R-E3V4R`/`R-R6TZG`), and use clear, harness-neutral prose stating that the
   integration is early/experimental, not yet expected to provide a good experience, and may change or break between
   releases, advising a standard terminal-mode agent for everyday work (never hardcoding `"Antigravity"` under a generic
   `is_experimental()` flag per `R-48XTJ`).
3. **Every other launcher surface showing the harness:**
   - Wide command-pane search results (`crates/gui/farhelm-gui/src/launcher/view/search/start.rs`, `Row::Harness`, plus
     `Row::HistoryModel` and `Row::Model` whenever `harness.is_experimental()`): show
     `warn_badge("Experimental", selected, palette)` beside the harness name.
   - Narrow popover search results (`crates/gui/farhelm-gui/src/launcher/view/search.rs` and
     `crates/gui/farhelm-gui/src/launcher/search.rs`): render `warn_badge("Experimental", selected, palette)` on
     `Row::Harness` (and `Row::HistoryModel`/`Row::Model` when experimental) for full wide/narrow parity (`R-W091R`,
     `R-KJ5VF`, `R-X7A0R`), and update `Row::Harness` hover help in `launcher/search.rs` to state that an experimental
     harness is experimental (`R-4J7VJ`).
   - `Restart with` held-harness row (`crates/gui/farhelm-gui/src/launcher/view.rs`, `held_harness`): append
     `warn_badge("Experimental", false, palette)` and include experimental status in its `aria_label`.
   - Recent setup rows (`start.rs::recent_choice`, narrow `view/search.rs::recent_lines`, and
     `crates/gui/farhelm-gui/src/launcher/recents.rs::selection_summary`): render
     `warn_badge("Experimental", selected, palette)` in both wide and narrow recent setup rows (wrapping
     `recent_choice`'s title row with `.flex_wrap()` if needed so 250 px panes never clip, matching `R-X7A0R`'s
     `"an amber Experimental badge wherever the harness appears"`), and update `recents.rs::selection_summary` (or
     `summary_without_wrapper`) so both `aria_label` and hover help expose experimental status to assistive technology
     (`R-R6TZG`, `R-NJES0`, `R-XWXS5`, `R-4J7VJ`).
4. **Template editor and open sessions untouched:** Do not modify the Launch Template editor (`templates/`). Keep open
   sessions (`Agent` tab `exp` chip, dim first-line notice, `· exp` footer) and `Settings → Agents` untouched.
5. **Theme tokens, goldens, specs, docs, and TODO:** Use only existing `crates/gui/farhelm-gui/src/theme.rs` tokens
   (`R-ZXHK1`), update affected GUI golden scenes/baselines (`tests/goldens.txt`), apply the approved spec edits in
   `## Spec compliance` and `spec-lore/HISTORY.md` (`R-4DGJ9`), update
   `website/src/content/docs/docs/using/start-a-session.mdx` and `website/src/content/docs/docs/agents/antigravity.md`,
   add/update launcher GUI tests, and remove the covered `TODO.md` entry in the last code PR.

## Decisions already made

The maintainer settled these decisions during planning. Do not silently reverse them:

- **Chip layout is Option A:** Keep experimental harnesses in place in `HARNESS_PICKER_ORDER` beside `Antigravity`, with
  an amber `Experimental` badge pill inside the chip and a subtle amber `warn_border` outline when unselected (no
  separate Experimental chip group, so `R-89C82` stays unchanged).
- **Launcher only (no template editor edits):** Do not touch `crates/gui/farhelm-gui/src/templates/` or
  `templates/CONTRACT.md`.
- **Amber warning colors only (never red):** Keep red reserved exclusively for permission danger (`R-QXVGM`).
- **Product rule updates approved:** The maintainer approved the exact wording updates for `R-X7A0R`
  (`CONTRACT/direct-agents.md`, superseding the 2026-12-08 confirmation) and `R-QXVGM` (`CONTRACT/launcher-composer.md`)
  recorded in `## Spec compliance`.
- **PR review gate:** Single fresh-context `gpt-6.2-sol` agent at `high` reasoning effort with the general review
  charter below.
- **Release note:** `No release note needed.` (recorded in `## Release note`; PRs still carry changelog fragments per
  `AGENTS.md`, "Changelog fragments").

## Implementation outline and requirement sources

### Requirement sources

1. **User request and later decisions (verbatim TODO + planning answers):**
   - TODO entry: _"Mark Antigravity (ACP) clearly as experimental in the launcher. There is no visual indication that
     Antigravity (ACP) is currently experimental when selecting or using it in the launcher. Make it obvious that it is
     experimental and not yet expected to provide a good experience."_
   - Settled layout: Option A (in-place chip with amber `Experimental` pill + subtle unselected `warn_border` outline),
     amber bordered callout with 3 px left bar directly below harness chips, launcher only (no template editor).
   - Settled product rules: `R-X7A0R` and `R-QXVGM` verbatim as listed in `## Spec compliance`.
2. **Binding repository constraints:**
   - `INTERNALS.md` (`R-48XTJ`, `R-4DGJ9`), `CONTRACT/direct-agents.md` (`R-X7A0R`), `CONTRACT/launcher-composer.md`
     (`R-QXVGM`, `R-89C82`, `R-1EK0W`, `R-E3V4R`, `R-W091R`, `R-YPHS5`, `R-169ME`, `R-7Y3X4`, `R-X617Z`, `R-EYQVX`,
     `R-5N5HH`).
   - `CONTRACT/global.md` (`R-KJ5VF`, `R-B9WN9`), `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-FSJA7`),
     `CONTRACT/desktop-chrome-and-ui.md` (`R-4J7VJ`, `R-01W00`), `CONTRACT/sessions-lifecycle.md` (`R-2YBBH`),
     `CONTRACT/session-view.md` (`R-TSY1J`, `R-HD5JQ`), `CONTRACT/harness-antigravity.md` (`R-GXK7M`).
   - `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-ZXHK1`, `R-NJES0`, `R-XWXS5`, `R-1A6DV`, `R-EC8PY`,
     `R-PPBCM`, `R-FD7CR`, `R-YPT41`, `R-CEG08`, `R-7KPFS`, `R-BHA03`, `R-N9C6S`), `crates/gui/farhelm-gui/INTERNALS.md`
     (`R-SAMRN`, `R-VZ0AB`), `crates/gui/INTERNALS.md` (`R-4K6V3`, `R-8MRC4`, `R-G645K`).
3. **Planner-proposed implementation choices (with reasons):**
   - **One small `components::warn_badge(label, on_fill, palette)` helper + `RadioOption` badge/outline builder:**
     Avoids 4 inline copies of the pill across `RadioGroup::chip`, `held_harness`, `start.rs::typed_choice`, and
     `start.rs::recent_choice`, keeps selected-state inversion (`on_fill` / `SELECTED_TEMPLATE_TAG_BORDER` /
     `SELECTED_TEMPLATE_TAG_GROUND`) bound to `RadioGroup`'s own `self.chosen`, automatically includes the badge word in
     the chip's `aria_label`, and stops misusing `RadioOption::catalog_label` (which is for untrusted custom-agent names
     and truncates). Do not generalize unrelated badges (`key_chip`, `opens_new_tag`, `approvals/card.rs`).
   - **Unselected `warn_border` outline without `warn_chip_bg` fill:** `OptionState::chip` uses neutral
     `button_rest`/`button_hover`/`button_held`, and `theme::Palette` has no warning-chip hover/held fill tokens. A
     `1px solid warn_border` outline stays cohesive on hover without inventing new theme tokens.
   - **Private ~15-line experimental callout helper in `launcher/view.rs`:** Keeps `refusal_alert` (`Role::Alert`)
     distinct from persistent informational guidance (`Role::Note` / `Role::Label`) and supports the 3 px `warn` left
     accent bar (which in GPUI uses a two-child wrapper like `settings/agent_trust.rs`). Do not extract a cross-module
     `components::Callout`.
   - **Harness-neutral `EXPERIMENTAL_NOTE`:** Keep `EXPERIMENTAL_NOTE` in `launcher/words.rs` generic (advising a
     standard terminal-mode agent for everyday work rather than naming `"Antigravity"`), satisfying `R-48XTJ` with zero
     new `LaunchHarness` API and without overloading `model_catalog()`.

### Repository-grounded outline and PR shape

Split cleanly into 1–2 small PRs (for example, PR 1: `components::warn_badge` + `RadioOption` badge/outline + component
golden update; PR 2: launcher surfaces, warning callout, tests, specs, `spec-lore/HISTORY.md`, docs, and `TODO.md`
removal):

1. `crates/gui/farhelm-gui/src/components/` (`mod.rs` / `warn_badge` helper + `radio_group.rs`) and goldens
   (`crates/gui/farhelm-gui/src/goldens/foundations.rs`, `tests/goldens.txt`):
   - Add a stateless `pub(crate) fn warn_badge(label: impl Into<SharedString>, on_fill: bool, palette: &Palette) -> Div`
     using existing `theme.rs` tokens (`warn`, `warn_badge_bg`, `on_fill`, `SELECTED_TEMPLATE_TAG_BORDER`,
     `SELECTED_TEMPLATE_TAG_GROUND`).
   - Extend `RadioOption` minimally with an optional warning badge (and unselected `warn_border` outline), ensuring
     `RadioGroup` renders the badge with `self.chosen` and includes the badge text in the chip's accessible name while
     keeping `key` unchanged (`launcher-harness-<label>`).
   - Update affected component/dialog golden scenes and baselines (`R-ZXHK1`).
2. `crates/gui/farhelm-gui/src/launcher/` (`words.rs`, `view.rs`, `view/choices.rs`, `search.rs`, `view/search.rs`,
   `view/search/start.rs`, `recents.rs`):
   - `words.rs`: rewrite `EXPERIMENTAL_NOTE` with clear, harness-neutral prose ("early/experimental, not yet expected to
     provide a good experience, may change or break between releases; use a standard terminal-mode agent for everyday
     work"), keep `choice_label` for text-only accessible labels where needed, and update doc comments citing
     `R-X7A0R`/`R-QXVGM`.
   - `view/choices.rs`: replace the `catalog_label` workaround with `RadioOption`'s warning badge (`"Experimental"`) +
     subtle unselected `warn_border` outline gated on `harness.is_experimental()`, and update chip hover tooltip to note
     experimental status.
   - `view.rs`: render the amber warning callout (3 px `warn` left bar, `warn_bg_dim`, `warn_border`, decorative `⚠`,
     `warn_bright`, `Role::Note` or `Role::Label` + `aria_label`, non-focusable) directly below the harness chips /
     `held_harness` in `agent_fields` (removing it from below Initial prompt), covering New, Clone, Replace with, and
     Restart with. In `held_harness`, append `warn_badge("Experimental", false, palette)` and include experimental
     status in `aria_label`.
   - `view/search/start.rs`, `view/search.rs`, `search.rs`, and `recents.rs`: render
     `warn_badge("Experimental", selected, palette)` on wide AND narrow `Row::Harness` (plus `Row::HistoryModel` /
     `Row::Model` when `harness.is_experimental()`), and on wide AND narrow recent setup rows (using `.flex_wrap()` on
     `recent_choice`'s title row if needed to avoid clipping at 250 px). Update `Row::Harness` hover help in `search.rs`
     and `recents.rs::selection_summary` (`summary_without_wrapper`) so recent rows' `aria_label` and hover tooltips
     expose experimental status in both wide and narrow modes.
3. Tests, specs, docs, and TODO:
   - Update/add tests in `crates/gui/farhelm-gui/src/launcher/view_tests.rs`, `search_view_tests.rs`,
     `recents_view_tests.rs`, and `restart_with_tests.rs` (verifying stable element ID
     `launcher-harness-Antigravity (ACP)`, chip accessible name & tooltip, callout placement directly below harness row
     across New/Clone/Replace with/Restart with, wide & narrow search/recent amber `Experimental` badges, recent-row
     `aria_label` & hover help, `held_harness` badge & `aria_label`, and non-focusability of the callout).
   - Update `CONTRACT/direct-agents.md` (`R-X7A0R` plus its frontmatter `scope` line, replacing
     `"quiet experimental callouts"`), `CONTRACT/launcher-composer.md` (`R-QXVGM`), and `spec-lore/HISTORY.md`
     (recording that the maintainer's decision supersedes the 2026-12-08 `R-X7A0R` confirmation and citing both
     `R-X7A0R` and `R-QXVGM`).
   - Update `website/src/content/docs/docs/using/start-a-session.mdx` (lines 105–107) and
     `website/src/content/docs/docs/agents/antigravity.md` (line 94) to describe the badge and prominent warning callout
     directly below the agent chips instead of `" · experimental"` and a quiet bottom note.
   - Remove the covered `TODO.md` entry in the last code PR, and add the changelog fragment per `AGENTS.md`, "Changelog
     fragments".

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort using the charter below verbatim. Supply the original request, decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A
new parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a
new mechanism that does the job of an existing one or a generalization the outline did not plan. A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the agreed
scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Give any same-model sub-agent bounded units within the
outline; unapproved new mechanisms are outside its task. If discovered mid-unit, leave that part unimplemented and
report the dependency back, with checks and incomplete work stated honestly.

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

## The checkout

This goal runs inside a checkout of `scode/farhelm`, identified by any remote pointing at GitHub repository
`scode/farhelm` (comparing host, owner, and name, SSH or HTTPS, with or without `.git`). The checkout is the nearest Git
worktree or jj workspace containing the session's working directory (a `.git` file counts as well as a `.git`
directory); an enclosing checkout is never tried after the nearest one fails. Confirm this first before the resume
protocol. If the nearest checkout is not `scode/farhelm`, stop before writing anything (no log, no edits) and report the
mismatch. Every repository path in this goal file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by rule (`plans/.agents/outside-files.md`, "Files
outside the repository"): run `cargo xtask records path plan/acp-launcher-experimental-badge` from the executing
checkout root and use `<record-dir>/log.md`. Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md`
already exists, read it in full and cross-check it against reality (VCS state, open
`plan/acp-launcher-experimental-badge/*` PRs, and any `## Decisions` entries appended to this plan file) before resuming
where the previous session left off; if it does not exist, start fresh. Follow `plans/.agents/executing.md`, "Executing
one plan", for record pushes, resume check, and closing.

## Execution mode

**No-workhorse mode** (explicitly selected for this plan). Do not send any unit of your own decomposition to a weaker
model or a lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
any point; if `scode-galaxy-brain` is already active when this run starts, this explicit no-workhorse choice is the
instruction to stop it.

Same-model sub-agents at your own model and effort are allowed at your judgment when they help finish sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers might conflict, while you own the
`jjstack` stack and every PR). The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
check, the cold reads of any Blocked question and of the delivery report, and the mandatory spec-compliance reviews at
steps 8 and 11 of `plans/.agents/executing.md`), are exempt from any restriction on delegation and run as fresh-context
read-only native sub-agents on your own model. The per-PR review gate keeps the exact model and effort demanded below,
and the scope reassessment review runs at your own model and effort. When a demanded model is unavailable natively, use
`$scode-harness-shellout` for launch mechanics.

## PR discipline

- Build a linear stack of reviewable draft PRs using the `jjstack` skill on top of `main@origin` (or the plan's own open
  `plan/acp-launcher-experimental-badge/*` PRs when resuming, never another plan's PRs), per
  `plans/.agents/executing.md`, "Executing one plan".
- Name bookmarks `plan/acp-launcher-experimental-badge/<nn>-<short-name>`.
- Keep every PR a **draft**; never mark a PR ready and never merge.
- Before every push of a plan bookmark, run `queue status` and confirm the line still carries your claim id, then push
  the records (`plan/acp-launcher-experimental-badge` and `executor`) before pushing the bookmark
  (`plans/.agents/executing.md`, step 9).
- Restructure commits in the stack rather than stacking corrective commits on top, including any open PRs built by an
  earlier run of this plan.
- Never edit anything under `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md` and `.agents/test-evidence.md`). Run `python3 -B scripts/spec-for check` before creating or
  updating any PR that edits a spec file or rule-ID citation.
- Remove the covered `TODO.md` entry in the last code PR.

## Review gate

Before finishing any PR in the stack, run an independent review with a **single fresh-context `gpt-6.2-sol` agent at
`high` reasoning effort** (explicit demand — never substitute a weaker model or lower effort; launch natively if
supported or via `$scode-harness-shellout` without hardcoding a CLI command here). Give the reviewer the full charter
below, the executing checkout root, the exact commit range or bookmark to review, and a private findings file in your
scratch directory; give it none of the executing session's conversation:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding in the stack before moving on. Remember this gate runs **in addition to** the mandatory
spec-compliance review in `plans/.agents/executing.md`, steps 8 and 11.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's resource
watchdog (`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved via `realpath`) to monitor memory and
disk for the rest of the run:

- **What it watches:** Status file at `farhelm-plan-acp-launcher-experimental-badge-watchdog.json` in the parent
  directory of the executing checkout (never inside the `plan/acp-launcher-experimental-badge` record directory, per
  `plans/.agents/outside-files.md`). Pass `--path` for the executing checkout root, `$HOME`, `/tmp`, the directory
  holding the status file, your scratch directory, and any worktree/build directory on another filesystem. Sampling
  interval: 60 seconds, with the script's default thresholds (disk under 5 GiB free or under 25% on volumes <20 GiB, or
  under 10% while <20 GiB; memory/cgroup under 10% available while <4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor at the maximum 30-minute timeout; keep both
  in step and run `check` after re-arming.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample ...`, as two separate
  runs via `skillette-codex-wake-on-exit`, then run `check`. On exit 10, acknowledge, re-arm observer (and restart
  sampler on `STALE`), run `check`, and act.
- **Verification:** Once per session before starting the real monitors, verify the delivery mechanism on throwaway
  status files in your scratch directory with `--interval 5` (`--synthetic-alert`, killing the sampler `pid`, and
  `--stall-after 2` for `STALE`), then stop the throwaway runs.
- **Fallback:** If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `watchdog check --status <file>` before every workload launch and at natural boundaries. Without
  `deno`, pause launches until installed.
- **Acting on it & lifecycle:** On `ALERT`/`WORSE` or failing `check`, pause launches, reclaim owned worktrees/caches,
  and resume only once `check` passes (or record as a blocker if nothing owned can free enough). On `STALE`/`ERROR`/dead
  sampler, stop any hung sampler (`pid` in status file) and restore monitoring before launching. Record handles, watched
  paths, and mechanism in `log.md`; stop owned monitors on close.

## Decision logging

Log consequential design or implementation decisions in `log.md` as they happen with a scannable `DECISION` label,
stating the alternatives considered and why you picked the chosen path.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential ones as `DECISION`. Remove
unnecessary planner-invented machinery when the requested behavior and repository constraints still hold.

Never ask the maintainer anything in conversation — not a direct question, not a harness question tool prompt, not an
optional "want me to also…?" offer (`plans/AGENTS.md`, "Unattended means no questions"). Every fork either stays within
settled decisions and specs (decide, log as `DECISION`, carry on) or requires a decision only the maintainer can make (a
material scope expansion, weakened guarantee, omitted required behavior, or an unapproved change to a root product rule
or approval-conditioned rule), in which case push consistent work and **block** per `plans/.agents/executing.md`,
"Executing one plan", step 10. Things the maintainer should know and possible follow-ups go into the delivery report as
statements, never as questions or blocks.

## Done criterion

The goal is achieved when a linear stack of draft `plan/acp-launcher-experimental-badge/*` PRs exists on top of
`main@origin`, every PR has passed its `gpt-6.2-sol` high review gate and the required validation, every planned spec
edit, golden update, and the `TODO.md` removal are included, and the latest `## Decisions` entry (if any) is satisfied.
Running the whole-stack spec-compliance review and delivering the report are the executor's closing steps
(`plans/.agents/executing.md`, steps 11–12), not part of this goal.

## Spec compliance

Execution must run the mandatory spec-compliance review (`.agents/spec-compliance-review.md`) on every PR that edits a
spec file and on the whole stack before delivery (`plans/.agents/executing.md`, steps 8 and 11). Any rule change not
listed under **Must change** below, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need
the maintainer"), is a block (step 10).

### Must honor

- `R-48XTJ` (`INTERNALS.md`): gate experimental marking strictly on `LaunchHarness::is_experimental()`, keeping
  `EXPERIMENTAL_NOTE` harness-neutral (never hardcoding `"Antigravity"` under a generic flag or branching on
  `AntigravityAcp` in shared code).
- `R-4DGJ9` (`INTERNALS.md`): record the maintainer's decision superseding the 2026-12-08 `R-X7A0R` confirmation in
  `spec-lore/HISTORY.md` and update the mapped docs pages (`start-a-session.mdx`, `antigravity.md`) in the same change.
- `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): use only `crates/gui/farhelm-gui/src/theme.rs` tokens
  for the badge, selected-state inversion, chip outline, and warning callout, and update affected GUI goldens
  (`tests/goldens.txt`).
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-4J7VJ`, `R-01W00` (`CONTRACT/desktop-chrome-and-ui.md`), `R-NJES0`,
  `R-XWXS5` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): expose experimental status to assistive technology on
  chips, search rows, recent setups, `held_harness`, and the warning callout, and update chip and `Row::Harness` hover
  help to explain experimental status.
- `R-KJ5VF` (`CONTRACT/global.md`) and `R-W091R` (`CONTRACT/launcher-composer.md`): mark experimental harnesses
  consistently across both wide side-pane rows (`start.rs`) and narrow popover rows (`view/search.rs` / `search.rs`).
- `R-89C82`, `R-1EK0W` (`CONTRACT/launcher-composer.md`): keep experimental harnesses in place in `HARNESS_PICKER_ORDER`
  and keep the Shells group (Bash/Zsh) last after agent chips and in its own search group.
- `R-E3V4R`, `R-169ME`, `R-7Y3X4`, `R-X617Z`, `R-EYQVX`, `R-5N5HH`, `R-YPHS5` (`CONTRACT/launcher-composer.md`),
  `R-FSJA7` (`CONTRACT/keyboard-focus.md`), `R-1A6DV`, `R-EC8PY`, `R-PPBCM`, `R-FD7CR`, `R-YPT41`, `R-CEG08`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): keep the warning callout non-focusable, keep `OptionRow`
  non-focusable, and preserve chip Tab order and Enter-to-launch behavior.
- `R-7KPFS`, `R-BHA03`, `R-N9C6S` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): host-supplied text beside
  experimental badges stays inside `HostText`/`HostSentence`.
- `R-SAMRN`, `R-VZ0AB` (`crates/gui/farhelm-gui/INTERNALS.md`): preserve `RadioOption` key = `harness_label`
  (`launcher-harness-Antigravity (ACP)`), use domain-based element IDs, and avoid `text!` in iterators.
- `R-2YBBH` (`CONTRACT/sessions-lifecycle.md`): keep `Restart with`'s held harness visible and its primary action's
  accessible name intact.
- `R-B9WN9` (`CONTRACT/global.md`), `R-TSY1J`, `R-HD5JQ` (`CONTRACT/session-view.md`), `R-GXK7M`
  (`CONTRACT/harness-antigravity.md`), `R-MVNCQ` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): leave raw
  terminal mode primary, Welcome pane excluding experimental agents, CLI display name/listing unchanged, and
  open-session quiet experimental callouts unchanged.

### Must change

1. **`R-X7A0R`** (`CONTRACT/direct-agents.md`) — **maintainer-approved at planning** _(supersedes 2026-12-08
   confirmation; record in `spec-lore/HISTORY.md` per `R-4DGJ9`; also fixes the pre-existing summary omission of
   `R-WF3TF`)_
   - **Current text (summary):**
     `Directly integrated agents are experimental and quietly marked so: the launcher, the session's Agent tab (an exp chip), a dim first-line notice in the session, the status line (· exp) and their own Settings → Agents page.`
   - **Approved new text (summary):**
     `Directly integrated agents are experimental and marked so: prominently in the launcher (an amber Experimental badge wherever the harness appears and an amber warning callout below the agent chips when selected), quietly in open sessions (the Agent tab's exp chip, a dim first-line notice, and · exp on the status line), and on their own Settings → Agents page; the agent CLI listing gains no field (R-WF3TF).`
   - **Detail & frontmatter:** Update `CONTRACT/direct-agents.md` frontmatter `scope` line (replacing
     `"quiet experimental callouts"`) and `R-X7A0R`'s detail to match (prominent amber `Experimental` badge across
     chips, wide/narrow search results including model/history-model rows, recent setups, and `Restart with`'s
     `held_harness`, plus amber warning callout directly below the agent chips when selected; quiet open-session
     callouts costing no steady-state height `R-HD5JQ` and keeping top-row fit `R-57121`; Welcome leaving experimental
     agents out `R-TSY1J`; agent CLI unchanged `R-WF3TF`). Cite both `R-X7A0R` and `R-QXVGM` in the dated
     `spec-lore/HISTORY.md` entry.
2. **`R-QXVGM`** (`CONTRACT/launcher-composer.md`) — **maintainer-approved at planning**
   - **Current text (summary):**
     `In the launcher, input refusals and request errors use yellow warning colors; loading messages and typing hints use ordinary text; permission danger stays red.`
   - **Approved new text (summary):**
     `In the launcher, input refusals, request errors, and experimental-agent badges and callouts use yellow warning colors; loading messages and typing hints use ordinary text; permission danger stays red.`

### Concern answers

- **`R-3BX7G` (supervisor wire):** No.
- **`R-6D400` (terminal/agent host wire):** No.
- **`R-RDJKN` (release site / web):** No — docs pages only (`start-a-session.mdx`, `antigravity.md`).
- **`R-ZM4W8` (persisted state):** No — `RadioOption` keys stay `harness_label`.
- **`R-QMPWJ` (running sessions):** No.
- **`R-C5698` (installer / updater layout):** No.
- **Path-independent checklist:**
  - Wire/persisted/snapshot format: No (GUI golden PNGs in `tests/goldens.txt` are visual UI fixtures under `R-ZXHK1`).
  - Restart survival / running session after update: No.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal agent view: No (`farhelm agent agents` keeps `Antigravity (ACP)` with no new field per
    `R-X7A0R` / `R-WF3TF`).
  - Outbound connection / credential / trust decision / destructive action: No (informational warning; YOLO danger stays
    red per `R-QXVGM`).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No — strictly driven by
    `LaunchHarness::is_experimental()` with harness-neutral warning prose (`R-48XTJ`).

## Release note

No release note needed.
