# Plan: Adapt reply table widths as complete rows arrive

Execute this plan unattended inside a checkout of `scode/farhelm`, following `plans/AGENTS.md` and
`plans/.agents/executing.md`. Deliver the work as a clean two-PR linear stack on `main@origin` (or on top of this plan's
own open PRs when resuming). This plan has no dependency on other queued plans.

## Checkout check

Confirm before doing anything else — before opening or creating any log or writing any file — that the nearest Git
worktree or jj workspace containing the current working directory (a `.git` file counts as well as a `.git` directory;
do not walk up to an enclosing checkout if the nearest one fails) has a remote pointing at `scode/farhelm` (SSH or HTTPS
URL, with or without `.git`). If not, stop immediately, write nothing, and report that the session must run from a
checkout of `scode/farhelm`.

Every repository path in this plan is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout (and winning the claim per `plans/.agents/executing.md`, step 5), resolve the plan's
working log with:

```sh
cargo xtask records path plan/direct-agent-adaptive-table-widths
```

Invoke the `agent-resumeable` skill on `log.md` in the directory that command prints (`plans/.agents/outside-files.md`,
"Files outside the repository"). If `log.md` already exists, read all of it, cross-check it against GitHub's open
`plan/direct-agent-adaptive-table-widths/*` PRs and any `## Decisions` entries in this file (GitHub is authoritative for
pushed commits), write the "where this stands" entry and run the mandatory resume-check sub-agent
(`plans/.agents/executing.md`, step 7), and resume rather than starting over. If `log.md` does not exist, this is a
fresh start.

## Execution mode

No-workhorse mode applies for the entire run. Do not send any unit of your own decomposition to a weaker model or lower
effort than your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If
`scode-galaxy-brain` is already active when this run starts, this goal file is the maintainer's express instruction to
stop it.

Sub-agents at your own model and effort are allowed at your judgment when they are likely to finish sooner without
costing quality (run concurrent writers in separate worktrees or jj workspaces and integrate them back; you own the
`jjstack` stack and every PR). Launch any sub-agent whose model is not natively available through
`scode-harness-shellout`.

The following required reviews are exempt from any delegation restriction and are never routed through
`scode-galaxy-brain` (`plans/AGENTS.md`, "Sub-agents this file requires"):

- the resume check (`plans/.agents/executing.md`, step 7) at your own model and effort;
- the cold reads of any Blocked question (step 10) and of the delivery report (step 11) at your own model and effort;
- the per-PR review gate demanded below (`opus` at `high` effort);
- any scope reassessment review at your own model and effort;
- the spec-compliance reviews on qualifying PRs (step 8) and on the whole stack before delivery (step 11) at your own
  model and effort; and
- the single final holistic user-facing text review at step 11 (`.agents/user-facing-text-review.md`, hard-coded to
  `gemini-4-neon` at `high` effort via Antigravity — skip only if the net diff adds or changes no user-visible in-app
  wording).

## Resource watchdog

Right after the resume protocol and before launching any sub-agent or heavy build, start the `scode-build-goal` skill's
resource watchdog (`scripts/watchdog` next to the executing harness's `scode-build-goal` `SKILL.md`, resolved with
`realpath`).

- **Status file:** `farhelm-plan-direct-agent-adaptive-table-widths-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/direct-agent-adaptive-table-widths` record directory (`plans/.agents/outside-files.md`).
- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the directory holding the status file,
  your session scratch directory under `/tmp/farhelm-tmp/<id>/`, and any worktree or build directory you create on
  another filesystem (restart the sampler with it added).
- **Interval and thresholds:** 60 seconds; use the script's default alert levels.
- **Verification and transport:** Follow `scode-build-goal`, "Resource watchdog" (Claude Code dual `Monitor`, Codex
  `skillette-codex-wake-on-exit`, or plain background fallback if neither is available or verification fails), proving
  alert, exit, and `STALE` delivery on throwaway files in your scratch directory first, and reconciling any live sampler
  from an earlier session before starting your own.
- **Acting on alerts and cleanup:** Run `watchdog check --status <file>` before new launches and at natural boundaries.
  On `ALERT`, `WORSE`, `STALE`, `ERROR`, or failed `check`, pause new launches and free owned worktrees/caches or
  restore monitoring before continuing; record an unresolvable shortage as a blocker. Stop your owned watchdog monitors
  when closing the plan.

## Goal and acceptance criteria

Replace the unconditional post-sample column freeze in Farhelm-interface reply tables with adaptive width refinement as
complete valid body rows arrive. Keep the first three-row sample's judgment about dates, lists, identifiers, and prose,
use spare space first, move columns live only for a material height reduction with cooldown and interaction holds, and
always resolve the final layout when the table closes so live streaming and reattach/replay produce the identical layout
at the same settled width.

### Requirement sources

Keep these three sources distinct throughout execution and review:

1. **Maintainer request (verbatim `TODO.md` Immediate entry):**
   > **Adapt reply table widths as complete rows arrive.** Follow the
   > [sizing brief](efforts/direct-agent-experience.md#adaptive-table-widths). Use spare space first, move columns only
   > for a material improvement while streaming and always choose the final layout when the table closes. Keep the
   > reader's place and match replay. Effort: `efforts/direct-agent-experience.md`.
2. **Maintainer-approved brief and planning Q&A decisions:**
   - Detailed design contract: `efforts/direct-agent-experience.md`, section `#### Adaptive table widths` (2026-12-24
     decision), together with the surrounding `### Tables in replies` constraints (`Keep the grid at every width`,
     `Keep the reader's place`, `Input and copy`, `Evidence to bring back`). Read those sections in full before
     starting; every algorithmic, hysteresis, cooldown, hold, bounded-rescoring, closure, and evidence requirement there
     is binding.
   - No harness, parser syntax, protocol, or wire changes. Applies uniformly to all Farhelm-interface direct-agent reply
     tables with no per-harness branching (`R-48XTJ`). No timing thresholds in CI.
   - Planning Q&A decisions (2026-12-24):
     - **Per-PR review gate:** Single fresh-context agent on `opus` at `high` effort.
     - **Interaction hold scope during selection drag or link press:** Hold automatic column moves on **all tables in
       the transcript** while a row-selection drag or link press is active, while keeping scrollbar drag and horizontal
       pan holds per-table.
     - **Release note:** `No release note needed.` (recorded in `## Release note` below).
     - **Effort brief ownership:** Ordinary code plan — leave `efforts/direct-agent-experience.md` untouched (`Status:`,
       direction, existing decisions, `## Review of direct-agent-adaptive-table-widths`, and any new TODOs stay with
       plan review). Reassess the effort in the delivery report, explaining what you learned and recommending how much
       to take on next (or stopping).
3. **Binding repository constraints:**
   - Module spec tree (`## Spec compliance` below), especially `R-PW8TS`, `R-Z6HX9`, `R-TVR0D`, `R-67S0N`, `R-Q52B9`,
     `R-XJGTX`, `R-VVYHG`, `R-0HQSX`, `R-99F5K`, `R-CZFGC`, `R-Q76YA`, `R-9AFFA`, `R-7Q1B1`, `R-2ZY9Q`, `R-NZ6AQ`,
     `R-NFHM0`, `R-KB6F9`, `R-J71VR`, `R-S3PJN`, `R-2HHWP`, `R-YHQG8`, `R-7KSHE`, `R-8MRC4`, `R-G645K`, `R-6A4K7`,
     `R-9CBSD`, `R-ARD2Y`, `R-RQX27`, `R-VE9DD`, `R-5P4TJ`, and `R-48XTJ`.
   - Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"),
     `.agents/test-authoring.md`, and `website/AGENTS.md` ("Regular changes do not edit docs pages": never edit
     `website/src/content/docs/` or `scripts/docs-shots/`).

### Acceptance criteria

- Reproduces the brief's four-column `Worker` / `Plan` / `On plan for` / `State` scenario in the real desktop view at a
  168-cell budget (8 cells padding; first three body rows with natural content widths 7, 21, 32, 82; short values
  through row 5; rows 6–9 giving `Worker` 29-cell parenthesized hyphenated names with short states), verifying with the
  bundled font that `Worker` reaches 25 at row 6 and 29 at row 9 when delivered one row at a time, and checking actual
  row bounds and following-prose position at one cell either side of a wrap boundary.
- Keeps the initial sample's minima, shares, padding (`PADDING`), widest-glyph protection (including during cooldown),
  list allowance (`BETWEEN_ITEMS`), 256-cell cap (`WIDEST`), 4,096-byte per-cell measurement cap (`MEASURED`), and
  fixed-order 2-to-1 prose weighting. A late long string alone never creates a new horizontal pan.
- Updates the two largest observed natural widths per column for each newly complete valid body row (counting equal
  widths from separate rows twice; ignoring absent values, literal overfull lines, and partial last lines; starting both
  maxima at the sample's natural width; avoiding measuring anything twice when the sample settles).
- Compares three candidate allocations in order — (1) initial fit, (2) initial fit grown toward the largest values using
  leftover room only, (3) fit from the same minima toward the second-largest widths with any remainder spent toward the
  largest — never exceeding the budget unless minima already do, deduplicating equal vectors, and picking the lowest
  estimated wrapped-line total (header included, ties broken 1 → 2 → 3) from cached glyph advances and legal break
  positions without laying out three GUI trees.
- Applies live moves sparingly after the initial sample: only when a different winner saves at least 2 lines and at
  least 10% of current estimated height, OR saves at least 2 lines on the newest row and at least 1 line overall; waits
  until at least `ceil(1.5 * N)` complete valid body rows after a live move at row `N` before another live move;
  coalesces a burst into one visible update; honors a wider unbroken glyph immediately even during cooldown.
- On table closure (`TableRows.complete`), solves once from all retained evidence ignoring the live gate, cooldown, and
  previous winner (including a sealed last row without a newline, using the parser's boundary even if the turn
  continues, with no forced motion when the winner is unchanged), matching replay/reattach deterministically at the same
  settled width. Never joins across an output gap or infers closure from a quiet interval.
- Holds automatic width moves across all tables while selecting rows or pressing a link, and per-table while dragging a
  table scrollbar or panning a table (including momentum), retaining only the latest pending solve and releasing on end,
  cancellation, `set_inert`, tab hide, or window focus/activation loss (including closure mid-drag) after rechecking
  table identity and dimensions. Uses `cx.background_executor().now()` (never `Instant::now()`), a single cancellable
  one-shot `ticker::after(...)` deadline only when a solve is actually held by pan momentum or resize-drag oscillation
  rest (`R-S3PJN`, `R-2HHWP`, `R-8MRC4`), and `window.defer` from prepaint (`R-6A4K7`). Explicit pane resize or
  font-size change refits immediately and clamps pan, holds the active allocation strategy locally inside `direct_agent`
  across an oscillating resize drag and resolves at rest, and restores the identical final layout when returning to the
  same settled width without breaking `a_changed_text_size_or_width_leaves_no_old_layout_behind`.
- Preserves reader anchoring (`R-Q76YA`), `follow_tail`, `inspecting`, and stationary-pointer link-hold protections
  (`R-NFHM0`, `R-Z6HX9`), including links in prose below a table that shrinks vertically on an adaptive move.
- Bounds live rescoring (128 rows and 64 KiB measured text per reconsideration, caching scores across the ≤4 active
  width vectors and adding only the new row's cost for stable candidates; deferring redistribution to closure when the
  budget won't fit while still allowing leftover-only growth on 2 lines saved on the new row if no displayed column
  shrinks; avoiding repeated prefix scans; sparse storage; dropping stale evidence on replacement, eviction, or metric
  change; retiring sizing state with `TableId`; zero rescoring on unchanged generation / spinner ticks; keeping
  `Measured` ephemeral so neither `ShapedLine` nor `Vec<f32>` per byte is retained indefinitely). One linear final solve
  over bounded measurements runs at closure.
- Extends `the_first_rows_settle_the_columns` (`R-PW8TS`) replacing unconditional late-row freeze assertions while
  retaining partial-row coverage, preserves approved first-sample and narrow-pan tests, exercises every scenario in the
  brief (seven width examples at 32..=180 cells, 40-short-keys + 2-long-keys anti-regression at 92 cells, 200-row
  alternating logarithmic-moves check, byte/row/burst/whole-reply delivery, two identical tables, same-length
  replacement, interaction holds and release including pan-pause expiry and focus loss in an activated window per
  `R-9CBSD`/`R-ARD2Y`, link disclosure, stationary-pointer link hold below a shrinking table, selection, sticky
  headings, reattach, cancellation, output gap, truncated prefix, sparse input, wide/combining chars, assistive-tech
  offscreen values, `R-Z6HX9` copy), updates `R-PW8TS` and `R-9AFFA` plus `spec-lore/` history and stale docstrings,
  removes the TODO entry in PR 2, and records optimized-build (`--release`, `R-5P4TJ`) timing/measurement counts, width
  changes, render passes, before/after frames, and streamed traces (following and scrolled up) in the delivery report.

## Implementation outline (planner-proposed choices)

### Existing paths extended & reused mechanisms

- `crates/gui/farhelm-gui/src/host_text.rs` — refactor `column_breaks` internally (~15–25 lines, zero public API change)
  to expose a small `pub(crate)` static break-site helper (emitting the list flag and per-word candidate break offsets +
  visible char count from `&str`) consumed by both `column_breaks` and `direct_agent/columns.rs` so table wrap
  estimation and real cell wrapping share one exact definition of separator/list break sites without duplicating logic.
- `crates/gui/farhelm-gui/src/direct_agent/columns.rs` — factor `fit`'s ~10-line round-robin spare-room loop into one
  private `grow` helper reused by all three candidate allocations, store `Column`'s list `after` allowance so late rows
  apply the exact same `whole_cells(w.min(WIDEST)) + after` rule, keep `Measured` strictly ephemeral (converting each
  measured cell once into a compact retained wrap summary and dropping `before`/`SharedString` immediately), and keep
  the score cache to the ≤4 active width vectors plus running `(retained_rows, retained_measured_bytes)` counters.
- `crates/gui/farhelm-gui/src/direct_agent/grid.rs` — extend per-table `Sizes` inside `Tables::held` to accumulate
  bounded late-row evidence and pending deferred solves; pass `&[RowSentence]` and `cache.generation` from `RowCache`
  into `Tables::lay_out` / `Sizes::read` so closed rows reuse already-built `RowSentence`s (rebuilding via
  `row_sentence` only for the rare row with an open link disclosure) and unchanged
  `(generation, room, font_size, held_state)` frames short-circuit with zero work on spinner ticks. Reuse
  `Tables::dragged`, `Tables::columns_moved`, and `TableId` retirement.
- `crates/gui/farhelm-gui/src/direct_agent/pan.rs` — reuse `Pans::burst` and `PAUSE` (200 ms) by exposing
  `Pans::panning(table, now)` and clearing `burst` on `Pans::retain` when a table disappears and on
  `set_inert`/`tab_hidden`/window deactivation.
- `crates/gui/farhelm-gui/src/direct_agent/links.rs` — remove `#[cfg(test)]` from `TranscriptLinks::pressing(&self)` so
  `view.rs` reads press state directly (and notifies when `press_moved`/`dropped` ends a press while a table solve is
  waiting).
- `crates/gui/farhelm-gui/src/direct_agent/view.rs` — pass active hold state (all-table hold on `selection.dragging` or
  `links.pressing()`, per-table hold on `Tables::dragged` and `Pans::panning`) into `table_grids` / `Tables::lay_out`;
  release held solves on gesture end, `cancel_gesture`, `set_inert`, `tab_hidden`, and existing
  `observe_window_activation` / `ticker::is_active` loss; schedule a single cancellable `ticker::after(...)` deadline
  only when a pending solve is held by pan momentum expiry (or local resize-oscillation rest if needed — no cross-module
  resize-drag plumbing in `sidebar`/`main_view`/`desktop`). Keep existing `RowPlaces`, `follow_tail`, `SinceDraw`, and
  `links.table_moved` intact.

### PR breakdown (2-PR linear stack)

#### PR 1: `plan/direct-agent-adaptive-table-widths/01-adaptive-column-allocator`

Pure adaptive sizing model, shared break-site helper, and wrap-cost estimator in `host_text.rs` and
`direct_agent/columns.rs`:

- Refactor `host_text.rs::column_breaks` internally to expose a small `pub(crate)` static break-site helper used by both
  `column_breaks` and `columns.rs` (zero change to `HostSentence`'s public API or wrapping output).
- In `columns.rs`, extract `grow` from `fit`, keep `Column`'s `after` list allowance, keep `Measured` ephemeral while
  extracting compact break-segment wrap summaries (whole width, widest unbreakable glyph, break-segment widths), and
  implement top-two natural-width tracking (counting equal widths from separate rows twice), three-way candidate
  generation & deduplication, cached ≤4-vector line-count scoring with incremental row updates, bounded live rescoring
  (128 rows / 64 KiB) with leftover-only fallback, live move hysteresis (`>= 2` lines and `>= 10%`, or `>= 2` on newest
  row and `>= 1` overall) + `ceil(1.5 * N)` cooldown + burst coalescing + immediate wide-glyph override, and full
  closure solve.
- Unit tests in `columns.rs` (preserving every existing test): the 4-column `Worker`/`Plan`/`On plan for`/`State`
  progression (`Worker` reaching 25 at row 6 and 29 at row 9); all seven width examples across 32..=180 cells checking
  no regression vs. initial fit and checking explicitly whether adjacent-width winner flips occur; 40 short keys +
  80-cell explanations followed by two 68-cell keys at 92 cells keeping explanations readable; 200-row alternating
  progressively longer values verifying logarithmically many moves; real-font wrap-estimate accuracy check against GPUI
  shaping (`CosmicTextSystem`: separators, trailing blanks, combining marks, wide text); monotonicity per candidate
  strategy; wide-glyph override during cooldown; rescoring budget cap & leftover-only fallback; closure solve parity
  with one-shot replay.

#### PR 2: `plan/direct-agent-adaptive-table-widths/02-wire-adaptive-table-sizing`

Wire adaptive sizing into `grid.rs`, `pan.rs`, `links.rs`, `view.rs`, specs, tests, changelog fragment, and TODO
removal:

- Update `Sizes` and `Tables::lay_out` in `grid.rs` to take `&[RowSentence]` and `cache.generation`, feed newly complete
  valid body rows (skipping partial last lines, overfull literal rows, and absent cells; never re-measuring sample rows;
  keeping 4,096-byte cap and sparse storage; resetting on replacement/eviction/font-size change; short-circuiting with
  zero work on unchanged generation / spinner ticks).
- Expose `Pans::panning(table, now)` in `pan.rs` and `TranscriptLinks::pressing(&self)` in `links.rs`. Wire all-table
  holds (selection drag, link press) and per-table holds (scrollbar drag, pan/momentum) in `view.rs`, with release on
  gesture end, `cancel_gesture`, `set_inert`, `tab_hidden`, `observe_window_activation` / `ticker::is_active` loss, and
  cancellable `ticker::after(...)` wakeups (plus a local resize-oscillation strategy hold inside `Tables` so oscillating
  width drags keep the active strategy until rest, preserving
  `a_changed_text_size_or_width_leaves_no_old_layout_behind`). Ensure `window.defer` is used for any redraw requested
  from prepaint (`R-6A4K7`).
- Confirm adaptive column moves route through `Tables::columns_moved` -> `links.table_moved` (covering links inside the
  table and links in prose below a shrinking table), preserve `follow_tail` and `ReaderAnchor` (`R-Q76YA`), and count as
  zero new output.
- Real-text GPUI tests in `tests/tables.rs`: reproduce the 4-column 168-cell scenario checking actual row bounds and
  following-prose position at ±1 cell around a wrap boundary; update `the_first_rows_settle_the_columns` (keeping
  partial-row coverage); test byte/row/burst/whole-reply delivery, two identical tables, same-length replacement,
  all-table and per-table interaction holds & release (including closure mid-drag, pan-pause wakeup via executor clock,
  and focus/activation loss in an activated harness window per `R-9CBSD`/`R-ARD2Y`), resize oscillation and
  return-to-width parity, link disclosure & stationary-pointer link hold (including prose below a shrinking table),
  selection & `R-Z6HX9` copy, sticky headings, reattach, cancellation, output gap, truncated prefix, sparse input,
  wide/combining chars, assistive-tech offscreen values, bounded rescoring / stale-evidence reset, and spinner-tick
  zero-rescore verification.
- Collect optimized-build (`--release`, `R-5P4TJ`) timing and measurement counts, width changes, render passes,
  before/after frames at comparable sizes, and streamed traces (following and scrolled up) for the delivery report (keep
  wall-clock thresholds out of CI).
- Update `CONTRACT/direct-agents.md` (`R-PW8TS`), `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-9AFFA`),
  `spec-lore/HISTORY.md`, `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, and stale docstrings in
  `columns.rs`/`grid.rs`; add a changelog fragment under `releasing/changelog.d/`; remove the TODO entry from `TODO.md`.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, adding cross-module resize-drag
plumbing in `sidebar`/`main_view`/`desktop`, duplicating `host_text::column_breaks` instead of sharing break sites,
retaining `ShapedLine`s or per-byte `Measured` vectors across frames, or introducing a private timer), or after repeated
corrective reviews of the same component, run a fresh-context review at your own model and effort with the following
charter verbatim (supplying the original request, settled decisions, outline, current diff, and proposed departure;
write findings to a file in your scratch directory; change no product files or VCS state):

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

Apply the unattended fallback boundary below to any finding from reassessment.

## Stack, PR discipline, and review gate

- Use the `jjstack` skill. Base the stack on `main@origin` (or on this plan's own open PRs when resuming per
  `plans/.agents/executing.md`, step 6) and stay on that base for the whole run — never rebase onto `main@origin`
  mid-stack or before delivery, and never stack on another plan's PRs.
- Bookmarks: `plan/direct-agent-adaptive-table-widths/01-adaptive-column-allocator` and
  `plan/direct-agent-adaptive-table-widths/02-wire-adaptive-table-sizing`.
- Every PR stays a draft; never mark a PR ready and never merge. Never touch `plans/`. Restructure a PR in place rather
  than stacking a fixup PR on top (including open PRs from an earlier run).
- Commit messages, changelog fragments, and validation follow `AGENTS.md` ("Conventional Commits", "Changelog
  fragments", "Tests and validation") and `.agents/test-authoring.md`. Note that `## Release note` below is for the
  release that ships the work, not an instruction to skip PR changelog fragments (`plans/.agents/executing.md`, step 8).
- **Per-PR review gate (explicit demand):** Before finishing each PR (and before launching step 8's spec-compliance
  review so code fixes do not invalidate spec review), run a **single fresh-context reviewer on `opus` at `high`
  effort** (natively or via `scode-harness-shellout`; never paste launch commands here) with this charter:
  - Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
    this goal's acceptance criteria and `efforts/direct-agent-experience.md#adaptive-table-widths`), design (whether the
    shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic Rust/GPUI
    code; check `.agents/test-authoring.md` (supplied verbatim to the reviewer) for test changes.
  - Report findings to the named scratch file, most severe first, with the file, quoted code, what is wrong, and the
    smallest fix; edit nothing and touch no VCS state.
  - Supply only the repo root, the commit range or bookmark, this goal file (with `## Decisions`),
    `.agents/test-authoring.md`, and the output file path. Address all valid findings before moving on.

## Decision logging and unattended fallback

Log major design and implementation forks in the working log (`plan/direct-agent-adaptive-table-widths`) with a
scannable `DECISION` label and the alternatives considered.

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — no question tool, no approval prompt, no closing "should I ...?" or optional menu. Resolve routine
implementation forks within the agreed scope and log consequential choices as `DECISION`. Fold small, obvious,
unambiguous cleanups into the owning PR instead of leaving them as report leftovers (`plans/AGENTS.md`, "Trivial fixes
go in the work, not the report"). Put things the maintainer should know, before/after comparison notes and traces,
effort reassessment, and genuine follow-ups into the delivery report.

When remaining work waits on a decision only the maintainer can make — specifically including any material scope
expansion or weakened guarantee with no agreed fallback, or any unlisted rule change that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" — push everything consistent and **block** per
`plans/.agents/executing.md`, step 10.

## Done criterion

The goal is achieved when both draft PRs (`01-adaptive-column-allocator` and `02-wire-adaptive-table-sizing`) exist on
GitHub on the step-6 base, pass their validation checks (including real-text GPUI tests,
`python3 -B scripts/spec-for check`, `scripts/check-test-sleeps.py`, and `scripts/check-gui-goldens.py` if any rendered
golden scene changes), pass their `opus` `high` review gate, pass step 8 and step 11 spec-compliance reviews (and step
11 user-facing text review if any user-visible in-app wording changed), remove the TODO entry in PR 2, and satisfy the
latest `## Decisions` entry if any. Delivering the report (including optimized-build measurement/render counts,
before/after frames, streamed traces, and the reassessment of `efforts/direct-agent-experience.md`) is the executor's
closing step (`plans/.agents/executing.md`, step 11), not part of the goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Both rule updates below follow directly from the verbatim TODO entry and the maintainer's 2026-12-24 brief in
`efforts/direct-agent-experience.md#adaptive-table-widths`; neither required separate maintainer confirmation on the
planning questions page. Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one
plan", steps 8 and 11, and follows `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed
below that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

### Must honor

- `R-PW8TS` (`CONTRACT/direct-agents.md`, existing clauses): Keep pipe-table syntax/quote/code boundaries, no joining
  across blocks/tools/output gaps, visible streaming tails, empty missing trailing cells, literal overfull rows, aligned
  columns, wrapping before pan, horizontal pan controls/momentum, vertical scroll as over prose, single
  accessible/selectable header with offscreen values in reading order, sticky header, paging, and drag onto pinned
  header.
- `R-Z6HX9` (`CONTRACT/direct-agents.md`): Measure closed-label escaped display text; preserve table and selection copy
  (displayed spelling across all columns including offscreen, tabs/newlines, explicit empties, no hidden destinations);
  keep only fully visible table targets active; hold back any link moved under a stationary pointer by adaptive table
  layout or panning (including prose below a shrinking table) until the pointer moves.
- `R-TVR0D` (`CONTRACT/direct-agents.md`), `R-67S0N` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-07RYQ`
  (`CONTRACT/security.md`), `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`, `R-N9C6S`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-SAH7V`, `R-QBDF0`
  (`crates/gui/farhelm-gui/src/components/INTERNALS.md`): Route all table text and measurements through escaped
  `HostSentence` (visibly escaping tabs in table cells) and preserve `host_text` escaping/isolation guarantees when
  factoring the internal `column_breaks` helper.
- `R-Q52B9` (`CONTRACT/direct-agents.md`), `R-XJGTX` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-1G35Z`,
  `R-7V91N` (`CONTRACT/terminal-core.md`): Drop cached measurements and refit immediately on terminal text-size changes,
  clamping pan.
- `R-P2FZ3` (`CONTRACT/direct-agents.md`), `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Keep
  rendering local with zero rescoring on spinner ticks; never hold `ticker::Clock` active for idle tables.
- `R-VVYHG`, `R-0HQSX` (`CONTRACT/direct-agents.md`): Never join a table across an output gap or infer closure from a
  quiet interval; honor parser closure on exit/cancellation and match replay including truncated prefixes.
- `R-99F5K`, `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Preserve remote-loopback hover
  disclosure/tunnel click guards and release held solves when `set_inert(true)` applies.
- `R-Q76YA`, `R-W4Y0S` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Preserve `follow_tail`, `inspecting`,
  the reader's first surviving readable logical row below any pinned heading through adaptive table reflow (counting
  reflow as zero new output), and manual link-disclosure folds when reusing `RowSentence`s.
- `R-40VYY`, `R-7Q1B1` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-2ZY9Q`, `R-PQ114`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-J71VR` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`),
  `R-1AA63`, `R-W4PPP`, `R-R6TZG` (`CONTRACT/keyboard-focus.md`): Preserve table tab-stop order, split-axis keyboard
  panning, focus return to `Transcript` via `focus::focus_control` when a focused wide table fits, no focus stealing on
  layout changes, and assistive-technology exposure of all cell values including offscreen ones.
- `R-NZ6AQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-KB6F9`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Preserve completed row selections across adaptive reflow and
  write all copies through `components::write_clipboard`.
- `R-NFHM0` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-8CCXS`
  (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), `R-PKRA3` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`),
  `R-Y6G4A`, `R-D1QPV` (`CONTRACT/terminal-links.md`): Route every adaptive column change through
  `Tables::columns_moved` -> `links.table_moved` to discard stale hits/checks/presses and apply the stationary-pointer
  toggle hold.
- `R-S3PJN`, `R-2HHWP`, `R-YHQG8`, `R-7KSHE`, `R-7SK9F` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-SF45Q`
  (`crates/gui/farhelm-gui/src/components/INTERNALS.md`), `R-4K6V3`, `R-8MRC4`, `R-G645K` (`crates/gui/INTERNALS.md`),
  `R-6A4K7`, `R-T5EXY`, `R-EXME2` (`crates/gui/farhelm-gui/INTERNALS.md`): No detached tasks, threads, sleeps,
  `Instant::now`, private timers (`BackgroundExecutor::timer` / `request_animation_frame` / `on_next_frame`),
  animations, `unwrap`/`expect` in non-test GUI code, or `cx.notify()` during prepaint; use
  `cx.background_executor().now()`, cancellable `ticker::after(...)` deadlines for held-solve wakeups, and
  `window.defer` from prepaint.
- `R-9CBSD`, `R-ARD2Y`, `R-RQX27`, `R-VE9DD`, `R-5P4TJ` (`crates/gui/farhelm-gui/INTERNALS.md`), `R-ZXHK1`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-WKWRY` (`crates/INTERNALS.md`): Route focus-loss hold
  release through `observe_window_activation` / `ticker::is_active` and test in-process in an activated harness window;
  no `cfg(test)` behavior branches in render paths; real text system for layout/wrapping tests; optimized (`--release`)
  build for reported timing measurements; golden check if changed; clippy green.
- `R-48XTJ`, `R-WT484`, `R-8YPZK`, `R-973H7` (`INTERNALS.md`), `R-WTHDF` (`crates/gui/CONTRACT.md`), `R-BN9KY`,
  `R-CZJE4`, `R-S4PS3`, `R-2N1JJ`, `R-B9WN9` (`CONTRACT/global.md`): Harness-agnostic shared implementation, original
  permissively licensed code, bounded untrusted-text handling, and raw PTY terminals untouched.

### Must change

Both edits below follow directly from the verbatim TODO entry, the settled 2026-12-24 brief, and the 2026-12-24 planning
Q&A answers (neither required separate confirmation on the planning questions page) and land in PR 2 alongside the
wiring and tests:

1. **`R-PW8TS`** (`CONTRACT/direct-agents.md`, PR 2; plus `spec-lore/HISTORY.md`):
   - **Current text:** Promises aligned columns wrapping within cells first, horizontal panning once minima cannot
     shrink further, sticky header, keyboard/accessibility, and cites `the_first_rows_settle_the_columns` without
     adaptive streaming column refinement, interaction holds, oscillating resize-drag stability, or closure/replay
     parity promises.
   - **Planned new text (summary addition, inserted after
     `Keep aligned columns at every width, wrapping within cells first.`):** "Start column widths from the header and
     first complete rows and refine them as later complete valid rows arrive, using spare space first, moving live only
     for a material height improvement without introducing horizontal pan from a late long value alone (a genuinely
     wider unbroken glyph still bypasses the live-move gate and cooldown), pausing automatic moves across all tables in
     the transcript during a selection drag or link press and on that table during a scrollbar drag or table pan
     (including momentum) until end, cancellation or focus loss (explicit pane resize or text-size changes refit
     immediately, holding the active allocation strategy across an oscillating resize drag until rest), and solving once
     when the table closes (never on silence or across a gap) so live streaming and replay match at the same settled
     width."
   - **Planned new text (detail addition, paragraph 2 after `Values wrap within their cells first.`):** Specify initial
     three-row sample sizing, adaptive refinement over newly complete valid rows (ignoring partial last lines, absent
     cells, and literal surplus rows), spare-room-first live moves only for material height improvement with cooldown
     and burst coalescing, no new horizontal pan from a late long string alone while still widening for a genuinely
     wider unbroken glyph even during cooldown (subject to active interaction holds), interaction holds across all
     tables in the transcript during a selection drag or link press and per-table during a scrollbar drag or table pan
     (including momentum), releasing on end, cancellation or focus loss after rechecking identity and dimensions,
     immediate refit and pan clamp on explicit resize or text-size changes (holding the active allocation strategy
     across an oscillating resize drag until rest and restoring the identical layout at the same settled width), and one
     closure solve when the table closes (including a sealed last row without a trailing newline at reply end,
     cancellation, or an output gap, even if the turn continues) matching replay/reattach. Update `enforced_by`
     (extended `the_first_rows_settle_the_columns`, `a_drag_holds_the_columns_until_it_ends`, and the new real-text
     tests) and record the 2026-12-24 brief and Q&A hold-scope decisions in `spec-lore/HISTORY.md`.
2. **`R-9AFFA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 2; plus
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):
   - **Current text (summary excerpt):** "Keep sparse rows sparse and retire horizontal state with its table
     occurrence."
   - **Planned new text (summary replacement):** "Keep sparse rows sparse, bound per-table adaptive sizing evidence and
     live rescoring (retaining no `ShapedLine` per cell, zero rescoring on clock/spinner ticks), and retire horizontal
     and sizing state with its table occurrence (dropping stale evidence on replacement, eviction or metric change)."
   - **Planned new text (detail addition):** Bound per-table adaptive sizing evidence (`Sizes`): 4,096-byte per-cell
     measurement cap, sparse storage, compact break/advance summaries with ephemeral `Measured` (no `ShapedLine`
     retained per cell), 128-row and 64 KiB live-rescoring cap per reconsideration (deferring redistribution to closure
     when exceeded while still allowing leftover-only growth when no displayed column shrinks), dropping stale evidence
     on table replacement, eviction, or text-metric change, retiring sizing state with `TableId` alongside horizontal
     state, and zero rescoring on unchanged generations or clock/spinner ticks (with one linear final solve over bounded
     measurements at closure). Update `enforced_by` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

### Planning concern checklist answers

- **Root `INTERNALS.md` triggers:** `R-3BX7G` no, `R-6D400` no, `R-RDJKN` no, `R-ZM4W8` no, `R-QMPWJ` no, `R-C5698` no
  (purely in-memory desktop GUI table column sizing; no wire, host, checkpoint, persistence, installer, or network
  changes).
- **Path-independent concerns:** older/newer component wire/schema/defaults: **no**; restart survival or running session
  after update: **no**; installer/updater/Mac bundle/release site: **no**; CLI surface or agent terminal: **no**;
  outbound connection, credential flow, trust decision, or destructive action: **no** (opened
  `CONTRACT/direct-agents.md` `R-Z6HX9`/`R-TVR0D`, `direct_agent/CONTRACT.md` `R-67S0N`/`R-99F5K`,
  `direct_agent/INTERNALS.md` `R-NFHM0`, and `components/CONTRACT.md` `R-BHA03`/`R-V21EK` to confirm escaping and
  link-hold protections stay intact); per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **no**
  (`R-48XTJ`).

## Release note

No release note needed.
