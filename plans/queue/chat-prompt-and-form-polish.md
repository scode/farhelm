# Polish direct-agent prompt refusals, permission-wait notes, slash command help, and question forms

**Executor effort estimate:** Small — six self-contained GUI fixes across direct-agent prompt, slash-menu, and
question-form files (plus one shared shortcut display constant in `actions.rs` and, only if needed, a shared
first-layout scroll fallback in `components/text_input.rs`), sliced into three small PRs that reuse existing helpers
with focused GPUI/unit tests and routine spec updates.

This goal file instructs an unattended executing session running in the checkout the executing session runs in
(`scode/farhelm`). It resolves six direct-agent prompt, slash-menu, and question-form UX findings for the
`user-experience-tweaks` effort (`efforts/user-experience-tweaks.md`).

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Dependencies

Run `(after prompt-and-form-ergonomics.md)`:

- `prompt-and-form-ergonomics.md` touches `crates/gui/farhelm-gui/src/direct_agent/view.rs`,
  `crates/gui/farhelm-gui/src/direct_agent/slash.rs`, `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`,
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, and
  `CONTRACT/direct-agents.md`. Wait for it to land so this stack builds cleanly on its `replace_prompt` first-layout
  behavior, its slash-menu foot, and its `R-1S9PD`, `R-F20D9`, `R-51AQN`, and `R-YC4WY` updates without rebase churn.

## The checkout

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never fall back to an enclosing checkout) is a checkout of
`scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and
repository name (SSH and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report the mismatch.

## Resume protocol

Right after checkout verification, resolve the plan's working log directory with
`cargo xtask records path plan/chat-prompt-and-form-polish` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder
needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists or open `plan/chat-prompt-and-form-polish/*` PRs exist, read the whole log, the open PRs,
  and any `## Decisions` section appended to this goal file, write the "where this stands" entry, and run the required
  sub-agent resume check per `plans/.agents/executing.md`, "Executing one plan", step 7 before resuming where the
  previous session left off.
- If `log.md` does not exist and no open PRs exist, treat this as a fresh start.

## Execution mode

Run this goal in explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen, if `scode-galaxy-brain` is already active when the run starts, this goal file is the maintainer's
  express instruction to stop it before doing dependent work.
- Sub-agents at your own model and effort are allowed and worth considering when they will finish the work sooner
  without costing quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and
  merging the results back if they could otherwise conflict). You still own the `jjstack` stack and every PR.
- The per-PR review gate keeps its demanded model and effort (`gpt-6.3-astra` at `medium` reasoning effort), and scope
  reassessment runs at your own model and effort. Launch sub-agents natively when the required model is available as a
  native sub-agent type, or via `$scode-harness-shellout` otherwise.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation restriction and are never routed through galaxy-brain: the resume check (step 7), cold reads of Blocked
  questions and delivery reports (steps 10 and 11), the whole-stack spec-compliance review (step 11,
  `.agents/spec-compliance-review.md`, on your own model), and the final holistic user-facing text review (step 11,
  `.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-chat-prompt-and-form-polish-watchdog.json` in the parent directory
  of the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the
  `plan/chat-prompt-and-form-polish` record directory, per `plans/.agents/outside-files.md`, "Files outside the
  repository").
- **Watched paths (`--path` to `sample`):** the root of the executing checkout (added at run time), the user's home
  directory, the system temporary directory, the directory holding the status file, the executing session's own scratch
  directory (added at run time), and any worktree or build directory later created on another filesystem (restart the
  sampler with it added; a missing path is measured at its nearest existing parent).
- **Interval and defaults:** 60 seconds; default alert levels (a filesystem under 5 GiB free — or under a quarter of its
  size for one smaller than 20 GiB — or under 10% free while also under 20 GiB; memory, including any cgroup limit,
  under 10% available while also under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on fresh throwaway
  status files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`;
  killing a sampler via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2`, watched by
  an observer armed first, delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under the `Monitor` tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second `Monitor`, both at the 30-minute maximum timeout.
  Keep both in step whenever either is re-armed or restarted (observer first), then run
  `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On exit 10, acknowledge
  and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any alert in its
  `stdout.log`, arm a fresh sampler, and run `check`. Stop owned runs only through their handles. A non-interactive
  `codex exec` session uses the fallback below.
- **Acting on alerts and failures:** On `ALERT`, `WORSE`, or a failing `check` for resource shortage: pause new
  launches, prune owned build caches/worktrees, wait for or stop the responsible workload, and resume only once `check`
  passes (if nothing you own can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a monitor
  exit, or `check` failing on heartbeat age or unreadable sources: pause new launches, stop any hung sampler (via its
  handle or the `pid` in the status file) so two never write the same status file, restart, and resume only once `check`
  passes; if a restarted sampler dies again before writing a sample or stays unreadable, log a blocker and hold launches
  until the next natural boundary. Run `watchdog check --status <file>` before every new workload launch and at natural
  boundaries.
- **Fallback and lifecycle:** If the harness has neither delivery mechanism or verification fails, record that in
  `log.md`, run `watchdog sample` as a plain background process, and rely on `check` before launches and at natural
  boundaries (never poll on a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Log
  the monitor handles, status/watched paths, and delivery mechanism in `log.md`, and carry watchdog state in handoffs.
  On resume, if the status file's heartbeat is still fresh, stop the earlier session's monitors (via logged handles or
  the status file's `pid`) before starting yours, ignore callbacks from runs you did not arm, and run `check` before the
  first launch. Stop owned monitors when the plan closes.

## Goal and acceptance criteria

Fix six direct-agent prompt, slash-menu, and question-form ergonomics issues from `efforts/user-experience-tweaks/`:

1. **Concrete size, limit, and file-upload remedy when a prompt is too long (`too-long-refusal-names-no-limit.md` — PR
   1):**
   - Add `pub(crate) const PASTE_VIA_FILE_UPLOAD_SHORTCUT_NAME: &str` (`"⌘+Shift+V"` on macOS, `"Ctrl+Alt+V"` on Linux,
     matching `R-MV5XQ` and the Keyboard shortcuts dialog) in `crates/gui/farhelm-gui/src/actions.rs` beside the other
     `*_SHORTCUT_NAME` constants, and assert it matches the Keyboard shortcuts table in
     `crates/gui/farhelm-gui/src/shortcuts/tests.rs`.
   - In `DirectAgentView::send_prompt` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`), match `input.encode()`'s
     error rather than dropping it:
     - On `Err(DirectAgentError::TooLarge { len, max })`, store `ViewRefusal::TooLong { len, max }` and format a concise
       refusal describing the refused attempt (so it stays true even if the user later edits the draft, leaving
       `review_feedback_queue/size-refusal-outlives-its-cause.md` untouched): name the refused prompt's approximate
       encoded size in KiB (`len.div_ceil(1024)` so 1 byte over 60 KiB reports `61 KiB`, never `60 KiB`), the limit in
       KiB (`max / 1024`, i.e. `60 KiB`), and tell the user to **cut** the long part and paste it as a file with
       `PASTE_VIA_FILE_UPLOAD_SHORTCUT_NAME` (the shortcut uploads the clipboard, not the draft):
       `"Not sent: about {approx_kib} KiB, limit {limit_kib} KiB. Cut the long part and paste it as a file ({shortcut})."`
     - Verify with a real-text-system layout check (`R-VE9DD`) at the 320 px minimum pane width that `REFUSAL_ROW_ID`'s
       `.line_clamp(2).text_ellipsis()` never clips the limit or the shortcut behind `…` (tighten phrasing if needed
       while preserving past-tense refusal truth, both KiB values, the cut-and-paste-as-file remedy, and the platform
       shortcut).
     - Keep `ViewRefusal::Static(TOO_LONG_TEXT)` only as the fallback if `input.encode()` ever returns a non-`TooLarge`
       error, and keep the draft and its chips intact (`R-ATSYP`).
   - Update existing `TOO_LONG_TEXT` test expectations in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` and add
     focused tests verifying: the approximate KiB size (including the 1-byte-over-limit ceiling `61 KiB`), the `60 KiB`
     limit, the cut-and-paste-as-file wording with the platform shortcut, draft preservation, that the refusal stays
     accurate after shortening the draft (describing the refused attempt), and 320 px minimum-pane visibility without
     ellipsis clipping.

2. **Closed-session attachment refusal names that nothing was attached and why (`closed-session-file-refusal-unnamed.md`
   — PR 1):**
   - Beside `Closed::line` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`, add an exhaustive helper for
     `AttachmentRefusal::Closed` and use it in `DirectAgentView::prompt_warnings` (replacing the reuse of
     `reason.line()`, which duplicated the grey closed line right below it without mentioning the refused file). Match
     `AttachmentRefusal::ReadOnlyPaste`'s `"Nothing attached. ..."` wording across all three `Closed` variants, keeping
     `Closed::Failed` accurate for both a failed start and a failed `/clear` (`R-0STE1`, `R-F20D9`):
     - `Closed::Ended` → `"Nothing attached. The agent is no longer running."`
     - `Closed::Failed` → `"Nothing attached. The agent couldn't start taking prompts."`
     - `Closed::Lost` → `"Nothing attached. Connection to the agent was lost."`
   - Keep the grey closed status line below intact (`R-0HQSX`) and keep any pre-existing draft chips removable beside it
     (`R-1S9PD`).
   - Update `a_file_dropped_on_a_closed_surface_is_refused` and
     `a_closed_surface_shows_both_the_recovered_prompt_and_the_file_refusal` in
     `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, and cover all three `Closed` variants (`Ended`, `Failed` — both
     a failed start and a failed `/clear` — and `Lost`), proving the refusal differs from the closed line and explicitly
     says nothing was attached. Also update `a_closed_surface_with_chips_still_refuses_a_new_file` (it asserts
     `FAILED_TEXT`) and the comments that say a new file is refused "in the closed line's words": the doc on
     `DirectAgentView::offer` in `view.rs`, and the docs on that test and on
     `a_file_dropped_on_a_closed_surface_is_refused`.
   - Update `R-1S9PD` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` and record the superseded wording in
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` per `### Must change`.

3. **Explain when a queued prompt waits on a pending main-agent permission request
   (`reply-to-permission-waits-unexplained.md` — PR 1):**
   - In `DirectAgentView::turn_wait` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`), when the view is live, ready,
     has no blocking question waiting (`!self.blocking_question()`), is not opening a new conversation, and is not
     waiting on a `/clear`, check `self.transcript.root_permission_waits()` **before**
     `self.transcript.turn().is_none()` and the mid-turn checks: when a main-agent permission request waits (whether a
     turn is open or no turn is open), return `Some("Waiting for your answer to the permission request")` so
     `DirectAgentView::waiting_status` shows it in the existing `direct-agent-wait-{id}` `HostSentence` line below each
     held prompt.
   - Do not say `"above"` (queued rows sit at the end of the transcript above the ask bar) and do not promise that
     answering immediately releases the prompt (during an open turn on an agent that waits for the turn to end, or on an
     explicit Codex Queue, answering the request transitions the line to `"Waiting for the turn to end"`). Use
     `"permission request"` (matching `R-N40W8`, never `"approval"`). Update `turn_wait`'s doc comment to reflect both
     permission-request and turn waits.
   - Keep intentional queueing behind a permission request unchanged
     (`a_pending_permission_request_holds_a_mid_turn_prompt` and
     `a_pending_permission_request_holds_a_prompt_with_no_turn_running` continue sending and queueing prompts), and
     leave child-only permission requests (`!root_permission_waits()`) and blocking-question suppression unchanged.
   - Update `a_queued_message_keeps_its_reason_across_reconnect_but_not_its_stop_clock` in
     `crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs` (where `PermissionRequested` now shows
     `"Waiting for your answer to the permission request"` on `direct-agent-wait-1` and reverts to
     `"Waiting for the turn to end"` on withdrawal), and add regression tests covering: mid-turn and between-turn
     main-agent permission requests holding a queued prompt, transitioning to `"Waiting for the turn to end"` when
     answered mid-turn on a wait-for-turn agent, clearing once answered between turns, and a child-only permission
     request adding no wait line. (No separate 320 px layout test is needed here because `waiting_status` reuses the
     exact wrapping `HostSentence` element already verified at 320 px by
     `a_slow_take_back_leaves_the_turn_wait_readable`.)
   - Update both summary and detail of `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) and `R-ATSYP`
     (`CONTRACT/direct-agents.md`) per `### Must change`.

4. **Readable long agent command names and descriptions in the slash menu (`agent-command-descriptions-unreadable.md` —
   PR 2):**
   - In `crates/gui/farhelm-gui/src/direct_agent/slash.rs` (`row`), give every `Entry::Agent { name, description }` row
     paragraph hover help via `HoverHelp::paragraphs` (`R-VVCRW`, up to 440 px wide with no eight-line clamp) with two
     paragraphs, action first so a multi-kilobyte description clipped by `R-AVV1M`'s window-height bound can never hide
     what clicking does:
     1. `"Send this command to the agent as a prompt"`.
     2. A `HostSentence` naming the full escaped command (`/` + `.host(name)`) and, when present, its full escaped
        description (`—` + `.host(description)`), matching `Entry::Choice`'s `R-95RYK` / `R-67S0N` / `R-TVR0D` pattern.
   - For keyboard navigation without hovering, let the currently highlighted (`selected`) `Entry::Agent` row wrap inside
     `div().flex_none().w(command_width)` with `.line_clamp(theme::metrics::TOOLTIP_MAX_LINES).text_ellipsis()` (eight
     lines, reusing the existing `TOOLTIP_MAX_LINES` constant rather than inventing a new magic limit) so ordinary
     multi-sentence descriptions read comfortably on the highlighted row while huge multi-kilobyte descriptions are
     capped inside `MENU_MAX_HEIGHT` and readable on hover as far as the window's height allows (`R-AVV1M`). Keep
     unselected `Entry::Agent` rows single-line truncated, keep `Entry::Restore(_)`'s unclamped wrap unchanged, and keep
     the fixed-width `ORIGIN_WIDTH` origin pill completely intact (`R-QHC43`, `R-44AXK`).
   - **Preserve click-placement safety (`R-51AQN`, `R-TS3VJ`, `R-G9KB0`):** Because wrapping the highlighted row changes
     row heights when the highlight moves, record each row's laid-out bounds (from `scroll.bounds_for_item(*child)`) in
     `Frame` and compare them in `Frame::places_rows_like` (`slash.rs`), so any highlight move that shifts row positions
     counts as a new placement for clicks. Update `places_rows_like`'s doc comment to reflect that moving the highlight
     can move rows, and update the `slash.rs` doc comments on `row`, `ORIGIN_WIDTH`, and `pill_slot` where they describe
     command text as always single-line cut at its computed width.
   - **Keep `MENU_MIN_ROOM`, `child_indexes`, and the non-oscillating menu foot (`R-51AQN`):** Leave `MENU_MIN_ROOM` (44
     px) and `child_indexes` untouched, and keep `prompt-and-form-ergonomics.md`'s menu foot decision keyed to room
     above the anchor for the foot plus one single-line row (so moving the highlight onto a wrapped row never hides and
     reshows the foot). When a wrapped highlighted row is taller than the remaining viewport, rely on `R-51AQN`'s
     oversized-row exception ("top edge for oversized rows").
   - Update `a_long_description_never_cuts_the_origin_pill` (`crates/gui/farhelm-gui/src/direct_agent/tests.rs`) so it
     verifies both that an unselected long-description row clips to one line without cutting the origin pill and that a
     highlighted long-description row keeps the origin pill whole; add tests in
     `crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs` covering:
     - paragraph hover help on agent commands with and without descriptions (including one assertion with
       invisible/direction-changing characters in a description escaped per `R-67S0N` / `R-95RYK`; note `R-QHC43`
       already excludes commands whose names hold those characters);
     - keyboard highlight wrapping and unwrapping as the highlight moves, directly measuring the highlighted row's
       laid-out height on a huge multi-kilobyte description to confirm the `TOOLTIP_MAX_LINES` cap holds;
     - moving the highlight between two adjacent long-description agent commands in an unshown frame and proving a click
       there runs nothing (wire into `R-51AQN`'s `enforced_by:`);
     - moving the highlight onto a long-description row at the bottom edge scrolls the wrapped row into view; and
     - a highlighted wrapped row at `MENU_MIN_ROOM` (no foot) and in a short pane with the foot beside one single-line
       row keeps its top line in view and Enter runs it on the first press.
   - Update both summary and detail of `R-51AQN` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` per
     `### Must change`.

5. **Place caret at the end when a question-form text box opens with text (`form-text-reopens-with-caret-first.md` — PR
   3):**
   - In `DirectAgentView::sync_field` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`), initialize the
     rebuilt `TextInputState` with the caret at the end of `dock.form.typed(field)` via
     `state.replace_prompt(typed.clone(), end_caret(&typed), window, cx)` rather than bare `state.set_text(...)` (never
     use `set_text_at_end`, which adds an undo step back to empty). Update the inline comment in `read_field`
     (`question_dock.rs`) that currently says the dock only calls `set_text` to seed a new field.
   - Confirm that `replace_prompt` works for both multi-line (`Field::Composer`) and single-line (`Field::Line`) text
     fields without adding an undo step to empty. For a tall multi-line answer whose end caret needs inner scrolling on
     first layout (note `reveal_field` only scrolls the whole box inside the panel, not text inside the box, and
     `replace_prompt` currently scrolls only when `state.line_height()` is already `Some`), reuse whatever first-layout
     scroll behavior `prompt-and-form-ergonomics.md` landed with `replace_prompt`; if a newly created `Field::Composer`
     still lacks first-layout inner scroll to its end caret, add it once inside `TextInputState::replace_prompt`
     (`crates/gui/farhelm-gui/src/components/text_input.rs`) so both prompt and form editors share it rather than adding
     a second scroll mechanism in `question_dock.rs`.
   - Add focused regression tests in `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs` verifying that typing
     more text appends to the end (not the start) without an undo step to empty after: (a) minimizing and reopening a
     multi-line answer, (b) returning to the session with a half-written answer, (c) opening a field seeded with an
     agent's suggested answer, and (d) reopening a tall multi-line answer whose end caret scrolls into view.
   - Update both summary and detail of `R-YC4WY` in `CONTRACT/direct-agents.md` per `### Must change`.

6. **Trim leading and trailing whitespace on formatted question-form text fields (`pasted-address-refused-for-space.md`
   — PR 3):**
   - In `Form::value` (`crates/gui/farhelm-gui/src/direct_agent/question.rs`), when `field.kind` is
     `QuestionFieldKind::Text { format: Some(_), .. }` (`Date`, `DateTime`, `Email`, `Uri`), trim leading and trailing
     whitespace
     (`let text = text.trim(); (!text.is_empty() || entry.empty_answers).then(|| QuestionValue::Text { text: text.to_owned() })`),
     matching `parse_number` for `Integer` and `Number` fields.
   - Keep `QuestionFieldKind::Text { format: None, .. }` (plain free text without a format) completely untrimmed, and
     keep `farhelm_proto`'s shared validation (`QuestionTextFormat::check`) unchanged so local validation, Review
     display (`value_text`), and the wire payload all agree on the exact trimmed value.
   - Verify whitespace-only input in an optional formatted field resolves to `Ok(None)` (unanswered, not a format error)
     and in a required formatted field reports `"This answer is required"` (`QuestionProblem::Missing`, matching
     `parse_number`), while a declared empty default (`entry.empty_answers`) stays intact.
   - Add unit tests in `crates/gui/farhelm-gui/src/direct_agent/question.rs` covering all four formats (`Email`, `Uri`,
     `Date`, `DateTime`) with leading/trailing spaces, whitespace-only optional/required formatted fields, declared
     empty defaults on plain fields, and plain free-text fields (`format: None`) preserving surrounding spaces verbatim;
     add one focused GUI test in `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs` verifying a padded email
     address (`" ada@example.com "`) through validation, Review display, and submission.
   - Update both summary and detail of `R-2TX7X` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` per
     `### Must change`.

7. **Effort bookkeeping and TODO removal:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its entry (and decrement its section
     count) in `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - PR 1: `too-long-refusal-names-no-limit.md`, `closed-session-file-refusal-unnamed.md` (**Prompts and forms** −2),
       and `reply-to-permission-waits-unexplained.md` (**Requests and approvals** −1).
     - PR 2: `agent-command-descriptions-unreadable.md` (**Prompts and forms** −1).
     - PR 3: `form-text-reopens-with-caret-first.md`, `pasted-address-refused-for-space.md` (**Prompts and forms** −2).
   - Remove this plan's `TODO.md` entry in PR 3 (the final code PR).
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan — do not edit `Status:`, direction,
     existing decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>"" and `plans/.agents/executing.md`,
     "Executing one plan", step 11).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"); leave a brief factual note in `website/docs-notes.d/` only if a
     non-obvious gotcha would otherwise be missed from the diff and `CONTRACT/`.

## Decisions already made

Do not silently reverse these settled decisions:

1. **Scope:** Keep this plan strictly scoped to these six verified UX tweaks. Do not re-implement prompt strip hover
   menus (`prompt-strip-explains-nothing-on-hover.md` is already superseded and fixed on `main` by the interactive
   settings menus and removal of `· exp`), do not add Copy or text selection to waiting question forms
   (`form-text-cannot-be-copied.md` is excluded pending a product/security decision on raw vs. escaped copy and control
   shape), and do not add `Stop turn` to non-form activity lines or change the Keyboard shortcuts dialog
   (`queued-prompt-take-back-undiscoverable.md` is excluded because its follow-up overlaps an untriaged
   `review_feedback_queue/` item and changes `R-8SP9C` / `R-F20D9` / `R-7Q1B1`).
2. **Keep `size-refusal-outlives-its-cause.md` untouched:** Phrase the too-long prompt refusal in past tense about the
   refused attempt (`"Not sent: about ..."`), so it stays accurate even after subsequent edits without partially fixing
   or narrowing `review_feedback_queue/size-refusal-outlives-its-cause.md`.
3. **Keep intentional queueing behind permission requests (`reply-to-permission-waits-unexplained.md`):** Submitting a
   prompt while a main-agent permission request waits still sends and queues it on the host (`R-ATSYP`, `R-7SXR6`); this
   plan adds the wait explanation below the queued row rather than refusing the prompt like a blocking question form.
4. **Cap highlighted slash-row wrapping at `TOOLTIP_MAX_LINES` (8 lines):** Reuse `theme::metrics::TOOLTIP_MAX_LINES`
   for the highlighted `Entry::Agent` row wrap cap so multi-sentence descriptions read comfortably via keyboard while
   multi-kilobyte descriptions remain bounded on the row and readable via paragraph hover help as far as the window's
   height allows (`R-AVV1M`).
5. **Keep `farhelm-proto` format checks strict (`pasted-address-refused-for-space.md`):** Trim leading/trailing
   whitespace on formatted text fields in the GUI's `Form::value` (`question.rs`), not in `farhelm-proto`, so the wire
   protocol always receives clean trimmed values and plain free text (`format: None`) stays untouched.
6. **Execution mode and review gate:** Explicit `no-workhorse` mode (stopping `scode-galaxy-brain` if active) and per-PR
   review gate Option 4 (single fresh-context `gpt-6.3-astra` agent at `medium` reasoning effort with the general
   charter, no skill), unless overridden in `## Decisions`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort findings:** The six kept findings under `efforts/user-experience-tweaks/`
  (`too-long-refusal-names-no-limit.md`, `closed-session-file-refusal-unnamed.md`,
  `reply-to-permission-waits-unexplained.md`, `agent-command-descriptions-unreadable.md`,
  `form-text-reopens-with-caret-first.md`, `pasted-address-refused-for-space.md`) and the settled decisions above.
- **Binding repository constraints:** `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "Tests
  and validation"), `plans/AGENTS.md`, `plans/.agents/executing.md`, `efforts/AGENTS.md`, `website/AGENTS.md` ("Regular
  changes do not edit docs pages"), and every rule listed in `## Spec compliance`.
- **Planner-proposed implementation choices (with reuse rationale):**
  - **Add `PASTE_VIA_FILE_UPLOAD_SHORTCUT_NAME` in `actions.rs` and `ViewRefusal::TooLong { len, max }` in `view.rs`:**
    Reuses the existing `*_SHORTCUT_NAME` pattern checked by `shortcuts/tests.rs` and the `DirectAgentError::TooLarge`
    values already returned by `input.encode()` without adding a second size calculation.
  - **Reuse `DirectAgentView::turn_wait` / `waiting_status` (`direct-agent-wait-{id}`) for main-agent permission
    waits:** Reuses the existing per-queued-row wait line and its narrow-pane wrapping rather than inventing a new
    warning banner or changing `HELD_SUFFIX`.
  - **Reuse `HoverHelp::paragraphs` (`R-VVCRW`), `theme::metrics::TOOLTIP_MAX_LINES`, and `Frame::places_rows_like` in
    `slash.rs`:** Matches `Entry::Choice`'s escaped host-sentence hover help (`R-95RYK`) and `Entry::Restore`'s
    in-column wrapping while extending the existing click-placement comparison with row bounds so highlight moves cannot
    mis-deliver a click (`R-51AQN`, `R-TS3VJ`).
  - **Reuse `TextInputState::replace_prompt` + `end_caret` in `question_dock.rs::sync_field`:** Matches
    `prompt-and-form-ergonomics.md`'s `ensure_composer` fix and works for both multi-line and single-line form fields
    without adding cursor-position persistence state to `Form` or duplicating first-layout scroll logic.
  - **Trim formatted text fields in `Form::value` (`question.rs`):** Mirrors `parse_number` right above it in the same
    `match`, so validation, Review display, and submitted values stay in sync from one place.

### PR slicing

1. **PR 1: `plan/chat-prompt-and-form-polish/01-prompt-refusal-and-permission-wait`**
   - `PASTE_VIA_FILE_UPLOAD_SHORTCUT_NAME` (`actions.rs`, `shortcuts/tests.rs`), `ViewRefusal::TooLong { len, max }`
     with past-tense KiB size/limit and cut-and-paste-as-file shortcut (`view.rs`), distinct `AttachmentRefusal::Closed`
     refusal helper beside `Closed::line` across `Ended`/`Failed`/`Lost` (`view.rs`), main-agent permission wait
     explanation in `turn_wait` / `waiting_status` + updated `turn_wait` doc comment (`view.rs`), routine updates to
     `R-1S9PD`, `R-F20D9` (summary + detail), and `R-ATSYP` (summary + detail), history entry for `R-1S9PD` in
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, regression tests (`tests.rs`, `tests/stopping.rs`),
     changelog fragment, and removal of `too-long-refusal-names-no-limit.md`, `closed-session-file-refusal-unnamed.md`,
     and `reply-to-permission-waits-unexplained.md` (+ `INDEX.md`).
2. **PR 2: `plan/chat-prompt-and-form-polish/02-slash-command-description-readability`**
   - `HoverHelp::paragraphs` (action line first, full escaped `/name — description` second) on `Entry::Agent` rows
     (`slash.rs`), bounded `TOOLTIP_MAX_LINES`-line wrap on the highlighted `Entry::Agent` row keeping `ORIGIN_WIDTH`
     intact (`slash.rs`), laid-out row bounds recorded on `Frame` and compared in `Frame::places_rows_like` + updated
     comment (`slash.rs`), routine updates to `R-51AQN` (summary + detail, including foot clarification and click
     placement), updated/new tests (`tests.rs`, `tests/slash_menu.rs`), changelog fragment (noting that very long
     descriptions truncate on the row and appear on hover without the eight-line cut, as far as the window's height
     allows), and removal of `agent-command-descriptions-unreadable.md` (+ `INDEX.md`).
3. **PR 3: `plan/chat-prompt-and-form-polish/03-form-caret-and-format-trimming`**
   - `sync_field` caret-at-end via `replace_prompt(..., end_caret(...))` + updated `read_field` comment
     (`question_dock.rs`) and, only if `prompt-and-form-ergonomics.md` left first-layout inner scroll missing for new
     `Field::Composer` boxes, shared first-layout scroll in `TextInputState::replace_prompt`
     (`components/text_input.rs`), formatted-field whitespace trimming in `Form::value` (`question.rs`), routine updates
     to `R-YC4WY` (summary + detail) and `R-2TX7X` (summary + detail), unit and GPUI regression tests (`question.rs`,
     `tests/questions.rs`), changelog fragment, removal of `form-text-reopens-with-caret-first.md` and
     `pasted-address-refused-for-space.md` (+ `INDEX.md`), and removal of this plan's `TODO.md` entry.

### Validation

Choose and report validation checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`,
`.agents/test-authoring.md` (supplying `.agents/test-authoring.md` verbatim to the per-PR reviewer whenever tests
change), and the applicable entries in `.agents/validation.md` (using boats or the SSH test worker when configured per
`plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted GPUI/unit tests via `python3 scripts/record-test-run.py` covering `direct_agent::tests::`,
  `direct_agent::tests::slash_menu::`, `direct_agent::tests::stopping::`, `direct_agent::tests::questions::`,
  `direct_agent::question::`, and `shortcuts::tests::` (plus `components::text_input::` if `text_input.rs` is edited).
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`).
- `cargo fmt --all -- --check` and `cargo clippy -p farhelm-gui --all-targets -- -D warnings`.
- `python3 -B scripts/spec-for check` and `python3 -B scripts/todo-picker.py check`.
- `python3 releasing/check-changelog.py format` and `dprint check` on touched Markdown files.
- GUI golden check (`scripts/check-gui-goldens.py`, updating `goldens.txt` and publishing via `scripts/gui-goldens.py`
  per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", if any golden scene visibly changes due to the
  updated refusal, wait line, or highlighted slash-command row).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new cursor-offset persistence
store for form fields, relaxing `farhelm-proto` format validators, adding drag selection or a Copy button to question
forms, or adding a Stop turn button outside forms), run a fresh-context review at your own model and effort with this
exact charter verbatim:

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

Supply the original findings, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that planning did not
foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and log it as
`DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before another
repair round. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside
their task, and if discovered mid-unit the sub-agent leaves that part unimplemented and reports the dependency honestly.

## PR discipline

- Manage the linear stack of draft PRs with the `jjstack` skill. Set up the base once per `plans/.agents/executing.md`,
  "Executing one plan", step 6 (`main@origin`, or this plan's own open `plan/chat-prompt-and-form-polish/*` PRs on
  resume — never another plan's PRs). Stay on that base for the rest of the run: do not rebase onto `main@origin`
  mid-stack or before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/chat-prompt-and-form-polish/01-prompt-refusal-and-permission-wait`,
  `plan/chat-prompt-and-form-polish/02-slash-command-description-readability`, and
  `plan/chat-prompt-and-form-polish/03-form-caret-and-format-trimming`.
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure an existing PR in place rather than stacking a corrective commit on top (including across resumed runs).
- Never edit anything under `plans/` (`plans/AGENTS.md`, "Editing rules").
- Follow `AGENTS.md`, "Conventional Commits" and `AGENTS.md`, "Changelog fragments" (noting any divergence from
  `## Release note` in the fragment's context paragraphs per `plans/.agents/executing.md`, "Executing one plan", step
  8).
- Leave `efforts/user-experience-tweaks.md` to plan review; do not edit user-facing docs pages under
  `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Review gate

Before finishing each PR in the stack, delegate an independent review of its changes to a single fresh-context agent on
**`gpt-6.3-astra` at `medium` reasoning effort** (Option 4; no skill; not a swarm). Launch it natively when
`gpt-6.3-astra` at `medium` reasoning effort is available as a native sub-agent type, or through
`$scode-harness-shellout` otherwise; do not hardcode a launch command.

Give the reviewer the root of the executing checkout (filled in at run time), the commit range or bookmark to review,
the relevant acceptance criteria from this goal file, the full text of `.agents/test-authoring.md` verbatim (whenever
the PR changes tests), a private findings file in your scratch directory, and this charter verbatim:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not**
run a per-PR spec-compliance review; whole-stack spec-compliance review runs once before delivery at step 11. Because
this stack adds and updates user-visible in-app wording (too-long refusal, closed-session attachment refusals,
permission-wait line, and slash-command hover help), also run step 11's single holistic user-facing text review
(`gemini-4-neon` at `high` effort via Antigravity, per `.agents/user-facing-text-review.md`) once over the whole stack
before delivering the report.

## Decision logging

Log major design decisions in `log.md` inside the `plan/chat-prompt-and-form-polish` record as they happen, tagged with
`DECISION`, naming the alternatives considered and why the chosen path won.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not a direct question, not a harness
question prompt, not an optional offer, and not a menu of next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Every fork goes one of two ways:

- **Routine implementation forks within agreed scope:** choose the option that best fits this goal, `## Decisions`, and
  the specs; log consequential choices as `DECISION` with alternatives considered; and continue. Drop unnecessary
  planner-invented machinery whenever agreed behavior and repository constraints still hold.
- **Blocking decisions:** any material scope expansion, weakened guarantee, omitted required behavior without an agreed
  fallback, or unlisted spec rule change needing the maintainer (`.agents/spec-compliance-review.md`, "Rules that need
  the maintainer") is a block per `plans/.agents/executing.md`, "Executing one plan", step 10 (push consistent work,
  write and cold-read the Blocked question per `plans/.agents/maintainer-writing.md`, "Writing for the maintainer", push
  records, run `queue block`, and close). Things the maintainer should know, effort reassessment notes, and optional
  follow-ups go into the delivery report as statements, never as questions or blocks.

## Done criterion

The goal is achieved when all three draft PRs (`plan/chat-prompt-and-form-polish/01-*` through `03-*`) exist on GitHub
as open draft PRs (not marked ready and not merged), each has passed its `gpt-6.3-astra` `medium` review gate and
required validation checks, all six kept findings are removed from `efforts/user-experience-tweaks/` and its `INDEX.md`
(with updated section counts), this plan's `TODO.md` entry is removed in PR 3, and any latest `## Decisions` entry is
satisfied. Running step 11's whole-stack spec-compliance review, running step 11's holistic user-facing text review, and
delivering the report (with the effort reassessment) are the executor's closing steps (`plans/.agents/executing.md`,
"Executing one plan", steps 11–12), not part of the goal itself.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Planned paths (2 shards; 254.1 KB must-read specs, 0 legacy bytes; 0 errors, 5 pre-existing warnings on touched
  paths):**
  `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/actions.rs crates/gui/farhelm-gui/src/shortcuts/tests.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs crates/gui/farhelm-gui/src/direct_agent/question.rs crates/gui/farhelm-gui/src/components/text_input.rs crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md CONTRACT/direct-agents.md spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs`
- **Affected product parts (1 shard each):**
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part attachments`
  - `python3 -B scripts/spec-for --part keyboard-focus`

### Must honor

- `CONTRACT/global.md`, `R-0GZCQ`, `R-569FE`, `R-BN9KY`: Refusals are concrete, true, and actionable; agent-supplied
  text stays untrusted and escaped.
- `CONTRACT/direct-agents.md`, `R-TVR0D`, `CONTRACT/security.md`, `R-07RYQ`,
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `R-67S0N`, and
  `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `R-95RYK`: Escape and direction-isolate all agent command names
  and descriptions in both slash-menu rows and paragraph hover help (`HostSentence`).
- `CONTRACT/direct-agents.md`, `R-ATSYP`, `R-QHC43`, `R-YC4WY`, `R-0HQSX`, `R-0STE1`, `R-N40W8`,
  `CONTRACT/harness-antigravity.md`, `R-7SXR6`, and `CONTRACT/harness-codex.md`, `R-H7VBZ`: Keep drafts and chips on
  prompt refusal; keep intentional queueing and steering/Queue rules behind a waiting permission request intact; keep
  origin marks, section headers, and truncation-safe origin pills whole on every slash-menu row; keep closed surfaces
  showing their calm status line with draft text copyable and wording accurate for both failed start and failed
  `/clear`; keep the ask bar pinned above the editor with its keys and guard unchanged; keep form answers validated,
  reviewed exactly as sent, and never sent without an explicit action.
- `CONTRACT/attachments.md`, `R-MV5XQ`, `R-PGWZB`, `R-EDBS2`, and `CONTRACT/desktop-chrome-and-ui.md`, `R-1W0T8`: Show
  only the current platform's Paste via file upload chord (`⌘+Shift+V` on macOS, `Ctrl+Alt+V` on Linux), matching
  `actions.rs` and Keyboard shortcuts; keep closed-surface attachment offers refused before upload while pre-existing
  chips stay removable.
- `CONTRACT/agent-cli-approvals.md`, `R-WSGMQ`: Keep a direct agent's request bar treated as covered while an approval
  card waits; the new wait line only explains and answers nothing.
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, `R-VVCRW`, `R-AVV1M`, `R-RWZ0K`, `R-JARBF`: Use paragraph hover help
  (`HoverHelp::paragraphs`, up to 440 px, no eight-line clamp, clipped at window height less 8 px) with the action line
  first so a huge description cannot push it out of view; keep the slash menu never-focus and capped above its anchor.
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, `R-51AQN`, `R-F8PMQ`, `R-DBDAA`, `R-7Q1B1`, `R-K1HWE`,
  `R-1S9PD`, `R-2TX7X`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `R-TS3VJ`, and `CONTRACT/helm-connection.md`,
  `R-G9KB0`, `R-P2EH0`: A click acts only on rows shown in the places it hits (including when moving the highlight wraps
  and shifts rows); a default runs on Enter only in view (or top edge in view for oversized rows); keep `MENU_MIN_ROOM`,
  `child_indexes`, and `prompt-and-form-ergonomics.md`'s non-oscillating menu foot intact; keep attachment count
  refusals distinct from too-long prompt refusals; preserve form guards, focus order, `R-F8PMQ` draft storage, and
  no-answer vs. empty-answer distinction.
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-S4ME6`, `R-ACCKR`, `R-2G0T3`, `R-FW5K0` and
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `R-77XBE`, `R-7KWMV`, `R-MQ6EB`: Keep the host's single queue and
  order, permission reconnect handling, `farhelm-proto`'s strict format validators (`Date`, `DateTime`, `Email`, `Uri`),
  and `DIRECT_AGENT_MAX_PROMPT_MESSAGE` unchanged.
- `crates/gui/farhelm-gui/INTERNALS.md`, `R-VE9DD`: Run narrow-width layout tests with the real text system.
- `INTERNALS.md`, `R-48XTJ`, `R-7NVTN`: No per-harness branching in shared GUI code; no start-up sweeps or new locks.
- `crates/INTERNALS.md`, `R-WKWRY` and `crates/gui/INTERNALS.md`, `R-G645K`: Keep clippy clean with no panicking
  `unwrap`/`expect` on GUI callback paths.

### Must change

All seven spec and history edits below follow directly from settled behavior; none meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security-critical rule change, no fundamental
cross-cutting principle change, and no unsettled product ambiguity). Merge cleanly with
`prompt-and-form-ergonomics.md`'s edits on `R-1S9PD`, `R-F20D9`, `R-51AQN`, and `R-YC4WY`, and wire the new or updated
tests into each rule's `enforced_by:`.

1. **`R-1S9PD`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1) — _follows directly from settled
   behavior_
   - **Current detail:**
     `Once the agent ends, fails to start or loses its session, refuse new offers before upload with the closed line's words. Keep the line itself.`
   - **Proposed detail:**
     `Once the agent ends, fails to start or loses its session, refuse new offers before upload by saying nothing was attached and why the agent is closed. Keep the closed line itself.`

2. **History record for `R-1S9PD`** (`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, PR 1) — _follows
   directly from settled behavior_
   - **Current entry:** 2026-12-11 and 2026-12-15 entries record refusing new offers on a closed surface "in the closed
     line's words" (directed by the landing monitor on 2026-12-11).
   - **Proposed entry (dated with the PR's date):**
     `- <YYYY-MM-DD> (R-1S9PD, R-F20D9) A file offered to a closed surface is refused in words of its own saying nothing was attached and why, replacing the 2026-12-11 wording that repeated the closed line's own words (which looked like one message shown twice and never mentioned the file). The 2026-12-13 choice to keep removable chips beside the closed line stays. Source: closed-session-file-refusal-unnamed, plan chat-prompt-and-form-polish.`

3. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 1) — _follows directly from settled
   behavior_
   - **Current summary and detail (both copies):**
     `Show the turn wait with queued prompts, including on reattach while the wait continues.`
   - **Proposed summary and detail (replace both copies):**
     `Show the turn or permission-request wait with queued prompts, including on reattach while the wait continues.`
   - **Proposed detail addition (directly after that sentence in the detail):**
     `While a permission request from a ready main agent waits, inside a turn or between turns (with no blocking form waiting), say below each queued prompt that it is waiting for the user's answer to that request. A linked subagent's request adds no such line.`

4. **`R-ATSYP`** (`CONTRACT/direct-agents.md`, PR 1) — _follows directly from settled behavior_
   - **Current summary and detail (both copies):**
     `Explain when queued messages await the end of a turn asked to stop, including after reconnect.`
   - **Proposed summary and detail (replace both copies):**
     `Explain when queued messages await an answer to the main agent's permission request or the end of a turn asked to stop, including after reconnect.`

5. **`R-51AQN`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 2) — _follows directly from settled
   behavior_
   - **Current summary:** Silent on agent-command hover help and wrapping the highlighted agent command row.
   - **Proposed summary addition (after `Keep origin marks, headers, pills and accessible prefixes.`):**
     `Hover help gives an agent command's name and description without the eight-line cut, as far as the window's height allows, and the highlighted agent command wraps to at most eight lines.`
   - **Current detail:** Silent on agent-command hover help, highlighted-row wrapping, and highlight-moved click
     placement; `prompt-and-form-ergonomics.md` adds
     `Leave the foot out where the room above the anchor can't hold it and one whole row.`
   - **Proposed detail additions and update:**
     - Beside the command-row layout and origin-pill sentences:
       `Give each agent command row paragraph hover help (R-VVCRW, R-95RYK) stating what clicking does first, then naming its full escaped command and description, clipped only by the window's height (R-AVV1M). Wrap the currently highlighted agent command row within the command text column up to TOOLTIP_MAX_LINES (eight) lines (ellipsis past that), keeping unselected rows single-line truncated and keeping the origin pill whole (R-QHC43). Moving the highlight can move the rows, which counts as a change of placement for clicks.`
     - In the menu-foot sentence from `prompt-and-form-ergonomics.md`, replace
       `Leave the foot out where the room above the anchor can't hold it and one whole row.` with
       `Leave the foot out where the room above the anchor can't hold it and one single-line row. A wrapped row taller than the room left follows the oversized-row exception.`

6. **`R-YC4WY`** (`CONTRACT/direct-agents.md`, PR 3) — _follows directly from settled behavior_
   - **Current summary and detail:** Silent on caret placement when a form's text box opens with text already in it.
   - **Proposed summary addition (after `Keep partial answers across session switches while the same form waits.`) and
     detail addition (after `Keep unsent answers while that same form waits, including across session switches.`):**
     `When a form's text box opens with text in it, the agent's suggestion included, put the caret at the end.`

7. **`R-2TX7X`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 3) — _follows directly from settled
   behavior_
   - **Current summary:** Ends the first sentence at `tells no answer from an empty one.` without mentioning trimming.
   - **Proposed summary addition (after `tells no answer from an empty one.`):**
     `It trims spaces around numbers and formatted text before judging, reviewing or sending them, never around plain text.`
   - **Current detail:**
     `` `farhelm_proto`'s shared check judges every value, here for the user's sake and again at the supervisor (R-77XBE). The model adds only whether what was typed is a number at all. ``
   - **Proposed detail:**
     `` `farhelm_proto`'s shared check judges every value, here for the user's sake and again at the supervisor (R-77XBE). The model trims surrounding whitespace from numbers and from text with a format (`Date`, `DateTime`, `Email`, `Uri`), so validation, review and what is sent agree. Whitespace alone there is no answer. Plain text stays as typed. The model adds only whether what was typed is a number at all. ``

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No — GUI-local refusal/wait wording, slash-row layout/hover help/click placement, form
    caret placement, and formatted-field trimming before `QuestionValue::Text` is built.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No — no database, checkpoint, or file format changes.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Older/newer component wire/persisted format/default/snapshot fixture: No.
  2. Surviving restart of helm, supervisor, or desktop app / running session across update: No (the permission-wait line
     is derived from the session's state on reattach).
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: No — the permission surface contracts
     (`R-N40W8`, `R-WSGMQ`, `R-S4ME6`, `R-TVR0D`) were opened and verified; only explanatory text is added with no guard
     or answer changes, untrusted agent command names and descriptions stay escaped via `HostSentence` (`R-07RYQ`,
     `R-TVR0D`, `R-67S0N`, `R-95RYK`), and formatted-field trimming only strips surrounding whitespace on explicitly
     formatted fields before the unchanged `farhelm-proto` check.
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies / N/A — every change in
  this plan (refusal text, wait explanation, slash-menu hover help, highlight wrap, and click-placement bounds check,
  form text caret placement, and formatted-field whitespace trimming) is synchronous and local in memory with no new
  asynchronous operation or overlap.

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11, and govern any follow-up edits under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change
not listed under `### Must change` above that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that
need the maintainer") is a block (`plans/.agents/executing.md`, "Executing one plan", step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
