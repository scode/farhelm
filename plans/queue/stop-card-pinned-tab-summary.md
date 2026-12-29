# Pin live tab-closing summary on agent Stop approval cards

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It executes one
`TRIAGE_OUTCOMES.md` entry as a single draft PR per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage
outcomes":

- `trailing-stop-card-drop-zero-tab.md` (`fix spec+code`)

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Checkout verification

Your first action is to verify that the nearest Git worktree or jj workspace containing your working directory (a `.git`
file counts as well as a `.git` directory; never fall back to an enclosing checkout) is a checkout of `scode/farhelm`. A
checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and repository name (SSH
and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report the mismatch.

## Resume protocol and run files

Right after checkout verification, resolve the plan's working log record with
`cargo xtask records path plan/stop-card-pinned-tab-summary` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder
needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/stop-card-pinned-tab-summary/*` PR on GitHub, and any `## Decisions` section appended to this goal file) before
  resuming where the previous session left off (`plans/.agents/executing.md`, "Executing one plan", step 7).
- If `log.md` does not exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-stop-card-pinned-tab-summary-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/stop-card-pinned-tab-summary` record directory. Resolve
the watchdog script `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at run time.

## Execution mode

Run this goal in explicit `no-workhorse` mode (settled on the 2026-12-29 planning page):

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen, if `scode-galaxy-brain` is already active when the run starts, this goal file is the user's express
  instruction to stop it.
- Same-model, same-effort sub-agents are allowed at your judgment when they are likely to finish the work sooner without
  costing quality (running concurrent writers in separate worktrees or jj workspaces and merging the results back if
  they could otherwise conflict). You own the `jjstack` stack and PR. Launch sub-agents natively when available, or
  through `scode-harness-shellout` when a demanded model is unavailable natively.
- The per-PR review gate keeps its demanded model and effort (`opus` at `high` effort), and scope reassessment runs at
  your own model and effort.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation ban and are never routed through galaxy-brain: the resume check, the cold reads of Blocked questions
  and delivery reports, the whole-stack spec-compliance review (`.agents/spec-compliance-review.md`), and the final
  holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort
  via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` watchdog
(`scripts/watchdog` in the `scode-build-goal` skill directory, resolved with `realpath`) writing to
`farhelm-plan-stop-card-pinned-tab-summary-watchdog.json` in the parent directory of the executing checkout:

- **Watched paths and thresholds.** Pass `--path` for the executing checkout root, the user's home directory, the system
  temp directory, the directory holding the status file, your session scratch directory, and any worktree or build
  directory created on another filesystem (restart the sampler with it added). Sample every 60 seconds with the script's
  default alert thresholds (filesystem under 5 GiB free, or under a quarter for filesystems smaller than 20 GiB, or
  under 10% while under 20 GiB; memory including cgroup limit under 10% available while under 4 GiB).
- **Verification.** Before arming the real monitors in each session, prove the delivery mechanism on throwaway status
  files in your scratch directory using `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`; killing a
  sampler via the `pid` in its status file reports an exit; a sampler with `--stall-after 2`, watched by its own
  observer armed first, delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterwards.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  both in step whenever either is re-armed or restarted (observer first), then run `watchdog check --status <file>`. An
  expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit`, then run `check`. On exit 10, acknowledge and arm a fresh observer;
  on `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, arm a fresh
  sampler, and run `check`. Stop owned runs only through their handles.
- **Acting on alerts and failures.** On `ALERT`, `WORSE`, or a failing `check` for resource shortage: pause new
  launches, prune owned build caches/worktrees, wait for or stop the responsible workload, and resume only once `check`
  passes (if nothing you own can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a monitor
  exit, or `check` failing on heartbeat age or unreadable sources: pause new launches, stop any hung sampler (via its
  handle or the `pid` in the status file) so two never share the status file, restart, and resume only once `check`
  passes; if a restarted sampler dies again before writing a sample or stays unreadable, log a blocker and hold launches
  until the next natural boundary. Run `watchdog check --status <file>` before every new workload launch and at natural
  boundaries.
- **Fallback and lifecycle.** If the harness lacks both delivery mechanisms or verification fails, record that in
  `log.md`, run the sampler as a plain background process, and rely on `check` at launches and boundaries (never poll on
  a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Log the monitor handles, paths,
  and mechanism, and carry watchdog state in handoffs. On resume, if the status file's heartbeat is still fresh, stop
  the earlier session's monitors (via logged handles or the status file's `pid`) before starting yours, ignore callbacks
  from runs you did not arm, and run `check` before the first launch. Stop owned monitors when the plan closes.

## Goal and acceptance criteria

Pin a compact, live tab-closing summary strip directly between the `more lines` overflow cue (`MoreBelow`) and the
**Allow / Always allow / Deny** answer bar on agent Stop approval cards, so scrolling down to read permission grant
notes never hides a live change from zero-tab protection to closing open tabs. Keep the existing body rows (including
the **Tab check** fact row) intact, and in a viewport too short to pin (`place.scrolls == true`), keep the summary
directly above the answer bar and scroll it into view once (without moving focus) on any Stop tab-status change.

### Acceptance criteria

1. **Pinned live tab-closing summary on Stop approval cards:**
   - Every agent Stop approval card shows a compact live tab-closing summary strip directly between `MoreBelow` and
     `answer_bar` (inside the card's measured pinned footer `measured(..., measure.answers)`, never on non-Stop cards).
   - Keep the existing body fact rows (`Status`, `Open terminal tabs`, `What Stop does`, and `Tab check`) intact.
   - All five tab-reading states render accurately and update live whenever `StopFacts` (`open_tabs: Option<u32>`,
     `stale: bool`) changes:
     1. `open_tabs == Some(0), stale == false` — neutral tint (`bg_1` / `fg_0`):
        `0 open terminal tabs — Stop will refuse if any tab is open.`
     2. `open_tabs == Some(0), stale == true` — neutral tint:
        `0 open terminal tabs (last known) — Stop will refuse if any tab is open.`
     3. `open_tabs == Some(n)` (`n >= 1`), `stale == false` — amber warning tint (`warn_badge_bg` / `warn` /
        `warn_border`): `1 open terminal tab — Stop will close all open tabs.` (singular) /
        `<n> open terminal tabs — Stop will close all open tabs.` (plural).
     4. `open_tabs == Some(n)` (`n >= 1`), `stale == true` — amber warning tint:
        `<n> open terminal tab(s) (last known) — Stop will close all open tabs.`
     5. `open_tabs == None` (including `facts == None`) — amber warning tint:
        `Open terminal tabs unavailable — Stop will close all open tabs.`
   - When the card body is scrolled down (e.g., pressing `End` to read Always-allow grant notes), the pinned summary
     remains visible directly above `answer_bar` and reflects a live `0 -> 1` or `0 -> unavailable` update before the
     700 ms answer pause finishes (`R-4VRJV`, `R-6DGH0`).
   - The pinned summary's height counts toward `CardMeasure::pinned()` (`R-AVDHZ`, `R-83KZX`). At ordinary widths
     (650×500 and above), changing between `(1, false)`, `(2, false)`, and `(2, true)` does not wrap to a different
     height or move `answer_bar` (`stop_facts_pause_every_answer_without_moving_the_bar` stays green). Narrow widths
     (`<= 420 px`) wrap cleanly inside the card without clipping `answer_bar` (`R-ZT5HP`).
2. **Tiny-viewport behavior (`place.scrolls == true`, Option A1):**
   - When the viewport is too short for the pinned parts (`place.scrolls == true`, `R-AVDHZ`), the summary stays
     directly above the answer bar in the whole-region scroll flow and the region scrolls to reveal it **once** (without
     moving keyboard focus, `R-1AA63`, `R-GF2M4`) on **any Stop tab-status change** (any change to
     `(open_tabs: Option<u32>, stale: bool)`), after which the user can scroll away.
   - Resizing an open card into a tiny viewport without a `(open_tabs, stale)` change does not trigger a spurious
     scroll, and `StopStatus`-only changes (with unchanged `(open_tabs, stale)`) do not scroll the tiny viewport.
   - Use drawn bounds capture on the summary strip + `pub(crate) focus::scroll_into_view` on `window.defer` after draw
     (never `region_scroll.scroll_to_item`, never calling `notify()` during prepaint per `R-6A4K7`, and never adding a
     synthetic `FocusHandle` to the non-focusable label).
3. **Accessibility, goldens, specs, and triage bookkeeping:**
   - The summary uses a card-scoped element ID pairing component and card ID (`R-SAMRN`), `Role::Label`, and
     `aria_label` holding the full summary text in reading order before `Allow`, without triggering a live announcement
     (`R-R6TZG`, `R-AMCX3`).
   - Refresh and publish `crates/gui/farhelm-gui/tests/goldens.txt` for `terminal-covered-link` (after inspecting the
     rendered diff image, keeping `R-B0G0D` link-disclosure occlusion green).
   - Update `CONTRACT/agent-cli-approvals.md` (`R-ZGZWJ`, `R-AVDHZ`), `CONTRACT/agent-cli-core.md` (`R-1K60C`),
     `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` (`R-P3E9Z`, `R-83KZX`), `spec-lore/HISTORY.md` (`R-SMCM7`), and
     `enforced_by` on `R-ZGZWJ` / `R-1K60C` with the new scrolled-Stop-card test name(s).
   - Remove `review_feedback_queue/trailing-stop-card-drop-zero-tab.md` and its `review_feedback_queue/INDEX.md` entry,
     move the `TRIAGE_OUTCOMES.md` entry (with final `Execution` recording change ID, bookmark, and PR URL) to the end
     of `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a changelog fragment under `releasing/changelog.d/`.

## Decisions already made

Do not silently reverse any of these settled decisions:

1. **`trailing-stop-card-drop-zero-tab.md` (`TRIAGE_OUTCOMES.md`, 2026-12-28, `fix spec+code`):**
   - Decision: Maintainer chose "Pin a live tab-closing summary beside the answer buttons" (`fix spec+code`) on
     2026-12-28. Update `CONTRACT/agent-cli-approvals.md` R-ZGZWJ and `CONTRACT/agent-cli-core.md` R-1K60C.
   - Completion criteria: Pin a compact live tab-closing summary directly above the **Deny / Allow / Always allow**
     answer bar on Stop approval cards showing the current tab status (current, last-known, or unavailable) and whether
     Stop will close all open tabs or refuse if any tab is open, scrolling it into view if the window is too short to
     pin. Update R-ZGZWJ / R-1K60C and add tests covering a scrolled Stop card when a tab opens from 0 to 1.
2. **Mockup layout, tone, and body rows (planning questions page, 2026-12-29):**
   - Approved full-width strip directly between the `more lines` cue (`MoreBelow`) and the **Allow / Always allow /
     Deny** answer bar: neutral tint for 0 tabs (current or last known) and amber warning tint for 1+ tabs or
     unavailable.
   - Keep the existing body **Tab check** fact row alongside `Status`, `Open terminal tabs`, and `What Stop does`.
3. **Tiny-viewport scroll behavior (planning questions page, 2026-12-29 — Option A1, confirmed for `R-ZGZWJ` and
   `R-1K60C`):**
   - When `place.scrolls == true`, keep the summary directly above the answer bar and scroll it into view **once**
     (without moving keyboard focus) on **any tab-status change** (any change to `(open_tabs, stale)`), after which the
     user can scroll away.
4. **Execution mode, review gate, and release note (planning questions page, 2026-12-29):**
   - `no-workhorse` mode (explicitly stopping `scode-galaxy-brain` if active); per-PR review gate Option 1 (single
     fresh-context `opus` agent at `high` effort with the general charter; no per-PR spec-compliance review); release
     note `No release note needed.`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** `TRIAGE_OUTCOMES.md` entry `trailing-stop-card-drop-zero-tab.md` (2026-12-28)
  and the 2026-12-29 planning-page confirmations (approved neutral/amber strip mockup, keeping the body `Tab check` row,
  and Option A1 one-shot scroll-without-focus-change on any tab-status change in tiny viewports for `R-ZGZWJ` and
  `R-1K60C`).
- **Binding repository constraints:** `AGENTS.md` (Conventional Commits, Changelog fragments, Tests and validation),
  `plans/AGENTS.md`, `plans/.agents/executing.md`, `review_feedback_queue/.agents/execute-outcomes.md` (single PR per
  outcome; do not split `fix spec+code`), `website/AGENTS.md` ("Regular changes do not edit docs pages"), and the rules
  in `## Spec compliance` (notably `R-ZGZWJ`, `R-AVDHZ`, `R-1K60C`, `R-4VRJV`, `R-6DGH0`, `R-P3E9Z`, `R-83KZX`,
  `R-R6TZG`, `R-AMCX3`, `R-1AA63`, `R-GF2M4`, `R-3ZXYP`, `R-6A4K7`, `R-SAMRN`, `R-VE9DD`, `R-ZXHK1`, `R-B0G0D`,
  `R-SMCM7`).
- **Planner-proposed implementation choices (with reasons and reuse analysis):**
  - **Model (`crates/gui/farhelm-gui/src/approvals/model.rs`):** Add a 2-field
    `pub struct StopTabSummary { pub text: String, pub closes_tabs: bool }` and
    `pub stop_tab_summary: Option<StopTabSummary>` on `Card`, built in a helper right beside `stop_facts` so the
    `(open_tabs: Option<u32>, stale: bool)` formatting stays next to the existing body rows (`Status`,
    `Open terminal tabs`, `What Stop does`, `Tab check`).
  - **Rendering (`crates/gui/farhelm-gui/src/approvals/card.rs`):** Render the strip inside the existing
    `measured(..., measure.answers)` column directly between `MoreBelow` and `answer_bar` (keeping `bar_tracker` on
    `answer_bar` alone so any height change on narrow wraps also restarts the 700 ms pause automatically). Use existing
    theme tokens (`bg_1`, `fg_0`, `border_row` for neutral 0-tab state; `warn_badge_bg`, `warn`, `warn_border` for amber
    1+/unavailable state) and `mx(px(-12.)) px(px(12.))` full-bleed inside card padding, matching `answer_bar`. Do
    **not** generalize `components::Banner`, which serves a different contract (`TEXT_MD`, red/neutral top-of-surface
    bar, button slots, no `Role`/`aria_label`). Update `CardMeasure` doc comments to cite `R-ZGZWJ` / `R-83KZX`.
  - **Tiny-viewport one-shot reveal (`crates/gui/farhelm-gui/src/approvals/region.rs` and
    `crates/gui/farhelm-gui/src/focus.rs`):**
    - Track `last_stop_tabs: Option<(Option<u32>, bool)>` (using `u32`, matching `StopFacts.open_tabs: Option<u32>`) and
      a `reveal_stop_summary: bool` flag on `OpenCard`. On every Stop card render, set `reveal_stop_summary = true`
      unconditionally whenever `last_stop_tabs` already held `Some(prev)` and `prev != current`, then update
      `last_stop_tabs = Some(current)`. If `reveal_stop_summary` is true and `place.scrolls` is true, capture the
      strip's drawn window bounds in its `canvas` prepaint callback and reveal it once via `focus::scroll_into_view`
      inside `window.defer` (calling `window.refresh()` only when the returned shift is nonzero) and clear
      `reveal_stop_summary = false`. If `reveal_stop_summary` is true while `place.scrolls` is false, defer clearing it
      to `window.defer` (after prepaint's `height_tracker` updates `self.pinned`) only when
      `viewport >= self.pinned.total(occupants).ceil()`; if the updated summary's wrapped height or initial measurement
      pushed `pinned` past `viewport`, keep `reveal_stop_summary = true` so the `R-83KZX` settle frame
      (`place.scrolls == true`) scrolls it into view once. Resizing an open card into a tiny viewport without a
      `(open_tabs, stale)` change still never sets `reveal_stop_summary`. Keep this separate from `Arming::stop`, which
      also fires on `StopStatus`-only changes.
    - Do **not** use `region_scroll.scroll_to_item` (the summary strip is nested inside
      `approval-card-slot -> card -> footer`, not a direct child of `approval-region`) and do **not** attach a synthetic
      `FocusHandle` to the `Role::Label` strip. Instead, capture the strip's drawn window bounds with a lightweight
      `canvas` bounds tracker, expose `pub(crate) fn scroll_into_view` in `crates/gui/farhelm-gui/src/focus.rs` to reuse
      its existing vertical clamping and tall-target math without copying it, and apply the one-shot scroll to
      `region_scroll` inside `window.defer` after draw (respecting `R-6A4K7` and never moving keyboard focus per
      `R-1AA63` / `R-GF2M4`). Update `region.rs`'s `bar_tracker` doc comment so it stays accurate for Stop cards.

### Single PR steps: `plan/stop-card-pinned-tab-summary/01-stop-card-pinned-tab-summary`

Executes `trailing-stop-card-drop-zero-tab.md`.

1. **Model & card layout:**
   - Add `StopTabSummary { pub text: String, pub closes_tabs: bool }` and `pub stop_tab_summary: Option<StopTabSummary>`
     on `Card` in `crates/gui/farhelm-gui/src/approvals/model.rs`, handling all five
     `(open_tabs: Option<u32>, stale: bool)` states (including `facts == None`) and returning `None` for non-Stop cards.
     Keep all four body rows (`Status`, `Open terminal tabs`, `What Stop does`, `Tab check`) intact.
   - Render the full-width strip in `crates/gui/farhelm-gui/src/approvals/card.rs` inside
     `measured(..., measure.answers)` between `MoreBelow` and `answer_bar`, with neutral vs amber theme tokens,
     card-scoped element ID (`R-SAMRN`), `Role::Label`, `aria_label` matching the displayed text (`R-R6TZG`, `R-AMCX3`),
     and bounds capture when a reveal is pending. Keep `bar_tracker` on `answer_bar` only.
2. **Tiny-viewport one-shot reveal:**
   - Expose `pub(crate) scroll_into_view` in `crates/gui/farhelm-gui/src/focus.rs`.
   - In `crates/gui/farhelm-gui/src/approvals/region.rs`, track `last_stop_tabs: Option<(Option<u32>, bool)>` and
     `reveal_stop_summary: bool` on `OpenCard`: set `reveal_stop_summary = true` unconditionally on any
     `(open_tabs, stale)` change from a prior `Some(prev)` reading; when `place.scrolls` is true, reveal the strip's
     drawn bounds via `focus::scroll_into_view` inside `window.defer` (refreshing only on nonzero shift) once without
     moving focus and clear `reveal_stop_summary`; when `place.scrolls` is false, clear `reveal_stop_summary` in
     `window.defer` only after prepaint confirms `viewport >= self.pinned.total(occupants).ceil()` so changes that wrap
     the summary strip past `viewport` or arrive before initial `pinned` height settles still reveal on the `R-83KZX`
     settle frame while preserving the no-scroll-on-resize invariant. Update the `bar_tracker` and `CardMeasure`
     comments.
3. **Tests and golden refresh:**
   - `crates/gui/farhelm-gui/src/approvals/model_tests.rs`: cover all five `StopTabSummary` states (`Some(0)`
     current/stale, `Some(1)` singular, `Some(2)` plural current/stale, `None` unavailable, `facts: None`) and `None` on
     non-Stop cards.
   - `crates/gui/farhelm-gui/src/approvals/card_tests.rs`: verify card-scoped element ID, `Role::Label`, `aria_label`,
     and reading order before `Allow` on narrow and wide Stop cards.
   - `crates/gui/farhelm-gui/src/approvals/region_tests.rs`:
     - Scrolled Stop card test (`with_real_text_system`, `R-VE9DD`): open Stop card with `open_tabs: Some(0)`, press
       `End` to scroll `Open terminal tabs` and `Tab check` above the body viewport; verify the pinned summary stays
       visible above `Allow` showing zero-tab refusal; push `open_tabs: Some(1)`; verify immediate summary update above
       `Allow`, 700 ms pause (`R-4VRJV`), pre-pause press ignored, and post-pause+presentation `Allow` sends no
       `NoOpenTabs` guard.
     - Tiny-viewport (`place.scrolls == true`) test (e.g., 48 px viewport height where `Allow` is visible and the strip
       above it is clipped off the top): push `0 -> 1` (and stale-flag change), verify the strip scrolls into view once
       without moving keyboard focus (`R-1AA63`, `R-GF2M4`), verify resizing into a tiny pane without a tab-status
       change does not scroll, and verify `StopStatus`-only changes do not scroll.
     - Settle-frame boundary test (`with_real_text_system`, `R-VE9DD`): in a narrow, short window where
       `open_tabs: Some(0), stale: false` fits inside `viewport` (`place.scrolls == false`), push
       `(Some(2), stale: true)` so the wrapped summary pushes `pinned > viewport` (`place.scrolls` flips `false -> true`
       on the `R-83KZX` settle frame), verifying the strip still scrolls into view once without moving focus (`R-ZGZWJ`,
       `R-1K60C`, `R-83KZX`, `R-1AA63`).
     - Narrow-width (`<= 420 px`) Stop card test transitioning `Some(0)` → `(Some(2), stale: true)` verifying clean
       wrapping without clipping `answer_bar` (`R-ZT5HP`, `R-83KZX`) and answer re-arming (`R-4VRJV`, `R-6DGH0`).
     - Verify existing `stop_facts_pause_every_answer_without_moving_the_bar` and
       `a_real_approval_card_covering_the_link_panel_refuses_the_click` stay green.
   - Refresh `crates/gui/farhelm-gui/tests/goldens.txt` for `terminal-covered-link`
     (`scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`, inspecting the rendered diff image).
4. **Specs, history, triage bookkeeping, and changelog fragment:**
   - Update `CONTRACT/agent-cli-approvals.md` (`R-ZGZWJ`, `R-AVDHZ`, adding new `enforced_by` test name(s) on
     `R-ZGZWJ`), `CONTRACT/agent-cli-core.md` (`R-1K60C`, adding new `enforced_by` test name(s)),
     `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` (`R-P3E9Z`, `R-83KZX`), and `spec-lore/HISTORY.md` (`R-SMCM7`
     dated line for `R-ZGZWJ, R-1K60C`).
   - Remove `review_feedback_queue/trailing-stop-card-drop-zero-tab.md` and its `review_feedback_queue/INDEX.md` entry;
     graduate the `TRIAGE_OUTCOMES.md` entry (recording change ID, bookmark, and PR URL) to the end of
     `TRIAGE_OUTCOMES_ARCHIVE.md`; add a changelog fragment under `releasing/changelog.d/`.

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`.agents/test-authoring.md` (supplying `.agents/test-authoring.md` verbatim to the per-PR reviewer when tests change):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'approvals and covered-link tests' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-gui --lib -E 'test(/^approvals::/) | test(/covering_the_link_panel/)'`
- `python3 scripts/record-test-run.py --runner custom --kind development --selection 'GUI golden check for terminal-covered-link' -- python3 scripts/check-gui-goldens.py`
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
- `python3 -B scripts/spec-for check`
- `python3 releasing/check-changelog.py format`
- `dprint check` on touched Markdown/JSON files

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, generalizing `components::Banner`,
adding synthetic focus handles in `focus.rs`, or changing wire `StopGuard` / `StopFacts` shapes), run a fresh-context
review at your own model and effort using this exact charter:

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
necessary, and what simpler alternative was ruled out). A close reuse-versus-duplication call that stays within agreed
scope is a routine fork: decide it after reassessment and log it as `DECISION`. Repeated corrective reviews of the same
component also require reassessing its necessity before another repair round. Give any same-model sub-agents bounded
units within the outline; unapproved new mechanisms are outside their task, and if discovered mid-unit they leave that
part unimplemented and report the dependency honestly at their checkpoint rather than building it.

## PR discipline and repository rules

- Use the `jjstack` skill to build the single draft PR on `main@origin` (or on this plan's own open PR when resuming —
  never another plan's PRs, and never rebase mid-run onto `main@origin`; see `plans/.agents/executing.md`, "Executing
  one plan", steps 6, 8, and 11).
- Use bookmark `plan/stop-card-pinned-tab-summary/01-stop-card-pinned-tab-summary`.
- Keep the PR as a draft; never mark ready and never merge. Restructure the PR in place rather than stacking a fixup PR
  on top (including an open PR from an earlier run of this plan).
- Keep the `fix spec+code`, golden refresh, and triage bookkeeping together in the one PR
  (`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes").
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit anything under `plans/` (`plans/AGENTS.md`, "Editing rules").
- Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"); an optional factual pointer note in `website/docs-notes.d/` is fine if a
  non-obvious nuance could otherwise be missed.

## Review gate

Before finishing the PR, run a single fresh-context code review on **`opus`** at **`high`** effort (explicit demand:
Option 1, launched natively or through `scode-harness-shellout`; do not embed harness launch commands here). Supply the
reviewer with this full charter, the executing checkout root (filled in at run time), the commit range or bookmark to
review, the goal's acceptance criteria and settled decisions, `.agents/test-authoring.md` verbatim when tests change,
and the private findings file path:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what the reviewer finds before moving on. Do not commission a per-PR spec-compliance review
(`plans/.agents/executing.md`, "Executing one plan", step 8); the unit of spec-compliance review is the whole finished
plan at step 11.

## Decision logging

Log every major design or implementation decision in `log.md` (inside the `plan/stop-card-pinned-tab-summary` record) as
it happens, prefixed with a scannable `DECISION` label and stating the alternatives considered, so the maintainer can
inspect and revisit them later.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct question, no harness question
tool, no approval prompt, no optional "want me to…?" offer (`plans/AGENTS.md`, "Unattended means no questions").

- Resolve routine implementation forks within agreed scope using the option that best fits the plan, its settled
  decisions, and the specs; log consequential choices as `DECISION`. Remove unnecessary planner-invented machinery if
  the agreed behavior and repository constraints still hold.
- Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that needs the
  maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") cannot be authorized by a review
  finding or decision log: block via `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`).
- Things the maintainer should know and optional follow-ups go into the delivery report as statements.

## Done criterion

The goal is achieved when the draft PR (`plan/stop-card-pinned-tab-summary/01-stop-card-pinned-tab-summary`) exists on
GitHub, has passed its `opus` (`high`) review gate and targeted checks (including golden verification), and satisfies
the latest `## Decisions` entry (if any). Whole-stack spec-compliance review, holistic user-facing text review, and
delivering the report are the executor's closing step (`plans/.agents/executing.md`, "Executing one plan", step 11).

## Spec compliance

### Routing commands

- **Planned paths** (2 shards when `focus.rs` is included — 180.6 KB must-read, 0 KB legacy; 1 shard at 170.7 KB without
  `focus.rs`):
  ```sh
  python3 -B scripts/spec-for crates/gui/farhelm-gui/src/approvals/model.rs crates/gui/farhelm-gui/src/approvals/card.rs crates/gui/farhelm-gui/src/approvals/region.rs crates/gui/farhelm-gui/src/approvals/card_tests.rs crates/gui/farhelm-gui/src/approvals/model_tests.rs crates/gui/farhelm-gui/src/approvals/region_tests.rs crates/gui/farhelm-gui/src/approvals/INTERNALS.md CONTRACT/agent-cli-approvals.md CONTRACT/agent-cli-core.md crates/gui/farhelm-gui/tests/goldens.txt crates/gui/farhelm-gui/src/focus.rs
  ```
- **Affected product parts:** `agent-cli-approvals`, `agent-cli-core`, `destructive-consent` (each via
  `python3 -B scripts/spec-for --part <part>`).

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` (supervisor wire) No; `R-6D400` (terminal/agent host wire) No;
  `R-RDJKN` (release site/web) No; `R-ZM4W8` (persisted state) No; `R-QMPWJ` (running sessions) No; `R-C5698`
  (installer/updater) No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Wire/persisted compatibility or snapshot fixtures: No wire or persisted change; one GUI golden fixture
     (`terminal-covered-link` in `crates/gui/farhelm-gui/tests/goldens.txt`) renders a Stop card and is refreshed and
     inspected in the same PR.
  2. Surviving restart / running session after update: No.
  3. Installer/updater/Mac bundle/release site: No.
  4. CLI surface agents are taught / terminal output: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** — strengthens
     destructive-consent visibility on Stop approval cards. Opened `CONTRACT/agent-cli-approvals.md`,
     `CONTRACT/agent-cli-core.md`, `CONTRACT/destructive-consent.md`,
     `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`, and `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` (all
     routed by `approvals/CONTRACT.md`).
  6. Per-harness or per-provider branch outside `AGENTS.md` Code rules: No.
- **Short UI operations:** Answering an approval card is already serialized and guarded by
  `OpKey::approval(&approval.id)`, `busy` state, the 700 ms `Arming` pause, and `ActionFrame::capture`
  (`shown_before_press`); this change adds no new async operation or overlap.

### Must honor

- `CONTRACT/agent-cli-approvals.md` (`R-6DGH0`, `R-J2DEK`, `R-ZT5HP`, `R-TV19V`, `R-V4DS0`) &
  `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` (`R-4VRJV`, `R-AX2C9`): Restart the 700 ms pause on every
  `StopFacts` or `answer_bar` geometry change (region scrolling aside); keep `bar_tracker` on `answer_bar` alone and
  preserve `stop_facts_pause_every_answer_without_moving_the_bar` geometry at ordinary widths; keep 660 px max width,
  75% cap, Deny apart at right, narrow-pane wrapping, and strictly Farhelm-authored prose around typed tab readings
  (`R-07RYQ`).
- `CONTRACT/agent-cli-core.md` (`R-C5WEG`) & `CONTRACT/session-creation.md` (`R-6PA0Z`): Keep Stop headings and body
  facts program-accurate and the pinned tab summary program-neutral.
- `CONTRACT/destructive-consent.md` (`R-MSEN9`, `R-9BG71`, `R-SBZ3E`, `R-7KJS4`) & `CONTRACT/helm-connection.md`
  (`R-G9KB0`, `R-YT23K`): Keep `ActionFrame::capture`, `shown_before_press`, the 700 ms pause, and
  `StopGuard::NoOpenTabs` derived solely from presented `StopFacts`.
- `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-AMCX3`, `R-1AA63`, `R-GF2M4`, `R-W4PPP`, `R-HHRNV`): Expose the summary
  via `Role::Label` + `aria_label` in reading order before the answer buttons without live announcements, never move
  keyboard focus during live updates or tiny-viewport auto-scroll, and keep keyboard scrolling and macOS restricted-Tab
  behavior intact.
- `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-3ZXYP`, `R-RQADB`) & `crates/gui/farhelm-gui/INTERNALS.md`
  (`R-6A4K7`, `R-VE9DD`, `R-SAMRN`, `R-A9CWW`): Reveal only from drawn bounds after layout via `window.defer` (reusing
  `pub(crate) focus::scroll_into_view`; never `region_scroll.scroll_to_item` on a nested footer child and never
  `notify()` in prepaint), use card-scoped element IDs, and run layout-dependent scrolled Stop tests under
  `with_real_text_system`.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-ZXHK1`) & `crates/gui/farhelm-gui/src/layers/CONTRACT.md`
  (`R-B0G0D`): Use `theme.rs` tokens only, refresh and inspect `terminal-covered-link` in
  `crates/gui/farhelm-gui/tests/goldens.txt`, and keep link-disclosure occlusion intact.
- `INTERNALS.md` (`R-4DGJ9`, `R-SMCM7`, `R-F64VS`): Record the 2026-12-28 triage decision and 2026-12-29 Option A1
  confirmation in `spec-lore/HISTORY.md`.

### Must change

Every edit below is an explicit step in the PR above:

1. **`R-ZGZWJ` (`CONTRACT/agent-cli-approvals.md`)** — _Option A1 tiny-viewport scroll behavior confirmed with the
   maintainer on the 2026-12-29 planning questions page; core pinned summary follows directly from the 2026-12-28
   settled decision_:
   - **Current summary:** "Text boxes shrink to about two lines before the fact list scrolls, and a card with more below
     its visible part says about how many lines directly above the answers (not when the region scrolls as a whole,
     R-AVDHZ); other requests scroll in their own list of about three headers below the card; a late-answer notice stays
     above it. When an answer is refused, as much of the reason as fits comes into view on the card."
   - **Planned new summary:** "Text boxes shrink to about two lines before the fact list scrolls, and a card with more
     below its visible part says about how many lines directly above the answers (not when the region scrolls as a
     whole, R-AVDHZ); Stop cards also pin a compact live tab-closing summary directly above the answers (or keep it
     directly above them and scroll it into view once on a tab-status change when the region scrolls as a whole,
     R-AVDHZ); other requests scroll in their own list of about three headers below the card; a late-answer notice stays
     above it. When an answer is refused, as much of the reason as fits comes into view on the card."
   - **Planned detail update (new paragraph after paragraph 2, plus adjusted paragraph 3):**
     - Add: "A Stop card also pins a compact live tab-closing summary directly above the answer bar, below the line that
       says how much more there is, so scrolling the body never hides whether Stop will close open terminal tabs or
       refuse if any tab is open (R-1K60C). It counts as a pinned part (R-AVDHZ, R-83KZX). When the region scrolls as a
       whole (R-AVDHZ), it stays directly above the answer bar and the region scrolls to reveal it once (without moving
       focus) when the Stop tab status changes; after that the user can scroll away."
     - Update paragraph 3: "The reason stands at the end of the card's text, directly above what is pinned with the
       answers. The card scrolls to it once, when it appears; after that the user can scroll away. When the pinned parts
       leave the text almost no room, little or none of the reason fits, and the line above the answers says that there
       is more. When the region scrolls as a whole (R-AVDHZ), nothing is scrolled for the refusal; the reason appears at
       the end of the card's text, directly above what is pinned with the answers."
2. **`R-1K60C` (`CONTRACT/agent-cli-core.md`)** — _Option A1 tiny-viewport scroll behavior confirmed with the maintainer
   on the 2026-12-29 planning questions page; core pinned summary follows directly from the 2026-12-28 settled
   decision_:
   - **Current summary:** "The Stop heading names the session's main program and all terminal tabs that Stop closes.
     Approval covers even a new run while waiting and requires the same target connection. Show live status and open tab
     count, flag stale or unavailable information and briefly pause answers on changes. If the card shows zero when
     answered, refuse Stop if any tab is open at the check. Explain beside each Always allow offer on a Stop card that
     the zero-tab check covers only this request. A saved permission survives a refused Stop and a later Stop can close
     tabs without asking."
   - **Planned new summary:** "The Stop heading names the session's main program and all terminal tabs that Stop closes.
     Approval covers even a new run while waiting and requires the same target connection. Show live status and open tab
     count, pin a compact live tab-closing summary directly above the answer bar (scrolling it into view once on
     tab-status changes when the window is too short to pin, R-ZGZWJ, R-AVDHZ), flag stale or unavailable information
     and briefly pause answers on changes. If the card shows zero when answered, refuse Stop if any tab is open at the
     check. Explain beside each Always allow offer on a Stop card that the zero-tab check covers only this request. A
     saved permission survives a refused Stop and a later Stop can close tabs without asking."
   - **Planned detail addition (after "update both while the card waits and briefly pause answers when either
     changes."):** "Pin a compact live tab-closing summary directly above the answer bar showing the current,
     last-known, or unavailable tab status and whether Stop will refuse if any tab is open or close all open tabs (or
     keep it directly above the answer bar and scroll it into view once on a tab-status change when the window is too
     short to pin, R-ZGZWJ, R-AVDHZ), so scrolling the card never hides a change in tab protection."
3. **`R-AVDHZ` (`CONTRACT/agent-cli-approvals.md`)** — _follows directly from settled behavior_:
   - **Current detail:** "Too little room means less than the pinned header, the line above the answers (R-ZGZWJ) and
     the answer bar need; the region may then cover the session chrome..."
   - **Planned detail:** Add "the Stop card's tab-closing summary where present," alongside the pinned header, the line
     above the answers (`R-ZGZWJ`), and the answer bar.
4. **`R-P3E9Z` (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`)** — _follows directly from settled behavior_:
   - **Current summary:** "Inside the cap, the card's header, From line and answer bar stay fixed..."
   - **Planned summary:** "Inside the cap, the card's header, From line, overflow line above the answers, Stop
     tab-closing summary (on Stop cards) and answer bar stay fixed while text boxes shrink to two lines before the body
     scrolls; waiting headers scroll in their own list and the late notice sits fixed above the card."
   - **Planned detail:** "Beyond R-ZGZWJ, the From line is among the fixed parts alongside the overflow line, any Stop
     tab-closing summary and the answer bar, and the boxes give way before the body scrolls."
5. **`R-83KZX` (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`)** — _follows directly from settled behavior_:
   - **Current detail:** Mentions only the overflow line above the answers counting toward the minimum fixed height.
   - **Planned detail:** Append "; on Stop cards, the pinned tab-closing summary is measured in the same footer block so
     its wrapped height counts toward the minimum too."
6. **`spec-lore/HISTORY.md` (`R-SMCM7`)** — _follows directly from settled decisions_:
   - Add a dated `## Maintainer-confirmed decisions` line citing `R-ZGZWJ, R-1K60C`,
     `trailing-stop-card-drop-zero-tab.md`, and the 2026-12-29 Option A1 tiny-viewport confirmation.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11, and
handle follow-up edits under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed above
that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
