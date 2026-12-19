# Plan: Fully underline wrapped terminal links and fix wrapped-link false warnings

## Goal

Fix two related terminal web-link defects structurally in the grid model and GPUI terminal view, covering both `TODO.md`
entries below (which the last code PR removes):

- **Fully underline wrapped terminal links on hover.** Hovering a wrapped or multi-row terminal link underlines every
  visible stretch of that link across the rows it spans on screen, instead of stopping on the hovered row while the
  tooltip shows the full multi-line target.
- **Address why a wrapped long link gets the "differs from where it goes" warning.** Fix false mismatch warnings on long
  wrapped program hyperlinks (OSC 8) emitted without an explicit `id=` across incremental TUI redraws and hanging
  indents (reproduced on Codex 0.179.0: `ESC]8;;<full-url>BEL` with `params=''` closed after row 1 at cols 6–79 with
  `wraps=false`, then reopened with the same full URI on rows 2–6 positioned at hanging-indent col 5 via `ESC[row;5H`).

Also include one narrow, zero-heuristic plain-URL fix: exclude Unicode Box Drawing (`U+2500..=U+257F`) and Block
Elements (`U+2580..=U+259F`) from plain printed URLs (`URLS` in `crates/gui/farhelm-grid-model/src/links.rs`, shared
with `text_links`), so a plain printed URL pressed flush against a vertical table border (`│`) never fails host parsing
or swallows the border and adjacent column.

### Explicitly out of scope

- Multi-row URL reconstruction across box-drawn table cells for plain printed URLs (dropped as a separate concern; the
  table-cell TODO entry stays in `TODO.md` with updated diagnostic notes).
- Overriding explicit OSC 8 hyperlink targets with concatenated screen text (`R-0E2HJ`, `R-H06PD` stay intact).
- Adding box-drawing delimiters to printed file paths (`crates/gui/farhelm-grid-model/src/paths.rs`, `R-E1B0S`,
  `R-1ZDXK`).
- Changing link-claim comparison (`crates/gui/farhelm-grid-model/src/link_claims.rs`), direct-agent transcript link
  state machines (`crates/gui/farhelm-gui/src/direct_agent/links.rs`), or the terminal emulator / wire protocol.

### Acceptance criteria

1. **Single resolved extent per hyperlink:** One bounded OSC 8 resolver in `crates/gui/farhelm-grid-model` (128-row /
   8,192-UTF-16-unit budget, `R-6JPXJ`) supplies both `TerminalLink::ranges` (all visible stretches across every row of
   the hyperlink) and `link_disclosure`'s row/seam/unseen structure. Hit testing, underlining, hover disclosure, and
   click revalidation read the same extent.
2. **Full multi-row and multi-stretch underlining:** Hovering any cell of a multi-row or multi-stretch web link
   underlines every visible stretch on every shown non-notice row, clipped to the viewport and excluding gaps, wide-wrap
   padding (`R-ZNM9G`), and concealed or low-contrast unseen cells (`R-0E2HJ`, `R-V6974`). Separate stretches of a lone
   single-row hyperlink remain independent links (`R-CS2FZ`).
3. **Whole-link equality and live refresh:** Hovering any row of a multi-row OSC 8 hyperlink produces an equal
   `TerminalLink` carrying whole-occurrence `ranges`, `label`, and `unseen` (plus ambiguity/over-budget state). Moving
   across rows of the same link keeps the hover display steady; editing visible or hidden text on any row of the link
   within budget (including scrolled history rows) re-judges a resting hover and invalidates an in-flight press
   (`R-7ED6A`, `R-WESKB`).
4. **Over-budget fallback and symmetry:** When an OSC 8 hyperlink exceeds 128 rows or 8,192 UTF-16 units (`R-ZS6G6`,
   `R-6JPXJ`), underlining falls back to the hovered stretch only, while `link_disclosure` still shows the exact full
   destination and warns `Incomplete` with empty label from every row (never treating the fallback range as complete).
5. **TUI-aware anonymous OSC 8 continuation:** Anonymous `<n>_alacritty` hyperlinks sharing the exact same `uri`
   continue across soft wraps (`wrap_seam`), edge-to-edge hard breaks (`edge_seam`), and conservative wrap-fit indented
   continuations (row 1's hyperlink is the last non-space text on row 1, row 2's hyperlink is the first non-space text
   on row 2 with only leading spaces before it, no unseen/concealed ink intervenes, and row 2's leading token would not
   have fit in row 1's remaining columns within a 4-column right-margin allowance). The reproduced Codex 0.179.0 5–6 row
   bulleted URL scenario underlines whole and stays quiet (no false mismatch warning), while short stacked identical-URI
   links and short two-row host spoofs (`https://github.com` above `.evil.test/`) stay separate and still warn, and
   129-row bridged chains still report `Incomplete` from every row.
6. **Box-drawing delimiters on plain URLs:** Plain-text `URLS` (both terminal rows and `text_links` on direct-agent
   transcripts) never includes `U+2500..=U+259F`, so `https://example.test/path│next` links `https://example.test/path`
   cleanly.
7. **Layout-matrix and GPUI verification:** Generated layout-matrix tests in `farhelm-grid-model` pin extent agreement,
   row independence, and emission independence across emitters and layouts; real-text-system GPUI tests in
   `farhelm-gui/src/terminal` pin multi-row and multi-stretch underlining, sibling-row/history live refresh, cross-row
   hover stability, vertical click-jitter behavior, concealed/hidden gaps, over-budget fallback, and `links-oracle.json`
   safety coverage.

## Decisions already made

Every choice below was settled with the maintainer on 2026-12-19 during planning. Do not silently reverse them.

- **Whole-link `TerminalLink` representation (not row-local anchor + side query):** `LinkKind::Osc` populates
  `TerminalLink::ranges` with all visible stretches across all rows of the hyperlink (matching `LinkKind::Text` and
  `LinkKind::Path`), carries whole-occurrence `label` and `unseen` (plus ambiguity/over-budget state), drops
  `osc_label_ambiguous` (and optionally unread `evidence`), and updates `R-7ED6A` and `R-WESKB`. Moving across rows of a
  wrapped link keeps the hover display steady; sibling-row edits re-judge resting hovers and invalidate in-flight
  presses.
- **Over-budget underline fallback:** When an OSC 8 hyperlink exceeds 128 rows or 8,192 UTF-16 units (`R-ZS6G6`),
  underline only the hovered stretch while keeping the full destination and `Incomplete` warning with no label text from
  every row.
- **Anonymous OSC 8 continuation across TUI breaks (Option 3, maintainer-confirmed 2026-12-19):** Widen anonymous
  `<n>_alacritty` same-URI continuation beyond `wrap_seam` to bridge edge-to-edge hard breaks (`edge_seam`) and
  conservative wrap-fit indented continuations (4-column right-margin allowance, no non-space text after row 1's stretch
  or before row 2's stretch, no unseen ink at the seam), updating `R-4F29C`, `R-XZPGE`, and `R-6KVKF` and recording the
  confirmation in `spec-lore/HISTORY.md` (`R-SMCM7`).
- **Include `#5665` in this plan:** Fold the wrapped-link false-warning TODO into this plan and remove both covered
  `TODO.md` entries in the final code PR.
- **Include the 1-line box-drawing delimiter fix for plain URLs (`U+2500..=U+259F`); drop multi-row table-cell
  reconstruction:** Exclude Box Drawing and Block Elements from `URLS` in `links.rs` (shared with `text_links`), while
  leaving plain-text multi-row table-cell stitching, `paths.rs` delimiter changes, and overriding broken OSC 8 targets
  out of scope.
- **Review gate:** Fresh-context **Opus 5.5** agent at **high** effort with the general review charter below (explicit
  pinned-model demand).

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and settled decisions (above):** Verbatim TODO entries for full wrapped-link underlining and
  wrapped-link mismatch warning (`#5665`), maintainer's request to fix the fragmented extent/continuation root causes
  systematically rather than narrowly patching, and the six settled decisions recorded on 2026-12-19.
- **Binding repository constraints:** `CONTRACT/terminal-links.md` (`R-0E2HJ`, `R-V3QEA`, `R-CS2FZ`, `R-ZS6G6`,
  `R-4F29C`, `R-6P3VV`, `R-7ED6A`, `R-6KVKF`, `R-EFMN6`, `R-7RPY1`, `R-5V0FF`, `R-2VP7A`, `R-Z9B69`, `R-Y6G4A`,
  `R-D1QPV`, `R-VSRPH`, `R-MMYJW`, `R-TDWGH`), `crates/gui/farhelm-grid-model/{CONTRACT,INTERNALS}.md` (`R-V6974`,
  `R-WESKB`, `R-6JPXJ`, `R-QFVNG`, `R-B0RDQ`, `R-XZPGE`, `R-F5PSM`, `R-NGDBY`, `R-H06PD`, `R-458GX`),
  `crates/gui/farhelm-gui/src/terminal/{CONTRACT,INTERNALS}.md` (`R-WZMRH`, `R-8CCXS`, `R-SZ05K`, `R-E8249`, `R-5MHWF`,
  `R-ESYF1`, `R-MAM83`, `R-KA8SW`, `R-MFT3Y`, `R-7V1TS`, `R-HS80C`), `crates/farhelm-proto/src/grid/CONTRACT.md`
  (`R-ZNM9G`), `CONTRACT/direct-agents.md` (`R-Z6HX9`), `CONTRACT/global.md` (`R-BN9KY`, `R-569FE`), and GUI bans
  (`crates/gui/INTERNALS.md`, `crates/gui/farhelm-gui/INTERNALS.md`).
- **Planner-proposed implementation choices:** Unifying the two OSC 8 walks inside `crates/gui/farhelm-grid-model` into
  one internal resolved-occurrence helper; reusing `GridModel::edge_seam` and `TerminalView::paint_link_underline` as
  they stand; keeping wrap-fit indented continuation scoped to `Identities` (not generalizing `paths.rs::cut_path_link`,
  which has a different 2-row file-path contract under `R-1ZDXK`); splitting into two bite-sized PRs so the core
  whole-link extent refactor and the `R-4F29C` anonymous-continuation change stay cleanly reviewable.

### Existing mechanisms reused and touched

- Reuse `GridModel::edge_seam` (`crates/gui/farhelm-grid-model/src/links.rs`), `colors::unseen` / `GridModel::hides_ink`
  (`R-V6974`), `link_claims::judge` (unchanged), `TerminalView::paint_link_underline` (already paints arbitrary
  `Vec<(usize, Range<u16>)>`), and `TerminalView::sync`'s `refresh_hovered_link()` equality check (`terminal.rs:622`).
- Adapt `crates/gui/farhelm-grid-model/tests/links.rs::pinned_cell_links_and_label_join_oracle` (and
  `tests/fixtures/README.md`): keep the one-directional warning safety oracle intact (recording any justified exception
  in `tests/fixtures/links-oracle-exceptions.json`), and relax only the legacy 1-row exact `ranges`/`evidence` check on
  multi-row OSC 8 grid cases to assert exact coverage on the queried row while allowing the link's additional rows.
- Update stale comments citing old 1-row link semantics (`links.rs`, `link_disclosure.rs`, `terminal/attached.rs`,
  `terminal/files.rs`) to cite rule IDs cleanly rather than restating contracts.

### Planned PR stack

1. **PR 1 — Unify multi-row OSC 8 link extent, multi-stretch underlining, and plain-URL box-drawing delimiters:**
   - Extract one bounded OSC 8 occurrence resolver in `crates/gui/farhelm-grid-model` (`src/links.rs`,
     `src/link_disclosure.rs`) enforcing the single 128-row / 8,192-UTF-16-unit budget (`R-6JPXJ`).
   - Populate `TerminalLink::ranges` with all visible stretches of a multi-row OSC 8 hyperlink (keeping lone-row
     separate stretches independent per `R-CS2FZ` and falling back to the hovered stretch alone when over budget while
     carrying an over-budget flag so `link_disclosure` still reports `Incomplete` with empty label from every row).
     Carry whole-occurrence `label` and `unseen` (plus ambiguity/over-budget state) in `TerminalLink` equality; remove
     `osc_label_ambiguous` (and optionally unused `evidence`, updating `src/paths.rs`, `tests/paths.rs`,
     `terminal/files.rs`, `terminal/files/tests.rs` if removed).
   - Exclude Unicode Box Drawing and Block Elements (`\u{2500}-\u{259F}`) from `URLS` in `links.rs` (add tests for both
     grid rows and `text_links`).
   - Update `TerminalView::underlined_rows` (`crates/gui/farhelm-gui/src/terminal.rs`) to emit every non-empty visible
     column range per shown non-notice row (replacing `.find(...)`), and ensure `TerminalView::apply` notifies when
     `history_changed` affects a hovered multi-row OSC 8 link (as it already does for `LinkKind::Text` at
     `terminal.rs:628-634`).
   - Update `CONTRACT/terminal-links.md` (new full-underlining rule + `R-7ED6A`),
     `crates/gui/farhelm-grid-model/CONTRACT.md` (new resolver & `URLS` box-drawing delimiter contract + `R-WESKB`,
     keeping `## Summary` within the 2.5 KB cap), `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (new multi-stretch
     `underlined_rows` rule), `spec-lore/HISTORY.md` (`R-SMCM7` confirmation for `R-7ED6A` / new underlining rule), and
     `crates/gui/farhelm-grid-model/tests/fixtures/README.md`.
   - Add grid-model and real-text-system GPUI tests covering multi-row/multi-stretch underlining, concealed/hidden gaps,
     wide-wrap padding, over-budget symmetry + hovered-stretch fallback, sibling-row/history live refresh, cross-row
     hover stability, and vertical click jitter.
2. **PR 2 — TUI-aware anonymous OSC 8 continuation (`#5665`) and layout-matrix property tests:**
   - Extend `Identities` in `crates/gui/farhelm-grid-model/src/links.rs` so anonymous `<n>_alacritty` links sharing the
     exact same `uri` bridge edge-to-edge hard breaks (`edge_seam`) and conservative wrap-fit indented continuations
     (row 1's stretch is the last non-space text on row 1, row 2's stretch is the first non-space text on row 2 with
     leading spaces only, no unseen/concealed ink sits at the seam, and row 2's leading token in terminal columns would
     not have fit in row 1's remaining columns within a 4-column right-margin allowance). Keep 129-row lookback /
     over-budget symmetry intact (`R-ZS6G6`, `R-6JPXJ`).
   - Add a generated layout-matrix test suite in `crates/gui/farhelm-grid-model/tests/links.rs` testing emitters (single
     explicit ID, single held anonymous link, anonymous reopened per row, Ratatui-style partial redraw split) × layouts
     (soft wrap, edge-to-edge hard break, hanging-indented bullet wrap, short stacked identical-URI links, short two-row
     host spoofs, concealed/hidden seams, 129-row over-budget chains), asserting extent agreement, row independence, and
     emission independence. Include a dedicated regression test modeled on the captured Codex 0.179.0 6-row bulleted URL
     scenario (`Unsubscribe from Example List` above `(https://example.test/...)`, with anonymous splits and hanging
     indent col 5).
   - Update `CONTRACT/terminal-links.md` (`R-4F29C`, `R-6KVKF`), `crates/gui/farhelm-grid-model/INTERNALS.md`
     (`R-XZPGE`), `spec-lore/HISTORY.md` (`R-SMCM7` confirmation for `R-4F29C` / `R-6KVKF`), and
     `crates/gui/farhelm-grid-model/tests/fixtures/links-oracle-exceptions.json` if any safety-direction exception is
     needed.
   - Remove both covered `TODO.md` entries (`Fully underline wrapped terminal links on hover.` and
     `Address why a wrapped long link gets the "differs from where it goes" warning.`) in this final code PR.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, introducing a general prose plain-text
URL joiner, modifying `paths.rs::cut_path_link`, altering `link_claims`, or adding a hover cache violating `R-JTMKN`),
run a fresh-context review at the executing session's own model and effort with this charter verbatim:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). Repeated corrective reviews of the same component also require
reassessing its necessity before another repair round. Reuse an existing review checkpoint when it can answer this
question. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task. A close reuse-versus-duplication call that stays within agreed scope is a routine fork to decide after
reassessment and log as `DECISION`.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(any remote pointing at `scode/farhelm` matches, SSH or HTTPS, with or without `.git`). The checkout is the nearest Git
worktree or jj workspace containing the session's working directory (a `.git` file counts as well as a `.git`
directory); an enclosing checkout is never tried after the nearest one fails. Confirm this first before touching
anything or starting the resume protocol; if it does not match `scode/farhelm`, stop, write nothing (the log included),
and report the mismatch. Every project path in this goal is relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by running
`cargo xtask records path plan/wrapped-link-underline` from the checkout root (`plans/.agents/outside-files.md`, "Files
outside the repository"): `log.md` in the printed directory is this plan's working log, and `notes/` beside it holds
artifacts any later holder needs. Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already
exists or open `plan/wrapped-link-underline/*` PRs exist, read all of `log.md`, the open PRs, and any `## Decisions`
section in this plan file from freshly fetched `main@origin`, cross-check against GitHub and VCS state (GitHub is
authoritative for pushed commits), and complete step 7's resume check (`plans/.agents/executing.md`, "Executing one
plan") before writing code. If neither exists, this is a fresh start.

## Execution mode

**Explicit no-workhorse mode.** No unit of the executing session's own decomposition goes to a weaker model or a lower
effort than its own. Invoking, loading, or following `scode-galaxy-brain` or `scode-model-routing` is forbidden at any
point; if `scode-galaxy-brain` is already active when this run starts, this explicit no-workhorse choice is the
maintainer's instruction to stop it.

Same-model sub-agents at the executing session's own model and effort are allowed and worth considering when parallel
investigation or implementation will finish sooner without costing quality (running concurrent writers in separate
worktrees or jj workspaces if needed, with the executing session owning the `jjstack` stack and every PR). Launch
sub-agents natively when the model matches, or through `$scode-harness-shellout` when a demanded model is unavailable
natively.

The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from any delegation ban and
never routed through galaxy-brain: the resume check (step 7), cold reads of Blocked questions and reports (steps 10 and
11), the mandatory spec-compliance reviews (steps 8 and 11, fresh-context read-only at the executing session's own
model), and the final holistic user-facing text review (step 11, hard-coded to `gemini-4-neon` at `high` effort via
Antigravity if any user-visible in-app wording changed). Scope reassessment runs at the executing session's own model
and effort.

## PR discipline

- Build a linear stack of bite-sized, reviewable draft PRs using the `jjstack` skill, with bookmarks named
  `plan/wrapped-link-underline/<nn>-<short-name>`.
- Base the stack on `main@origin` on a fresh start, or on the plan's own open `plan/wrapped-link-underline/*` PRs
  carefully rebased onto `main@origin` at step 6 on resume; stay on that step-6 base for the rest of the run without
  rebasing onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- PRs stay drafts; never mark a PR ready and never merge. Before every push of a plan bookmark, run `queue status` and
  confirm the line still carries your claim id, then push records before pushing the bookmark
  (`plans/.agents/executing.md`, step 9).
- Restructure a PR in place rather than stacking a fixup PR on top (including open PRs from an earlier run).
- Never edit anything under `plans/` in code PRs. Never edit user-facing docs under `website/src/content/docs/` or
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"); leave an optional factual note
  in `website/docs-notes.d/` only if a subtle gotcha would otherwise be missed during a docs refresh.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (adding fragments under `releasing/changelog.d/` and
  noting any departure from `## Release note` in context paragraphs), "Tests and validation" (plus
  `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`, and
  `python -B scripts/check-test-sleeps.py` for Rust test edits), and `python3 -B scripts/spec-for check` before creating
  or updating any PR that edits spec files or adds/moves/deletes files.
- The last code PR removes both covered `TODO.md` entries (`Fully underline wrapped terminal links on hover.` and
  `Address why a wrapped long link gets the "differs from where it goes" warning.`).

## Review gate

Before finishing any PR in the stack (and before running step 8's spec-compliance review on that PR), delegate a
fresh-context code review to an **Opus 5.5** agent at **high** effort (explicit pinned-model demand), launched natively
if available or through `$scode-harness-shellout` (never paste a shell launch command here; the skill's harness files
own launch mechanics). Give the reviewer only the repo root (the root of the checkout the executing session runs in),
the PR's commit range or bookmark, the private scratch file where findings go, and the verbatim test-authoring checklist
(`.agents/test-authoring.md`) whenever tests or fixtures changed, plus this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds (restructuring the PR cleanly) before moving to step 8's spec-compliance review.

## Resource watchdog

Right after the resume protocol and before the first delegation or build, start `scode-build-goal`'s Deno resource
watchdog (`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved via `realpath` at run time) to monitor
memory and disk for the rest of the run:

- **Status file:** `farhelm-plan-wrapped-link-underline-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`'s "Placing the files" section, never inside the `plan/wrapped-link-underline` record
  directory).
- **Watched paths (each passed as `--path` to `sample`):** the root of the checkout the executing session runs in,
  `$HOME`, `/tmp`, the parent directory holding the status file, the executing session's scratch directory under
  `/tmp/farhelm-tmp/<id>/`, and any worktree or build directory created later on another filesystem (restart the sampler
  with it added).
- **Interval and thresholds:** 60-second interval, script defaults (filesystem under 5 GiB free or under 25% for <20 GiB
  or under 10% while <20 GiB; memory/cgroup under 10% available while <4 GiB).
- **Harness delivery:**
  - _Claude Code:_ run `watchdog observe --status <file>` and `watchdog sample --status <file> --path <dir>...` under
    two Monitor calls at 30-minute max timeout, observer first; keep both in step on any re-arm, then run `check`.
  - _Codex:_ arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample ...`, as two
    `skillette-codex-wake-on-exit` runs, then run `check`. On callback, acknowledge, re-arm a fresh observer (and on
    `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and restart it), then
    run `check`.
  - _Verification:_ prove the delivery mechanism once per session on throwaway status files in scratch with
    `--interval 5` (`--synthetic-alert`, killing a sampler by its status `pid`, and `--stall-after 2` with an observer
    armed first), then stop the throwaway runs.
  - _Fallback:_ if the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
    process, and run `watchdog check --status <file>` before every new workload launch and at natural boundaries.
    Without `deno`, pause launches and block.
- **Acting on alerts and lifecycle:** On `ALERT`, `WORSE`, or a failing `check`, pause new launches, free owned
  worktrees/caches, wait for or kill the responsible delegate, and resume only once `check` passes; if nothing owned can
  free enough, log a blocker and keep launches paused. On `STALE`/`ERROR`/monitor exit, restore monitoring before
  launching again. Record monitor handles, watched paths, status path, and mechanism in `log.md`; on resume, stop any
  earlier session's fresh sampler before starting yours and run `check` before the first launch. Stop owned monitors
  when closing the plan (`plans/.agents/executing.md`, step 12).

## Decision logging

Record consequential implementation decisions in `log.md` as they happen with a scannable `DECISION` label and the
alternatives considered (for example, exact helper decomposition, `evidence` field retention vs removal, or exact
wrap-fit column-width counting edge cases).

## Unattended fallback

This plan executes unattended. Never ask the maintainer anything in conversation—no direct questions, no harness
question tool prompts, no approval prompts, no "want me to also…?" closings, and no turns waiting for confirmation
(`plans/AGENTS.md`, "Unattended means no questions").

Resolve routine implementation choices within the agreed scope and log consequential ones as `DECISION`. Remove any
unnecessary planner-invented machinery that agreed behavior and repository constraints do not require. If remaining work
hits a decision only the maintainer can make—a material scope expansion, a weakened guarantee, an omitted required
behavior, or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer"—push what is consistent and block per `plans/.agents/executing.md`, step 10 (cold-read the Blocked question
and run `queue block`). Things the maintainer should know, non-blocking observations, and possible follow-ups belong in
the delivery report, never as questions or blocks.

## Done criterion

The goal is achieved when the linear stack of draft PRs on GitHub (`plan/wrapped-link-underline/*`) satisfies all
acceptance criteria above, every PR has passed its Opus 5.5 (high) review gate and step 8 / step 11 spec-compliance
reviews (plus step 11's user-facing text review if any user-visible in-app wording changed), both covered `TODO.md`
entries are removed in the final code PR, and the latest `## Decisions` entry (if any) is satisfied. Delivering the
report (`queue deliver`) and closing the plan are the executor's closing steps, not part of the goal.

## Spec compliance

Every qualifying PR and the whole stack before delivery follow `plans/.agents/executing.md`, "Executing one plan", steps
8 and 11, and `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under
`### Must change` below that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a
block (step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

### Must honor

- `R-0E2HJ`, `R-V6974`, `R-V3QEA`, `R-F5PSM`: Concealed and low-contrast (<1.35:1) unseen cells stay excluded from
  visible hyperlink text, hover, click ranges, and underlines, while raw OSC 8 ownership still blocks printed URL and
  file-path fallback; unseen target ink on any row of the hyperlink still warns `Hidden` (matched by target) and makes
  split rows `Incomplete`; a row with no visible stretch stops the walk; unseen ink at a seam prevents joining.
- `R-CS2FZ`: Every row of a multi-row hyperlink shows the same hover; separate stretches of a single lone-row hyperlink
  stay independent links (underlined and judged alone); multi-row hyperlinks with multiple stretches on a row stay
  `Incomplete` if any stretch mentions an address, and gaps between stretches are never underlined.
- `R-ZS6G6`, `R-6JPXJ`: A hyperlink over 128 rows or 8,192 UTF-16 units stays `Incomplete` with empty label from every
  row (including when fallback underlining shows only the hovered stretch, and on 129+ row anonymous chains bridged
  across hard/indented breaks); single-row stretches each keep their own 8,192-unit budget.
- `R-QFVNG`, `R-6P3VV`, `R-GVP2M`, `R-NR8DB`, `R-1A5SK`, `R-B0RDQ`, `R-4880G`, `R-FGVP1`, `R-S42ZX`, `R-38NZE`:
  Disclosure verdict logic, two-reading hard-seam judgment, five warning strings, quoted-text shortening, plain-mismatch
  differing-middle marking, and address-claim scanning stay intact.
- `R-EFMN6`, `R-MFT3Y`, `R-7RPY1`, `R-5V0FF`, `R-8CCXS`, `R-E8249`, `R-5MHWF`, `R-PKRA3`, `R-2B4KQ`, `R-2VP7A`,
  `R-KA8SW`, `R-MAM83`: Full wrapped target disclosure, visibility/cover refusal checks, hold-back when clamped over
  pointer, no disclosure on plain printed URLs (except remote-localhost tunnel hints), immediate web-link underlining,
  and whole-address wrapped resolution stay intact.
- `R-Y6G4A`, `R-D1QPV`, `R-ESYF1`, `R-TDWGH`, `R-MMYJW`, `R-VSRPH`, `R-8W33D`, `R-SZ05K`, `R-EAST9`, `R-47Y29`: Drag
  never opens, press must hit the painted cell, link-click setting and press withholding stay unchanged, and loopback
  mouse-down destination checks stay intact.
- `R-Z9B69`: Concealed and low-contrast hidden text still break plain printed URLs.
- `R-017WP`, `R-7RD79`, `R-H06PD`, `R-PZBP1`, `R-458GX`, `R-NGDBY`, `R-1A6GH`, `R-E1B0S`, `R-1ZDXK`, `R-F53V8`,
  `R-HS80C`, `R-7V1TS`, `R-PZMVY`, `R-M5XPE`: Non-http(s) OSC 8 hyperlinks stay inert while owning their cells; printed
  file paths keep `Ready`-gated underlining and unchanged delimiter/cut/hover semantics (`paths.rs` delimiters are
  unchanged).
- `R-Z6HX9`, `R-NFHM0`: `text_links` continues sharing `URLS` (inheriting the single-line box-drawing/block-element
  exclusion).
- `R-ZNM9G`: Wide-wrap padding columns are never underlined or included in link ranges.
- `R-WZMRH`, `R-Q6PFX`, `R-G645K`, `R-8MRC4`, `R-4K6V3`, `R-VE9DD`, `R-RQX27`, `R-WKWRY`: `TerminalView` stays uncached
  and notifies itself on visible link changes (including `history_changed` for hovered OSC 8 links);
  `farhelm-grid-model` stays framework-free; GUI bans and real-text-system GPUI tests hold; clippy stays green.
- `R-BN9KY`, `R-569FE`, `R-07RYQ`: Remote/agent terminal output stays untrusted; all host/link text renders through
  `host_text`.

### Must change

Each edit below is an explicit step in the PR whose code changes the behavior (recording maintainer confirmations in
`spec-lore/HISTORY.md` per `R-SMCM7`):

1. **Add rule in `CONTRACT/terminal-links.md`** _(core promise follows verbatim TODO; over-budget hovered-stretch
   fallback confirmed with maintainer 2026-12-19)_:
   - _Current:_ no current rule.
   - _Planned:_ Hovering a web link underlines every visible stretch of that link across the rows it spans on screen,
     excluding gaps, wide-wrap padding, and concealed or hidden cells (`R-0E2HJ`); separate stretches of a lone
     single-row hyperlink underline independently (`R-CS2FZ`); and a hyperlink exceeding the 128-row or 8,192-unit
     budget (`R-ZS6G6`) underlines only the hovered stretch while keeping its full destination and `Incomplete` warning
     from every row.
2. **Update `R-7ED6A` in `CONTRACT/terminal-links.md`** _(confirmed with maintainer 2026-12-19 under whole-link
   representation)_:
   - _Current:_ "The warning is judged when the hover starts and need not follow later redraws of other rows while the
     pointer rests, though text on the hovered row turning hidden or visible is judged again; the destination display
     stays authoritative."
   - _Planned:_ "The warning is judged when the hover starts and judged again whenever any row of the hyperlink within
     the label budget (R-ZS6G6) changes visible or hidden text while the pointer rests; the destination display stays
     authoritative."
3. **Update `R-WESKB` in `crates/gui/farhelm-grid-model/CONTRACT.md`** _(follows confirmed whole-link representation)_:
   - _Current:_ "Unseen ink of the hovered hyperlink's target appearing or going on the hovered row changes the link, so
     a resting hover is judged again and a press released after it is refused." (Detail names `TerminalLink::unseen`
     beside `osc_label_ambiguous`.)
   - _Planned:_ "Unseen ink of the hovered hyperlink's target appearing or going on any row of the hyperlink within the
     label budget (R-6JPXJ) changes the link, so a resting hover is judged again and a press released after it is
     refused." (Detail reflects whole-link `TerminalLink` equality carrying whole-occurrence visible stretches, label,
     unseen ink, ambiguity, and over-budget state, without `osc_label_ambiguous`.)
4. **Add rule(s) in `crates/gui/farhelm-grid-model/CONTRACT.md`** _(follows settled behavior; keep `## Summary` within
   the 2.5 KB cap)_:
   - _Current:_ no current rule.
   - _Planned:_ (a) One bounded OSC 8 resolver (`R-6JPXJ` budget) supplies both `TerminalLink::ranges` and
     `link_disclosure`'s row/seam/unseen structure; over-budget links fall back to the hovered stretch in `ranges` while
     still reporting `Incomplete` with empty label from every row. (b) Plain printed URL recognition (`URLS`, shared
     with `text_links`) excludes Unicode Box Drawing and Block Elements (`U+2500..=U+259F`) so tight table cells never
     swallow borders or adjacent columns.
5. **Add rule in `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`** _(follows settled behavior)_:
   - _Current:_ no current rule.
   - _Planned:_ `TerminalView::underlined_rows` emits every non-empty visible column range of the hovered link on each
     shown non-notice row (clipped to the viewport, excluding wide-wrap padding) and refreshes whenever any row of the
     link changes (including `history_changed` for hovered OSC 8 links).
6. **Update `R-4F29C` in `CONTRACT/terminal-links.md`** _(confirmed with maintainer 2026-12-19, Category 1
   security-critical + Category 3; add `R-SMCM7` entry in `spec-lore/HISTORY.md`)_:
   - _Current:_ "Link text is read over every row the hyperlink continues on, with defined rules for continuations,
     identities and joined rows (list in detail)." (Detail limits anonymous restarts to contiguous pieces and soft
     wraps.)
   - _Planned:_ Extend detail to state that an anonymous hyperlink (no explicit `id`) with the same target also
     continues across edge-to-edge hard breaks (fills one row to its last text column and resumes at column 0 of the
     next) and across conservative wrap-fit indented continuations (row 1's stretch is the last non-space text on row 1,
     row 2's stretch is the first non-space text on row 2 with only leading spaces before it, no unseen ink intervenes,
     and row 2's leading token would not have fit in row 1's remaining columns within a 4-column margin), preserving the
     128-row / 8,192-unit budget symmetry (`R-ZS6G6`) and keeping short stacked identical-URI links and short two-row
     host spoofs separate.
7. **Update `R-XZPGE` in `crates/gui/farhelm-grid-model/INTERNALS.md`** _(follows confirmed `R-4F29C`)_:
   - _Current:_ "`GridModel::edge_seam` finds a soft seam when the previous row's piece reaches its last text column and
     this row's starts at column 0: the geometry `GridModel::wrap_seam` gives generated-id continuation, without the
     wrap flag..."
   - _Planned:_ Update detail so generated-id continuation uses `wrap_seam`, `edge_seam`, and the conservative wrap-fit
     indented continuation rule (`R-4F29C`), keeping soft-seam vs hard-seam distinction in `link_disclosure` clear
     (edge-to-edge is `Soft`, indented wrap-fit is `Hard` evaluated by `R-6P3VV`), and note any safety-direction oracle
     exceptions in `tests/fixtures/links-oracle-exceptions.json` and the updated multi-row extent check in
     `tests/fixtures/README.md`.
8. **Reconcile `R-6KVKF` in `CONTRACT/terminal-links.md`** _(confirmed with maintainer 2026-12-19 alongside `R-4F29C`;
   record in `spec-lore/HISTORY.md`)_:
   - _Current:_ Lists separate hyperlinks splitting an address and a host continued after a break (`https://github.com`
     above `.evil.test/`) that joins into the target being quiet.
   - _Planned:_ Reconcile wording so the accepted-miss list matches `R-4F29C`'s updated anonymous continuation boundary
     without widening unwarned spoofs beyond the existing `https://github.com` / `.evil.test/` class.

### Planning concerns

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` (supervisor wire): no; `R-6D400` (terminal/agent host wire and
  snapshots): no; `R-RDJKN` (release site/web): no; `R-ZM4W8` (persisted state/defaults): no; `R-QMPWJ` (older
  sessions/resumed conversations): no; `R-C5698` (installer/updater/Mac bundle): no.
- **Path-independent concerns:**
  - Wire/persisted formats/snapshot fixtures: no (only internal test fixture `links-oracle.json` assertions adapt for
    multi-row OSC 8 `ranges`).
  - Restart survival / running sessions after update: no.
  - Installer/updater/Mac bundle/release site: no.
  - Agent CLI surface / terminal output seen by agents: no.
  - Outbound connection, credential flow, trust decision, or destructive action: **yes (trust decision on OSC 8 hover
    disclosure and anti-spoofing mismatch warnings)** — opened and checked `CONTRACT/global.md` (`R-BN9KY`, `R-569FE`),
    `CONTRACT/terminal-links.md` (`R-7RPY1`, `R-4F29C`, `R-6P3VV`, `R-CS2FZ`, `R-ZS6G6`, `R-7ED6A`, `R-6KVKF`,
    `R-0E2HJ`, `R-V3QEA`, `R-Z9B69`), `crates/gui/farhelm-grid-model/{CONTRACT,INTERNALS}.md` (`R-V6974`, `R-WESKB`,
    `R-6JPXJ`, `R-QFVNG`, `R-XZPGE`, `R-F5PSM`), and `crates/gui/farhelm-gui/src/terminal/{CONTRACT,INTERNALS}.md`
    (`R-E8249`, `R-5MHWF`, `R-ESYF1`, `R-MAM83`, `R-SZ05K`). All maintainer-gated changes (`R-7ED6A`, `R-4F29C`,
    `R-6KVKF`, over-budget fallback) were explicitly confirmed on 2026-12-19.
  - Per-harness or per-provider branches outside mapped places (`AGENTS.md`, "Code rules"): no — purely grid-geometric
    and harness-agnostic (`R-48XTJ`).

## Release note

**Wrapped terminal links now underline in full when hovered.** Hovering a link that wraps across multiple lines in a
terminal now underlines every visible line of the link instead of stopping on the hovered line.
