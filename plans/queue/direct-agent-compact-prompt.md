# Plan: Bottom-align short conversations and compact the Farhelm prompt

Execute this plan unattended inside a checkout of `scode/farhelm`, following `plans/AGENTS.md` and
`plans/.agents/executing.md`. Deliver the work as a clean two-PR linear stack on `main@origin` (or on top of this plan's
own open PRs when resuming).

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
cargo xtask records path plan/direct-agent-compact-prompt
```

Invoke the `agent-resumeable` skill on `log.md` in the directory that command prints (`plans/.agents/outside-files.md`,
"Files outside the repository"). If `log.md` already exists, read all of it, cross-check it against GitHub's open
`plan/direct-agent-compact-prompt/*` PRs and any `## Decisions` entries in this file (GitHub is authoritative for pushed
commits), write the "where this stands" entry and run the mandatory resume-check sub-agent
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
  `gemini-4-neon` at `high` effort via Antigravity — never run per-PR at step 8).

## Resource watchdog

Right after the resume protocol and before launching any sub-agent or heavy build, start the `scode-build-goal` skill's
resource watchdog (`scripts/watchdog` next to the executing harness's `scode-build-goal` `SKILL.md`, resolved with
`realpath`).

- **Status file:** `farhelm-plan-direct-agent-compact-prompt-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/direct-agent-compact-prompt`
  record directory (`plans/.agents/outside-files.md`).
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

Implement bottom-aligned short conversations and the compact attached prompt strip, green elbow, and wordmark block
caret for every Farhelm interface (direct-agent surface), matching the approved mockup and implementation brief.

### Requirement sources

Keep these three sources distinct throughout execution and review:

1. **Maintainer request (verbatim `TODO.md` Immediate entry):**
   > **Bottom-align short conversations and compact the Farhelm prompt.** Follow the
   > [approved prompt](https://snippets.scode.org/s/farhelm-prompt/) and
   > [implementation brief](efforts/direct-agent-experience.md#bottom-aligned-conversation-and-compact-prompt). Keep the
   > editor at the bottom. Put Model, Effort and Permissions in its top rule, connect it to the draft with a green elbow
   > and use the wordmark's green block as the caret. Check the actual pane against the animation, including narrow
   > widths, streaming while typing, reading earlier work and returning from a question. Effort:
   > `efforts/direct-agent-experience.md`.
2. **Maintainer-approved reference and decisions:**
   - Visual and motion authority: `https://snippets.scode.org/s/farhelm-prompt/`, pinned at `scode/snippets` commit
     `0c6b02246c46fcc2d84399b575f65bc571be6c14`, `snippets/farhelm-prompt/{index.html,demo.js}` (the pane inside the
     player; demo conveniences like the clock jump, Enter adding newlines, fake workspace bar, sample strings, counts,
     and abbreviated states are excluded).
   - Detailed design contract: `efforts/direct-agent-experience.md`, section
     `### Bottom-aligned conversation and compact prompt` (2026-12-24 decision). Read that section in full before
     starting; every visual, behavioral, narrow-width, caret, and test requirement there is binding.
   - Supersedes earlier top alignment, plain editor rules, live `›`, and separate under-editor settings footer. Keeps
     existing sent-prompt mark, real keys, session bottom bar, activity precedence, timers, question flow, work groups,
     notices, and counted `↓ N new lines` pill. No layout switch, new settings controls, extra inference, protocol, or
     harness changes. Applies to every Farhelm interface; leave terminal sessions and shell tabs alone.
   - Planning Q&A decisions (2026-12-24):
     - **Per-PR review gate:** Single fresh-context agent on `opus` at `high` effort.
     - **Prompt strip color tokens:** Add `#5CF08A` as a dedicated dark-ground token beside `theme::TERMINAL` (keeping
       Light/Dark `theme::Palette` untouched), and reuse existing `theme::DARK` dark-chrome tokens (`bg_0`,
       `border_sidebar_edge`, `border`, `fg_dim` / `fg_1`) for the ribbon fill, inset chevrons, rule, and muted labels.
     - **Release note:** `No release note needed.` (recorded in `## Release note` below).
     - **Effort brief ownership:** Ordinary code plan — leave `efforts/direct-agent-experience.md` untouched (`Status:`,
       direction, existing decisions, `## Review of direct-agent-compact-prompt`, and any new TODOs stay with plan
       review). Reassess the effort in the delivery report, explaining what you learned and recommending how much to
       take on next (or stopping).
3. **Binding repository constraints:**
   - Module spec tree (`## Spec compliance` below), especially `R-ZXHK1` (theme tokens only;
     `scripts/check-gui-goldens.py` green on every PR), `R-BN6N3` / `R-F2Q8S` / `R-N5DRS` / `R-47XMQ` (GPUI 0.3.0 and
     GPUI Kit 1.1.0 pinned and unmodified; never fork Kit), `R-67S0N` / `R-TVR0D` / `R-V21EK` / `R-N9C6S` (escaped,
     direction-isolated `HostText`), `R-48XTJ` (no per-harness branching in shared code), `R-Q76YA` / `R-W4Y0S` /
     `R-9AFFA`, `R-40VYY` / `R-7Q1B1` / `R-51AQN` / `R-N40W8` / `R-K1HWE` / `R-YC4WY` / `R-1S9PD`, and
     `crates/gui/farhelm-gui/INTERNALS.md` GPUI cookbook rules (`R-6A4K7`, `R-RQX27`, `R-VE9DD`, `R-PWNQC`, `R-44AXK`,
     `R-A9CWW`).
   - Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"),
     `.agents/test-authoring.md`, and `website/AGENTS.md` ("Regular changes do not edit docs pages": never edit
     `website/src/content/docs/` or `scripts/docs-shots/`; PR 2 may optionally add a concise factual pointer note in
     `website/docs-notes.d/` noting that `work-in-a-session.mdx` and `antigravity.md` still describe `Ready` between
     turns and settings under the editor).

### Acceptance criteria

- Short conversations in the Farhelm interface sit immediately above the prompt editor with spare vertical space
  `max(0, V - H)` above them, vanishing at `H >= V`, scrolling normally from first pixel to last on overflow, with no
  synthetic rows, reversed list, second scroller, gap animation, one-frame attach jump, or gap-click selection, and with
  `RowPlaces::read`, `follow_tail`, work-group inspection hold, selection/copy, link hit tests (invalidating stale
  presses on geometry shifts), table hit tests, and sticky headings all verified against painted bounds.
- Ordinary idle `Ready` folds out of the visible activity line into the lit green prompt elbow and existing accessible
  `Ready` status (`ACTIVITY_LINE_ID`), with no empty activity slot, no duplicate visible `● Ready` line, and a fixed
  draft text baseline as activity appears or clears; all non-idle states (`Connecting…`, `Starting…`, `Sending`,
  `Working`, waiting permission/form, `Not connected`, `Setup failed`, `Agent connection lost`, `Ended`) keep their
  existing visibility, precedence, reduced motion, and timing rules.
- One compact segmented top-rule strip attaches directly above the draft (and draws once in the standalone status slot
  for open forms, closed views, and inert surfaces, with no second footer and no stray elbow, block caret, or send hint
  when a form or closed line owns the editor's space, including while a hidden 0-height editor still holds focus). It
  shows reported **Model**, **Effort**, and **Permissions** in that order (omitting absent pairs; `Permissions` only for
  a permission mode; each host value escaped and isolated in its own `HostText` element with full accessible value; no
  clickable chips or new tab stops), trailing `N queued` and `· exp`, and the existing fallback key hint (or extended
  rule alone when nothing applies).
- Responsive strip sizing measures shaped escaped widths from the actual pane width without a width/scrollbar feedback
  loop, fits single-row (~24 px at normal size) above 430 px when pairs fit, stacks label-over-value (~37 px at normal
  size) at `<= 430 px` or when pairs don't fit, degrades cleanly down to 320 px + max zoom (compact UI labels intact,
  reclaiming ornament/padding before longest-first value ellipsization, stacking `N queued` + `· exp` in one compact
  column if needed, zero overflow or third row), verifies real vertical height savings at normal width, and shares its
  chosen height with `fit_composer` and `question_dock` without changing geometry on timer ticks alone.
- The prompt composer draws a clipped, non-interactive, steady wordmark-proportioned (`17.4 : 42.3`) `#5CF08A` block
  caret via Kit 1.1.0's `TextareaState::range_to_bounds` (solid at line end, translucent mid-line over Kit's green
  stroke for legible underlying glyphs, hidden on blur, selection, multiple carets, or IME composition, and absent on
  every other `TextInput`, including `question_dock`'s composer).
- All 12 spec rules in `## Spec compliance` and their `spec-lore/` history entries and `enforced_by` citations are
  updated alongside the code; all required real-text GPUI tests and golden scenes pass (`scripts/check-gui-goldens.py`
  green on both PRs); the visual comparison against the pinned `farhelm-prompt` scenes (`Opening`, `Working`, `Typing`,
  `Multiline`, `Finished`, plus `Scrollback` during streaming and return to latest) is recorded in the delivery report;
  and the TODO entry is removed in PR 2.

## Implementation outline (planner-proposed choices)

### Step 0: Upfront GPUI geometry risk checks

Before finalizing code structure, run targeted real-text headless GPUI checks in the existing test window to prove both
geometry risks named in the brief:

1. **Scroller leading gap:** Verify how GPUI resolves `min_h_full()` (or a full-height flex column with a zero-basis
   `flex_1` leading spacer and `flex_none` content children) inside `TRANSCRIPT_ID`'s `.overflow_y_scroll()` so
   overflowing content never moves above scroll offset zero and `RowPlaces::read` captures the leading gap once from the
   viewport origin.
2. **Same-frame block caret over Kit 1.1.0 `Textarea`:** Verify that a clipped, non-interactive paint pass positioned
   _after_ the `Textarea` sibling in `crates/gui/farhelm-gui/src/components/text_input.rs` reads current-frame bounds
   from `TextareaState::range_to_bounds` at the empty UTF-8 `selected_range()` on first focus, empty text, newline, soft
   wrap, internal scroll, resize, wide characters, and combining marks. **If current-frame placement cannot be
   established reliably, block (`plans/.agents/executing.md`, step 10) and report the specific gap** — do not modify or
   fork Kit, and do not accept a thin caret as complete.

### PR 1: `plan/direct-agent-compact-prompt/01-bottom-align-transcript` — Bottom-align short conversations

- **Existing paths extended:** `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`DirectAgentView::render`,
  `RowPlaces`, `follow_tail`, `transcript_painted`), `crates/gui/farhelm-gui/src/direct_agent/links.rs`
  (`TranscriptLinks`), `crates/gui/farhelm-gui/src/direct_agent/tests.rs`,
  `crates/gui/farhelm-gui/src/direct_agent/tests/{work,tables}.rs`, `crates/gui/farhelm-gui/tests/goldens.txt`,
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-Q76YA`, `R-NFHM0`), `CONTRACT/direct-agents.md` (`R-P2FZ3`
  bottom-alignment portion), and `spec-lore/` history entries. Leave
  `crates/gui/farhelm-gui/src/goldens/direct_agent.rs` untouched in PR 1; keep the TODO entry until PR 2.
- **Reused mechanisms:**
  - Keep the existing `TRANSCRIPT_ID` `.overflow_y_scroll()` container, scroll stop, and scrollbar; place the
    experimental notice, connecting text, retained rows (including whole table elements), and local `sending…`/queued
    rows in one column with a zero-basis `flex_1` non-interactive leading spacer and `flex_none` content children. Keep
    overlays, host frame, pinned controls, and upload strip outside that column.
  - Keep `RowPlaces::read` before the scroller prepaints and `offset_recorder` after GPUI's clamp.
  - Detect leading-gap / first-row `top` shifts in `RowPlaces::read` using the existing `0.5 px` fractional-scale jitter
    threshold and route them through `transcript_painted` into a press-invalidation helper on `TranscriptLinks`
    (cancelling pending link presses via `dropped()`, marking `moved_since_press = true` to disturb stale fold clicks,
    and clearing stale hover before `repainted`) **without** arming the pointer-movement hold (`folded_at`) on ordinary
    new-output / bottom-alignment gap shifts, so links moved under a still pointer by following new output still refresh
    hover per `R-NFHM0` (keeping `table_moved` and `folded_at` for table pan/reflow/pinned-heading shifts and
    line/drawer/group toggles).
- **Tests & goldens:** Add real-text GPUI tests covering empty, one-line short, exact fit, first overflow by wrapping,
  long-to-short after folding, resize both directions, cut snapshot, selection/copy, clicking in the gap selects no row,
  stale link-press invalidation and fold-click disturbance on leading-gap shift while ordinary new output still
  refreshes hover under a resting pointer (`R-NFHM0`), pinned table reflow, inspecting an open work group through new
  output across short-to-overflow, painted bounds, top reachability, scroll offset, unread counts, and zero movement on
  repeated idle frames. Update `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update`
  and `scripts/gui-goldens.py publish` for any existing direct-agent golden scenes shifted by bottom alignment so
  `scripts/check-gui-goldens.py` stays green on PR 1.

### PR 2: `plan/direct-agent-compact-prompt/02-compact-prompt-and-caret` — Join settings strip, green elbow, and block caret

- **Existing paths extended:**
  - `crates/gui/farhelm-gui/src/theme.rs`: add the `#5CF08A` dark-ground prompt accent token beside `theme::TERMINAL`
    (not on Light/Dark `theme::Palette`); reuse existing `theme::DARK` dark-chrome tokens (`bg_0`,
    `border_sidebar_edge`, `border`, `fg_dim` / `fg_1`) for the ribbon fill, inset chevrons, fine rule, and muted
    labels.
  - `crates/gui/farhelm-gui/src/components/text_input.rs`: add **one** opt-in builder method `block_caret(color: Hsla)`
    on `TextInput` (used only by `direct_agent/view.rs`; ignored by every other input, including `question_dock.rs`'s
    `Field::Composer`). Feed `caret: self.block_caret.or(self.ink)` into existing `ink_caret` so Kit's underlying native
    green stroke stays aligned as a fallback while draft text stays light (`Tone::Plain`). Paint the clipped,
    non-interactive, steady wordmark-proportioned (`17.4 : 42.3`) block caret in a post-`Textarea` pass when focused,
    single empty selection, not composing (`!is_composing()`), and `range_to_bounds` returns valid bounds: solid
    `#5CF08A` at line end, translucent `#5CF08A` mid-line over Kit's green stroke so underlying glyphs remain legible
    without duplicating Kit's text shaper.
  - `crates/gui/farhelm-gui/src/direct_agent/view.rs` and `view/question_dock.rs`:
    - **Activity line & accessible Ready:** In `activity_line()`, when ordinary idle `Ready` applies (ready, no running
      turn, no waiting permission request or form, no `Sending`), return a zero-height non-visual `ACTIVITY_LINE_ID`
      `Role::Label` (`aria_label("Ready")`, no border/padding) so accessible Ready status survives in open and inert
      states with no empty activity slot, no duplicate visible `● Ready` line, and a fixed editor baseline.
    - **One shared prompt-strip builder & width measurement:** Extend `DirectAgentView::render`'s existing root
      `measure` canvas to capture `pane_width` alongside `pane_height` (outside the scroller, avoiding any
      width/scrollbar loop or second canvas) and factor an internal
      `text_width(window, font_family, text, size, weight)` helper under `terminal_width` (keeping strip fitting
      separate from `ActivityParts::fit`, which has a fixed-height contract). Replace `status_line_element` in place
      with one shared strip builder mounted either attached above the draft inside the visible composer (immediately
      below `chip_list`, with the rounded 2 px elbow from the strip's left underside to the first baseline, dim until
      ready and green when ready, stationary while the draft scrolls) or standalone in the bottom status slot (for open
      forms — including when the hidden 0-height editor holds focus — closed views, and inert surfaces, with no elbow,
      caret, or send hint). Keep `slash::ANCHOR_ID` stable and tracked around the prompt area. Share the strip's chosen
      height with `fit_composer` and `question_dock` (`DOCK_SHARE`), revisiting `TURN_PADDING`, `ASK_CONTROLS`,
      `STRIP_ROOM`, and `use_padding` together from pane height less voice room.
  - **Specs, history, goldens, and bookkeeping:** Reconcile all remaining rules in `## Spec compliance` (`R-P2FZ3`,
    `R-0STE1`, `R-QHC43`, `R-X7A0R`, `R-Q52B9`, `R-X68AF`, `R-3CZP5`, `R-F20D9`, `R-P8XKC`, `R-67S0N`), update
    `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, update stale docstrings
    in `view.rs` and document `block_caret` locally in `text_input.rs`. Extend `direct_agent/tests.rs` and
    `tests/{work,tables,pinned_time,questions}.rs` for every scenario in the brief. Add 2–3 new `Frame` variants with
    populated `SessionMeta` (short idle with focused caret, working with multiline draft) in
    `crates/gui/farhelm-gui/src/goldens/direct_agent.rs` at `NORMAL` and `COMPACT` sizes, update
    `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update` and
    `scripts/gui-goldens.py publish`, compare rendered scenes against the pinned `farhelm-prompt` animation (including
    `Scrollback` during streaming and return to latest), remove the TODO entry from `TODO.md`, and add/update the
    changelog fragment under `releasing/changelog.d/`.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, modifying or forking Kit, introducing
a second measurement canvas or new persistent state, generalizing `ActivityParts::fit`, or adding a parallel link-press
invalidation system), or after repeated corrective reviews of the same component, run a fresh-context review at your own
model and effort with the following charter verbatim (supplying the original request, settled decisions, outline,
current diff, and proposed departure; write findings to a file in your scratch directory; change no product files or VCS
state):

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
- Bookmarks: `plan/direct-agent-compact-prompt/01-bottom-align-transcript` and
  `plan/direct-agent-compact-prompt/02-compact-prompt-and-caret`.
- Every PR stays a draft; never mark a PR ready and never merge. Never touch `plans/`. Restructure a PR in place rather
  than stacking a fixup PR on top (including open PRs from an earlier run).
- Commit messages, changelog fragments, and validation follow `AGENTS.md` ("Conventional Commits", "Changelog
  fragments", "Tests and validation") and `.agents/test-authoring.md`. Note that `## Release note` below is for the
  release that ships the work, not an instruction to skip PR changelog fragments (`plans/.agents/executing.md`, step 8).
- **Per-PR review gate (explicit demand):** Before finishing each PR (and before launching step 8's spec-compliance
  review so code fixes do not invalidate spec review), run a **single fresh-context reviewer on `opus` at `high`
  effort** (natively or via `scode-harness-shellout`; never paste launch commands here) with this charter:
  - Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
    this goal's acceptance criteria and the pinned `farhelm-prompt` reference), design (whether the shape of the change
    fits the codebase and the goal, and whether a simpler shape would), and idiomatic Rust/GPUI code; check
    `.agents/test-authoring.md` (supplied verbatim to the reviewer) for test changes.
  - Report findings to the named scratch file, most severe first, with the file, quoted code, what is wrong, and the
    smallest fix; edit nothing and touch no VCS state.
  - Supply only the repo root, the commit range or bookmark, this goal file (with `## Decisions`),
    `.agents/test-authoring.md`, and the output file path. Address all valid findings before moving on.

## Decision logging and unattended fallback

Log major design and implementation forks in the working log (`plan/direct-agent-compact-prompt`) with a scannable
`DECISION` label and the alternatives considered.

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — no question tool, no approval prompt, no closing "should I ...?" or optional menu. Resolve routine
implementation forks within the agreed scope and log consequential choices as `DECISION`. Fold small, obvious,
unambiguous cleanups into the owning PR instead of leaving them as report leftovers (`plans/AGENTS.md`, "Trivial fixes
go in the work, not the report"). Put things the maintainer should know, visual comparison notes, effort reassessment,
and genuine follow-ups into the delivery report.

When remaining work waits on a decision only the maintainer can make — specifically including if Kit 1.1.0's
`TextareaState::range_to_bounds` cannot establish reliable same-frame block-caret geometry, any material scope expansion
or weakened guarantee with no agreed fallback, or any unlisted rule change that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" — push everything consistent and **block** per
`plans/.agents/executing.md`, step 10.

## Done criterion

The goal is achieved when both draft PRs (`01-bottom-align-transcript` and `02-compact-prompt-and-caret`) exist on
GitHub on the step-6 base, pass their validation checks (including `scripts/check-gui-goldens.py`, real-text GPUI tests,
`python3 -B scripts/spec-for check`, and `scripts/check-test-sleeps.py`), pass their `opus` `high` review gate, pass
step 8 and step 11 spec-compliance reviews and the step 11 user-facing text review, remove the TODO entry in PR 2, and
satisfy the latest `## Decisions` entry if any. Delivering the report (with the visual comparison against the pinned
`farhelm-prompt` scenes and the reassessment of `efforts/direct-agent-experience.md`) is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

All twelve rule updates below follow directly from the maintainer's 2026-12-24 brief in
`efforts/direct-agent-experience.md#bottom-aligned-conversation-and-compact-prompt` and settled behavior; none required
separate maintainer confirmation on the planning questions page. Execution runs the spec-compliance review per
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and follows `.agents/spec-compliance-review.md`,
"Repeating a review". Any rule change not listed below that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): All colors come exclusively from `theme.rs` tokens;
  `scripts/check-gui-goldens.py` stays green on both PR 1 and PR 2 (`tests/goldens.txt` updated via `--update` and
  `scripts/gui-goldens.py publish`).
- `R-BN6N3`, `R-SEXFD`, `R-F2Q8S`, `R-N5DRS`, `R-47XMQ` (`components/{CONTRACT,INTERNALS}.md`, `crates/INTERNALS.md`):
  Keep gpui 0.3.0 and gpui-component 1.1.0 pinned and unmodified; confine Kit `TextareaState::range_to_bounds` inside
  `components/text_input.rs`; block rather than modify/fork Kit or accept a thin caret if same-frame geometry fails.
- `R-M5CSB`, `R-3WZ1J`, `R-A373P` (`CONTRACT/desktop-chrome-and-ui.md`): Dark-ground prompt strip and `#5CF08A` accent
  stay legible in both Light and Dark appearances and fit down to the 320 px main-pane floor at maximum terminal zoom
  and 720×560 minimum window size.
- `R-48XTJ`, `R-MVNCQ`, `R-K9N6P` (`INTERNALS.md`, `direct_agent/CONTRACT.md`): No per-harness branching in shared code;
  `· exp` comes only from `LaunchHarness::is_experimental`; prompt strip displays only agent-reported settings without
  substituting launch defaults or inferring permissions from the YOLO latch, using `Permissions` only for a permission
  mode.
- `R-TVR0D`, `R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`, `R-N9C6S` (`CONTRACT/direct-agents.md`,
  `CONTRACT/security.md`, `components/CONTRACT.md`): Render every advertised setting value escaped and
  direction-isolated in its own `HostText` element with full escaped accessible text retained when ellipsized.
- `R-R6TZG`, `R-1AA63`, `R-Y35VV`, `R-RBT5F`, `R-W4PPP`, `R-A06TZ`, `R-GRAV1`, `R-C6Q1P`, `R-8GH0R`
  (`CONTRACT/keyboard-focus.md`, `focus/CONTRACT.md`): Keep accessible `Ready` status when the visible activity line
  folds away, add no clickable chips or tab stops in the prompt strip, never steal focus or disturb the caret on
  refreshes/ticks, and preserve keyboard scrollability and focus order.
- `R-40VYY`, `R-7Q1B1`, `R-2ZY9Q`, `R-PQ114`, `R-4QMTF`, `R-NJES0`, `R-KNSJK` (`direct_agent/INTERNALS.md`,
  `components/CONTRACT.md`): Preserve Tab/Shift+Tab order (draft chips above non-focusable strip above editor), home
  focus on open forms and closed views, and scroll stops.
- `R-51AQN`, `R-MRDFC`, `R-JARBF`, `R-RWZ0K`, `R-X9JFN` (`direct_agent/INTERNALS.md`, `layers/CONTRACT.md`): Keep
  `slash::ANCHOR_ID` stable and tracked around the prompt area and preserve all slash-menu presentation, click,
  withdrawal, and room guards.
- `R-N40W8`, `R-K1HWE`, `R-YC4WY`, `R-ATSYP`, `R-DBDAA`, `R-A70GF`, `R-1S9PD`, `R-CZFGC`, `R-48NJ4`, `R-0HQSX`,
  `R-RRTQ6`, `R-VVYHG`, `R-PGWZB`, `R-FSQB0` (`CONTRACT/{direct-agents,attachments}.md`,
  `direct_agent/{CONTRACT,INTERNALS}.md`): Preserve 400 ms ask-bar and form guards, form ownership of editor space (with
  no stray elbow, caret, or send hint even when the hidden 0-height editor holds focus), minimized question keeping the
  draft, prompt queue/retraction, put-back notes, closed transcript/status line, and removable chips above the prompt
  strip and editor on open and closed surfaces (hidden while inert).
- `R-9AFFA`, `R-W4Y0S`, `R-NZ6AQ`, `R-Z6HX9`, `R-PW8TS`, `R-99F5K`, `R-MQKCY`, `R-3WY57` (`CONTRACT/direct-agents.md`,
  `direct_agent/{CONTRACT,INTERNALS}.md`): No synthetic transcript rows, no per-tick transcript rebuilds, gap clicks
  select no row, pointer-movement hover hold stays restricted to its enumerated triggers (`R-Z6HX9`) while ordinary new
  output refreshes hover (`R-NFHM0`), and table selection/copy/hit testing/sticky headings stay accurate against painted
  bounds.
- `R-YHQG8`, `R-6JJR1`, `R-43P5B`, `R-S3PJN`, `R-3Z621`, `R-Y86XV`, `R-7KSHE` (`components/CONTRACT.md`): No gap
  animation, no private caret blink timer (steady block), and no geometry change on timer ticks alone.
- `R-GB343`, `R-F7DP1`, `R-HD5JQ`, `R-G77EW`, `R-E29QB`, `R-GC548`, `R-7V91N`, `R-WQ1JJ`, `R-XJGTX`, `R-0Y33Y`,
  `R-XK5ZE`, `R-6VHWT`, `R-EF4P7`, `R-27FD6`, `R-22S1P`
  (`CONTRACT/{direct-agents,session-view,terminal-core,voice-dictation}.md`, `session_pane/CONTRACT.md`,
  `harness/CONTRACT.md`, `voice/CONTRACT.md`): Leave session bottom bar, PTY terminals, and shell tabs untouched;
  preserve terminal text-size shortcuts, YOLO latch, and in-flow voice budgeting.
- `R-6A4K7`, `R-RQX27`, `R-VE9DD`, `R-PWNQC`, `R-44AXK`, `R-A9CWW` (`crates/gui/farhelm-gui/INTERNALS.md`): Keep GPUI
  cookbook invariants and real-text testing rules intact.
- `R-SMCM7`, `R-4DGJ9` (`INTERNALS.md`): Record the 2026-12-24 superseding decision in `spec-lore/HISTORY.md` and
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` alongside the rule edits, and keep `enforced_by` test
  references synchronized.

### Must change

Every entry below follows directly from the settled 2026-12-24 brief (none required separate confirmation on the
planning questions page) and is implemented as an explicit step in the PR whose code changes the behavior:

1. **`R-Q76YA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1; plus
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):
   - **Current text (summary):** "Follow newest rows via explicit state (bottom/clamp/End/pill/send/`/clear` sets;
     upward scroll clears); otherwise preserve the reader's row and count appended rows on `↓ N new lines`, excluding
     folds, expansion, regrouping, work-group label changes and turn settlement (gaps in detail). Opening a work group
     suspends following, holds its header in place and keeps a clamp or a short transcript from resuming it, until the
     user closes the group or goes to the newest rows. Through table reflow keep the first surviving readable logical
     row below any pinned heading at its pixel inset where possible. Count logical rows within a reply separately.
     Reclassification, delimiter removal, wrapping and sticking are not new output. Panning never sets following.
     Leaving out the call a settled form came from (R-YC4WY) is not new output either."
   - **Planned new text:** Prepend to summary: "Bottom-align short transcripts above the prompt with a non-interactive
     leading gap (`max(0, V - H)`, vanishing on overflow without placing rows above offset zero, counted once in row
     layout)." Note in the work-group sentence that opening a work group keeps bottom alignment while short and holds
     its header in place through overflow. Add a detail paragraph specifying the single in-flow column with flexible
     zero-basis leading spacer and non-shrinking content (no synthetic rows, reversed list, second scroller, or
     gap-click selection), `RowPlaces::read` measuring from the viewport origin before prepaint, `offset_recorder` after
     clamp, and short-to-overflow work-group anchoring.
2. **`R-P2FZ3`** (`CONTRACT/direct-agents.md`, bottom-alignment in PR 1 and compact prompt/activity folding in PR 2;
   plus `spec-lore/HISTORY.md`):
   - **Current text (summary excerpt):** "The surface is local and terminal-styled: flat monospace rows in the terminal
     palette, a 2-cell status gutter, each sent prompt on a full-width tinted band, collapsible tool, thought and
     recording rows (R-MQKCY) that take one line while folded, and one activity line pinned above the prompt editor
     showing the agent's state with the open turn's elapsed time beside it (labeled `turn` while waiting), the current
     operation, the selected unfinished tool call's elapsed time beside its title after five seconds, and plan progress
     (`plan n/m`)."
   - **Current text (detail paragraph 4 sentence 1):** "The activity line sits outside the transcript, directly above
     the recording status, permission request, warnings and editor, and stays in place between turns."
   - **Planned new text:** Update summary and detail so short conversations sit at the bottom above the editor with
     spare space above (`max(0, V - H)`, vanishing on overflow without synthetic rows or animation), the activity line
     sits above the recording status, permission request or form, warnings, draft chips, attached prompt strip, and
     editor and hides with no empty slot when ordinarily idle and ready (keeping the editor's baseline fixed and
     exposing Ready status to assistive technology, R-0STE1), and the editor joins its top strip (R-QHC43) with a
     rounded 2 px elbow (dim until ready, green when ready, stationary while scrolling) and draws a clipped, steady
     wordmark-proportioned green block caret on focus (hidden on blur, selection, multiple carets, or IME composition,
     and absent on open forms and closed views).
3. **`R-0STE1`** (`CONTRACT/direct-agents.md`, PR 2; plus `spec-lore/HISTORY.md`):
   - **Current text (detail excerpt):** "`● Ready` in green whenever it takes prompts, no turn is running and no
     permission request waits, before and after turns alike (`Sending` replaces it while a prompt is on its way to the
     idle agent, R-P2FZ3), and a red line when its setup failed. The prompt editor's `›` stays dim until the agent is
     ready. The move from starting to ready is the visible transition: the activity line turns green and the `›` lights
     up."
   - **Planned new text:** Keep summary unchanged. Update detail so ordinary idle readiness (ready, no running turn, no
     waiting permission request or form, no `Sending`) folds into the prompt editor's lit green elbow and accessible
     `Ready` status with no visible `● Ready` activity line or empty slot, before and after turns alike; a red line
     shows when setup failed; the elbow stays dim until ready; and the ready transition clears `◐ Starting…` and lights
     the elbow green.
4. **`R-QHC43`** (`CONTRACT/direct-agents.md`, PR 2; plus `spec-lore/HISTORY.md`):
   - **Current text (summary):** Mentions the slash-command menu, built-ins/agent commands, origin distinction,
     duplicate-name precedence, and `/clear`, with no sentence on the active settings readout.
   - **Current text (detail paragraph 4 final sentence):** "The status line under the editor shows the active model and
     effort alongside the mode when the agent advertises them."
   - **Planned new text (summary addition):** Append: "An attached segmented strip on the editor's top edge (or a single
     compact readout in the existing status slot when an open form owns editor space or the surface is closed) shows
     only agent-reported active settings in Model, Effort, Permissions order — omitting absent pairs, never substituting
     launch defaults or inferring permissions from the shield, using Permissions only for a permission mode, and
     stacking label-over-value at 430 px or less or on overflow with labels intact and full accessible values retained
     (detail)."
   - **Planned new text (detail paragraph 4 final sentence):** "A compact segmented strip attached to the top edge of
     the editor shows the active settings the agent advertises in the order **Model**, **Effort**, **Permissions**
     (omitting missing pairs and their separators, using **Permissions** only for a permission mode — a harness with
     another kind of mode supplies its meaning through its adapter — and never substituting launch defaults or inferring
     permissions from the shield). At 430 px or less, or when the pairs do not fit on one row, each label stacks above
     its value in the same horizontal sequence, keeping labels intact and retaining full accessible values when values
     ellipsize. When an open form owns the editor's space or the surface is closed, the compact readout draws once in
     the existing status slot instead."
5. **`R-X7A0R`** (`CONTRACT/direct-agents.md`, PR 2; plus `spec-lore/HISTORY.md`):
   - **Current text (summary excerpt):** "quietly in open sessions (the Agent tab's exp chip, a dim first-line notice,
     and · exp on the status line)"
   - **Planned new text:** "quietly in open sessions (the Agent tab's exp chip, a dim first-line notice, and · exp on
     the prompt strip or compact status readout)"
6. **`R-Q52B9`** (`CONTRACT/direct-agents.md`, PR 2; plus `spec-lore/HISTORY.md`):
   - **Current text (summary sentence 2):** "Transcript times, stats, quiet notices and the status line are one point
     smaller, down to the smallest terminal size."
   - **Current text (detail paragraph 2 sentence 2):** "Warnings pinned above the editor, an approval's waiting time and
     key line, and the voice controls keep the size of the app's controls, so large terminal text doesn't crowd out the
     draft (R-F20D9)."
   - **Planned new text:** Summary sentence 2: "Transcript times, stats, quiet notices and the prompt strip's monospace
     values (and closed/form status readout) are one point smaller, down to the smallest terminal size; UI labels and
     controls keep app control sizes (detail)." Detail paragraph 2 sentence 2: add "and the prompt strip's field labels
     (plus its compact stacked trailing markers at the narrow floor)" to the controls that keep compact app UI sizes.
7. **`R-X68AF`** (`CONTRACT/session-status-row.md`, PR 2):
   - **Current text (detail excerpt):** "the live model and effort are in the session's status line under the prompt
     editor (R-QHC43)."
   - **Planned new text:** "the live model and effort are in the session's prompt strip above the editor, or its compact
     status readout when no editor is shown (R-QHC43)."
8. **`R-3CZP5`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2):
   - **Current text (detail excerpt):** "The status line shows the current mode only while the agent lists it
     (R-QHC43)."
   - **Planned new text:** "The prompt strip (or compact status readout) shows the current mode only while the agent
     lists it (R-QHC43)."
9. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 2; plus
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):
   - **Current text (summary excerpt):** "While connected, the activity line above the editor shows a ready agent's
     waiting request, else a running turn's current operation, else `Sending` for a prompt on its way to an idle agent,
     on one line, else `● Ready`, with the open turn's time beside its status and a selected tool call's time after five
     seconds (detail)."
   - **Current text (detail excerpts):** "Allow for chips, warnings, uploads, the voice dictation status and the slash
     menu." / "the status line counts the queued ones." / "and for a ready agent a waiting permission request, else the
     turn's own activity while a turn runs, else `Sending` (below), else `● Ready`, before and after turns alike (a
     queued prompt does not change it); the `›` gutter is dim until the agent is ready."
   - **Planned new text:** Update summary and detail so ordinary idle `Ready` folds out of the visible activity line
     into the editor's lit green elbow and accessible `Ready` status (with waiting forms listed ahead of turns and idle
     Ready), the elbow stays dim until ready and is omitted on open forms and closed views, the 720×560 budget accounts
     for the prompt strip, the prompt strip's trailing edge (or compact status readout when closed or showing a form)
     counts queued prompts, and responsive strip stacking/ellipsization and `enforced_by` references match PR 2.
10. **`R-P8XKC`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 2):
    - **Current text (detail excerpt):** "When no slash-command menu is drawn, the fallback hint under the editor says
      Enter sends, which holds for immediate send and queueing alike; while the slash-command menu is open and drawn,
      the fallback hint names the open menu's keys instead."
    - **Planned new text:** "When no slash-command menu is drawn, the fallback hint on the prompt strip (shown when
      neither settings nor queue count are present and the surface is not closed, and left out while a form waits unless
      the slash-command menu is drawn) says Enter sends, which holds for immediate send and queueing alike; while the
      slash-command menu is open and drawn, that fallback hint names the open menu's keys instead."
11. **`R-67S0N`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 2):
    - **Current text (detail excerpt):** "the status line's mode, model and effort, and a command's refusal that quotes
      a typed value are drawn as host sentences"
    - **Planned new text:** "a command's refusal that quotes a typed value is drawn as a host sentence, and each
      advertised value on the prompt strip (and closed/form status readout) — model, effort and permission mode — is
      drawn escaped and direction-isolated in its own host-text element (R-BHA03, R-V21EK) with full escaped accessible
      text"
12. **`R-NFHM0`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1; plus
    `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):
    - **Current text (summary excerpt):** "Discard stale hits, checks and presses on pan or reflow. Apply the toggle
      hold to links moved under the pointer by table layout or pan, keeping ordinary vertical scroll hover refresh."
    - **Planned new text:** Update summary and detail to state that bottom-alignment leading-gap geometry shifts discard
      stale link presses and disturb stale fold clicks and stale hover, while keeping ordinary hover refresh (without
      arming the pointer-movement hold) when following new output moves a link under a still pointer.

### Concern checklist

Root `INTERNALS.md` triggers:

- `R-3BX7G` (wire/protocol/streams/stored launches): **No** — GUI rendering, layout, and local presentation only.
- `R-6D400` (terminal/agent hosts, adoption/replay, snapshots/checkpoints): **No**.
- `R-RDJKN` (release site / feedback fetches): **No**.
- `R-ZM4W8` (restart persistence, schemas, file formats, defaults): **No** — no persisted settings or layout switches.
- `R-QMPWJ` (older sessions / resumed conversations / moved paths): **No**.
- `R-C5698` (installer / updater / uninstall / release artifacts): **No**.

Path-independent concerns (`.agents/spec-compliance-review.md`):

- Older/newer component wire, persisted, or snapshot format: **No** (GUI visual goldens in
  `crates/gui/farhelm-gui/tests/goldens.txt` are updated intentionally per `R-ZXHK1`).
- Restart survival or running session after update: **No**.
- Installer/updater/Mac bundle/release site: **No**.
- Agent CLI surface or terminal output: **No** (PTY terminals and shell tabs untouched).
- Outbound connection, credential flow, trust decision, or destructive action: **No** (existing `HostText` escaping,
  YOLO latch, and 400 ms approval/form/slash guards stay intact).
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** (applies to every Farhelm interface;
  `Permissions` label only for permission modes; `· exp` from `LaunchHarness::is_experimental`).

## Release note

No release note needed.

## Decisions

### 2026-12-24: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-24 (claim 972f4a).
>
> ### The question
>
> In a session that uses the Farhelm interface, the insertion point (the caret) in the prompt is meant to always be a
> steady green block, in the shape of the one in Farhelm's wordmark. In the draft pull requests that holds with one
> exception: when the insertion point stands exactly where a long line wraps onto the next row, the user sees the text
> editor's own thin, blinking green stroke instead.
>
> Should Farhelm draw the block there too, by calling a function that the editor component hides from its documentation?
> Should it keep the thin stroke at that position? Or should it wait until the component supports this properly, or
> carry our own modified copy of the component? The design brief for this work says not to accept a thin caret as
> complete and to come back to you when the block cannot be placed reliably.
>
> ### Why it happens
>
> The point where a long line wraps is two places on screen: the end of the upper row and the start of the lower one.
> The editor component we build on (GPUI Component 1.1.0) draws its stroke at the right one, but has no documented way
> to ask which one that is. A block at the wrong place would look like a second cursor on another row, so Farhelm draws
> none there.
>
> ### What a user sees
>
> - Moving through a long prompt with the left and right arrow keys, the block turns into a thin blinking stroke for one
>   key press at each wrap, then comes back.
> - The same happens when Up or Down lands at the start of a row that the line wrapped onto, and after a click past the
>   end of a row that wraps.
> - Typing at the end of a prompt is not affected, because the text there does not go on to another row.
>
> Nothing is lost or misplaced: typing goes in where the stroke is.
>
> ### The options
>
> 1. **Draw the block there with the hidden function.** I tried this in a throwaway change that is not in the pull
>    requests. The block stood exactly on the editor's stroke at every step of moving through a long wrapped prompt with
>    the arrow keys, and after clicks past the end of each row, also with the editor scrolled. The risk is that the
>    component's authors can change or remove a hidden function without notice. Farhelm is fixed to exactly version
>    1.1.0, so that can only happen when someone updates it. If the function is gone, Farhelm does not build until we
>    adapt it, for example by going back to the thin stroke. If it behaves differently, a test that comes with this
>    option catches it, but only when the desktop app's tests are run for that update. The design brief says not to use
>    the component's "hidden popup hooks", functions meant for placing its popup menus. This function is not one of
>    those, but it is hidden in the same way, so I left it out of the pull requests.
> 2. **Keep the thin stroke at that position.** There is no reliance on hidden functions, but the steady block visibly
>    gives way to a blinking stroke whenever the caret crosses a wrap. It also means accepting, at this one position,
>    the thin caret that the brief says not to accept as complete.
> 3. **Wait for the component to support this.** The block would then be complete without a hidden function, but the
>    second pull request (#6107, described below) is held back for an unknown time.
> 4. **Carry our own modified copy of the component.** The block would be complete without waiting for its authors, but
>    we would have to maintain the copy and redo our change at every update. We carry no copy today, and the brief rules
>    out making one unless you say so.
>
> I recommend option 1. The block is then the same everywhere, the change is a few lines, and it can only break when
> someone updates the component. A removed function stops the build. A function that behaves differently could go
> unnoticed if the desktop app's tests are not run for that update, and the block could then appear on the wrong row at
> a wrap. I think that risk is small enough to accept.
>
> ### What it changes in the product rules
>
> The rule for how this interface looks (R-P2FZ3) has new text in the draft pull request, not on main yet. It says "The
> caret is a steady green block" and names this exception: "where a long line wraps exactly at the caret only a thin
> stroke shows". An open question beside it says that you have not decided it.
>
> - Option 1 removes the exception and the open question.
> - Option 2 keeps the exception and removes the open question.
> - Option 3 changes nothing on main for now. The new text waits in the draft with the caret, and the exception and the
>   open question go once the component supports this.
> - Option 4 removes both, like option 1.
>
> ### Where the work stands
>
> Both pull requests are up as drafts. In the first (#6106), a short conversation stands right above the prompt instead
> of at the top of the pane. In the second (#6107), the agent's settings sit in one line on top of the prompt, joined to
> it by a green line, and the prompt has the block caret. Everything else the plan asks for is built and tested.
>
> After your answer, option 1 needs that small change with its test and the rule text, and option 2 only the rule text.
> Then come the final review of both pull requests together, the check of the on-screen wording, and the report. With
> option 3, #6106 could land on its own while #6107 waits. Option 4 first needs the copy set up and the change made in
> it.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**Draw the green block where a long line wraps too, using the component's undocumented function (option 1).** The
insertion point is then the same steady green block everywhere in the prompt, as the design brief asks.

- The brief rules out the hooks meant for placing popup menus. This function isn't one of them. Using this one function,
  for this one purpose, is allowed. It is not permission to use other undocumented parts of the component.
- Keep the editor's own green stroke under the block. If the function gives no position, the user must still see an
  insertion point. Never draw the block at a guessed position, and never show two insertion points.
- Add the test the question describes: the block stands on the editor's own stroke at each wrap, when moving with the
  arrow keys and after clicks past the end of a row, also with the editor scrolled. It must fail if an update of the
  component makes the function answer differently.
- Next to the call, say in a comment that the function is undocumented, that the component is fixed to one exact
  version, and that whoever updates it must run this test.
- In the rule for how this interface looks (R-P2FZ3), remove the exception for wrapped lines and the open question.
- Name the use of the undocumented function in the report, under things the maintainer should know.

Don't change or copy the component, and don't hold back the second pull request. If the finished change turns out not to
work reliably on the exact version in use, keep the thin stroke at that one position instead (option 2), keep the
exception in the rule without the open question, and say so in the report. That needs no new block.
