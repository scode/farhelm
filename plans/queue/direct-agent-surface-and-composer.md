# Fix direct-agent inert veil, async paste, IME, and composer notices

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `direct-agent-surface-and-composer`
- Dependencies: runs after `plans/queue/acp-supervisor-prompt-queue.md`, `plans/queue/prompt-history-drafts.md` (do not
  start until every listed plan has landed and left `plans/queue/INDEX.md`).

## The goal

Execute the 13 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.
(`trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md` is superseded and retired by
`plans/queue/acp-supervisor-prompt-queue.md` on `main` and is excluded from this stack.)

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/direct-agent-surface-and-composer/01-direct-agent-inert-surface`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-inert-surface-leaks-focus-and-links.md`
   (`review_feedback_queue/trailing-direct-agent-inert-surface-leaks-focus-and-links.md`)
2. PR 02 (`plan/direct-agent-surface-and-composer/02-direct-agent-composer-sync`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-composer-sync-paste-breaks-files.md`
   (`review_feedback_queue/trailing-direct-agent-composer-sync-paste-breaks-files.md`)
3. PR 03 (`plan/direct-agent-surface-and-composer/03-startup-screen-reader`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-startup-screen-reader.md` (`review_feedback_queue/trailing-startup-screen-reader.md`)
4. PR 04 (`plan/direct-agent-surface-and-composer/04-direct-agent-ime-and`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-ime-and-escape-focus-bugs.md`
   (`review_feedback_queue/trailing-direct-agent-ime-and-escape-focus-bugs.md`)
5. PR 05 (`plan/direct-agent-surface-and-composer/05-direct-agent-composer-attachments`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-composer-attachments-and-refusals.md`
   (`review_feedback_queue/trailing-direct-agent-composer-attachments-and-refusals.md`)
6. PR 06 (`plan/direct-agent-surface-and-composer/06-direct-agent-transcript-memory`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-transcript-memory-and-drawer-bugs.md`
   (`review_feedback_queue/trailing-direct-agent-transcript-memory-and-drawer-bugs.md`)
7. PR 07 (`plan/direct-agent-surface-and-composer/07-blank-send-notes`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-blank-send-notes.md` (`review_feedback_queue/trailing-blank-send-notes.md`)
8. PR 08 (`plan/direct-agent-surface-and-composer/08-clear-stale-restored-note`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-stale-restored-note.md` (`review_feedback_queue/trailing-clear-stale-restored-note.md`)
9. PR 09 (`plan/direct-agent-surface-and-composer/09-ready-unread-count`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ready-unread-count.md` (`review_feedback_queue/trailing-ready-unread-count.md`)
10. PR 10 (`plan/direct-agent-surface-and-composer/10-launch-settings-description`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-launch-settings-description.md` (`review_feedback_queue/trailing-launch-settings-description.md`)
11. PR 11 (`plan/direct-agent-surface-and-composer/11-clear-discard-covered`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-clear-discard-covered.md` (`review_feedback_queue/trailing-clear-discard-covered.md`)
12. PR 12 (`plan/direct-agent-surface-and-composer/12-startup-completed-upload`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-startup-completed-upload.md` (`review_feedback_queue/trailing-startup-completed-upload.md`)
13. PR 13 (`plan/direct-agent-surface-and-composer/13-startup-empty-history`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-startup-empty-history.md` (`review_feedback_queue/trailing-startup-empty-history.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved the 2 remaining active product-rule edits
  (`R-SEM24`, `R-X68AF`) recorded in `## Spec compliance` verbatim as shown on the planning questions page. The earlier
  `R-ATSYP` reconnect-queue edit was superseded by `plans/queue/acp-supervisor-prompt-queue.md`, and the pre-answer
  Option-B edit for `R-FSQB0` (`CONTRACT/attachments.md`) was superseded by the maintainer's settled
  `keep-chips-visible` choice on PR 12, under which base `R-FSQB0` remains true unchanged.

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **If a file finishes uploading right after direct-agent startup fails or the session closes, how should Farhelm show
  it?** Settled choice: Keep the removable attachment chips visible beside the closed/failed status line so you see what
  landed and can remove it Context: Right now the editor hides when startup fails, so a file that finishes uploading a
  moment later stays attached to the saved draft invisibly.
- **Where should the async clipboard paste logic for the direct-agent prompt editor live?** Settled choice: Share the
  direct-agent view's existing async paste queue (mirrors attached terminals, smallest change) Context: Fixing
  Wayland/macOS file and screenshot paste in the prompt editor requires reading the clipboard asynchronously. This can
  either share the direct-agent view's existing async paste queue (mirroring attached terminals) or live inside the
  generic text-input component with its own task handle.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-direct-agent-inert-surface-leaks-focus-and-links.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) in crates/gui/farhelm-gui/src/direct_agent/view.rs and
  crates/gui/farhelm-gui/src/direct_agent/links.rs. The previously narrowed link-press bug is fixed (set_inert(true)
  calls self.links.dropped() at view.rs:876, covered by a_cmd_press_pending_when_the_view_goes_inert_opens_nothing),
  while the remaining parts still hold: (1) DirectAgentView::render (view.rs:3821-3846) draws the enabled NEW_LINES_ID
  button whenever new_lines > 0 without gating on !self.inert, leaving a focusable Tab stop behind
  chrome::inert_scrim(cx) (view.rs:4025); (2) set_inert(true) (view.rs:865-885) does not clear self.selection or
  self.links hover/disclosure state, and render (view.rs:3731-3733) still calls self.links.follow_hover(cx) and
  self.links.place_disclosure(pressing, window, cx) while self.inert is true, keeping file or remote loopback
  disclosures open above the scrim and unavailable card; (3) render (view.rs:3959-3968, 3972-3983) unconditionally
  attaches key_context(actions::DIRECT_AGENT_CONTEXT), capture_key_down(Self::key_down), and capture_action handlers
  even while self.inert is true, unlike AttachedTerminal::render
  (crates/gui/farhelm-gui/src/terminal/attached.rs:2225-2242). Contradicts CONTRACT/session-view.md R-WHJ9X ("keeps its
  last screen and tabs dimmed and inert under the unreachable card"),
  crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-CZFGC ("the set treats it as it treats an attached terminal: ...
  the inert veil ... draws dimmed and sends nothing while inert"), crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md
  R-40VYY ("An inert surface tracks no handle and draws no editor, so it keeps none"), and focus/CONTRACT.md R-8GH0R.
  Basis: CONTRACT/session-view.md R-WHJ9X requires: "An already-open terminal keeps its last screen and tabs dimmed and
  inert under the unreachable card"; crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-CZFGC requires: "the set
  treats it as it treats an attached terminal: ... the inert veil ... draws dimmed and sends nothing while inert"; and
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-40VYY states: "An inert surface tracks no handle and draws no
  editor, so it keeps none." None carry open-question lines. Current code on main (04a8d5a6) at view.rs:865-885,
  3731-3733, 3821-3846, 3959-3983 directly contradicts these rules, and the fix mirrors AttachedTerminal
  (attached.rs:735-755, 2225-2242) with no design choice or spec change.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Gate the new-lines pill, key context, key capture/action listeners, hover tracking, and link
  disclosure placement in DirectAgentView::render on !self.inert; clear selection and hover/disclosure state in
  DirectAgentView::set_inert(true) (closing any open disclosure layer) to match AttachedTerminal under R-WHJ9X, R-CZFGC,
  R-40VYY, and R-8GH0R. Add focused GPUI regression tests verifying Tab cannot reach NEW_LINES_ID while inert, an open
  link disclosure closes on set_inert(true), and inert key context/handlers are inactive. Size gate: block and return to
  the maintainer if the diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog
  fragment) exceeds about 100 lines. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 02: `trailing-direct-agent-composer-sync-paste-breaks-files.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/components/text_input.rs:1142-1152,
  TextInput::render handles input::Paste by calling synchronous cx.read_from_clipboard(), returning early if None. (1)
  On Wayland, vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:693-699 returns None from Clipboard::read() for every
  clipboard offer owned by another program, so DirectAgentView::composer_paste is never called; the Paste action falls
  through to GPUI Kit's text-only async paste, dropping screenshots and pasting text or nothing for copied files. (2) On
  macOS, vendor/gpui-pre-macos/src/platform.rs:1207-1220 calls general_pasteboard.read() (text-first) from
  read_from_clipboard(), whereas read_from_clipboard_payload_async() calls general_pasteboard.read_payload() (File >
  Image > Text priority), so mixed image+text pasteboard items paste the text label instead of attaching the image. Both
  AttachedTerminal::paste (crates/gui/farhelm-gui/src/terminal/attached.rs:1599) and
  DirectAgentView::paste_via_file_upload already use cx.read_from_clipboard_payload_async() for these reasons. Directly
  contradicts CONTRACT/attachments.md R-ZT4FW ("file references first, then image data, then plain text"), R-PGWZB
  ("Pasted or dropped files and images are uploaded ... or in a directly integrated agent's session attached to the next
  prompt as a removable chip"), R-6KW0W, direct_agent/INTERNALS.md R-1S9PD ("An ordinary paste in the editor offers
  files and images before the editor takes text"), and CONTRACT/terminal-links.md R-4YZ96 / R-5W6NH. Basis:
  CONTRACT/attachments.md R-ZT4FW ("classified by flavor: file references first, then image data, then plain text"),
  R-PGWZB ("Pasted or dropped files and images are uploaded ... or in a directly integrated agent's session attached to
  the next prompt as a removable chip"), R-6KW0W, direct_agent/INTERNALS.md R-1S9PD ("An ordinary paste in the editor
  offers files and images before the editor takes text"), and CONTRACT/terminal-links.md R-4YZ96 / R-5W6NH explicitly
  require this behavior with no open-question lines. Current code on main (04a8d5a6) at text_input.rs:1142-1152
  contradicts them, and the fix follows the existing async payload-read pattern in AttachedTerminal::paste with no spec
  change or design fork.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/components/text_input.rs, when on_paste is set on an editable
  TextInput, intercept input::Paste with stop_propagation and read via cx.read_from_clipboard_payload_async(),
  preserving R-4YZ96 and R-5W6NH (drop late plain-text insertion if the user edited, moved the cursor, left the field,
  or pasted again before the async read finishes); pass the resolved ClipboardItem to on_paste and insert plain text
  only when on_paste returns false and the paste target still matches. Add regression tests for foreign Wayland
  file/image paste and macOS mixed image+text paste in the direct-agent composer. Size gate: block and return to the
  maintainer if the diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment)
  exceeds about 100 lines. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-startup-screen-reader.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection of crates/gui/farhelm-gui/src/direct_agent/view.rs and
  vendor/gpui-pre/src/{element.rs,elements/div.rs,elements/text.rs}. In view.rs:2765-2782, DirectAgentView::turn_header
  renders the header state ("connecting…", "◐ starting…", "● ready", "✕ setup failed", "✕ agent connection lost",
  "ended", turn status, and plan progress) in a div().id(TURN_HEADER_ID) with no .role(...) or .aria_label(...). In
  view.rs:3848-3856, the closed-editor status line (closed.line() for Ended, Failed, Lost) renders in
  div().id(ENDED_ID).child(closed.line()) with no .role(...) or .aria_label(...). (Similarly, CONNECTING_ID at
  view.rs:3858-3874 has no role or label.) Per vendor/gpui-pre/src/element.rs:446-450, div.rs:1956-1962, and
  text.rs:256-336, GPUI emits an AccessKit node only when an element has both an id and a non-GenericContainer
  a11y_role(); bare &str / String children have no id or role. By contrast, READY_ID ("Agent ready", view.rs:3382) uses
  HostSentence (host_text.rs:949-956), which sets Role::Label and aria_label. Directly contradicts
  CONTRACT/keyboard-focus.md R-R6TZG ("All consent, warning and status text shown in the desktop app is exposed to
  assistive technology (screen readers and similar)"). Unverified with a live screen reader; confirmed from
  accessibility-tree emission code. Basis: CONTRACT/keyboard-focus.md R-R6TZG states in so many words: "All consent,
  warning and status text shown in the desktop app is exposed to assistive technology (screen readers and similar)" with
  no open-question line. Current code on main (04a8d5a6) at view.rs:2765-2782 and 3848-3856 emits no accessibility nodes
  for these status lines (despite view.rs:288 citing R-R6TZG). The fix follows directly by adding roles and accessible
  labels using existing component patterns, with no spec change or deliberate code choice overturned.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Expose the direct-agent turn header (TURN_HEADER_ID), closed-editor status line (ENDED_ID), and
  connecting placeholder (CONNECTING_ID) to assistive technology with appropriate accessibility roles and labels per
  CONTRACT/keyboard-focus.md R-R6TZG (matching existing status/label conventions in farhelm-gui and avoiding noisy
  live-region spam on 1-second elapsed-time ticks). Add accessibility-node tests covering connecting, starting, ready,
  setup failed, connection lost, and ended states. Size gate: block and return to the maintainer if the diff (code,
  tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment) exceeds about 100 lines. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-direct-agent-ime-and-escape-focus-bugs.md`

- Outcome: `fix spec+code`.
- Assessment: Partly correct on main (04a8d5a6) — 4 of 5 bundled sub-issues still hold, while 1 of 5 is already fixed:
  (1) Stale IME composition blocks shortcuts (g20/f13, g22/f2, g23/f4) — CONFIRMED: DirectAgentView::composer_state()
  (view.rs:837-841) still returns Some even when self.inert || self.closed().is_some() hides the composer
  (view.rs:3075-3077), TextInputState::is_composing (components/text_input.rs:396-404) checks marked_text_range without
  checking focus (unlike AttachedTerminal::is_composing at attached.rs:795-797), and SessionPane::surface_is_composing
  (session_pane.rs:620-644) checks neither focus nor mounted state; focus/CONTRACT.md R-VDCN9 (lines 343-345) also omits
  "holds focus" for direct-agent editors. (2) Ended surface focus & dead scroll-stop keys (g20/f10 #1) — ALREADY FIXED
  in commit 9b2ddc5f8 (#5287): DirectAgentView::forward_focus (view.rs:2414-2430) now forwards focus to
  self.transcript_stop whenever self.closed().is_some(), and direct_agent/INTERNALS.md R-40VYY (lines 38-39, 258-260)
  was updated to match. (3) Mac Edit > Copy disabled outside composer (g20/f10 #2) — CONFIRMED: DirectAgentView::render
  (view.rs:3972-3983) only handles gpui_component::input::Copy and never actions::CopyTerminalSelection (dispatched by
  Mac Edit > Copy per text_input.rs:762), violating R-C65ZF and R-BKMZE when focus is on the Transcript scroll stop or a
  closed surface. (4) Idle Escape swallows tooltip/focus-help dismissal (g22/l1) — CONFIRMED: text_input.rs:1066-1077
  calls cx.stop_propagation() unconditionally when state.text(cx).is_empty(), so DirectAgentView::escape
  (view.rs:1605-1610) swallows Escape even when idle/disconnected, blocking actions::Dismiss and violating
  layers/CONTRACT.md R-MJM9P and R-X7RG1. (5) Invisible editor selection blocks Mac Copy after setup fails/exits
  (ready/r22) — CONFIRMED: view.rs:3974-3978 checks !composer.state.selection_empty(cx) even when the composer is hidden
  (self.closed().is_some()), blocking recopying selected transcript rows under R-NZ6AQ / R-Z6HX9.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: All four remaining bugs are straightforward, low-risk
  fixes with clear user-facing annoyance (especially stuck session shortcuts after an IME composition and dead macOS
  Copy on transcripts), and aligning the composition rule makes direct-agent editors consistent with terminals.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Address the 4 remaining sub-issues (ended-surface focus forwarding is already fixed in
  9b2ddc5f8): (1) return None from DirectAgentView::composer_state() when inert or closed, require focus in
  SessionPane::surface_is_composing / TextInputState::is_composing, and align focus/CONTRACT.md R-VDCN9 so direct-agent
  editors require focus plus marked text just like terminals; (2) handle actions::CopyTerminalSelection on
  DirectAgentView on macOS when focus is outside the composer so Edit > Copy works on selected transcript rows (R-C65ZF,
  R-BKMZE); (3) gate editor_selection precedence in Mac Copy on the composer actually being drawn and focused so a
  hidden editor selection cannot block transcript Copy; (4) make TextInput::on_escape_when_empty return bool and call
  cx.stop_propagation() only when DirectAgentView::escape actually drops a queued prompt or sends/arms an interrupt,
  letting idle Escape dismiss tooltips and focus help (R-MJM9P, R-X7RG1). Add regression tests for all 4 cases. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-direct-agent-composer-attachments-and-refusals.md`

- Outcome: `fix code`.
- Assessment: All 4 remaining open sub-items in this file are confirmed on main (04a8d5a6) in
  crates/gui/farhelm-gui/src/direct_agent/view.rs (the two earlier parts narrowed out of this file — positional chip
  removal and attachment-cap refusal shadowing — remain fixed since bcc99b7af #5301): (1) Ask bar shortcuts past 9
  options (g20/f11 #2): ask_bar (view.rs:2957-2963) formats key hints as (index + 1) or alt_digit(index + 1) without
  capping at 9, displaying 10 / ⌥10 even though ask_key (view.rs:1735-1741) only accepts 1..=9 and ask_hint
  (view.rs:2583) caps at .min(9). (2) Stale self.unsent shadows non-attachment self.refusal (g20/f16): local_rows
  (view.rs:3430-3443) still gates rendering self.refusal on self.unsent.is_none(), while send_prompt (view.rs:1559-1583)
  and run_slash (view.rs:2045-2064) set self.refusal (TOO_LONG_TEXT, closed.line(), NOT_CONNECTED_TEXT, NOT_READY_TEXT)
  without clearing self.unsent, violating CONTRACT/global.md R-0GZCQ. (3) Dropped-prompt note hides /model or /effort
  not-ready retry guidance after Restart (ready/r43): same root cause in local_rows (view.rs:3430) when Unsent::Dropped
  persists across a same-pane Restart with and run_slash sets self.refusal = Some(note(NOT_READY_TEXT)) (view.rs:2049,
  2063), violating R-51AQN ("while it starts the note asks the user to try again once it is ready"). Note partial
  overlap: plans/queue/queued-prompt-delivery.md PR 04 (trailing-slash-recovery-notice.md) plans to render refusal and
  recovery notices independently beside the editor, which may subsume (2) and (3) if implemented for all self.refusal
  values, though its acceptance criteria only name slash refusals with a draft/scrolled transcript and it does not touch
  (1) or (4). (4) Unconfirmed prompt restoration drops attachment chips and mishandles attachments-only prompts
  (g20/l3): struct Sending (view.rs:428-435) stores only text (dropping attachments/chips when flush() pops Queued at
  view.rs:1466-1480), settle_stale (view.rs:1197-1223) matches only sending.text (so attachments-only text == "" can
  falsely match a previous empty prompt), and composer() (view.rs:3079-3089) checks only state.text(cx).is_empty()
  without self.chips.is_empty(), restoring no chips and showing UNSENT_TEXT over an empty editor for attachments-only
  prompts.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Restoring a prompt without its attached files can easily
  make a user resend an incomplete prompt, hiding "too long" or "still starting" refusals makes Enter look broken, and
  omitting shortcut badges past 9 is a one-line cleanup.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Fix the 4 remaining open sub-issues in crates/gui/farhelm-gui/src/direct_agent/view.rs: (1) omit
  the digit key hint on ask-bar option buttons when index >= 9 to match ask_key and ask_hint; (2) preserve attachment
  chips (display name + host path) on Queued, Sending, and restore, check state.text(cx).is_empty() &&
  self.chips.is_empty() before restoring into the editor, handle attachments-only prompts cleanly in settlement and
  Unsent::Named/Dropped/sending/queued rows; (3) ensure self.refusal (prompt too long, closed, not connected, not ready
  for /model or /effort) is never hidden by self.unsent (coordinating with plans/queue/queued-prompt-delivery.md PR 04
  if it has already separated refusal and recovery notices beside the editor). Add regression tests for each case. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-direct-agent-transcript-memory-and-drawer-bugs.md`

- Outcome: `fix code`.
- Assessment: Bundled 5 sub-items in `crates/gui/farhelm-gui/src/direct_agent/view.rs` and `transcript.rs` against main
  `04a8d5a68`: 4 still hold, 1 is already fixed. 1. STILL HOLDS (`g20/f12`): `DirectAgentView::retire`
  (`view.rs:1386-1401`) clears `opener`, `handle`, `pump`, `restart`, `forget_faults`, `cancel_on_start`, `live`,
  `retired`, but omits `self.paste = None`, `self.clock = None`, and `self.spinner = None` (contrast `set_inert` at
  `view.rs:873` clearing `self.paste = None`). A completing clipboard read calls `view.offer(...)`, posting an
  attachment refusal on the retired view; `self.clock` and `self.spinner` keep running while the entity is held. 2.
  STILL HOLDS (`g21/f1`): `Transcript::seen_asks` (`transcript.rs:198, 452-453, 461`) calls
  `self.seen_asks.get(&request_id)` instead of `.remove(&request_id)` on `PermissionResolved`, and `Transcript::trim`
  (`transcript.rs:303-328`) never prunes `seen_asks` or `thoughts` (`transcript.rs:194`). Both grow without bound over a
  long-lived attachment, contrary to `R-9AFFA` and `R-SDPP7`. 3. STILL HOLDS (`g21/f3`): `diff_counts`
  (`transcript.rs:1114-1119`) and `body_lines` (`transcript.rs:1129-1145`, also used by `detail_rows` at
  `transcript.rs:1159` for the ask bar) pass `old_text` and `new_text` through `layout_lines`
  (`transcript.rs:1349-1354`) before `changed_region` (`transcript.rs:1097-1111`). Because `layout_lines` strips
  trailing `\n`, strips `\r` before `\n`, and expands `\t` to 8-column spaces, tab-vs-space, CRLF-vs-LF, and
  trailing-newline edits compare equal (`+0 −0` and zero diff rows in both drawers and ask bar, weakening `R-N40W8`).
  Also `layout_lines("")` returns `[""]`, so `old_text: Some("")` -> `"a\n"` renders a bogus `- ` line and `+1 −1`. 4.
  ALREADY FIXED (`g21/f6`): `Transcript::rebuild` (`transcript.rs:284-290`) now assigns `self.plan = snapshot.plan;` and
  `self.meta = snapshot.meta;` AFTER the `for event in snapshot.transcript` loop. Fixed in commit `9b2ddc5f8`
  (`feat: show when a direct agent is starting, ready or failed (#5287)`). 5. STILL HOLDS (`g21/f8`):
  `Transcript::toggle` (`transcript.rs:831-855`) derives target polarity from
  `self.items.iter().find(|item| fold_key(item).as_ref() == Some(key))` (the oldest matching item) instead of the
  clicked drawer. If a tool-call ID is reused after a finished read (`open == false`) for a newer running call
  (`open == true`), clicking the running call negates `false` to `true`, leaving it open while expanding the earlier
  finished read. (Not covered by `plans/queue/permission-request-integrity.md` PR 01, which targets overlapping carried
  commands rather than sequential reuse after completion.)
- Decision: Accepted Q2 per-item recommendation (`fix code`: All four remaining bugs are concrete and straightforward to
  fix in the desktop direct-agent module—especially unbounded memory growth over long attachments and hidden
  whitespace/line-ending diffs in the permission bar.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Fix the 4 remaining bugs in `crates/gui/farhelm-gui/src/direct_agent/view.rs` and
  `transcript.rs`: (1) clear `paste`, `clock`, and `spinner` in `DirectAgentView::retire`; (2) remove resolved entries
  from `seen_asks` and bound/prune `thoughts` in `Transcript`; (3) compare raw lines (preserving tabs, CR, trailing
  newlines, and empty-file zero-line handling) before display normalization in `diff_counts` and `body_lines` so
  whitespace/line-ending edits show up in drawers and the ask bar; (4) pass the clicked drawer's open state (or target
  state) into `Transcript::toggle` so reused tool IDs toggle from the clicked drawer. Add focused unit/GUI regression
  tests for each of the four fixes. (Sub-item 4 on `Transcript::rebuild` plan/meta overwrite is already fixed in
  `9b2ddc5f8`.). If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-blank-send-notes.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`) for both sub-items (`ready/r6` and `queue/q12`). 1. `view.rs:1555-1558`
  (`send_prompt`) permits empty text when `attachments` is non-empty
  (`if text.trim().is_empty() && attachments.is_empty() { return; }`), matching `farhelm_proto::direct_agent` validation
  (`crates/farhelm-proto/src/direct_agent.rs:739-754`). 2. `view.rs:1233-1248` (`drop_unsendable`, invoked when the run
  exits, fails setup, or loses its connection) keeps only `text` from `restore`, `sending`, or `queued.front()`,
  dropping attachment paths, and stores `Unsent::Dropped(closed, text)`. `prompt_warnings` (`view.rs:3476-3479`) renders
  `closed.unsent()` followed by `first_line(text)`. 3. `view.rs:1466-1480` (`flush`) moves `attachments` into
  `DirectAgentInput::SendPrompt` and retains only `text` in `Sending`. In `settle_stale` (`view.rs:1210-1216`), an
  unaccounted-for send predating `/clear` formats `"Delivery uncertain for the prompt before /clear — "` +
  `first_line(&sending.text)`. 4. `first_line` (`view.rs:3655-3657`) returns
  `layout_lines(text).into_iter().next().unwrap_or_default()`, which is `""` for a file-only prompt (`""`) or a prompt
  starting with a blank line (`"\nfoo"`). Thus both warning paths (and `Unsent::Named` at `view.rs:3473-3475`, plus
  `sending`/`queued`/`held` rows at `view.rs:3395, 3409, 3423`) display a trailing blank after the colon or em-dash,
  failing to name the prompt as `CONTRACT/direct-agents.md` `R-ATSYP` and
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` `R-A70GF` require. (Note: the secondary remark in `queue/q12`
  about two file-only prompts colliding on text equality is already covered by `R-A70GF`'s accepted gap: "a lost prompt
  whose text equals the last prompt the agent did get reads as delivered", though carrying attachment metadata could
  optionally tighten that too.) Not covered by `plans/queue/queued-prompt-delivery.md` (PR 04 only separates refusal and
  recovery notices) or `prompt-history-drafts.md`. Not `clearly_settled` because choosing the fallback label format
  (first nonblank line, filename vs. attachment count, and whether to cover queued/sending rows too) is a minor UX
  choice.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Keeping a short fallback label (first nonblank line or
  attached filename/count) is a small, clean UI fix that makes the warning notices meaningful for file-only prompts,
  which the editor explicitly allows.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Retain attachment summary info (e.g., filenames or count) alongside prompt text on `Sending`,
  `Unsent`, and `uncertain_before_clear` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`, and use a shared escaped
  preview helper that picks the first nonblank line or falls back to the escaped attachment name/count (e.g.,
  `report.pdf` or `2 attachments`). Apply across `drop_unsendable`, `settle_stale` (`/clear` uncertainty and
  `Unsent::Named`), and queued/sending rows so no warning ends blank. Add regression tests for file-only and
  leading-blank-line prompts on both startup failure and `/clear` reattach. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-clear-stale-restored-note.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6, including after #5301) in
  crates/gui/farhelm-gui/src/direct_agent/view.rs:312-313,1614-1633,1909-1918,2069-2099,3079-3089,3469-3486. When a
  reconnect restores an unconfirmed prompt into an empty editor, composer() sets self.unsent = Some(Unsent::Restored).
  Neither Ctrl+C (interrupt), user edits (composer_changed), nor dispatching /clear (run_slash, clear branch at
  2069-2090) clears or updates self.unsent, even though run_slash empties the editor (set_text('', ...)).
  prompt_warnings() (3469-3486) therefore continues displaying UNSENT_TEXT ('The connection dropped before this prompt
  was confirmed; it is back in the editor.') over the empty editor and into the cleared conversation until a new prompt
  or /model|/effort runs. Not covered by queued-prompt-delivery.md (PR 04 handles /model|/effort refusal hiding unsent)
  or clear-and-restart.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Saying a prompt is back in an empty editor right after
  clearing the conversation is directly contradictory, and retiring that note when the editor is emptied is a tiny, safe
  UI fix.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs, retire Unsent::Restored (or switch it to
  naming the earlier unconfirmed prompt without claiming it is still in the editor) when the restored draft is cleared
  by /clear, Ctrl+C, or edited away, while preserving Unsent::Named, Unsent::Dropped, and uncertain_before_clear
  independently. Add a GUI regression test covering reconnect restoration followed by clearing the draft and dispatching
  /clear. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-ready-unread-count.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`) for both sub-items (`ready/r19` and `ready/r39`).
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-Q76YA` explicitly requires: (1) "otherwise the rows appended
  since, and not rows a fold opened, are counted on the `↓ N new lines` pill" (lines 29-30), and (2) "So the count is
  rebased as the snapshot is applied, not at the next draw: the rows counted as new just before the snapshot are still
  counted after it" (lines 209-210), with no `open-question:`. Current code contradicts both: 1. (`ready/r19`): In
  `view.rs:1151-1180`, `seen_end` (`usize`) is rebased via
  `self.seen_end = self.appended(self.transcript.rows().len()).saturating_sub(pending);`. When a `Ready` snapshot hides
  startup notices on rebuild (`transcript.rs:269, 287`), `rows` drops without a matching `fold_rows` delta, so
  `appended` can be smaller than `pending`. `saturating_sub` clamps `seen_end` to `0`, shrinking the unread count shown
  on the pill even though the user never read those lines. 2. (`ready/r39`): `view.rs:3576-3582` (`appended`) computes
  `((trimmed + rows).cast_signed() - isize::from(marker) - self.transcript.fold_rows()).max(0).cast_unsigned()`. Because
  `Transcript::rebuild` (`transcript.rs:263, 287`) preserves `fold_rows` across rebuilds (relied on by
  `transcript.rs::fold_changes_are_counted_apart_from_new_rows`), expanding drawers while starting (large positive
  `fold_rows`) followed by a shorter replacement snapshot (e.g. `session/load` + hidden `Ready` checkout notices) makes
  `(trimmed + rows - marker - fold_rows)` negative; `.max(0)` clamps `appended` to `0`, and subsequent live rows
  continue clamping to `0` until they overcome the negative deficit, leaving the `↓ N new lines` pill silent. Fix
  follows directly with no design choice and no spec change: keep `appended` and `seen_end` signed (`isize`) in
  `view.rs` (removing `.max(0)` in `appended` and `.saturating_sub(pending)` in rebasing, clamping only the final pill
  delta `(appended - seen_end).max(0) as usize`), while leaving `Transcript::fold_rows` intact. Meets all three
  conditions of `clearly_settled`. Basis: Clearly settled under `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
  `R-Q76YA` (no `open-question:`): "otherwise the rows appended since, and not rows a fold opened, are counted on the
  `↓ N new lines` pill" and "the rows counted as new just before the snapshot are still counted after it." Current code
  in `crates/gui/farhelm-gui/src/direct_agent/view.rs:1176-1180, 3576-3582` contradicts both via unsigned
  `saturating_sub(pending)` and `.max(0).cast_unsigned()` clamping. Using signed `isize` for `appended` and `seen_end`
  fixes both cases directly with no design choice, no spec edit, and no deliberate code choice overturned.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Keep `DirectAgentView::appended` and `DirectAgentView::seen_end` signed (`isize`) in
  `crates/gui/farhelm-gui/src/direct_agent/view.rs` so rebasing across a shorter `Ready` or replacement snapshot
  preserves the exact pre-snapshot `pending` count and immediately counts subsequent live rows without clamping at zero,
  while preserving `Transcript::fold_rows` across rebuilds. Add regression tests for both (1) a shorter `Ready` snapshot
  preserving an existing scrolled-up unread count and (2) later live output incrementing from zero after expanded
  drawers are replaced by a shorter `Ready` snapshot. Enforce `R-Q76YA` with no spec changes. Size gate: block and
  return to the maintainer if the diff exceeds about 100 lines (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  queue removal, and changelog fragment). If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 10: `trailing-launch-settings-description.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (`04a8d5a68`). `CONTRACT/session-status-row.md` `R-SEM24` (lines 28-29, 235-236) and
  `R-X68AF` (lines 53-54, 330-331) say the agent mark, permission hovers, and details-bar command field name the model,
  effort, and mode "Farhelm applied at launch" / "that Farhelm applied through the agent's protocol at launch". In the
  GUI, `crates/gui/farhelm-gui/src/permission.rs:49-61` (`ProtocolSettings::of`) reads only the requested launch
  `selection` from `SessionLaunch::Agent`, and `crates/gui/farhelm-gui/src/session_list/row_marks.rs:226` ("Set through
  the agent's protocol: model ...") and `crates/gui/farhelm-gui/src/session_pane/details.rs:507` ("Set through the
  agent's protocol, not this command: model ...") present those requested choices as set. However, in
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:921-943`, if the agent does not offer the requested model or effort
  (or refuses it), Farhelm emits a warning ("the agent does not offer {what} ...; it keeps its own") and continues to
  `Ready` per `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-ZE9PQ` (lines 591-592). (Note: Guarded
  permission mode DOES fail the run if not applied per `R-3CZP5`, so the inaccuracy is specifically for model and
  effort.) Not covered by queued plans, `BUGS.md`, or `review_feedback_queue/FILTER.md`. Note `TODO.md` "Plan decisions
  to revisit" has an unrelated entry about `/model` and `/effort` slash changes not updating these launch hovers; this
  finding is about launch-time fallback before any slash command.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Changing the spec and two hover phrases from
  "applied"/"Set" to "requested" is tiny, truthful, and avoids adding new protocol/storage state just to echo what the
  live status line already displays.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Reword `CONTRACT/session-status-row.md` (`R-SEM24` and `R-X68AF`) and the corresponding GUI hover
  text in `crates/gui/farhelm-gui/src/session_list/row_marks.rs` and
  `crates/gui/farhelm-gui/src/session_pane/details.rs` so they describe the stored launch choices as
  requested/configured at launch (e.g., "Requested through the agent's protocol" / "Launch settings sent through the
  agent's protocol") rather than promising they were applied, and update the associated unit tests. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 11: `trailing-clear-discard-covered.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6), including after commit bcc99b7af (#5301, `acp-attachment-limit`).
  In crates/gui/farhelm-gui/src/direct_agent/view.rs:3754-3797,4003-4020, the transcript scroller has no bottom
  clearance, and `strip` (`self.attachments.read(cx).strip(cx)`) is drawn as an
  `.absolute().right_0().bottom_0().max_w(relative(0.8))` opaque overlay
  (crates/gui/farhelm-gui/src/terminal/attachments.rs:283-328) directly over the bottom-right corner of the transcript
  container, with no dismiss control on upload failures. Local `/clear` discard counts (`self.discard`) are rendered in
  `prompt_area` below the transcript container (view.rs:3889-3891,3912-3918) and are therefore protected from `strip`
  (verified by `clear_counts_and_an_uncertain_send_stay_visible_beside_an_upload_failure` at
  direct_agent/tests.rs:5027-5067, which attaches an empty snapshot). However, host-side discard warnings ("Discarded N
  queued prompt(s) at the agent (M attachment(s))..." from acp.rs:582-594,1274-1282) are emitted as
  `DirectAgentOutput::Notice` inside the transcript itself. When a long transcript is NOT replaced (e.g., `/clear`
  discards prompts queued at the agent while a turn or another clear is in progress, or `session/new` fails) and an
  upload failure persists in `strip`, that host discard warning is the bottom row of the transcript, directly beneath
  the opaque bottom-right overlay—and scrolling up only moves that last row down out of the viewport, so the obscured
  right 80% (attachment counts and reason the conversation stayed open) cannot be scrolled into view until more output
  arrives or another upload clears the strip. Note: `attachments.rs:286-290` explains the overlay exists for PTY
  terminals so adding a line does not resize/reflow the terminal grid—a constraint that does not apply to a direct-agent
  transcript. Governing rules: R-QHC43 (CONTRACT/direct-agents.md:232-233) and R-F20D9
  (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:242-243: "Report discard counts separately from warnings about
  uploads and uncertain sends"). Not covered_plan (queued-prompt-delivery.md PR 04 covers refusal vs unsent notes beside
  the editor, not the upload strip over the transcript), not covered_filter (reachable in ordinary long sessions, cannot
  be scrolled into view), and not clearly_settled (multiple reasonable UI fixes: adding bottom clearance to the
  direct-agent scroller when `strip` is shown vs placing the direct-agent upload strip outside the transcript overlay).
- Decision: Accepted Q2 per-item recommendation (`fix code`: The overlay only exists to avoid resizing a PTY terminal
  grid, which does not apply to the direct-agent transcript; giving the direct-agent surface non-overlapping upload
  status (or bottom scroll clearance) is a small, clean fix that prevents unreadable bottom lines during upload errors.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Ensure host-side `/clear` discard notices at the bottom of a long direct-agent transcript cannot
  be covered by the upload status strip in crates/gui/farhelm-gui/src/direct_agent/view.rs (either by rendering the
  direct-agent upload strip in flow outside the transcript scroller, or by reserving matching bottom clearance inside
  the transcript scroller while the strip is visible). Add a real-layout regression test in
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs` with a long transcript, a trailing host discard warning, and a
  persistent upload failure verifying their bounds do not overlap. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 12: `trailing-startup-completed-upload.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed in crates/gui/farhelm-gui/src/direct_agent/view.rs:2152-2165,2175-2179,3075-3077,3130 and
  crates/gui/farhelm-gui/src/terminal/attachments.rs:770-797. DirectAgentView::offer() admits files while starting
  (self.closed() is None). If setup fails, the agent exits, or the protocol session is lost before the upload finishes,
  composer() returns None at line 3075 (hiding chip_list() at line 3130). When the upload then succeeds,
  Attachments::finished() clears self.running (hiding the progress strip) and emits Uploaded with no strip line, and
  DirectAgentView::uploaded() adds the chip and persists it via keep_draft() without checking self.closed() or calling
  Attachments::not_typed(). Neither a chip nor a completion notice is drawn while the closed surface remains open, even
  though the file landed on the host and remains attached to the session's kept draft for a future restart.
  CONTRACT/attachments.md R-FSQB0 states "the chip appears when it completes" and R-EDBS2 states "an attachment must
  never disappear silently"; GUI INTERNALS.md R-1S9PD explicitly covers refusing new offers on a closed surface (noting
  in view.rs:2171-2172 that chips are gone so nobody could see or remove them), but does not specify what happens to an
  already-admitted upload completing after closure. Not covered by plans/queue/prompt-history-drafts.md PR 04 (which
  only prevents a late upload during a history walk from overwriting the underlying draft text).
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Attachments should not silently vanish when an upload
  finishes right after startup fails or the agent exits, and picking between a landed-path notice and showing removable
  chips on a closed surface belongs in the attachment rule alongside the code fix.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Specify in crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (R-1S9PD) what happens when an
  already-admitted upload completes after the direct-agent surface closes (either showing a completion notice with the
  host path and whether it remains on the draft, or keeping removable chips visible beside the closed line), implement
  that behavior in crates/gui/farhelm-gui/src/direct_agent/view.rs, and add a regression test with a drop before setup
  failure and upload completion afterward. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 13: `trailing-startup-empty-history.md`

- Outcome: `fix code`.
- Assessment: Confirmed in crates/gui/farhelm-gui/src/direct_agent/view.rs:1233-1248,1850-1903,3075-3077 (with same-pane
  surface retention confirmed in session_pane.rs:507-534 and terminal/set.rs:1602-1605). When the user queues a prompt
  during a fresh start (with no prior transcript prompts), types a draft, and presses Up, self.history becomes
  Some(Browse { index: 0, draft }) and the editor shows the queued entry. If setup fails, drop_unsendable() clears
  self.queued and composer() hides the editor without unwinding self.history or restoring the draft. A same-pane named
  Restart with (permitted by R-0B625) reuses the same DirectAgentView and reopens the editor while
  self.history_entries() is now empty. Pressing Down calls browse(false, ...) which returns false early at line 1879
  (`let Some(newest) = entries.len().checked_sub(1) else { return false; }`) before taking self.history and restoring
  browse.draft. Directly contradicts crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ ("A history walk shows
  entries without touching the kept draft, so leaving the walk restores what the user had typed."), which has no
  open-question: and was already used under the clearly settled rule for sibling items
  trailing-recalled-command-draft.md and trailing-startup-history-upload.md in TRIAGE_OUTCOMES.md. Not covered by
  plans/queue/prompt-history-drafts.md. Fix follows directly in browse() (~10 lines plus test). Basis: All three
  conditions of the clearly settled rule in review_feedback_queue/.agents/triage.md hold: (a)
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ states in so many words with no open-question: "A history
  walk shows entries without touching the kept draft, so leaving the walk restores what the user had typed." (same rule
  already applied under clearly settled in TRIAGE_OUTCOMES.md for trailing-recalled-command-draft.md and
  trailing-startup-history-upload.md); (b) confirmed in crates/gui/farhelm-gui/src/direct_agent/view.rs:1878-1897 that
  browse() returns early when entries is empty without restoring browse.draft on Down; (c) handling (!older,
  Some(browse)) on empty entries in browse() follows directly with no design choice, no spec rule change, and no
  overturned deliberate code choice. Not covered by plans/queue/prompt-history-drafts.md.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs, update DirectAgentView::browse() so pressing
  Down (older == false) while self.history is Some(browse) still ends the history walk, restores browse.draft, closes
  any slash menu, and notifies even when history_entries() is empty. Add a regression test covering a queued prompt
  during a fresh start, Up from a draft, failed setup, same-pane restart with no transcript prompts, and Down restoring
  the draft. Size gate: block and bring back to the user if total diff exceeds about 100 lines (code, tests, and docs,
  excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment). If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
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

Reviewed all 14 planned PRs against `main` and dependencies `queued-prompt-delivery` and `prompt-history-drafts`. Found
two genuine unresolved product decisions explicitly left open by `outcomes.md` (PR 02: drop vs pause queued prompts
behind an unconfirmed prompt on reconnect; PR 13: keep removable chips visible beside the closed status line vs
landed-path notice when an upload completes after closure), plus four concrete reuse/simplification improvements:
unifying PR 03's async composer paste onto `DirectAgentView::paste` (close call vs self-contained `TextInputState`
task), sharing `drafts::PromptDraft` and `queued-prompt-delivery` PR 04's independent refusal row across PR 06 and PR
08, using an in-flow `Attachments::strip` variant in PR 12 instead of a height-measurement loop, and removing the
redundant `Transcript::seen_asks` map in PR 07. PRs 04, 10, and 11 are minimal as drafted.

PR 01: Extend `direct_agent/view.rs` (`set_inert`, `render`) and `direct_agent/links.rs` (`clear_inert` + closing any
open disclosure in `render` via existing `window.defer`/`layers::close` without threading `Window` through `set_inert`),
mirroring `terminal/attached.rs:735-755, 2225-2242`. PR 02: Update `CONTRACT/direct-agents.md` (`R-ATSYP`),
`direct_agent/CONTRACT.md` (`R-A70GF`), `direct_agent/INTERNALS.md` (`R-89Q4W`), and `direct_agent/view.rs`
(`settle_stale`, `can_send`, `flush`) per Decision 1 (leaving post-`/clear` queues intact when `sending.before_clear`).
PR 03: Update `components/text_input.rs` (`on_paste`, `TextInputState` `PasteTarget` + `insert_pasted_text` over Kit's
`replace()`) and `direct_agent/view.rs` (`start_paste` unifying ordinary paste and `paste_via_file_upload` onto
`self.paste` + `read_from_clipboard_payload_async`, mirroring `terminal/attached.rs:1592-1637`). PR 04: Add
`.role(Role::Label).aria_label(...)` on `TURN_HEADER_ID` and `.role(Role::Status).aria_label(...)` on `ENDED_ID` and
`CONNECTING_ID` in `direct_agent/view.rs`, matching `host_text.rs`, `terminal/chrome.rs`, and `session_pane/header.rs`.
PR 05: Gate `DirectAgentView::composer_state()` on `!inert && closed().is_none()`, require
`focus_handle(cx).is_focused(window)` in `TextInputState::is_composing` (matching `AttachedTerminal::is_composing`) and
align `focus/CONTRACT.md` `R-VDCN9`; handle `actions::CopyTerminalSelection` on `DirectAgentView` (Mac, `!inert`) and
reuse gated `composer_state()` for `editor_selection`; make `TextInput::on_escape_when_empty` return `bool` (matching
`on_vertical_if`), returning `false` only on idle Escape while still returning `true` for stale retractions and held
repeats from `queued-prompt-delivery`. PR 06: Cap `ask_bar` digit badges at `index < 9` (`view.rs:2957-2963`); reuse
`drafts::PromptDraft` (`drafts.rs:378`) on `Queued`, `Sending`, `restore`, `Unsent::Named`/`Dropped` and return
`Option<(&str, &[String])>` from `Transcript::last_prompt()` (`transcript.rs:641`) for attachments-only settlement;
reuse `queued-prompt-delivery` PR 04's independent `self.refusal` row for all `self.refusal` values. PR 07: Clear
`paste`, `clock`, `spinner` in `DirectAgentView::retire`; remove redundant `Transcript::seen_asks` (pop resolved
requests directly from `self.asks`) and prune `Transcript::thoughts` in `trim()` to keys still in `self.items` plus
current turn; use `split_inclusive('\n')` in `changed_region` for `diff_counts`/`body_lines`; pass each clicked drawer
row's open state from `Row::drawer` into `Transcript::toggle`. PR 08: Replace `first_line` (`view.rs:3655`) with one
escaped first-nonblank / attachment-summary preview helper over PR 06's `PromptDraft` (and `held`'s `QueuedPrompt`)
across `drop_unsendable`, `settle_stale` (`uncertain_before_clear`, `Unsent::Named`), and `sending…`/`queued`/`held`
rows. PR 09: Clear `self.unsent = None` when `Unsent::Restored` on `/clear` (`run_slash`), Ctrl+C clear (`interrupt`),
and edits/chip-removals (`composer_changed`, `remove_chip`) that empty text and chips. PR 10: Switch
`DirectAgentView::seen_end` and `appended` (`view.rs:667, 1151-1180, 3564-3582`) to signed `isize`, clamping only
`(appended - self.seen_end).max(0).cast_unsigned()`. PR 11: Reword `CONTRACT/session-status-row.md` (`R-SEM24`,
`R-X68AF`), `session_list/row_marks.rs:226`, `session_pane/details.rs:507`, `permission.rs` doc comments, and unit tests
from "applied"/"Set" to "requested"/"Requested". PR 12: Add an in-flow variant of `Attachments::strip`
(`terminal/attachments.rs:291-329, 902`) reusing `STRIP_ID`/`Role::Status`/`HostSentence` without
`.absolute().right_0().bottom_0()` and render it as a `flex_none()` child between the transcript container and
`prompt_area` in `direct_agent/view.rs:4020-4021`. PR 13: Update `direct_agent/INTERNALS.md` (`R-1S9PD`) and
`direct_agent/view.rs` (and `terminal/attachments.rs` if Option B) per Decision 2. PR 14: Move
`entries.len().checked_sub(1)` into the `older == true` branches of `DirectAgentView::browse` (`view.rs:1878-1903`) so
empty-history Down reuses the existing `None =>` draft-restoration path (coordinating with `prompt-history-drafts` PR
03/04).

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
`cargo xtask records path plan/direct-agent-surface-and-composer` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/direct-agent-surface-and-composer/*` PRs exist on GitHub, read the entire log, all open
`plan/direct-agent-surface-and-composer/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against
GitHub (GitHub is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`,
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
  on `main@origin` (or on this plan's own open `plan/direct-agent-surface-and-composer/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/direct-agent-surface-and-composer/<nn>-<short-name>` (for example
  `plan/direct-agent-surface-and-composer/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/direct-agent-surface-and-composer/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/direct-agent-surface-and-composer executor -m 'push <bookmark>'`), then
  push the bookmark, and log the pushed commit ID in `plan/direct-agent-surface-and-composer`'s `log.md`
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

- **Status file:** `farhelm-plan-direct-agent-surface-and-composer-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/direct-agent-surface-and-composer` record directory.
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

Log major design and implementation decisions in `plan/direct-agent-surface-and-composer`'s `log.md` as they happen with
a scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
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

This goal is done when the linear stack of open draft `plan/direct-agent-surface-and-composer/*` PRs (open, not ready,
not merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/attachments.md CONTRACT/direct-agents.md CONTRACT/global.md CONTRACT/keyboard-focus.md CONTRACT/session-status-row.md CONTRACT/session-view.md CONTRACT/terminal-links.md crates/farhelm-proto/src/direct_agent.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/acp.rs crates/gui/farhelm-gui/src/components/text_input.rs crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md crates/gui/farhelm-gui/src/direct_agent/links.rs crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/focus/CONTRACT.md crates/gui/farhelm-gui/src/layers/CONTRACT.md crates/gui/farhelm-gui/src/main_view.rs crates/gui/farhelm-gui/src/permission.rs crates/gui/farhelm-gui/src/session_list/row_marks.rs crates/gui/farhelm-gui/src/session_pane.rs crates/gui/farhelm-gui/src/session_pane/details.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal/attachments.rs crates/gui/farhelm-gui/src/terminal/set/tests.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part attachments
python3 -B scripts/spec-for --part session-view
python3 -B scripts/spec-for --part keyboard-focus
```

### Must honor

- R-STXSN (INTERNALS.md): product parts govern observable behavior; keep code and module rules aligned with approved
  product wording.
- R-4DGJ9 (INTERNALS.md): reconcile code, comments, and tests citing R-SEM24 and R-X68AF when those confirmed decisions
  change.
- R-48XTJ (INTERNALS.md): keep per-harness decisions in exhaustive dispatch, never comparing harnesses in shared code.
- R-SDPP7 (INTERNALS.md): prevent unbounded accumulation over time in long-lived direct-agent transcripts (seen_asks,
  thoughts).
- R-KJ5VF (CONTRACT/global.md): keep direct-agent inert veil, clipboard paste, IME gating, and macOS Copy consistent
  with terminals.
- R-0GZCQ (CONTRACT/global.md): surface every refusal, dropped/uncertain prompt warning, /clear discard notice, and
  post-closure upload outcome visibly.
- R-BN9KY (CONTRACT/global.md): escape untrusted host and agent text in accessibility labels and prompt/attachment
  preview warnings.
- R-B9WN9 (CONTRACT/global.md): keep the prompt editor strictly local to directly integrated agent surfaces.
- R-C3KTG (crates/INTERNALS.md): GUI crates must not depend on the helm crate directly or transitively.
- R-07KG1 (crates/INTERNALS.md): GUI learns about the helm only over the UI channel, terminal streams, or plain HTTP.
- R-WKWRY (crates/INTERNALS.md): keep cargo clippy --all-targets -- -D warnings green.
- R-5MTN3 (crates/farhelm-proto/CONTRACT.md): reuse shared wire types in farhelm-proto with no hand-written mirrors.
- R-MG4R6 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): keep direct-agent stream events and phases
  protocol-neutral.
- R-119V8 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): keep /clear mapped to the fieldless new_conversation
  input.
- R-6A50T (crates/farhelm-proto/src/direct_agent/CONTRACT.md): settle reconnect prompts against snapshot transcript and
  held prompts without wire changes.
- R-77XBE (crates/farhelm-proto/src/direct_agent/CONTRACT.md): escape untrusted free text in the renderer rather than at
  wire decode.
- R-7KWMV (crates/farhelm-proto/src/direct_agent/CONTRACT.md): keep composer enforcement of the 60 KiB encoded prompt
  bound and surface refusals.
- R-MQ6EB (crates/farhelm-proto/src/direct_agent/CONTRACT.md): send prompt attachments only as bounded absolute host
  paths, never file contents.
- R-650Q4 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): respect supervisor write-ahead delivery and
  unconfirmed-input semantics.
- R-2G0T3 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): honor permission request bounds and clean up
  resolved permission tracking.
- R-A6JEC (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): align launch descriptions with supervisor protocol
  setup behavior.
- R-3CZP5 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): keep Guarded refusal distinct from model/effort
  fallback warnings.
- R-BWGME (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): keep host /clear discard notices visible and handle
  clear state cleanly.
- R-ZE9PQ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): stay consistent with supervisor phase transitions,
  fallback warnings, and snapshot-replacement detaches.
- R-HCKBW (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): keep viewer input refusals non-fatal and surface
  them visibly.
- R-S4ME6 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): honor supervisor mid-turn and held-prompt ordering
  semantics.
- R-05KGH (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): handle supervisor viewer-channel replacement on
  snapshot resets cleanly.
- R-BQ832 (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): preserve same-pane Restart transcript and history
  behavior.
- R-AR0S4 (crates/farhelm-supervisor/src/service/CONTRACT.md): keep attachment uploads targeting the session attachments
  directory.
- R-61HN9 (crates/farhelm-supervisor/src/service/CONTRACT.md): keep attachment transfers streaming without adding a v1
  size cap.
- R-4WW0S (CONTRACT/session-status-row.md): stop spinner timers when retiring a direct-agent view.
- R-G77EW (CONTRACT/terminal-core.md): preserve raw TUI as the primary surface for terminal sessions.
- R-E29QB (CONTRACT/terminal-core.md): never add a composer to terminal sessions or shell tabs.
- R-869QJ (CONTRACT/terminal-core.md): keep Shift+Enter inserting a newline in the direct-agent prompt editor outside
  active IME composition.
- R-WQ1JJ (CONTRACT/terminal-core.md): keep text-size shortcuts working regardless of focus while a direct-agent surface
  is open.
- R-QHKAV (CONTRACT/terminal-core.md): keep quick-switcher and template-list chords working without leaking to programs.
- R-TK73X (CONTRACT/sessions-restart.md): preserve carried and replayed transcript semantics across Restart.
- R-Q543M (crates/farhelm-proto/src/launch/CONTRACT.md): read stored SessionLaunch directly for launch hovers without
  re-deriving.
- R-CWSC0 (crates/farhelm-proto/src/launch/CONTRACT.md): keep directly integrated agent launches free of CLI resume
  flags.
- R-GTBE3 (crates/farhelm-helm-client/CONTRACT.md): keep direct-agent streams separate from the UI channel.
- R-EKDXV (crates/farhelm-helm-client/CONTRACT.md): keep file uploads on plain HTTP with visible failure outcomes.
- R-NBRS5 (crates/farhelm-helm-client/CONTRACT.md): keep file transfers off the UI channel command path.
- R-FCWQN (crates/farhelm-helm-client/CONTRACT.md): preserve the direct-agent stream reconnect ladder.
- R-NVPBC (crates/farhelm-helm-client/CONTRACT.md): preserve detach-code reattach and stop policy on direct-agent
  streams.
- R-K1MAG (CONTRACT/terminal-tabs.md): keep the main tab displaying the direct-agent surface beside plain shell tabs.
- R-M0DN7 (CONTRACT/terminal-tabs.md): keep new-tab and close-tab chords suppressed only while the focused surface has
  marked IME text.
- R-WHJ9X (CONTRACT/session-view.md): Keep an unreachable direct-agent surface dimmed and wholly inert under the
  unavailable card.
- R-HD5JQ (CONTRACT/session-view.md): Keep steady-state transcript height unchanged; reserve upload-strip clearance only
  while a strip shows.
- R-CZFGC (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Match AttachedTerminal's inert veil behavior (no focus,
  input, or notices while inert).
- R-40VYY (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Track no handle or Tab stops while inert; forward
  focus on closed surfaces to the transcript scroll stop.
- R-NFHM0 (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Clear hover and close link disclosures on
  set_inert(true).
- R-99F5K (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Omit remote loopback tunnel hover and tunnel notice
  while the surface is inert.
- R-8GH0R (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Keep the per-step focus invariant intact across inert, closed,
  and composer transitions.
- R-D2GV0 (crates/gui/farhelm-gui/src/layers/INTERNALS.md): Keep every open popover anchored to a drawn element and
  close disclosures when inert.
- R-ZT4FW (CONTRACT/attachments.md): Classify composer paste by flavor: file references first, then images, then plain
  text.
- R-PGWZB (CONTRACT/attachments.md): Upload pasted/dropped files and images as removable attachment chips and preserve
  them on prompt restore.
- R-DMFXM (CONTRACT/attachments.md): Insert pasted plain text into the prompt editor only when file/image interception
  declines it.
- R-6KW0W (CONTRACT/attachments.md): Keep file and image paste interception unconditional on both Wayland and macOS.
- R-EDBS2 (CONTRACT/attachments.md): Never hide upload failures or let an attachment disappear silently.
- R-4YZ96 (CONTRACT/terminal-links.md): Keep clipboard paste asynchronous and non-blocking in the composer.
- R-5W6NH (CONTRACT/terminal-links.md): Drop late async plain-text paste if the user edited, moved the cursor, left the
  field, or pasted again.
- R-4K6V3 (crates/gui/INTERNALS.md): Never detach async paste tasks in GUI feature/component code.
- R-6HJWY (crates/gui/farhelm-gui/src/store/CONTRACT.md): Store async task handles on their owner and drop paste on
  DirectAgentView::retire.
- R-R6TZG (CONTRACT/keyboard-focus.md): Expose direct-agent startup header, connecting state, and closed status line to
  assistive technology without 1-second live-region spam.
- R-0STE1 (CONTRACT/direct-agents.md): Keep startup, ready, failed-setup, lost-connection, and ended header states
  accurate.
- R-0HQSX (CONTRACT/direct-agents.md): Keep the transcript viewable with a calm status line replacing the prompt editor
  after exit, failed setup, or lost connection.
- R-TVR0D (CONTRACT/direct-agents.md): Escape every host/agent string in transcript rows, diff lines, notes, menus, and
  accessible labels.
- R-07RYQ (CONTRACT/security.md): Escape and direction-isolate all host-supplied text shown outside a raw terminal.
- R-BHA03 (crates/gui/farhelm-gui/src/components/CONTRACT.md): Draw host text only through the shared escaping element.
- R-N9C6S (crates/gui/farhelm-gui/src/components/CONTRACT.md): Join host text with app words only through HostSentence.
- R-95RYK (crates/gui/farhelm-gui/src/components/CONTRACT.md): Format hover help naming host values through escaped host
  sentences and descriptions.
- R-67S0N (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Route diff rows, attachment/prompt warning previews,
  and accessible labels through escaped host sentences.
- R-SSWX3 (CONTRACT/desktop-chrome-and-ui.md): Ignore active IME composition on session Delete and Rename shortcuts
  without blocking on stale unfocused/hidden composition.
- R-C65ZF (crates/gui/farhelm-gui/INTERNALS.md): Handle actions::CopyTerminalSelection on DirectAgentView so macOS
  Edit > Copy enables when focus is outside the composer.
- R-BKMZE (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Dispatch the shared CopyTerminalSelection action from Mac
  Edit > Copy for transcript selection.
- R-Z6HX9 (CONTRACT/direct-agents.md): Copy what the direct-agent surface shows even after the composer closes.
- R-NZ6AQ (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Build transcript copies from drawn rows through
  tracked clipboard writes without hidden editor selections blocking them.
- R-X7RG1 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Let idle Escape in an empty composer propagate to dismiss
  layers/tooltips when it neither drops a prompt nor interrupts a turn.
- R-MJM9P (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Allow idle Escape with no layer open to put focus help away.
- R-DBDAA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep Escape drop/interrupt and Ctrl+C
  draft-clear/interrupt rules intact.
- R-REG31 (CONTRACT/keyboard-focus.md): Preserve the half-second post-close Escape guard.
- R-B6QNX (crates/gui/farhelm-gui/src/focus/INTERNALS.md): Keep the interceptor's 500 ms post-close Escape swallow
  behavior intact.
- R-N40W8 (CONTRACT/direct-agents.md): Show exact untruncated diffs (including whitespace/line-ending edits) in the ask
  bar and omit unusable shortcut hints past option 9.
- R-K1HWE (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep ask-bar key hints consistent with the 1..=9
  capture-phase answer keys.
- R-0GZCQ (CONTRACT/global.md): Never let stale unsent-prompt notes hide prompt-length, closed, disconnected, or
  not-ready refusals.
- R-F20D9 (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Keep discard counts distinct from delivery/upload
  warnings and never obscured by the upload error strip.
- R-51AQN (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep /model and /effort not-ready guidance visible
  beside dropped-prompt notes and close the slash menu when leaving an empty history walk.
- R-SDPP7 (INTERNALS.md): Eliminate unbounded state accumulation over long attachments (seen_asks and thoughts).
- R-9AFFA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep transcript state bounded on trim and resolution.
- R-P2FZ3 (CONTRACT/direct-agents.md): Preserve user fold changes when toggling drawers, including reused tool-call IDs.
- R-W4Y0S (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep user drawer fold overrides accurate across reused
  tool IDs and snapshot rebuilds.
- R-S3PJN (crates/gui/farhelm-gui/src/components/CONTRACT.md): Release ticker clock handles in DirectAgentView::retire.
- R-YHQG8 (crates/gui/farhelm-gui/src/components/CONTRACT.md): Release animation spinner handles in
  DirectAgentView::retire.
- R-QHC43 (CONTRACT/direct-agents.md): Keep /clear uncertain-send labels non-blank and keep host discard counts
  unobstructed at the bottom of long transcripts.
- R-Q76YA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep unread-line accounting signed across shorter
  snapshots and preserve fold_rows and scroll following across toggles and upload-strip layout changes.
- R-DQXPF (CONTRACT/desktop-chrome-and-ui.md): Keep reworded launch-settings hover text accurate on agent and permission
  marks.
- R-01W00 (CONTRACT/desktop-chrome-and-ui.md): Keep reworded mark hover text and accessible descriptions identical.
- R-VVCRW (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Keep agent-mark and permission-shield paragraph hover help
  uncluttered and accurate.
- R-GXK7M (CONTRACT/harness-antigravity.md): Keep Antigravity (ACP) launch-choice protocol semantics consistent with
  hover wording.
- R-F8PMQ (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep draft text and chips preserved across remounts
  and always restore browse.draft on Down even when prompt history is empty.
- R-STXSN (INTERNALS.md): Reconcile product parts and module specs together when observable behavior changes rather than
  silently resolving conflicts.
- R-48XTJ (INTERNALS.md): Keep per-harness and per-provider dispatch exhaustive in the named maps with no ad-hoc harness
  branches in shared code.
- R-SDPP7 (INTERNALS.md): Prevent unbounded memory accumulation over long-lived attachments (prune seen_asks and bound
  thoughts in Transcript).
- R-7NVTN (INTERNALS.md): Add no start-up sweeps or inter-process locking for leftovers or late uploads.
- R-QDBET (INTERNALS.md): Keep all changes in Rust/tokio within the workspace.
- R-5HAG9 (INTERNALS.md): Keep the GPUI desktop app free of non-Rust runtime code.
- R-0GZCQ (CONTRACT/global.md): Surface every failed operation clearly (never hide composer refusals behind self.unsent,
  cover host discard warnings under the upload strip, or drop completed uploads silently).
- R-BN9KY (CONTRACT/global.md): Treat remote supervisor and agent-controlled text as untrusted and keep presentation
  escaping intact in diffs, unsent-prompt previews, hovers, and upload notices.
- R-B9WN9 (CONTRACT/global.md): Keep direct-agent surface and shared TextInput improvements from displacing raw PTY
  terminal mode.
- R-KJ5VF (CONTRACT/global.md): Keep equivalent controls behaving identically (macOS Edit > Copy vs Cmd+C, ask-bar
  buttons vs 1..=9 keys, row-mark vs details-bar launch hovers).
- R-HDDB6 (CONTRACT/file-links.md): Cancel file-link hover checks when the direct-agent surface goes inert.
- R-M5XPE (CONTRACT/file-links.md): Close open file-link disclosures when going inert so no disclosure floats above the
  inert veil or unavailable card.
- R-F53V8 (CONTRACT/file-links.md): Preserve live silent file-link checks and disclosures on non-inert direct-agent
  surfaces.
- R-XH6XQ (CONTRACT/file-links.md): Preserve explicit click authorization on live disclosed file links while inert
  surfaces reject interaction.
- R-KBW56 (CONTRACT/file-links.md): Preserve presentation-unsafe character escaping in file disclosures and
  transfer/upload messages.
- R-EAST9 (CONTRACT/open-url-and-tunnels.md): Close remote loopback disclosures when inert while preserving live
  Cmd-click tunnel offers on macOS.
- R-6D18Q (CONTRACT/open-url-and-tunnels.md): Keep tunneled loopback opens routed through the embedded helm's native
  opener.
- R-8XZ82 (CONTRACT/notifications-alerts.md): Keep inert direct-agent surfaces and reconnect recovery from sending
  unintended agent input that would spuriously count as user attention.
- R-4DZA6 (crates/farhelm-helm/src/sessions/CONTRACT.md): Preserve direct-agent stream relay framing and bounds
  unchanged.
- R-G31KT (crates/farhelm-helm/src/sessions/CONTRACT.md): Handle fresh reconnect snapshots cleanly in the GUI without
  out-of-order prompt flushes or unread-count clamping.
- R-X79PX (crates/farhelm-helm/src/session_list/CONTRACT.md): Preserve helm blocked-mark clearing semantics without
  sending unintended SendPrompt frames on reconnect.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-SEM24` in `CONTRACT/session-status-row.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-SEM24: Abbreviated directory and command values are never the only place shown: the hover card has the
  >   directory, the agent mark the full invocation (for a directly integrated agent, with the model, effort and mode
  >   Farhelm applied at launch).
  >
  > Detail: The working directory and launch command are abbreviated only where shown: the directory appears in full in
  > the row's hover summary card and the full invocation on its agent mark. For a directly integrated agent the full
  > invocation includes the model, effort and mode Farhelm applied at launch (R-X68AF).

- **Approved / planned new text:**

  > Summary:
  >
  > - R-SEM24: Abbreviated directory and command values are never the only place shown: the hover card has the
  >   directory, the agent mark the full invocation (for a directly integrated agent, with the model, effort and mode
  >   Farhelm requested at launch).
  >
  > Detail: The working directory and launch command are abbreviated only where shown: the directory appears in full in
  > the row's hover summary card and the full invocation on its agent mark. For a directly integrated agent the full
  > invocation includes the model, effort and mode Farhelm requested at launch (R-X68AF).

#### 2. `R-X68AF` in `CONTRACT/session-status-row.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-X68AF: A guarded hover names the mode and its meaning, shows the stored command under Launched with, and lists
  >   what can loosen it (list in detail); a directly integrated agent's permission hovers and details-bar command also
  >   name the model, effort and mode Farhelm applied at launch.
  >
  > Detail: Every guarded hover names the agent's mode and its meaning, shows the actual stored command under **Launched
  > with**, and explains that allow rules, hooks, plugins, always-allow answers, sandbox settings and in-session
  > switches can loosen it, and that agents may change behavior between versions. A directly integrated agent's stored
  > command is the bare protocol command (`agy acp`), so every permission hover of its launch, whatever the mode, and
  > the session details bar's command field also name the model, effort and mode that Farhelm applied through the
  > agent's protocol at launch. A later `/model` or `/effort` choice never shows in those hovers or that field; the live
  > model and effort are in the session's status line under the prompt editor (R-QHC43).

- **Approved / planned new text:**

  > Summary:
  >
  > - R-X68AF: A guarded hover names the mode and its meaning, shows the stored command under Launched with, and lists
  >   what can loosen it (list in detail); a directly integrated agent's permission hovers and details-bar command also
  >   name the model, effort and mode Farhelm requested at launch.
  >
  > Detail: Every guarded hover names the agent's mode and its meaning, shows the actual stored command under **Launched
  > with**, and explains that allow rules, hooks, plugins, always-allow answers, sandbox settings and in-session
  > switches can loosen it, and that agents may change behavior between versions. A directly integrated agent's stored
  > command is the bare protocol command (`agy acp`), so every permission hover of its launch, whatever the mode, and
  > the session details bar's command field also name the model, effort and mode that Farhelm requested through the
  > agent's protocol at launch. An unavailable model or effort falls back to the agent's own with a warning, and a later
  > `/model` or `/effort` choice never shows in those hovers or that field; the live model and effort are in the
  > session's status line under the prompt editor (R-QHC43).

#### 3. `R-DKAHM` in `CONTRACT/terminal-tabs.md`

- **Approval status:** Meaning-preserving detail clarification of a root product part (covered by PR 05 triage
  decision).
- **Current text:**

  > Detail: The IME case is marked text in the focused terminal or the direct-agent prompt editor.

- **Approved / planned new text:**

  > Detail: The IME case is marked text in the focused terminal or the focused direct-agent prompt editor.

#### 4. `R-A70GF` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec; builds on
  `acp-supervisor-prompt-queue.md`'s single-queue `R-A70GF`).
- **Current text:**

  > (After `acp-supervisor-prompt-queue.md` lands) Lightweight non-gating in-flight `SendPrompt` settlement hands an
  > unconfirmed prompt back in an empty editor or names it in a note beside a draft.

- **Approved / planned new text:**

  > Ensure `R-A70GF` records that handing an unconfirmed in-flight prompt back into an empty editor preserves its
  > attachment chips and treats existing chips as a non-empty draft (PR 05).

#### 5. `R-VDCN9` in `crates/gui/farhelm-gui/src/focus/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: Session Delete and Rename check the shown surface's marked text (a terminal's, or a directly integrated
  > agent's prompt editor's) before acting.
  >
  > Detail: Beyond R-SSWX3 (the session shortcuts ignore composition): GPUI's key events do not say whether an input
  > method is composing, so the session Delete and Rename handlers ask the shown surface whether it is composing, and do
  > not act while it is: a terminal when it holds focus and has marked text, a directly integrated agent's surface when
  > its prompt editor has marked text. The editor's marked text is read with the window and app taken mutably, which the
  > handlers have.

- **Approved / planned new text:**

  > Summary: Session Delete and Rename check whether the shown surface holds focus with marked text (a terminal, or a
  > directly integrated agent's drawn prompt editor) before acting.
  >
  > Detail: Beyond R-SSWX3 (the session shortcuts ignore composition): GPUI's key events do not say whether an input
  > method is composing, so the session Delete and Rename handlers ask the shown surface whether it is composing, and do
  > not act while it is: a terminal when it holds focus and has marked text, or a directly integrated agent's surface
  > when its prompt editor is drawn, holds focus, and has marked text. The editor's marked text is read with the window
  > and app taken mutably, which the handlers have.

#### 6. `R-1S9PD` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision and 2026-12-13 planning submission (`keep-chips-visible`,
  module/internal spec).
- **Current text:**

  > A direct agent's draft has 32 attachment slots. Chips and outstanding uploads each occupy one. Refuse an entire
  > offer that does not fit before uploading any of it and show how many were refused and the limit. A refusal stays
  > visible alongside an unsent-prompt note, even while uploads finish or the transcript is scrolled up. A successful
  > upload becomes a removable chip. Submitting sends only finished chips' raw host paths in `SendPrompt.attachments`,
  > never typed text, leaves outstanding uploads for the next draft and refuses an over-full draft intact by count. A
  > starting agent takes files, a closed one refuses them before upload in the closed line's words, and carried notices
  > come through the set (slot lifetime, note lifetime and paste handling in detail).

- **Approved / planned new text:**

  > Summary: A direct agent's draft has 32 attachment slots. Chips and outstanding uploads each occupy one. Refuse an
  > entire offer that does not fit before uploading any of it and show how many were refused and the limit. A refusal
  > stays visible alongside an unsent-prompt note, even while uploads finish or the transcript is scrolled up. A
  > successful upload becomes a removable chip. Submitting sends only finished chips' raw host paths in
  > `SendPrompt.attachments`, never typed text, leaves outstanding uploads for the next draft and refuses an over-full
  > draft intact by count. A starting agent takes files, a closed one refuses new offers before upload in the closed
  > line's words while keeping removable attachment chips (existing draft chips and already-admitted uploads completing
  > after closure) visible and removable beside the closed status line when the surface is not inert, and carried
  > notices come through the set (slot lifetime, note lifetime and paste handling in detail).
  >
  > Detail: Update to match the summary, noting that removing a chip on a closed surface persists to the kept draft
  > (`R-F8PMQ`) and that chips are hidden while the surface is inert (`R-WHJ9X`, `R-CZFGC`, `R-40VYY`).

#### 7. `R-40VYY` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

- **Approval status:** Module/internal spec co-change for PR 13 (`keep-chips-visible`, no separate maintainer rule
  approval required).
- **Current text:**

  > (Detail) An ended, failed or lost one draws a status line in the editor's place, so focus goes to the transcript's
  > scroll stop instead, the one stop it still draws: the scroll keys then read the transcript at once, rather than
  > focus resting on an editor it does not draw (R-8GH0R).

- **Approved / planned new text:**

  > (Detail) An ended, failed or lost one draws a status line in the editor's place, so home focus goes to the
  > transcript's scroll stop instead (so scroll keys read the transcript at once rather than focus resting on an editor
  > it does not draw, R-8GH0R). Any kept or newly landed removable attachment chip buttons remain Tab-reachable beside
  > the closed status line while the surface is not inert (never while inert), and removing a focused chip recovers
  > focus cleanly (`R-8GH0R`, `R-S0XCJ`).

### Planning spec-compliance findings carried into execution

- PR 05 (trailing-direct-agent-ime-and-escape-focus-bugs.md): clarify CONTRACT/terminal-tabs.md R-DKAHM detail from 'the
  focused terminal or the direct-agent prompt editor' to 'the focused terminal or the focused direct-agent prompt
  editor' alongside focus/CONTRACT.md R-VDCN9, and add a regression test proving stale IME composition in an
  unfocused/closed editor does not block tab chords.
- PR 11 (trailing-launch-settings-description.md): add explicit spec edits to CONTRACT/session-status-row.md (R-SEM24,
  R-X68AF) and a spec-lore/HISTORY.md entry once the maintainer approves their wording, update ProtocolSettings doc
  comments in crates/gui/farhelm-gui/src/permission.rs so they say requested rather than applied (R-4DGJ9), and keep
  enforced_by test names on R-SEM24 and R-X68AF in sync.
- Update crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md (R-A70GF) in PR 02 and PR 06 to record how locally queued
  follow-up prompts behave after an unconfirmed non-/clear send on reconnect (matching the maintainer's R-ATSYP choice)
  and that restoring an unconfirmed prompt preserves attachment chips and treats existing chips as a non-empty draft.
- Update crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (R-89Q4W) in PR 02 to align the local prompt queue
  gate/settlement with the maintainer's R-ATSYP decision so later prompts never flush ahead of an unconfirmed
  predecessor.
- Update crates/gui/farhelm-gui/src/focus/CONTRACT.md (R-VDCN9) summary and detail in PR 05 so session Delete and Rename
  treat a direct-agent prompt editor as composing only when it is drawn, holds focus, and has marked text (also fixing
  the existing summary/detail mismatch for terminals), and update its consumers and test in session_pane.rs,
  text_input.rs, direct_agent/view.rs, and terminal/set/tests.rs together.
- Update crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (R-1S9PD) in PR 13 to specify post-closure completion of
  already-admitted uploads matching the maintainer's R-FSQB0 choice (and update R-40VYY if removable chips remain drawn
  beside the closed status line).
- Update website/src/content/docs/docs/using/work-in-a-session.mdx (lines 263-267 and 332-333) in PR 02, PR 06, and PR
  13 so user documentation stays accurate to the updated reconnect-queue, chip-restoration, and closed-surface upload
  behaviors.
- Manifest honesty (PR 05): add "direct-agents" to implements in crates/gui/farhelm-gui/src/focus/CONTRACT.md, since
  focus owns DIRECT_AGENT_CONTEXT/direct_agent_bindings in actions.rs and defines direct-agent editor composition rule
  R-VDCN9 (and cites R-N40W8).
- Mapped docs blast radius (PR 02 & PR 13): update website/src/content/docs/docs/using/work-in-a-session.mdx lines
  263-267 (PR 02: reconnect behavior for locally queued follow-ups behind an unconfirmed prompt) and check/update lines
  332-333 (PR 13: completed upload behavior after a direct-agent surface closes).
- Comment scope / stale docstrings (PR 11): update docstrings/comments in crates/gui/farhelm-gui/src/permission.rs
  (lines 27-32, 45-48: "applies" / "protocol-applied") and crates/gui/farhelm-gui/src/session_list/row_marks.rs (lines
  221-223) to match the updated R-SEM24/R-X68AF "requested at launch" wording.
- PR 03 (`share-view-paste-queue` compliance): Because `DirectAgentView::paste` chains `earlier.await`, check a
  paste-generation counter in `TextInputState::PasteTarget` so a second paste drops any stale plain-text insertion per
  `R-5W6NH` (while file/image uploads still serialize per `R-EDBS2`/`R-E2PP7`); emit `TextInputEvent::Changed` in
  `TextInputState::insert_pasted_text` so `keep_draft` (`R-F8PMQ`) and the slash menu (`R-51AQN`) stay synchronized;
  update stale synchronous-clipboard docstrings at `crates/gui/farhelm-gui/src/components/text_input.rs:928-929` and
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2233`.
- PR 13 (`keep-chips-visible` compliance): Update `R-1S9PD` and `R-40VYY` in
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, leave base `CONTRACT/attachments.md` `R-FSQB0` unchanged, gate
  closed-surface `chip_list` rendering on `!self.inert`, update the stale comment at
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2194-2196`, and append dated entries to
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (and `spec-lore/HISTORY.md` in PR 02 for `R-ATSYP`).
- Plan routing record: include `--part session-status-row`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, and
  `crates/gui/farhelm-gui/src/drafts.rs` in the goal file's spec-for routing commands.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — all 14 PRs are GUI-side (crates/gui/farhelm-gui) plus spec/doc edits; no
  helm-supervisor wire messages, framing, hello fields, direct-agent stream types, or stored launch shapes change.
- **R-6D400 (terminal and agent host wire):** no — neither crates/terminal-host nor crates/agent-host, nor
  snapshot/checkpoint wire formats or adoption/replay protocols, is modified; PRs 02 and 10 only change how
  DirectAgentView reacts to an existing reconnect snapshot.
- **R-RDJKN (release site and web):** no — no changes to get.farhelm.io, farhelm.io, updater checks, announcements, or
  feedback endpoints.
- **R-ZM4W8 (persisted state):** no — no SQLite schema, migration, file format, state-directory layout, or stored
  default changes; all touched draft/queue/chip/history/transcript state is in-memory GUI state, and PR 11 only rewords
  UI hover descriptions of existing stored SessionLaunch::Agent selections.
- **R-QMPWJ (running sessions):** no — no protocol, hook, path, or stored launch format changes; sessions started by an
  older build or resumed conversations remain accepted.
- **R-C5698 (installer and updater layout):** no — no changes to packaging/, releasing/, installer, updater, uninstall,
  or Mac bundle layout.
- **Path-independent: older/newer component wire, persisted format, defaults, snapshot fixtures:** no — no wire message,
  protocol version, persisted row/file format, field meaning/default, or snapshot fixture changes.
- **Path-independent: restart survival and running sessions after update:** no — no change to what survives a restart of
  the helm, supervisor, or desktop app, or what a running session needs after an update.
- **Path-independent: installer/updater layout, Mac bundle, release site:** no — no changes to installer/updater layout,
  Mac bundle, or release site.
- **Path-independent: CLI surface and agent terminal environment:** no — no changes to the farhelm CLI surface agents
  are taught or what an agent sees in its terminal.
- **Path-independent: outbound connection, credential flow, trust decision, destructive action:** no — PR 01 tightens
  inert-surface boundary, PR 02 prevents unintended out-of-order prompt dispatch, PR 03 uses the existing async
  attachment paste path, PR 07 fixes diff display in the existing permission bar, and PR 13 surfaces already-admitted
  uploads completing on a closed surface; no new outbound connection, credential flow, trust decision, or destructive
  action is added.
- **Path-independent: per-harness or per-provider branch outside AGENTS.md Code rules:** no — verified against R-48XTJ;
  none of the 14 PRs introduces an ad-hoc per-harness or per-provider branch outside the exhaustive dispatch maps.

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.

## Decisions

### 2026-12-15: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-15 (claim be01d1).
>
> The landing monitor blocked this plan at landing, before merging anything: none of its twelve PRs (#5644 to #5660) has
> merged, and main holds nothing of it. The stack is rebased onto main and pushed, with the landing's fixes in it (see
> the end), and its checks pass there. The whole stack waits for this answer.
>
> ### What is at stake
>
> The finding behind PR #5647 was that pasting a copied file or screenshot into a directly integrated agent's prompt box
> did not attach it: on Wayland the paste saw nothing of another program's clipboard, and on a Mac an image copied with
> a text label pasted the label. The prompt box now reads the clipboard the way the session terminal does, files first,
> then images, then text. On Wayland that read takes a moment (normally a fraction of a second, longer if the other
> program is slow to answer), and your triage asked that text still on its way be dropped if you type, move the cursor,
> leave the box or paste again before it arrives. The pasting rule (R-5W6NH) now says so in its summary line too.
>
> It is not an absolute guarantee: on Wayland, if you paste another program's text and then paste again before the first
> text arrives, the first paste can land and the second is dropped. One text always lands, never both. You would notice
> only if the clipboard changed between the two pastes: you then get the older text. Pressing Ctrl+V twice on the same
> content pastes once, as in every other text field in Farhelm. Relatedly, because plain text is read from the clipboard
> twice (once by the prompt box to rule out files and images, once more by the text-input library that inserts it),
> something copied in that short gap is what lands, even for a single paste; that case does not break the pasting rule
> and needs no decision.
>
> The second read is why: the prompt box hands plain text to the text-input library's own paste, which is what puts one
> line at each cursor when you paste with several cursors, and while the library's read waits a new paste does not
> cancel it. Every other text field in the app behaves the same way, and so did the prompt box before this plan. Both
> spec reviewers at landing flagged that the rule as now worded promises more than the box does; the executor's own
> final reviewers split on it, and the executor's report already asks you about it.
>
> ### The question
>
> Is it acceptable that, on Wayland, of two quick pastes of another program's text only one lands and it may be the
> earlier one?
>
> - Accept it and reword the rule (recommended): the pasting rule's summary and detail say that of two pastes still on
>   their way only one lands, and it may be the earlier one, as for every text field today. No code changes. Cost: the
>   "paste again" part of your triage is not fully met: a second quick paste of another program's text does not reliably
>   replace the first.
> - Change the prompt box so a second paste always wins: either go back to inserting the pasted text in the prompt box's
>   own code, which brings back the bug the plan's final review caught (with several cursors, every cursor got the whole
>   text instead of one line each), or write paste handling the text-input library does not provide, which is enough new
>   work to be a follow-up plan of its own.
>
> ### What the landing already fixed
>
> The rebase merged one spec paragraph by hand: the slash-menu rule that main rewrote since this plan started now also
> carries this plan's paste change. The landing also made the transcript selection rule say what PRs #5644 and #5651
> made true: going inert drops the selection, and on a Mac Copy prefers the prompt box's own selection only while the
> box is drawn and focused.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering blocks"
(the maintainer's standing instruction of 2026-10-28 to make the call unless a question is huge). This one is not huge:
it reverses nothing the maintainer asked for beyond a narrow timing case, loses no data, weakens no security and is
easily changed later. A later change of mind is a follow-up, not a reason to stop the plan.

Decision: accept the current behavior and reword the rule. On Wayland, when the user pastes another program's text and
pastes again before the first text arrives, only one of the two lands, and it may be the earlier one, with the clipboard
as it stood then. That is how every text field already behaves, and how the prompt box behaved before this plan. Do not
change the prompt box's paste for it, and do not bring back inserting the pasted text in the prompt box's own code.

What to do:

- Reword the pasting rule (R-5W6NH in `CONTRACT/terminal-links.md`), summary and detail, so that it no longer promises
  that a second paste always drops the first. The landing's spec reviewers proposed this text, which fits: summary "...
  a text-field paste is dropped if the field is edited, its cursor moved, submitted into read-only or closed state, or
  left first; of two pastes still on their way only one lands, and it may be the earlier (accepted)"; detail "If the
  user pastes again before the text arrives, only one of the two lands, and it may be the earlier one, with the
  clipboard as it stood then: the text input library's own paste, which every text field uses for another program's
  text, keeps whichever read answers first." Keep the summary within its file's size cap, and add a
  `spec-lore/HISTORY.md` entry beside the existing ones for that rule, naming this decision as its source.
- Bring the code comments that describe the gap (`PasteTarget::paste_via_kit`, `composer_paste`) and PR #5647's
  changelog fragment in line with the reworded rule if they cite it differently, and mention in the report that the
  triage criterion's "pasted again" now holds only while the prompt box's own clipboard read is waiting.
- Build on the open PRs as pushed: the landing rebased them onto main and fixed what it found (one spec paragraph merged
  by hand, three blank lines in bookkeeping files, a rewrapped history entry in #5651, and the transcript selection
  rule's summary and detail in #5644 and #5651). Keep those fixes. The landing's checks passed on that rebased stack.
