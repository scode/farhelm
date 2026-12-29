# Improve direct-agent transcript scrollbar, drag stability, table controls, headings, thoughts, and drawer notices

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It fixes eight
reading, navigation, table-control, and drawer-clarity ergonomics issues in directly integrated agent conversations
(`Antigravity (Farhelm)` and `Codex (Farhelm)`) for the `user-experience-tweaks` effort
(`efforts/user-experience-tweaks.md`).

**Executor effort estimate:** `Medium` — eight focused UX fixes across three bite-sized PRs in the direct-agent GUI
(`view.rs`, `transcript.rs`, `grid.rs`) plus a small supervisor `omitted_parts` addition (`acp.rs`, `transcript.rs`),
reusing existing `Scrollbar`, `CopyFeedback`, `Button::reserve_label`, `ReaderAnchor`, `ReplyBlocks`, `pan_table`,
`inline`, and `omitted_parts` machinery with no wire protocol or checkpoint format bumps.

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Dependencies

Wait for these plans to land on `main` first
(`(after chat-transcript-ergonomics.md, prompt-and-form-ergonomics.md, shared-control-feedback.md, chat-backend-diagnostics.md)`):

- `chat-transcript-ergonomics.md` and `prompt-and-form-ergonomics.md` both modify
  `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`,
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, and
  `CONTRACT/direct-agents.md`.
- `shared-control-feedback.md` modifies `crates/gui/farhelm-gui/src/components/CONTRACT.md` (which PR 1 and PR 2 also
  update) and generalizes `Button::reserve_label` to size for the wider of the visible and reserved labels, which PR 2
  uses for `Copy table` confirmation.
- `chat-backend-diagnostics.md` modifies `crates/farhelm-supervisor/src/direct_agent/acp.rs`,
  `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, which PR 3 touches for unshown ACP tool content parts.

## The checkout

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never fall back to an enclosing checkout if the nearest one fails) is
a checkout of `scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host,
owner, and repository name (SSH and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report the mismatch.

## Resume protocol

Right after checkout verification, resolve the plan's working log directory with
`cargo xtask records path plan/chat-transcript-layout-and-copy` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds handoff notes if a later
holder resumes. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists or open `plan/chat-transcript-layout-and-copy/*` PRs exist, read the whole log, the open
  PRs, and any `## Decisions` section appended to this goal file, write the "where this stands" entry, and run the
  required sub-agent resume check per `plans/.agents/executing.md`, "Executing one plan", step 7 before continuing where
  the previous holder left off.
- If neither exists, treat this as a fresh start.

## Execution mode

This plan runs in explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly selected, if `scode-galaxy-brain` is already active when this run starts, stop it before doing dependent
  work.
- Sub-agents at your own model and effort are allowed at your judgment when independent investigations or isolated
  implementation splits finish sooner without costing quality (running concurrent writers in separate worktrees or jj
  workspaces and merging the results back if they would conflict). You still own the `jjstack` stack and every PR.
- Launch sub-agents natively when the demanded model is available natively, or via `$scode-harness-shellout` otherwise.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and delivery reports, whole-stack spec-compliance review at step 11, and the holistic user-facing text
  review at step 11 on `gemini-4-neon` at `high` effort via Antigravity), plus the per-PR review gate demanded below and
  any scope-reassessment review, are exempt from any delegation ban and never routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-chat-transcript-layout-and-copy-watchdog.json` in the parent
  directory of the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the
  `plan/chat-transcript-layout-and-copy` record directory, per `plans/.agents/outside-files.md`, "Files outside the
  repository").
- **Watched paths (`--path` to `sample`):** the root of the executing checkout (added at run time), the user's home
  directory, the system temporary directory, the directory holding the status file, your own scratch directory (added at
  run time), and any worktree or build directory created on another filesystem (restart the sampler with it added).
  Sample every 60 seconds with the script's default alert levels (filesystem under 5 GiB free, or under a quarter of its
  size if smaller than 20 GiB, or under 10% free while under 20 GiB; memory including any cgroup limit under 10%
  available while under 4 GiB).
- **Verification:** Once per session before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`, killing a
  sampler via its status-file `pid` reports an exit, and a sampler with `--stall-after 2` watched by an observer armed
  first delivers `STALE` within two intervals. Stop all throwaway runs afterward.
- **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
  keeping both in step whenever either is re-armed or restarted, then run `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On exit 10, acknowledge
  and arm a fresh observer; on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its
  `stdout.log`, and arm a fresh sampler.
- **Acting, fallback, and lifecycle:** On `ALERT`, `WORSE`, or a failing `check` for resource shortage, pause new
  launches, clean owned build caches/worktrees or stop the responsible workload, and resume only once `check` passes
  (log a blocker if nothing owned can free enough). On `STALE`, `ERROR`, a monitor exit, or a heartbeat/source failure,
  pause launches until monitoring is restored (stopping any hung sampler first so two never write the status file). If
  neither delivery mechanism is available or verification fails, log that, run `sample` as a plain background process,
  and run `watchdog check --status <file>` before every new workload launch and at natural boundaries (missing `deno` is
  a dead monitor pausing launches). Log monitor handles, watched paths, and delivery mechanism in `log.md`, reconcile
  any fresh earlier sampler on resume, and stop owned monitors when the run closes.

## Goal and acceptance criteria

Resolve these eight verified findings from `efforts/user-experience-tweaks.md` (note:
`own-answer-row-names-question-other` and `reads-group-repeats-its-heading` were excluded during triage because they
conflict with existing spec rules or require a maintainer product decision; do not implement them here):

1. **Add a vertical scrollbar and a Jump-to-latest pill to direct-agent conversations (`transcript-has-no-scrollbar.md`
   — PR 1):**
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, add a vertical `components::Scrollbar` (`id`
     `"direct-agent-scrollbar"`, accessible name `"Transcript history"`, hover help matching the terminal scrollbar's
     conventions, `Role::ScrollBar`, non-focusing per `R-0X2W3`, leaving `R-7Q1B1` Tab order unchanged) overlaid
     strictly inside the right-hand padding (`absolute().top_0().bottom_0().right_0().w(px(PANE_PADDING))`), drawn only
     when `!self.inert` and the transcript overflows (`self.scroll.max_offset().y > px(0.)`). Keeping the wrapper at
     `w(px(PANE_PADDING))` (8 px) keeps the scrollbar's hit area completely clear of full-width links, row timestamps,
     the right edge of wide tables' `→` arrows, and the floating pill (which sits at `right(px(PANE_PADDING))`).
   - Show the slider while the pointer is over the transcript (`pointer_over`), while scrolling (for `SCROLLBAR_HOLD`,
     800 ms, via `ticker::after`, matching `terminal/attached.rs`), and while dragging (`Scrollbar` keeps itself shown
     while dragged). Start the 800 ms hold from one place whenever the user moves the scroll offset — in `follow_tail`
     when `offset != last` (covering wheel, keyboard, and scrollbar scrolls) and on `ScrollbarEvent::Released` — never
     when `scroll_to_bottom()` follows new output.
   - Feed `ScrollbarLines` from `self.scroll` in whole pixels, rounded as `table_rail` does so that the bar's own end is
     never short of the transcript's (`visible = floor(view_height)`, `total = ceil(view_height + max_offset.y)`,
     `top = round((-offset.y).clamp(0, max_offset.y))`). In `on_scroll`:
     - On `ScrollbarEvent::Scroll(top)` (guarded on `!view.inert && view.links.is_drawn()`): only call
       `view.scroll.set_offset(point(px(0.), -px(top).min(view.scroll.max_offset().y)))`, `hold_scrollbar(cx)`, and
       `cx.notify()`. Do **not** assign `view.following` or call `view.transcript.stop_inspecting()` here —
       `follow_tail` already derives `following` and calls `stop_inspecting()` from the actual change in offset, so
       pressing the slider without moving it while inspecting open work ending at the bottom cannot falsely resume
       following (`R-Q76YA`).
     - On `ScrollbarEvent::Released`: call `hold_scrollbar(cx)` and `cx.notify()`.
   - In `offset_recorder`, defer a redraw **only** when scrollability flips between scrollable and non-scrollable
     (`(max_offset.y > px(0.)) != prev_scrollable`), or when `scrolled_up` computed from the offsets after layout
     differs from the value this frame drew with — never on every `max_offset.y` growth during streaming — so the
     scrollbar appears on first overflow and `↓ Latest` updates immediately after opening or closing work without
     doubling streaming frames.
   - Extend the existing `NEW_LINES_ID` floating pill at the bottom right of the transcript (keeping it at
     `right(px(PANE_PADDING))` above the scrollbar in paint order so existing click-through tests such as
     `repeated_upload_dismiss_clicks_leave_the_chat_scrolled_up` remain intact): show it whenever
     `!self.inert && !self.following && (new_lines > 0 || scrolled_up)`, where `scrolled_up` is
     `max_offset.y > px(0.) && offset > bottom + FOLLOW_SLACK`. When `new_lines == 0`, label the pill `"↓ Latest"` (with
     the same `"Jump to latest output"` hover help and `show_newest` click handler); when `new_lines > 0`, keep
     `"↓ 1 new line"` / `"↓ N new lines"`. Do not show the pill when inspecting open work at the exact bottom with
     `new_lines == 0`, and never draw it while inert (`R-40VYY`). Verify focus lands somewhere useful (`R-8GH0R`,
     `R-S0XCJ`) when a focused pill disappears at the bottom.
   - Check and update existing `h.pill()` assertions across `tests.rs`, `tests/bottom.rs`, `tests/strip.rs` (including
     `reading_back_while_the_agent_writes_leaves_the_draft_alone`), `tests/work.rs`, and `tests/tables.rs` wherever
     scrolled-up states with zero new lines previously asserted `None` and now expect `Some("↓ Latest")`. Add tests
     confirming that pressing the slider without moving it while inspecting open work at the bottom leaves `following`
     false, that clicking the right edge of a full-width row/link still hits the row rather than the scrollbar, and that
     the scrollbar's hover help is drawn left of the bar (`R-E70HJ`).

2. **Pause tail-following while dragging a selection in an overflowing transcript (`following-moves-text-during-drag.md`
   — PR 1):**
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, compute one `tailing` flag per frame:
     `let tailing = self.following && !self.selection.is_some_and(|s| s.dragging);`.
   - Use `tailing` consistently across `follow_tail` and `reach`:
     - In `follow_tail`: when `!tailing`, compute `ReaderAnchor` (the same way `!self.following` does) so rows under the
       pointer stay anchored in place in an overflowing transcript as new output arrives below (matching
       `Tables::lay_out`'s `holds_on()` column freeze under `R-PW8TS`). Note that a transcript shorter than the viewport
       has no scroll offset to hold and still lifts as new output takes from the leading space (`R-P2FZ3`).
     - In `follow_tail`: run `self.scroll.scroll_to_bottom()` **and** `self.seen_end = self.appended(rows)` only when
       `tailing` is true. Skipping `seen_end` while dragging ensures that if output arrives during a drag and the user
       scrolls up before releasing, all lines that arrived during the drag are counted on `↓ N new lines` (`R-Q76YA`).
     - Keep `self.following` true during the drag unless the user scrolls up (`offset > last`, which clears
       `self.following = false`), and suppress the `↓ N new lines` / `↓ Latest` pill while `self.following` is true so a
       brief press or drag never flashes the pill.
     - In `DirectAgentView::reach`: choose `Look::End` only when `tailing` (or put `Some(anchor) => Look::Row { .. }`
       ahead of `_ if self.following => Look::End`), falling through to `Look::All` if a hold has no anchor yet, so rows
       held under the pointer are never elided as blank space when more than a view's height of output arrives during a
       drag (`R-9AFFA`).
   - When the drag finishes (`select_end`), is cancelled (`cancel_gesture`), or the window deactivates, the next frame
     naturally resumes following if `self.following` is still true (or stays put if the user scrolled up or opened a
     work group/drawer).
   - Add tests in `tests/reach.rs` (under `Rendering::InReachForDriver`: more than two view heights of output arrive
     during a drag and the held row stays drawn at its place) and `tests.rs` (output arrives during a drag, user scrolls
     up before release, and the pill counts every line that arrived).

3. **Show timed confirmation on `Copy table` without shifting layout (`copy-table-gives-no-confirmation.md` — PR 2):**
   - In `crates/gui/farhelm-gui/src/direct_agent/grid.rs`, store `copy_feedback: Entity<CopyFeedback>` on `Held` right
     beside `copy: FocusHandle` (already pruned automatically by `self.held.retain(...)` inside `Tables::lay_out`) and
     pass it through `Grid` to `table_tools` and `copy_table`.
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`table_tools` and `copy_table`), give each table's
     `Copy table` button the 1.5-second `"✓ Copied"` local confirmation (`components::CopyFeedback`, `COPIED`,
     `CONFIRMATION`). Call `feedback.update(cx, |f, cx| f.confirm(&copied, cx))` inside `copy_table` **only** after
     `copy_table` confirms `!self.inert && self.links.is_drawn()`, finds the table in `self.cache`, and writes to the
     clipboard through `write_clipboard`. If the surface is inert, hidden, or the table is no longer found, write
     nothing and do not confirm.
   - Because `Held` is per-table and `Copy table` is drawn only once the table is complete, read plain
     `grid.copy_feedback.read(cx).confirming()` while drawing (no per-frame table text rebuild). Reserve `COPIED` via
     `.reserve_label(COPIED)` so the button keeps the wider of `"Copy table"` and `"✓ Copied"` without shifting the
     table header or neighboring controls. While confirming, switch both the visible label and `aria_label` to `COPIED`
     (`"✓ Copied"`).

4. **Make wide-table scroll arrows clickable (`table-arrows-ignore-clicks.md` — PR 2):**
   - In `DirectAgentView::table_rail` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`), when `more` is true on the
     left (`←`) or right (`→`) arrow:
     - Render it with `Role::Button`, `cursor_pointer()`, and `activate_on_click` (plus mouse-down `prevent_default()` /
       `stop_propagation()` so clicking leaves keyboard focus where it was, with **no Tab stop**, honoring `R-0X2W3` and
       leaving `R-7Q1B1` Tab order unchanged because keyboard users already pan with `Left`/`Right` on the table's split
       scroll stop).
     - Keep `"More columns to the left"` / `"More columns to the right"` as the accessible label and hover help (so
       `R-PW8TS` and existing arrow-help tests remain consistent), and guard the click handler on
       `!view.inert && view.links.is_drawn()`.
     - Clicking pans the table in that direction by `grid.view * 0.75` (signed negative for left, positive for right)
       through `view.tables.pans.stepped(table, now)` and `view.pan_table(table, |at| at + step, window, cx)`.
   - When `more` is false (at that edge of the table), keep the arrow non-interactive, blank, and without hover help as
     today.
   - Add tests in `tests/tables.rs` covering clicking `→` and `←` (including clicking the outer edge of a full-width
     table's `→` arrow while the transcript overflows to verify the scrollbar inside `PANE_PADDING` never intercepts it)
     and verifying `tests/reach.rs::leaving_out_rows_shows_in_nothing`.

5. **Visually distinguish Markdown heading levels within the monospace grid (`heading-levels-look-alike.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, change `heading(line: &str)` to return
     `Option<(u8, &str)>` (preserving heading level `1..=6`) and store it in `Block::Heading(u8)`. Keep `#` markers
     stripped from displayed and copied text (`R-Z6HX9`), keep inline Markdown (`**bold**`, `*italic*`, `` `code` ``,
     links) working inside headings, and keep font size fixed to the terminal grid (`R-Q52B9`).
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, distinguish heading levels cleanly using only existing
     `Tone::Heading` (`theme::TERMINAL.ansi[13]`) and `Tone::Plain` (`theme::TERMINAL.foreground`) tokens (`R-ZXHK1`),
     weight, and spacing above (no bottom border rule and no extra color token):
     - **Level 1 (`#`)**: bold, `Tone::Heading`, larger gap above (`row_gap` at least `px(10.)`).
     - **Level 2 (`##`)**: bold, `Tone::Heading`, moderate gap above (`row_gap` at least `px(6.)`).
     - **Level 3 (`###`)**: bold, `Tone::Plain`, light gap above (`row_gap` at least `px(4.)`).
     - **Levels 4–6 (`####`–`######`)**: regular weight (not forced bold; inline `**...**` still bolds),
       `Tone::Heading`, light gap above (`row_gap` at least `px(2.)`).

6. **Skip blank leading lines and format inline bold/italic/code in thought previews and bodies while keeping fenced
   code literal (`thought-preview-blank-or-raw.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, extract a small shared helper (e.g.
     `has_visible_text(line: &str) -> bool`) for `first_prompt_line`'s `shown_chars` visibility check (where visible
     escapes count as visible and ordinary whitespace does not).
   - In `Item::Thought`, find the index of the first line matching `has_visible_text`. Use that line for the folded
     `thinking: <preview>` header, and start the open drawer's body from the lines following that preview line (leaving
     `""` if every line is blank; keep `count_lines` reporting the thought's line count consistently).
   - Extend `inline` with a `links: bool` option (false for thoughts) so `[label](target)` syntax stays literal in
     thoughts and paths remain unshortened (`R-Z6HX9`, `R-99F5K`), introducing no new Markdown link disclosure surface.
   - Track fenced code blocks across the thought's lines using the existing `ReplyBlocks` state machine (starting from
     line 0 so an opening fence on or before the preview line applies to subsequent body lines): format `Place::Text`
     lines (both preview header and open body rows, adding a `BodyLine::Styled(Vec<Span>)` variant for `drawer_into`)
     with `inline(..., links: false)`, and keep `Place::Fence` and `Place::Code` lines literal (`BodyLine::Plain`) so
     code inside a fenced block (such as `f(**a, **b)`) renders and copies verbatim (`R-Z6HX9`).
   - Add tests verifying blank leading lines are skipped, bold/italic/code format in preview and open body, Markdown
     links stay literal, and `f(**a, **b)` inside a fenced block in a thought renders and copies verbatim.

7. **Explain why earlier transcript history is omitted (`earlier-history-gone-without-reason.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, change the dim `earlier_omitted` marker row from
     `"Earlier transcript not shown"` to `"Earlier messages were omitted to stay within the transcript size limit"`.
     This wording is accurate for both live 2 MiB / 8,192-item trims (host or desktop app) and 1 MiB reattach snapshot
     caps (`R-9AFFA`, `R-PS4ZX`, `R-6A50T`), and makes clear that nothing is folded or waiting to load.
   - Update all existing tests and comments that quote `"Earlier transcript not shown"` in `transcript.rs`, `view.rs`
     (doc comment on `appended`), `tests.rs`, and `tests/bottom.rs`. Do **not** implement disk-backed history loading
     here (that belongs to `efforts/direct-agent-experience.md`).

8. **Mark empty tool drawers truthfully and count unshown ACP tool content parts (`empty-tool-drawer-says-nothing.md` —
   PR 3):**
   - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` (`Item::Tool`), when `open` is true and none of the
     drawer's `body` lines has visible text (using `has_visible_text` across `BodyLine`, so a blank-only text part like
     `ToolBody::Text { text: "" }` also triggers the note instead of showing a blank row; a nonzero `call.omitted_parts`
     already pushes a non-blank `BodyLine::Note`), replace any blank lines with a single indented dim app note row
     (`BodyLine::Note`):
     - `"No details to show yet"` when `call.outcome.is_none()` and the call can still report (`!self.closed()`, not in
       an earlier run before a `RESTART_SEPARATOR` or `Item::Exited`, and no `Item::Gap` or `NoticeKind::OutputLost`
       after `index`).
     - `"No details to show"` when `call.outcome.is_some()`.
     - `"No details received"` when `call.outcome.is_none()` and the agent ended, the connection was lost, a restart
       separated its run, or output was lost after the call before any finish (`R-F20D9`).
     - Using neutral `"details"` wording rather than `"No output"` keeps the note truthful for Codex (Farhelm) calls
       whose image/MCP/subagent content is intentionally withheld (`R-ZE9PQ`) and for calls saved by older builds that
       dropped unshowable parts uncounted. Keep empty tool calls openable so long titles still unwrap and links in cut
       folded titles become clickable on open (`R-F20D9`, `R-Z6HX9`).
   - In `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, add
     `pub(crate) fn fit_body_with_omitted(body: Vec<ToolBody>, extra_omitted: u32, unknown_diffs: bool) -> (Vec<ToolBody>, Option<ToolDiffTotals>, u32)`
     (with `fit_body` delegating with `extra_omitted = 0, unknown_diffs = false`):
     - `omitted` adds `extra_omitted` (saturating).
     - `lost` counts `omitted > 0 || has_truncated_diff(&body)`.
     - When `unknown_diffs` is true, return `None` for `diff_totals` because the supervisor cannot know the whole call's
       diff totals (`R-BGGMT`), so the row shows `partial` instead of `shortened`. Cite `R-BGGMT` in comments rather
       than restating the contract.
   - In `cut_tool_event` (the same file), recount totals from the body only when `*omitted_parts == 0`:
     `totals = diff_totals.or_else(|| if *omitted_parts == 0 { whole_counts(body) } else { None });`. A call that
     already has parts left out but no totals either has no diff or has one that couldn't be counted (`R-BGGMT`), so its
     totals stay absent through the event bound. Cite `R-BGGMT` in the comment and say only that a recount would miss
     the uncounted diff.
   - In `crates/farhelm-supervisor/src/direct_agent/acp.rs` (`tool_body`), count every ACP content part for which
     `body_part` returns `None` (images, terminals, embedded resources, malformed diffs, or unsupported blocks), set
     `unknown_diffs = true` if any unreadable part has `type == "diff"`, and pass both to `fit_body_with_omitted`. That
     reuses the existing `omitted_parts` wire field with zero protocol or checkpoint bump: a screenshot or unsupported
     tool result displays `partial · 1 part not shown` (or `shortened · 1 part not shown` beside whole edits) in its
     header and `"1 part not shown"` in its open drawer, while a malformed diff beside a good diff omits `diff_totals`
     and shows `partial · 1 part not shown`. Counting dropped MCP/dynamic parts in Codex `details` is intentionally left
     out of scope because the finding targets ACP content blocks.
   - Add tests for all three empty-drawer states (running, finished, and agent-ended/gap without finish), a blank-only
     `ToolBody::Text { text: "" }` drawer, an ACP call with one good diff + one malformed diff (`omitted_parts == 1`,
     `diff_totals == None`), an ACP call with one good diff + one image (`omitted_parts == 1`,
     `diff_totals == Some(...)`), and the good-plus-malformed call again with an event past `MAX_EVENT_BYTES` after
     `fit_body_with_omitted` (`omitted_parts >= 1`, `diff_totals == None`), wired into `R-PS4ZX`'s `enforced_by`.

9. **Effort cleanup and TODO removal:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its bullet in
     `efforts/user-experience-tweaks/INDEX.md` (decrementing the **Conversations and agent activity** section count at
     the top of `INDEX.md`) in the PR that fixes it:
     - PR 1: `transcript-has-no-scrollbar.md`, `following-moves-text-during-drag.md`
     - PR 2: `copy-table-gives-no-confirmation.md`, `table-arrows-ignore-clicks.md`
     - PR 3: `heading-levels-look-alike.md`, `thought-preview-blank-or-raw.md`,
       `earlier-history-gone-without-reason.md`, `empty-tool-drawer-says-nothing.md`
   - Remove this plan's `TODO.md` entry in PR 3 (the final code PR).
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan — do not edit `Status:`, direction,
     decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/executing.md`, "Executing one plan", step 11).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"). Add an optional factual pointer note under `website/docs-notes.d/` only
     if a non-obvious gotcha could be missed from the diff and `CONTRACT/`.

## Decisions already made

Do not silently reverse these settled decisions:

1. **Excluded items stay out of scope:** `own-answer-row-names-question-other` (touches `R-K9N6P`/`R-YC4WY`/`R-2TX7X`
   no-field-pairing rule and has an unsettled product fork) and `reads-group-repeats-its-heading` (conflicts with
   maintainer-confirmed 2026-12-23 `R-P2FZ3` two-level grouping and has a live-append/trim fold fork under `R-W4Y0S`)
   are intentionally excluded from this plan.
2. **Reuse existing scrollbar and confirmation components:** Use `components::Scrollbar` (overlaid strictly inside
   `PANE_PADDING` with 800 ms `SCROLLBAR_HOLD` matching terminals, non-focusing per `R-0X2W3`) and per-table
   `components::CopyFeedback` on `Held` + `Button::reserve_label` rather than writing new scrollbar or timer widgets.
3. **Keep empty tool drawers openable with neutral wording:** Show `"No details to show yet"` / `"No details to show"` /
   `"No details received"` inside opened empty drawers instead of removing their disclosure arrows or claiming
   `"No output"`, because `R-F20D9` and `R-Z6HX9` rely on opening any tool row to unwrap truncated titles and enable
   links, and Codex intentionally withholds images and child messages (`R-ZE9PQ`).
4. **Reuse `omitted_parts` for unshown ACP parts:** Report unshown ACP content parts (images, terminals, resources,
   malformed diffs) via the existing `omitted_parts` wire field (omitting `diff_totals` on malformed diffs per
   `R-BGGMT`) rather than adding a new `ToolBody` variant or bumping the protocol. Codex's `details()` stays untouched.
5. **No disk-backed history loading here:** `earlier-history-gone-without-reason` is scoped strictly to truthful wording
   for the `earlier_omitted` row; persistent transcript history belongs to `efforts/direct-agent-experience.md`.
6. **Execution mode and review gate:** Explicit `no-workhorse` mode and per-PR review gate Option 4 (single
   fresh-context agent on `gpt-6.3-astra` at `medium` reasoning effort with the general charter, no skill), unless
   overridden in `## Decisions`.

## Implementation outline and requirement sources

### Requirement sources

- **User request & effort findings:** The eight kept findings under `efforts/user-experience-tweaks/` listed above and
  the settled triage decisions.
- **Binding repository constraints:** `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "Tests
  and validation"), `plans/AGENTS.md` ("Unattended means no questions", "Sub-agents this file requires", "Trivial fixes
  go in the work, not the report", "Editing rules"), `website/AGENTS.md` ("Regular changes do not edit docs pages"), and
  every rule listed under `## Spec compliance`.
- **Planner-proposed implementation choices (with reuse rationale):**
  - **Vertical overlay `Scrollbar` inside `PANE_PADDING` on `DirectAgentView`:** Reuses `components::Scrollbar` with
    `SCROLLBAR_HOLD = 800ms` and `ticker::after` (matching `terminal/attached.rs`) overlaid at `w(px(PANE_PADDING))` so
    narrow 320 px layout tests lose no horizontal budget and full-width links, row times, table `→` arrows, and
    `NEW_LINES_ID` are never intercepted.
  - **Single `tailing = self.following && !dragging` check across `follow_tail` and `reach`:** Reuses `ReaderAnchor` and
    `Look::Row` cleanly so held rows never scroll away, never fall out of reach, and never mark arriving lines as seen.
  - **`Copy table` confirmation on `Held` (`grid.rs`) + `Button::reserve_label`:** Reuses `Held`'s existing per-table
    lifecycle and `CopyFeedback::confirming()` without a separate map, keyed state, or per-frame table text rebuild.
  - **Clickable non-focusing arrows in `table_rail`:** Reuses `activate_on_click`, `pan_table`, and
    `tables.pans.stepped` with `grid.view * 0.75` step size, avoiding new Tab stops (`R-0X2W3`, `R-7Q1B1`).
  - **Heading level differentiation on `Block::Heading(u8)`:** Reuses existing `Tone::Heading` and `Tone::Plain` tokens,
    font weight, and `row_gap` within the monospace grid (`R-Z6HX9`, `R-Q52B9`, `R-ZXHK1`).
  - **Thought inline Markdown via `ReplyBlocks` + `inline(..., links: false)`:** Reuses the existing fence tracker,
    inline Markdown parser, and a shared `has_visible_text` helper from `first_prompt_line` without duplicating fence or
    emphasis parsing or exposing link disclosure in thoughts.
  - **Unshown ACP content parts via `fit_body_with_omitted`:** Reuses `omitted_parts` and `parts_not_shown` end-to-end
    with zero wire or checkpoint format changes while preserving `R-BGGMT` on malformed diffs.

### PR slicing (3 bite-sized draft PRs, linear stack)

1. **PR 1 (`plan/chat-transcript-layout-and-copy/01-scrollbar-and-drag-hold`) —
   `feat: add a chat scrollbar and hold the view while selecting`**
   - Vertical overlay `components::Scrollbar` at `w(px(PANE_PADDING))` with hover/scroll/drag visibility
     (`SCROLLBAR_HOLD = 800ms`, triggered on user-made offset changes and `Released`), `on_scroll` delegating following
     updates to `follow_tail`, and `offset_recorder` deferring a redraw only when scrollability or `scrolled_up`
     changes.
   - `↓ Latest` label on `NEW_LINES_ID` when scrolled up with `new_lines == 0` (hidden at bottom while inspecting work
     with `new_lines == 0`, hidden when inert; verify focus recovery per `R-8GH0R` / `R-S0XCJ`).
   - Single `tailing = self.following && !dragging` check across `follow_tail` (anchor, scroll, `seen_end`) and `reach`
     (`Look::End` vs `Look::Row` / `Look::All`), resuming on release unless scrolled up or inspecting work.
   - Update `CONTRACT/direct-agents.md` (`R-P2FZ3`), `CONTRACT/desktop-chrome-and-ui.md` (`R-E70HJ`),
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-Q76YA`, `R-9AFFA`, `R-7Q1B1` pill and scrollbar),
     `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-QM4AY`, `R-0X2W3` scrollbar), and add lasting-decision
     entries in `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (drag hold +
     `reach` row selection, scrollbar inside `PANE_PADDING`, `↓ Latest` pill) per `### Must change`.
   - Update/add tests across `direct_agent/tests.rs`, `direct_agent/tests/bottom.rs`, `direct_agent/tests/reach.rs`,
     `direct_agent/tests/strip.rs`, `direct_agent/tests/work.rs`, and `direct_agent/tests/tables.rs` (including existing
     `h.pill()` assertions, `Rendering::InReachForDriver` drag-hold coverage, mid-drag scroll-up line counting,
     non-moving scrollbar press while inspecting open work, right-edge link hit testing, and scrollbar hover-help left
     placement per `R-E70HJ`).
   - Remove `transcript-has-no-scrollbar.md` and `following-moves-text-during-drag.md` (+ `INDEX.md` count update); add
     changelog fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/chat-transcript-layout-and-copy/02-table-copy-and-arrows`) —
   `fix: confirm Copy table clicks and make table scroll arrows clickable`**
   - Timed `"✓ Copied"` local confirmation with `.reserve_label(COPIED)` on `Copy table` (`table_tools` / `copy_table`
     in `direct_agent/view.rs`, `copy_feedback: Entity<CopyFeedback>` on `Held` in `grid.rs`).
   - Clickable non-focusing `←` / `→` arrows in `table_rail` panning by `grid.view * 0.75` via `pan_table` +
     `tables.pans.stepped`.
   - Update `CONTRACT/direct-agents.md` (`R-PW8TS`), `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-NZ6AQ`,
     `R-7Q1B1` table arrows), and `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-0X2W3` table arrows) per
     `### Must change`, plus tests in `direct_agent/tests/tables.rs` (including clicking the outer edge of a full-width
     table's `→` arrow while the transcript overflows) and verify `tests/reach.rs::leaving_out_rows_shows_in_nothing`.
   - Remove `copy-table-gives-no-confirmation.md` and `table-arrows-ignore-clicks.md` (+ `INDEX.md` count update); add
     changelog fragment under `releasing/changelog.d/`.

3. **PR 3 (`plan/chat-transcript-layout-and-copy/03-headings-thoughts-and-empty-drawers`) —
   `fix: clarify chat headings, thoughts and empty tool drawers`**
   - `Block::Heading(u8)` level preservation in `direct_agent/transcript.rs` and four-step level styling in
     `direct_agent/view.rs` (H1–H6 using `Tone::Heading`, `Tone::Plain`, weight, and `row_gap`).
   - Shared `has_visible_text` helper, first non-blank thought preview, `ReplyBlocks` fence tracking across thought
     lines, `BodyLine::Styled(Vec<Span>)`, and `inline(..., links: false)` in `direct_agent/transcript.rs` and
     `view.rs`.
   - Clearer `earlier_omitted` row wording (`"Earlier messages were omitted to stay within the transcript size limit"`)
     in `direct_agent/transcript.rs` and updated comments/tests in `transcript.rs`, `view.rs` (`appended`), `tests.rs`,
     and `tests/bottom.rs`.
   - Three-state neutral empty tool drawer notes (`"No details to show yet"`, `"No details to show"`,
     `"No details received"`) based on visible-line check in `direct_agent/transcript.rs`, plus ACP unshown part
     counting and malformed-diff total omission via `fit_body_with_omitted` and the totals guard in `cut_tool_event` in
     `crates/farhelm-supervisor/src/direct_agent/transcript.rs` and `crates/farhelm-supervisor/src/direct_agent/acp.rs`.
   - Update `CONTRACT/direct-agents.md` (`R-Z6HX9`), `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`),
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-PS4ZX`), and add the `R-PS4ZX` history entry in
     `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` per `### Must change`, plus tests in
     `direct_agent/transcript.rs`, `direct_agent/tests.rs`, `direct_agent/tests/bottom.rs`,
     `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, and
     `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`.
   - Remove `heading-levels-look-alike.md`, `thought-preview-blank-or-raw.md`, `earlier-history-gone-without-reason.md`,
     and `empty-tool-drawer-says-nothing.md` (+ `INDEX.md` count update); remove this plan's `TODO.md` entry; add
     changelog fragment under `releasing/changelog.d/`.

### Validation

Choose and report checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`,
`.agents/test-authoring.md` (supplying `.agents/test-authoring.md` verbatim to the per-PR reviewer whenever tests
change), and `.agents/validation.md`, "Finishing work" plus the applicable Rust/GUI/spec/changelog entries (using boats
or the SSH test worker when configured per `plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted runtime tests through `python3 scripts/record-test-run.py`:
  - `farhelm-gui`: `direct_agent::transcript::`, `direct_agent::tests::`, `direct_agent::tests::tables::`,
    `direct_agent::tests::bottom::`, `direct_agent::tests::reach::`, `direct_agent::tests::strip::`,
    `direct_agent::tests::work::`, `components::tests::scrollbar::`.
  - `farhelm-supervisor` (PR 3): `direct_agent::acp::tests::`, `direct_agent::transcript::`.
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`).
- `cargo fmt --all -- --check` and `cargo clippy -p farhelm-gui -p farhelm-supervisor --all-targets -- -D warnings`.
- `python3 -B scripts/spec-for check` and `python3 -B scripts/todo-picker.py check` (on PR 3).
- `python3 releasing/check-changelog.py format` and `dprint check` on touched Markdown files.
- GUI golden check (`scripts/check-gui-goldens.py`, updating `crates/gui/farhelm-gui/tests/goldens.txt` and publishing
  via `scripts/gui-goldens.py publish` per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", if
  rendered direct-agent golden scenes change intentionally due to heading levels, thought formatting, scrollbar, or
  `Copy table` width).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new `ToolBody` wire variant or
protocol bump, implementing disk-backed transcript history, adding Tab stops to table arrows or scrollbars, changing
work-group/exploration-group nesting, modifying Codex `details()`, or duplicating `Scrollbar` / `CopyFeedback` /
Markdown parsing), run a fresh-context review at your own model and effort with this exact charter verbatim:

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
and which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is a routine
fork to decide and log as `DECISION`; a material scope expansion, weakened guarantee, or omitted required behavior is a
block. Repeated corrective reviews of the same component also require reassessing its necessity before another repair
round. Keep any same-model sub-agents on bounded units within the outline; unapproved new mechanisms stay out of their
task and are reported back honestly.

## PR discipline

- Manage the linear stack of three draft PRs with the `jjstack` skill. Set up the base once per
  `plans/.agents/executing.md`, "Executing one plan", step 6 (`main@origin`, or this plan's own open
  `plan/chat-transcript-layout-and-copy/*` PRs on resume — never another plan's PRs). Stay on that base without rebasing
  onto `main@origin` mid-stack or before delivery (steps 6, 8, and 11).
- Use bookmarks `plan/chat-transcript-layout-and-copy/01-scrollbar-and-drag-hold`,
  `plan/chat-transcript-layout-and-copy/02-table-copy-and-arrows`, and
  `plan/chat-transcript-layout-and-copy/03-headings-thoughts-and-empty-drawers`.
- PRs stay drafts: never mark a PR ready and never merge. Restructure an earlier PR in place rather than stacking a
  fixup PR on top. Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits", and `AGENTS.md`, "Changelog fragments".
- Leave `efforts/user-experience-tweaks.md` untouched for plan review; never edit user-facing docs pages under
  `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Review gate

Before finishing each PR in the stack, delegate an independent review of its changes to a **single fresh-context agent
on `gpt-6.3-astra` at `medium` reasoning effort** (Option 4 — explicit demand; no skill, not a swarm). Launch natively
when `gpt-6.3-astra` at `medium` reasoning effort is available natively, or through `$scode-harness-shellout` otherwise;
do not embed a shell launch command here.

Pass the reviewer the root of the executing checkout (filled in at run time), the commit range or bookmark to review,
the relevant goal and acceptance criteria, `.agents/test-authoring.md` verbatim whenever the PR changes tests, a private
findings file in your scratch directory, and this complete charter verbatim:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the supplied private file,
> most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address every valid finding before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not**
run a per-PR spec-compliance review or user-facing text review; both run once for the whole stack at step 11:

- One whole-stack spec-compliance review (`.agents/spec-compliance-review.md`, sharded if routing splits it).
- One holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high`
  effort via Antigravity) because PR 1 and PR 3 add/update visible in-app wording (`↓ Latest`, transcript size-limit
  omission notice, `"No details to show yet"`, `"No details to show"`, `"No details received"`).

## Decision logging and unattended fallback

- Log consequential implementation decisions in `log.md` inside the `plan/chat-transcript-layout-and-copy` record,
  tagged `DECISION` with alternatives considered and rationale.
- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation — no
  direct questions, no harness question prompts, no optional offers, and no confirmation prompts. Decide routine forks
  within agreed scope, log `DECISION`, and continue. If a decision only the maintainer can make blocks progress (such as
  an unlisted rule change qualifying under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", a
  material scope expansion, or a weakened guarantee), push consistent work and block per `plans/.agents/executing.md`,
  "Executing one plan", step 10 (writing and cold-reading the Blocked question per
  `plans/.agents/maintainer-writing.md`, "Writing for the maintainer", and running `queue block`). Things to know,
  effort reassessment notes, and optional follow-ups go into the delivery report as statements.

## Done criterion

This goal is done when all three draft PRs (`plan/chat-transcript-layout-and-copy/01-*` through `03-*`) exist on GitHub
as open draft PRs (not marked ready and not merged), each has passed its `gpt-6.3-astra` (`medium`) per-PR review gate
and required validation checks, all eight kept findings are removed from `efforts/user-experience-tweaks/` and its
`INDEX.md` (with section counts updated), this plan's `TODO.md` entry is removed in PR 3,
`efforts/user-experience-tweaks.md` is left untouched, and any latest `## Decisions` entry is satisfied. Running step
11's whole-stack spec-compliance review, running step 11's holistic user-facing text review, and delivering the report
(with effort reassessment) are the executor's closing steps (`plans/.agents/executing.md`, "Executing one plan", steps
11–12).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Planned paths (3 shards; 303.4 KB must-read specs, 40.9 KB nested legacy):**
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/direct_agent/view.rs \
    crates/gui/farhelm-gui/src/direct_agent/transcript.rs \
    crates/gui/farhelm-gui/src/direct_agent/grid.rs \
    crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md \
    crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md \
    crates/gui/farhelm-gui/src/direct_agent/tests.rs \
    crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs \
    crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs \
    crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs \
    crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs \
    crates/gui/farhelm-gui/src/direct_agent/tests/work.rs \
    crates/gui/farhelm-gui/src/components/CONTRACT.md \
    crates/farhelm-supervisor/src/direct_agent/acp.rs \
    crates/farhelm-supervisor/src/direct_agent/transcript.rs \
    crates/farhelm-supervisor/src/direct_agent/CONTRACT.md \
    crates/farhelm-supervisor/src/direct_agent/acp/tests.rs \
    CONTRACT/direct-agents.md \
    CONTRACT/desktop-chrome-and-ui.md
  ```
- **Affected product parts (1 shard each):**
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part keyboard-focus`
  - `python3 -B scripts/spec-for --part desktop-chrome-and-ui`

### Must honor

- `CONTRACT/global.md`: `R-KJ5VF` (same operation on the same target keeps matching copy semantics), `R-BN9KY` (agent
  output remains untrusted).
- `CONTRACT/security.md`: `R-07RYQ` (all host/agent text remains escaped in display, copies, and accessible names).
- `CONTRACT/durability-and-upgrades.md`: `R-0776A`, `R-JS9B1` (builds sharing one protocol version interoperate),
  `R-W79B6` (no silent loss of stored data).
- `CONTRACT/direct-agents.md`: `R-TVR0D` (every piece of host or agent text escaped), `R-Q52B9` (transcript stays at the
  terminal text size in the monospace grid), `R-3WY57` (reply ages, tool durations, and turn spans unchanged), `R-N40W8`
  and `R-YC4WY` (permission requests and forms unaffected; settled form rows unchanged), `R-0HQSX` (closed-session
  transcript stays viewable), `R-VVYHG` (bounded transcript and output-gap semantics unchanged).
- `CONTRACT/keyboard-focus.md`: `R-W4PPP` and `R-R6TZG` (keyboard scrolling preserved; empty-drawer notes, `↓ Latest`,
  and `✓ Copied` reach assistive technology), `R-HHRNV` (macOS Tab reach unchanged), `R-6V6DF` (repeated Dismiss clicks
  on upload strip still do not accidentally trigger the pill underneath), `R-S0XCJ` (focus returns home when a focused
  pill disappears at the bottom).
- `crates/gui/farhelm-gui/src/focus/CONTRACT.md`: `R-8GH0R` (focus lands somewhere useful when a focused pill disappears
  at the bottom).
- `CONTRACT/desktop-chrome-and-ui.md`: `R-4J7VJ`, `R-01W00`, and `R-G530C` (controls carry hover help and roles, and
  hover help follows the pointer's height along tall controls).
- `crates/gui/farhelm-gui/src/components/CONTRACT.md`: `R-NJES0` (every control has label, hover help, and role),
  `R-CEG08` and `R-665XY` (clickable arrows act through `activate_on_click` and end presses when unavailable), `R-KB6F9`
  (`Copy table` writes through `write_clipboard`), `R-ZXHK1` (colors come only from theme tokens), `R-2HHWP` (800 ms
  scrollbar hold and 1.5 s copy confirmation use `ticker::after`), `R-2ZY9Q` and `R-PQ114` (table split scroll stop
  keeps keyboard panning and press behavior).
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: `R-67S0N` (host-text element escaping preserved in headings,
  thoughts, and drawers), `R-99F5K` (no new Markdown link disclosure added to thoughts; reply link disclosure
  unchanged).
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: `R-Z072P` (reply leading blank line rules unchanged),
  `R-W4Y0S` (two-level work/exploration folds and drawer folds preserved), `R-40VYY` (inert surface keeps no focus and
  draws no scrollbar, no pill, no clickable arrows, no Copy table; with `R-7Q1B1` below), `R-NFHM0` (link hold on
  pan/toggle via `table_moved` and no shortened paths in thoughts).
- `crates/gui/farhelm-gui/INTERNALS.md`: `R-6A4K7` (offset recorder notifies after the frame).
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`: `R-BGGMT` (when `omitted_parts > 0`, preserve `diff_totals` only
  when all of a call's diffs are known; omit totals if any unreadable part is a `diff` and keep them absent through
  `cut_tool_event` and every later cut; zero protocol bump), `R-77XBE` (bodyless events still never carry
  `omitted_parts > 0`), `R-6A50T` (snapshot size-limit truncation semantics unchanged).
- `crates/farhelm-proto/CONTRACT.md`: `R-BHMV9` and `R-AF6SM` (no wire format, field, or protocol version change).
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: `R-2G0T3` (permission requests with unshowable content such
  as images or terminals are still cancelled whole; only drawer `tool_body` counts unshown parts in `omitted_parts`),
  `R-ZE9PQ` (snapshot order and limits unchanged; Codex projection leaves out images and child messages), `R-AE47K`,
  `R-HADPJ` (every checkpoint format stays readable; zero checkpoint format bump).
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`: `R-CR9TC` (driver-specific behavior stays in the ACP
  driver), `R-FTVTY` (stream parts decode tolerantly across builds).
- `INTERNALS.md`: `R-48XTJ` (no per-harness branches in shared code), `R-K9N6P` (only documented ACP content parts are
  read), `R-7NVTN` (no startup sweeps or locks).

### Must change

All twelve spec edits below **follow directly from settled behavior**; none meets `.agents/spec-compliance-review.md`,
"Rules that need the maintainer" (no security boundary, no cross-cutting global principle, and no unsettled product
ambiguity). Merge cleanly with `chat-transcript-ergonomics.md`, `prompt-and-form-ergonomics.md`,
`shared-control-feedback.md`, and `chat-backend-diagnostics.md` once they land on `main` (quoting the landed text for
each rule), record the lasting choices in `spec-lore/`, and wire new tests into each rule's `enforced_by:`.

1. **`R-Q76YA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1) — _follows directly from settled
   behavior_
   - **Current (Summary):**
     `"Follow newest rows via explicit state (bottom/clamp/End/pill/send/`/clear`sets; upward scroll clears); otherwise preserve the reader's row and count appended rows on`↓
     N new
     lines`, excluding replacements, withdrawals, folds, expansion, regrouping, work-group label changes and turn settlement (gaps in detail)."`
   - **Proposed (Summary):**
     `"Follow newest rows via explicit state (bottom/clamp/End/pill/send/`/clear`sets; upward scroll clears), except that an overflowing transcript holds the reader's row while a press that can select rows is down; otherwise preserve the reader's row, offer`↓
     Latest`above the bottom and count appended rows there as`↓ N new
     lines`, excluding replacements, withdrawals, folds, expansion, regrouping, work-group label changes and turn settlement (gaps in detail)."`
   - **Current (Detail):**
     `"Reaching the bottom sets it (a wheel or the scroll keys stopping within a 2 px rounding allowance of it, End)"`
     and
     `"While following, the transcript is scrolled to its bottom on every frame, not only when rows are added, so a streaming reply that grows its last row by wrapping stays in view; otherwise output never moves the reader."`
   - **Proposed (Detail):** Change the parenthetical to
     `"(a wheel, the scrollbar or the scroll keys stopping within a 2 px rounding allowance of it, End)"`. Immediately
     after `"otherwise output never moves the reader."`, add:
     `"The one exception is a press that can select rows: until it ends, an overflowing transcript keeps the reader's row in place, so the selection stays on the text under the pointer, and neither scrolls to the bottom nor marks what arrives as seen. Following resumes at the release, or when the press is cancelled, unless the user scrolled up meanwhile. A short transcript still lifts. The pill stays away while following. Otherwise it shows whenever the reader is above the bottom, as `↓
     Latest` until something new arrives."`

2. **`R-9AFFA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1) — _follows directly from settled
   behavior_
   - **Current (Detail):**
     `"Choose the rows before the layout, from the one place the frame holds still: the end while following, else the reader's row and its inset (R-Q76YA)."`
   - **Proposed (Detail):**
     `"Choose the rows before the layout, from the one place the frame holds still: the end while following, unless a press that can select rows holds the reader's row, else the reader's row and its inset (R-Q76YA)."`

3. **`R-P2FZ3`** (`CONTRACT/direct-agents.md`, PR 1) — _follows directly from settled behavior_
   - **Current (Summary):**
     `"a conversation shorter than the pane standing right above the prompt with the spare space above it (gone once it fills the pane, detail), a 2-cell status gutter,"`
   - **Proposed (Summary):**
     `"a conversation shorter than the pane standing right above the prompt with the spare space above it (gone once it fills the pane, detail), a scrollbar and a button to the newest rows once it overflows (detail), a 2-cell status gutter,"`
   - **Current (Detail):**
     `"Once the conversation fills the pane the space is gone and it scrolls as usual, from its first line to its last."`
   - **Proposed (Detail):** Immediately after `"from its first line to its last."`, add:
     `"It then has a scrollbar like a terminal's, shown while the pointer is over the conversation, for a moment after the user scrolls it and while it is dragged, and a button to the newest rows whenever the reader is above them, which counts the new lines if there are any. While the user drags a selection there, new output doesn't move the text."`

4. **`R-E70HJ`** (`CONTRACT/desktop-chrome-and-ui.md`, PR 1) — _follows directly from settled behavior_
   - **Current (Summary):**
     `"Help appears right of the sidebar divider, left of the terminal history scrollbar, and on the roomier side of an approval's scroll box."`
   - **Proposed (Summary):**
     `"Help appears right of the sidebar divider, left of the history scrollbar of a terminal or a direct agent's chat, and on the roomier side of an approval's scroll box."`
     (No detail text; no history entry needed.)

5. **`R-QM4AY`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 1) — _follows directly from settled behavior_
   - **Current (Summary):** `"The terminal scrollbar shows and hides without a fade (known gap)."`
   - **Proposed (Summary):**
     `"A vertical scrollbar, a terminal's or a direct agent's chat's, shows and hides without a fade (known gap)."`
   - **Current (Detail):** `"so the terminal scrollbar appears and goes without one."`
   - **Proposed (Detail):** `"so these scrollbars appear and go without one."`

6. **`R-0X2W3`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 1 for scrollbar; PR 2 for table arrows) —
   _follows directly from settled behavior_
   - **Current (Summary):**
     `"A pointer control whose action its owner offers by keyboard may take no focus (today `MarkToggle`, `Scrollbar` and prompt setting previews)."`
   - **Proposed (Summary — PR 2; unchanged in PR 1):**
     `"A pointer control whose action its owner offers by keyboard may take no focus (today `MarkToggle`, `Scrollbar`, a wide reply table's side arrows and prompt setting previews)."`
   - **Current (Detail):**
     `"Two other controls use it: `MarkToggle`, a session row's status dot that marks it read or unread, which the row's menu item does by keyboard, and `Scrollbar`, whose owner offers keyboard scrolling through the terminal's Shift+PageUp/PageDown or a reply table's Left and Right."`
   - **Proposed (Detail — PR 1):**
     `"Two other controls use it: `MarkToggle`, a session row's status dot that marks it read or unread, which the row's menu item does by keyboard, and `Scrollbar`, whose owner offers keyboard scrolling through the terminal's Shift+PageUp/PageDown, the same keys and the Transcript stop in a direct agent's chat, or a reply table's Left and Right."`
   - **Proposed (Detail — PR 2):**
     `"Three other controls use it: `MarkToggle`, a session row's status dot that marks it read or unread, which the row's menu item does by keyboard; `Scrollbar`, whose owner offers keyboard scrolling through the terminal's Shift+PageUp/PageDown, the same keys and the Transcript stop in a direct agent's chat, or a reply table's Left and Right; and the arrows at that table's ends, which do what its Left and Right do."`

7. **`R-7Q1B1`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1 for pill and scrollbar; PR 2 for table
   arrows) — _follows directly from settled behavior_
   - **Current (Detail — Tab-stop list):**
     `"the voice indicator's controls while it shows, and the upload strip's buttons and stop while they show, before reaching \"Transcript\"."`
   - **Proposed (Detail — PR 1):**
     `"the voice indicator's controls while it shows, the upload strip's buttons and stop while they show, and the button to the newest rows while it shows (R-Q76YA), before reaching \"Transcript\"."`
   - **Current (Detail — click-only list):**
     `"Drawer folds, work-group headers, the exploration group headers inside them, the `… N more
     lines` expansion and collapse controls and the lines a link label or shortened path opens are click-only, with hover help."`
   - **Proposed (Detail — PR 1):** Immediately after that sentence, add
     `"The transcript's scrollbar takes no focus either (R-0X2W3)."`
   - **Proposed (Detail — PR 2):** Update that sentence to
     `"The transcript's scrollbar and the arrows at a wide table's ends take no focus either (R-0X2W3)."`

8. **`R-PW8TS`** (`CONTRACT/direct-agents.md`, PR 2) — _follows directly from settled behavior_
   - **Current (Summary):**
     `"Pan each table by horizontal gesture, Shift+wheel, draggable scrollbar or keyboard. Show where more remains."`
   - **Proposed (Summary):**
     `"Pan each table by horizontal gesture, Shift+wheel, draggable scrollbar, a click on a side arrow or keyboard. Show where more remains."`
   - **Current (Detail):**
     `"A deliberate horizontal gesture, Shift+wheel, a draggable scrollbar and the keyboard (R-W4PPP) all pan it, and marks show on which side more remains."`
   - **Proposed (Detail):**
     `"A deliberate horizontal gesture, Shift+wheel, a draggable scrollbar, a click on the arrow at a side where more remains and the keyboard (R-W4PPP) all pan it, and the arrows show on which side that is."`

9. **`R-NZ6AQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 2) — _follows directly from settled
   behavior_
   - **Current (Summary & Detail):**
     `"Copy table writes the complete retained table including headings without metadata through the same tracked writer."`
   - **Proposed (Summary):**
     `"Copy table writes the complete retained table including headings without metadata through the same tracked writer, and its button says `✓
     Copied` for 1.5 seconds."`
   - **Proposed (Detail):**
     `"Copy table writes the complete retained table including headings without metadata through the same tracked writer, and each click that copies the table confirms locally on its button as `✓
     Copied` for 1.5 seconds. The button keeps its width. A click on a table that is gone, or on an inert or hidden surface, writes nothing and says nothing."`

10. **`R-Z6HX9`** (`CONTRACT/direct-agents.md`, PR 3) — _follows directly from settled behavior_
    - **Current (Summary):**
      `"Replies render as styled monospace markdown with clickable web links and file paths (never touching a visible escape, R-TVR0D), subject to destination disclosure (R-99F5K) and Mac Cmd-click tunneling (R-EAST9), whatever the terminals' web link choice."`
      (silent on thoughts).
    - **Proposed (Summary):** Append `"Thoughts style only emphasis and inline code (detail)."` immediately after that
      sentence.
    - **Current (Detail):**
      `"Headings, emphasis, quotes and code blocks are styled within the monospace grid, and web links and file paths are clickable."`
    - **Proposed (Detail):** Replace with
      `"Headings (levels 1 to 3 each their own way and 4 to 6 alike), emphasis, quotes and code blocks are styled within the monospace grid, and web links and file paths are clickable."`
      Immediately after the paragraph on emphasis in replies
      (`"In a reply, `_word_`and`_word_` ... Other link syntax and unfinished links show as written."`), add:
      `"Thoughts show bold, italics and inline code the same way, in the folded preview too, except inside a fenced code block, whose lines show as written. Their Markdown links show as written."`

11. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 3) — _follows directly from settled
    behavior_
    - **Current (Summary):**
      `"A tool call marked as cut for length (R-BGGMT, R-PS4ZX) says so wherever its counts show."` (and no sentence on
      empty open drawers).
    - **Proposed (Summary):** Replace with
      `"A tool call marked as cut for length or as missing something Farhelm can't show, such as an image (R-BGGMT, R-PS4ZX), says so wherever its counts show."`
      and add `"An open tool drawer with nothing visible in it says so (detail)."`
    - **Current (Detail — partial calls):** `"A tool call can reach the app cut for length (R-BGGMT, R-PS4ZX)."` and
      `"A call saved before parts past the 64th were counted can have lost some without a word. Nothing saved tells it from a whole one, so its counts show without `partial` (accepted gap)."`
    - **Proposed (Detail — partial calls):** Replace the first sentence with
      `"A tool call can reach the app cut for length or, for an ACP call, without a part Farhelm can't show, such as an image, a terminal or a malformed diff (R-BGGMT, R-PS4ZX). Such a part counts as left out, as one dropped for length does."`
      Replace the accepted-gap sentence with
      `"A call from a build that didn't yet count parts past the 64th, or content it couldn't show, can have lost some without a word. Nothing saved tells it from a whole one, so its counts show without `partial`and an empty one says`No
      details to show` (accepted gap)."`
    - **Current (Detail — thoughts):**
      `"A thought starts folded from its first chunk to a dim first-line preview with its line count."`
    - **Proposed (Detail — thoughts):**
      `"A thought starts folded from its first chunk to a dim preview of its first line with visible text, with its line count."`
    - **Proposed (Detail — empty tool drawers, added in the drawer paragraph):**
      `"An open tool drawer with nothing visible in it says `No details to show yet`while the call can still report,`No
      details to show`once it has finished, and`No details
      received` when the agent ended, the connection was lost, a restart separated its run or output was lost before a finish. That wording doesn't claim the tool produced nothing, since Codex results leave out images and child messages (R-ZE9PQ) and older builds left out parts without counting them. Empty tool calls still open, since opening shows a cut title whole and turns its links on (R-Z6HX9)."`

12. **`R-PS4ZX`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 3) — _follows directly from settled
    behavior_
    - **Current (Detail):**
      `"Parts left out, then or when the agent's own content was first held to 64, are counted in `omitted_parts` (R-BGGMT)."`
    - **Proposed (Detail):**
      `"Parts left out, then or when the agent's own content was first held to 64, are counted in `omitted_parts` (R-BGGMT). So are parts of an ACP call's content that Farhelm can't read or show, such as an image, a terminal or a malformed diff. A call with an unreadable diff gets no totals, since they couldn't cover it. Permission requests with such content are still cancelled whole (R-2G0T3)."`
      (Summary line and the existing `"A part whose path the stream can't carry is left out uncounted."` sentence stay
      unchanged.)

- **Spec history entries (`spec-lore/`):**
  - PR 1: record the selection-drag hold and its effect on `reach`, the vertical scrollbar kept inside `PANE_PADDING`,
    and the `↓ Latest` pill in `spec-lore/HISTORY.md` and
    `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.
  - PR 3: record in `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` that `R-PS4ZX` now counts
    unreadable/unshowable ACP content (images, terminals, malformed diffs) in `omitted_parts` and omits `diff_totals` on
    malformed diffs, extending the 2026-12-26 entry about parts past the 64th.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): **Yes** — same fields and bounds on `ToolCallStarted` / `ToolCallUpdated` /
    `ToolCallFinished`, but `omitted_parts` now also counts unshowable/malformed ACP content parts. Opened
    `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-BGGMT`, `R-77XBE`), `crates/farhelm-proto/CONTRACT.md`
    (`R-BHMV9`, `R-AF6SM`), and `CONTRACT/durability-and-upgrades.md` (`R-JS9B1`). No protocol bump: desktops on this
    version already draw the count, and an older supervisor that does not count such parts behaves as today. Already
    routed by `wire_depends`.
  - `R-6D400` (terminal and agent host wire): No — touches neither `terminal-host` nor `agent-host`, nor host frames or
    tags. Checkpoints keep their format and the way they are read; the widened count they hold is covered under
    `R-ZM4W8`.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): **Yes** — checkpoints store stream events carrying the widened `omitted_parts` count.
    Opened `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`, `R-PS4ZX`) and
    `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-FTVTY`). No checkpoint format bump: `omitted_parts`
    already sits in tolerantly decoded stream events, and calls saved by earlier builds keep their old count.
  - `R-QMPWJ` (running sessions across upgrades): **Yes** — an adopted session can hold tool calls saved by an older
    build whose images were dropped uncounted. Opened `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
    (`R-AE47K`) and `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`). They remain readable, and the
    neutral `"No details to show"` wording stays truthful for them.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Older/newer component wire, persisted format, default, or snapshot fixture: **Yes** — same as `R-3BX7G` / `R-ZM4W8`
     above (`omitted_parts` meaning widens without changing wire/checkpoint schema or snapshot fixtures; no new trigger
     needed because this is a semantic widening).
  2. What survives a restart of helm, supervisor, or desktop app / running session across update: **Yes** — same as
     `R-ZM4W8` / `R-QMPWJ` above.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: No — `R-07RYQ` / `R-TVR0D` escaping
     and `R-2G0T3` permission-request cancellation for unshowable content stay untouched, and thoughts do not parse
     Markdown link labels (`R-99F5K`, `R-Z6HX9`).
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`; the count lives inside the ACP
     driver).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies — every modified
  interaction (dragging the scrollbar, clicking `↓ Latest`, dragging a selection, clicking `Copy table`, clicking table
  scroll arrows, opening empty drawers) is synchronous in-memory UI state with no asynchronous round-trip, so nothing
  can overlap; the 1.5-second `"✓ Copied"` label blocks nothing.

### Execution-time spec review

Run the single whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one
plan", step 11 (never per PR), governing any follow-up repairs under `.agents/spec-compliance-review.md`, "Repeating a
review". Any rule change discovered during execution that is not listed in `### Must change` and qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (`plans/.agents/executing.md`,
"Executing one plan", step 10). Verified local text and spec corrections close under Tier 0 and do not restart ordinary
code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
