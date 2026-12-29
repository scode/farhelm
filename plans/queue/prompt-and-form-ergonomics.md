# Prompt editor, attachments, and question forms

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It fixes six everyday
ergonomics issues in the directly integrated agent chat's prompt editor, attachment chips, slash command menu, question
forms, and permission request bar (plus continuous paste numbering for terminals as well as chats) for the
`user-experience-tweaks` effort (`efforts/user-experience-tweaks.md`).

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Dependencies

Run `(after `chat-transcript-ergonomics.md`; `replace-readonly-prompt-box.md` already landed on main)`:

- `replace-readonly-prompt-box.md` directly changes `DirectAgentView::chip_list` and `DirectAgentView::ensure_composer`
  in `crates/gui/farhelm-gui/src/direct_agent/view.rs` as well as `R-1S9PD`, `R-P8XKC`, `R-F8PMQ`, `R-YC4WY`, and
  `R-7Q1B1`. Wait for it to land so PR 1 builds directly on its Replace-locked chip and composer structure.
- `chat-transcript-ergonomics.md` is a sibling `user-experience-tweaks` plan touching
  `crates/gui/farhelm-gui/src/direct_agent/view.rs` and `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`.

## The checkout

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never fall back to an enclosing checkout) is a checkout of
`scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and
repository name (SSH and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report the mismatch.

## Resume protocol

Right after checkout verification, resolve the plan's working log directory with
`cargo xtask records path plan/prompt-and-form-ergonomics` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder
needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists or open `plan/prompt-and-form-ergonomics/*` PRs exist, read the whole log, the open PRs,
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
- The per-PR review gate keeps its demanded model and effort (`opus` at `high` effort), and scope reassessment runs at
  your own model and effort. Launch sub-agents natively when the required model is available as a native sub-agent type,
  or via `scode-harness-shellout` otherwise.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation restriction and are never routed through galaxy-brain: the resume check (step 7), cold reads of Blocked
  questions and delivery reports (steps 10 and 11), the whole-stack spec-compliance review (step 11,
  `.agents/spec-compliance-review.md`, on your own model), and the final holistic user-facing text review (step 11,
  `.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-prompt-and-form-ergonomics-watchdog.json` in the parent directory
  of the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the
  `plan/prompt-and-form-ergonomics` record directory, per `plans/.agents/outside-files.md`).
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

Fix six remaining direct-agent prompt, attachment, menu, question-form, and permission-request ergonomics issues (note:
`up-in-wrapped-prompt-swaps-draft.md` and the history-walk/handback portions of `restored-prompt-caret-at-start.md` were
already fixed in PR #7172 and are excluded):

1. **Restored draft caret position on session switch (`restored-prompt-caret-at-start.md`, remaining part — PR 1):**
   - When `DirectAgentView::ensure_composer` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`) restores a kept draft
     from `drafts::prompt` on remount (for example, after switching to another session and back), place the caret at the
     end of the restored draft text using
     `state.replace_prompt(self.slash.draft.text.clone(), end_caret(&self.slash.draft.text), window, cx)` rather than
     `state.set_text(...)`.
   - Switching away from a half-written draft and back allows typing immediately at the end of the text instead of
     inserting before the first character, and a long multi-line kept draft scrolls so the caret's row is in view (if
     `replace_prompt` runs before the editor's first layout and does not scroll on its own, reuse `reveal_after_layout`
     as forms already do).
   - Update `a_restored_draft_and_a_history_walk_do_not_open_the_menu` in
     `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (removing the workaround pressing `end` before erasing) and add
     focused regression tests verifying both that typing after remount appends to the end of single-line and multi-line
     kept drafts and that a long multi-line draft's end caret is scrolled into view (and still opens no slash menu per
     `R-51AQN`).
   - Update `R-F8PMQ` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` per `### Must change`.

2. **Attachment chip click safety, full-name hover, and continuous paste numbering
   (`attachment-chip-click-removes-it.md` — PR 1):**
   - In `DirectAgentView::chip_list` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`), while removal is possible
     (ordinary editing and closed-session kept draft), separate each attachment chip's filename from its removal action
     (a grouped visual chip with sibling elements, never a control inside a control):
     - The filename label is **not clickable** (clicking the filename does not remove the attachment), stays truncated
       at the 224 px cap (dropping the hand-measured chip width calculation if `StatusMark::truncate` with a 224 px max
       width lays out cleanly), and shows the **whole escaped filename on hover** via `StatusMark` and
       `HoverHelp::paragraphs` (`R-VVCRW`, up to 440 px with no eight-line clamp, `R-95RYK`, `R-67S0N`, `R-TVR0D`).
     - Only the dedicated compact **`×` button** beside the label removes the chip (`remove_chip(id, cx)`). Keep its
       element ID (`format!("{CHIP_ID}-{id}")`), accessible name (`"Remove attachment <name>"`), existing fixed hover
       help (`"Remove attachment from the next prompt"` — the label beside it already shows the whole escaped name on
       hover), `.discards(...)` registration (`R-XY93X`), and Tab-stop keyboard scrollability in `chip_list`'s
       `scroll_region` (`R-7Q1B1`, `R-W4PPP`).
     - While Replace locks the prompt box (`replace-readonly-prompt-box.md`), keep each chip as that plan left it: one
       `.busy(true)` control showing the filename without `"×"`, with `.discards(false)`, keeping its Tab stop for
       keyboard scrolling, and with both the whole escaped filename and the Replace-lock reason in its hover help (via
       `HoverHelp::paragraphs`, `R-VVCRW`, so a long escaped filename can never clamp away the lock reason) and
       accessible name. Split the label from `×` only while removal is possible.
   - In `crates/gui/farhelm-gui/src/terminal/attachments.rs`, move the per-target generated-name counter (`pasted`) out
     of `Attachments` into a dedicated `HashMap<UploadTarget, u64>` inside `SessionUploads` (kept separate from the
     upload queues map so `SessionUploads::active_targets` never treats idle targets as active; one source of truth tied
     to the UI session and reset automatically on UI-session reset per `R-J76YW`, `R-PFA82`, `R-6YTCT`), without adding
     any filename-parsing chip seeding. Update the comment on `GENERATED_NAME_PREFIX` to reflect that the counter
     survives view remounts within the UI session.
   - Add regression tests verifying: clicking the chip filename does not remove the attachment; hovering a long chip
     (including a long escaped filename) exposes its whole escaped filename without eight-line truncation; clicking `×`
     removes the attachment; locked chips under Replace stay one busy control without `×` with full-name + lock hover
     help; and pasting an image, switching sessions and remounting, and pasting again names the second image
     `pasted-2.png` rather than `pasted-1.png` — in both a direct-agent chat and an ordinary terminal.
   - Update `R-1S9PD` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) and `R-E2PP7` (`CONTRACT/attachments.md`)
     per `### Must change`.

3. **Slash command menu key hint and overflow cue (`slash-menu-key-hint-never-shown.md` and slash-menu part of
   `form-and-menu-overflow-unmarked.md` — PR 2):**
   - Extract the shared `MoreBelow` redraw helper (carrying its settling comment from `approvals/card.rs`) from
     `crates/gui/farhelm-gui/src/approvals/card.rs` into `crates/gui/farhelm-gui/src/components/more_mark.rs` (taking an
     ID, the `of` label, the scroll handle, and the row height, with each caller keeping its own box, height, and
     alignment; leaving `LongText` and `FactLine` untouched) and switch `approvals/card.rs` to use it, so all three
     users (`approvals/card.rs`, `slash.rs`, and `question_dock.rs`) share the blank-listener `on_children_prepainted`
     -> `window.defer` refresh wiring.
   - Add a non-scrolling foot row below the scrolling rows of the slash command menu in
     `crates/gui/farhelm-gui/src/direct_agent/slash.rs` holding:
     - Left-aligned key hint (`MENU_HINT_ID = "direct-agent-slash-keys"`), shown independent of Model, Effort,
       Permissions, or queued-prompt counts on the prompt strip: `SLASH_KEYS_TEXT`
       (`"Enter runs · Tab completes · Esc closes"`) only when a row is highlighted, `"Esc closes"` when no row is
       highlighted, and hidden (visibly and to assistive technology) while voice dictation is active (`R-Y35VV`).
       **Exception for `/permission`:** when `permission` is true, draw **no** `MENU_HINT_ID` in the foot (the foot
       there holds only the overflow mark; `/permission` keeps its own `permission_keys` line while a mode can be
       chosen).
     - Right-aligned `MoreBelow` overflow indicator (`N more lines`, counting down as the user scrolls and disappearing
       at the end), inside a fixed-height foot so appearing or disappearing never oscillates the scroller's extent. Keep
       `R-51AQN`'s existing PageUp/PageDown scrolling of the pick note intact.
   - **Preserve `MENU_MIN_ROOM` and `child_indexes` (`R-51AQN`):** Do **not** raise or change `MENU_MIN_ROOM` (44 px),
     the menu's overall maximum height, or `child_indexes` (keep `on_children_prepainted(self.recorder(shown.clone()))`
     on the scrolling inner list). Decide whether to draw the foot purely from the room available above the anchor
     (never from the list's measured height, so it cannot oscillate): draw the foot only when the room above the anchor
     fits both the foot and at least one whole menu row; below that, omit the foot and keep the row. Take the foot's
     height out of the scrolling list's height budget.
   - Remove the menu-hint branch from `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs` (`HINT_ID`
     continues showing the ordinary editor send hint only when no drawn menu, pill, setting, queued prompt,
     blocking/open form, steering hint, or active dictation suppresses it).
   - Update existing slash-menu hint tests (`direct_agent/tests/slash_menu.rs`, `direct_agent/tests.rs`, and
     `crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hides_the_prompt_hint_until_escape_or_send` for its open
     menu case, keeping it in `R-P8XKC`'s `enforced_by`), and add regression tests proving: the hint shows when
     Model/Effort/Permissions settings and queued prompts fill the strip; the hint hides during dictation; the
     `/permission` menu shows only one key line when modes are available and draws no `MENU_HINT_ID` in the foot when
     permission changes are unavailable; the menu at exactly `MENU_MIN_ROOM` and just below the room for a foot still
     draws one whole row (without the foot); and an overflowing menu shows `more_mark`, counts down on scroll, and
     clears at the bottom.
   - Update `R-P8XKC` and `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) and `R-51AQN`
     (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) per `### Must change`.

4. **Question form overflow cue and one-shot reveal of selected options (`form-and-menu-overflow-unmarked.md`,
   question-form part — PR 3):**
   - In `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`, reuse the shared `MoreBelow` helper from
     `components/more_mark.rs` to show when `dock.scroll` has lines below its visible edge, placed inside the existing
     `DOCK_KEYS_ID` footer slot (a flex row with the truncating key hint on the left and the non-shrinking `more_mark`
     right-aligned on the right; keep `DOCK_BLOCKED_ID` overlaying only the hint portion when an approval card waits so
     the mark stays readable, and keep `more_mark` visible even while the key hint is hidden during the 400 ms `ready`
     pause, while sending, or while disconnected). Because `DOCK_KEYS_ID` keeps its fixed `flex_basis(px(KEYS_WIDTH))`
     and height regardless of content, the footer buttons never shift under the pointer
     (`the_buttons_dont_move_when_the_text_box_loses_focus`) and minimum-window fit holds
     (`the_buttons_stay_in_view_whatever_the_form_holds`).
   - **One-shot reveal of an already-selected option (no `Enter` visibility guard):** Add a one-shot
     `reveal_choice: bool` flag on `Dock`, set when `Dock` is created and in `go`'s `moved` branch when stepping to
     another screen, and cleared on any manual scroll, highlight move, pick, or typing. In `question_dock()`, right
     after `first_row` is stored, if `reveal_choice` is true and the current screen has a selected option (whether
     selected by the agent or previously by the user), consume the flag and call
     `dock.scroll.scroll_to_item(dock.first_row + chosen_row)` (using the first chosen option's row index — confirming
     or matching `rest_cursor` rather than assuming `cursor()` always matches) so the very first frame brings the
     selected option into view. Do **not** hang the reveal on `dock.guard.arm_with` (a guard restart after an approval
     card or cover must never pull the user's scroll position back, `R-D4YBF`, `R-K1HWE`), and leave `Enter` submission
     semantics untouched (`R-P2EH0`, `R-YC4WY`).
   - Add regression tests verifying: an overflowing question form shows `more_mark`, counts down on scroll, clears at
     the bottom, keeps the mark visible during the 400 ms pause, while sending, and while disconnected, keeps
     `"Answer the approval above first"` uncut at ordinary text size beside `more_mark`, never shifts buttons, and stays
     in view at minimum height; opening or stepping (`Next` or `Back`) to a screen with an already-selected option
     (agent-selected or user-selected) below the fold scrolls it into view once; and an approval card coming and going
     while the user is scrolled down or typing in `Other` leaves the form's scroll position untouched.

5. **Truthful keyboard hints on agent question forms (`form-key-line-misstates-keys.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`, replace
     `dock_keys(&self, dock: &Dock, typing: bool)` with focus-aware `DockFocus::{Options, Field, Control, Outside}` (a
     plain four-way enum; `dock.input` already identifies the screen's single text field):
     - `DockFocus::Options` applies when `dock.engaged && dock.body.is_focused(window)` (options have focus). Show
       `Tab Other` (for a write-in field) or `Tab Answer` (for an independent optional text field) beside `↑↓ Move`,
       `Space Select`/`Space Toggle`, and `Esc Minimize` **only** when `dock.engaged && dock.body.is_focused(window)`
       AND `dock.form.text_on_screen().is_some()` AND `self.transcript.ask().is_none()` AND no `Clear selection` button
       is drawn between the options and the text field.
     - When `!dock.engaged` (editor still focused while the form is open by itself): if options are on screen, omit
       `Tab Other` / `Tab Answer` (the first `Tab` takes the form up and focuses the options, not the text box); if only
       a text field is on screen and no permission request waits, keep `Tab Answer · Esc Minimize` (true there).
     - When `DockFocus::Field` (`dock.input` is focused) and `dock.form.takes_lines(field)` is true, include
       `Shift+Enter New line` alongside `Enter Submit` / `Enter Continue` and `Esc Leave field`, and update the
       multi-line text field's hover tooltip to mention `Shift+Enter` for a new line.
     - When `DockFocus::Control` (focus on Decline, Cancel question, Back, Next, Submit, Clear selection, a step tab, or
       `dock.controls` beside the form's line) or `Stage::Review` (with focus inside the form), show `"Esc Minimize"` —
       never claiming `↑↓ Move` or `Space Select`/`Space Toggle` while Space activates the focused control.
     - When `DockFocus::Outside` (the form is taken up and focus is outside it — such as the request's Copy,
       `"Permission details"`, or the transcript, where `dock_escape` and `controls_escape` do not act), hide the hint
       and keep its room, as for a focused permission answer.
     - Keep key wording concise with the most important keys first so the longest hint fits `KEYS_WIDTH` (300 px)
       without widening it (which would wrap footer buttons sooner).
   - Add regression tests covering: options + Other box while `!dock.engaged` (no `Tab Other`), while engaged with
     options focused and no `Clear selection` (`Tab Other` shown and one `Tab` reaches the box), while engaged with
     `Clear selection` drawn (no `Tab Other`), while a permission request waits (no `Tab Other`), single-line vs.
     multi-line form text field (`Shift+Enter New line` + tooltip), focus on Decline/Cancel/Submit/Clear selection
     (`"Esc Minimize"`), focus outside a taken-up form on Copy, `"Permission details"`, or the transcript (hint blank,
     room kept), and the longest new key line in a 320 px pane with the overflow count showing. Update any existing
     `dock_keys` string assertions in `direct_agent/tests/questions.rs`.
   - Update `R-YC4WY` (`CONTRACT/direct-agents.md`) and `R-K1HWE`
     (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) per `### Must change`.

6. **Copy button on waiting permission requests (`permission-request-text-cannot-be-copied.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`ask_bar`) and
     `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, add a compact `crate::components::copy_button` (`"Copy"`,
     ID `"direct-agent-ask-copy"`, `.on_dark(true).compact()`, using `components::write_clipboard` per `R-KB6F9`)
     **outside** `direct-agent-ask-scroller` and outside the `ASK_DETAILS_ID` `scroll_stop`, in a fixed slot at the
     right of the details row (in DOM/Tab order after `ASK_DETAILS_ID` and before `options`), so:
     - **Copy** stays visible while the details scroll and renders regardless of whether `wait` (`requested_at_ms`) is
       present (`R-2G0T3`);
     - `ASK_DETAILS_ID` ("Permission details") continues to hold no focusable content (`R-7Q1B1`), and plain `Tab` from
       the editor still goes straight to the first permission answer while `Shift+Tab` walks
       `options -> Copy -> Permission details -> transcript`;
     - **Copy**'s slot never pushes the details row above its one-line floor (`self.metrics.line_height()`) at minimum
       window height, small text size, or beside an open form (`R-F20D9`);
     - **Copy** holds a tracked `FocusHandle` on `RenderedAsk`, and when the request settles, is replaced by another
       request, goes inert, or the connection changes while Copy has focus, focus returns cleanly via `forward_focus` to
       the active form field or editor (`R-8GH0R`, `R-40VYY`).
   - Build the copied text in `transcript.rs` by reusing `body_lines` (`transcript.rs:3043`) alongside `ask.title` and
     `ask.locations`, keeping what the bar shows (title, paths, content, `BodyLine::Note` labels, and `- ` / `+ `
     prefixes for removed/added lines) rather than writing a second `ToolBody` matcher. Carry the raw line beside the
     laid-out line (`diff_line_shown` / `layout_lines`) in `BodyLine` so tabs, carriage returns, escape sequences, and
     control or invisible characters in agent text are preserved verbatim in the copied text (a raw line can carry its
     own line break, so joining must neither double nor drop one). Warn on hover when the copied text holds a character
     the bar spells out: judge each path and location as one value with `farhelm_proto::text::needs_spelling_out` (since
     the bar does not lay those out) and the title and content with `needs_disclosure`
     (`"Copy the exact request text, including hidden characters"` vs. `"Copy the exact request text"`).
   - Keep **Copy** usable (undimmed, with its own hover help and spoken name) during the 400 ms answer guard and while
     an approval card waits (copying is harmless and answers nothing), omit it while `self.inert` is true, do not mark
     it `.discards(true)`, and ensure it fires no permission answer shortcut. Update nearby inline comments in `ask_bar`
     and `slash.rs` (citing rule IDs rather than restating contracts).
   - Add regression tests verifying: Copy of both `Diff` and `Patch` requests copies what the bar shows with raw
     unescaped agent text (including tabs, line endings, and hidden characters when present) even when
     scrolled/overflowed; the hover warning fires when hidden characters are present in title/content OR when a path or
     location contains a line break or tab (`needs_spelling_out`); Copy works during the 400 ms guard and while an
     approval card waits without answering the request; renders and works when `wait` is `None`; is omitted when inert;
     preserves `Tab` from editor to first answer and `Shift+Tab` order; recovers focus when the request settles, is
     replaced, goes inert, or the connection changes while Copy has focus; and fits at the smallest window and beside an
     open form (no redundant clipboard-counter test needed since `a_copy_button_click_counts_as_a_clipboard_write`
     covers every `copy_button`).
   - Update `R-N40W8` (`CONTRACT/direct-agents.md`), `R-NZ6AQ`, and `R-7Q1B1`
     (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) per `### Must change`, and record the maintainer's
     2026-12-29 `permission-copy-format` = `raw-with-warning` confirmation in `spec-lore/HISTORY.md`
     (`R-N40W8, R-NZ6AQ`) and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (`R-NZ6AQ`, citing
     `R-N40W8` in the root history) per `R-SMCM7`.

7. **Effort bookkeeping and TODO removal:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - PR 1: `restored-prompt-caret-at-start.md`, `attachment-chip-click-removes-it.md`
     - PR 2: `slash-menu-key-hint-never-shown.md`
     - PR 3: `form-key-line-misstates-keys.md`, `form-and-menu-overflow-unmarked.md`,
       `permission-request-text-cannot-be-copied.md`
   - In the last code PR (PR 3), remove this plan's entry from `TODO.md`.
   - Leave `efforts/user-experience-tweaks.md` untouched (this is an ordinary code plan — do not edit `Status:`,
     direction, existing decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/planning.md` and `plans/.agents/executing.md`, step 11).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"); add a brief factual pointer note in `website/docs-notes.d/` only if a
     non-obvious gotcha would otherwise be missed from the diff and `CONTRACT/`.

## Decisions already made

Do not silently reverse these settled decisions:

1. **Scope and focus (effort triage):** Keep changes focused, clean, and unambiguous per
   `efforts/user-experience-tweaks.md` and Product Council principles; drop out-of-scope polish rather than inventing
   new subsystems.
2. **Already-fixed exclusion:** `up-in-wrapped-prompt-swaps-draft.md` and the history-walk/handback portions of
   `restored-prompt-caret-at-start.md` were already fixed in PR #7172 (`caret_visual_row`, `replace_prompt`,
   `recall_caret`, `end_caret`). Do not duplicate or churn that work.
3. **Attachment chip click safety (settled by TODO entry):** Only `×` removes an attachment while removal is possible;
   clicking the filename does nothing, hovering it shows the whole escaped filename, and `pasted-<n>` numbering
   continues across session switches in both chats and terminals. No image preview subsystem.
4. **Question form selected options (settled by TODO entry & scope review):** Show `more_mark` on overflowing forms and
   reveal an already-selected option once each time the form opens or changes step; do not add a separate `Enter`
   visibility guard (leaving `R-P2EH0` and `R-YC4WY`'s `Enter` semantics intact).
5. **Execution mode and review gate:** Explicit `no-workhorse` mode (stopping `scode-galaxy-brain` if active) and per-PR
   review gate Option 1 (single fresh-context `opus` agent at `high` effort with the general charter), unless overridden
   in `## Decisions`.
6. **Permission request Copy format (`permission-copy-format` = `raw-with-warning`, settled by the maintainer):** The
   **Copy** button on a waiting permission request copies the exact raw request text (title, paths, and body/diff,
   preserving tabs, escape sequences, and control or invisible characters verbatim — matching `Copy draft` and approval
   cards' `Copy ID`) and warns on hover when hidden characters are present
   (`"Copy the exact request text, including hidden characters"` vs. `"Copy the exact request text"`). Do not switch to
   copying escaped display text.

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort findings:** The six kept findings under `efforts/user-experience-tweaks/`
  (`restored-prompt-caret-at-start.md`, `attachment-chip-click-removes-it.md`, `slash-menu-key-hint-never-shown.md`,
  `form-key-line-misstates-keys.md`, `form-and-menu-overflow-unmarked.md`,
  `permission-request-text-cannot-be-copied.md`) and the settled decisions above.
- **Binding repository constraints:** `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "Tests
  and validation"), `plans/AGENTS.md`, `plans/.agents/executing.md`, `efforts/AGENTS.md`, `website/AGENTS.md` ("Regular
  changes do not edit docs pages"), and every rule listed in `## Spec compliance`.
- **Planner-proposed implementation choices (with reuse rationale):**
  - **Reuse `TextInputState::replace_prompt` + `end_caret` in `ensure_composer` (with `reveal_after_layout` fallback if
    first layout has not run):** Avoids adding selection state to `PromptDraft` while matching `put_back` and
    `put_clear_back` exactly.
  - **Move `pasted` out of `Attachments` into a dedicated map in `SessionUploads` (`terminal/attachments.rs`):** One
    counter per `UploadTarget` inside the UI session (separate from the upload queues map so `active_targets` stays
    accurate) fixes both chats and terminals across remounts and resets cleanly on UI-session reset without duplicate
    filename-parsing seeding.
  - **Split unlocked attachment chips into `StatusMark` label + compact `×` `Button`, while keeping Replace-locked chips
    as a single `.busy(true)` control without `×`:** Reuses `StatusMark` + `HoverHelp::paragraphs` (`R-VVCRW`, avoiding
    `R-AVV1M`'s eight-line short-help clamp), avoids nested controls, and preserves `replace-readonly-prompt-box.md`'s
    locked-chip contract and tests intact.
  - **Extract shared `MoreBelow` into `components/more_mark.rs`:** Gives `approvals/card.rs`, `slash.rs`, and
    `question_dock.rs` one shared blank-listener `on_children_prepainted` -> `window.defer` refresh element instead of
    copying that tricky wiring three times, while each caller keeps its own container, height, and alignment.
  - **One-shot `reveal_choice` flag on `Dock` consumed right after `first_row` is stored in `question_dock()`:** Works
    on both initial form open and `Next`/`Back`/tab/`Edit` step changes on the first frame, and never re-triggers when a
    cover restarts `dock.guard` (`R-D4YBF`).
  - **Reuse `components::copy_button` outside `direct-agent-ask-scroller`, fed by `transcript.rs`'s `body_lines`:**
    Keeps Copy visible while details scroll, leaves `ASK_DETAILS_ID` focus-free (`R-7Q1B1`), avoids a second `ToolBody`
    formatter, preserves exact raw lines alongside laid-out display lines for the settled `raw-with-warning` copy
    behavior (checking paths/locations with `needs_spelling_out` and title/content with `needs_disclosure`), and routes
    writes through `components::write_clipboard` (`R-KB6F9`).

### PR slicing

1. **PR 1: `plan/prompt-and-form-ergonomics/01-draft-caret-and-attachment-chips`**
   - `DirectAgentView::ensure_composer` caret at end + scroll check (`view.rs`), `DirectAgentView::chip_list` split
     (unlocked chips) + preserved Replace-locked single busy control with `HoverHelp::paragraphs` full-name hover
     (`view.rs`), `SessionUploads` dedicated single-source `pasted` counter map (`terminal/attachments.rs` +
     `GENERATED_NAME_PREFIX` comment), `R-F8PMQ`, `R-1S9PD`, and `R-E2PP7` updates, regression tests (chat + terminal
     paste numbering), changelog fragment, and removal of `restored-prompt-caret-at-start.md` and
     `attachment-chip-click-removes-it.md` (+ `INDEX.md`).
2. **PR 2: `plan/prompt-and-form-ergonomics/02-slash-menu-footer-and-overflow`**
   - Shared `MoreBelow` helper extracted from `approvals/card.rs` (with its settling comment) into
     `components/more_mark.rs`, non-scrolling foot on slash menu (`slash.rs`) with `MENU_HINT_ID` (omitted on
     `/permission`, hidden during dictation) + `MoreBelow` overflow cue without changing `MENU_MIN_ROOM` or
     `child_indexes`, removal of menu-hint branch from `prompt_strip.rs`, `R-P8XKC`, `R-F20D9`, and `R-51AQN` updates,
     regression tests (including `session_pane/tests.rs` and unavailable `/permission`), changelog fragment, and removal
     of `slash-menu-key-hint-never-shown.md` (+ `INDEX.md`).
3. **PR 3: `plan/prompt-and-form-ergonomics/03-form-keys-overflow-and-ask-copy`**
   - Focus-aware `dock_keys` (`DockFocus::{Options, Field, Control, Outside}`) + multi-line tooltip
     (`question_dock.rs`), `MoreBelow` in `DOCK_KEYS_ID` + one-shot `reveal_choice` on `Dock` (`question_dock.rs`),
     `Copy` button outside `direct-agent-ask-scroller` with focus recovery (`view.rs`) copying what the bar shows with
     raw unescaped agent text and hidden-character hover warning (`needs_spelling_out` for paths/locations,
     `needs_disclosure` for title/content) via `body_lines` (`transcript.rs`), `R-YC4WY`, `R-K1HWE`, `R-N40W8`,
     `R-NZ6AQ`, and `R-7Q1B1` updates, `R-SMCM7` history entries in `spec-lore/HISTORY.md` and
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, regression tests, changelog fragment, removal of
     `form-key-line-misstates-keys.md`, `form-and-menu-overflow-unmarked.md`, and
     `permission-request-text-cannot-be-copied.md` (+ `INDEX.md`), and removal of this plan's `TODO.md` entry.

### Validation

Choose and report validation checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`,
`.agents/test-authoring.md` (supplying `.agents/test-authoring.md` verbatim to the per-PR reviewer whenever tests
change), and the applicable entries in `.agents/validation.md` (using boats or the SSH test worker when configured per
`plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted GPUI tests via `python3 scripts/record-test-run.py` covering `direct_agent::tests::`,
  `direct_agent::tests::slash_menu::`, `direct_agent::tests::strip::`, `direct_agent::tests::questions::`,
  `direct_agent::tests::undelivered::`, `terminal::attachments::tests::`, `approvals::`, and `session_pane::tests::`.
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`).
- `cargo fmt --all -- --check` and `cargo clippy -p farhelm-gui --all-targets -- -D warnings`.
- `python3 -B scripts/spec-for check` and `python3 -B scripts/todo-picker.py check`.
- `python3 releasing/check-changelog.py format` and `dprint check` on touched Markdown files.
- GUI golden check (`scripts/check-gui-goldens.py`, updating `goldens.txt` and publishing via `scripts/gui-goldens.py`
  per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", if any golden scene visibly changes due to the
  chip layout, slash menu foot, question form hints/overflow mark, or ask bar Copy button).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding local image caching/preview
overlays, adding an `Enter` visibility guard on question forms, adding text-selection machinery to `ask_bar`, modifying
`PromptDraft` persistence, or building a custom scrollbar instead of reusing `more_mark`), run a fresh-context review at
your own model and effort with this exact charter verbatim:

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
  "Executing one plan", step 6 (`main@origin`, or this plan's own open `plan/prompt-and-form-ergonomics/*` PRs on resume
  — never another plan's PRs). Stay on that base for the rest of the run: do not rebase onto `main@origin` mid-stack or
  before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmarks `plan/prompt-and-form-ergonomics/01-draft-caret-and-attachment-chips`,
  `plan/prompt-and-form-ergonomics/02-slash-menu-footer-and-overflow`, and
  `plan/prompt-and-form-ergonomics/03-form-keys-overflow-and-ask-copy`.
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure an existing PR in place rather than stacking a corrective commit on top (including across resumed runs).
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and `AGENTS.md`, "Changelog fragments" (noting any divergence from
  `## Release note` in the fragment's context paragraphs per `plans/.agents/executing.md`, step 8).
- Leave `efforts/user-experience-tweaks.md` to plan review; do not edit user-facing docs pages under
  `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Review gate

Before finishing each PR in the stack, delegate an independent review of its changes to a single fresh-context agent on
**`opus` at `high` effort** (no skill; not a swarm). Launch it natively when `opus` at `high` effort is available as a
native sub-agent type, or through `$scode-harness-shellout` otherwise; do not hardcode a launch command.

Give the reviewer the root of the executing checkout (filled in at run time), the commit range or bookmark to review,
the relevant acceptance criteria from this goal file, the full text of `.agents/test-authoring.md` verbatim (whenever
the PR changes tests), a private findings file in your scratch directory, and this charter verbatim:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not**
run a per-PR spec-compliance review; whole-stack spec-compliance review runs once before delivery at step 11. Because
this stack adds and updates user-visible in-app wording (chip tooltips, slash menu foot, form key hints, multi-line
field tooltip, Copy button tooltip), also run step 11's single holistic user-facing text review (`gemini-4-neon` at
`high` effort via Antigravity, per `.agents/user-facing-text-review.md`) once over the whole stack before delivering the
report.

## Decision logging

Log major design decisions in `log.md` inside the `plan/prompt-and-form-ergonomics` record as they happen, tagged with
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
  write and cold-read the Blocked question per `plans/.agents/maintainer-writing.md`, push records, run `queue block`,
  and close). Things the maintainer should know, effort reassessment notes, and optional follow-ups go into the delivery
  report as statements, never as questions or blocks.

## Done criterion

The goal is achieved when all three draft PRs (`plan/prompt-and-form-ergonomics/01-*` through `03-*`) exist on GitHub as
open draft PRs (not marked ready and not merged), each has passed its `opus` `high` review gate and required validation
checks, all six kept findings are removed from `efforts/user-experience-tweaks/` and its `INDEX.md`, this plan's
`TODO.md` entry is removed in PR 3, and any latest `## Decisions` entry is satisfied. Running step 11's whole-stack
spec-compliance review, running step 11's holistic user-facing text review, and delivering the report (with the effort
reassessment) are the executor's closing steps (`plans/.agents/executing.md`, steps 11–12), not part of the goal itself.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Planning routing commands

- **Planned paths (2 shards; 293.5 KB must-read specs, 0 legacy bytes; 0 errors, 7 pre-existing warnings on touched
  paths):**
  `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/direct_agent/transcript.rs crates/gui/farhelm-gui/src/terminal/attachments.rs crates/gui/farhelm-gui/src/components/more_mark.rs crates/gui/farhelm-gui/src/approvals/card.rs crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md CONTRACT/direct-agents.md CONTRACT/attachments.md crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs crates/gui/farhelm-gui/src/terminal/attachments/tests.rs crates/gui/farhelm-gui/src/session_pane/tests.rs`
- **Affected product parts (1 shard each):**
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part attachments`
  - `python3 -B scripts/spec-for --part keyboard-focus`

### Must honor

- `CONTRACT/direct-agents.md`, `R-ATSYP`: Preserve prompt history recall, wrapped-row arrow navigation, selection
  restoration on stepping back out, and caret-at-end placement on recalled and returned messages.
- `CONTRACT/direct-agents.md`, `R-QHC43`, `R-3VV6W`, and `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`,
  `R-F20D9`: Keep prompt strip Model, Effort, Permissions, queued counts, and context gauge visible while the slash menu
  is open; at minimum height keep one line of the waiting permission action and two rows of answers beside an open form.
- `CONTRACT/direct-agents.md`, `R-TVR0D`, `CONTRACT/desktop-chrome-and-ui.md`, `R-4J7VJ`,
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `R-67S0N`, and
  `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `R-7KPFS`, `R-BHA03`, `R-95RYK`, `R-3K9DF`: Escape and
  direction-isolate all host/agent filenames and permission request text in display, accessible names, and hover help
  tooltips; every control keeps hover text.
- `CONTRACT/direct-agents.md`, `R-N40W8`, `R-YC4WY`, and `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`,
  `R-K1HWE`: Preserve the 400 ms guard, per-option presentation on permission answers, form button reachability at
  minimum window and largest text, no sending without an explicit action, and no answer triggered by Copy or focus on
  Copy.
- `CONTRACT/helm-connection.md`, `R-P2EH0`, `R-G9KB0`, and `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `R-TS3VJ`:
  Enter honors what the user picked, even after scrolling; actions count only once their frame has been shown.
- `CONTRACT/attachments.md`, `R-PGWZB`, `R-PRYFD`, `R-FSQB0`, `R-EDBS2`, and
  `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, `R-6YTCT`: Preserve 32-attachment slot accounting, removable
  chips, non-blocking uploads, and UI-session upload ownership/retirement on reset when the paste counter moves beside
  uploads.
- `CONTRACT/keyboard-focus.md`, `R-R6TZG`, `R-Y35VV`, `R-6V6DF`, `R-9GM3R`, `R-1AA63`, `R-W4PPP`, and
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, `R-8GH0R`, `R-4XB1H`: Keep status/warning/busy state accessible, keep
  Escape cancelling active dictation before the slash menu, keep pointer hover from moving the slash menu's keyboard
  highlight, keep double-click protection on permission options and form Submit/Decline/Cancel, keep chip list
  keyboard-scrollable, reveal by the least distance, and recover focus cleanly whenever a focused Copy button unmounts
  on request settlement, replacement, inert state, or connection change.
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, `R-35JH4`, `R-JARBF`, `R-RWZ0K`, `R-AVV1M`, `R-VVCRW`: Preserve what
  may open a layer, the never-focus slash menu's room cap above its anchor, short help's 280 px / eight-line bound, and
  paragraph help's 440 px unclamped layout for chip full-name and Replace-lock hover help.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `R-NJES0`, `R-XY93X`, `R-KB6F9`, `R-2ZY9Q`, `R-ZXHK1`, `R-D4YBF`,
  `R-4QMTF`, and `CONTRACT/file-links.md`, `R-1JGRX`: Require label, hover help, and role on all controls; keep chip
  label and `×` as siblings (never nested controls, matching the `R-CVYYR` precedent in `terminal/INTERNALS.md`);
  register chip `×` removal as `.discards(...)` when editing the kept draft; route permission-request Copy through
  `components::write_clipboard` so pending file-contents copies stand down; keep an open form's scroll stop giving Up,
  Down, and Space to its options; keep one-shot reveals from disturbing subsequent manual scrolling; keep page keys
  working from controls inside scrolling regions; use only theme tokens.
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `R-CZFGC`, `R-A70GF`, `R-XJGTX`,
  `CONTRACT/harness-antigravity.md`, `R-7SXR6`, `CONTRACT/harness-codex.md`, `R-H7VBZ`, `R-ADNGT`,
  `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`, `R-0Y33Y`, and
  `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`, `R-75PZX`: Keep parked-set protection, put-back note behavior,
  steering and Queue hints, access-granting form requirements, terminal text-size scaling, attention signaling, and pane
  mounting intact.
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, `R-40VYY`, `R-2TX7X`, `R-04EA0`, `R-DBDAA`, `R-51AQN`:
  Preserve focus forwarding, form model semantics, dictation range tracking, Escape/`Ctrl+C` semantics, no slash menu
  opening on draft restoration, unchanged `MENU_MIN_ROOM` and `child_indexes`, PageUp/PageDown reading of the full pick
  note, and `/permission`'s stricter checks.
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-2G0T3`, `R-FW5K0`, and
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `R-BGGMT`: Copy reads the pending request as it arrived and works
  without a request time; form answers and diff drawing behave as before.
- `CONTRACT/agent-cli-approvals.md`, `R-ZGZWJ`, `R-NXJE0`, `R-AVDHZ`, `R-WSGMQ`, `R-V4DS0`,
  `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`, `R-B9RH8`, and
  `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`, `R-P3E9Z`, `R-83KZX`: Approval cards keep copying raw values,
  keep their fixed parts and whole-window fallback intact, and keep their `MoreBelow` line above the answers (blank when
  nothing is hidden, counting in the region's minimum height) when adopting the shared helper.
- `CONTRACT/global.md`, `R-569FE`, `R-BN9KY`, `R-KJ5VF`: Agent text remains untrusted; same operation keeps consistent
  behavior across surfaces.
- `crates/gui/farhelm-gui/src/store/CONTRACT.md`, `R-J76YW`, `R-PFA82`: Paste counters live in UI-session memory only
  and end on UI-session reset.
- `INTERNALS.md`, `R-SMCM7`, `R-48XTJ`, `R-F64VS`, `R-CH45P`, `R-7NVTN`: Record maintainer confirmations in `spec-lore/`
  history; no per-harness branching in shared GUI code; maintainer-confirmed form, approval-card, and dictation
  decisions change only by explicit answer; no disk leftovers or start-up sweeps.
- `crates/INTERNALS.md`, `R-WKWRY`, and `crates/gui/INTERNALS.md`, `R-G645K`: Keep clippy clean with no panicking
  `unwrap`/`expect` on GUI callback paths.

### Must change

Each edit below is an explicit step in the PR whose code makes the old rule false. Merge cleanly with the edits
`replace-readonly-prompt-box.md` lands on `R-F8PMQ`, `R-1S9PD`, `R-P8XKC`, `R-51AQN`, `R-YC4WY`, and `R-7Q1B1`, and wire
the new or updated tests into each rule's `enforced_by:`.

1. **`R-F8PMQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1) — _follows directly from settled
   behavior_
   - **Current summary:** `... and a view made again opens on them, including after Restart.`
   - **Proposed summary:**
     `... and a view made again opens on them with the caret at the draft's end, including after Restart.`
   - **Proposed detail (after `Seed a new editor from that copy, including after Restart.`):**
     `Put the caret at the end, as for a recalled message (R-ATSYP).`

2. **`R-1S9PD`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1) — _follows directly from settled
   behavior_
   - **Current summary:** Describes chips only as `visible and removable`.
   - **Proposed summary addition:**
     `While a chip can be removed, only its × removes it, and hovering its name shows the whole escaped name.`
   - **Current detail:** `Each completed upload gives the draft a removable chip.` (plus
     `replace-readonly-prompt-box.md`'s Replace-locked chip wording).
   - **Proposed detail:**
     `Each completed upload gives the draft a removable chip. While removal is possible, only the chip's × removes it; a click on the name does nothing, and hovering it shows the whole escaped name.`
     Preserve `replace-readonly-prompt-box.md`'s locked-chip clause (one busy control without `×`, with full escaped
     name and lock reason in hover help), and cite `R-E2PP7` for `pasted-<n>` numbering.

3. **`R-E2PP7`** (`CONTRACT/attachments.md`, PR 1) — _follows directly from settled behavior_
   - **Current summary:** ``named \``pasted-<n>.txt\` (numbered with pasted images)`
   - **Proposed summary:** ``named \``pasted-<n>.txt\` (numbered with pasted images, going on across session switches)`
   - **Proposed detail:**
     `Each terminal or chat has its own numbers. They go on when the user leaves the session and comes back, and start over when the window reconnects to the helm or the app restarts.`

4. **`R-P8XKC`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 2) — _follows directly from settled
   behavior_
   - **Current detail:** Describes the slash menu's key hint as part of the prompt strip's fallback hint
     (`When shown for a drawn menu, the hint says Esc closes it. Only with a highlight does it say what Enter and Tab do.`).
   - **Proposed detail:**
     `A drawn menu shows its own hint in a non-scrolling foot, whatever the strip holds, where there is room for it beside one whole row (R-51AQN). It says Esc closes the menu, and only with a highlight what Enter and Tab do. The permission menu has no foot hint. It keeps its own line of keys while a mode can be chosen. The strip shows no hint while a menu is drawn.`
     Keep dictation hiding (`R-Y35VV`) intact and keep
     `session_pane/tests.rs::voice_hides_the_prompt_hint_until_escape_or_send` in `enforced_by:`.

5. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 2) — _follows directly from settled
   behavior_
   - **Current detail:** `With no pill, setting or queued prompt, the key hint (R-P8XKC) takes the settings' place.`
   - **Proposed detail:**
     `With no pill, setting, queued prompt or drawn menu, the ordinary key hint (R-P8XKC) takes the settings' place.`

6. **`R-51AQN`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 2) — _follows directly from settled
   behavior_
   - **Current detail:** ``Account for the footer in layout without changing \``child_indexes\` or \`MENU_MIN_ROOM\`.`
     (referring to the scrolling pick note).
   - **Proposed summary addition:** `Where there is room, the menu's foot shows its keys and how many lines are below.`
   - **Proposed detail:** Rename the existing scrolling pick footer reference to "the note" so it cannot be confused
     with the non-scrolling foot, and add:
     ``Below the scrolling rows, a menu's foot holds its key hint (R-P8XKC) and how many lines are out of view below. The count goes down as the user scrolls and is gone at the end. Leave the foot out where the room above the anchor can't hold it and one whole row. It changes neither \``child_indexes\`
     nor \`MENU_MIN_ROOM\`.`

7. **`R-YC4WY`** (`CONTRACT/direct-agents.md`, PR 3) — _follows directly from settled behavior_
   - **Current text:** Silent on a form overflow cue, initial reveal of an already-selected option, and focus-accurate
     form key hints.
   - **Proposed summary addition:**
     `Say how much of the form is below. Each time the form opens or changes step, bring an option already selected there into view once. Name only the keys that act where focus is.`
   - **Proposed detail addition:**
     `When part of the form is out of view below, say how many lines remain without moving the buttons. Each time the form opens or changes step, scroll an option already selected there into view once, whether the agent or the user selected it. The line of keys names only what the keys do where focus is, and is blank while focus is outside a form the user has taken up.`

8. **`R-K1HWE`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 3) — _follows directly from settled
   behavior_
   - **Current detail (footer slot):**
     `Leave the slot blank for every other refusal, including sending or disconnect with an approval card waiting.`
   - **Proposed detail replacement (footer slot):**
     `Leave the hint's part of the slot blank for every other refusal, including sending or disconnect with an approval card waiting. The count of lines below (R-YC4WY) stays.`
   - **Proposed detail addition:**
     `A form's key hint follows R-YC4WY. A guard that starts over does not scroll the form again.`

9. **`R-N40W8`** (`CONTRACT/direct-agents.md`, PR 3) — _confirmed with the maintainer (`permission-copy-format` =
   `raw-with-warning`) and aligned with `R-YC4WY` / Copy_
   - **Current summary:** `The bar is dimmed and its line of answer keys is blank while it takes no answer, ...` (silent
     on Copy).
   - **Proposed summary edits:** Change `The bar is dimmed` to `The answers are dimmed`, and add:
     `Copy takes the request's text as shown but raw, says on hover when it has hidden characters, and works while answers are held back, except on an inert surface, which has none.`
   - **Current detail:** `its buttons are dimmed`, `Each button's hover text says the same`, and
     `Otherwise the slot stays blank until the actions are available again.` (silent on Copy).
   - **Proposed detail edits:**
     - Change `its buttons are dimmed` to `its answer buttons are dimmed` and `Each button's hover text says the same`
       to `Each answer button's hover text says the same`.
     - Replace `Otherwise the slot stays blank until the actions are available again.` with
       `Otherwise the hint stays blank until the actions are available again. The count of lines below (R-YC4WY) stays visible throughout.`
     - Add:
       `Copy beside the request puts on the clipboard what the bar shows, in full: the title, paths and content, with the bar's change marks and labels. The agent's text goes raw, never escaped. Its hover help says so when that text has hidden characters. It answers nothing, so it works during the guard and while an approval card waits. An inert surface has no Copy.`

10. **`R-NZ6AQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 3) — _confirmed with the maintainer
    (`permission-copy-format` = `raw-with-warning`)_
    - **Current detail:**
      `A waiting form isn't in the transcript and can't be selected as rows. While its text field has focus, copying means that field's selection, as the editor's.`
    - **Proposed summary addition:** `A waiting permission request's Copy takes its raw text instead (R-N40W8).`
    - **Proposed detail addition (right after
      `While its text field has focus, copying means that field's selection, as the editor's.`):**
      `A waiting permission request can't be selected as rows either. Its Copy button writes the raw text through the same tracked writer, an exception to copying what is drawn (R-N40W8).`

11. **`R-7Q1B1`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 3) — _follows directly from settled
    behavior_
    - **Current detail:**
      `... passes any attachment buttons, the "Missing attachments" stop while that reminder shows (R-A70GF) and any permission buttons in the tab order, then the "Permission details" stop when a request is pending, ...`
      and `Permission details have no focusable content.`
    - **Proposed detail:** Insert `the request's Copy button where buttons are in the tab order,` before
      `then the "Permission details" stop`, and add:
      `Copy stands outside the scrolling details and stays in view. Plain Tab from the editor still goes to the first answer.`
      (`Permission details have no focusable content` stays true because Copy stands outside
      `direct-agent-ask-scroller`.)

12. **History records (`spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, PR 3)
    — `R-SMCM7`**
    - **`spec-lore/HISTORY.md` (dated `2026-12-29`):**
      `(R-N40W8, R-NZ6AQ): the maintainer chose that Copy on a waiting permission request takes the raw text and warns on hover when it has hidden characters, rather than copying the escaped text shown. Source: planning questions of plan prompt-and-form-ergonomics.`
    - **`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (dated `2026-12-29`):**
      `(R-NZ6AQ): the maintainer chose that Copy on a waiting permission request writes the raw text through the tracked clipboard writer and warns on hover when hidden characters are present, an exception to copying what is drawn. See R-N40W8 in the root history. Source: planning questions of plan prompt-and-form-ergonomics.`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No — GUI-local layout, focus, key hints, copy button, and in-memory paste counter.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No — `SessionUploads` paste counters and `MoreBelow` state live in UI-session memory
    only; no database or file format changes.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Older/newer component wire/persisted format/default/snapshot fixture: No.
  2. Surviving restart of helm, supervisor, or desktop app / running session across update: No.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** — touches the waiting
     permission-request surface (adding a Copy button for untrusted agent request text, copying exact raw text with a
     hidden-character hover warning per the maintainer's settled `permission-copy-format` = `raw-with-warning` choice).
     Contracts opened: `CONTRACT/direct-agents.md` (`R-N40W8`, `R-YC4WY`, `R-QHC43`, `R-ATSYP`, `R-TVR0D`),
     `CONTRACT/attachments.md` (`R-PGWZB`, `R-E2PP7`, `R-PRYFD`), `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-Y35VV`,
     `R-6V6DF`, `R-9GM3R`), `CONTRACT/global.md` (`R-569FE`, `R-BN9KY`), `CONTRACT/agent-cli-approvals.md` (`R-NXJE0`,
     `R-ZGZWJ`, `R-WSGMQ`, `R-V4DS0`), `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-8GH0R`),
     `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-P8XKC`, `R-67S0N`, `R-F20D9`),
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-K1HWE`, `R-51AQN`, `R-7Q1B1`, `R-1S9PD`, `R-F8PMQ`,
     `R-NZ6AQ`), `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-XY93X`, `R-KB6F9`, `R-95RYK`, `R-NJES0`,
     `R-3K9DF`, `R-D4YBF`), and `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` (`R-B9RH8`). No guard is weakened;
     all required rules are routed by the touched manifests.
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies / N/A — every new or
  modified interaction here (restoring caret at end, clicking chip `×`, showing menu/form hints and `MoreBelow`,
  revealing a selected form option once, and clicking **Copy** to write the system clipboard synchronously) is local and
  synchronous in memory with no new asynchronous operation or overlap.

### Execution-time review and repeat rule

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11, and govern any follow-up edits under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change
not listed under `### Must change` above that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that
need the maintainer") is a block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do
not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
