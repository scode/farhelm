# Goal: Keep the active typing line in view as an agent-form answer box wraps

## Goal and acceptance criteria

Whenever a growing text box inside a scrolling panel grows from soft wrapping, `Shift+Enter`, pasted multi-line text, or
revealed hidden-character copy wrapping above the box, keep the active typing line smoothly in view by scrolling the
enclosing scroll region just far enough to show the caret line — without jumping to the top of the box, without fighting
manual scrolling, and without scrolling on pointer clicks, programmatic refreshes, or idle redraws.

Deliver one focused draft PR (`plan/question-box-scroll-cursor/01-caret-line-scroll-reveal`) that satisfies every
criterion below:

1. **Shared bounds-reveal helper in `focus` (`crates/gui/farhelm-gui/src/focus.rs`):**
   - Add `pub(crate) fn reveal_bounds(target: &FocusHandle, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App)`
     beside `focus::reveal_control`, extracting the shared innermost-first `ScrollRegion` loop (with `REVEAL_MARGIN` and
     `moved(&entry.regions)` delta accounting per `R-SDZDW`) so `reveal_control` delegates to `reveal_bounds` using
     `entry.bounds`.
   - `reveal_bounds` moves no focus (`R-J71VR`), ignores controls not drawn in the current frame (`R-RQADB`), and
     requests a frame (`window.refresh()`) only when a scroll offset actually changes (`R-SDZDW`).
2. **Automatic edit-driven reveal in shared `TextInput` (`crates/gui/farhelm-gui/src/components/text_input.rs`):**
   - Piggyback on `TextInputState::assemble`'s existing `InputEvent::Change` subscription (skipping programmatic
     `set_text` so background refreshes never arm a reveal per `R-RBT5F`) with a one-shot `Rc<Cell<bool>>` flag.
   - Arm reveal on **user edits only** (typing, pasting, `Shift+Enter`, backspace, IME commit), never on pointer clicks
     (`R-4XB1H`), arrow-key navigation alone, programmatic `set_text`, idle redraws, or timer ticks.
   - **Growing boxes (`Field::Area` and `Field::Composer`)** inside any `focus::scroll_region` (automatic across
     agent-form answer boxes, New session's Initial prompt, Templates, Feedback, and Settings; no-op for the main
     direct-agent composer, which sits outside any `focus::scroll_region`):
     - Compute the active caret line's bounds using GPUI Kit's **documented** `TextareaState::range_to_bounds` at
       `selected_range().end` clamped vertically to `input_bounds()` (falling back to `input_bounds()` when `None`). Do
       **not** reuse `BlockCaret::row_at_wrap` or Kit's doc-hidden `cursor_layout` (which the 2026-12-24 decision in
       `spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md` restricts to `BlockCaret` alone).
     - Schedule `focus::reveal_bounds` via `window.defer` from `TextInput::render` (matching `SelectList::render` in
       `components/select.rs`), never calling `window.refresh()` synchronously inside a `canvas` prepaint closure
       (`R-6A4K7`, `R-SDZDW`) and never calling `window.on_next_frame` directly (`R-S3PJN`). Clear the one-shot flag
       immediately so manual wheel/trackpad/scrollbar scrolling is never fought.
     - Once a growing box hits `GROWING_MAX_ROWS` and scrolls internally, clamping to `input_bounds()` keeps the visible
       caret line in view without overshooting past the box.
   - **Single-line fields (`Field::Line` and `Field::Row`)** inside any `focus::scroll_region`:
     - On user edit while focused, schedule `focus::reveal_control` via `window.defer` so single-line formatted
       agent-form fields (dates, emails, URIs) stay in view when hidden-character escaped copy appears or wraps above
       them (`R-YC4WY`, `R-7Q1B1`).
3. **Clean up `question_dock.rs` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`):**
   - Remove the coarse `spelled_out_lines` line-count heuristic (replace with a simple boolean for rendering the escaped
     copy and `HIDDEN_TEXT` footer notice) and delete `dock.text_row` / `scroll_to_item(row)` edit scrolling.
   - Keep `input_unseen` solely for initial first-draw reveal of a newly focused field, switching `reveal_field` from
     `dock.scroll.scroll_to_item(row)` to `focus::reveal_control(&focus, window, cx)` (deferred out of prepaint).
   - Keep a small guard in `read_field` for uncommitted IME marked text that changes the spelled-out hidden-character
     copy above a focused field (since uncommitted IME marked text may not fire `InputEvent::Change`), triggering the
     same deferred reveal helper without jumping to the top of the box.
4. **Tests, specs, and bookkeeping:**
   - Add real-text GPUI tests (`R-VE9DD`, `.agents/test-authoring.md`) in
     `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs` and
     `crates/gui/farhelm-gui/src/components/tests/dialog.rs` (plus `focus_tests.rs` as appropriate) covering:
     - soft wrapping and `Shift+Enter` keeping the active typing line in view smoothly;
     - hidden-character escaped copy wrapping above both a multi-line `Field::Composer` box and a single-line formatted
       `Field::Line` field without jumping to the top;
     - manual scrolling not fought across idle redraws / ticks;
     - `GROWING_MAX_ROWS` clamping without overshoot;
     - pointer click (`R-4XB1H`) and programmatic `set_text` (`R-RBT5F`) not triggering scroll;
     - shared `DialogFrame` growing box (e.g. Initial prompt) inheriting the same behavior automatically.
   - Add the two new module contract rules listed under `## Spec compliance` `### Must change` (in
     `crates/gui/farhelm-gui/src/focus/CONTRACT.md` and `crates/gui/farhelm-gui/src/components/CONTRACT.md`, wired to
     the new tests in `enforced_by`).
   - Remove the source TODO entry from `TODO.md`.

## Decisions already made

- **No hidden GPUI Kit API reuse:** Use Kit's documented `TextareaState::range_to_bounds` clamped to `input_bounds()`
  instead of `BlockCaret::row_at_wrap` / `cursor_layout`, keeping the 2026-12-24 decision untouched.
- **Trigger (edits only):** Maintainer chose edits only (`InputEvent::Change`, excluding programmatic `set_text`, plus
  the small IME hidden-character guard in `question_dock.rs`) rather than adding a second mechanism for keyboard arrow
  navigation.
- **Scope (automatic across all `focus::scroll_region`s):** Maintainer chose automatic behavior for all growing boxes
  inside any `focus::scroll_region` (no per-dialog opt-in flag).
- **Single-line fields:** Maintainer chose handling `Field::Line` / `Field::Row` edit reveal in shared `TextInput` (via
  `focus::reveal_control`), letting `question_dock.rs` drop its duplicate row-scrolling logic.
- **PR slicing:** One focused PR (avoids transient double-scroll conflicts between `text_input.rs` and
  `question_dock.rs`).
- **Execution mode:** Explicit no-workhorse mode.
- **Review gate:** Option 1 — single fresh-context reviewer on `opus` with `high` reasoning effort.
- **Release note:** `No release note needed.` (settled by the maintainer; recorded in `## Release note`).

## Implementation outline and requirement sources

### Requirement sources

1. **User request & maintainer decisions:**
   - Source TODO (`TODO.md`): _"Keep the active typing line smoothly in view as an agent-form answer box wraps. Whenever
     a growing answer box in `direct_agent/view/question_dock.rs` grows from soft wrapping, `Shift+Enter`, or the
     revealed hidden-character copy wrapping above the box, scroll smoothly just far enough to keep the typing cursor
     visible without fighting manual scrolling. Check whether growing text boxes in other scrolling dialogs (such as New
     session) can share the same helper. From plan `approvals-show-hidden-text`."_
   - Maintainer planning-page answers (2026-12-26): edits only, automatic across all `focus::scroll_region`s, shared
     `TextInput` reveal for single-line fields too.
2. **Binding repository constraints:**
   - `AGENTS.md` ("Changelog fragments", "Tests and validation", "TODO.md and FLAKES.md"), `plans/AGENTS.md`,
     `plans/.agents/executing.md`, `.agents/spec-compliance-review.md`, `.agents/test-authoring.md`.
   - `R-6A4K7` / `R-SDZDW` / `R-S3PJN` (defer via `window.defer` out of prepaint; never `window.refresh()` in prepaint;
     never `window.on_next_frame` directly), `R-J71VR` (never move focus), `R-4XB1H` (never scroll on pointer clicks),
     `R-RBT5F` (never scroll on programmatic refreshes), `R-VE9DD` (real-text GPUI tests), `R-7KSHE` (no GPUI
     animations/springs).
3. **Planner-proposed implementation choices:**
   - Single PR touching `focus.rs`, `components/text_input.rs`, `direct_agent/view/question_dock.rs`, tests, and module
     contracts (`focus/CONTRACT.md`, `components/CONTRACT.md`).
   - Follow `SelectList::render` (`crates/gui/farhelm-gui/src/components/select.rs`) for `window.defer` scheduling from
     `render`.

### Mechanisms reused vs. avoided

- Reuses `focus::scroll_region`'s `ScrollRegion` registry, `REVEAL_MARGIN`, `moved(&entry.regions)`,
  `TextInputState::assemble`'s `InputEvent::Change` subscription, and Kit's documented `TextareaState::range_to_bounds`
  - `input_bounds()`.
- Avoids `BlockCaret::row_at_wrap` / `cursor_layout`, avoids GPUI animations/timers (`R-7KSHE`, `R-S3PJN`), and avoids
  per-dialog opt-in boilerplate.

### Planned paths for routing

- `crates/gui/farhelm-gui/src/focus.rs`
- `crates/gui/farhelm-gui/src/components/text_input.rs`
- `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`

## Scope reassessment

Before implementing any substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this charter verbatim:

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

Supply the request, decisions, outline, current diff, and proposed departure (what changed, why it is necessary, and
which simpler alternative was ruled out). A close reuse-versus-duplication call within the agreed scope is decided after
reassessment and logged as `DECISION`. Repeated corrective reviews of the same component also trigger reassessment
before another repair round.

## The checkout

This goal runs inside the checkout the executing session runs in, identified as the GitHub repository `scode/farhelm`
(the nearest Git worktree or jj workspace containing the working directory, where any remote points at `scode/farhelm`,
never trying an enclosing checkout if the nearest fails). Confirm that identity first; if it does not match, stop before
the resume protocol and write nothing. Every repository path in this file is relative to that checkout's root.

## Resume protocol

Right after the checkout check, obtain the working log path via
`cargo xtask records path plan/question-box-scroll-cursor` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill with that record's `log.md`. If `log.md` already exists, read it in
full and cross-check it against GitHub PRs and jj state per `plans/.agents/executing.md`, "Executing one plan", step 7
rather than starting over. If it does not exist, treat this as a fresh start.

## Execution mode

Explicit **no-workhorse mode**:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, stop it immediately (explicit maintainer choice).
- Same-model, same-effort sub-agents are allowed at your judgment when they speed up independent investigations or
  implementation (using separate worktrees or jj workspaces if concurrent writers would conflict), while you retain
  ownership of the `jjstack` stack and every PR.
- Exempt sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires": the resume check, cold reads of
  Blocked questions and reports, the spec-compliance review (`.agents/spec-compliance-review.md`), the per-PR review
  gate below, scope reassessment, and (only if user-visible wording changes) the user-facing text review
  (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity).
- Launch any sub-agent whose required model is not natively available through `scode-harness-shellout`.

## PR discipline and conventions

- Use `jjstack` to build a single draft PR on top of the step-6 base (`main@origin`, or the plan's own open PR on resume
  — never another plan's PRs, and never rebase onto `main@origin` mid-stack or before delivery, per
  `plans/.agents/executing.md`, steps 6, 8, and 11).
- Bookmark: `plan/question-box-scroll-cursor/01-caret-line-scroll-reveal`.
- Keep the PR as a draft; never mark ready and never merge. Restructure in place rather than stacking corrections.
- Follow `AGENTS.md` for Conventional Commits, Changelog fragments, Tests and validation (`.agents/test-evidence.md`,
  `.agents/validation.md`, `.agents/test-authoring.md`), and `website/AGENTS.md` (never edit `website/src/content/docs/`
  or `scripts/docs-shots/`).
- Never edit `plans/`.

## Review gate

Before finishing the PR, run a single fresh-context reviewer on **opus** with **high** reasoning effort (natively when
available, otherwise via `scode-harness-shellout`; do not hardcode launch commands). Pass the checkout root, commit
range or bookmark, findings output file in your scratch directory, and this full charter (plus
`.agents/test-authoring.md` verbatim because tests change):

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before running the combined step-8/step-11 spec-compliance review (`plans/.agents/executing.md`,
steps 8 and 11).

## Resource watchdog

Right after the resume protocol and before any delegation or slow build/test, start the `scode-build-goal` skill's
bundled `scripts/watchdog` script (resolved with `realpath` at run time) using status file
`farhelm-plan-question-box-scroll-cursor-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the plan record directory).

- **Watched paths:** `--path` for the executing checkout root, `$HOME`, `/tmp`, the directory holding the status file,
  your scratch directory, and any worktree/build directory created on another filesystem; 60-second interval, default
  thresholds.
- **Claude Code / Codex / Fallback / Verification / Acting on it / Lifecycle:** Follow `scode-build-goal`'s Resource
  watchdog section verbatim.

## Decision logging

Log consequential implementation choices in `plan/question-box-scroll-cursor`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

## Unattended fallback

Executors run unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation, not even an optional question, menu, or offer. Decide routine implementation forks within the agreed scope
and log them as `DECISION`. If a decision only the maintainer can make arises — a material scope expansion, a weakened
guarantee, an unlisted rule change that needs the maintainer under `.agents/spec-compliance-review.md`, or an
irresolvable conflict — push consistent work and block via `queue block` (`plans/.agents/executing.md`, step 10). Record
things the maintainer should know and possible follow-ups as statements in the delivery report.

## Done criterion

The goal is achieved when the draft PR exists on GitHub, has passed its Opus (high) review gate, validation, and
spec-compliance checks, and satisfies the latest `## Decisions` entry, if any. Delivering the report is the executor's
closing step (`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

Execution-time spec-compliance review runs per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for
this one-PR plan, a single combined step-8/step-11 review covers both scopes), with follow-ups governed by
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10). Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-F64VS` (`INTERNALS.md`) and `R-P2FZ3` (`CONTRACT/direct-agents.md`): Keep `BlockCaret::row_at_wrap` and GPUI Kit's
  doc-hidden `cursor_layout` strictly confined to the prompt's block caret; keep the main direct-agent prompt editor's
  layout untouched (it sits outside any `focus::scroll_region`).
- `R-6A4K7` (`crates/gui/farhelm-gui/INTERNALS.md`), `R-SDZDW` (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`), and
  `R-S3PJN` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Never call `focus::reveal_bounds` /
  `window.refresh()` synchronously inside prepaint; defer via `window.defer` from `render`, and never call
  `window.on_next_frame` directly.
- `R-4XB1H`, `R-J71VR`, `R-MGT79`, `R-BW0PR`, `R-RQADB`, `R-7XZJY`, `R-8GH0R`
  (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): Preserve least-distance whole-control focus reveal, move no focus,
  never scroll on pointer presses/hover, leave `move_within_control` and virtualized lists untouched, and ignore undrawn
  controls.
- `R-RBT5F` (`CONTRACT/keyboard-focus.md`): Programmatic `set_text` and background refreshes never arm or trigger caret
  reveal and never disturb typed text, caret, or focus.
- `R-YC4WY`, `R-N40W8`, `R-TVR0D`, `R-Q52B9` (`CONTRACT/direct-agents.md`) and `R-7Q1B1`, `R-K1HWE`, `R-40VYY`,
  `R-2TX7X` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep both multi-line `Field::Composer` and
  single-line `Field::Line` question fields in view when escaped hidden-character copy wraps above them (including IME
  updates), keep buttons and `HIDDEN_TEXT` pinned, and never disarm the 400 ms `ASK_GUARD`.
- `R-3Z621`, `R-7KSHE`, `R-YHQG8`, `R-5EKBR`, `R-MWZE0`, `R-4QMTF`, `R-8AQQD`, `R-GN61V`, `R-BN6N3`, `R-3K9DF`,
  `R-KNSJK`, `R-2ZY9Q` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`) and `R-F2Q8S`, `R-SEXFD`
  (`components/INTERNALS.md`): Immediate minimal-distance scroll with no GPUI animations/springs or timers; keep GPUI
  Kit confined to `components/text_input.rs` and un-forked; keep multi-line box keys and `DialogFrame` pinning intact.
- `R-5W6NH` (`CONTRACT/terminal-links.md`), `R-EJHF8`, `R-BE9N5`, `R-C4JRZ`, `R-YQCPT` (`CONTRACT/session-creation.md`),
  `R-FFS9P`, `R-KRDZQ` (`CONTRACT/templates.md`): Keep newline normalization and escaped-character rules intact.
- `R-VE9DD`, `R-T7BJX`, `R-RQX27` (`crates/gui/farhelm-gui/INTERNALS.md`), `R-G645K`, `R-8MRC4`, `R-4K6V3`
  (`crates/gui/INTERNALS.md`): Real-text GPUI tests, `run_until_parked()` outside `update_window`, no `cfg(test)`
  production branches, no `unwrap`/`expect`, no threads/sleeps/clocks.

### Must change

1. **New rule in `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (beside `R-4XB1H`) — direct (`fix in this work`, no ID
   minted here; mint a fresh ID when writing the rule):**
   - _Current:_ No current rule.
   - _Proposed:_ `focus::reveal_bounds` scrolls opted-in `focus::scroll_region` containers around a drawn control,
     innermost first, by the least distance that shows the given last-drawn-frame bounds without moving focus, ignoring
     undrawn controls (`R-RQADB`) and requesting a redraw only when a scroll offset changes (`R-SDZDW`).
2. **New rule in `crates/gui/farhelm-gui/src/components/CONTRACT.md` (near `R-4QMTF`/`R-8AQQD`) — direct
   (`fix in this work`, reflects settled answers; mint a fresh ID when writing the rule):**
   - _Current:_ No current rule.
   - _Proposed:_ Focused text inputs inside an opted-in `focus::scroll_region` schedule a one-shot post-layout reveal
     via `window.defer` on user text edits (never on programmatic `set_text`, pointer presses, idle redraws, or timer
     ticks) without moving focus or fighting manual scrolling: growing boxes (`Field::Area`, `Field::Composer`) call
     `focus::reveal_bounds` on the active caret line from Kit's documented `range_to_bounds` clamped to `input_bounds()`
     (so capped boxes scrolling internally never overshoot), and single-line fields (`Field::Line`, `Field::Row`) call
     `focus::reveal_control`.

### Concern answers

- **`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`:** All No — local transient UI scrolling only.
- **Path-independent checklist:** Wire/schema/fixtures: No. Restart survival: No. Installer/Mac bundle/release site: No.
  CLI surface / terminal: No. Outbound connection / credentials / trust / destructive action: No (`question_dock.rs`
  `ASK_GUARD` and submit/decline/cancel flow unchanged). Per-harness/per-provider branches: No (`R-48XTJ`).

## Release note

No release note needed.
