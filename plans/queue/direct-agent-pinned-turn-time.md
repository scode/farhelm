# Move total turn time next to the pinned working indicator

## Dependencies

Runs `(after direct-agent-compact-work-groups.md)`. Both plans modify
`crates/gui/farhelm-gui/src/direct_agent/{transcript.rs, view.rs, tests.rs}`,
`crates/gui/farhelm-gui/src/goldens/direct_agent.rs`, and rules `R-P2FZ3`, `R-3WY57`, and `R-F20D9`; this plan must
preserve the settled work-group behavior and spec wording landed by `direct-agent-compact-work-groups.md`.

## Goal

Move total turn elapsed time directly beside the pinned `Working` indicator (and labeled `turn` beside
`Waiting for your answer` during an open-turn permission wait) and show the selected unfinished tool call's elapsed time
beside its title after five seconds (`>= 6,000 ms`), following
`efforts/direct-agent-experience.md#elapsed-time-beside-the-spinner` as a desktop-only change in
`crates/gui/farhelm-gui/src/direct_agent/`.

This timing presentation consumes only protocol-neutral retained start timestamps (`TurnStarted.started_at_ms`,
`ActiveTurn.started_at_ms`, `ToolCallStarted.started_at_ms`) and omits missing or zero starts cleanly, so it applies
unchanged to future Codex app-server and Claude Agent SDK direct-agent streams
(`efforts/direct-agent-experience.md#constraints-for-every-plan`, `R-48XTJ`, `R-K9N6P`).

### Acceptance criteria

1. **Exact pinned activity-line frames (single fixed-height line above the editor, left-aligned, no right-edge duplicate
   clock)**:
   - `⠋ Sending` (no clock)
   - `⠙ Working (0s)`
   - `⠹ Working (12s) · Thinking`
   - `⠸ Working (1m 5s) · run cargo test`
   - `⠼ Working (1m 6s) · run cargo test (6s)` (tool elapsed suffix shown at `>= 6,000 ms`, omitted at `<= 5,999 ms`)
   - `⠴ Working (1m 38s) · run cargo test (38s) (+2 more) · plan 3/7`
   - `◆ Waiting for your answer · turn 1m 42s · plan 3/7` (omit `· turn ...` when turn total is unknown; a between-turn
     permission wait has no turn total and keeps only its ask-bar wait)
   - `⠦ Working (2m 5s) · run cargo test (1m 5s) · plan 3/7`
   - `● Ready`
   - When total turn time is unavailable on an open turn, omit the parenthesized total (`Working`, `Working · Thinking`,
     `Working · run … (6s)` — never put an unlabeled tool duration in the turn total's slot).
   - Preserve exact phase precedence (`Connecting…`, `Ended`, `Setup failed`, `Agent connection lost`, `Not connected`,
     `Starting…`, `Sending`, `Ready`), dot pulse (`4 Hz`), reduced-motion static `●`, and inactive-window stillness.
     Remove both live times when the turn ends or the stream stops.
2. **Local pinned-line duration formatter**:
   - Floored whole seconds, unpadded unit letters, single spaces, lower units kept, no wrapping: `0s`, `59s`, `1m 0s`,
     `1m 5s`, `1h 0m 0s`, `1h 0m 5s`, `1h 2m 3s`, `25h 0m 0s`.
   - Keep this formatter strictly private to `direct_agent/view.rs` for the pinned activity line. Leave settled
     work-group headers (`direct-agent-compact-work-groups`), tool drawers, reply ages, ask-bar waits, voice clocks, and
     abnormal stop rows unchanged.
   - Add no new hover, breakdown, inference-time estimate, or counter.
3. **Selected unfinished tool call elapsed time (`> 5s`)**:
   - Reuse `Transcript::operation` unchanged for selecting the current unfinished tool call; add only
     `ToolCall::started_at_ms(&self) -> Option<u64>`.
   - Measure from the selected unfinished call's first observed start (survives repeated starts and title/body updates;
     switches immediately when a newer report selects another call even with an identical title; never clamps a carried
     call older than the current turn or sums parallel calls; omits calls first seen complete or cleared by
     `OutputLost`/`TurnUncertain`/gap; a fresh update after loss restores the title without a start, while a new dated
     call after loss shows its own age when the drawer can).
   - Never time `Thinking`, `Working`, `Sending`, silence, or output chunks.
4. **Shared duration calculation and single seconds ticker**:
   - Share `elapsed_duration` / `running_duration` helpers with `elapsed` and `running_for`, reading one frame's
     `drawn_at` and checking `self.is_live()` (omitting missing/zero starts and invalid viewer clocks, saturating future
     starts at `0s` — which stays below `> 5s` for tool suffixes — and never inventing attach-time starts on replay).
   - Keep the existing single shared `Cadence::Seconds` (`every_second`) subscription active whenever
     `activity.turn_duration.is_some() || activity.tool_duration.is_some() || wait.is_some()` — including when a live
     selected unfinished tool call has a valid non-zero dated start (`running_duration(ms).is_some()`) before crossing
     five seconds, when the turn is uncertain and the work group or drawer is closed, and under reduced motion — without
     adding a second timer, bumping transcript generation, laying out hidden output, moving scroll, or incrementing
     unread rows. A `started_at_ms == Some(0)` or invalid viewer clock must **not** hold `Cadence::Seconds`.
5. **Narrow-width fit and variant stability down to 320 px**:
   - Reserve status, total, `(+N more)`, `plan n/m`, and a readable action prefix; ellipsize long tool titles within
     their slot.
   - Measure actual rendered text (including spaces, separators, weights, glyphs, and hour transitions) via existing
     `terminal_width` (`direct_agent/view.rs`) inside `activity_line`'s prepaint rather than cell-count heuristics or
     generalizing `folded_title`.
   - Staged fallback before reducing font size:
     1. Full format (`⠹ Working (1m 5s) · run … (6s) (+2 more) · plan 3/7` /
        `◆ Waiting for your answer · turn 1m 42s · plan 3/7`).
     2. Shortened status: when `turn_duration.is_some()`, drop `Working ` (`⠹ (1m 5s) · run … (6s)` /
        `⠹ (1m 5s) · Thinking`), or shorten waiting to `◆ Waiting · turn 1m 42s` (keeping full accessible wording).
        **When `turn_duration.is_none()`, skip dropping `Working`** so Stage 2 never draws a stray separator
        (`⠹ · run …`) or places `(6s)` in the turn total's slot.
     3. Omit the optional current-tool elapsed suffix `(6s)`.
     4. Existing bounded whole-point font-size reduction down to `TextSize::MIN`.
   - Budget the widest digits within the current unit tier (`59s`, `59m 59s`, and dynamically sized
     `format!("{}h 59m 59s", "9".repeat(hours_digits))` for `1..=9h`, `10..=99h`, `100h+`, taking `actual.max(budget)`)
     when choosing the layout variant so ticking seconds do not oscillate variants and multi-day totals (`100h+`) never
     clip, while rendering the actual unpadded text.
6. **Accessibility and escaping**:
   - Escape host tool titles via `HostSentence` (`R-67S0N`), separate from app text.
   - Keep parent `ACTIVITY_LINE_ID` accessible name stable (`Turn {n} · {action}{more}{plan}`, preserving
     `turn: Option<u64>` for the `Turn {n}` prefix and open-turn `plan_progress()` gate, keeping full status wording
     even under visual shortening, and excluding the glyph and ticking clocks).
   - Give each visible pinned time its own on-demand `Role::Label` node (`direct-agent-turn-time` ->
     `"Turn elapsed {time}"`, `direct-agent-tool-time` -> `"Current tool elapsed {time}"`), keeping ticks out of live
     announcements and never disturbing editor focus, selection, or approval guards.
7. **Specs, tests, visual verification, and goldens**:
   - Reconcile `R-P2FZ3`, `R-3WY57`, `R-F20D9`, and `spec-lore/` history (preserving
     `direct-agent-compact-work-groups.md`'s settled work-group text).
   - Cover every check in `efforts/direct-agent-experience.md#acceptance-checks` with deterministic controlled-clock
     GPUI tests (including real-text-system layout checks at 1020 px and 320 px, normal and `TextSize::MAX`).
   - Compare before/after rendered desktop panes at 1020 px and 320 px (normal and maximum text sizes), update affected
     GUI goldens (`crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update` and
     `scripts/gui-goldens.py publish`), and add one permanent golden scene covering the `> 5s` tool elapsed suffix if
     `direct-agent-compact-work-groups.md`'s scenes do not already show an unfinished tool older than five seconds.
   - Remove the covered TODO entry in `TODO.md`.
8. **Effort handling**: This is an ordinary code plan linked to `efforts/direct-agent-experience.md`. Leave
   `efforts/direct-agent-experience.md` untouched for plan review — do not edit `Status:`, direction, existing
   decisions, `## Review of direct-agent-pinned-turn-time`, or pre-file new effort TODOs. In the delivery report,
   reassess the effort, summarize what was learned (including visual comparisons), and recommend how much to take on
   next (or stopping).

### Out of scope

- Protocol, supervisor, helm, adapter, checkpoint, or durable history changes.
- Changing transcript work-group header durations, tool-drawer durations, reply ages, ask-bar waits, or voice clocks.
- Adding hovers, breakdowns, inference-time estimates, or redraw-CPU refactors.
- Editing `plans/`, `efforts/direct-agent-experience.md`, or `website/src/content/docs/`.

## Decisions already made

Settled by the maintainer in `efforts/direct-agent-experience.md#elapsed-time-beside-the-spinner` and on the planning
questions page (2026-12-23):

- **Exact pinned format and `> 5s` tool suffix**: Unpadded whole-second unit letters (`0s`, `1m 5s`, `1h 0m 5s`,
  `25h 0m 0s`) strictly local to the pinned activity line; optional tool elapsed suffix at `>= 6,000 ms`; no right-edge
  duplicate clock; no breakdown or hover.
- **Permanent golden scene for `> 5s` tool elapsed suffix**: Update affected existing goldens, and add one permanent
  golden scene covering the `> 5s` tool suffix if `direct-agent-compact-work-groups.md` does not already include an
  unfinished tool older than five seconds.
- **Per-PR review gate**: A single fresh-context reviewer on `opus` at `high` effort with the general review charter.
- **No-workhorse mode**: Execute at the session's own model and effort; no galaxy-brain delegation.

## Requirement sources and implementation outline

### Requirement sources

- **User request (verbatim TODO entry)**:
  > **Move total turn time next to the pinned working indicator.** Show `Working (1m 5s)` in the Farhelm interface. Add
  > the current tool's elapsed time beside its title after five seconds. No breakdown or new hover. Follow the
  > [timing plan](efforts/direct-agent-experience.md#elapsed-time-beside-the-spinner). Effort:
  > `efforts/direct-agent-experience.md`.
- **Effort brief**: `efforts/direct-agent-experience.md#elapsed-time-beside-the-spinner` and
  `#constraints-for-every-plan`.
- **Maintainer decisions**: Recorded in "Decisions already made".
- **Binding repository constraints**: `AGENTS.md`, `plans/AGENTS.md`, `plans/.agents/executing.md`, `efforts/AGENTS.md`,
  `.agents/spec-compliance-review.md`, `CONTRACT/direct-agents.md`,
  `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT.md, INTERNALS.md}`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md`, and `crates/gui/farhelm-gui/INTERNALS.md`.
- **Planner-proposed implementation choices** (refined by scope review):
  - Store one unfiltered `tool_duration: Option<Duration>` on `ActivityLine` (no separate `has_live_tool_start: bool`),
    gating `Cadence::Seconds` on `tool_duration.is_some()` and filtering `.filter(|d| d.as_secs() > 5)` once in
    `activity_line`, while keeping `turn: Option<u64>` alongside `turn_duration: Option<Duration>`.
  - Reuse `terminal_width` in `activity_line` rather than generalizing `folded_title` (whose link-range/cut-stat
    contract is distinct).
  - Keep `pinned_elapsed` private to `view.rs` rather than generalizing across `components::elapsed_clock` and
    `direct-agent-compact-work-groups`'s compact duration formatter (three distinct contracts).
  - Compute hour-tier width budgets dynamically (`"9".repeat(hours_digits)`) for `100h+` runs, and skip Stage 2
    `Working` shortening whenever `turn_duration.is_none()`.

### Existing mechanisms reused

- `Transcript::operation` (`direct_agent/transcript.rs`), unchanged.
- `elapsed` / `running_for` duration math, `terminal_width`, `HostSentence`, and the single shared `ticker::Clock`
  (`Cadence::Seconds` / `every_second`) in `direct_agent/view.rs`.
- Existing GPUI controlled-clock test harness and golden infrastructure (`direct_agent/tests.rs`,
  `goldens/direct_agent.rs`, `scripts/check-gui-goldens.py`, `scripts/gui-goldens.py`).

### Planned stack (1 PR)

**PR 1 (`plan/direct-agent-pinned-turn-time/01-pinned-turn-time`)** —
`feat: show turn and long-running tool time beside pinned Working indicator`

1. **`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`**:
   - Add `pub(super) fn started_at_ms(&self) -> Option<u64> { self.started_at_ms }` on `ToolCall`. Leave
     `Transcript::operation` unchanged.
2. **`crates/gui/farhelm-gui/src/direct_agent/view.rs`**:
   - Extract `elapsed_duration(started_at_ms: u64, now: SystemTime) -> Option<Duration>` and
     `running_duration(&self, started_at_ms: u64) -> Option<Duration>`, keeping `elapsed` and `running_for` built on top
     of them.
   - Add private `pinned_elapsed(Duration) -> String` and `pinned_budget_sample(Duration) -> String` (dynamic hour digit
     count for `>= 1h`).
   - Refactor `ActivityLine`, `activity_state`, and `activity_line`:
     - Carry `turn: Option<u64>`, `turn_duration: Option<Duration>`, optional action (`HostSentence`), unfiltered
       `tool_duration: Option<Duration>`, `more`, and `plan`.
     - Remove the right-edge `flex_1()` clock; render left-aligned status + total + separator + action + optional
       `(tool)` (only when `tool_duration.is_some_and(|d| d.as_secs() > 5)`) + `(+N more)` + `· plan n/m` in one
       fixed-height line.
     - Implement the 4-stage narrow-width layout selector using `terminal_width` and `actual.max(budget)` budgeting,
       skipping Stage 2 `Working` elision when `turn_duration.is_none()`.
     - Emit separate on-demand `Role::Label` children (`direct-agent-turn-time` -> `"Turn elapsed {time}"`,
       `direct-agent-tool-time` -> `"Current tool elapsed {time}"`) while keeping `ACTIVITY_LINE_ID`'s accessible name
       stable with full status wording.
   - Update `cadence` in `render` so
     `activity.turn_duration.is_some() || activity.tool_duration.is_some() || wait.is_some()` selects
     `Cadence::Seconds`.
3. **`crates/gui/farhelm-gui/src/direct_agent/tests.rs` and `crates/gui/farhelm-gui/src/goldens/direct_agent.rs`**:
   - Update existing pinned-clock tests (`the_activity_line_reserves_room_for_the_count_clock_and_plan`,
     `elapsed_work_and_reply_age_are_readable_without_announcing_ticks`,
     `the_startup_state_and_catch_up_line_reach_assistive_technology`,
     `a_prompt_sent_mid_turn_hands_over_without_standing_still`,
     `an_inactive_surface_switches_between_one_clock_and_none`).
   - Add deterministic controlled-clock tests covering every frame in Acceptance Criterion 1, 5,999 ms vs. 6,000 ms,
     unit transitions (`0s`, `59s`, `1m 0s`, `1m 5s`, `1h 0m 0s`, `25h 0m 0s`, `100h+`), future/zero/missing starts
     (proving `Some(0)` / unusable clock does not hold `Cadence::Seconds` while valid non-zero start before 6,000 ms
     does even under reduced motion and closed group/drawer), parallel same-title calls, carried call older than turn,
     `OutputLost`/`TurnUncertain`/gap/update/new call, reattach, hidden/parked/Restart/terminal states, unknown-total
     narrow 320 px Stage 2 guard, and real-text-system 1020 px and 320 px normal/`TextSize::MAX` layout checks.
   - Update affected golden scenes (adding one scene with an unfinished tool `> 5s` if
     `direct-agent-compact-work-groups` does not already cover one), inspect rendered PNGs at 1020 px and 320 px
     normal/max zoom, and publish updated `crates/gui/farhelm-gui/tests/goldens.txt`.
4. **Specs, history, changelog, and TODO**:
   - Apply every edit in `## Spec compliance` (`### Must change`) while preserving
     `direct-agent-compact-work-groups.md`'s settled work-group text. Run `python3 -B scripts/spec-for check`.
   - Amend any unreleased timing/turn-status changelog fragment or add a `changed` fragment per `AGENTS.md`, "Changelog
     fragments", and validate with `python3 releasing/check-changelog.py format`.
   - Remove the covered TODO entry from `TODO.md`.

### Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding new `Transcript` events, wire or
supervisor changes, a second timer, or generalizing `folded_title`), or before a second corrective review round on the
same component, run a fresh-context review at the executing session's own model and effort with this charter:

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

Supply the request, decisions, outline, current diff, and proposed departure. A close reuse-versus-duplication call
within agreed scope is a routine fork: decide it after reassessment and log it as `DECISION`. Any same-model sub-agent
gets bounded units within the outline.

## Execution rules

### Checkout check

Run inside the nearest Git worktree or jj workspace containing the executing session's working directory (`.git` file or
directory; never fall back to an enclosing checkout). Before opening or writing any log or file, confirm a remote points
at GitHub repository `scode/farhelm`. If not, stop immediately without writing anything and tell the user to run from a
checkout of `scode/farhelm`. Every project file path in this goal is relative to the executing checkout's root.

### Resume protocol

Right after confirming the checkout, resolve the plan's working log path via
`cargo xtask records path plan/direct-agent-pinned-turn-time` (`plans/.agents/outside-files.md`, "Files outside the
repository"; `log.md` in that directory is the working log — never create a log file beside the checkout) and invoke
`agent-resumeable` with that resolved `log.md` path. If `log.md` or open `plan/direct-agent-pinned-turn-time/*` PRs
exist, perform the resume check in `plans/.agents/executing.md`, step 7; otherwise treat this as a fresh start.

### Execution mode (no-workhorse)

Run in no-workhorse mode:

- Never send any unit of your own decomposition to a weaker model or lower effort than your own.
- Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, treat this goal as the maintainer's express instruction to stop it.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads,
  spec-compliance review, and final holistic user-facing text review), plus the per-PR review gate and scope
  reassessment review, are explicitly exempt from any delegation ban and never routed through galaxy-brain.
- Same-model, same-effort sub-agents are allowed at your judgment (using separate worktrees or jj workspaces if
  concurrent writers might conflict; you own `jjstack` and every PR). Launch foreign models through
  `scode-harness-shellout`.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's `scripts/watchdog`
script (resolved via `realpath` at run time):

- **Status file**: `farhelm-plan-direct-agent-pinned-turn-time-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files" — never inside the plan record directory).
- **Watched paths (`--path`)**: executing checkout root, `$HOME`, `/tmp`, parent directory holding the status file,
  executing session's scratch directory, and any worktree/build directory on another filesystem. Interval: 60 seconds,
  default alert levels.
- Follow `scode-build-goal`, "Resource watchdog" for harness wiring (Claude Code Monitor / Codex wake-on-exit /
  fallback), session verification (`--interval 5`, `--synthetic-alert`, pid kill, `--stall-after 2`), alert response,
  and lifecycle cleanup.

### Stack, PR discipline, and conventions

- Set up the base per `plans/.agents/executing.md`, step 6 (from `main@origin`, or rebasing existing
  `plan/direct-agent-pinned-turn-time/*` PRs on resume; never rebase onto `main@origin` mid-stack or before delivery).
- Use `jjstack` with bookmark `plan/direct-agent-pinned-turn-time/01-pinned-turn-time`. Keep PRs as drafts; never mark
  ready or merge. Restructure in place rather than stacking fixups.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "The live install is
  off-limits"; `.agents/test-evidence.md`, `.agents/test-authoring.md`, and `.agents/validation.md` (targeted
  `farhelm-gui` `direct_agent` tests, golden check/publish, `check-test-sleeps.py`, clippy/fmt, `spec-for check`,
  `check-changelog.py format` — never mechanically run the full battery); `plans/AGENTS.md`, "Editing rules" and
  "Trivial fixes go in the work, not the report"; and `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Per-PR review gate

Before finishing PR 1 (and before launching its spec-compliance review, per `plans/.agents/executing.md`, step 8), run a
fresh-context code review with this explicit demand:

- **Model & effort**: `opus` at `high` effort (single fresh-context agent, natively if available or via
  `scode-harness-shellout`; never substitute another model or run a swarm).
- **Prompt inputs**: executing checkout root, commit range/bookmark, private findings file in scratch directory,
  verbatim `.agents/test-authoring.md`, and the complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
  > first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.
- Address all findings before running the spec-compliance review.

### Decision logging and unattended fallback

Log consequential implementation decisions in the plan log with a `DECISION` label and alternatives considered.

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question-tool prompts, no optional next-step offers, and no turn waiting
for confirmation. Decide routine implementation forks within agreed scope and log them as `DECISION`. Fold small,
obvious, unambiguous fixes into the PR instead of leaving them as report leftovers. Block per
`plans/.agents/executing.md`, step 10, on any material scope expansion, weakened guarantee, omitted required behavior,
or unlisted maintainer-gated rule change. Put things to know, effort reassessment, and optional follow-ups in the
delivery report as statements.

### Done criterion

The goal is achieved when the linear stack (1 draft PR, open and not merged) implements all acceptance criteria, updates
and publishes affected goldens, removes the covered TODO entry, leaves `efforts/direct-agent-experience.md` untouched,
passes its `opus` `high` review gate, passes targeted validation checks, passes the combined step-8/step-11
spec-compliance review and final holistic user-facing text review (`.agents/user-facing-text-review.md`), and satisfies
the latest `## Decisions` entry if any. Delivering the report is the executor's closing step, not part of the goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Execution-time spec-compliance reviews run per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for
this 1-PR plan, one spec review commissioned for both scopes satisfies both steps), with follow-up handling governed by
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed in `### Must change` below that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-K9N6P`, `R-48XTJ` (`INTERNALS.md`): Consume only protocol-neutral retained start timestamps from
  `DirectAgentOutput` with no per-harness branching, no inferred progress/inference-time estimates, and no new hovers or
  breakdowns.
- `R-WKWRY` (`crates/INTERNALS.md`), `R-8MRC4`, `R-4K6V3`, `R-G645K`, `R-6ZC3N` (`crates/gui/INTERNALS.md`): Clippy
  clean, no threads/sleeps/system clock reads/detached tasks/`unwrap`/`expect`/new lint allows.
- `R-RQX27`, `R-VE9DD`, `R-SAMRN`, `R-44AXK`, `R-A9CWW`, `R-PWNQC`, `R-HSMRA`, `R-ARD2Y`, `R-9CBSD`
  (`crates/gui/farhelm-gui/INTERNALS.md`): No `cfg(test)` render-path branching; real-text-system layout checks at 1020
  px and 320 px (normal and max zoom); stable semantic IDs (`direct-agent-turn-time`, `direct-agent-tool-time`);
  deterministic executor clocks.
- `R-0STE1`, `R-0HQSX`, `R-VVYHG` (`CONTRACT/direct-agents.md`): Preserve exact activity-line phase precedence, Restart
  resets, `OutputLost`/`TurnUncertain`/gap handling, and removal of both live times when the turn ends or stream stops.
- `R-TVR0D`, `R-67S0N`, `R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-N9C6S` (`CONTRACT/direct-agents.md`,
  `direct_agent/CONTRACT.md`, `CONTRACT/security.md`, `components/CONTRACT.md`): Render host tool titles through
  `HostSentence` separate from app text, and keep ticking clocks and the glyph out of `ACTIVITY_LINE_ID`'s accessible
  name.
- `R-N40W8`, `R-K1HWE` (`CONTRACT/direct-agents.md`, `direct_agent/INTERNALS.md`): Keep pending permission requests
  first on the activity line (between-turn waits omit turn total), hide tool action/suffix while waiting, and ensure
  ticks never disturb editor focus, highlighted answers, or the 400 ms guard.
- `R-Q52B9`, `R-XJGTX`, `R-WNZFC` (`CONTRACT/direct-agents.md`, `direct_agent/CONTRACT.md`, `terminal/CONTRACT.md`):
  Follow shared terminal text size and step font-size fallback in whole points down to `TextSize::MIN`.
- `R-6JJR1`, `R-43P5B`, `R-S3PJN`, `R-SCPF4`, `R-7SK9F`, `R-Y3VKS`, `R-J6PT4` (`components/CONTRACT.md`): Hold at most
  one `ticker::Clock` handle per view, read `drawn_at` once per frame, and leave `local_time` reply-age formatting
  unchanged.
- `R-4WW0S`, `R-YHQG8`, `R-XNP4W` (`CONTRACT/session-status-row.md`, `components/CONTRACT.md`): Keep 4 Hz shared dot
  pulse, static `●` under reduced motion, and stillness in inactive/inert windows while the one-second clock continues.
- `R-R6TZG`, `R-A373P` (`CONTRACT/keyboard-focus.md`, `CONTRACT/desktop-chrome-and-ui.md`): Expose both visible pinned
  times on demand via `Role::Label` without live announcements, preserve full status wording in parent accessible name,
  and fit down to 320 px (720×560 minimum window).
- `R-9AFFA`, `R-Q76YA`, `R-W4Y0S`, `R-NZ6AQ`, `R-7Q1B1` (`direct_agent/INTERNALS.md`): Ticks never bump transcript
  generation, change row identity, lay out hidden output, clear selection, move scroll, increment unread rows, alter
  folds, or add tab stops.
- `R-MG4R6`, `R-5B6V2`, `R-6A50T` (`farhelm-proto/src/direct_agent/CONTRACT.md`), `R-ATSYP`, `R-MQKCY`, `R-Z6HX9`,
  `R-PW8TS` (`CONTRACT/direct-agents.md`), `R-EF4P7` (`CONTRACT/voice-dictation.md`): No wire, checkpoint, supervisor,
  helm, voice-clock, reply-age, tool-drawer, or settled work-group duration changes.

### Must change

All edits below land in PR 1 (preserving `direct-agent-compact-work-groups.md`'s settled work-group clauses) and follow
directly from the verbatim TODO and maintainer-settled
`efforts/direct-agent-experience.md#elapsed-time-beside-the-spinner` (no maintainer-gated rule changes):

1. **`R-P2FZ3`** (`CONTRACT/direct-agents.md`) — **follows directly from settled behavior**:
   - **Current**: Summary says "and one activity line pinned above the prompt editor with the agent's state or current
     operation, plan progress (`plan n/m`) and elapsed time." Detail puts tool action or `Thinking` alone without
     `Working (<time>) · `, and shows no tool elapsed suffix or `· turn <time>` while waiting.
   - **Planned new text**: Summary says "and one activity line pinned above the prompt editor showing the agent's state
     with the open turn's elapsed time beside it (labeled `turn` while waiting), the current operation, the selected
     unfinished tool call's elapsed time beside its title after five seconds, and plan progress (`plan n/m`)." Detail
     specifies `Working (<time>)` / `Working (<time>) · <action>` / `Working (<time>) · Thinking` (or `Working · ...`
     when turn time is unknown), `Waiting for your answer · turn <time>` on an open turn (omitting `· turn ...` when
     unknown or between turns), no right-edge duplicate clock, and `(<time>)` beside the selected unfinished tool call's
     title once `>= 6s` (hidden while waiting; never timing `Thinking`, `Working`, `Sending`, or silence). Preserve Plan
     1's work-group wording.
2. **`R-3WY57`** (`CONTRACT/direct-agents.md`) — **follows directly from settled behavior** (overriding 2026-12-20
   `m:ss`/`h:mm:ss` on the pinned line only, per `efforts/direct-agent-experience.md`):
   - **Current**: Summary says "Use the session age buckets for replies and `m:ss` or `h:mm:ss` for both running and
     frozen spans." Detail says "A live start ahead of the viewer's clock reads `0:00`."
   - **Planned new text**: Summary specifies floored whole-second unpadded unit-letter format (`0s`, `59s`, `1m 0s`,
     `1m 5s`, `1h 0m 0s`, `25h 0m 0s`, lower units kept) for the pinned activity line's live turn time and optional
     `> 5s` (`>= 6s`) selected-tool suffix, alongside session age buckets for replies, Plan 1's compact spans for
     settled work groups and quiet `Turn complete · …` rows, and `m:ss`/`h:mm:ss` for individual tool drawers, approval
     waits, and abnormal stops. Detail states the `>= 6,000 ms` selected-tool suffix rules (never clamped to a newer
     turn, never summing parallel calls, never timing `Thinking`/`Working`/`Sending`/silence) and updates future starts
     to: "reads `0:00` (or `0s` on the pinned activity line, where a future tool start stays below the five-second
     threshold and omits its suffix)".
3. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — **follows directly from settled behavior**:
   - **Current**: Detail specifies a right-aligned turn clock, "Use `m:ss` or `h:mm:ss` throughout.", `every_second`
     only while showing any running count, direct truncation-to-font-size fallback, and a single pinned turn clock
     label.
   - **Planned new text**: Align concise summary to note the open turn's time beside its status and a selected tool
     call's time after five seconds (detail). Update detail with left-aligned pinned frames, unknown-total omission,
     `>= 6,000 ms` selected-tool suffix via `Transcript::operation` and `ToolCall::started_at_ms`, 4-stage 320 px
     narrow-width fallback (skipping Stage 2 `Working` elision when turn total is unknown; dynamic widest-digit tier
     budgeting), local unpadded unit-letter formatter leaving drawers/approval waits/work groups unchanged,
     `every_second` held whenever showing a running count or a live selected unfinished tool call with a valid non-zero
     start (`running_duration(ms).is_some()`, even before 5s, with uncertain turn, closed group/drawer, and reduced
     motion), and dual on-demand `Role::Label` nodes (`Turn elapsed {time}`, `Current tool elapsed {time}`) with stable
     parent `ACTIVITY_LINE_ID` name. Preserve Plan 1's work-group edits and update `enforced_by`.
4. **History (`spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`)** — **follows
   directly from settled behavior**:
   - Record concise decision entries citing the superseded 2026-12-20 `R-3WY57` and 2026-12-22 `R-P2FZ3`/`R-F20D9`
     decisions and the effort brief.

### Planning concern checklist

- **`R-3BX7G` (supervisor wire)**: No — desktop-only presentation over existing `DirectAgentOutput` start timestamps.
- **`R-6D400` (terminal/agent host wire, adoption, checkpoints)**: No.
- **`R-RDJKN` (release site and web fetches)**: No.
- **`R-ZM4W8` (persisted state, schemas, defaults)**: No.
- **`R-QMPWJ` (older sessions compatibility)**: No — omits missing/zero starts cleanly.
- **`R-C5698` (installer, updater, release site)**: No.
- **Path-independent concerns**:
  - Wire/persisted format or snapshot fixtures: No (only GUI screenshot goldens
    `crates/gui/farhelm-gui/tests/goldens.txt` update for rendered pixels).
  - Restart survival or running session after update: No.
  - Installer/updater/Mac bundle/release site: No.
  - CLI surface or terminal output: No.
  - Outbound connection, credential flow, trust decision, or destructive action: No.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.

## Release note

No release note needed.
