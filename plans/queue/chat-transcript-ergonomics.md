# Direct-agent transcript reading and copying

Make reading, expanding, navigating, and copying in directly integrated agent conversations (`Antigravity (Farhelm)` and
`Codex (Farhelm)`) behave predictably without losing your place or corrupting copied text.

## Checkout check

This goal runs in the checkout the executing session runs in — the nearest Git worktree or jj workspace containing the
session's working directory (a `.git` file counts as well as a `.git` directory; never walk up to an enclosing checkout
if the nearest one fails). The project identity is GitHub repository `scode/farhelm`: a checkout matches when any of its
remotes points at `scode/farhelm` (comparing host, owner, and name; SSH and HTTPS URLs with or without `.git` both
match).

Before invoking the resume protocol or creating any file (the working log included), confirm that the nearest checkout
matches `scode/farhelm`. If it does not, stop immediately, write nothing, and report that the goal must be started from
a checkout of `scode/farhelm`. Every project file path below is relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, invoke the `agent-resumeable` skill with the plan's working log at
`plan/chat-transcript-ergonomics` (`log.md` in the directory `cargo xtask records path plan/chat-transcript-ergonomics`
prints; never create or look for a log beside the checkout, per `plans/.agents/outside-files.md`, "Files outside the
repository"). If that `log.md` already exists, read it in full and cross-check it against GitHub
(`plan/chat-transcript-ergonomics/*` PRs) and VCS state before resuming where the previous holder left off
(`plans/.agents/executing.md`, "Executing one plan", step 7). If it does not exist, this is a fresh start.

## Goal and acceptance criteria

Resolve the five direct-agent transcript ergonomics findings grouped from `efforts/user-experience-tweaks.md`:

1. **Omit reply age when copying selected rows (`copied-reply-carries-its-age.md`).**
   - Dragging a selection across assistant reply rows and copying (`DirectAgentView::copy_selection`, shared by drag
     copy and copy keys per `R-KJ5VF`) must not append the reply's relative age (`<1m`, `1m`, etc.; `Timing::Reply`) to
     the copied line. A single-line command or fenced code block copied from a reply pastes verbatim without a trailing
     age token. The same filter covers a reply whose first visible row is a table.
   - Reply ages remain visible on screen, on hover, and to assistive technology (`R-3WY57`).
   - Tool elapsed/finished durations (`Timing::ToolStarted`, `Timing::Tool`), turn durations (`Timing::Turn`), approval
     waits (`Timing::Waited`), and settled form ages (`Timing::Settled`) keep their existing copy behavior.
   - Remove `efforts/user-experience-tweaks/copied-reply-carries-its-age.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count at the top of `INDEX.md`) in the PR that
     resolves it.

2. **Preview the last 12 retained lines of failed, cancelled, and running commands
   (`failed-command-preview-shows-start.md`).**
   - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` (`drawer_into` and `Item::Tool`), an open command drawer
     (`ToolKind::Execute`) that has no result yet (running or unfinished, `outcome.is_none()`), failed
     (`Some(ToolOutcome::Failed)`), or was cancelled (`Some(ToolOutcome::Cancelled)`) — excluding user-rejected commands
     (`call.refused`), which never ran — previews the **last** `DRAWER_LINES` (12) **retained** body lines instead of
     the first 12. Remaining title lines still lead the body and notes about shortened content end it; both count toward
     the 12 lines (`R-F20D9`).
   - When such a command's retained body exceeds 12 lines, place the expansion control **above** those 12 tail lines,
     reading `… 1 earlier line` / `… N earlier lines` (appending ` (shortened)` or ` (partial)` when cut, matching the
     existing cue convention). When expanded (`full == true`), place `Show last 12 lines` at the **top** of the drawer
     body (in the same place above) so collapsing back does not require scrolling to the end of hundreds of lines.
   - Update the hover help on an expanded tail-preview collapse control
     (`crates/gui/farhelm-gui/src/direct_agent/view.rs`, which currently hardcodes `"Show only the first 12 lines"`) to
     say `"Show only the last 12 lines"`.
   - As a running command streams additional retained output while open and unexpanded, its 12-line preview shows the
     last 12 retained lines. Which end shows follows the call's current state: when an open running command completes,
     it switches to the first 12 lines with the toggle below; that switch is not new output and must keep the reader's
     visible row anchored in place (`R-Q76YA`), including when the whole body was shown and the toggle moves from the
     top to the bottom (if the toggle itself is the reader's row, the body line next to it holds the place).
   - Completed commands (`Some(ToolOutcome::Completed)`), user-rejected calls (`call.refused`), reads, diffs, patches,
     generic tools, and thoughts keep the existing head preview (first 12 lines, `… N more lines` /
     `Show first 12 lines` below).
   - Keep `ItemRows::toggle` in `Transcript::layout` working when the `FoldKey::Full` row sits at the top of the drawer
     body (not only `rows[start..].last()`), so expand/collapse scroll anchoring survives.
   - Existing link-hold protections (`R-Z6HX9`, `R-NFHM0`) apply to `… N earlier lines` and `Show last 12 lines` just as
     they apply to `… N more lines`.
   - Remove `efforts/user-experience-tweaks/failed-command-preview-shows-start.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves it.

3. **Keep the reader's place when opening work drawers or expanding output at the bottom
   (`showing-more-lines-jumps-to-end.md`).**
   - Clicking to open a work group (`FoldKey::WorkGroup`), an exploration reads/searches group (`FoldKey::Group`), a
     tool call (`FoldKey::Tool`), a thought (`FoldKey::Thought`), or a drawer's full body (`… N more lines` /
     `… N earlier lines`, `FoldKey::Full`) while following the bottom of the transcript must mark the **enclosing work
     group** as being read (`Transcript::inspecting`) and suspend tail-following (`following = false`), keeping the rows
     above the newly shown ones where they are (the first line that `… N more lines` was hiding takes that control's
     place) instead of jumping to the end of the newly expanded content. (Every visible tool call — including refused
     calls — and every thought is a work item inside a work group, and only tools and thoughts use `FoldKey::Full`.)
   - Because inspection tracks the enclosing work group through `Transcript::inspected` (`SlotFolds`), opening and then
     closing an inner drawer (such as a tool call, thought, exploration group, or `Show first/last 12 lines`) does
     **not** end the reading hold on the enclosing work group, and the hold survives snapshots and reconnects using the
     existing identity rematching.
   - Closing the inspected work group (`FoldKey::WorkGroup`), losing its last member to a trim or snapshot, or
     explicitly going to the newest rows (`End` on the transcript or table stop, the `↓ N new lines` pill, sending a
     prompt, `/clear`, or scrolling down to the bottom) ends the reading hold so existing tests
     (`a_fold_at_the_bottom_while_following_keeps_following`, `a_clamp_to_the_exact_bottom_resumes_following`,
     `folding_a_long_output_brings_the_conversation_back_to_the_prompt`) keep passing.
   - Remove `efforts/user-experience-tweaks/showing-more-lines-jumps-to-end.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves it.

4. **Scope reply table Tab stops to tables in view (`transcript-tables-crowd-tab-order.md`).**
   - Only reply tables whose vertical extent intersects the visible transcript viewport — or whose `Copy table` button
     or overflowing-table pan stop currently holds keyboard focus — participate in keyboard Tab order.
   - In a long conversation with many tables scrolled above the viewport, Tab from the controls above the session toward
     the prompt skips offscreen tables without jumping the viewport back through history. When no table is in view,
     Shift+Tab from the prompt moves directly past Transcript without visiting offscreen tables. (If a table is partly
     in view and Shift+Tab focuses its `Copy table` button, revealing that button scrolls to the table's top and may
     legitimately bring an adjacent table into view.)
   - Scrolling an earlier table into view (via the Transcript stop or `Shift+PageUp` from the editor) brings its
     `Copy table` button (when complete) and pan stop (when overflowing) into forward Tab order in reading order
     immediately before Transcript, preserving existing `Left`/`Right` panning and
     `Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End` vertical scrolling (`R-2ZY9Q`), macOS button-skipping (`R-HHRNV`), and
     immediate Tab reach after `End` or new output brings a table into view (no stale-frame miss).
   - While a table's pan stop or `Copy table` button holds focus, scrolling it offscreen (e.g., pressing `Down` or `End`
     on a focused table stop) keeps focus stable until focus moves away; if the focused control genuinely disappears
     because the table now fits, was replaced, or was trimmed, focus still returns to the Transcript stop (`R-7Q1B1`).
   - Keep `Rendering::Whole` and `Rendering::InReachForDriver` identical in `tests/reach.rs`
     (`leaving_out_rows_shows_in_nothing`).
   - Remove `efforts/user-experience-tweaks/transcript-tables-crowd-tab-order.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves it.

5. **Verify reading-place and fold retention across switches within the 5 most recent conversations
   (`session-switch-loses-reading-place.md`).**
   - Switching among the 5 most recently visited direct-agent conversations already keeps the live `DirectAgentView`
     attached (`R-SXBM3`). Per the maintainer's settled decision (`session-switch-beyond-five`), keep this existing
     5-conversation retention unchanged: do **not** add beyond-five fold or reading-place persistence in `drafts.rs` or
     `session_pane.rs`, do **not** raise or weaken `R-SXBM3`'s 5-conversation live-stream cap, and do **not** edit
     `efforts/direct-agent-experience.md` (the planning PR records the post-SQLite follow-up note there).
   - Extend pane-level regression coverage in `crates/gui/farhelm-gui/src/session_pane/tests.rs` proving that switching
     away and back within the 5 most recent conversations preserves both an open fold and a scrolled-up reading offset
     alongside the `↓ N new lines` pill.
   - Remove `efforts/user-experience-tweaks/session-switch-loses-reading-place.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in PR 2.

6. **Clean up the plan's `TODO.md` entry** in PR 2 (the last code PR of the stack; remove the entry assigned to
   `plans/queue/chat-transcript-ergonomics.md`).

## Decisions already made

- **Session switching beyond 5 recent conversations (`session-switch-beyond-five` → keep existing 5-conversation
  retention):** Settled with the maintainer. Keep the existing 5-conversation live retention (`R-SXBM3`) as sufficient
  for now — do **not** implement beyond-five reading-place or fold persistence across eviction, do **not** touch
  `drafts.rs` or `session_pane.rs`, and leave `R-SXBM3`, `R-75PZX`, `R-W4Y0S`, `R-F8PMQ`, and `R-Q76YA`'s reopening
  behavior unchanged. Maintainer reasoning: preserving folds and reading place across more than 5 conversations is
  critical to revisit long-term because the current eviction experience is not acceptable long-term, so it must be
  revisited after SQLite conversation persistence lands under `efforts/direct-agent-experience.md` rather than adding a
  temporary in-memory stopgap now. The planning PR records that follow-up note in `efforts/direct-agent-experience.md`;
  this executor must **not** edit `efforts/direct-agent-experience.md` and must **not** reverse this decision.
- Keep changes strictly scoped to these five direct-agent transcript ergonomics findings; leave unrelated polish (such
  as bare-command copy buttons, character-level selection, scrollbars, transcript search, beyond-five persistence, or
  changing supervisor `clamp_text` cut bounds) out of scope.
- Follow Product Council principles (`product-council/PRINCIPLES.md`): smallest coherent design, reuse existing
  mechanisms rather than inventing parallel stores or keyboard modes.
- Execution mode is **no-workhorse** (executing session's own model and effort; no `scode-galaxy-brain` or
  `scode-model-routing`).
- Per-PR review gate is **Option 1**: a single fresh-context reviewer on `opus` at `high` effort with the general review
  charter below, unless a later `## Decisions` entry overrides it.
- No executor may reverse any settled decision recorded above (`plans/AGENTS.md`, "Editing rules").

## Implementation outline and requirement sources

### Requirement sources

- **User request & triage decisions:** Resolve the five findings assigned to `chat-transcript-ergonomics` from
  `efforts/user-experience-tweaks.md`, keeping `efforts/user-experience-tweaks/` and its `INDEX.md` in step, honoring
  the maintainer's settled `session-switch-beyond-five` (`keep-five`) decision, with no-workhorse execution and an Opus
  High per-PR review gate.
- **Binding repository constraints:**
  - `CONTRACT/global.md` (`R-KJ5VF`)
  - `CONTRACT/direct-agents.md` (`R-Z6HX9`, `R-P2FZ3`, `R-3WY57`, `R-PW8TS`, `R-TVR0D`, `R-0HQSX`, `R-N40W8`)
  - `CONTRACT/session-view.md` (`R-SXBM3`)
  - `CONTRACT/keyboard-focus.md` (`R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-R6TZG`, `R-Y35VV`)
  - `CONTRACT/security.md` (`R-07RYQ`)
  - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-CZFGC`, `R-F20D9`, `R-67S0N`, `R-99F5K`)
  - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-W4Y0S`, `R-Q76YA`, `R-9AFFA`, `R-7Q1B1`, `R-F8PMQ`,
    `R-NZ6AQ`, `R-NFHM0`)
  - `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md` (`R-75PZX`)
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-2ZY9Q`, `R-KNSJK`, `R-4QMTF`)
  - `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-4XB1H`)
  - `INTERNALS.md` (`R-48XTJ` — no per-harness branches outside mapped places; `R-7NVTN` — no startup sweeps/locks)
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules"
  - `website/AGENTS.md`, "Regular changes do not edit docs pages" (do **not** edit user-facing docs pages under
    `website/src/content/docs/` or `scripts/docs-shots/`; optionally leave a brief pointer note in
    `website/docs-notes.d/` noting that `website/src/content/docs/docs/agents/antigravity.md` describes only
    `… N more lines`).
  - `plans/.agents/planning.md` & `efforts/AGENTS.md` (ordinary code plan: leave `efforts/user-experience-tweaks.md` and
    `efforts/direct-agent-experience.md` untouched — do **not** edit `Status:`, direction, existing decisions,
    `## Review of ...`, or add new TODOs; reassess `efforts/user-experience-tweaks.md` in the delivery report).
- **Planner-proposed implementation choices:**
  - Slice the work into 2 bite-sized PRs so each PR pairs its code, spec edits, `spec-lore/` history entries, code-doc
    updates, tests (`enforced_by`), changelog fragment, and effort-finding cleanup.
  - Reuse existing mechanisms cleanly without introducing stale-frame bugs or unnecessary parallel stores:
    - **Copy age exclusion:** Filter `!matches!(time, Timing::Reply(_))` directly in `DirectAgentView::copy_selection`
      (`crates/gui/farhelm-gui/src/direct_agent/view.rs`), leaving `Timing` formatting, `RowCache`, and `copy_table`
      unchanged.
    - **Tail preview for commands:** Parameterize `drawer_into` in
      `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` with `Preview::Head` / `Preview::Tail` chosen by a pure
      helper on `&ToolCall`
      (`call.kind == ToolKind::Execute && !call.refused && matches!(call.outcome, None | Some(ToolOutcome::Failed | ToolOutcome::Cancelled))`),
      reusing `DRAWER_LINES`, `FoldKey::Full`, and existing cue/drawer row construction. Locate `ItemRows::toggle` in
      `Transcript::layout` by finding the `FoldKey::Full(_)` row anywhere in `rows[start..]` (not only `.last()`) and
      adjust `ItemRows.rows` / anchoring so both expand/collapse and a running command completing (moving the toggle
      from top to bottom) keep the reader's row in place (`R-Q76YA`). Update the collapse hover help in `view.rs`
      (`"Show only the last 12 lines"` vs `"Show only the first 12 lines"`).
    - **Opening-click follow suspension:** In `Transcript::toggle` (`transcript.rs`), whenever the user clicks to open
      (`!drawn_open`) a `FoldKey::WorkGroup`, `FoldKey::Group`, `FoldKey::Tool`, `FoldKey::Thought`, or `FoldKey::Full`,
      mark the enclosing work group in `self.inspected` (reusing `work_group` + `SlotFolds`), and in
      `DirectAgentView::toggle_drawer` (`view.rs`) clear `self.following = false` when an opening click sets inspection.
      Closing an inner drawer (`Group`, `Tool`, `Thought`, `Full`) never clears `self.inspected`; only closing the
      inspected `WorkGroup`, losing its last member to a trim/snapshot, or `stop_inspecting()` ends inspection.
    - **Viewport-scoped table Tab stops:** Avoid reading previous-frame `Geometry::places` / `scroll.offset()` during
      render (which misses the first frame and stays stale after `End`, new output, fold, or trim) and note that
      `Button` has no `.tab_stop(...)` method. Instead, prefer **paint-time Tab-stop registration** via a small helper
      in `crates/gui/farhelm-gui/src/focus.rs` extending `focus::tab_position`: keep `split_scroll_stop_on` always
      applied to overflowing tables, pass `&grid.copy.clone().tab_stop(false)` to `Button::focus(...)` (so `Button`
      keeps `ControlKind::Button` and `R-HHRNV` macOS button-skipping without unconditionally registering a stop), and
      register each handle's Tab stop during `paint` only when the table's bounds intersect
      `window.content_mask().bounds` (or when that handle holds focus). That reads the current frame's final scrolled
      bounds with no extra frame and gives identical results under `Rendering::Whole` and `Rendering::InReachForDriver`.
      If a GPUI `TabStopMap` or `content_mask` constraint blocks paint-time registration for either control, fall back
      to `Geometry::first_below` (treating unknown-height tables as in view) paired with a post-layout visibility check
      in `offset_recorder` that defers one `cx.notify()` whenever the visible table set differs from what render used.
    - **Retained-5 session-switch regression test:** Fold the pane-level regression test into PR 2
      (`crates/gui/farhelm-gui/src/session_pane/tests.rs`), proving that switching away and back within the 5 most
      recent conversations keeps an open fold, scrolled-up reading offset, and `↓ N new lines` pill intact under
      existing `R-SXBM3` retention without modifying `session_pane.rs`, `drafts.rs`, or `R-SXBM3`.

### Proposed PR stack

1. **PR 1 (`plan/chat-transcript-ergonomics/01-copy-preview-follow`) —
   `fix: omit reply age from copy, preview command tails, and keep place on expand`**
   - Omit `Timing::Reply(_)` in `DirectAgentView::copy_selection`.
   - Add `Preview::Tail` in `transcript::drawer_into` for commands with no result yet (running or unfinished), failed,
     and cancelled (non-refused) commands; fix `ItemRows::toggle` lookup and completion-transition scroll anchoring in
     `transcript.rs` / `view.rs`; update the collapse hover help in `view.rs`.
   - Mark the enclosing work group in `Transcript::inspected` and clear `self.following` on opening clicks for work
     groups, exploration groups, tool calls, thoughts, and `FoldKey::Full`, keeping inspection intact when closing an
     inner drawer.
   - Update specs with the consolidated summary + detail wording in `### Must change`:
     - `R-Z6HX9` (`CONTRACT/direct-agents.md`),
     - `R-NZ6AQ`, `R-NFHM0`, `R-Q76YA`, and `R-7Q1B1` (click-only list)
       (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`),
     - `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`).
   - Add history entries to `spec-lore/HISTORY.md` (`R-Z6HX9`) and
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (`R-F20D9`, `R-Q76YA`).
   - Update affected code docs (`view.rs` "Selection and copy", "Following the newest rows", and `follow_tail`;
     `transcript.rs` module docs lines 55 & 68 and `drawer_into`), citing rule IDs instead of restating contracts.
   - Update cited copy tests (`a_clock_tick_preserves_the_selection_and_copy_uses_the_displayed_times`,
     `a_drag_across_rows_copies_what_they_show`, plus a reply-starting-with-table assertion) and add tests in
     `direct_agent/transcript.rs`, `direct_agent/tests.rs`, `direct_agent/tests/work.rs`, and
     `direct_agent/tests/bottom.rs` covering tail preview, hover help, running-to-completed anchor preservation with
     whole body shown (including when `Show last 12 lines` is the first row in view), opening inner drawers/more-lines
     at the bottom, and the two nested-fold cases; wire new tests into `enforced_by`.
   - Optionally add a brief factual pointer note in `website/docs-notes.d/` for `antigravity.md`'s `… N more lines`
     mention.
   - Remove `copied-reply-carries-its-age.md`, `failed-command-preview-shows-start.md`, and
     `showing-more-lines-jumps-to-end.md` from `efforts/user-experience-tweaks/` and `INDEX.md` (updating section
     counts).
   - Add changelog fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/chat-transcript-ergonomics/02-viewport-table-tab-stops`) —
   `fix: scope reply table tab stops to tables in view`**
   - Scope `Copy table` and overflowing-table pan stops to tables intersecting the visible viewport or holding focus via
     paint-time registration in `crates/gui/farhelm-gui/src/focus.rs` + `DirectAgentView::table` / `table_tools`
     (falling back to `Geometry::first_below` + `offset_recorder` post-layout check if needed), preserving `R-HHRNV`
     macOS button-skipping and focus stability/return.
   - Update `R-7Q1B1` (summary and detail) and `R-9AFFA` (detail) in
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, add their history entry to
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, and update `view.rs` module docs ("Tables") to cite
     `R-7Q1B1` / `R-9AFFA`.
   - Add multi-table Tab-order tests in `direct_agent/tests/tables.rs` (20-table history skipped from top bar to prompt,
     scrolling a table into view, `End` then `Shift+Tab` immediately reaching a newly visible table, `Down`/`End` on a
     focused table, focus return when a focused table fits/vanishes, and `R-HHRNV` macOS button-skip on `Copy table`),
     verify `tests/reach.rs::leaving_out_rows_shows_in_nothing`, and wire new tests into `enforced_by`.
   - Add pane-level regression test in `crates/gui/farhelm-gui/src/session_pane/tests.rs` proving that switching away
     and back within the 5 most recently visited direct-agent conversations preserves an open fold, a scrolled-up
     reading offset, and the `↓ N new lines` pill under `R-SXBM3` (leaving `R-SXBM3`, `R-75PZX`, `session_pane.rs`, and
     `drafts.rs` unchanged).
   - Remove `transcript-tables-crowd-tab-order.md` and `session-switch-loses-reading-place.md` from
     `efforts/user-experience-tweaks/` and `INDEX.md` (updating section counts).
   - Remove this plan's `TODO.md` entry.
   - Add changelog fragment under `releasing/changelog.d/`.

### Validation

Follow `.agents/test-evidence.md`, `.agents/validation.md` ("Finishing work" and the applicable GUI/Rust/spec/changelog
entries), and `.agents/test-authoring.md` (supplying its full text verbatim to the per-PR reviewer whenever tests
change). Run runtime tests through `python3 scripts/record-test-run.py` (using boats or the SSH test worker when
`cargo xtask records settings` gives them to this slot, per `plans/.agents/outside-files.md`, "The maintainer's
settings"). Narrow targeted `farhelm-gui` test runs covering `direct_agent::`, `focus::`, and `session_pane::`
(including `tests::tables`, `tests::work`, `tests::reach`, `tests::bottom`, and `session_pane::tests`), plus:

- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`),
- `python3 -B scripts/spec-for check`,
- `python3 releasing/check-changelog.py format`,
- `dprint check` on modified Markdown/config files, and
- `python3 -B scripts/todo-picker.py check` on PR 2 after removing the `TODO.md` entry.

If any rendered GUI golden scene changes intentionally (for example a golden that shows a failed command drawer), update
and verify goldens per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", and `.agents/validation.md`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example a new persistence layer, changing the
5-conversation live-stream cap in `R-SXBM3`, inventing a new keyboard modal inside the Transcript stop, or duplicating
existing fold/snapshot/geometry machinery), run a fresh-context review at the executing session's own model and effort
using this exact charter:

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

Supply the request, settled decisions, outline, current diff, and proposed departure (what changed, why it is necessary,
and which simpler alternative was ruled out). A close reuse-versus-duplication call that stays within agreed scope is a
routine fork to decide and log as `DECISION`; a material scope expansion, weakened guarantee, or omitted required
behavior is a block. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Give any same-model sub-agent bounded units within the outline; unapproved new mechanisms stay out
of its task and are reported at its report-back checkpoint.

## Execution mode

This plan runs in **no-workhorse mode**:

- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, stop it — this goal explicitly selects no-workhorse mode.
- Send no unit of your own decomposition to a weaker model or lower effort than your own.
- Sub-agents at your own model and effort are allowed and worth considering when independent investigations or parallel
  implementation units finish sooner without costing quality (using separate worktrees or jj workspaces if concurrent
  writers would conflict, while you own the `jjstack` stack and every PR).
- Launch sub-agents natively where available, or via `$scode-harness-shellout` when the demanded model is not available
  natively.
- The required sub-agents in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the whole-stack spec-compliance review at step 11, and the holistic user-facing text review at
  step 11 on `gemini-4-neon` high via Antigravity), plus the per-PR review gate demanded below and any
  scope-reassessment review, are exempt from any delegation ban.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill with bookmarks
  `plan/chat-transcript-ergonomics/<nn>-<short-name>`.
- Base the stack on `main@origin` (or on this plan's own open `plan/chat-transcript-ergonomics/*` PRs when resuming,
  carefully rebased once at step 6 per `plans/.agents/executing.md`, "Executing one plan"). Never base on another plan's
  PRs, and never rebase onto `main@origin` mid-stack or before delivery.
- Keep PRs bite-sized and free of cross-PR churn: if a later fix corrects an earlier PR in this stack, restructure that
  earlier PR instead of stacking a fixup PR on top.
- PRs stay drafts: never mark a PR ready and never merge. Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits", for every commit message and PR title, and `AGENTS.md`, "Changelog
  fragments", for every PR's fragment under `releasing/changelog.d/` (noting in the fragment body if anything departs
  from `## Release note`, without ever editing `## Release note`).

## Review gate

Before finishing each PR in the stack, run an explicit per-PR review with a **single fresh-context reviewer on `opus` at
`high` effort** (launched natively when running in a harness that offers `opus` high natively, or through
`$scode-harness-shellout` otherwise; do not write shell launch commands here — follow the skill's harness files). Give
the reviewer the checkout root, the PR's commit range or bookmark, a private findings file in your scratch directory,
`.agents/test-authoring.md` verbatim when the PR changes tests, and this complete charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address every valid finding in the PR before moving on. Do **not** run a spec-compliance review or a user-facing text
review per PR (`plans/.agents/executing.md`, "Executing one plan", step 8); both run once for the whole stack at step
11:

- One whole-stack spec-compliance review (`.agents/spec-compliance-review.md`, sharded if routing splits it).
- One holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high`
  effort via Antigravity) because PR 1 adds/changes visible drawer toggle wording (`… N earlier lines`,
  `Show last 12 lines`, hover help).

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-chat-transcript-ergonomics-watchdog.json` in the parent directory of
  the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the `plan/<slug>` record
  directory, per `plans/.agents/outside-files.md`). Pass `--path` for: the executing checkout root (added at run time),
  the user's home directory, the system temporary directory, the directory holding the status file, the executing
  session's scratch directory (added at run time), and any worktree or build directory created on another filesystem
  (restart the sampler with it added). Sample every 60 seconds with the script's default thresholds (filesystem under 5
  GiB free, or under a quarter of its size if smaller than 20 GiB, or under 10% free while under 20 GiB; memory
  including cgroup limit under 10% available while under 4 GiB).
- **Verification:** Once per session before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`; killing the sampler via its
  status-file `pid` reports an exit; `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals), then stop the throwaway runs.
- **Harness wiring:**
  - **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool and
    `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
    observer first, keeping both in step whenever either is restarted or re-armed, then run
    `watchdog check --status <file>`.
  - **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` as two
    separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
    acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, inspect its
    `stdout.log`, and re-arm both.
  - **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run the sampler as a plain
    background process, and run `watchdog check --status <file>` before every new workload launch and at natural
    boundaries (never poll on a timer or lengthen the interval). Missing `deno` is a dead monitor: pause launches until
    it is installed.
- **Acting and lifecycle:** An `ALERT`/`WORSE` or failing `check` pauses new launches until owned worktrees/caches or
  the responsible delegate are cleaned up and `check` passes again (log a blocker if nothing owned can free enough). A
  `STALE`/`ERROR` or monitor exit pauses launches until monitoring is restored (stopping any hung sampler first so two
  never write the status file). Record monitor handles, watched paths, and delivery mechanism in `log.md`, reconcile any
  still-fresh earlier session's sampler on resume, run `check` before the first launch on resume, and stop owned
  monitors when the goal closes.

## Decision logging and unattended fallback

- Log consequential implementation choices in the working log with a scannable `DECISION` label and the alternatives
  considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation — not
  even an optional question, offer, or harness question prompt. Resolve routine forks within agreed scope and log them
  as `DECISION`. If a decision only the maintainer can make blocks progress (such as an unlisted rule change that
  qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", or a material scope change or
  weakened guarantee), push consistent work and block via `plans/.agents/executing.md`, "Executing one plan", step 10.
  Things to know and follow-up ideas go into the delivery report.

## Dependencies

None.

## Done criterion

This goal is done when:

- Both PRs in the linear draft stack exist on GitHub, pass their targeted validation and `opus` `high` per-PR review
  gate, and cleanly resolve all five findings.
- All five finding files under `efforts/user-experience-tweaks/` and their entries (with updated section counts) in
  `efforts/user-experience-tweaks/INDEX.md` are removed in the PRs that resolve them.
- This plan's `TODO.md` entry is removed in PR 2.
- Every settled decision under `## Decisions already made` (and any later `## Decisions` entry) is satisfied.
- Neither `efforts/user-experience-tweaks.md` nor `efforts/direct-agent-experience.md` is edited; the effort
  reassessment and next-step recommendation for `efforts/user-experience-tweaks.md` are included in the delivery report
  (`plans/.agents/executing.md`, step 11).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `CONTRACT/global.md`: `R-KJ5VF` (drag copy and copy keys behave the same).
- `CONTRACT/direct-agents.md`: `R-P2FZ3` (flat terminal-styled transcript, short-transcript bottom alignment, folded
  work groups and inner read/search groups, keep reader's place on surviving content), `R-3WY57` (reply ages displayed
  and exposed on hover/a11y, frozen turn/tool durations), `R-PW8TS` (aligned pipe tables, panning, pinned headings,
  offscreen cells accessible), `R-TVR0D` (all agent/host text escaped), `R-0HQSX` (closed-session transcript viewable
  and draft copyable), `R-N40W8` (whole permission request shown in ask bar, not drawer preview).
- `CONTRACT/session-view.md`: `R-SXBM3` (keep the existing 5-conversation live-attachment retention and release rules
  unchanged per the settled `session-switch-beyond-five` decision).
- `CONTRACT/keyboard-focus.md`: `R-W4PPP` and `R-A06TZ` (every scrollable region reachable by keyboard), `R-HHRNV`
  (macOS button-only Tab reach unchanged), `R-R6TZG` (status and controls exposed to assistive technology), `R-Y35VV`
  (editor keys remain the editor's).
- `CONTRACT/security.md`: `R-07RYQ` (all host text escaped, copies included).
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: `R-CZFGC` (one stream per surface, protection separate from
  recency), `R-67S0N` (escaped host text), `R-99F5K` (full web link disclosure before click).
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: `R-W4Y0S` (manual folds and reading hold survive updates and
  reattachment; lifetime unchanged), `R-F8PMQ` (existing per-UI-session draft/form store unchanged).
- `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`: `R-75PZX` (existing pane parking and visit-order rules
  unchanged).
- `crates/gui/farhelm-gui/src/components/CONTRACT.md`: `R-2ZY9Q` and `R-KNSJK` (table scroll stop splits axes:
  Left/Right pan, other scroll keys scroll the transcript; focused stop stays until focus leaves), `R-4QMTF` (scrolling
  from a control inside).
- `crates/gui/farhelm-gui/src/focus/CONTRACT.md`: `R-4XB1H` (reveal focused controls by the least distance).
- `INTERNALS.md`: `R-48XTJ` (exhaustive per-harness dispatch; no per-harness branches in shared direct-agent code),
  `R-7NVTN` (no new startup sweeps or inter-process locks).

### Must change

None of these seven rule edits meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer": all seven
**follow directly from settled behavior** (none required maintainer confirmation of a rule change). Per the maintainer's
settled decision on `session-switch-beyond-five`, `R-SXBM3`, `R-75PZX`, `R-W4Y0S`, `R-F8PMQ`, and `R-Q76YA`'s reopening
behavior remain unchanged.

1. **`R-Z6HX9`** (`CONTRACT/direct-agents.md`) — _follows directly from settled behavior (PR 1)_
   - Current: Summary says ``"Copying gives what the surface shows, except that a folded row"`` and both summary and
     detail say ``"Selection keeps stats and visible times."``; detail says ``"(including its \``… N more lines\` with
     or without a \`shortened\` or \`partial\` label)"`.
   - Proposed:
     - Summary: replace `"Copying gives what the surface shows, except that a folded row"` with
       `"Copying gives what the surface shows, except that a reply's age is left out, a folded row"`, and replace
       `"Selection keeps stats and visible times."` with
       `"Selection keeps stats and visible times other than a reply's age."`.
     - Detail: replace ``"Selection keeps stats and visible times."`` with
       ``"Selection keeps stats and visible times other than a reply's age."``, and replace ``"(including its \``… N
       more lines\` with or without a \`shortened\` or \`partial\` label)"``with``"(including its \`… N more lines\` or
       \`… N earlier lines\`, with or without a \`shortened\` or \`partial\` label)"`.
     - History: add an entry in `spec-lore/HISTORY.md` saying that a copy leaves out a reply's age, which would
       otherwise end up in a pasted command. It is a second exception to the maintainer's 2026-12-08 "WYSIWYG copy"
       approval, beside the 2026-12-21 one for folded rows. Tool and turn times, approval waits and a settled form's age
       are still copied. Source: the request to resolve `copied-reply-carries-its-age`, in this plan.

2. **`R-NZ6AQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior
   (PR 1)_
   - Current: Summary says `"stats and visible times via tracked clipboard write"` and both summary and detail say
     `"Selection keeps the usual metadata."`; detail says `"plus its stat and visible timing."`.
   - Proposed:
     - Summary: replace `"stats and visible times via tracked clipboard write"` with
       `"stats and visible times other than a reply's age via tracked clipboard write"`, and replace
       `"Selection keeps the usual metadata."` with `"Selection keeps the same stats and times."`.
     - Detail: replace `"plus its stat and visible timing."` with
       `"plus its stat and visible timing, except a reply's age, which would end up in a pasted command."`, and replace
       `"Selection keeps the usual metadata."` with `"Selection keeps the same stats and times."`.

3. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _follows directly from settled behavior
   (PR 1)_
   - Current: Summary says ``"Click to expand or collapse a 12-line preview."``. Detail says
     ``"Every open drawer initially shows up to 12 body lines. Its header wraps to show the title's whole first line. Any remaining title lines lead the body and count toward the 12. Clicking \``…
     N more lines\` (...) shows the whole retained body... The same control returns to the preview."`.
   - Proposed:
     - Summary: replace `"Click to expand or collapse a 12-line preview."` with
       `"Click to expand or collapse a 12-line preview, of the last lines for a command that has no result yet, failed or was cancelled and of the first for everything else, refused commands included."`.
     - Detail: replace from ``"Every open drawer initially shows up to 12 body lines."`` through
       ``"The same control returns to the preview."`` with:
       ``"Every open drawer initially shows up to 12 body lines. Its header wraps to show the title's whole first line. Any remaining title lines lead the body, notes about shortened content end it, and both count toward the 12. A command that has no result yet (also when its agent or turn ended without one), failed or was cancelled shows its last 12 retained lines, with \``…
       N earlier lines\` above them, since how it is going or what went wrong is usually at the end. A command the user
       refused never ran, so like every other drawer it shows the first 12, with \`… N more lines\` below. Either
       control says \`line\` for one and adds \`(shortened)\` or \`(partial)\` for a cut call. Clicking it shows the
       whole retained body, including paths, output and the changed lines of inline edits (R-BGGMT). \`Show last 12
       lines\` in the same place above, or \`Show first 12 lines\` below, returns to the preview. Which end shows
       follows the call's current state, so it changes when an open command succeeds. That is no new output and keeps
       the reader's row in place (R-Q76YA)."`
     - History: add entry in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

4. **`R-NFHM0`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior
   (PR 1)_
   - Current: Detail says ``"any drawer or its \``… N more lines\` (with or without a \`shortened\` or \`partial\`
     label)"`.
   - Proposed: Detail says ``"any drawer or its \``… N more lines\` or \`… N earlier lines\` (with or without a
     \`shortened\` or \`partial\` label)"`. Summary needs no edit (link-hold guarantee stays honored).

5. **`R-Q76YA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior
   (PR 1)_
   - Current: Summary says
     `"Opening a work group suspends following, keeps a short transcript bottom-aligned, holds its header in place through overflow as far as the scroll bounds allow, and keeps a clamp or a short transcript from resuming it, until the user closes the group or goes to the newest rows."`.
     Detail covers only opening a work group.
   - Proposed:
     - Summary: replace that sentence with
       `"Opening a work group, or opening an exploration group, drawer or full body inside one, suspends following, keeps a short transcript bottom-aligned, keeps the rows above the newly shown ones in place through overflow as far as the scroll bounds allow, and keeps a clamp or a short transcript from resuming it, until the user closes the work group or goes to the newest rows."`.
     - Detail: replace the whole paragraph starting ``"Opening a work group clears it too."`` through
       ``"so the pill waits a frame for it."`` with
       ``"Opening a work group, or an exploration group, drawer or full body inside one, clears it too. The user opened it to read it, and following would scroll it away with the next output. The rows above the newly shown ones, a clicked header included, stay at their pixel inset where the transcript is tall enough. A body toggle that moves to the other end of the body is never what is held: the first line that \``…
       N more lines\` was hiding takes that control's place, and if a call's new state moves the toggle while it is the
       reader's row, the body line next to it holds the place. While everything still fits, the transcript stays at the
       bottom, so what opens and what arrives lift them. The first row that doesn't fit leaves the offset at zero, as
       near to their old place as the scroll bounds permit, and from there they stay where they are. From the opening on
       the model knows which work group is being read, by its members and any that join them
       (\`Transcript::inspecting\`), and for as long being found exactly at the bottom sets nothing: the open work can
       end there, or the whole transcript can fit. Only going to the newest rows resumes following: End on the
       transcript's or a table's stop, the pill, sending, \`/clear\`, or a scroll down that reaches the bottom. The
       group stays open then. The editor's End stays the editor's. Closing the work group, or losing its last member to
       a trim or a snapshot, ends the reading, and the rule for the exact bottom applies again. Closing something inside
       it doesn't. Rows that arrive below work the user is reading are new unless they are in sight, which only the
       finished layout can say, so the pill waits a frame for it."`.
     - History: add entry in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

6. **`R-7Q1B1`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior (PR
   1 click-only list; PR 2 table stops)_
   - Current: Summary says
     ``"A reply table's controls come before the transcript in forward Tab order and hand focus back to it when they disappear"``.
     Detail says
     ``"In forward Tab order put table controls in reading order before Transcript, with a named stop for each overflowing table (R-2ZY9Q) and a Copy table button for each complete table."``
     and names ``"the \``… N more lines\` expansion and collapse controls"` in the click-only list.
   - Proposed:
     - PR 1: in the click-only list, replace ``"the \``… N more lines\` expansion and collapse controls"``with``"the \`…
       N more lines\` and \`… N earlier lines\` expansion and collapse controls"`.
     - PR 2: in the summary, replace
       `"A reply table's controls come before the transcript in forward Tab order and hand focus back to it when they disappear"`
       with
       `"The controls of a reply table in view, and a focused one until focus leaves it, come before the transcript in forward Tab order and hand focus back to it when they disappear"`.
       In the detail, replace
       `"In forward Tab order put table controls in reading order before Transcript, with a named stop for each overflowing table (R-2ZY9Q) and a Copy table button for each complete table."`
       with
       `"In forward Tab order put the controls of the reply tables in view in reading order before Transcript, with a named stop for each overflowing one (R-2ZY9Q) and a Copy table button for each complete one. A table is in view while any part of it is. A focused control stays a stop until focus leaves it, even once its table is out of view. Scrolling the transcript brings the others into the order."`.
     - History (PR 2): add entry in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (`R-7Q1B1`,
       `R-9AFFA`: a reply table's controls are Tab stops only while the table is in view or the control has focus,
       because a long conversation put a stop or two per table between the top bar and the prompt; the rule had included
       every table without a recorded reason, and the 2026-12-25 `R-9AFFA` choice to always draw a table's tools,
       heading and scrollbar stands).

7. **`R-9AFFA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior
   (PR 2)_
   - Current: Detail says
     `"A table's tools, heading and scrollbar are always drawn, and no other row has a Tab stop, so every one is there in its place (R-7Q1B1)."`.
   - Proposed: Detail says
     `"A table's tools, heading and scrollbar are always drawn, in view or not, and no other row can have a Tab stop, so a focused one is always there in its place (R-7Q1B1)."`.
   - History: paired with `R-7Q1B1` in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No — purely GUI-side presentation, copy, focus, and scroll behavior in `farhelm-gui`;
  no supervisor wire messages, framing, or direct-agent stream format change.
- **`R-6D400` (terminal and agent host wire):** No — does not touch `terminal-host`, `agent-host`, client tags, hello
  negotiation, adoption/replay frames, or checkpoints.
- **`R-RDJKN` (release site and web):** No — does not touch anything fetched from `get.farhelm.io` or `farhelm.io`, or
  the feedback endpoint.
- **`R-ZM4W8` (persisted state):** No — all changes operate on live in-memory view/transcript state only; no schema,
  file format, or persisted default changes.
- **`R-QMPWJ` (running sessions across upgrades):** No — no wire, checkpoint, path, or launch-record compatibility
  changes for older sessions.
- **`R-C5698` (installer and updater layout):** No — does not touch installer, updater, uninstall, Mac bundle, or
  release artifacts.
- **Wire/format/default compatibility across older/newer components:** No.
- **What survives a restart of helm, supervisor, or desktop app / running session after update:** No.
- **Installer/updater layout, Mac bundle, or release site:** No.
- **CLI surface agents are taught or what an agent sees in its terminal:** No.
- **Outbound connection, credential flow, trust decision, or destructive action:** No — escaping (`R-07RYQ`, `R-TVR0D`)
  and link disclosure (`R-99F5K`) are unchanged.
- **Per-harness or per-provider branch outside mapped places (`AGENTS.md`, "Code rules"):** No — applies uniformly to
  all directly integrated agents (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Not applicable — all changes
  operate synchronously on local in-memory transcript/view state with no new async round-trips, I/O operations, or
  overlap machinery.

### Execution-time review

Run the single whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11
(never per PR), applying `.agents/spec-compliance-review.md`, "Repeating a review", to any resulting fixes. Any unlisted
rule change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block (step 10). Verified local text and spec corrections close under Tier 0 and do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
