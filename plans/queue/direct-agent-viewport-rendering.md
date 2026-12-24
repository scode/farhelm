# Plan: Keep long conversations and tables responsive in the Farhelm interface

Execute this plan unattended inside a checkout of `scode/farhelm`, following `plans/AGENTS.md` and
`plans/.agents/executing.md`. Deliver the work as a clean four-PR linear stack (plus a conditional fifth PR if Stage 5
measurements show unchanged history still dominates typical appends) on `main@origin` (or on top of this plan's own open
PRs when resuming).

**Dependencies:** This plan depends on both `direct-agent-adaptive-table-widths.md` and `direct-agent-compact-prompt.md`
having landed on `main` first (listed as `(after direct-agent-adaptive-table-widths.md, direct-agent-compact-prompt.md)`
in `plans/queue/INDEX.md`), because all three touch transcript layout geometry and scroll anchoring.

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
cargo xtask records path plan/direct-agent-viewport-rendering
```

Invoke the `agent-resumeable` skill on `log.md` in the directory that command prints (`plans/.agents/outside-files.md`,
"Files outside the repository"). If `log.md` already exists, read all of it, cross-check it against GitHub's open
`plan/direct-agent-viewport-rendering/*` PRs and any `## Decisions` entries in this file (GitHub is authoritative for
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

- **Status file:** `farhelm-plan-direct-agent-viewport-rendering-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/direct-agent-viewport-rendering` record directory (`plans/.agents/outside-files.md`).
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

Eliminate full-conversation element construction, layout, prepaint, paint, and dense link-probe walks on warm frames (4
Hz spinner pulses, sidebar redraws, scrolling, typing, hover, and appends) in the Farhelm interface by maintaining a
persistent vertical geometry index independent of mounted elements and mounting only rows in reach (viewport plus
bounded overscan) — first for table bodies and then for prose runs — while preserving offscreen assistive-technology
reading (`R-PW8TS`, `R-R6TZG`), exact forward Tab order (`R-7Q1B1`), logical-range selection and copying (`R-NZ6AQ`,
`R-Z6HX9`), link safety (`R-NFHM0`), scroll anchoring and following (`R-Q76YA`), and bottom-aligned short conversations
(from `direct-agent-compact-prompt.md`). Measure changed-generation streaming separately from warm redraws and add
incremental sealed-reply reuse if unchanged history still dominates typical appends.

### Requirement sources

Keep these three sources distinct throughout execution and review:

1. **Maintainer request (verbatim `TODO.md` Immediate entry):**
   > **Keep long conversations and tables responsive in the Farhelm interface.** Follow the
   > [rendering brief](efforts/direct-agent-experience.md#render-only-the-rows-in-reach). Limit repeated layout and
   > drawing to the rows in reach. Preserve offscreen reading, keyboard access, selection, copying and scroll position.
   > Measure streaming separately from redraws. Effort: `efforts/direct-agent-experience.md`.
2. **Maintainer-approved brief and planning Q&A decisions:**
   - Detailed design contract: `efforts/direct-agent-experience.md`, section `#### Render only the rows in reach`
     (2026-12-24 decision), together with `### Redraw CPU on long conversations` and `## Constraints for every plan`.
     Read those sections in full before starting; every measurement, geometry-index, accessibility, driver,
     virtualization, streaming-reuse, and acceptance requirement there is binding.
   - No change to history bounds/retention (`R-9AFFA`), what counts as a new line (`R-Q76YA`), the 4 Hz pulse cadence,
     transcript appearance, or any harness/wire/protocol behavior (nothing harness-specific for Codex app-server or
     Claude Agent SDK). No new timer (`R-S3PJN`), no GPUI view `.cached()` replay (`src/cache.rs`, `R-KDK16`,
     `R-SQRTQ`), no horizontal table virtualization, no second vertical scroller inside tables, no user-facing
     production feature switch, and no wall-clock timing thresholds in CI. Leave separate desktop idle CPU and fleet
     work alone.
   - Planning Q&A decisions (2026-12-24):
     - **Per-PR review gate:** Single fresh-context agent on `opus` at `high` effort.
     - **Clock-transition boundary helpers:** Co-locate tiny `next_change(elapsed)` helpers next to
       `crates/gui/farhelm-gui/src/session_list/age.rs::relative` and
       `crates/gui/farhelm-gui/src/components/mod.rs::elapsed_clock` so bucket boundaries keep one source of truth
       without duplicating thresholds inside `direct_agent/geometry.rs`.
     - **Release note:** `No release note needed.` (recorded in `## Release note` below).
     - **Effort brief ownership:** Ordinary code plan — leave `efforts/direct-agent-experience.md` untouched (`Status:`,
       direction, existing decisions, `## Review of direct-agent-viewport-rendering`, and any new TODOs stay with plan
       review). Reassess the effort in the delivery report, explaining what you learned and recommending how much to
       take on next (or stopping).
3. **Binding repository constraints:**
   - Module spec tree (`## Spec compliance` below), especially `R-PW8TS`, `R-Z6HX9`, `R-3WY57`, `R-P2FZ3`, `R-R6TZG`,
     `R-W4PPP`, `R-A06TZ`, `R-67S0N`, `R-TVR0D`, `R-99F5K`, `R-F20D9`, `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`, `R-40VYY`,
     `R-7Q1B1`, `R-NZ6AQ`, `R-NFHM0`, `R-2ZY9Q`, `R-4XB1H`, `R-7XZJY`, `R-8GH0R`, `R-KDK16`, `R-SQRTQ`, `R-S87Y5`,
     `R-S3PJN`, `R-6JJR1`, `R-43P5B`, `R-YHQG8`, `R-RQX27`, `R-5BHQ2`, `R-6A4K7`, `R-44AXK`, `R-A9CWW`, `R-VE9DD`,
     `R-5P4TJ`, `R-SAMRN`, `R-VZ0AB`, `R-T5EXY`, `R-48XTJ`, `R-WT3JB`, `R-7NVTN`, `R-N5DRS`, `R-47XMQ`, `R-8MRC4`,
     `R-4K6V3`, `R-G645K`, and `SHARED/test-automation-bridge.md` (`R-12NBF`, `R-0WZT4`).
   - Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"),
     `.agents/test-authoring.md`, and `website/AGENTS.md` ("Regular changes do not edit docs pages": never edit
     `website/src/content/docs/` or `scripts/docs-shots/`).

### Acceptance criteria

- Keeps the full walk available to tests as a reference (via an injected runtime policy field with a `#[cfg(test)]`
  setter — zero `#[cfg(test)]` behavior branches in `DirectAgentView::render` per `R-RQX27`, and no user-facing
  production switch) and records per-pass and per-presented-update counters using a local `#[cfg(test)]` recording
  helper (matching `render_count.rs`, zero production plumbing, sampling before inspection so driver inspection frames
  do not skew counts).
- Maintains a persistent vertical geometry index (`direct_agent/geometry.rs`) with compact prose runs and per-table body
  cumulative-height vectors (binary search, upgradable to a prefix-sum tree if suffix edits dominate), exact fractional
  extents (no per-row rounding, zero retained GPUI `LayoutId`s), accounting once for gaps, table
  tools/heading/body/rail, notices, local lines, and the bottom-alignment leading gap from
  `direct-agent-compact-prompt.md`. Verifies exact parity against full layout in shadow mode (PR 2), then retires
  `RowPlaces` as a separate store and runs no shadow-mode full-walk checks on ordinary production frames once omission
  ships (`R-WT3JB`).
- Complete invalidation across effective text width, font metrics, display scale, wrap style, folds, open destinations,
  quote indentation, timing gutter width, row spacing, and clock-digit rollovers (via a per-document clock-transition
  index built in `refresh_rows` using the co-located `next_change` helpers in `session_list/age.rs` and
  `components/mod.rs`, handling backward wall-clock jumps and preserving `Cadence::Ages`/`Seconds` and visible ages
  without full-row walks on stable generations). Pan, highlight, or 4 Hz pulse changes no height. Retires per-occurrence
  state on trim, replacement, snapshot, clear, and teardown using existing `Row` occurrence identities (never reused
  indices, equal lengths, or identical table text).
- Preserves offscreen assistive-technology reading from the very first omission PR (`R-PW8TS`, `R-R6TZG`, `R-Z6HX9`,
  `R-3WY57`, `R-F20D9`): gates both table-body (PR 3) and prose-run (PR 4) omission on `!window.is_a11y_active()`
  checked every frame (never `is_a11y_enabled()`), verifying late activation via `simulate_accessibility_activation`
  both mid-table (PR 3) and mid-prose (PR 4) against full rendering across pulse, pan, focus, reflow, open destination,
  inert surface, and hiding. Handles `window.driver_enabled()` independently via the injected runtime policy (preserving
  full driver inspection by default while proving ordinary `driver_enabled() == false` windowing in separate windows and
  exercising reduced rendering under driver capture via the test setter). Evaluates lightweight offscreen active-a11y
  rows only with shared accessibility metadata; if exact parity is not demonstrated cleanly, retains full active
  rendering and reports its cost separately (never weakening `R-PW8TS` without a separate maintainer decision).
- Mounts only rows within the viewport plus bounded overscan (starting at one viewport above and below) inside the
  single tracked vertical scroller (`R-5BHQ2`) using one shared `WindowedRun` helper across both `TableBlock` body spans
  (PR 3) and prose runs (PR 4), keeping exact top/bottom spacer heights with zero hitbox/semantics/focus, keeping real
  table shells/tools/focus handles/heading/rail mounted at exact vertical positions in exact forward Tab order
  (`R-7Q1B1`, `R-4XB1H`, `R-8GH0R`), keeping the focused element and pending reveals reachable, never virtualizing
  editor, new-lines pill, question/approval docks, queued prompts, or voice controls, and proving same-frame coverage on
  large jumps (Home, End, thumb jumps, large wheel deltas, focus reveal, anchor correction) with zero blank holes or
  second-frame fill (`R-6A4K7`).
- Converts `TranscriptLinks` to a sparse map keyed by `logical_row` with `RowIdentity` + target validation, explicit
  `drawn: bool` replacing every `view.links.row_drawn(...)` hidden-tab guard across `view.rs` (`pressable`
  selection/link press, drawer toggle, `line_control`, `table_rail`, and `copy_table` — checking `drawn` plus
  mounted/identity validation where a row index applies so linkless mounted rows remain selectable and toggleable while
  hidden-tab late presses remain ignored), and `None` `TextProbe` on linkless rows/cells — decoupling warm-frame scans
  from `row_links.len()`, publishing only current clipped hit geometry, withdrawing lost hover/press, blocking clicks
  through pinned headings, requiring pointer motion after reflow, never triggering file checks merely because a row
  entered overscan, and preserving logical-range selection and copy through unmounted rows (`R-NZ6AQ`, `R-Z6HX9`,
  `R-NFHM0`).
- Measures changed-generation streaming separately from warm redraws; if unchanged history still dominates typical
  appends, lands Stage 5 (starting with sealed-`Item::Reply` caching, adding intra-reply incremental Markdown/table
  prefix reuse only if single-long-reply measurements still require it, reparsing from the earliest affected boundary
  with full-rebuild fallback on ambiguous edits/trim/loss/snapshot and prefix parity against full `Transcript::layout`).
- With stable metrics and inactive accessibility, counter tests prove warm pulse and ordinary scroll build at most the
  viewport, bounded overscan, and enumerated controls/dirty rows, with zero body builds for a distant table, zero
  unchanged source parsing on a pulse, bounded retained state across traversal and trim, and appending a fitting row
  does not rebuild all prior visual rows. Aims for `>= 5×` reduction on the 2,000-row warm case on an optimized build
  (`R-5P4TJ`) with no material regression on short replies; records median/p95 update time, main-thread CPU, peak
  memory, phase counts (first attach, warm changes, resize, final table settlement, reconnect, distant table scrolled
  away, active accessibility), randomized trace parity against full walk (identical visible content, copy bytes, logical
  counts, hit targets, tab sequence, focus, anchor drift `<= 1` physical pixel without accumulation), continuous
  two-table scroll boundary frames, and any remaining bottlenecks in the delivery report. Updates all rules in
  `## Spec compliance` in the PR whose code changes them and removes the TODO entry in the final PR.

## Implementation outline (planner-proposed choices)

### Existing paths extended & reused mechanisms

- `crates/gui/farhelm-gui/src/session_list/age.rs` and `crates/gui/farhelm-gui/src/components/mod.rs` — add tiny
  co-located `next_change(elapsed)` helpers beside `relative` and `elapsed_clock` (no change to existing public `Age` or
  formatting output) so `direct_agent/geometry.rs` shares the exact digit-rollover thresholds.
- `crates/gui/farhelm-gui/src/direct_agent/geometry.rs` (new module inside `direct_agent`, which is not a `mixed`
  directory and needs no `[[owns]]` claim) — owns the persistent vertical geometry index (compact prose runs + per-table
  body cumulative-height vectors with binary search, exact fractional extents, leading bottom-alignment gap accounted
  once, complete layout-key invalidation, per-occurrence retirement using a small `RowIdentity` extracted from existing
  `Row::source`/`attachment`/`DrawerHead::occurrence` fields, and the clock-transition index) plus the shared
  `WindowedRun` helper used by both `TableBlock` (PR 3) and prose runs (PR 4).
- `crates/gui/farhelm-gui/src/direct_agent/view.rs` — keeps `RowCache` as the complete logical document, keeps
  `follow_tail`, `SinceDraw::survivor`, prepaint anchor correction, `offset_recorder` (after GPUI's clamp), and the
  single `TRANSCRIPT_ID` `.overflow_y_scroll()` container; evolves `PlacedRow` to carry explicit logical `row: usize`
  feeding `geometry.rs`, then retires `RowPlaces` as a parallel store in PR 3; reuses existing `row`, `table_row`,
  `table_tools`, and `table_rail` constructors across full and windowed paths; holds an injected runtime rendering
  policy (defaulting to windowed when `!window.is_a11y_active() && !window.driver_enabled()`, with `#[cfg(test)]`
  setters for full-walk reference and reduced-under-driver capture).
- `crates/gui/farhelm-gui/src/direct_agent/grid.rs` — mounts `WindowedRun` as `TableBlock`'s body child while keeping
  `tools`, `head`, `rail`, `Shown` pinning, push-off, quarter-height cutoff, masking, and scrollbar math against full
  block bounds.
- `crates/gui/farhelm-gui/src/direct_agent/links.rs` — converts `TranscriptLinks::rows` from dense `Vec<RowLinks>` to a
  sparse map keyed by `logical_row` storing `RowIdentity` + `RowLinks`, adds explicit `drawn: bool` replacing every
  `view.links.row_drawn(...)` hidden-tab guard across `view.rs` (`pressable` selection/link press, drawer toggle,
  `line_control`, `table_rail`, and `copy_table` — checking `drawn` plus mounted/identity validation where a row index
  applies so linkless mounted rows remain selectable and toggleable while hidden-tab late presses remain ignored), and
  omits `TextProbe` (`HostSentence::probe` `Option`) on linkless mounted rows/cells.
- `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` & `transcript/work.rs` — untouched through PR 4; only extended
  in conditional PR 5 if Stage 5 streaming measurements show unchanged history dominates appends (starting with
  sealed-`Item::Reply` caching before considering intra-reply incremental Markdown/table prefix reuse).
- `crates/gui/farhelm-gui/src/direct_agent/tests.rs` & `tests/{tables,work,pinned_time,questions}.rs` — local
  `#[cfg(test)]` phase/stage counters (matching `render_count.rs` per `R-RQX27`), fast deterministic counter/parity
  tests in default `cargo test`, and `#[ignore]`d scale benchmark runners for `cargo test --release -- --ignored`
  (`R-5P4TJ`).

### PR breakdown (4-PR linear stack + conditional PR 5; each PR leaves a working pane)

#### PR 1: `plan/direct-agent-viewport-rendering/01-render-counters-and-reference`

Stage 1 — Comparison harness, local `#[cfg(test)]` counters, and baseline measurements:

- Add a local `#[cfg(test)]` phase/stage counter helper in `direct_agent` (following `render_count.rs` per `R-RQX27` —
  inline no-ops in non-test builds, zero production constructor plumbing) counting per-pass and per-presented-update
  work across `refresh_rows` (source items visited, reply bytes parsed, rows compared, new sentences, table
  measurements) and `render` (cache walks, time formatting, `table_grids`, `TableBlock` rows built/laid
  out/prepainted/painted, geometry/places work, shaping, cells, link probes, semantic nodes, focus handles, retained
  bytes, invalidations, `Links` scans, `SinceDraw` survival, scroll-bounds updates), distinguishing pulse-only vs.
  sidebar-driven frames and sampling before driver inspection.
- Add the injected runtime rendering-policy field on `DirectAgentView` with `#[cfg(test)]` setters for the full-walk
  reference mode (and later the reduced-under-driver capture override).
- Add the fake-session real-text fixture suite covering 400 & 8,000 plain entries, a single long reply, 40 / 200 / 2,000
  four-column rows, 512 headings over 2,000 one-cell rows, many small tables, two tall tables separated by prose, one
  enormous wrapped cell, the adaptive sizing example, a late wide glyph, folds, trims, repeated snapshots, and a hidden
  session receiving events (keeping heavy multi-iteration wall-clock/CPU/memory runners `#[ignore]`d for
  `--release --ignored` per `R-5P4TJ` while fast counter assertions run in default tests), and capture baseline
  reference numbers.

#### PR 2: `plan/direct-agent-viewport-rendering/02-persistent-row-geometry-index`

Stage 2 + Stage 3.4 — Persistent vertical geometry index in shadow mode and sparse `TranscriptLinks`:

- Add the tiny co-located `next_change(elapsed)` helpers beside `session_list/age.rs::relative` and
  `components/mod.rs::elapsed_clock` (handling backward wall-clock jumps cleanly in `geometry.rs`).
- Introduce `direct_agent/geometry.rs` with compact prose runs, per-table body cumulative-height vectors with binary
  search (upgradable to a prefix-sum tree only if suffix edits dominate), exact fractional extents, leading
  bottom-alignment gap accounted once, complete layout-key invalidation, `RowIdentity` derived from existing `Row`
  occurrence fields, per-occurrence retirement on trim/replacement/snapshot/clear/teardown, previous/next geometry
  separation until frame commit, zero retained `LayoutId`s, and the `refresh_rows` clock-transition index preserving
  `Cadence::Ages`/`Seconds` in O(1) on warm frames.
- Evolve `PlacedRow` to carry an explicit logical `row: usize` feeding `geometry.rs`, and run shadow-mode parity tests
  asserting exact equality against `RowPlaces` across wraps, folds, open destinations, adaptive table column changes,
  fractional display scales, clock-digit rollovers, short-to-overflow transitions (both directions with bottom
  alignment), work-group inspection anchoring, trim markers, and snapshot rebases.
- Convert `TranscriptLinks` (`links.rs`) to a sparse map keyed by `logical_row` validating `RowIdentity` + target, add
  explicit `drawn: bool` replacing every `view.links.row_drawn(...)` hidden-tab guard across `view.rs` (`pressable`,
  drawer toggle, `line_control`, `table_rail`, and `copy_table`), skip `TextProbe` on linkless rows/cells, and add an
  in-process test verifying linkless row selection/copy and drawer toggle work with zero probes while a shell-tab hide
  still ignores late presses across linkless rows, drawers, table rails, and `Copy table`.
- Update `R-9AFFA` and `R-NFHM0` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (plus
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`) for the geometry index, clock-transition index, and
  sparse link probes.

#### PR 3: `plan/direct-agent-viewport-rendering/03-a11y-and-table-viewport-window`

Stage 4 + Stage 3a — Offscreen accessibility gate first, then shared `WindowedRun` for table bodies:

- Implement the `!window.is_a11y_active()` gate (checked every frame, never `is_a11y_enabled()`) and honest
  `window.driver_enabled()` handling through the injected rendering policy (defaulting to full rendering when
  `is_a11y_active()` or `driver_enabled()`, with the test setter enabling reduced rendering under driver capture for
  visible comparisons, and separate `driver_enabled() == false` counter tests proving ordinary windowing runs). Verify
  late accessibility activation (`simulate_accessibility_activation`) mid-table against full rendering across pulse,
  pan, focus, reflow, open destination, inert surface, and hiding, checking reading order, roles, row/column indices,
  empty values, titled cells, single header, names, actions, and focus, and checking actual platform activation on Linux
  and macOS.
- Add the shared `WindowedRun` helper in `geometry.rs` and wire it as `TableBlock`'s body child (exact combined
  top/bottom spacer heights with zero hitbox/semantics/focus; viewport + one-viewport overscan; real shell, tools, focus
  handles, heading, and rail kept; zero body builds for distant tables). Switch `follow_tail`, `on_rows`, selection, and
  the anchor canvas to query `geometry.rs`, retiring `RowPlaces` as a parallel store and running no shadow-mode
  full-walk comparison on ordinary production frames (`R-WT3JB`).
- Probe Home, End, thumb jumps, large wheel deltas, Tab focus reveal into a distant table (`R-7Q1B1`, `R-4XB1H`,
  `R-8GH0R`), and anchor correction first using pre-layout target selection (`scroll.offset()`, `following`,
  `tables.focused(window)`, geometry-predicted anchor) + safe full-traversal fallback for uncertain frames; add
  `layout_as_root`/`prepaint_at` inside `WindowedRun` only if the probe demonstrates a real frequent prepaint-escaping
  jump where full fallback is measurably unacceptable (never showing a blank hole or scheduling a second frame in
  prepaint, `R-6A4K7`).
- Measure active accessibility cost separately and evaluate lightweight offscreen rows only if accessibility metadata
  (IDs, roles, names, indices) is shared with `table_row()`/`row()`; if exact parity cannot be demonstrated cleanly,
  retain full active rendering and report its cost.
- Verify no file check fires merely when a row enters overscan, plus all existing table/sticky/scrollbar/link/focus/copy
  tests and randomized jump/resize/width-change traces against full walk. Update `R-9AFFA` and `R-Q76YA` in
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, `R-F20D9` in
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (replacing the stale `"whose transcript is not virtualized"`
  rationale while keeping the 4 Hz cadence), `R-PW8TS` in `CONTRACT/direct-agents.md` (tightening the summary sentence
  to include `"even outside the view"` to match its existing detail, plus table offscreen-a11y `enforced_by` citations —
  without weakening any guarantee), and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

#### PR 4: `plan/direct-agent-viewport-rendering/04-prose-viewport-and-parity`

Stage 3b — Prose-run viewport windowing, randomized trace parity, and warm vs. streaming measurements:

- Reuse `WindowedRun` for runs of ordinary prose rows (including open drawers, long replies, and code) under the exact
  same `!window.is_a11y_active()` / `driver_enabled()` gate, keeping all Tab stops mounted in exact forward order
  (`R-7Q1B1`), keeping focused elements and pending reveals mounted, never virtualizing editor, new-lines pill,
  question/approval docks, queued prompts, or voice controls, preserving logical-range selection and copy through
  unmounted rows (`R-NZ6AQ`, `R-Z6HX9`), and ensuring no file check fires on overscan entry.
- Add late `simulate_accessibility_activation` mid-prose parity tests (verifying notices/warnings, shortened paths,
  closed link labels, work-group headers, reply ages + exact local hover times, and settled form rows against full
  rendering).
- Run the full randomized trace parity suite (jumps during width change, reverse page travel, fractional scales, rapid
  typing, opening a group while following, disclosure under a resting pointer, loss during selection; verifying
  identical visible content, copy bytes, logical counts, hit targets, tab sequence, focus, and anchor drift `<= 1`
  physical pixel without accumulation), continuous two-table scroll boundary comparisons, and optimized-build
  (`R-5P4TJ`) warm vs. changed-generation measurements across all Stage 5 fixtures (verifying counter assertions and
  aiming for `>= 5×` warm 2,000-row speedup with no short-reply regression).
- Update `R-9AFFA` and `R-Q76YA` (`direct_agent/INTERNALS.md`) and
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (plus `enforced_by` citations on `R-NZ6AQ`/`R-7Q1B1`
  where helpful). If Stage 5 streaming measurements show unchanged history does NOT dominate typical appends, add the
  changelog fragment under `releasing/changelog.d/` and remove the TODO entry from `TODO.md` in PR 4.

#### Conditional PR 5: `plan/direct-agent-viewport-rendering/05-streaming-layout-reuse` (only if Stage 5 measurements require it)

Stage 5 — Incremental sealed-reply layout reuse (omit this PR entirely if PR 4's changed-generation measurements show
unchanged history does not dominate typical appends):

- Start with sealed-`Item::Reply` caching in `Transcript::layout` / `RowCache` (keyed by item occurrence, text length,
  and fold state, with full rebuild on trim/loss/snapshot/ambiguous edits and prefix parity verified against full
  `Transcript::layout`). Only add intra-reply incremental Markdown/table prefix parsing (reparsing from the earliest
  affected boundary including pending delimiter line, open fence, quote, or regrouped work) if single-long-reply
  streaming measurements show `reply_into` still dominates.
- Update `R-9AFFA` (`direct_agent/INTERNALS.md`) and `HISTORY.md` for streaming fragment reuse, record post-Stage-5
  optimized-build streaming metrics, add the changelog fragment under `releasing/changelog.d/`, and remove the TODO
  entry from `TODO.md`.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, introducing GPUI `.cached()` view
replay, adding a nested vertical scroller, adding a new timer, weakening `R-PW8TS` offscreen reading, modifying or
patching GPUI for accessibility, or writing an intra-reply incremental Markdown parser without measured need), or after
repeated corrective reviews of the same component, run a fresh-context review at your own model and effort with the
following charter verbatim (supplying the original request, settled decisions, outline, current diff, and proposed
departure; write findings to a file in your scratch directory; change no product files or VCS state):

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
- Bookmarks: `plan/direct-agent-viewport-rendering/01-render-counters-and-reference`,
  `plan/direct-agent-viewport-rendering/02-persistent-row-geometry-index`,
  `plan/direct-agent-viewport-rendering/03-a11y-and-table-viewport-window`,
  `plan/direct-agent-viewport-rendering/04-prose-viewport-and-parity`, and (only if Stage 5 is triggered)
  `plan/direct-agent-viewport-rendering/05-streaming-layout-reuse`.
- Every PR stays a draft; never mark a PR ready and never merge. Never touch `plans/`. Restructure a PR in place rather
  than stacking a fixup PR on top (including open PRs from an earlier run).
- Commit messages, changelog fragments, and validation follow `AGENTS.md` ("Conventional Commits", "Changelog
  fragments", "Tests and validation") and `.agents/test-authoring.md`. Note that `## Release note` below is for the
  release that ships the work, not an instruction to skip PR changelog fragments (`plans/.agents/executing.md`, step 8).
- **Per-PR review gate (explicit demand):** Before finishing each PR (and before launching step 8's spec-compliance
  review so code fixes do not invalidate spec review), run a **single fresh-context reviewer on `opus` at `high`
  effort** (natively or via `scode-harness-shellout`; never paste launch commands here) with this charter:
  - Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
    this goal's acceptance criteria and `efforts/direct-agent-experience.md#render-only-the-rows-in-reach`), design
    (whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic
    Rust/GPUI code; check `.agents/test-authoring.md` (supplied verbatim to the reviewer) for test changes.
  - Report findings to the named scratch file, most severe first, with the file, quoted code, what is wrong, and the
    smallest fix; edit nothing and touch no VCS state.
  - Supply only the repo root, the commit range or bookmark, this goal file (with `## Decisions`),
    `.agents/test-authoring.md`, and the output file path. Address all valid findings before moving on.

## Decision logging and unattended fallback

Log major design and implementation forks in the working log (`plan/direct-agent-viewport-rendering`) with a scannable
`DECISION` label and the alternatives considered (including whether Stage 3.2 needed `layout_as_root`/`prepaint_at`,
whether lightweight offscreen active-a11y rows proved exact parity or retained full active rendering, and whether Stage
5 streaming reuse was triggered).

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — no question tool, no approval prompt, no closing "should I ...?" or optional menu. Resolve routine
implementation forks within the agreed scope and log consequential choices as `DECISION`. Fold small, obvious,
unambiguous cleanups into the owning PR instead of leaving them as report leftovers (`plans/AGENTS.md`, "Trivial fixes
go in the work, not the report"). Put things the maintainer should know, benchmark tables, remaining bottlenecks, effort
reassessment, and genuine follow-ups into the delivery report.

When remaining work waits on a decision only the maintainer can make — specifically including if an upstream GPUI
accessibility change or weakening `R-PW8TS`'s offscreen reading contract would be needed, any material scope expansion
or weakened guarantee with no agreed fallback, or any unlisted rule change that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" — push everything consistent and **block** per
`plans/.agents/executing.md`, step 10.

## Done criterion

The goal is achieved when all draft PRs (PRs 1–4, plus PR 5 if Stage 5 measurements trigger it) exist on GitHub on the
step-6 base, pass their validation checks (including real-text GPUI tests, counter assertions, randomized trace parity,
`python3 -B scripts/spec-for check`, `scripts/check-test-sleeps.py`, and `scripts/check-gui-goldens.py` if any rendered
golden scene changes), pass their `opus` `high` review gate, pass step 8 and step 11 spec-compliance reviews (and step
11 user-facing text review if any user-visible in-app wording changed), remove the TODO entry in the final PR, and
satisfy the latest `## Decisions` entry if any. Delivering the report (with optimized-build median/p95 timings, CPU,
peak memory, phase counts, active-accessibility measurements, continuous two-table scroll comparisons, any remaining
bottlenecks, and the reassessment of `efforts/direct-agent-experience.md`) is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

All five rule updates below follow directly from the verbatim TODO entry, the maintainer's 2026-12-24 brief in
`efforts/direct-agent-experience.md#render-only-the-rows-in-reach`, and existing approved detail text (`R-PW8TS`); none
required separate maintainer confirmation on the planning questions page. Execution runs the spec-compliance review per
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and follows `.agents/spec-compliance-review.md`,
"Repeating a review". Any rule change not listed below that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" — in particular any weakening of `R-PW8TS`'s offscreen assistive-technology reading promise —
is a block (step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment,
or unaffected runtime checks.

### Must honor

- `R-PW8TS` (`CONTRACT/direct-agents.md`): Keep every table value readable in reading order with its column title for
  assistive technology even outside the view (`!window.is_a11y_active()` gate every frame; retain full active rendering
  unless shared-metadata lightweight offscreen rows prove exact parity), with one header, aligned columns, per-table
  horizontal pan, pinning/push-off/quarter-height cutoff/masking, and vertical scroll identical to prose.
- `R-Z6HX9` (`CONTRACT/direct-agents.md`): Preserve Markdown styling, escaping, full-path/target disclosure to assistive
  technology even when closed, link-after-toggle/pan/reflow pointer-motion holds, and complete offscreen-cell /
  unmounted-row copy spelling without hidden destinations.
- `R-3WY57` (`CONTRACT/direct-agents.md`): Preserve reply ages, exact local hover times, live/frozen turn/tool/approval
  durations, clock-digit rollover invalidation via the co-located `next_change` helpers, shared clock subscriptions even
  when timed rows are unmounted, and on-demand assistive-technology access without live tick announcements.
- `R-P2FZ3`, `R-0STE1`, `R-MQKCY`, `R-N40W8`, `R-YC4WY`, `R-ATSYP`, `R-QHC43`, `R-TVR0D`, `R-Q52B9`, `R-VVYHG`,
  `R-0HQSX`, `R-X7A0R`, `R-GB343` (`CONTRACT/direct-agents.md`): Preserve transcript appearance, 4 Hz pulse cadence,
  startup/ended status, recording folds, ask bar, forms, prompt queue, slash menu, escaping, text-size stepping, bounded
  retention, experimental marks, and shell tabs; never virtualize editor, new-lines pill, question/approval docks,
  queued prompts, or voice controls.
- `R-R6TZG`, `R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-ZQ9X6`, `R-RBT5F`, `R-S0XCJ`, `R-Y35VV`, `R-1AA63`, `R-GF2M4`,
  `R-2J825` (`CONTRACT/keyboard-focus.md`): Keep all consent, warning, notice, and status text available to assistive
  technology (including offscreen prose rows on late activation), keep every scrollable region keyboard-reachable,
  anchor focus to logical identity (never reused indices), and never steal focus on refresh/pulse.
- `R-67S0N`, `R-99F5K`, `R-XJGTX`, `R-CZFGC`, `R-A70GF`, `R-48NJ4`, `R-MVNCQ`, `R-P8XKC`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-07RYQ` (`CONTRACT/security.md`), `R-F53V8`, `R-HDDB6`,
  `R-M5XPE`, `R-FAJVX` (`CONTRACT/file-links.md`), `R-PKRA3`, `R-B0G0D`, `R-S87Y5`, `R-KYSGE`, `R-AXZPT`
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), `R-8CCXS` (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`),
  `R-G9KB0`, `R-QH32R` (`CONTRACT/helm-connection.md`): Preserve host-text escaping, clipped painted link probes, hover
  disclosures, cover/refusal/tunnel checks, hover/focus help refresh, and never trigger a file check merely because a
  row entered overscan.
- `R-W4Y0S`, `R-40VYY`, `R-7Q1B1`, `R-NZ6AQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-4XB1H`,
  `R-7XZJY`, `R-8GH0R`, `R-J71VR` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), `R-2ZY9Q`, `R-PQ114`, `R-KNSJK`,
  `R-Q56DY`, `R-N004A`, `R-4QMTF`, `R-8AQQD`, `R-BHA03`, `R-3K9DF`, `R-7KPFS`, `R-NJES0`, `R-0X2W3`, `R-KB6F9`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Preserve manual folds across updates/reattach, exact forward
  Tab order with mounted table shells/controls inside `focus::scroll_region`, per-step drawn-focus invariant, split-axis
  table scroll stops, and logical-range selection and `Copy table` across unmounted rows via
  `components::write_clipboard`.
- `R-KDK16`, `R-SQRTQ` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): Never use GPUI view `.cached()` replay
  (`src/cache.rs`).
- `R-6JJR1`, `R-43P5B`, `R-S3PJN`, `R-SCPF4`, `R-Y3VKS`, `R-YHQG8`, `R-XNP4W`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): No private timers; hold one shared `ticker::Clock` handle per
  view, keep the shared 4 Hz pulse, read local time zone once per draw, and keep `components/mod.rs` `elapsed_clock` and
  `session_list/age.rs` `relative` formatting output unchanged when adding `next_change` helpers.
- `R-RQX27`, `R-5BHQ2`, `R-6A4K7`, `R-44AXK`, `R-A9CWW`, `R-VE9DD`, `R-5P4TJ`, `R-SAMRN`, `R-VZ0AB`, `R-T5EXY`,
  `R-T7BJX` (`crates/gui/farhelm-gui/INTERNALS.md`): Use `#[cfg(test)]` observation counters (matching
  `render_count.rs`) and injected runtime policy fields with `#[cfg(test)]` setters for behavioral test controls (zero
  `cfg(test)` behavior branches in `render`); keep definite height chain for the single vertical scroller; never call
  `cx.notify()` during prepaint; use real text system for layout tests and optimized (`--release`) builds for timings;
  keep stable domain element IDs.
- `R-48XTJ`, `R-K9N6P`, `R-WT3JB`, `R-7NVTN`, `R-QDBET`, `R-5HAG9`, `R-WT484`, `R-8YPZK` (`INTERNALS.md`), `R-N5DRS`,
  `R-47XMQ`, `R-WKWRY` (`crates/INTERNALS.md`), `R-4K6V3`, `R-8MRC4`, `R-G645K` (`crates/gui/INTERNALS.md`), `R-B9WN9`,
  `R-KJ5VF` (`CONTRACT/global.md`), `R-12NBF`, `R-0WZT4` (`SHARED/test-automation-bridge.md`): Harness-agnostic pure
  Rust implementation, retire shadow-mode full-walk comparisons from ordinary production frames once omission ships, add
  no startup sweeps/locks, keep GPUI/Kit pinned, obey GUI clippy bans, and never ship or weaken the `agent` cargo
  feature guard.

### Must change

All edits below follow directly from the settled 2026-12-24 brief or tighten a summary to match its already-approved
detail (none required separate confirmation on the planning questions page), and each lands in the PR whose code changes
the behavior:

1. **`R-9AFFA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, updated incrementally in PR 2, PR 3, PR 4, and
   conditional PR 5; plus `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):
   - **Current text (summary excerpt):** "Rebuild rows on generation bumps, reusing unchanged index entries. A
     work-group header is the same row only while everything it says is the same. Clock ticks leave generation, row
     identity and selection alone (detail). Recompute geometry separately from content. Panning redraws without
     rebuilding row content."
   - **Planned new text:** Keep `RowCache` as the complete logical document and update Summary and Detail per PR
     (keeping the `!window.is_a11y_active()` and default `window.driver_enabled()` offscreen-rendering gate explicit in
     the Summary line itself in PR 3/PR 4):
     - _PR 2:_ Persistent vertical geometry index separate from mounted elements (exact fractional extents, no retained
       `LayoutId`s, per-occurrence retirement on trim/replacement/snapshot/clear/teardown, and a per-document
       clock-transition index preserving `Cadence::Ages`/`Seconds` without full-row walks on stable generations).
     - _PR 3:_ Viewport + bounded overscan omission for table body spans when `!window.is_a11y_active()` (full active
       rendering when `is_a11y_active()` unless shared-metadata lightweight offscreen rows pass exact parity; full
       inspection when `window.driver_enabled()` unless overridden via injected test policy; same-frame jump coverage
       via pre-layout prediction / safe full-traversal fallback or late prepaint realization if triggered).
     - _PR 4:_ Extend viewport + bounded overscan omission to prose runs under the same gate.
     - _Conditional PR 5:_ Incremental sealed-reply fragment reuse reparsing from the earliest affected boundary with
       full-rebuild fallback on ambiguous edits, trim, loss, or snapshots.
2. **`R-NFHM0`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 2 + `enforced_by` in PR 3/PR 4; plus
   `HISTORY.md`):
   - **Current text (detail excerpt):**
     `"The pointer is mapped to a link by the row's drawn text itself (TextProbe: the GPUI text layout of the last painted frame)... A hover is the row, the link's number in the row and what it does; a redraw in which the row does not hold that link at that number ends it"`
     and
     `"So does the set choosing a shell tab, which also withdraws the row probes until the next draw, so a press dispatched to the old frame starts nothing."`
   - **Planned new text:** Document sparse mounted-row `TextProbe` storage keyed by `logical_row` (omitting probes on
     unmounted and linkless rows/cells), hover/hold/press validation by `logical_row` + `RowIdentity` + link index +
     target, explicit drawn-state withdrawal across all row and table handlers when a shell tab hides the transcript,
     and no host file check triggered solely because a row entered overscan.
3. **`R-Q76YA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 3 and PR 4; plus `HISTORY.md`):
   - **Current text (detail excerpt):** "Keep the last layout's row positions per item in `SinceDraw`, tracking the
     outer and the inner group heading separately from the member's own rows."
   - **Planned new text:** Document that `SinceDraw` continues tracking per-item logical row indices while `follow_tail`
     and anchor correction read row pixel positions (including unmounted rows and the leading bottom-alignment gap) from
     the persistent vertical geometry index instead of `RowPlaces`, preserving every existing following, anchor,
     pinned-heading delta, inspection, trim, and pill-counting invariant; add parity tests to `enforced_by`.
4. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 3; plus
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):
   - **Current text (detail excerpt):** "Why four: each step redraws the whole pane, whose transcript is not
     virtualized. Ten a second took another tenth of a CPU core even over a short transcript, and four took nothing
     measurable beyond the redraws of the sidebar's pulse."
   - **Planned new text (detail):** "Why four: four steps a second shares the sidebar's running-pulse cadence without
     adding extra pane redraws (and still bounds full-pane redraws when active assistive technology or a full-traversal
     fallback mounts every row)." Record the 2026-12-22 pre-virtualization measurement note in
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.
5. **`R-PW8TS`** (`CONTRACT/direct-agents.md`, PR 3):
   - **Current text (summary sentence):** "Keep one accessible and selectable header, with values in reading order and
     column context."
   - **Planned new text (summary sentence):** "Keep one accessible and selectable header, with values in reading order
     and column context even outside the view." (Tightens the summary to match its already-approved detail
     `"also while it is outside the view"`, with zero change to the product guarantee; append table offscreen-a11y test
     citations to `enforced_by` where helpful. Never weaken offscreen reading.)

### Planning concern checklist answers

- **Root `INTERNALS.md` triggers:** `R-3BX7G` no, `R-6D400` no, `R-RDJKN` no, `R-ZM4W8` no, `R-QMPWJ` no, `R-C5698` no
  (ephemeral in-memory desktop GUI geometry indexing, viewport windowing, and local layout cache only).
- **Path-independent concerns:** older/newer component wire/schema/defaults: **no**; restart survival or running session
  after update: **no**; installer/updater/Mac bundle/release site: **no**; CLI surface or agent terminal: **no**;
  outbound connection, credential flow, trust decision, or destructive action: **no** (opened `CONTRACT/file-links.md`,
  `direct_agent/INTERNALS.md` `R-NFHM0`, and `SHARED/test-automation-bridge.md` to confirm zero host file checks on
  overscan entry and full preservation of the `agent` cargo feature guard); per-harness or per-provider branch outside
  `AGENTS.md`, "Code rules": **no** (`R-48XTJ`).

## Release note

No release note needed.
