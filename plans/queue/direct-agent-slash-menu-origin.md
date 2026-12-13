# Add ACP slash-menu origin labels, built-in precedence, and slash-menu polish

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `direct-agent-slash-menu-origin`
- Dependencies: runs after `plans/queue/slash-command-selection.md`, `plans/queue/acp-supervisor-prompt-queue.md` (do
  not start until every listed plan has landed and left `plans/queue/INDEX.md`).

## The goal

Execute the 17 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/direct-agent-slash-menu-origin/01-slash-default-live`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-default-live.md` (`review_feedback_queue/trailing-slash-default-live.md`)
2. PR 02 (`plan/direct-agent-slash-menu-origin/02-slash-reappearing-pick`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-reappearing-pick.md` (`review_feedback_queue/trailing-slash-reappearing-pick.md`)
3. PR 03 (`plan/direct-agent-slash-menu-origin/03-slash-hover-target`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-hover-target.md` (`review_feedback_queue/trailing-slash-hover-target.md`)
4. PR 04 (`plan/direct-agent-slash-menu-origin/04-clear-identical-agent-row`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-identical-agent-row.md` (`review_feedback_queue/trailing-clear-identical-agent-row.md`)
5. PR 05 (`plan/direct-agent-slash-menu-origin/05-slash-editor-focus`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-editor-focus.md` (`review_feedback_queue/trailing-slash-editor-focus.md`)
6. PR 06 (`plan/direct-agent-slash-menu-origin/06-slash-long-options`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-long-options.md` (`review_feedback_queue/trailing-slash-long-options.md`)
7. PR 07 (`plan/direct-agent-slash-menu-origin/07-slash-layout-test`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-layout-test.md` (`review_feedback_queue/trailing-slash-layout-test.md`)
8. PR 08 (`plan/direct-agent-slash-menu-origin/08-slash-stale-withdrawal`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-stale-withdrawal.md` (`review_feedback_queue/trailing-slash-stale-withdrawal.md`)
9. PR 09 (`plan/direct-agent-slash-menu-origin/09-slash-completion-undo`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-slash-completion-undo.md` (`review_feedback_queue/trailing-slash-completion-undo.md`)
10. PR 10 (`plan/direct-agent-slash-menu-origin/10-slash-empty-accessibility`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-slash-empty-accessibility.md` (`review_feedback_queue/trailing-slash-empty-accessibility.md`)
11. PR 11 (`plan/direct-agent-slash-menu-origin/11-slash-empty-settings`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-slash-empty-settings.md` (`review_feedback_queue/trailing-slash-empty-settings.md`)
12. PR 12 (`plan/direct-agent-slash-menu-origin/12-slash-label-handling`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-slash-label-handling.md` (`review_feedback_queue/trailing-slash-label-handling.md`)
13. PR 13 (`plan/direct-agent-slash-menu-origin/13-slash-key-hints`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-slash-key-hints.md` (`review_feedback_queue/trailing-slash-key-hints.md`)
14. PR 14 (`plan/direct-agent-slash-menu-origin/14-slash-empty-name`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-slash-empty-name.md` (`review_feedback_queue/trailing-slash-empty-name.md`)
15. PR 15 (`plan/direct-agent-slash-menu-origin/15-hidden-slash-dismissal`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-hidden-slash-dismissal.md` (`review_feedback_queue/trailing-hidden-slash-dismissal.md`)
16. PR 16 (`plan/direct-agent-slash-menu-origin/16-slash-tab-setting`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-slash-tab-setting.md` (`review_feedback_queue/trailing-slash-tab-setting.md`)
17. PR 17 (`plan/direct-agent-slash-menu-origin/17-slash-old-setting-note`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-slash-old-setting-note.md` (`review_feedback_queue/trailing-slash-old-setting-note.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 2 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **ACP slash-command origin visual design (`trailing-clear-identical-agent-row.md`):** The maintainer explicitly
  approved the interactive mockup published at `https://snippets.scode.org/s/farhelm-acp-slash-origin-mockup/` (reviewed
  and confirmed in the triage session). Distinguish Farhelm built-in commands from ACP agent-advertised commands with
  both icons and concise text labels: group Farhelm built-in commands first (e.g. `Farhelm` section / pill with a small
  monochrome Farhelm F-and-cursor mark) and agent-advertised commands below (e.g. `Antigravity` section / pill with the
  harness's 12-unit monochrome mark). Use one neutral pill treatment rather than warning-red badges.
- **Deterministic Farhelm-first precedence on duplicate command names:** When a Farhelm built-in command (such as
  `/clear`) and an ACP agent-advertised command share the same name, Farhelm's built-in command ALWAYS takes highest
  priority, appears first, and is deterministically selected when the user types `/clear` and presses Enter. Agent
  commands with the same name remain selectable explicitly below it and are clearly labelled as agent-provided.
- **Which icon asset should represent Farhelm's built-in commands in the slash menu?** Settled choice: Add a crisp small
  single-color F-and-cursor SVG mark in the app's icon set so it matches the harness marks and turns white when a row is
  highlighted Context: In the mockup you approved, Farhelm's rows show a small Farhelm F-and-cursor mark alongside the
  Farhelm pill, while agent rows show the harness's 12-unit monochrome mark (e.g. Antigravity's chevron). The desktop
  app currently has the 1024px multi-color macOS Dock tile, but no small single-color F-and-cursor SVG icon that matches
  the 12-unit harness marks and turns white on a selected row.
- **If an agent swaps out the default highlighted slash command right before redraw, what should pressing Enter do?**
  Settled choice: Show the existing 'That command is no longer shown. Choose again.' note (consistent with how withdrawn
  commands already behave) Context: When the agent changes its command list between the frame you saw and your Enter
  press, Farhelm refuses to run the newly swapped-in command. It can either show the existing 'That command is no longer
  shown. Choose again.' note or silently ignore Enter.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-slash-default-live.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:1508-1513, submit() resolves Enter via slash_shown_open() ->
  slash_shown() (view.rs:1943-1959), which rebuilds entries from live self.transcript.meta(). While
  self.slash.highlighted is None (the default after any edit, view.rs:1914), slash_shown() recomputes
  slash::default_highlight() (index 0 for commands when no built-in matches, or exact/active/0 for choices). An
  available_commands_update or config_option_update (crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,
  2074-2080) updates meta in place, so pressing Enter before the updated frame is presented (GPUI draws dirty frames
  before key dispatch without presenting, vendor/gpui-pre/src/window.rs:6509-6512) dispatches the newly substituted
  command via Entry::run (slash.rs:444) and consumes the draft and chips (view.rs:1584-1596). R-51AQN
  (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:310-312) states "The highlight is held by the row's identity,
  never its index: the agent changing its rows never moves it to another", and R-DT3YT/R-TS3VJ/R-2TZ5M
  (crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-180) require controls to act on presented state, while
  R-5NHH8/R-XRNS6 (CONTRACT/helm-connection.md:83-90,321-341) allow sub-second early input outside named guards
  (R-YT23K). Not covered by plans/queue/slash-command-selection.md (PR 05 covers arrow navigation; PR 06 covers
  wheel-scrolled visibility of automatic highlights).
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: Binding Enter on the default row to the row that was
  actually shown on screen prevents an agent metadata refresh from silently hijacking a prompt and its attached files,
  and aligns the default highlight with the existing row-identity rule; clarifying the spec settles the interaction with
  the general early-input allowance.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Clarify R-51AQN (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md) on how automatic default
  highlights bind to the presented row identity (and whether Enter refuses or ignores an unpresented replacement). Track
  the presented row identity via prompt::when_shown in DirectAgentView/Slash, refuse or ignore Enter when live metadata
  replaced that default before presentation, and add a regression test covering an available_commands_update
  reordering/replacing index 0 between presentation and Enter. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-slash-reappearing-pick.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:1519-1535, pressing Enter on a withdrawn agent /clear sets
  self.clear_refusal = Some(PICK_GONE_TEXT). When SessionMetaUpdated re-advertises that command before the next Enter,
  GPUI's dispatch_key_event (vendor/gpui-pre/src/window.rs:6509-6512) draws the dirty frame before dispatching the key
  without presenting it. During render() (view.rs:3895-3902), self.clear_refusal is cleared because slash_shown_open()
  finds the re-advertised row in live self.transcript.meta(). submit() (view.rs:1508-1512) then dispatches Entry::run on
  the re-advertised agent /clear and sends it with attached chips (view.rs:1548-1596) before the screen ever showed the
  row again. R-51AQN (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:316-317) states "The refusal ends when the
  pick is shown again or the user edits, chooses another row or dismisses the menu", and R-TS3VJ
  (crates/gui/farhelm-gui/src/prompt/CONTRACT.md:162-170) distinguishes shown (presented via prompt::when_shown) from
  drawn. Not covered by plans/queue/slash-command-selection.md or FILTER.md (sending a prompt + chips is not recoverable
  through ordinary use). Not clearly_settled because reading R-51AQN's "shown again" as requiring a when_shown
  presentation gate against R-5NHH8 is an interpretation of the rules rather than a direct mandate with no design
  choice.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Requiring the restored row to be presented on screen honors
  the existing rule that the refusal ends only once the pick is shown again, and is inexpensive if combined with
  presented-row tracking for the slash menu; discarding is a close alternative if treated standalone.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Gate retirement of PICK_GONE_TEXT and acceptance of a reappearing slash pick in
  crates/gui/farhelm-gui/src/direct_agent/view.rs on presentation (prompt::when_shown, R-TS3VJ) rather than draw alone,
  so Enter still refuses until a frame showing the restored row is presented on screen. Add a regression test delivering
  SessionMetaUpdated and Enter before frame presentation. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-slash-hover-target.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution.
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:703-707,812-826 draws SlashMenu as a Role::ListBox of OptionRow
  controls (Role::ListBoxOption). crates/gui/farhelm-gui/src/components/option_row.rs:33 explicitly states "Hover only
  paints: it never moves the selection, as in the old switcher", and option_row.rs:175,197-200,214-216 only changes
  background on hover and registers on_click without moving selection. Meanwhile direct_agent/view.rs:1508-1512
  dispatches Enter on self.slash.highlighted (moved only by arrows/Tab) or default index 0 (which is /clear on `/`).
  Spec tension: CONTRACT/keyboard-focus.md R-9GM3R says "A menu has one highlight, set by whichever moved last (pointer
  or keys), and Enter acts on it" (and R-ZQNZD says focus wording elsewhere yields to it), while
  CONTRACT/direct-agents.md R-QHC43 calls it a "non-focusing command menu", layers/CONTRACT.md R-X9JFN groups it with
  the launcher's floating lists, CONTRACT/keyboard-focus.md R-W4PPP distinguishes "pop-up suggestion lists and menus",
  and components/CONTRACT.md R-1A6DV describes OptionRow as driven by the owning field's Up/Down and Enter. Neither
  R-9GM3R nor R-51AQN explicitly states whether field-driven suggestion/command popovers are exempt from
  pointer-moves-highlight. Not covered by any plan or filter.
- Decision: Accepted Q1 per-item recommendation (`fix spec`: Field-driven autocomplete popups (like the quick switcher
  and launcher lists) deliberately keep Enter tied to keyboard navigation so a resting mouse cursor above the editor
  cannot unexpectedly redirect Enter to a different command; clarifying the menu rule in the spec removes the wording
  contradiction cleanly.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Clarify CONTRACT/keyboard-focus.md (R-9GM3R) and
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (R-51AQN) to distinguish dropdown/context menus (where pointer
  movement moves the single highlight Enter acts on) from field-driven suggestion lists and the direct-agent
  slash-command picker (where pointer hover shades rows for clicking without moving the keyboard highlight). Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-clear-identical-agent-row.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2768, available_commands_update accepts an
  agent-advertised command named "clear" with arbitrary description (clamped to 1 KiB). In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:128-134,253-270,762-826, entries() lists
  Entry::Builtin(Builtin::Clear) followed by Entry::Agent { name: "clear", description }. Both rows are formatted
  identically as "/<name> — <description>" with no origin label or badge, and both pass words.accessible_name() to
  OptionRow::new(..., label, ...) -> .aria_label(label) (components/option_row.rs:184). HostSentence escapes/isolates
  host text but adds no origin tag to plain ASCII words. Thus an agent advertising /clear with description "Discard
  queued prompts and start a new conversation if idle" produces two rows with identical visible text and identical
  accessible names (only order and hover tooltip differ), while Entry::Builtin(Clear) discards waiting prompts and keeps
  editor attachment chips (view.rs:2069-2098) and Entry::Agent { name: "clear" } submits "/clear" as a prompt carrying
  the editor's attached files while leaving queued prompts intact (slash.rs:444, view.rs:2001). R-QHC43
  (CONTRACT/direct-agents.md), R-51AQN (gui direct_agent/INTERNALS.md), R-569FE and R-BN9KY (CONTRACT/global.md) treat
  agent output as untrusted, but no rule currently specifies an origin prefix/label. Not covered by
  plans/queue/slash-command-selection.md, BUGS.md, or FILTER.md. No evidence shipped Antigravity advertises such a
  colliding description. Runtime/GUI execution not run.
- Decision: Keep agent-advertised ACP slash commands in the menu, distinguish Farhelm built-ins from agent-advertised
  commands with both a clear visual mark (Farhelm's mark vs. the session's harness mark) and brief self-explanatory text
  in the menu (section headers plus truncation-safe origin pills and screen-reader origin prefixes), and guarantee
  deterministic precedence so Farhelm's built-in command always ranks first and wins when typing a duplicate name such
  as `/clear` and pressing Enter. Mockup shared at https://snippets.scode.org/s/farhelm-acp-slash-origin-mockup/. The
  maintainer requires an actual-complexity gate.
- Completion criteria: Update R-QHC43 (`CONTRACT/direct-agents.md`) and R-51AQN
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) to specify both (1) visible and accessible origin distinction
  between Farhelm built-ins and agent-advertised commands (using Farhelm's mark vs. the harness mark via the exhaustive
  harness UI map, quiet section headers, and truncation-safe origin labels/aria prefixes) and (2) deterministic built-in
  precedence so duplicate names (such as `/clear`) always list Farhelm's built-in first and run it on plain `/clear` +
  Enter (menu open or closed). Implement in `crates/gui/farhelm-gui/src/direct_agent/slash.rs` with tests covering
  identical spoofed descriptions, 460 px truncation, accessible labels, and deterministic `/clear` + Enter precedence.
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-slash-editor-focus.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. direct_agent/tests.rs:4651-4670
  (tab_completes_the_open_menus_row_and_shift_tab_still_reaches_the_transcript) establishes that Shift+Tab moves focus
  from the prompt editor to TRANSCRIPT_STOP_ID while leaving the slash menu open. SlashMenu is a never-focus popover
  (layers::Popover::floating, R-RWZ0K: "a press on it leaves focus where it was") of OptionRow controls
  (components/option_row.rs:206 calls window.prevent_default() on mouse down). Clicking a command row such as /model
  runs view.rs:1991-2004 -> run_slash(Run::Fill(text)) (view.rs:2032-2037), which calls state.set_text_at_end(text,
  window, cx) (components/text_input.rs:448-464, which never moves focus) and never calls focus::focus_control on the
  editor. Focus therefore stays on TRANSCRIPT_STOP_ID, so subsequent typing, Up/Down, Tab (complete_slash checks
  is_focused at view.rs:2113), and Enter go to the transcript instead of the editor. This conflicts with R-51AQN
  (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:291-292: "a click on a row leaves focus in the editor
  (R-1A6DV)"), which assumed focus was already in the editor under R-RWZ0K. Not covered by any plan or filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: If a user explicitly clicks /model or /effort in the slash
  menu while focus happens to be on the transcript, they clearly want to continue picking a choice or typing in the
  prompt editor; routing focus back to the editor on click is a small, clean fix that matches what the slash-menu rule
  already promises.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: When DirectAgentView::run_slash_entry handles a click on a slash-menu row, explicitly focus the
  prompt editor through focus::focus_control (using a fresh focus::Mark from the click) if the editor is not already
  focused, keeping never-focus popover behavior intact. Add a regression test: type `/mo`, Shift+Tab to the transcript,
  click `/model`, and verify the editor has focus so arrows/typing/Enter drive the choice list. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-slash-long-options.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:783-822, each Entry::Choice row composes `<name> (<id>) · current`
  (or `<name> · current`) into a single HostSentence placed inside a fixed-width truncated div (`w(px(TEXT_WIDTH))` =
  430 px, `.truncate()`), with only generic hover help (`"Switch the agent to this model"` /
  `"Switch the agent to this effort"`). When names are long enough to exceed 430 px, both the distinguishing suffix /
  `(id)` and the `· current` badge are clipped off visually and cannot be seen on hover (only the accessible name
  retains the full string). Similarly, DirectAgentView::status_line_element (view.rs:3264-3318) joins mode, model,
  effort, and queued count into one truncated span, so a very long model name can clip the effort indicator. R-QHC43
  (CONTRACT/direct-agents.md:48-51) requires the status line to show active model and effort when advertised, and
  website/src/content/docs/docs/using/work-in-a-session.mdx:297 promises "the current one marked". R-MH2DV/R-44AXK
  require a computed width for long lists but do not require placing `· current` inside the truncated span. Not covered
  by any plan or FILTER.md (truncated text is not reachable by scrolling).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Keeping the "current" indicator unclipped and showing the
  full choice name in hover help is a small, clean UI improvement that preserves readability for verbose vendor model
  names without violating the fixed-width list layout rule.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/slash.rs, render the `· current` marker as a
  non-shrinking badge outside the truncated label span (keeping a computed width for the label per R-44AXK/R-MH2DV), and
  show the choice's full escaped name and ID in the row's hover help (via HostSentence, R-95RYK). Add a real-text-system
  layout test (R-VE9DD) verifying that long same-prefix choices keep `· current` visible and expose full details in
  hover help. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-slash-layout-test.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/tests.rs:5261-5290, the_status_line_shows_the_model_and_effort_beside_the_mode
  runs under #[gpui::test] with harness(cx) (TestAppContext, which uses GPUI's fake 0.6em text system) and asserts that
  a 300-character model name keeps the status line to one line (status.bounds.size.height <= exp.size.height) and keeps
  `· exp` inside the pane (exp.right() <= pane.right()). This directly contradicts R-VE9DD
  (crates/gui/farhelm-gui/INTERNALS.md:52-53, 253-259): "Tests whose outcome depends on text layout (wrapping,
  truncation, the terminal cell grid) use the real text system (`HeadlessAppContext` with a real text system)." No
  open-question exists on R-VE9DD, the helper crate::launcher::view_tests::with_real_text_system already exists and is
  used in the same file (tests.rs:1384-1411, the_prompt_caret_and_text_start_two_cells_after_the_mark), and switching
  the test requires no design choice or spec change. Clearly settled per review_feedback_queue/.agents/triage.md. Basis:
  All three clearly_settled conditions hold: (a) R-VE9DD in crates/gui/farhelm-gui/INTERNALS.md:253-258 states with no
  open-question: "Tests whose outcome depends on text layout (wrapping, truncation, the terminal cell grid) use the real
  text system (`HeadlessAppContext` with a real text system)"; (b) current code on main (04a8d5a6) contradicts it at
  crates/gui/farhelm-gui/src/direct_agent/tests.rs:5261-5290 by using #[gpui::test] (fake text system) to assert
  single-line truncation and `· exp` fit; (c) the fix follows directly with no design choice, spec change, or deliberate
  code choice overturned (wrap the test in crate::launcher::view_tests::with_real_text_system as
  direct_agent/tests.rs:1384-1411 already does).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Update the_status_line_shows_the_model_and_effort_beside_the_mode in
  crates/gui/farhelm-gui/src/direct_agent/tests.rs to run under crate::launcher::view_tests::with_real_text_system
  (matching R-VE9DD and the_prompt_caret_and_text_start_two_cells_after_the_mark), preserving all existing assertions.
  Size gate: block and return to the maintainer if the change exceeds about 100 lines of diff (code, tests, and docs,
  excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment). If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-slash-stale-withdrawal.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. On a `/` draft with the agent's
  own /clear picked and then withdrawn, Enter sets self.clear_refusal = Some(PICK_GONE_TEXT)
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:1519-1535). If the user then clicks an enabled /model or /effort row
  whose category the agent does not offer, OptionRow::on_click invokes DirectAgentView::run_slash_entry
  (view.rs:1991-2004) -> entry.run(meta) returning Run::Refuse(Refusal::NoOption(..)) -> run_slash (view.rs:2024-2029),
  which sets self.refusal and returns without clearing self.clear_refusal or updating self.slash.highlighted (same for
  non-clear NOT_READY_TEXT/NOT_CONNECTED_TEXT refusals at view.rs:2045-2064). Unlike arrow navigation
  (view.rs:1827-1833), this leaves self.slash.highlighted pointing at the withdrawn agent /clear and leaves
  self.clear_refusal = Some(PICK_GONE_TEXT) pinned beside the editor, and render() (view.rs:3895-3902) cannot retire it
  because the withdrawn row is still absent. Contradicts R-51AQN (direct_agent/INTERNALS.md:316-317: "The refusal ends
  when the pick is shown again or the user edits, chooses another row or dismisses the menu"). Note: resetting
  self.slash.highlighted to None on `/` would select row 0 (Farhelm's destructive /clear), so the fix must update
  self.slash.highlighted to the clicked row (Some(slash::row_id(entry))) and clear self.clear_refusal = None. Not
  covered by any plan or filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Updating the highlight to the clicked row and clearing the
  stale warning is a tiny, self-contained fix that aligns clicking with arrow navigation under the existing slash-menu
  rule while safely avoiding falling back to Farhelm's clear command.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs (run_slash_entry), when the user clicks
  another row in the open slash menu, clear self.clear_refusal if it holds PICK_GONE_TEXT and move
  self.slash.highlighted to Some(slash::row_id(entry)) before running the entry (so a refused click never falls back to
  default highlight 0, Farhelm's /clear, on a `/` draft). Add a regression test verifying that after a withdrawn-pick
  refusal on `/`, clicking an unavailable `/model` or `/effort` clears the withdrawn-pick warning and does not highlight
  `/clear`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-slash-completion-undo.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection (including pinned gpui-base 0.9.1 source); no runtime
  execution. In crates/gui/farhelm-gui/src/direct_agent/view.rs:2124 (complete_slash) and view.rs:2033 (run_slash
  Run::Fill), completion calls state.set_text_at_end(...). crates/gui/farhelm-gui/src/components/text_input.rs:433-464
  calls state.set_value(...) unconditionally. In gpui-base 0.9.1 (src/input/base/state.rs:1281-1303),
  InputState::set_value unconditionally calls self.undo_manager.clear() at line 1301, erasing all prior undo history
  even when the replacement text is identical to the current text (e.g. typing `/clear` and pressing Tab). gpui-base
  0.9.1 offers InputState::replace_all (state.rs:1314-1326) which preserves undo history (though it emits Change, so an
  undo-preserving completion helper in text_input.rs must suppress or distinguish programmatic Change events to preserve
  R-51AQN's rule that completion is not a user edit). R-51AQN (direct_agent/INTERNALS.md:307-309) specifies completion
  and caret placement without mentioning undo. Not covered by any plan or filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: If a user replaces a longer draft with a slash prefix,
  presses Tab, and then hits Undo to get their earlier text back, losing the entire undo history is surprising;
  preserving it (including short-circuiting identical text) is a small, localized improvement in the text-input
  wrapper.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add an undo-preserving text replacement path on TextInputState (short-circuiting identical text
  while still moving the caret to the end, and preserving undo history without firing a spurious user-edit
  TextInputEvent::Changed when completion modifies text) and use it for slash completion (complete_slash and Run::Fill).
  Add a regression test verifying Cmd+Z/Ctrl+Z works after Tab completion (both when text is unchanged and when Tab
  expands a prefix) while keeping R-51AQN's rule that completion never reopens a dismissed menu as a user edit. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-slash-empty-accessibility.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:703-707,725-730, SlashMenu::render sets Role::ListBox and
  aria_label("Commands") on the list container, then when shown.entries.is_empty() returns
  list.child(div().px(px(7.)).text_color(dim).child(EMPTY_TEXT)) where EMPTY_TEXT is "No matching command" (&'static
  str). In vendored vendor/gpui-pre/src/elements/text.rs:256-304, impl Element for &'static str returns id() -> None and
  implements neither a11y_role nor write_a11y_info, so no accessibility node is emitted for EMPTY_TEXT. Reachable
  whenever SessionMetaUpdated withdraws the last matching command or choice while the menu stays open. Directly
  contradicts CONTRACT/keyboard-focus.md R-R6TZG ("All consent, warning and status text shown in the desktop app is
  exposed to assistive technology (screen readers and similar)."). Compare
  crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:997, which exposes empty-list status text with an explicit
  ID, Role::Status, and aria_label. No runtime screen-reader execution was performed. Basis: CONTRACT/keyboard-focus.md
  R-R6TZG states with no open-question: "All consent, warning and status text shown in the desktop app is exposed to
  assistive technology (screen readers and similar)." Current code on main (04a8d5a6) at
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:725-730 renders EMPTY_TEXT ("No matching command") as a bare &'static
  str inside an unnamed div(), which vendor/gpui-pre/src/elements/text.rs:256-304 excludes from the accessibility tree.
  The fix follows directly from R-R6TZG using the desktop app's existing Role::Status + aria_label pattern (e.g.,
  quick_switcher.rs:997), with no design choice, no spec rule change, and no deliberate code choice overturned. Not
  covered by any queued plan, BUGS.md, or FILTER.md.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Expose EMPTY_TEXT ("No matching command") in SlashMenu::render
  (crates/gui/farhelm-gui/src/direct_agent/slash.rs:725-730) with an explicit element ID, Role::Status, and
  aria_label(EMPTY_TEXT) per CONTRACT/keyboard-focus.md R-R6TZG (matching the pattern used for empty list status in
  quick_switcher.rs). Add a focused regression test in crates/gui/farhelm-gui/src/direct_agent/tests.rs verifying that
  the accessible status node appears with the expected text when the agent withdraws the last matching choice while the
  menu is open, and disappears when choices return. Size gate: block and return to the maintainer if the diff exceeds
  about 100 lines (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment). If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 11: `trailing-slash-empty-settings.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2833,
  config_options() produces a ConfigOption with choices: Vec::new() when currentValue is valid and options is empty or
  every choice ID is filtered by wire_id. crates/farhelm-proto/src/direct_agent.rs:637-647,860-865 validates
  choices.len() <= DIRECT_AGENT_MAX_LIST and accepts empty choices. In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:233-238,440-443,496-508, option_for() returns Some(option) regardless
  of whether option.choices is empty. Consequently: (1) picking /model or /effort from the menu or pressing Enter on
  bare /model or /effort returns Run::Fill("/model "), after which DirectAgentView::run_slash (view.rs:2032-2038) calls
  follow_slash(false) (view.rs:1976-1987), which sees entries().is_empty() and silently closes the menu with no refusal;
  (2) typing /model <value> hits Refusal::NoChoice (slash.rs:424-431), displaying "This agent offers no model called
  <value>. Type /model to see its choices." even though /model cannot show any choices. Actual vendor frequency of
  empty-choices options is unverified. Relates to CONTRACT/global.md R-0GZCQ, CONTRACT/direct-agents.md R-QHC43, and
  direct_agent/INTERNALS.md R-51AQN.
- Decision: Accepted Q2 per-item recommendation (`fix code`: It is a small, localized fix that removes a silent no-op
  and directly contradictory error text for valid metadata Farhelm already accepts.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/slash.rs (Entry::run, typed, and Refusal), handle an
  advertised ConfigOption whose choices list is empty so that selecting or submitting bare /model or /effort refuses
  with a clear note explaining that the agent offers no choices for that setting instead of silently closing the menu,
  and submitting a value omits the impossible "Type /<cmd> to see its choices." retry hint. Add regression tests in
  crates/gui/farhelm-gui/src/direct_agent/tests.rs covering ready sessions with an advertised setting that has zero
  choices for both bare/menu selection and typed-value submission. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 12: `trailing-slash-label-handling.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/gui/farhelm-gui/src/direct_agent/slash.rs:212-230,
  Entry::Agent { name, description } and Entry::Choice { option_id, id, name, .. } store plain String values copied from
  farhelm_proto::direct_agent::SessionMeta, and only wrap them in HostText::from_host(...) during rendering in
  slash::row() (slash.rs:770-808). Similarly, DirectAgentView::current_mode and current_setting (view.rs:3322-3346) read
  raw String fields from self.transcript.meta() (proto SessionMeta stored in Transcript) and wrap them in
  HostText::from_host(...) at status-line render time. All existing display paths in slash.rs and view.rs do escape and
  isolate through HostText/HostSentence (and escaped() for Tab completion), so there is no current unescaped-display
  vulnerability. However, this departs from crates/gui/farhelm-gui/src/components/CONTRACT.md R-7KPFS ("Host-supplied
  text is its own type (HostText) from the moment the GUI decodes it.") and the guidance in
  crates/gui/farhelm-gui/src/host_text.rs:75-81,95-100 ("Call this where the GUI first reads a host-authored field (a
  session title, a host name, a model name, an error message relayed from a supervisor), not later at drawing time.").
- Decision: Accepted Q2 per-item recommendation (`fix code`: Wrapping the slash row fields at construction is a very
  small change in one file that brings the new menu projection in line with the desktop app's host-text type discipline
  and prevents future regressions.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Wrap agent-supplied display fields on slash::Entry (name and description in Entry::Agent; id and
  name in Entry::Choice) in HostText at construction in crates/gui/farhelm-gui/src/direct_agent/slash.rs (using
  HostText::raw() explicitly where raw values are needed for matching, row IDs, or dispatch, and reusing HostText in
  slash::row()), aligning Entry with R-7KPFS and R-3K9DF. (Optionally extend to a GUI-side HostText projection of
  SessionMeta if the maintainer prefers covering view.rs status lookups too.) Add/update unit checks covering the typed
  projection alongside existing escaping tests. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file
  and its index entry.
- Execution: pending.

#### PR 13: `trailing-slash-key-hints.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/gui/farhelm-gui/src/direct_agent/view.rs:3264-3301,
  DirectAgentView::status_line_element() emits fallback key hints ("Enter sends · Shift+Enter new line · Esc cancels the
  turn" during a turn, or "Enter sends · Shift+Enter new line" when idle) whenever mode, model, effort, and local queue
  are all empty and the surface is not closed. It does not check whether the slash menu is open and drawn
  (self.slash_shown_open(window, cx)). Similarly, the prompt editor's HoverHelp tooltip at view.rs:3102-3104
  unconditionally says "Type a prompt for the agent: Enter sends it, Shift+Enter starts a new line". An unguarded launch
  with no advertised modes or config options can reach ready
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:893-925,1059-1074), and the menu still offers built-ins (/clear,
  /model, /effort) even with empty metadata (slash.rs:250-258) or while starting. While the menu is open, Enter runs the
  highlighted row (view.rs:1508-1512) and Escape closes the menu without cancelling the turn (R-QHC43, R-51AQN). R-P8XKC
  (direct_agent/CONTRACT.md:171-183) mentions "The hint under the editor says Enter sends, which holds either way"
  (referring to immediate send vs queueing) and describes the alternate Enter meanings, but neither requires nor exempts
  keeping the prompt hint while the slash menu is open.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Switching the fallback hint while the menu is open is a
  tiny change and avoids telling the user that Escape cancels a turn or Enter sends a prompt when those keys actually
  close the menu or run a built-in command.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update DirectAgentView::status_line_element
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:3264-3301) so that when the fallback key hint is shown while the
  slash-command menu is open and drawn (slash_shown_open), it shows hints matching the open menu's keys (e.g., Enter
  runs the highlighted command/choice, Tab completes, Esc closes the menu) instead of claiming Enter sends and Esc
  cancels the turn. Add regression tests in crates/gui/farhelm-gui/src/direct_agent/tests.rs covering both idle and
  active turns with empty advertised metadata while the menu is open and after it closes. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 14: `trailing-slash-empty-name.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:2828-2831,
  collect_choices sets ConfigChoice.name via option.get("name").and_then(Value::as_str).unwrap_or(value), which defaults
  only a missing or non-string name to the ID, preserving "" or whitespace-only strings.
  crates/farhelm-proto/src/direct_agent.rs:643-646,835-843 only checks max byte length on choice names. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:3333-3346, DirectAgentView::current_setting falls back to
  option.current only when no choice matches option.current; when a choice matches, it unconditionally returns
  HostText::from_host(choice.name.as_str()). Since farhelm_proto::text::escaped("") == "" (and spaces stay spaces),
  status_line_element (view.rs:3264-3283) renders "model " or "effort " followed by blank text both visually and in its
  accessible name, even though the slash menu (slash.rs:790-798) still displays the choice's ID in parentheses. (Note:
  current_mode at view.rs:3322-3329 has the same pattern if a mode's name is blank.) Relates to
  CONTRACT/direct-agents.md R-QHC43 ("the status line shows the active model and effort alongside the mode when
  advertised") and direct_agent/CONTRACT.md R-67S0N. Actual vendor emission of blank choice names is unverified.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Falling back to the active choice's identifier when the
  display label is blank is a few lines of code and ensures the status line always shows the active setting instead of a
  dangling label.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs (current_setting, and optionally current_mode
  for consistency), when a matched choice's escaped display text is empty or whitespace-only (checking after escaping so
  visible escaped control/invisible characters still display as themselves), fall back to
  HostText::from_host(option.current.as_str()), preserving R-67S0N escaping. Add a regression test in
  crates/gui/farhelm-gui/src/direct_agent/tests.rs checking both the rendered status line text and its accessible name
  when the active model or effort choice has a short ID and an empty or space-only name. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 15: `trailing-hidden-slash-dismissal.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/gui/farhelm-gui/src/layers.rs:2571-2599,
  non-pass-through popovers attach .occlude().on_mouse_down_out(...) to their content wrapper (PlacedPopover.child). For
  a popover capped to the room above its anchor (Anchor::capped_to_room_above, used by the slash menu at slash.rs:597
  with MENU_MIN_ROOM = 44.), PlacedPopover::prepaint (layers.rs:2884-2890) sets self.hidden = true, clears self.surface,
  and returns early without laying out or prepainting self.child whenever room_above_in(anchor, area) < least.
  PlacedPopover::paint (layers.rs:2942-2944) then skips self.child.paint(window, cx). In
  vendor/gpui-pre/src/elements/div.rs:2677-2682,2877-2882, on_mouse_down_out registers its window mouse-down listener
  only during paint_mouse_listeners in Div::paint; floating (never-focus) popovers also have no focus-exit listener.
  Thus, while hidden for lack of room, an outside mouse press does not close the layer, so when room later returns the
  popover reappears still open with its old highlight. Directly contradicts
  crates/gui/farhelm-gui/src/layers/CONTRACT.md R-JARBF ("where that room is less than the least height the opener
  names, the popover is not drawn at all, though it stays open") combined with R-RWZ0K ("Escape, an outside press and
  its anchor going close it as any popover, but it closes alone.") and R-X9JFN (which explicitly names the slash-command
  menu). Reachability caveat: confirmed unconditionally for the layers API; in the shipped desktop window (560 px
  minimum height, and view.rs:3158,3907-3911,4007 reserving MENU_MIN_ROOM above prompt_area when pane height >= 320 px
  and an ask bar is up), hitting room_above < 44 px in the slash view requires tight vertical geometry or tall non-ask
  prompt content. Basis: crates/gui/farhelm-gui/src/layers/CONTRACT.md R-JARBF states (no open-question:) "where that
  room is less than the least height the opener names, the popover is not drawn at all, though it stays open", R-RWZ0K
  states "Escape, an outside press and its anchor going close it as any popover, but it closes alone", and R-X9JFN
  explicitly includes the slash-command menu. Current code on main (04a8d5a6) at
  crates/gui/farhelm-gui/src/layers.rs:2586-2599,2884-2890,2942-2944 skips painting self.child when self.hidden is true,
  so vendor/gpui-pre/src/elements/div.rs:2677-2682,2877-2882 never installs the outside-press listener. Registering the
  same outside-press check without a surface hitbox when hidden follows directly with no design choice, no spec rule
  change, and no deliberate code choice overturned. Not covered by any queued plan, BUGS.md, or FILTER.md.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/layers.rs (PlacedPopover::paint), when self.hidden is true for a
  non-pass-through popover, register a window mouse-down listener (without painting a surface hitbox) that checks
  !on_anchor && !on_descendant_popover and closes the layer via close_as(id, why, window, cx), matching the visible
  outside-press path at layers.rs:2588-2598 and honoring R-JARBF, R-RWZ0K, and R-X9JFN. Extend layers_tests.rs (around
  a_capped_popover_without_its_least_room_is_not_drawn) to verify that pressing outside the anchor while hidden closes
  the layer so restoring room does not bring it back, while no press preserves reopening on resize. Size gate: block and
  return to the maintainer if the diff exceeds about 100 lines (code, tests, and docs, excluding TRIAGE_OUTCOMES.md,
  queue removal, and changelog fragment). If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 16: `trailing-slash-tab-setting.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6).
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2768 and
  crates/farhelm-proto/src/direct_agent.rs:648-654,818-832 admit agent command names containing spaces (e.g. "model
  pro"). When the user selects that Entry::Agent row and presses Tab: (1) Entry::completion (slash.rs:459-467) checks
  Builtin::named(name) which is None for "model pro", so it inserts "/model pro "; (2) complete_slash
  (view.rs:2124-2137) records self.slash.highlighted = Some("direct-agent-slash-command-model pro") and calls
  follow_slash(false); (3) slash::query("/model pro ") (slash.rs:186-198) splits on the first space into ("model",
  "pro") and returns Query::Choices { command: Model, filter: "pro" }; (4) if "pro" matches an offered model choice,
  slash::entries returns non-empty Choice rows, so follow_slash keeps the menu open showing model choices, while
  slash_shown (view.rs:1949-1954) finds no row matching the stored agent row ID, leaving highlighted = None; (5)
  pressing Enter hits DirectAgentView::submit (view.rs:1508-1538) with selected = None, falls through to
  slash::typed("/model pro ", meta) -> Run::SetConfig, and the guard at view.rs:1519-1535 protects only Builtin::Clear,
  so DirectAgentInput::SetConfigOption is sent instead of a prompt. Partial overlap with unlanded plan
  plans/queue/slash-command-selection.md PR 01 (trailing-slash-tab-clear.md): PR 01 updates R-51AQN to keep a completed
  agent command's identity across Tab and Enter until edited or another row is explicitly chosen, which may prevent the
  wrong SetConfig dispatch if implemented generally, but PR 01's R-P8XKC wording and tests target only closed-menu
  trailing-whitespace "/clear " and do not cover slash::query flipping the open menu into Query::Choices with no
  highlight for "/model <choice>" or "/effort <choice>". Actual vendor use of such multiword command names is
  unverified.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Because a queued plan is already adding completion identity
  tracking for a closely related Tab-then-Enter bug, covering multiword model/effort collisions alongside or right after
  it is straightforward and keeps Tab-then-Enter consistent with clicking the row.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Build on (or coordinate with) plans/queue/slash-command-selection.md PR 01 so that Tab-completing
  an Entry::Agent command whose name starts with "model " or "effort " (matching a built-in value command and choice)
  preserves its completed agent-command identity across Tab and Enter until edited or another row is explicitly chosen,
  does not leave a spurious Query::Choices menu open with no highlighted row, and sends the same prompt on Tab then
  Enter as clicking that row does. Add a regression test in crates/gui/farhelm-gui/src/direct_agent/tests.rs comparing
  Tab+Enter against clicking a multiword agent command colliding with /model <choice> or /effort <choice> under
  unchanged metadata. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 17: `trailing-slash-old-setting-note.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). When a ready agent does not yet advertise an effort or model
  ConfigOption, running /effort or /model sets self.refusal = Some(refusal.sentence(NOTE_ID)) in
  DirectAgentView::run_slash (crates/gui/farhelm-gui/src/direct_agent/view.rs:2024-2029), storing only a formatted
  HostSentence ("This agent offers no effort setting, so /effort has nothing to change.") at view.rs:651. When the agent
  later sends config_option_update -> DirectAgentOutput::SessionMetaUpdated
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2081), DirectAgentView::output (view.rs:1155-1175) updates
  self.transcript's metadata but retires self.refusal only when it equals note(NOT_READY_TEXT) (and view.rs:1273 retires
  NOT_CONNECTED_TEXT on reconnect). Neither closing/dismissing the slash menu (slash.rs:643-650), editing the draft
  (composer_changed, view.rs:1909-1918), nor drilling down into /effort (Run::Fill, view.rs:2032-2038) clears
  self.refusal. Consequently, status_line_element (view.rs:3264-3283,3333-3346) shows the newly advertised value (e.g.,
  "effort high") at the same time local_rows() (view.rs:3430-3443) continues displaying "This agent offers no effort
  setting, so /effort has nothing to change." Relates to CONTRACT/global.md R-0GZCQ and CONTRACT/direct-agents.md
  R-QHC43.
- Decision: Accepted Q2 per-item recommendation (`fix code`: The view already retires stale "still starting" and "not
  connected" warnings for the exact same reason—so they don't contradict the live status beside them—and doing the same
  for a newly advertised setting is a tiny, self-contained fix.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: Track the reason/kind of command refusals stored in DirectAgentView::refusal
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:651) — or match the specific Refusal variant — so that when
  SessionMetaUpdated (or a snapshot) advertises the previously missing setting category (or when Run::Fill drills into
  it), the stale NoOption refusal (and any resolved NoChoice refusal, if desired) is cleared while unrelated warnings
  remain intact. Add a regression test in crates/gui/farhelm-gui/src/direct_agent/tests.rs checking that after a
  missing-setting refusal, advertising that setting retires the refusal note with the menu dismissed and the transcript
  at the bottom, without clearing other warnings. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

All 17 PRs correspond to settled outcomes and depend cleanly on `slash-command-selection`, with seven concrete
simplification/reuse improvements identified (reusing `prompt::ActionFrame` once across PR 01-02 without
over-generalizing it; reusing `components::option_heading`, `crate::harness` via a small `launch_glyph` helper,
`active_child` scroll indexing, and one neutral `row_pill` across PR 04 & PR 06 instead of `warn_badge` or new ranking
machinery; updating `TextInputState::set_text_at_end` in place using existing `last`-text deduplication in PR 09;
keeping PR 12 scoped to `slash::Entry` without a shadow `SessionMeta`; sharing the outside-press predicate in
`layers.rs` for PR 15; reusing `slash-command-selection` PR 01's completion identity and direct menu close in PR 16; and
replacing `DirectAgentView::refusal` with a tiny 2-variant enum in PR 17 coordinating with PR 11). Both former planning
choices are settled above: PR 04 adds a crisp small single-color F-and-cursor SVG mark in
`crates/gui/farhelm-gui/assets/icons/` + `assets.rs` (not `marks.rs`), and PR 01 refuses an unpresented replaced default
highlight with `PICK_GONE_TEXT`.

PR 01: Reuse `prompt::ActionFrame` (`crates/gui/farhelm-gui/src/prompt.rs:1230`) once on `Slash` (extending
`slash-command-selection` PR 05/06) to capture the drawn highlighted row identity when open with room, and gate
`DirectAgentView::submit` (`direct_agent/view.rs:1508-1538`); update `R-51AQN` (`direct_agent/INTERNALS.md`). PR 02:
Reuse PR 01's `ActionFrame` in `view.rs:1508-1538` and `render()` (`view.rs:3895-3902`) to gate reappearing-pick
acceptance and `PICK_GONE_TEXT` retirement; use a targeted one-shot `prompt::when_shown` notify only when retiring
`PICK_GONE_TEXT` (do not generalize `ActionFrame`). PR 03: Spec-only edit to `CONTRACT/keyboard-focus.md` (`R-9GM3R`)
and `direct_agent/INTERNALS.md` (`R-51AQN`). PR 04: Extract `harness::launch_glyph` in
`crates/gui/farhelm-gui/src/harness.rs` (shared by `session_list/row_marks.rs:376` and `DirectAgentView::follow_store`
`view.rs:2434`); add a small single-color (`currentColor`, 12-unit box / 10-unit span, path/rect geometry only, leading
`<svg`, Farhelm-original so no `THIRD_PARTY_NOTICES.md` entry and no conflict with `.agents/docs-media.md`) F-and-cursor
SVG in `crates/gui/farhelm-gui/assets/icons/` wired into `assets.rs` (not `marks.rs`); in
`direct_agent/slash.rs:696-827`, reuse `components::option_heading` (`components/option_row.rs:50`), track
`active_child` for `scroll_to_item` (matching `launcher/view/model_field.rs:363-386`), draw leading marks via
`components::command_glyph` (`components/command_surface.rs:116`), passing `palette.on_fill` when `selected == true` (so
both Farhelm's mark and the harness mark turn white on selected rows per `R-AVK7G`, since `command_glyph` overrides
inherited text color) and keeping `harness::ink(glyph, palette).unwrap_or(palette.fg_1)` on unselected harness rows
(`R-KZ1EX`: single-color SVG geometry tinted by one token at a time) + a local `row_pill` helper using
`theme::SELECTED_TEMPLATE_TAG_*` inside fixed `TEXT_WIDTH`, and prefix `accessible_name()`. Codify existing built-in
precedence (`entries()`/`default_highlight()`/`typed()`) in `CONTRACT/direct-agents.md` (`R-QHC43`) and
`direct_agent/INTERNALS.md` (`R-51AQN`). PR 05: Call
`focus::focus_control(&state.focus_handle(cx), &focus::Mark::take(cx), window, cx)` when unfocused in
`DirectAgentView::run_slash_entry` (`view.rs:1991-2004`). PR 06: Reuse PR 04's `row_pill` in `slash.rs:783-822` for a
non-shrinking `current` badge outside the truncated `HostSentence` inside fixed `TEXT_WIDTH`, and use
`HoverHelp::sentence` (`components/mod.rs:186`) for full choice name + ID; test via `with_real_text_system`. PR 07: Wrap
`the_status_line_shows_the_model_and_effort_beside_the_mode` (`direct_agent/tests.rs:5261-5290`) in
`crate::launcher::view_tests::with_real_text_system` (already used at `tests.rs:1384-1411`). PR 08: In
`DirectAgentView::run_slash_entry` (`view.rs:1991-2004`), clear `PICK_GONE_TEXT` and set
`self.slash.highlighted = Some(slash::row_id(entry))` before `entry.run(...)`. PR 09: Update
`TextInputState::set_text_at_end` (`components/text_input.rs:448-464`, whose only two callers are `Run::Fill` and
`complete_slash`) in place: short-circuit identical text (caret to end only), otherwise use `replace_all` and update
`self.1` (`last`) to reuse existing `Changed` suppression without adding a second method or flag. PR 10: Add explicit
element ID, `debug_selector`, `Role::Status`, and `aria_label(EMPTY_TEXT)` on the empty-state div in `SlashMenu::render`
(`slash.rs:725-730`, matching `quick_switcher.rs:1248-1256`). PR 11: Extend `slash::Refusal`, `Entry::run`, and `typed`
(`slash.rs:407-509`) to refuse empty-choices `ConfigOption`s without silent close or the impossible `/<cmd>` hint. PR
12: Wrap `Entry::Agent` and `Entry::Choice` display fields in `HostText` at construction in `slash.rs:213-305` (using
`.raw()` for matching, `row_id`, and dispatch); skip adding a parallel GUI-side `SessionMeta` mirror. PR 13: Pass
`(window, cx)` to `DirectAgentView::status_line_element` (`view.rs:3264-3319`) and switch fallback key hints when
`self.slash_shown_open(window, cx).is_some()`. PR 14: In `DirectAgentView::current_setting` (and `current_mode`,
`view.rs:3322-3346`), fall back to `option.current` when `farhelm_proto::text::escaped(name).trim().is_empty()` (keep
`HostText::presentation()` private). PR 15: Extract `close_if_outside_popover` in `crates/gui/farhelm-gui/src/layers.rs`
(`L2588-2598`), store `outside_press: Option<(LayerId, CloseCause)>` on `PlacedPopover`, and register a bubble
`MouseDownEvent` listener in `PlacedPopover::paint` (`L2932-2945`) when `self.hidden`; extend `layers_tests.rs:1514`. PR
16: Reuse `slash-command-selection` PR 01's completed-agent identity in `complete_slash` (`view.rs:2109-2139`) and
`submit()`, closing the menu directly on non-built-in-colliding `Entry::Agent` completion so `slash::query` does not
reopen `Query::Choices`. PR 17: Replace `DirectAgentView::refusal: Option<HostSentence>` (`view.rs:651`) with a local
2-variant `ViewRefusal` (`Static(&'static str)` | `Slash(slash::Refusal)`), retiring `NoOption` (and PR 11's
`NoChoices`) in `output()` on `Snapshot`/`SessionMetaUpdated` and in `run_slash` on `Run::Fill`.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/direct-agent-slash-menu-origin` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/direct-agent-slash-menu-origin/*` PRs exist on GitHub, read the entire log, all open
`plan/direct-agent-slash-menu-origin/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub
(GitHub is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`,
"Executing one plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/direct-agent-slash-menu-origin/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/direct-agent-slash-menu-origin/<nn>-<short-name>` (for example
  `plan/direct-agent-slash-menu-origin/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/direct-agent-slash-menu-origin/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/direct-agent-slash-menu-origin executor -m 'push <bookmark>'`), then push
  the bookmark, and log the pushed commit ID in `plan/direct-agent-slash-menu-origin`'s `log.md`
  (`plans/.agents/executing.md`, step 9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-direct-agent-slash-menu-origin-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/direct-agent-slash-menu-origin`
  record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/direct-agent-slash-menu-origin`'s `log.md` as they happen with a
scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/direct-agent-slash-menu-origin/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/direct-agents.md CONTRACT/global.md CONTRACT/helm-connection.md CONTRACT/keyboard-focus.md crates/farhelm-proto/src/direct_agent.rs crates/farhelm-supervisor/src/direct_agent/acp.rs crates/gui/farhelm-gui/INTERNALS.md crates/gui/farhelm-gui/src/assets.rs crates/gui/farhelm-gui/src/components/CONTRACT.md crates/gui/farhelm-gui/src/components/option_row.rs crates/gui/farhelm-gui/src/components/text_input.rs crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/harness.rs crates/gui/farhelm-gui/src/host_text.rs crates/gui/farhelm-gui/src/layers.rs crates/gui/farhelm-gui/src/layers/CONTRACT.md crates/gui/farhelm-gui/src/marks.rs crates/gui/farhelm-gui/src/prompt/CONTRACT.md crates/gui/farhelm-gui/src/session_list/quick_switcher.rs website/src/content/docs/docs/using/work-in-a-session.mdx
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part keyboard-focus
python3 -B scripts/spec-for --part security
```

### Must honor

- R-0GZCQ — Surface concrete, actionable errors (refuse empty choices in PR 11; retire stale setting refusals without
  clearing unrelated warnings in PR 17).
- R-KJ5VF — Make Tab+Enter on a multiword agent command behave identically to clicking that row (PR 16).
- R-569FE — Guard against plausible user mistakes and untrusted agent output such as spoofed /clear descriptions (PR 04,
  PR 12, PR 14).
- R-BN9KY — Treat agent-supplied commands, labels, and descriptions as untrusted (PR 04, PR 06, PR 12, PR 14).
- R-48XTJ — Obtain the session's harness mark and identity color only through crate::harness's exhaustive dispatch,
  never branching on harnesses in direct_agent (PR 04).
- R-SMCM7 — Treat R-9GM3R as a maintainer-confirmed decision (confirmed 2026-11-10) during PR 03.
- R-F64VS — Obtain explicit maintainer approval before changing maintainer-confirmed R-9GM3R (PR 03).
- R-4DGJ9 — Reconcile R-51AQN and spec-lore/HISTORY.md when maintainer-confirmed R-9GM3R changes (PR 03).
- R-TVR0D — Escape every agent-supplied command name, description, choice name/ID, hover help, and accessible name (PR
  04, PR 06, PR 11, PR 12, PR 14).
- R-ATSYP — Protect waiting prompts from accidental built-in /clear or unpresented replacement dispatch (PR 01, PR 02,
  PR 04, PR 08, PR 16).
- R-N40W8 — Keep the slash menu above any pending ask bar without covering permission details or answers (PR 04, PR 06,
  PR 15).
- R-R6TZG — Expose EMPTY_TEXT as Role::Status with aria_label, add origin prefixes, and keep status-line accessible text
  accurate (PR 04, PR 10, PR 13, PR 14).
- R-1AA63 — Move focus back to the editor only on an explicit user click on a slash row (PR 05).
- R-Y35VV — Preserve editor key handling, plain Tab completion, and Shift+Tab focus movement (PR 05, PR 09).
- R-AVK7G (`CONTRACT/session-status-row.md`) — Pass `palette.on_fill` to `components::command_glyph` on selected
  slash-menu rows so both Farhelm's F-and-cursor mark and the harness mark invert to white when highlighted (PR 04).
- R-G9KB0 — Act on the presented frame's slash-menu target and refuse unpresented replacements with `PICK_GONE_TEXT` (PR
  01, PR 02).
- R-YT23K — Hold explicit slash-menu presentation and withdrawal guards against early input (PR 01, PR 02).
- R-XRNS6 — Prevent late agent metadata updates from redirecting Enter onto an unshown command (PR 01, PR 02).
- R-P2EH0 — Keep Enter working on explicit arrow-key highlights scrolled out of view (PR 01, PR 02).
- R-QH32R — Keep withdrawn or unavailable choices refused regardless of scrolling (PR 02, PR 08).
- R-07RYQ — Escape all host/agent-supplied text outside raw PTYs in display and accessible names (PR 04, PR 06, PR 12,
  PR 14).
- R-RSZ8T — Preserve Emacs-style Ctrl text-field keys when adding undo-preserving replacement in text_input.rs (PR 09).
- R-4J7VJ — Provide informative hover help on every clickable option row, including full choice details (PR 06).
- R-04M12 — Keep slash-menu hover help placed beside the popover panel (PR 06).
- R-PGWZB — Keep editor attachment chips intact on built-in /clear and command refusals (PR 01, PR 02, PR 04, PR 08).
- R-77XBE — Keep direct-agent wire decode bounds unchanged while handling empty choices and blank names in the GUI (PR
  11, PR 14).
- R-119V8 — Dispatch new_conversation only for Farhelm's built-in /clear, never for an agent-advertised /clear (PR 04,
  PR 08).
- R-1CA9Z — Route focus, overlays, presentation signals, and host text exclusively through their foundation owners
  (All).
- R-T2TN6 — Cover every fix with deterministic automated GUI tests (All).
- R-G645K — Keep production GUI code free of unwrap and expect (All).
- R-VE9DD — Use the real text system (with_real_text_system) for every truncation, wrapping, or status-line layout test
  (PR 04, PR 06, PR 07).
- R-44AXK — Keep repeated menu row text spans at computed width with flex_none(), never flex_1, even with marks, origin
  pills, and current badges (PR 04, PR 06).
- R-MH2DV — Supply a computed text width for long option lists (PR 04, PR 06).
- R-SAMRN — Use stable domain-keyed element IDs for menu rows, section headers, and the empty-state status node (PR 04,
  PR 10).
- R-T7BJX — Call run_until_parked() outside update_window and render before querying in in-process GPUI tests (All).
- R-HSMRA — Use only fake ordered channels and executor timers under GPUI's deterministic scheduler (All).
- R-RQX27 — Avoid cfg(test) behavior branches in production code (All).
- R-7KPFS — Wrap agent-supplied slash::Entry fields in HostText at construction (PR 12).
- R-BHA03 — Draw and isolate all agent-supplied text through the shared host-text element (PR 04, PR 06, PR 11, PR 12,
  PR 14).
- R-3K9DF — Use HostText::raw() explicitly for matching/dispatch and keep escaped spellings separate from raw values (PR
  12, PR 16).
- R-V21EK — Isolate each agent-supplied value inside HostSentence (PR 04, PR 06, PR 11, PR 12, PR 14).
- R-N9C6S — Never concatenate agent-supplied text with app text outside HostSentence (PR 04, PR 06, PR 11, PR 14).
- R-95RYK — Build choice hover help naming full choice name and ID through HostSentence (PR 06).
- R-1A6DV — Keep OptionRow non-focusing when clicking moves focus to the prompt editor (PR 05).
- R-ZXHK1 — Source all colors for marks, section headers, pills, badges, and empty-state text exclusively from theme
  tokens (PR 04, PR 06, PR 10).
- R-BN6N3 — Confine gpui-base InputState::replace_all usage to components/text_input.rs (PR 09).
- R-F2Q8S — Use unmodified gpui-base APIs without forking GPUI Kit (PR 09).
- R-F0DP6 — Preserve Up/Down capture handling in components/text_input.rs (PR 09).
- R-KB6F9 — Preserve clipboard-write counting in components/text_input.rs (PR 09).
- R-67S0N — Draw and name all agent values, status-line fallbacks, refusals, and completions escaped through
  HostText/HostSentence (PR 04, PR 06, PR 11, PR 12, PR 14).
- R-F20D9 — Keep discard counts, upload warnings, and uncertain-send notes distinct when retiring stale setting refusals
  (PR 17).
- R-MVNCQ — Never branch on harness names in direct_agent (PR 04).
- R-F8PMQ — Persist the completed draft in PromptDrafts when using the undo-preserving completion path (PR 09).
- R-1S9PD — Keep attachment-limit refusals untouched when retiring stale setting refusals (PR 17).
- R-7Q1B1 — Keep Shift+Tab reaching the transcript while the slash menu is open (PR 05).
- R-J71VR — Move focus back to the editor exclusively through the focus coordinator (PR 05).
- R-57V6P — Use focus::focus_control with a fresh focus::Mark from the click to focus the editor on the page (PR 05).
- R-895Y0 — Respect open dialogs and moved-on checks when calling focus::focus_control (PR 05).
- R-8GH0R — Maintain a single drawn focus target after every in-process test step (PR 05).
- R-JARBF — Keep a capped popover hidden when room above is below its minimum height while still open (PR 15).
- R-RWZ0K — Dismiss a hidden non-pass-through never-focus popover on outside press without painting a surface hitbox or
  taking focus (PR 05, PR 15).
- R-X9JFN — Keep the slash-command menu as a never-focus popover (PR 05, PR 15).
- R-G5V54 — Leave pointer-through popovers unaffected by the hidden-popover outside-press listener (PR 15).
- R-D2GV0 — Preserve the overlay invariant across all test steps (PR 15).
- R-DT3YT — Bind slash-menu Enter dispatch to presented row state (PR 01, PR 02).
- R-TS3VJ — Use prompt::when_shown so drawn-only frames never count as presented for default highlights or reappearing
  picks (PR 01, PR 02).
- R-2TZ5M — Allow live state to refuse a gone or replaced slash choice without silently substituting another (PR 01, PR
  02).
- R-STXSN (INTERNALS.md): Keep module rules (R-51AQN) aligned with governing product parts (CONTRACT/direct-agents.md,
  CONTRACT/keyboard-focus.md) and surface product-rule edits for maintainer approval.
- R-F64VS (INTERNALS.md): Do not depart from maintainer-confirmed decisions without explicit maintainer approval.
- R-4DGJ9 (INTERNALS.md): Reconcile product rules and detailed module contracts together in PR 03 and PR 04.
- R-48XTJ (INTERNALS.md): Obtain the agent-command harness mark in PR 04 exclusively through the exhaustive harness UI
  map (crates/gui/farhelm-gui/src/harness.rs) with no per-harness branching in shared slash-menu code.
- R-0GZCQ (CONTRACT/global.md): Surface concrete, actionable refusals when slash operations cannot run (empty-choices
  /model or /effort, withdrawn picks, unavailable rows) without silently closing or pretending success, and retire stale
  refusals only when resolved.
- R-KJ5VF (CONTRACT/global.md): Keep equivalent controls behaving identically (plain /clear + Enter open vs. closed
  menu; row click vs. arrow navigation on stale warnings; bare /model or /effort menu pick vs. typed Enter; Tab+Enter
  vs. clicking a multiword agent command).
- R-569FE (CONTRACT/global.md): Defend against agent metadata updates, spoofed descriptions, multiword collisions, and
  stale-highlight fallbacks causing accidental sends, setting changes, or /clear.
- R-BN9KY (CONTRACT/global.md): Treat all agent-supplied command names, descriptions, option labels, choice names, and
  IDs as untrusted (HostText at construction, HostSentence in hover/display, blank check after escaping, origin
  separation from Farhelm built-ins).
- R-B9WN9 (CONTRACT/global.md): Keep all prompt-editor and slash-menu changes scoped to directly integrated agent
  sessions without displacing raw terminal mode.
- R-C3KTG (crates/INTERNALS.md): Keep crates/gui/farhelm-gui free of any dependency on crates/farhelm-helm.
- R-07KG1 (crates/INTERNALS.md): Read direct-agent metadata in the GUI only from the wire stream, never from helm
  internals.
- R-N5DRS (crates/INTERNALS.md): Keep exact gpui-pre 0.3.12 and GPUI Kit 0.9.1 pins unchanged when implementing PR 09
  and PR 15.
- R-WKWRY (crates/INTERNALS.md): Keep cargo clippy --all-targets -- -D warnings (including GUI unwrap_used/expect_used
  bans) green across all PRs.
- R-BWGME (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Preserve Farhelm built-in /clear mapping to
  NewConversation and agent-advertised /clear mapping to a plain prompt, without changing supervisor /clear semantics.
- R-ZE9PQ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep GUI handling compatible with supervisor
  snapshots (including trimmed/empty choice lists) and live SessionMetaUpdated events without altering supervisor stream
  framing.
- R-AE47K (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Leave supervisor checkpoint formats and golden blobs
  untouched.
- R-A6JEC (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep raw choice IDs unchanged for SetConfigOption
  dispatch and carry-over across clears.
- R-KZ1EX (CONTRACT/session-status-row.md): Preserve each harness's identity mark and color when drawing the session's
  harness mark in the slash menu (PR 04).
- R-M1C7C (CONTRACT/session-status-row.md): Use the harness mark color in PR 04 strictly to identify agent origin, never
  activity or permission mode.
- R-X68AF (CONTRACT/session-status-row.md): Keep live /model and /effort updates confined to the status line under the
  prompt editor without altering launch-time permission hovers or details-bar command text.
- R-869QJ (CONTRACT/terminal-core.md): Keep Shift+Enter inserting a newline in the direct-agent prompt editor and
  sending ESC CR in terminal tabs.
- R-STXSN (INTERNALS.md) — Keep product parts authoritative for observable slash-menu and hover-highlight behavior;
  surface product-rule updates explicitly.
- R-48XTJ (INTERNALS.md) — Source PR 04's harness mark, identity color, and label exclusively through
  crates/gui/farhelm-gui/src/harness.rs and LaunchHarness::display_name, with no per-harness branches in
  direct_agent/slash.rs.
- R-QDBET (INTERNALS.md) — Keep all implementation Rust within the workspace.
- R-5HAG9 (INTERNALS.md) — Keep the GPUI desktop app free of non-Rust runtime code.
- R-7NVTN (INTERNALS.md) — Add no start-up sweeps, inter-process locks, or ownership markers.
- R-0GZCQ (CONTRACT/global.md) — Surface concrete, actionable notes for empty-choices settings and withdrawn/unpresented
  picks, and retire stale missing-setting refusals when the setting is advertised.
- R-569FE (CONTRACT/global.md) — Defend against untrusted agent metadata updates, spoofed /clear descriptions,
  accidental fallback to Farhelm's /clear, and multiword agent command collisions.
- R-BN9KY (CONTRACT/global.md) — Treat all agent-supplied command names, descriptions, and option labels as untrusted
  escaped data (HostText/HostSentence) from construction through hover help and status fallbacks.
- R-KJ5VF (CONTRACT/global.md) — Keep pointer click, arrow selection, and Tab+Enter behavior consistent for the same
  slash command (editor focus on click, clearing stale withdrawal warnings, multiword agent command dispatch).
- R-B9WN9 (CONTRACT/global.md) — Keep all direct-agent prompt and slash-menu changes confined to the direct-agent
  surface without displacing raw terminal mode.
- R-8XZ82 (CONTRACT/notifications-alerts.md) — Preserve direct-agent attention-withdrawal semantics; refused Enter sends
  no input and withdraws no waiting or blocked alert.
- R-M5XPE (CONTRACT/file-links.md) — Ensure PR 15's hidden-popover outside-press listener paints no surface hitbox
  (self.surface stays None) so hidden popovers never falsely block link clicks.
- R-4DZA6 (crates/farhelm-helm/src/sessions/CONTRACT.md) — Keep direct-agent wire messages, t tags, and frame bounds
  unchanged.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-9GM3R` in `CONTRACT/keyboard-focus.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-9GM3R: A menu has one highlight, set by whichever moved last (pointer or keys), and Enter acts on it.
  >
  > ### R-9GM3R: One highlight per menu
  >
  > enforced_by:
  > test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_pointer_and_the_arrows_move_one_highlight_and_enter_runs_it,
  > test:crates/gui/farhelm-gui/src/layers_tests.rs::arrows_walk_every_menu_item_and_wrap_and_the_pointer_moves_the_same_highlight

- **Approved / planned new text:**

  > - R-9GM3R: A dropdown or context menu has one highlight, set by whichever moved last (pointer or keys), and Enter
  >   acts on it; field-driven suggestion lists and the direct-agent slash-command menu keep Enter on the keyboard
  >   highlight while pointer hover only shades a row for clicking.
  >
  > ### R-9GM3R: One highlight per menu
  >
  > Dropdown and context menus keep a single highlight moved by whichever input acted last (pointer hover or keyboard
  > arrows), and Enter acts on it. Field-driven suggestion lists (such as the launcher and quick switcher) and a
  > directly integrated agent's slash-command menu are exempt: pointer hover shades rows for clicking without moving the
  > keyboard highlight that Enter runs, so a resting pointer cannot redirect Enter.

#### 2. `R-QHC43` in `CONTRACT/direct-agents.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-QHC43: Typing / at the start of a single-line prompt opens a non-focusing command menu above the editor (and
  >   above any pending ask bar) with built-in commands (/clear, /model, /effort) and any commands the agent advertises,
  >   navigable by Up/Down, Tab, Enter and Esc (Esc closes the menu without clearing the draft or cancelling a turn);
  >   the status line shows the active model and effort alongside the mode when advertised (command behavior in detail).
  >   Farhelm's `/clear` discards waiting prompts without confirmation, which its menu row warns about, in the app when
  >   sent and on the host when processed, each side reporting how many prompts and attachment references it discarded,
  >   even if a fresh conversation is refused or fails. It starts a fresh conversation only when idle and ready (limits
  >   and recovery in detail).

- **Approved / planned new text:**

  > - R-QHC43: Typing / at the start of a single-line prompt opens a non-focusing command menu above the editor (and
  >   above any pending ask bar) with Farhelm's built-in commands (/clear, /model, /effort) and any commands the agent
  >   advertises, visibly and accessibly distinguished by origin (Farhelm's mark vs. the session's harness mark, quiet
  >   section headers, truncation-safe origin labels, and screen-reader origin prefixes) and navigable by Up/Down, Tab,
  >   Enter and Esc (Esc closes the menu without clearing the draft or cancelling a turn); on duplicate names such as
  >   `/clear`, Farhelm's built-in always lists first and runs on a typed name plus Enter unless an agent command was
  >   explicitly picked, completed, or recalled; the status line shows the active model and effort alongside the mode
  >   when advertised (command behavior in detail). Farhelm's `/clear` discards waiting prompts without confirmation,
  >   which its menu row warns about, in the app when sent and on the host when processed, each side reporting how many
  >   prompts and attachment references it discarded, even if a fresh conversation is refused or fails. It starts a
  >   fresh conversation only when idle and ready (limits and recovery in detail).
  >
  > (Detail addition under ### R-QHC43: The slash-command menu) The command menu separates Farhelm's built-in commands
  > from commands the agent advertises with quiet section headers, Farhelm's mark versus the session's harness mark,
  > truncation-safe origin pills that stay visible even when long command descriptions clip, and screen-reader origin
  > prefixes. When an agent advertises a command sharing a built-in's name (such as `/clear`), Farhelm's built-in always
  > lists first and is highlighted by default, so typing the name and pressing Enter (with the menu open or closed) runs
  > Farhelm's built-in; explicitly picking, Tab-completing, or recalling the agent's command keeps it as an agent
  > prompt.

#### 3. `R-51AQN` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-51AQN: The slash menu, a never-focus popover above the ask bar and editor, opens only on a user edit of a
  >   one-line `/` draft, reads its rows from the draft and holds its highlight by row; Escape closes it until the next
  >   edit. Built-ins never queue. Dispatching `/clear` discards locally queued prompts with a visible note and keeps
  >   the editor's chips (withdrawn or hidden agent choice and feedback in detail).
  >
  > (Detail excerpts) ...a click on a row leaves focus in the editor (R-1A6DV)... An advertised command named as a
  > built-in is listed as the agent's own row after the built-ins... The highlight is held by the row's identity, never
  > its index: the agent changing its rows never moves it to another; a completed choice or agent command stays the pick
  > until the next edit or arrow... The refusal ends when the pick is shown again or the user edits, chooses another row
  > or dismisses the menu.

- **Approved / planned new text:**

  > - R-51AQN: The slash menu, a never-focus popover above the ask bar and editor, opens only on a user edit of a
  >   one-line `/` draft, reads its rows from the draft, visually and accessibly separates Farhelm built-ins from
  >   agent-advertised commands with Farhelm-first precedence on duplicate names, keeps Enter on the presented keyboard
  >   highlight while pointer hover only shades rows for clicking, and holds its highlight by row; Escape closes it
  >   until the next edit. Built-ins never queue. Dispatching `/clear` discards locally queued prompts with a visible
  >   note and keeps the editor's chips (withdrawn, unpresented, or hidden choice, multiword completion, and feedback
  >   rules in detail).
  >
  > (Detail updates for PR 01/02/03/04/05/16)
  >
  > - PR 01/02: Automatic default highlights bind to the row identity presented on screen (`prompt::when_shown`,
  >   R-TS3VJ); when live metadata replaces or reorders that default before presentation, Enter refuses with the
  >   choose-again note (`PICK_GONE_TEXT`) rather than running the unpresented replacement. A withdrawn-pick refusal
  >   retires on restoration only once a frame showing the restored row is presented (`prompt::when_shown`), not merely
  >   drawn.
  > - PR 03: Pointer hover shades rows for clicking without moving the keyboard highlight that Enter runs (R-9GM3R,
  >   R-1A6DV).
  > - PR 04: Built-ins and agent-advertised commands draw under quiet section headers with Farhelm's mark vs. the
  >   session's harness mark (from `crate::harness`, R-48XTJ), truncation-safe origin pills, and screen-reader origin
  >   prefixes; duplicate names (such as `/clear`) always list Farhelm's built-in first and highlight it by default
  >   unless an agent command was explicitly picked, completed, or recalled.
  > - PR 05: Clicking a row keeps or returns focus to the editor via `focus::focus_control`.
  > - PR 16: Building on `slash-command-selection` PR 01, Tab-completing a multiword agent command whose name starts
  >   with `model ` or `effort ` keeps its completed agent-command identity across Tab and Enter without switching the
  >   open menu to `Query::Choices`.

#### 4. `R-P8XKC` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-P8XKC: In the prompt editor Enter sends the prompt, runs a built-in command typed with the menu closed, or in an
  >   empty editor answers a waiting request with the picked option. With the slash-command menu open, Enter runs the
  >   highlighted command or follows R-51AQN when the pick is hidden or nothing is highlighted. Shift+Enter breaks the
  >   line.
  >
  > (Detail lines 176-182) The hint under the editor says Enter sends, which holds either way. Enter has three other
  > meanings, each where the user cannot mean a prompt: while the slash-command menu is open it runs the highlighted
  > command or choice (R-QHC43) or follows R-51AQN when the pick is hidden or nothing is highlighted; with the menu
  > closed, a one-line draft that starts with its slash and is exactly `/clear`, or `/model` or `/effort` with or
  > without a value (trailing spaces aside), runs that built-in command...

- **Approved / planned new text:**

  > - R-P8XKC: In the prompt editor Enter sends the prompt, runs a built-in command typed with the menu closed, or in an
  >   empty editor answers a waiting request with the picked option. With the slash-command menu open, Enter runs the
  >   highlighted command or follows R-51AQN when the pick is hidden, not yet presented, or nothing is highlighted.
  >   Shift+Enter breaks the line.
  >
  > (Detail updates for PR 01/13/16)
  >
  > - PR 01: Include "not yet presented" alongside "when the pick is hidden or nothing is highlighted".
  > - PR 13: Replace "The hint under the editor says Enter sends, which holds either way." with: "When no slash-command
  >   menu is drawn, the fallback hint under the editor says Enter sends, which holds for immediate send and queueing
  >   alike; while the slash-command menu is open and drawn, the fallback hint names the open menu's keys instead."
  > - PR 16 (building on `slash-command-selection` PR 01): Clarify that a Tab-completed agent command stays an agent
  >   prompt until edited even when its text matches a built-in command or value command (including `/model <choice>` or
  >   `/effort <choice>`), not only `/clear` with trailing whitespace.

### Planning spec-compliance findings carried into execution

- PR 01, PR 03, PR 04, PR 16 (and PR 02/05 alignments): update R-51AQN in
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (both summary and detail) to cover presented-row gating of
  automatic default highlights and reappearing picks via prompt::when_shown, pointer hover shading without moving
  keyboard highlight, Farhelm vs. harness origin presentation and Farhelm-first precedence, editor focus return on row
  click, and multiword /model or /effort Tab-completion preservation; record entries in
  spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md.
- PR 01: Enter refuses with `PICK_GONE_TEXT` ("That command is no longer shown. Choose again.") when live metadata
  replaced an automatic default highlight before frame presentation; update `R-51AQN` accordingly.
- PR 01, PR 13, PR 16: update R-P8XKC in crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md (and fix the summary/detail
  defect on the editor hint) for unpresented open-menu highlights (PR 01), fallback editor key hints while the slash
  menu is open and drawn (PR 13), and Tab-completed multiword agent commands colliding with /model <choice> or /effort
  <choice> (PR 16).
- PR 01 (manifest honesty): Add "crates/gui/farhelm-gui/src/prompt" to depends in
  crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md and add "direct-agents" to implements in
  crates/gui/farhelm-gui/src/prompt/CONTRACT.md when direct_agent starts calling prompt::when_shown (R-TS3VJ), and
  verify with scripts/spec-for check.
- PR 04 (manifest honesty & assets): Add "crates/gui/farhelm-gui/src/harness" to depends in
  crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md and add "direct-agents" to implements in
  crates/gui/farhelm-gui/src/harness/CONTRACT.md when slash.rs draws harness marks via the exhaustive harness UI map
  (R-48XTJ), and verify with scripts/spec-for check. Place Farhelm's F-and-cursor icon in
  `crates/gui/farhelm-gui/assets/icons/` + `assets.rs` (not `marks.rs`; verified no conflict with
  `.agents/docs-media.md` and no `THIRD_PARTY_NOTICES.md` entry required) and pass `palette.on_fill` to `command_glyph`
  on selected rows (`R-AVK7G`).
- PR 04 (blast radius / user docs): Update the "Slash commands" section of
  website/src/content/docs/docs/using/work-in-a-session.mdx to describe the Farhelm vs. agent section headers, marks,
  origin pills, and deterministic built-in /clear precedence alongside the R-QHC43 update.
- PR 15 (manifest honesty): Add "direct-agents" to implements in crates/gui/farhelm-gui/src/layers/CONTRACT.md (matching
  launcher-flow and terminal-links already listed for R-X9JFN's three surfaces) when fixing hidden PlacedPopover
  outside-press dismissal in layers.rs, and verify with scripts/spec-for check.

### Concern checklist answers

- **R-3BX7G: Does it change what an older or newer helm or supervisor sends or accepts?:** No. No helm-supervisor
  protocol message, framing, hello, grid stream, direct-agent stream wire message, or stored launch changes; proto and
  supervisor files in the planned paths are read-only references.
- **R-6D400: Does it change what a running terminal or agent host, client tag, hello, adoption/replay, or
  snapshot/checkpoint means?:** No. No change to terminal-host, agent-host, client tags, hello negotiation, adoption,
  replay, terminal snapshots, or agent checkpoints.
- **R-RDJKN: Does it change what the app or helm fetches from get.farhelm.io or farhelm.io, or what the feedback
  endpoint accepts?:** No. Nothing fetched from get.farhelm.io or farhelm.io or sent to the feedback endpoint changes;
  only user docs prose in work-in-a-session.mdx is updated.
- **R-ZM4W8: Does it change what survives a restart, or what an older or newer build reads back?:** No. No database
  schema, migration, file format, state-directory layout, stored preference, or default changes; all modified
  slash-menu, refusal, undo, and popover state is transient in-window UI state.
- **R-QMPWJ: Could a session started by an older farhelm or a resumed conversation hand this build something it no
  longer accepts, or reach a moved/deleted path?:** No. Sessions started by an older Farhelm or resumed conversations
  exchange the exact same direct-agent stream messages and checkpoints, and no paths are moved or deleted.
- **R-C5698: Does it change what the installer writes, what the updater or uninstall reads, what a release publishes, or
  what an older installer/app expects?:** No. No change to installer writes, updater/uninstall reads, Mac app bundle
  layout, or published release artifacts.
- **Path-independent: Does it change what an older or newer component sees (wire message, protocol version, persisted
  row/file format, field meaning/default, snapshot fixture)?:** No. All 17 outcomes are GUI-local behavior, specs,
  tests, and docs; no wire message, protocol version, persisted schema/file, default, or snapshot fixture changes.
- **Path-independent: Does it change what survives a restart of helm, supervisor, or desktop app, or what a running
  session needs after an update?:** No. Restart durability and reattach recovery are unchanged; all modified state is
  transient per-window UI state.
- **Path-independent: Does it change the installer's or updater's layout, the Mac bundle, or what the release site
  serves?:** No. None of the installer, updater, Mac bundle, or release site components is touched.
- **Path-independent: Does it change the CLI surface agents are taught, or what an agent sees in its terminal?:** No. No
  farhelm CLI commands, flags, outputs, or raw terminal/PTY behaviors change.
- **Path-independent: Does it add an outbound connection, a credential flow, a trust decision, or a destructive
  action?:** No new outbound connection, credential flow, trust decision, or destructive action. Existing
  destructive/irreversible actions (Farhelm's /clear discarding queued prompts without confirmation and sending prompts
  with attached files) are strictly narrowed/guarded by PR 01, PR 02, PR 04, PR 08, and PR 16.
- **Path-independent: Does it add a per-harness or per-provider branch outside the places AGENTS.md, 'Code rules',
  names?:** Yes (guarded — must honor R-48XTJ). PR 04 displays the session's harness mark and identity label in
  direct_agent/slash.rs and must source them exclusively via the exhaustive harness UI map
  (crates/gui/farhelm-gui/src/harness.rs and LaunchHarness::display_name), with no per-harness branch in
  direct_agent/slash.rs. Routing caught harness/CONTRACT.md only incidentally via session_list and components; adding
  direct_agent -> harness (depends) and harness -> direct-agents (implements) closes that gap permanently.

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

**Antigravity (ACP) slash commands now show whether each command comes from Farhelm or the agent.** Built-in commands
like `/clear` always appear first and win when you type `/clear` and press Enter, with distinct icons and labels so
agent commands cannot be mistaken for Farhelm's.
