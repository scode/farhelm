# Plan: Remove `· exp` from the Farhelm prompt strip

## Goal

Remove the trailing `· exp` marker from the prompt strip in Farhelm-interface sessions across Antigravity (Farhelm) and
Codex (Farhelm), while keeping every other experimental indicator unchanged (the launcher's Experimental badge and
warning callout, the Agent tab `exp` chip, the dim first-line transcript notice, the Settings → Agents marking, and the
`LaunchHarness::is_experimental` classification).

Source TODO entry (verbatim):

> - **Remove `· exp` from the Farhelm prompt strip.** Beside the context meter it looks like another metric. Keep the
>   Agent tab chip and initial notice. Follow “Remove the experimental mark from the prompt strip” in the brief. Effort:
>   `efforts/direct-agent-experience.md`.

### Acceptance criteria

- No `· exp` label, empty trailing slot, stray separator, or spoken suffix appears on the prompt strip in Antigravity
  (Farhelm) or Codex (Farhelm) sessions (idle, working, with 0 or 16 queued prompts, with or without a context reading,
  under an open form, or on a closed/ended surface).
- Room at the far end of the strip is reserved only when prompts are queued (`N queued`). When nothing stands at the far
  end, the thin rule extends to the right edge; when a context reading fits, it aligns to the right edge (or one cell
  clear of `N queued` when prompts are queued), preserving the existing drop order (drop the 8-segment gauge first, then
  the whole reading).
- In narrow panes (down to 320 px at maximum text size), `N queued` retains its small control-size fallback before the
  command pill or setting values are cut (`R-Q52B9`, `R-F20D9`), while two-item far-end vertical stacking and the
  inter-item gap are removed.
- The Agent tab `exp` chip, the dim first-line transcript notice (`EXPERIMENTAL_NOTICE`), the launcher Experimental
  badge and callout, the Settings → Agents marking, the command pill, settings ribbon, key hint, draft height budgets,
  and all terminal sessions and shell tabs remain unchanged.
- Specs (`R-X7A0R`, `R-Q52B9`, `R-MVNCQ` including `enforced_by`, `R-F20D9`) and their `spec-lore/` history entries are
  reconciled in the same PR.
- Focused GUI tests pass for both Antigravity (Farhelm) and Codex (Farhelm), and updated light and dark GUI goldens are
  inspected and published (`crates/gui/farhelm-gui/tests/goldens.txt`).
- The covered TODO entry is removed from `TODO.md`, and a changelog fragment is added under `releasing/changelog.d/`.

## Decisions already made

- **Maintainer direction (`efforts/direct-agent-experience.md`, "Remove the experimental mark from the prompt strip",
  2026-12-27):** Remove `· exp` from the editor edge across Antigravity (Farhelm) and Codex (Farhelm) as one independent
  GUI change that lands before the separate Codex model-switch prompt-strip plan (`codex-model-confirm-and-notices.md`).
  Keep the launcher warning, Agent tab chip, first transcript notice, and experimental classification unchanged. Leave
  terminal sessions alone.
- **Execution mode (settled at planning):** No-workhorse mode (the executing session works at its own model, with
  same-model sub-agents allowed at its judgment, and no galaxy-brain).
- **Per-PR review gate (settled on planning questions page):** Option 1 — a single fresh-context agent with the general
  charter below on **opus** at **high** effort.
- **Release note (settled on planning questions page):** `No release note needed.` (recorded in `## Release note`).
- **Effort brief ownership (settled per `plans/.agents/planning.md`):** This is an ordinary code plan; leave
  `efforts/direct-agent-experience.md` untouched (leave `Status:`, direction, existing decisions,
  `## Review of remove-prompt-strip-exp`, and any new TODOs to plan review). Reassess the effort in the delivery report,
  explaining what was learned and recommending how much to take on next (or stopping).

## Implementation outline and requirement sources

### Requirement sources

1. **User request and settled decisions:** Verbatim TODO entry above; `efforts/direct-agent-experience.md` section
   `## Remove the experimental mark from the prompt strip` (2026-12-27); planning questions answers (Opus high per-PR
   reviewer; no release note highlight).
2. **Binding repository constraints:**
   - `CONTRACT/direct-agents.md` (`R-X7A0R`, `R-Q52B9`, `R-P2FZ3`, `R-0STE1`, `R-QHC43`, `R-3VV6W`, `R-ATSYP`,
     `R-TVR0D`, `R-N40W8`, `R-YC4WY`, `R-0HQSX`)
   - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-MVNCQ`, `R-F20D9`, `R-P8XKC`, `R-XJGTX`, `R-67S0N`,
     `R-CZFGC`) and `INTERNALS.md` (`R-7Q1B1`, `R-Q76YA`)
   - `CONTRACT/keyboard-focus.md` (`R-R6TZG`), `CONTRACT/desktop-chrome-and-ui.md` (`R-3WZ1J`),
     `CONTRACT/session-view.md` (`R-HD5JQ`, `R-57121`, `R-TSY1J`), `CONTRACT/terminal-core.md` (`R-7V91N`, `R-G77EW`,
     `R-E29QB`)
   - `INTERNALS.md` (`R-48XTJ`, `R-F64VS`, `R-4DGJ9`, `R-STXSN`, `R-SMCM7`)
   - `website/AGENTS.md`, "Regular changes do not edit docs pages" (never edit `website/src/content/docs/` or
     `scripts/docs-shots/`; optional pointer note in `website/docs-notes.d/` only for non-obvious gotchas)
   - `plans/AGENTS.md`, "Editing rules" (code PRs never touch `plans/`) and "Trivial fixes go in the work, not the
     report" (GUI goldens update and publish belong in this PR)
3. **Planner-proposed implementation choices (with reasons):**
   - Replace `StripFit.ends_stacked` with a single-purpose boolean (e.g., `queued_small`) and delete the two-item `ends`
     wrapper `div` in `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs`, rendering the optional `QUEUED_ID`
     element directly with `.flex_none().ml(fit.context.map_or(px(END_GAP), |fit| fit.cell))` (matching
     `context_reading`'s `.ml(fit.cell)` pattern). This preserves `R-Q52B9` / `R-F20D9` small-text sizing for `N queued`
     in narrow panes while eliminating the dead vertical-stacking container and keeping `QUEUED_ID`'s bounds tight.
   - Reuse existing `ContextFit::fit(spare, text, has_end, window)` and `end(width)` by passing `self.queued.is_some()`
     for `has_end` (they already right-align context flush to the edge and extend the `flex_1()` rule when `has_end` is
     false).
   - Add a thin `direct_sessions_for(harness)` helper (with existing `direct_sessions()` delegating to it) in
     `crates/gui/farhelm-gui/src/direct_agent/tests.rs` so Codex (Farhelm) strip coverage reuses the existing harness
     without duplicating test infrastructure, and run existing `terminal/set/tests.rs` and `direct_agent/tests.rs` tests
     to verify the Agent tab `exp` chip, first-line notice, and terminal-session invariants.

### PR breakdown (1 PR)

1. **`plan/remove-prompt-strip-exp/01-remove-prompt-strip-exp`**
   - **Prompt strip (`crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs`):**
     - Remove `Strip.experimental`, `EXP_TEXT` measurement, the two-item `ends` container, two-item `flex_col` vertical
       stacking, and the inter-item gap.
     - Keep the narrow-pane `SMALL_SIZE` fallback for `N queued` (replacing `ends_stacked` with `queued_small` or
       `small_end`) so 320 px at maximum text size with `16 queued` still honors `R-Q52B9` and `R-F20D9`.
     - Reserve far-end room only when `self.queued.is_some()`, pass `self.queued.is_some()` as `has_end` into
       `ContextFit::fit`, and extend the rule to the right edge when nothing stands on the right.
     - Update stale comments in `prompt_strip.rs` (module doc, `StripFit` field doc, `ContextFit::fit` doc, and remove
       the stale `R-X7A0R` citation on `DirectAgentView::prompt_strip`).
   - **View (`crates/gui/farhelm-gui/src/direct_agent/view.rs`):**
     - Remove `EXP_ID` and `EXP_TEXT` and update the module doc mention of `· exp`.
     - Keep `self.experimental`, `pub(crate) fn is_experimental` (also used by
       `crates/gui/farhelm-gui/src/terminal/set.rs` for the Agent tab `exp` chip), and `EXPERIMENTAL_NOTICE` intact.
   - **Specs and history (explicit co-change steps matching `## Spec compliance`):**
     - Update `CONTRACT/direct-agents.md` (`R-X7A0R` summary, `R-Q52B9` detail).
     - Update `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-MVNCQ` summary, heading, detail, and
       `enforced_by`; `R-F20D9` detail prompt-strip paragraphs).
     - Append dated 2026-12-27 entries to `spec-lore/HISTORY.md` (citing `R-X7A0R, R-Q52B9`) and
       `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (citing `R-MVNCQ, R-F20D9`) recording the
       supersession of the 2026-12-24 `· exp` strip mark.
     - Run `python3 -B scripts/spec-for check`.
   - **Tests and GUI goldens:**
     - Apply `.agents/test-authoring.md` (and supply its full text verbatim to the per-PR reviewer) and run
       `python -B scripts/check-test-sleeps.py` per `AGENTS.md`, "Tests and validation".
     - Update `crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs` and
       `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (including
       `an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line` so it asserts `EXPERIMENTAL_NOTICE` stays
       drawn on exit while `· exp` is absent, keeping `R-MVNCQ`'s `enforced_by` honest, and updating docstrings).
     - Cover Antigravity (Farhelm) and Codex (Farhelm), with and without context, 0 and 16 queued prompts, ordinary and
       compact widths including 320 px at maximum zoom (asserting `16 queued` drops to `SMALL_SIZE` and fits cleanly,
       context aligns to the right edge with 0 queued and one cell left of `N queued` when queued, and the rule extends
       to the right edge with nothing on the right), plus form and closed views reusing the strip.
     - Run existing tests covering the Agent tab `exp` chip, first-line notice, and terminal sessions
       (`crates/gui/farhelm-gui/src/terminal/set/tests.rs` and `crates/gui/farhelm-gui/src/direct_agent/tests.rs`).
     - Run `scripts/check-gui-goldens.py --update` (using the slot's remote boat/worker settings per
       `plans/.agents/outside-files.md`, "The maintainer's settings", when configured), visually inspect all light and
       dark golden diffs to confirm only the intended `· exp` removal and right-edge alignment changed, and publish the
       updated goldens (`scripts/gui-goldens.py publish` + updated `crates/gui/farhelm-gui/tests/goldens.txt`).
   - **Bookkeeping:**
     - Remove the covered TODO entry from `TODO.md` in this PR.
     - Add a changelog fragment under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments"
       (`python3 releasing/check-changelog.py format`).
     - Do not edit `efforts/direct-agent-experience.md` or `plans/`.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, adding a new layout subsystem,
changing `LaunchHarness::is_experimental`, or duplicating test harnesses), run a fresh-context review at the executing
session's own model and effort using this charter verbatim, writing findings to a private file in the executor's scratch
directory:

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

Supply the original request, decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). Repeated corrective reviews of the same component also require
reassessing its necessity before another repair round. A close reuse-versus-duplication call within agreed scope is
decided and logged as `DECISION`. Any same-model sub-agent runs bounded units within the outline and reports unapproved
new mechanisms back instead of building them.

## The checkout

This goal runs inside the checkout the executing session runs in: the nearest Git worktree or jj workspace containing
the session's working directory (a `.git` file counts as well as a `.git` directory). Confirm before doing anything else
that at least one remote of that nearest checkout points at GitHub repository `scode/farhelm` (comparing host, owner,
and repo name across SSH or HTTPS URLs with or without `.git`). Never try an enclosing checkout if the nearest one
fails. If it does not match `scode/farhelm`, stop before the resume protocol, write nothing (including the log), and
report the mismatch. All project paths in this goal are relative to the executing checkout's root.

## Resume protocol

Immediately after confirming the checkout, resolve this plan's record directory by running
`cargo xtask records path plan/remove-prompt-strip-exp` from the checkout root (`plans/.agents/outside-files.md`, "Files
outside the repository"). Invoke the `agent-resumeable` skill anchored at `<record-dir>/log.md`. If `log.md` already
exists, read it in full and resume from where the prior session stopped — cross-checking against GitHub and VCS state
per `plans/.agents/executing.md`, "Executing one plan", step 7 — rather than starting over. If it does not exist, start
fresh.

## Execution mode

This goal explicitly requires **no-workhorse mode**:

- Do not send any unit of the executing agent's own decomposition to a weaker model or a lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this explicit no-workhorse choice is the user's instruction to stop it.
- Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
  costing quality (using separate worktrees or jj workspaces if concurrent writers might conflict; the executing agent
  owns the `jjstack` stack and every PR).
- Launch sub-agents natively when the required model is available natively, or through `scode-harness-shellout` when it
  is not.
- **Required exempt sub-agents (`plans/AGENTS.md`, "Sub-agents this file requires"):** The resume check, cold reads of
  Blocked questions and delivery reports, the whole-stack spec-compliance review (`plans/.agents/executing.md`, step
  11), the per-PR review gate below, scope reassessment, and the holistic user-facing text review (hard-coded to
  `gemini-4-neon` at `high` effort via Antigravity per `.agents/user-facing-text-review.md`) are required by the
  planning system or this goal and are exempt from any delegation restriction.

## PR discipline and review gate

- Set up the base from `main@origin` (or this plan's own open `plan/remove-prompt-strip-exp/*` PRs on resume, never
  another plan's PRs) per `plans/.agents/executing.md`, "Executing one plan", step 6. Stay on that base for the rest of
  the run: do not rebase onto `main@origin` mid-stack or before delivery.
- Use the `jjstack` skill with bookmark `plan/remove-prompt-strip-exp/01-remove-prompt-strip-exp`. Keep PRs as drafts;
  never mark a PR ready and never merge. Restructure commits cleanly rather than stacking corrections on top.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"),
  `.agents/test-evidence.md`, and `.agents/validation.md` for commit/PR prose, fragments, and validation. Never edit
  `plans/` in code PRs.
- **Per-PR review gate (explicit demand):** Before finishing each PR, launch a fresh-context reviewer on **opus** at
  **high** effort (natively if available, otherwise through `scode-harness-shellout`; no skill; never write a launch
  command into this goal) with:
  - the repo root of the executing checkout, the PR's commit range or bookmark, and a findings file path in the
    executor's scratch directory;
  - the full text of `.agents/test-authoring.md` verbatim (because tests and fixtures change); and
  - this complete charter: review the PR's changes for general correctness (bugs, unhandled cases, broken invariants,
    wrong behavior against this goal's acceptance criteria), design (whether the shape of the change fits the codebase
    and the goal, and whether a simpler shape would), and idiomatic code for the languages involved; report findings to
    the named file, most severe first, with the file, quoted code, what is wrong, and the smallest fix; edit nothing and
    touch no VCS state.
  - Address every valid finding before moving on (restructuring the PR rather than stacking fixups).

## Resource watchdog

Right after the resume protocol and before the first delegation or heavy build, start the `scode-build-goal` resource
watchdog per the `scode-build-goal` skill ("Resource watchdog"):

- **Script:** `scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time.
- **Status file:** `farhelm-plan-remove-prompt-strip-exp-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), **never** inside the `plan/remove-prompt-strip-exp`
  record directory (`plans/.agents/outside-files.md`).
- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory under `/tmp/farhelm-tmp/<id>/`, and any worktree/build directory on
  another filesystem. Interval: 60 seconds, default alert levels.
- Follow the `scode-build-goal` skill's verification, harness-specific launch (Claude Code Monitor, Codex
  `skillette-codex-wake-on-exit`, or plain background fallback), shortage/monitoring-failure action rules, and lifecycle
  recording in the plan log. Stop the watchdog on close (`plans/.agents/executing.md`, step 12).

## Decision logging and unattended fallback

- Log consequential implementation decisions in the plan log with a scannable `DECISION` label and the alternatives
  considered.
- **Unattended means no questions (`plans/AGENTS.md`, "Unattended means no questions"):** Never ask the maintainer
  anything in conversation — no direct questions, no harness question tool, no approval/plan-mode prompts, no closing
  offers of optional next steps. Resolve routine implementation forks within agreed scope, log them as `DECISION`, and
  continue. Things the maintainer should know and possible follow-ups go into the delivery report (fixing trivial,
  unambiguous details directly in the PR per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
- If a genuine decision only the maintainer can make arises — a material scope expansion, weakened guarantee, omitted
  required behavior, or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules
  that need the maintainer" — block per `plans/.agents/executing.md`, "Executing one plan", step 10 (push consistent
  work, write the Blocked question per `plans/.agents/maintainer-writing.md`, cold-read it, push records, run
  `queue block`, and close without notifying).

## Done criterion

The goal is achieved when `plan/remove-prompt-strip-exp/01-remove-prompt-strip-exp` exists as a draft PR, passes its
Opus high review gate, satisfies all acceptance criteria, planned spec edits, GUI golden updates, validation checks, and
any latest `## Decisions` entry, and removes the covered entry from `TODO.md`. Whole-stack spec-compliance review,
user-facing text review (if applicable), and delivering the report happen as the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", step 11), not as part of this goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Reviewed at planning against `scripts/spec-for` (6 planned paths + `--part direct-agents`). Every rule change below
follows directly from the maintainer's 2026-12-27 decision in `efforts/direct-agent-experience.md` and the selected
Immediate TODO entry; none requires an additional maintainer question under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer". Each spec edit below is an explicit step in PR 1.

Execution-time spec-compliance review runs once on the whole stack before delivery per `plans/.agents/executing.md`,
"Executing one plan", step 11, governed by `.agents/spec-compliance-review.md`, "Repeating a review". An unlisted rule
change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-X7A0R` (`CONTRACT/direct-agents.md`): Keep every other experimental marker unchanged (launcher Experimental badge
  and warning callout, Agent tab `exp` chip, dim first-line transcript notice, Settings → Agents page, Welcome pane
  omission, no agent CLI field).
- `R-Q52B9` (`CONTRACT/direct-agents.md`): Keep strip values one point below terminal text size (capped at control size
  in a short pane beside a request), labels at control size, and `N queued` at value size or control small size where a
  narrow pane needs the room.
- `R-P2FZ3`, `R-0STE1`, `R-QHC43`, `R-3VV6W`, `R-ATSYP`, `R-TVR0D`, `R-N40W8`, `R-YC4WY`, `R-0HQSX`
  (`CONTRACT/direct-agents.md`): Keep prompt strip + elbow geometry, steady green block caret, command pill,
  Model/Effort/Permissions order, 430 px stacking breakpoint, uncut labels, standalone strip under open forms and closed
  surfaces, spare-space context reading (dropping 8 segments before percentage, hover freeze/clearance, screen-reader
  counts), `N queued` display, host-text escaping, and height budgets unchanged.
- `R-MVNCQ`, `R-P8XKC`, `R-XJGTX`, `R-67S0N`, `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) and
  `R-7Q1B1`, `R-Q76YA` (`INTERNALS.md`): Keep `LaunchHarness::is_experimental` (via `direct_agent::is_experimental`) as
  the sole source for the experimental notice (and shared lookup for `terminal::set`'s Agent tab `exp` chip), fallback
  key-hint rules, terminal text-size tracking, and zero Tab stops on the strip.
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-3WZ1J` (`CONTRACT/desktop-chrome-and-ui.md`), `R-HD5JQ`, `R-57121`,
  `R-TSY1J` (`CONTRACT/session-view.md`), `R-7V91N`, `R-G77EW`, `R-E29QB` (`CONTRACT/terminal-core.md`), `R-B9WN9`
  (`CONTRACT/global.md`), `R-48XTJ` (`INTERNALS.md`): Leave no empty slot, separator, or spoken suffix for removed
  `· exp`; keep 320 px / max-zoom fit; apply uniformly across direct-agent harnesses with no per-harness branches; leave
  terminal sessions and shell tabs untouched.

### Must change

1. **`R-X7A0R`** (`CONTRACT/direct-agents.md`, summary — _follows directly from settled 2026-12-27 brief and TODO_; PR
   1):
   - **Current:**
     `quietly in open sessions (the Agent tab's exp chip, a dim first-line notice, and · exp on the prompt strip)`
   - **Planned:** `quietly in open sessions (the Agent tab's exp chip and a dim first-line notice)`
2. **`R-Q52B9`** (`CONTRACT/direct-agents.md`, detail — _follows directly from settled behavior_; PR 1):
   - **Current:** ``The strip's queued count and \``· exp\` have the size of its values, or that of the app's controls
     where a narrow pane needs the room. While a permission request waits in a pane too short for the usual spacing, the
     values under their labels and what stands at the strip's far end beside them are at most that size too, so that the
     answers and the draft fit.`
   - **Planned:**
     `The strip's queued count has the size of its values, or that of the app's controls where a narrow pane needs the room. While a permission request waits in a pane too short for the usual spacing, the values under their labels and any queued count beside them are at most that size too, so that the answers and the draft fit.`
3. **`R-MVNCQ`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, summary, heading, detail, `enforced_by` —
   _follows directly from settled behavior_; PR 1):
   - **Current:** Summary: ``The experimental notice and \``· exp\` come only from the session's launch harness being
     experimental, never from a harness's name.``Heading:``### R-MVNCQ: Experimental marks come from the launch
     harness``. Detail: ``Beyond R-X7A0R: whether the surface shows the experimental notice and \`· exp\` is read from
     the session's pushed row through \`LaunchHarness::is_experimental\`, the one place an integration is marked
     experimental. No code here names a
     harness.`` (``enforced_by``includes``test:tests.rs::an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line`.)
   - **Planned:** Summary:
     ``The experimental notice comes only from the session's launch harness being experimental, never from a harness's name.``
     Heading: ``### R-MVNCQ: The experimental notice comes from the launch harness``. Detail:
     ``Beyond R-X7A0R: whether the surface shows the experimental notice is read from the session's pushed row through \``LaunchHarness::is_experimental\`,
     the one place an integration is marked experimental. No code here names a
     harness.``Keep``enforced_by``honest by asserting in``an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line``that``EXPERIMENTAL_NOTICE``stays shown on exit while``·
     exp``is absent (or removing that test from``R-MVNCQ``'s ``enforced_by`).
4. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, detail — _follows directly from settled
   behavior_; PR 1):
   - **Current:** Prompt-strip detail paragraphs place `N queued` and `· exp` (`R-MVNCQ`) at the far end, stack
     `N queued` above `· exp` in small text, refer to `with the far end beside them`, and align context
     `one cell clear of the far end`.
   - **Planned:** Update those three paragraphs so the thin rule runs to the right edge or to `N queued` at the far end
     when prompts are queued; room for `N queued` is reserved only when prompts are queued and `N queued` drops to the
     app's small text before cutting the pill or values (with no two-item stacking); short-pane copy refers to
     `with any queued count beside them`; and context aligns to the right edge or one cell clear of `N queued` when
     prompts are queued.
5. **History records** (`spec-lore/HISTORY.md` citing `R-X7A0R, R-Q52B9`;
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` citing `R-MVNCQ, R-F20D9` — _follows directly from
   settled behavior_; PR 1): Record the 2026-12-27 maintainer decision superseding the 2026-12-24 `· exp` prompt-strip
   mark while keeping the Agent tab `exp` chip and first-line transcript notice.

### Concern checklist

- `R-3BX7G` (helm–supervisor / direct-agent wire): No.
- `R-6D400` (terminal/agent host checkpoints/adoption): No.
- `R-RDJKN` (remote fetches / feedback endpoint): No.
- `R-ZM4W8` (restart persistence / schema / file formats): No.
- `R-QMPWJ` (older session compatibility / moved paths): No.
- `R-C5698` (installer / updater / Mac bundle / release site): No.
- CLI surface / terminal output: No.
- Outbound connections / credentials / trust / destructive actions: No.
- Per-harness / per-provider branch outside maps (`R-48XTJ`): No.

## Release note

No release note needed.
