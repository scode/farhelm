# Fix terminal tab close state, session menus, file copy notices, and stream decode errors

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `terminal-tabs-menus-and-streams`
- Dependencies: none.

## The goal

Execute the 9 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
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

1. PR 01 (`plan/terminal-tabs-menus-and-streams/01-stop-and-suspend-promises`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-stop-and-suspend-promises-closing-absent-tabs.md`
   (`review_feedback_queue/trailing-stop-and-suspend-promises-closing-absent-tabs.md`)
2. PR 02 (`plan/terminal-tabs-menus-and-streams/02-kept-failed-close-tab`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-kept-failed-close-tab-listed-live.md`
   (`review_feedback_queue/trailing-kept-failed-close-tab-listed-live.md`)
3. PR 03 (`plan/terminal-tabs-menus-and-streams/03-pointer-menu-does-not`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-pointer-menu-does-not-follow-row.md`
   (`review_feedback_queue/trailing-pointer-menu-does-not-follow-row.md`)
4. PR 04 (`plan/terminal-tabs-menus-and-streams/04-shift-f10-marked-row`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-shift-f10-marked-row-opens-combined-menu.md`
   (`review_feedback_queue/trailing-shift-f10-marked-row-opens-combined-menu.md`)
5. PR 05 (`plan/terminal-tabs-menus-and-streams/05-marked-menu-metadata-steals`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-marked-menu-metadata-steals-terminal-focus.md`
   (`review_feedback_queue/trailing-marked-menu-metadata-steals-terminal-focus.md`)
6. PR 06 (`plan/terminal-tabs-menus-and-streams/06-copy-download-status-line`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-copy-download-status-line-overwrite.md`
   (`review_feedback_queue/trailing-copy-download-status-line-overwrite.md`)
7. PR 07 (`plan/terminal-tabs-menus-and-streams/07-copy-skipped-claims-newer`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-copy-skipped-claims-newer-copy-that-failed.md`
   (`review_feedback_queue/trailing-copy-skipped-claims-newer-copy-that-failed.md`)
8. PR 08 (`plan/terminal-tabs-menus-and-streams/08-tab-close-reads-live`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tab-close-reads-live-state.md` (`review_feedback_queue/trailing-tab-close-reads-live-state.md`)
9. PR 09 (`plan/terminal-tabs-menus-and-streams/09-grid-decode-error-reconnects`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-grid-decode-error-reconnects-forever.md`
   (`review_feedback_queue/trailing-grid-decode-error-reconnects-forever.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 6 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-stop-and-suspend-promises-closing-absent-tabs.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/environment.rs:402-411,
  stop_target maps (shows_agent_ended = false, _) to StopTarget::Program(program) regardless of
  row.info.tabs.is_empty(). All four text sites then unconditionally mention closing terminal tabs:
  ProviderUi::suspend_question (crates/gui/farhelm-gui/src/environment_ui.rs:887-890), suspend_cancel (:918-921),
  suspend_action (:936-939), and the row menu item description (crates/gui/farhelm-gui/src/session_list/menu.rs:1476).
  Meanwhile stop::guard (crates/gui/farhelm-gui/src/session_list/stop.rs:66-71) accurately sets refuse_if_tabs_open:
  row.info.tabs.is_empty(), so the supervisor refuses if a tab opens meanwhile; only the UI wording overstates. Plain
  Stop already distinguishes the no-tabs case in stop::consequence (stop.rs:124). Relevant rules:
  CONTRACT/destructive-consent.md R-T55JR and R-9BG71, CONTRACT/environments-sandbox-sessions.md R-JNWNQ,
  CONTRACT/environments-containers.md R-BNK7N and R-D683N.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The fix is tiny and brings Stop and suspend into alignment
  with plain Stop and the already-fixed ended-session cases, so the prompt accurately matches what the user sees and
  authorizes.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Split StopTarget::Program (or carry a has_tabs flag) in
  crates/gui/farhelm-gui/src/environment_ui.rs and session_list/environment.rs so a running sandbox or container session
  with no open terminal tabs omits tab wording in the row menu description, hover help, Stop and suspend confirmation
  text, and Cancel help (matching stop::consequence). Update the StopTarget::Program doc comment and add GUI test
  coverage for a running environment session with no tabs. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-kept-failed-close-tab-listed-live.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-supervisor/src/service/core/host_tabs.rs:1098-1107, the
  (Ok(()), Err(survivors)) arm of close_host_tab calls mark_end_failed(&entry.session.host_tabs, &tab.host) with a
  comment claiming "The tab stays, hidden and marked". However, end_launch_host
  (crates/farhelm-supervisor/src/service/core/host_launch.rs:747-776) returns Ok(()) not only on orderly host.shutdown()
  (which updates runtime liveness so finished() is true), but also when Shutdown fails/times out, host.abort() is called
  (crates/farhelm-supervisor/src/hosts/terminal.rs:2421-2427, which cancels the runtime task without updating liveness),
  and end_adopted_process succeeds via verified signal. On that signal-ended path, tab.host.evidence() remains
  HostEvidence::Owned { dead: false, .. }, so HostTab::finished() (host_tabs.rs:199-205) stays false. Because
  listed_host_tabs (host_tabs.rs:289-295) filters only by !tab.finished() and has_open_tabs_for_stop
  (crates/farhelm-supervisor/src/service/core.rs:14311-14312) delegates to listed_host_tabs(..., false), the
  confirmed-dead tab remains listed as live in the tab strip and blocks Stop's refuse_if_tabs_open guard until a
  backed-off retry sweep succeeds (up to 60 s between tries). Unverified premise: how frequently a compound Shutdown
  timeout + signal success + AfterEnd sweep failure happens in practice, and what attaching to the aborted runtime
  displays. Relevant rules: CONTRACT/terminal-tabs.md R-W9PAV,
  crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md R-P4JPM. Does not cleanly match FILTER.md "Rare,
  self-correcting glitches" because the stale listing persists for as long as the sweep keeps failing and changes Stop's
  refusal behavior, and the code comment itself contradicts the behavior.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Making the force-ended path hide the dead tab just like the
  orderly-shutdown path is a small, clean change that matches the code's stated intent and avoids showing a dead tab as
  live.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Record on HostTab when a tab's terminal host has been confirmed ended (including via the
  abort-and-signal path in end_launch_host) so HostTab::finished() returns true on the (Ok(()), Err(survivors)) arm of
  close_host_tab, keeping listed_host_tabs and has_open_tabs_for_stop consistent with the orderly-shutdown path and the
  existing comment. Add focused unit or e2e test coverage for a signal-ended tab whose AfterEnd sweep fails. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-pointer-menu-does-not-follow-row.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/layers.rs:2812, popover_origin matches
  `(Some(_), Placement::AtPoint(at)) => *at`, deliberately ignoring anchor bounds on subsequent frames; the
  Placement::AtPoint docstring (layers.rs:417-422) explicitly documents this: "The point does not follow the anchor: a
  list that scrolls under an open context menu leaves the menu where it opened." Both row context menus
  (crates/gui/farhelm-gui/src/session_list/menu.rs:478) and combined marked context menus
  (crates/gui/farhelm-gui/src/session_list/marking.rs:952) use anchor.at_point(at). Meanwhile CONTRACT/keyboard-focus.md
  R-ZQ9X6 says "when the session list reorders, a focused row or its open menu moves with its session",
  CONTRACT/session-list.md R-0R196 says only that a right press opens the menu at the pointer, and
  crates/gui/farhelm-gui/src/layers/CONTRACT.md R-MRDFC says it is anchored to its row's ⋯ button and placed at the
  press. Order hold blocks reorders while a row menu is open, so the shift occurs when a row above disappears, changes
  height, or the list scrolls. The menu header names its session and commands still act on the opened session's key, so
  nothing targets the wrong session.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Keeping a right-click context menu fixed where the user
  clicked is standard desktop behavior and was chosen deliberately; clarifying the rule avoids repeated findings without
  making context menus jump under the pointer.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Clarify CONTRACT/session-list.md R-0R196 and CONTRACT/keyboard-focus.md R-ZQ9X6 (and
  crates/gui/farhelm-gui/src/layers/CONTRACT.md R-MRDFC if needed) to state that a context menu opened at the pointer
  stays at its opening coordinates while the list shifts, closing if its row disappears, whereas menus opened from the
  row's ⋯ button move with the row. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-shift-f10-marked-row-opens-combined-menu.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/row.rs:568, Shift+F10 calls
  SessionList::open_context_menu(&keyed_key, None, window, cx). In
  crates/gui/farhelm-gui/src/session_list/menu.rs:444-449, open_context_menu checks
  `shown.len() >= 2 && shown.iter().any(|marked| marked == key)` and calls open_marked_context_menu(key, at, window, cx)
  regardless of whether `at` is Some or None. This was deliberate in the implementation: open_marked_context_menu's
  docstring (crates/gui/farhelm-gui/src/session_list/marking.rs:930) explicitly says "(`None` for Shift+F10, beside the
  row's ⋯ button)". However, CONTRACT/session-list.md R-0SXN6 says "Shift+F10 on a focused row or group header, or a
  control inside it, opens its menu beside the row, where ⋯ opens it", R-3VDST names only "a right press on a marked
  row" for opening the combined bulk menu, and menu.rs:16-25 module docs similarly say Shift+F10 opens the same menu as
  its ⋯ button while a right press on a marked row opens the marked menu. Group headers never reach the combined menu.
  The combined menu is clearly labelled ("N marked").
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Having Shift+F10 mirror right-click gives keyboard users
  direct access to the combined context menu on marked rows (while the row's three-dot button still reaches the
  single-row menu), and it matches the code's deliberate intent.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Update CONTRACT/session-list.md R-0SXN6 and R-3VDST (and align the overview comment in
  crates/gui/farhelm-gui/src/session_list/menu.rs:16-25) to state explicitly that Shift+F10 on a marked row with two or
  more marked rows displayed opens the combined marked menu beside the row, matching a right press for keyboard users
  (while the row's ⋯ button continues to open that row's own menu). Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-marked-menu-metadata-steals-terminal-focus.md`

- Outcome: `fix code`.
- Assessment: Partly correct on main (04a8d5a6): one sub-issue is already fixed, and the main bug is confirmed. (1)
  Already fixed: the original report's claim that picking New group… from a right-press marked menu and cancelling sends
  focus to the marked bar's ⋯ button was fixed in commit b2d5ea38b9682c614d82a6b726de0c9c25ebac9b (PR #5143):
  crates/gui/farhelm-gui/src/session_list/marking.rs:1072-1076 now uses ReturnTo::Opener when
  self.marking.menu_lifecycle is true (and commit 182bf603e / PR #5208 further made ReturnTo::Control return to the
  control only if it held focus before opening). (2) Confirmed live bug (covering both the original right-press marked
  menu and the 0707b891 addition for the marked bar's ⋯ menu on macOS): SessionList::apply_metadata
  (marking.rs:1049-1140) calls self.close_marked_menu(window, cx) at line 1057 (which synchronously restores focus to
  where it was before the menu opened per R-DK175, via focus.rs:1864-1868), takes a fresh Mark at line 1058, clears
  marks, and unconditionally calls focus::focus_control(&self.order_focus, &mark, window, cx) at lines 1097 (Move to
  existing group) and 1139 (Pin, Mark read/unread, Mute/Unmute). Its docstring (marking.rs:1045-1046) explains this
  fallback is only "since the toggle the menu returns focus to goes with the bar", which is true only when focus
  actually returned to self.marking.menu_focus (keyboard or Linux click on the bar's ⋯), not after a right-press marked
  menu or a macOS click on the bar's ⋯. CONTRACT/keyboard-focus.md R-DK175 states: "Closing something the user opened
  returns focus to where it was before it opened, on every platform, including those where clicking the button that
  opened it did not move focus to the button. On macOS, closing a session row's menu opened with a click while typing in
  a terminal returns focus to that terminal. Where focus was before it opened and the button that opened it are the same
  control, focus returns there." No open-question exists on R-DK175. Keeping the order_focus fallback only when
  self.marking.menu_focus.is_focused(window) after close_marked_menu directly enforces R-DK175 without overturning the
  existing fallback for a vanishing bar toggle. Basis: Clearly settled under triage.md for the remaining live bug (the
  New group… cancel sub-issue was already fixed in commit b2d5ea38b / PR #5143). (a) CONTRACT/keyboard-focus.md R-DK175
  states with no open-question: "Closing something the user opened returns focus to where it was before it opened, on
  every platform, including those where clicking the button that opened it did not move focus to the button. On macOS,
  closing a session row's menu opened with a click while typing in a terminal returns focus to that terminal. Where
  focus was before it opened and the button that opened it are the same control, focus returns there." (b) Current code
  in crates/gui/farhelm-gui/src/session_list/marking.rs:1057, 1097, 1139 contradicts R-DK175 by unconditionally moving
  focus to self.order_focus after close_marked_menu already restored focus to the terminal or row. (c) Moving focus to
  self.order_focus only when close_marked_menu returned focus to self.marking.menu_focus follows directly with no design
  choice, no spec change, and preserves the existing fallback when the bar toggle actually vanishes.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/session_list/marking.rs (SessionList::apply_metadata), move focus
  to self.order_focus after clear_marks only when closing the marked menu actually left focus on self.marking.menu_focus
  (the bar toggle that disappears with the bar); otherwise leave focus where close_marked_menu restored it per
  CONTRACT/keyboard-focus.md R-DK175. Update apply_metadata's docstring to match. Add regression tests for (a)
  right-clicking a marked row from a focused terminal and choosing a metadata action, and (b) clicking the marked bar's
  ⋯ under the macOS click rule and choosing a metadata action (including Move to an existing group). Size gate: ~100
  lines of diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment); block and
  return to the maintainer if exceeded. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 06: `trailing-copy-download-status-line-overwrite.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/terminal/files/download.rs:170-184, FileLinks
  maintains a single self.status: Option<Status> slot (SENTENCE_ID = "terminal-file-message") shared by all downloads
  (self.downloads map) and the copy task (self.copying). FileLinks::show unconditionally replaces self.status and
  cancels any active fade deadline. Thus: (1) a slow download finishing calls saved() -> show("Saved to …",
  Leaves::Fading), overwriting an earlier copy failure shown via copy_failed() -> show("Copy failed: …",
  Leaves::AtPress), which then fades after 5 s; (2) a copy finishing calls show("Copied to clipboard", Leaves::Fading),
  replacing "Downloading…" and fading after 5 s while the download is still running. Relevant rules:
  CONTRACT/file-links.md R-NY7J3 ("'Copy failed:' with the reason, which stays until the next click") and R-9XT34
  ("success fades after a few seconds; a failure stays until the next click or download there"). Does not cleanly match
  FILTER.md "Rare, self-correcting glitches" because the vanished failure does not self-correct and can be triggered
  during any multi-second download.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Preventing an earlier download's completion from silently
  erasing a copy failure is a small fix that preserves the user's only explanation for why a copy did nothing.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent a completing download or copy success from overwriting an unclicked failure message in
  FileLinks (or separate download and copy status display so neither erases the other's active failure or in-progress
  status), preserving R-NY7J3 and R-9XT34. Add GUI tests covering both orders: copy failure followed by an earlier
  download finishing, and copy success finishing while a download is still running. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-copy-skipped-claims-newer-copy-that-failed.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/terminal/files/copy.rs:214, FileLinks::copy
  calls components::note_clipboard_write(cx) immediately at click time before spawning the async download_bytes read
  (deliberately documented at copy.rs:27-28 and :211-214). When an earlier copy pending in another terminal finishes
  reading, copy.rs:246 compares components::clipboard_writes(cx) != started and displays SKIPPED ("Copy skipped:
  something newer was copied", copy.rs:51) with Leaves::Fading. If the newer copy fails after starting
  (TransferError::TooLarge at :255, host error at :258, or classify() rejecting binary/mismatched image bytes at :265),
  it never writes to the clipboard, making SKIPPED's user-facing text, its docstring (copy.rs:49-50), and
  CONTRACT/file-links.md R-NY7J3 / R-1JGRX ("cancelled by a newer clipboard write") false. The second terminal still
  shows its own "Copy failed:" line. Existing test a_later_clipboard_write_in_the_app_cancels_a_pending_copy
  (crates/gui/farhelm-gui/src/terminal/files/tests.rs) does not test a newer contents copy that fails.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Keeping the simple latest-click-wins rule while making
  the status text and spec truthful is a tiny change and avoids surprising clipboard overwrites from an abandoned older
  copy.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Either (preferred) reword SKIPPED in crates/gui/farhelm-gui/src/terminal/files/copy.rs:51 (e.g.
  "Copy skipped: a newer copy was started" or a wording accurate for both clipboard writes and started file copies),
  update its docstring, clarify CONTRACT/file-links.md R-1JGRX and R-NY7J3 that starting another file-contents copy
  cancels an earlier pending one at the click, and add a test covering a newer contents copy that fails; or defer
  incrementing the clipboard write counter until a copy actually writes to the clipboard. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-tab-close-reads-live-state.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) for both sub-items (2 of 2 still hold). (1) c02/f1: ask_to_close
  (crates/gui/farhelm-gui/src/terminal/set.rs:667-682) reads `skips_questions` live from `session::current_store(cx)` at
  press time (:676-678) instead of receiving the drawn value. Callers at strip × (:1847), AllTabsMenu::close_tab
  (:2881), and TerminalSet::close_shown (:2637; DrawnTab at :858-862 lacks the preference) do not capture it. This
  directly contradicts crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-DT3YT ("Its handlers carry the drawn session key,
  row, skip preference and the parts of the environment's state that determine the command") and
  CONTRACT/destructive-consent.md R-CR7XB ("terminal-tab Close ... Each skipped action runs on the first click through
  the ordinary action path, with consent from the state shown by that render"). (2) c02/f2: TerminalSet::close_shown
  (set.rs:2594-2639) returns false at `if this.inert { return false; }` (:2600-2602) before consulting
  `this.shown_choice` (the ActionFrame at :2603-2604), and DrawnTab does not record whether the strip was drawn inert.
  Because SessionPane::sync sets `set.set_inert(unavailable, cx)` live (session_pane.rs:570) before the frame showing
  the unavailable card reaches the screen, Cmd+W on macOS aimed at a shell tab still on screen returns false from
  close_shown and falls through in MainView::delete_or_close_tab (crates/gui/farhelm-gui/src/main_view.rs:202-208) to
  header Delete (which still asks under CONTRACT/sessions-delete.md R-PAD9D while tabs are open). This contradicts
  crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-TS3VJ, R-2TZ5M, and CONTRACT/terminal-tabs.md R-M0DN7 ("Exception:
  while a card covers the terminal, the Mac's Cmd+W still deletes the session, as on the main terminal"), and even
  contradicts close_shown's own docstring (:2586-2587). Neither rule has an open-question, and both fixes follow
  directly with no design choice or spec change. Basis: Clearly settled under triage.md for both sub-items. (a)
  crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-DT3YT states: "Its handlers carry the drawn session key, row, skip
  preference and the parts of the environment's state that determine the command." CONTRACT/destructive-consent.md
  R-CR7XB states for terminal-tab Close: "Each skipped action runs on the first click through the ordinary action path,
  with consent from the state shown by that render." R-TS3VJ, R-2TZ5M, and CONTRACT/terminal-tabs.md R-M0DN7 state that
  the close chord acts only on the shown frame and falls back to Mac session Delete only while a card covers the
  terminal or the main terminal is shown. None carry an open-question. (b) Current code in
  crates/gui/farhelm-gui/src/terminal/set.rs:676-678 and :2600-2602 directly contradicts these rules. (c) Both fixes
  follow directly with no design choice, no spec change, and overturn no deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/terminal/set.rs: (1) Capture `skips_questions` at draw time in the
  strip × click handler, AllTabsMenu row × handler, and DrawnTab, and pass it into `ask_to_close` instead of reading
  `session::current_store(cx)` at press time (per R-DT3YT and R-CR7XB). (2) Record the strip's drawn `inert` state in
  `shown_choice` (`ActionFrame`) and check `shown_choice` before returning `false` for `this.inert` in
  `TerminalSet::close_shown`, so a Mac Cmd+W aimed at a non-inert shell tab still on screen returns `true` (refused)
  when `this.inert` flips before presentation, falling back to session Delete only when the shown frame was drawn inert
  or showed the main terminal (per R-TS3VJ, R-2TZ5M, and R-M0DN7). Add focused GUI tests for both races. Size gate: ~100
  lines of diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment); block and
  return to the maintainer if exceeded. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 09: `trailing-grid-decode-error-reconnects-forever.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) for both grid (terminal) and direct-agent streams (both findings in the file
  hold). In crates/farhelm-helm-client/src/terminal.rs:824-834, Stream::<C>::serve handles binary frame decode failures
  (`C::decode(&bytes)` returning Err) identically for both Grid and DirectAgent codecs by logging a warning and breaking
  with `Ended::Dropped { attached, skip_wait: false }`. In Stream::run (:650-679), `Ended::Dropped` never notifies the
  GUI of a protocol fault (so AttachedTerminal's R-MGAHC and DirectAgentView's R-48NJ4 fault counters are never
  incremented and the red stream-error band is never reached). Worse, if any frame decoded before the bad one
  (`attached == true` via mark_attached at :826 or :842), :654 (`if attached { self.ladder.reset(); }`) resets the
  reconnect ladder on every failure, causing an infinite 0.5 s reconnect-and-full-replay loop; if the very first frame
  fails (`attached == false`), the ladder climbs six rungs and probes every 30 s forever. This directly contradicts
  CONTRACT/terminal-core.md R-13JEK ("A stream that keeps sending messages the terminal cannot read gets the bounded
  retries, then stops on an error line with a way to retry, without re-probing") and
  crates/farhelm-helm-client/CONTRACT.md R-FCWQN ("Recovery stops instead of climbing the ladder for a non-5xx attach
  refusal (R-MSPRF) and for a stream that keeps sending unreadable messages (R-13JEK)"). Not classified clearly_settled
  because the current handling was deliberate and pinned in
  crates/farhelm-helm-client/src/terminal/tests/parity.rs:108-109 ("An undecodable message is a lost link") and
  terminal.rs:831, and fixing it involves an architectural choice (emitting a StreamEvent::ProtocolFault for GUI fault
  counters vs bounding decode faults inside helm-client's Stream). Does not match FILTER.md "Harm whose route is not
  established in shipped code" because R-13JEK and R-FCWQN explicitly specify how the client must behave on unreadable
  streams from a buggy/skewed peer. Hostile-host DoS is accepted under R-S4PS3.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The spec's own rationale—that reconnecting only replays the
  same broken message—applies even more strongly here because a post-replay decode error causes a tight half-second
  infinite replay loop; surfacing decode errors into the existing six-retry protocol-fault path aligns both streams with
  the contract.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Surface binary wire-decode errors from Stream::<C>::serve in
  crates/farhelm-helm-client/src/terminal.rs as protocol faults (for both Grid and DirectAgent codecs) rather than
  Ended::Dropped, so the reconnect ladder is not reset on `attached` and both AttachedTerminal (R-MGAHC) and
  DirectAgentView (R-48NJ4) count wire-decode faults alongside post-decode faults and stop on the red stream-error band
  after six retries without re-probing (honoring R-13JEK and R-FCWQN). Update parity.rs and add regression tests for
  both pre-attach and post-attach repeated decode errors on terminal and direct-agent streams. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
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

The 9-PR stack structure and dependency on safe-session-replacement.md are sound, and PRs 01, 03, 04, 05, and 08 already
reuse existing mechanisms cleanly. Four concrete scope/duplication tightenings are recommended before finalizing the
plan: (1) PR 06 should lock to single-slot precedence and fade-back-to-in-progress inside FileLinks (download.rs) rather
than adding a separate download/copy status UI; (2) PR 09 should reuse the GUI's existing
chrome::fault_restart/FAULTS_FORGOTTEN_AFTER ladder via a unit StreamEvent::ProtocolFault (stopping Stream::run cleanly,
avoiding a duplicate fault ladder in helm-client, and keeping serde_json peer text out of trusted red-band text); (3) PR
02 should keep host_ended: bool on HostTab rather than generalizing HostTerminal (close_host_tab is the sole caller of
end_launch_host that retains the handle), while adding hint_sessions_changed() and monotonic host_ended preservation on
(Ok(()), Err(survivors)); and (4) PR 07 should lock to the settled reword-SKIPPED + spec clarification approach
(dropping the rejected deferred-counter option), while PR 05 and PR 08 drop leftover 100-line gate wording from
outcomes.md. No unresolved user questions remain.

PR 01: Extend StopTarget in crates/gui/farhelm-gui/src/environment_ui.rs (has_tabs on Program or split variant),
populate in stop_target (session_list/environment.rs), update ProviderUi::suspend_question/suspend_cancel/suspend_action
and row menu description (session_list/menu.rs:1473-1477) plus delete.rs assertion. PR 02: Add host_ended: bool to
HostTab in crates/farhelm-supervisor/src/service/core/host_tabs.rs (do not generalize HostTerminal), OR it monotonically
in mark_end_failed, return true in HostTab::finished(), and call self.hint_sessions_changed() on the (Ok(()),
Err(survivors)) arm of close_host_tab. PR 03: Spec-only clarifications in CONTRACT/session-list.md (R-0R196),
CONTRACT/keyboard-focus.md (R-ZQ9X6), and layers/CONTRACT.md (R-MRDFC) (plus optional menu.rs:6-7 doc note). PR 04:
Spec + doc alignment in CONTRACT/session-list.md (R-0SXN6, R-3VDST Summary & Rules) and session_list/menu.rs:16-25. PR
05: In SessionList::apply_metadata (session_list/marking.rs), guard both focus::focus_control(&self.order_focus, ...)
calls with self.marking.menu_focus.is_focused(window) checked synchronously after close_marked_menu (reusing
focus::return_focus). PR 06: Keep FileLinks's single status slot in
crates/gui/farhelm-gui/src/terminal/files/download.rs (no second status UI); block Leaves::Fading completions from
overwriting an active status.failure, and restore "Downloading…"/"Copying…" on fade expiry (and click dismissal) while
self.downloads is non-empty or self.copying is Some, keeping clear_status unconditional for click refusals. PR 07: Keep
click-time components::note_clipboard_write(cx) in terminal/files/copy.rs, reword copy::SKIPPED and its docstring,
clarify CONTRACT/file-links.md (R-1JGRX, R-NY7J3), and add a failing-newer-copy test in terminal/files/tests.rs. PR 08:
In terminal/set.rs, thread draw-time skips_questions into ask_to_close from strip ×, AllTabsMenu row ×, and DrawnTab;
wrap Option<DrawnTab> with inert: bool in shown_choice (ActionFrame) and consult shown_choice before this.inert in
close_shown. PR 09: Add unit variant StreamEvent::ProtocolFault and internal Ended::ProtocolFault in
crates/farhelm-helm-client/src/terminal.rs (logging %error and exiting Stream::run cleanly to Closed without ladder
reset/reconnect), mirror in fake/terminal.rs::FakeStream::protocol_fault and terminal/tests/parity.rs, and route
StreamEvent::ProtocolFault into AttachedTerminal::fail (generalized to impl Display) and DirectAgentView::fail with
fixed app-owned text so no peer JSON text enters chrome::status_line.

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
`cargo xtask records path plan/terminal-tabs-menus-and-streams` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/terminal-tabs-menus-and-streams/*` PRs exist on GitHub, read the entire log, all open
`plan/terminal-tabs-menus-and-streams/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against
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
  on `main@origin` (or on this plan's own open `plan/terminal-tabs-menus-and-streams/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/terminal-tabs-menus-and-streams/<nn>-<short-name>` (for example
  `plan/terminal-tabs-menus-and-streams/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/terminal-tabs-menus-and-streams/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/terminal-tabs-menus-and-streams executor -m 'push <bookmark>'`), then
  push the bookmark, and log the pushed commit ID in `plan/terminal-tabs-menus-and-streams`'s `log.md`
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

- **Status file:** `farhelm-plan-terminal-tabs-menus-and-streams-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/terminal-tabs-menus-and-streams` record directory.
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

Log major design and implementation decisions in `plan/terminal-tabs-menus-and-streams`'s `log.md` as they happen with a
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

This goal is done when the linear stack of open draft `plan/terminal-tabs-menus-and-streams/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/destructive-consent.md CONTRACT/environments-containers.md CONTRACT/environments-sandbox-sessions.md CONTRACT/file-links.md CONTRACT/keyboard-focus.md CONTRACT/session-list.md CONTRACT/sessions-delete.md CONTRACT/terminal-core.md CONTRACT/terminal-tabs.md crates/farhelm-helm-client/CONTRACT.md crates/farhelm-helm-client/src/terminal.rs crates/farhelm-helm-client/src/terminal/tests/parity.rs crates/farhelm-supervisor/src/hosts/terminal.rs crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/core/host_launch.rs crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md crates/farhelm-supervisor/src/service/core/host_tabs.rs crates/gui/farhelm-gui/src/environment_ui.rs crates/gui/farhelm-gui/src/layers.rs crates/gui/farhelm-gui/src/layers/CONTRACT.md crates/gui/farhelm-gui/src/main_view.rs crates/gui/farhelm-gui/src/prompt/CONTRACT.md crates/gui/farhelm-gui/src/session_list/environment.rs crates/gui/farhelm-gui/src/session_list/marking.rs crates/gui/farhelm-gui/src/session_list/menu.rs crates/gui/farhelm-gui/src/session_list/row.rs crates/gui/farhelm-gui/src/session_list/stop.rs crates/gui/farhelm-gui/src/terminal/files/copy.rs crates/gui/farhelm-gui/src/terminal/files/download.rs crates/gui/farhelm-gui/src/terminal/files/tests.rs crates/gui/farhelm-gui/src/terminal/set.rs
python3 -B scripts/spec-for --part terminal-tabs
python3 -B scripts/spec-for --part session-list
python3 -B scripts/spec-for --part destructive-consent
python3 -B scripts/spec-for --part file-links
python3 -B scripts/spec-for --part terminal-core
python3 -B scripts/spec-for --part keyboard-focus
```

### Must honor

- R-T55JR (CONTRACT/destructive-consent.md): Destructive prompts name the running processes they will stop and omit
  absent terminal tabs.
- R-MSEN9 (CONTRACT/destructive-consent.md): Destructive confirmations and skipped prompts authorize only what was drawn
  on screen at the click or chord.
- R-9BG71 (CONTRACT/destructive-consent.md): Supervisor preconditions match the shown live state; signal-ended dead tabs
  count as finished like orderly-shutdown tabs.
- R-CR7XB (CONTRACT/destructive-consent.md): Skipped terminal-tab Close runs from the skip preference and state captured
  on the drawn render.
- R-2SRFP (CONTRACT/destructive-consent.md): Destructive preconditions and prompts reflect the shown state; convenience
  state may still lag.
- R-1PRZX (CONTRACT/destructive-consent.md): Turning Skip session confirmations off restores confirmations only once
  saved by the helm.
- R-5Y41Z (CONTRACT/environments-sandbox-sessions.md): Plain Stop keeps the sandbox running and its inline question
  still offers Stop and suspend.
- R-JNWNQ (CONTRACT/environments-sandbox-sessions.md): The sandbox row menu keeps Stop and suspend reachable when
  confirmations are skipped.
- R-CCZG5 (CONTRACT/environments-sandbox-sessions.md): Stop and suspend completes ordinary Stop before requesting host
  Suspend.
- R-BNK7N (CONTRACT/environments-containers.md): Container Stop and suspend wording follows the sandbox pattern through
  shared provider UI wording.
- R-D683N (CONTRACT/environments-containers.md): Container plain Stop leaves the container running; Stop and suspend
  finishes Stop before pausing.
- R-C2J4H (crates/farhelm-helm/src/environment/CONTRACT.md): Per-provider UI wording stays in the single exhaustive UI
  module.
- R-H9ZJQ (crates/farhelm-helm/src/environment/CONTRACT.md): Shared code never compares individual providers or adds
  wildcard provider arms.
- R-48XTJ (INTERNALS.md): Per-provider decisions stay exhaustive in the mapped dispatch homes.
- R-9XT34 (CONTRACT/file-links.md): Download success fades after a few seconds; download failures stay until the next
  click or download and are not erased by a copy.
- R-KBW56 (CONTRACT/file-links.md): File transfer and copy status messages escape presentation-unsafe characters and
  preserve repeated spaces.
- R-M10FN (CONTRACT/file-links.md): Desktop saves land under unique names in Downloads with no partial file on failure.
- R-3RJ9Q (CONTRACT/file-links.md): Shift-Cmd-click (Shift-Ctrl-click off macOS) copies contents to the clipboard
  without saving or opening.
- R-S05N7 (CONTRACT/file-links.md): Contents copy accepts at most 10 MB of NUL-free UTF-8 text or macOS
  signature-checked raster images.
- R-6WGM2 (CONTRACT/file-links.md): Contents copy transfers across the host boundary straight to the clipboard with no
  saved file.
- R-YDSK5 (CONTRACT/session-list.md): Each row's own ⋯ menu acts only on its own row, even while multiple rows are
  marked.
- R-5MDE7 (CONTRACT/session-list.md): A right press while another row or marked menu is open replaces it in the same
  press.
- R-PC5WR (CONTRACT/session-list.md): Open row, group, or marked menus keep the list order hold active.
- R-EG5RF (CONTRACT/session-list.md): Bulk metadata choices reuse ordinary writes, keep row-local errors, and clear
  marks once dispatched.
- R-6WZNJ (CONTRACT/session-list.md): Bulk metadata actions apply only to rows eligible in their own menus.
- R-KJ5VF (CONTRACT/global.md): Controls performing the same operation on the same target behave consistently across
  entry points.
- R-0GZCQ (CONTRACT/global.md): Failed copy, download, and stream operations surface concrete errors instead of silently
  vanishing.
- R-4DZA6 (crates/farhelm-helm/src/sessions/CONTRACT.md): The helm terminal relay continues forwarding grid and
  direct-agent frames unchanged within bounds.
- R-QFYPG (crates/farhelm-helm/src/ui_channel/CONTRACT.md): Terminal reconnects and manual retries remain ordinary
  lease-based attaches.
- R-4DGJ9 (INTERNALS.md): Updating maintainer-confirmed rules (R-1JGRX, R-NY7J3) reconciles their citations, code
  comments, tests, and spec-lore/HISTORY.md.
- R-13JEK (CONTRACT/terminal-core.md): Repeated unreadable terminal or direct-agent wire messages stop on an error line
  after bounded retries without re-probing.
- R-F6GJV (CONTRACT/terminal-core.md): Transport drops and silently dead links still recover automatically.
- R-QX3VH (CONTRACT/terminal-core.md): Lost-connection terminal recovery keeps bounded retries followed by periodic
  re-probing.
- R-X2Z4P (CONTRACT/terminal-core.md): Terminal recovery phase remains visible with an immediate retry action.
- R-GTBE3 (crates/farhelm-helm-client/CONTRACT.md): Terminal and direct-agent streams share one state machine
  parameterized only by codec, including wire-decode fault surfacing.
- R-FCWQN (crates/farhelm-helm-client/CONTRACT.md): Keep the 0.5-15 s then 30 s reconnect ladder for transport losses
  while stopping for non-5xx attach refusals and unreadable streams.
- R-GRV1B (crates/farhelm-helm-client/CONTRACT.md): Report every reconnect wait and attempt to the reconnect card.
- R-MSPRF (crates/farhelm-helm-client/CONTRACT.md): Retry only 5xx attach upgrade refusals; stop and wait for the user
  on other refusals.
- R-NVPBC (crates/farhelm-helm-client/CONTRACT.md): Keep detach-code reattach/stop policies on terminal and direct-agent
  streams alike.
- R-EKDXV (crates/farhelm-helm-client/CONTRACT.md): Keep plain-HTTP file transfers with visible failure outcomes.
- R-VBSZ0 (crates/farhelm-helm-client/CONTRACT.md): Keep the 10,000,000-byte cap and truncated-body handling for file
  copies.
- R-2VD3M (crates/farhelm-proto/src/gui_api/CONTRACT.md): Keep unknown or codeless text control notices tolerated on
  terminal sockets (only binary decode errors are protocol faults).
- R-29ZYE (crates/farhelm-proto/src/grid/CONTRACT.md): Keep hardened binary grid decode refusing malformed frames.
- R-77XBE (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep hardened direct-agent decode refusing malformed
  frames.
- R-W9PAV (CONTRACT/terminal-tabs.md): Report unconfirmed tab-close cleanup visibly and retry automatically with backoff
  up to ~1 minute (without auto-retrying a user's failed first sweep on a live shell).
- R-BV9CM (CONTRACT/terminal-tabs.md): Keep tab-close retry state in memory only, not persisted across supervisor
  restarts.
- R-SQN98 (CONTRACT/terminal-tabs.md): Follow the cleanup policy for tab close without adding complex non-scope
  machinery.
- R-1TMAS (CONTRACT/terminal-tabs.md): Closing a tab kills its shell and processes.
- R-X6VMT (CONTRACT/terminal-tabs.md): Tabs whose shell exits on its own are reaped silently.
- R-YDVED (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Hide a tab immediately in listings and
  tab lookups once its shell exited or its host ended.
- R-WBJ5C (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Keep a tab host's launch record until
  its host is confirmed ended and after-end sweep succeeds.
- R-W9XEF (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Tab close acts only on hosts tagged as a
  tab of that session.
- R-KW9AD (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Refuse closing an unreadable tab host
  unless an earlier close of that tab failed.
- R-7KBNE (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Tell the viewer before ending the tab
  host, end the host, run the marker-only after-end sweep, and remove the record only when both succeed.
- R-P4JPM (crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md): Keep end_failed backoff (1 s doubling
  to 1 min) and leave a user's failed first sweep on a live tab unmarked.
- R-KBE93 (crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md): Keep automatic tab reap driven by exit
  events and the ticker fallback.
- R-7FHN1 (crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md): Recheck liveness or failed-close retry
  eligibility under the lifecycle claim before automatic tab cleanup.
- R-FECXS (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md): Delete's open-tab guard must not count a tab whose
  host was confirmed ended via signal as a live open tab.
- R-MQYER (crates/farhelm-supervisor/src/service/CONTRACT.md): Emit a SessionsChanged hint whenever a listed value
  changes, including hiding a signal-ended tab on a failed AfterEnd sweep.
- R-JGQCF (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md): Keep Stop's tab and agent guards accurate against
  the listed open tabs.
- R-R9KTJ (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md): Keep dead-but-unreaped tabs included in Stop's tab
  cleanup pass and notice.
- R-A2RY0 (CONTRACT/process-cleanup.md): Report unconfirmed cleanup visibly rather than claiming success.
- R-TMNM3 (CONTRACT/process-cleanup.md): Count cleanup confirmed only when every mechanism used succeeded.
- R-J8B55 (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Keep SIGTERM, SIGCONT, then SIGKILL after 5 s fallback when
  protocol Shutdown fails.
- R-BY6RJ (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Signal only after re-reading start identity and verifying
  the exact --socket argv.
- R-SMVSX (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Keep host exit/end reporting and shared notifier semantics
  intact.
- R-Z8SP5 (CONTRACT/terminal-tabs.md): Keep shell tab close button placement and visibility behavior unchanged.
- R-HGHZ2 (CONTRACT/terminal-tabs.md): Keep all-tabs list close behavior honoring the drawn skip preference.
- R-453WA (CONTRACT/terminal-tabs.md): Close chord acts on the shown shell tab using the drawn skip preference.
- R-XEHXG (CONTRACT/terminal-tabs.md): Keep Ctrl+Shift+W a no-op on the main terminal and Cmd+W a no-op while a tab
  close is in flight.
- R-M0DN7 (CONTRACT/terminal-tabs.md): Close chord acts only on the shown frame; Mac Cmd+W falls back to session Delete
  only when a covering card or the main terminal was drawn on screen.
- R-PAD9D (CONTRACT/sessions-delete.md): Keep single-Delete open-tab confirmation when Mac Cmd+W falls through to
  session Delete.
- R-48XTJ (INTERNALS.md): Keep ProviderUi per-provider dispatch exhaustive with no wildcard or provider-specific
  branches in shared code.
- R-KJ5VF (CONTRACT/global.md): Keep equivalent controls consistent in wording and behavior.
- R-0GZCQ (CONTRACT/global.md): Keep failed operations surfaced visibly (including Copy failed: messages).
- R-S4PS3 (CONTRACT/global.md): Avoid adding hostile-host DoS defense complexity beyond specified contract compliance.
- R-PYF94 (crates/INTERNALS.md): Keep unwrap_used and expect_used denied in crates/farhelm-helm-client.
- R-WKWRY (crates/INTERNALS.md): Keep cargo clippy --all-targets -- -D warnings green.
- R-48XTJ (INTERNALS.md): Keep per-provider Stop-and-suspend wording exhaustive inside environment_ui.rs with no
  provider branches in shared session-list code.
- R-F64VS (INTERNALS.md): Obtain explicit maintainer approval of R-ZQ9X6's proposed wording before editing this
  maintainer-confirmed rule.
- R-4DGJ9 (INTERNALS.md): Reconcile R-MRDFC, R-SH3DN, R-0R196, and spec-lore/HISTORY.md alongside R-ZQ9X6.
- R-S6GA7 (INTERNALS.md): Keep supervisor tab-close and retry-sweep execution server-owned.
- R-7NVTN (INTERNALS.md): Add no startup sweep or inter-process locking in PR 02.
- R-KJ5VF (CONTRACT/global.md): Keep row menu and session header Stop-and-suspend wording and state identical.
- R-0GZCQ (CONTRACT/global.md): Never silently overwrite an active failure line in FileLinks with an unrelated
  completion.
- R-07RYQ (CONTRACT/security.md): Keep wire-decode fault messages on the red stream-error band to decoder-authored
  strings, never unescaped peer bytes.
- R-TVR0D (CONTRACT/direct-agents.md): Escape or keep decoder-authored any fault wording shown on the direct-agent
  surface.
- R-Z6HX9 (CONTRACT/direct-agents.md): Keep FileLinks copy/download status behavior consistent across PTY terminals and
  direct-agent transcripts.
- R-G9KB0 (CONTRACT/helm-connection.md): Act on the target, consent, and preconditions of the shown frame for tab Close
  and Mac Cmd+W.
- R-HTCR3 (CONTRACT/helm-connection.md): Keep terminal and direct-agent stream decode faults isolated to their own
  stream without resetting the window.
- R-48MNQ (CONTRACT/session-view.md): Keep the calm reconnect card for recoverable drops and switch to the red
  stream-error band only past six protocol-fault retries.
- R-3VXG8 (CONTRACT/session-view.md): Honor skipped tab-close confirmation using the shown frame's consent and guards.
- R-DK175 (CONTRACT/keyboard-focus.md): Return focus after marked-menu metadata actions to where it was before opening,
  moving to order_focus only when menu_focus held focus and vanishes with the bar.
- R-R6TZG (CONTRACT/keyboard-focus.md): Keep all status, failure, and consent text exposed to assistive technology.
- R-X3S14 (CONTRACT/desktop-chrome-and-ui.md): On macOS, Cmd+W closes the shown shell tab (or refuses if stale) and
  falls back to session Delete only on the main terminal or a shown covering card.
- R-60DWB (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Preserve closing focus return for menus opened from buttons
  that did not hold focus.
- R-WRNKE (crates/gui/farhelm-gui/src/focus/INTERNALS.md): Preserve platform press-to-focus rules for the marked bar
  toggle and right-clicked rows.
- R-CYFE7 (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Freeze StopTarget tab presence at confirmation open time.
- R-DT3YT (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Capture drawn skips_questions in tab-close handlers instead
  of reading live store state.
- R-TS3VJ (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Admit Mac Cmd+W shell-tab close only against the shown
  ActionFrame (including drawn inert state).
- R-2TZ5M (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Allow live state to refuse a gone/inert shell tab without
  falling through to session Delete when the shown frame was a live shell tab.
- R-5939G (crates/gui/farhelm-gui/src/session_list/CONTRACT.md): Keep Stop-and-suspend StopTarget aligned with
  stop::guard (direct-agent Error does not show ended).
- R-A84PB (crates/gui/farhelm-gui/src/terminal/CONTRACT.md): Keep closed-tab handling without Reconnect.
- R-QN2WF (crates/gui/farhelm-gui/src/terminal/CONTRACT.md): Keep the 15 s live window that forgets protocol-fault
  counts across wire-decode and post-decode faults.
- R-CVYYR (crates/gui/farhelm-gui/src/terminal/INTERNALS.md): Capture drawn skips_questions in AllTabsMenu row close
  buttons as well as the tab strip.
- R-A70GF (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Never resend in-flight direct-agent prompts after a
  wire-decode protocol fault closes and restarts the stream.
- R-67S0N (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Route any host/agent text on the direct-agent surface
  through HostText.
- R-SAMRN (crates/gui/farhelm-gui/INTERNALS.md): Assign distinct element IDs if PR 06 renders download and copy status
  lines simultaneously.
- R-2HHWP (crates/gui/farhelm-gui/src/components/CONTRACT.md): Keep file-status fade timers on ticker::after one-shot
  deadlines.
- R-2B4KQ (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Keep FileLinks status lines off the link disclosure panel.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-0R196` in `CONTRACT/session-list.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-0R196: A right press anywhere on a session row opens its actions menu at the pointer, inside the
  > window, with the ⋯ button's commands (⋯ still shows on hover and focus); a group header's right press opens the
  > group's menu. Detail: Anywhere on a session row includes its status dot, notification bell and pin grip. The menu is
  > kept inside the window. A right press on a group header opens the group's menu the same way.

- **Approved / planned new text:**

  > Summary: - R-0R196: A right press anywhere on a session row opens its actions menu at the pointer, inside the
  > window, with the ⋯ button's commands (⋯ still shows on hover and focus); a group header's right press opens the
  > group's menu. A menu opened at the pointer stays at its opening position while the list shifts and closes if its row
  > or group disappears; menus opened from ⋯ or Shift+F10 move with their row or header. Detail: Anywhere on a session
  > row includes its status dot, notification bell and pin grip. The menu is kept inside the window. A right press on a
  > group header opens the group's menu the same way. Unlike a menu opened from the row's or header's ⋯ button or with
  > Shift+F10, which moves with its row or header, a menu opened at the pointer stays at its opening coordinates if the
  > list shifts (for example when a row above disappears, changes height, or the list scrolls) and closes if its row or
  > group disappears.

#### 2. `R-0SXN6` in `CONTRACT/session-list.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-0SXN6: Shift+F10 on a focused row or group header, or a control inside it, opens its menu beside the
  > row, where ⋯ opens it. Detail: (no detail prose)

- **Approved / planned new text:**

  > Summary: - R-0SXN6: Shift+F10 on a focused row or group header, or a control inside it, opens its menu beside the
  > row, where ⋯ opens it, except that on a marked row with two or more marked rows displayed it opens the combined
  > marked menu (R-3VDST) beside that row. Detail: On a marked row when two or more marked rows are displayed, Shift+F10
  > mirrors a right press and opens the combined marked menu (R-3VDST) beside the row, while the row's ⋯ button still
  > opens that row's own menu. On an unmarked row, a lone marked row, or a group header, Shift+F10 opens that row's or
  > group's own menu beside it.

#### 3. `R-3VDST` in `CONTRACT/session-list.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-3VDST: With two or more marked rows displayed, a right press on a marked row opens the combined bulk
  > menu; on an unmarked row, or the only marked row, its own menu. Detail: The combined menu holds the bar's applicable
  > lifecycle actions (**Restart/Replace**, **Stop**, **Delete**), then a divider and the metadata actions, each acting
  > as the bar's control does. A right press on an unmarked row opens that row's own menu and leaves the marks as they
  > are; with exactly one row marked, a right press on it opens its own menu.

- **Approved / planned new text:**

  > Summary: - R-3VDST: With two or more marked rows displayed, a right press or Shift+F10 on a marked row opens the
  > combined bulk menu (at the pointer or beside the row, respectively); on an unmarked row, or the only marked row, it
  > opens that row's own menu, and the row's ⋯ button always opens that row's own menu. Detail: The combined menu holds
  > the bar's applicable lifecycle actions (**Restart/Replace**, **Stop**, **Delete**), then a divider and the metadata
  > actions, each acting as the bar's control does. A right press or Shift+F10 on an unmarked row opens that row's own
  > menu and leaves the marks as they are; with exactly one row marked, a right press or Shift+F10 on it opens its own
  > menu. The row's ⋯ button always opens that row's own menu even while several rows are marked.

#### 4. `R-NY7J3` in `CONTRACT/file-links.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-NY7J3: Copy status reads "Copying…", then "Copied to clipboard" (fades) or "Copy failed:" with a reason
  > (stays until next click); a clipped-disclosure copy says it cannot copy, and a cancelled one that it was skipped
  > (R-1JGRX). Detail: A copy's status says "Copying…", then "Copied to clipboard", which fades like a save's success,
  > or "Copy failed:" with the reason, which stays until the next click. "Copied" means Farhelm handed the contents to
  > the system clipboard, which stays best-effort. A copy refused for a clipped or covered disclosure says it cannot
  > copy. A copy cancelled by a newer clipboard write says it was skipped (R-1JGRX).

- **Approved / planned new text:**

  > Summary: - R-NY7J3: Copy status reads "Copying…", then "Copied to clipboard" (fades) or "Copy failed:" with a reason
  > (stays until next click); a clipped-disclosure copy says it cannot copy, and a cancelled one says it was skipped
  > without falsely claiming a newer copy succeeded (R-1JGRX). Detail: A copy's status says "Copying…", then "Copied to
  > clipboard", which fades like a save's success, or "Copy failed:" with the reason, which stays until the next click.
  > "Copied" means Farhelm handed the contents to the system clipboard, which stays best-effort. A copy refused for a
  > clipped or covered disclosure says it cannot copy. A copy cancelled by a newer clipboard write or by starting
  > another file-contents copy says it was skipped and fades like a success, using wording that stays truthful even if a
  > newer file-contents copy later fails (R-1JGRX).

#### 5. `R-1JGRX` in `CONTRACT/file-links.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-1JGRX: Any later clipboard write inside Farhelm (a selection, a copy shortcut or button, a program's
  > clipboard write) cancels a pending contents copy; copies in other apps are not seen. Detail: A contents copy can
  > take several seconds to read, a big file on a remote host especially. Any clipboard write inside Farhelm that comes
  > after the click and before the read finishes cancels it: another contents copy, a completed selection in a terminal
  > (R-TASG4), a copy shortcut, a copy button anywhere in the app, or a terminal program's clipboard write (R-FARNY).
  > The cancelled copy puts nothing on the clipboard, and its status says the copy was skipped, so the next paste gives
  > what the user copied last. Copies made in other apps are not seen, and a contents copy that finishes after one still
  > replaces it.

- **Approved / planned new text:**

  > Summary: - R-1JGRX: Any later clipboard write inside Farhelm (a selection, a copy shortcut or button, a program's
  > clipboard write) or starting another file-contents copy that begins reading cancels a pending contents copy at the
  > click, even if that newer copy later fails; copies in other apps are not seen. Detail: A contents copy can take
  > several seconds to read, a big file on a remote host especially. Any clipboard write inside Farhelm that comes after
  > the click and before the read finishes — a completed selection in a terminal (R-TASG4), a copy shortcut, a copy
  > button anywhere in the app, or a terminal program's clipboard write (R-FARNY) — cancels it, and so does starting
  > another file-contents copy that passes pre-read checks and begins reading (including in another terminal), at the
  > click, even if that newer copy later fails before writing to the clipboard. A newer contents copy refused before
  > reading does not cancel an earlier one. The cancelled copy puts nothing on the clipboard, and its status says the
  > copy was skipped (R-NY7J3), so an abandoned older copy never overwrites what came after it. Copies made in other
  > apps are not seen, and a contents copy that finishes after one still replaces it.

#### 6. `new rule (no current rule)` in `crates/farhelm-helm-client/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > An undecodable binary message on a terminal or direct-agent stream surfaces to the caller as a protocol fault and
  > ends that stream rather than reconnecting as a dropped link, so callers bound repeated unreadable streams under
  > R-13JEK. (Detail: covers both Grid and DirectAgent codecs in Stream::serve while keeping R-2VD3M tolerance for
  > unknown or unreadable text control frames.)

#### 7. `R-ZQ9X6` in `CONTRACT/keyboard-focus.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-ZQ9X6: Focus follows the thing, not the position: when the session list reorders, a focused row or its open menu
  >   moves with its session.
  >
  > Detail:
  >
  > ### R-ZQ9X6: Focus follows the thing
  >
  > enforced_by:
  > test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::an_open_menu_follows_its_button_through_what_the_helm_pushes,
  > test:crates/gui/farhelm-gui/src/session_list/tests.rs::rows_follow_the_pushed_order_and_the_selection_follows_its_session

- **Approved / planned new text:**

  > Summary:
  >
  > - R-ZQ9X6: Focus follows the thing, not the position: when the session list shifts or reorders, a focused row or a
  >   menu opened from its ⋯ button (or Shift+F10) moves with its session; a context menu opened at the pointer stays
  >   where it opened and closes if its row disappears.
  >
  > Detail:
  >
  > ### R-ZQ9X6: Focus follows the thing
  >
  > A menu opened from a row's ⋯ button or with Shift+F10 follows its row when the list shifts or reorders. A context
  > menu opened at the pointer by a right press stays at its opening coordinates while the list shifts and closes if its
  > row disappears (R-0R196).
  >
  > enforced_by:
  > test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::an_open_menu_follows_its_button_through_what_the_helm_pushes,
  > test:crates/gui/farhelm-gui/src/session_list/tests.rs::rows_follow_the_pushed_order_and_the_selection_follows_its_session

#### 8. `R-MRDFC` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-MRDFC: An overlay placed against page content (popover, menu, anchored question, cue, tooltip, pill) is anchored
  >   to an element, never to coordinates; dialogs and the launch pill are placed against the window.
  >
  > Detail:
  >
  > ### R-MRDFC: Overlays are anchored to elements
  >
  > The one menu the product places at the pointer (a session row's or group header's context menu opened by a right
  > press) is still anchored to its row's ⋯ button and only placed at the press (`Anchor::at_point`). Dialogs are
  > centered or placed near the window's top (R-9VHNH), and the launch pill sits against the window's bottom edge
  > (R-T05PQ).

- **Approved / planned new text:**

  > Summary:
  >
  > - R-MRDFC: An overlay placed against page content (popover, menu, anchored question, cue, tooltip, pill) is anchored
  >   to an element, never to coordinates alone (pointer-opened context menus stay at their opening point while anchored
  >   to their row's button, detail); dialogs and the launch pill are placed against the window.
  >
  > Detail:
  >
  > ### R-MRDFC: Overlays are anchored to elements
  >
  > The one menu the product places at the pointer (a session row's, marked selection's, or group header's context menu
  > opened by a right press) is still anchored to its row's ⋯ button so it closes if the row disappears, while placed at
  > its opening coordinates (`Anchor::at_point`), staying at that point when the list shifts rather than moving with the
  > row. Dialogs are centered or placed near the window's top (R-9VHNH), and the launch pill sits against the window's
  > bottom edge (R-T05PQ).

#### 9. `R-SH3DN` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-SH3DN: An overlay closes when its subject is gone, not when it moves.
  >
  > Detail:
  >
  > ### R-SH3DN: Subjects, not positions
  >
  > An overlay closes when its subject is gone, not when it moves; anchoring to the element makes a moved row's menu
  > follow the row.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-SH3DN: An overlay closes when its subject is gone, not when it moves.
  >
  > Detail:
  >
  > ### R-SH3DN: Subjects, not positions
  >
  > An overlay closes when its subject is gone, not when it moves; anchoring to the element makes a moved row's
  > element-placed menu follow the row, while a pointer-opened context menu (`Anchor::at_point`, R-MRDFC) stays where it
  > opened until its row disappears.

#### 10. `R-KB6F9` in `crates/gui/farhelm-gui/src/components/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-KB6F9: Every clipboard write the app makes is counted, through `write_clipboard` or by noting it, so a pending
  >   file copy can tell a newer copy happened.
  >
  > Detail:
  >
  > ### R-KB6F9: Every app clipboard write is counted
  >
  > A file contents copy reads for seconds and must not land over anything copied inside Farhelm meanwhile (R-1JGRX). It
  > learns of a newer copy only from the app's count of its own clipboard writes, so every clipboard write the app makes
  > goes through `components::write_clipboard`, which counts and writes. A write the app does not make itself, but
  > causes, is counted by `components::note_clipboard_write` instead: GPUI Kit's text fields write the clipboard for
  > their own Copy and Cut, so the text input notes those from a capture listener, and only when Kit will write. A write
  > that skips both silently lets a pending copy land over it.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-KB6F9: Every clipboard write the app makes, and every file-contents copy started to read from a host, is counted
  >   through `write_clipboard` or `note_clipboard_write`, so an earlier pending file copy stands down for any newer
  >   copy.
  >
  > Detail:
  >
  > ### R-KB6F9: Every app clipboard write is counted
  >
  > A file contents copy reads for seconds and must not land over anything copied inside Farhelm meanwhile (R-1JGRX). It
  > learns of a newer copy only from the app's count of its own clipboard writes and started copies, so every clipboard
  > write the app makes goes through `components::write_clipboard`, which counts and writes. A write the app does not
  > make itself, but causes—and a file-contents copy that begins reading from a host—is counted by
  > `components::note_clipboard_write` instead: GPUI Kit's text fields note Copy and Cut from a capture listener only
  > when Kit will write, and `FileLinks::copy` notes a copy at the click before reading so a newer copy cancels an
  > earlier pending one even if the newer read or classification later fails. A write that skips both silently lets a
  > pending copy land over it.

#### 11. `R-MGAHC` in `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-MGAHC: Restarts after protocol faults wait the same six rungs; the seventh fault in a row stops on the red
  >   "Terminal stream error" band with Reconnect instead of probing.
  >
  > Detail:
  >
  > ### R-MGAHC: Protocol-fault restarts are bounded
  >
  > Beyond R-13JEK: A protocol fault (a message the terminal's grid model refuses) restarts the stream. Restarts wait
  > the same six rungs (0.5, 1, 2, 4, 8, 15 s). The seventh fault in a row stops on the red "Terminal stream error" band
  > with Reconnect, instead of probing every 30 s.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-MGAHC: Restarts after protocol faults wait the same six rungs; the seventh fault in a row stops on the red
  >   "Terminal stream error" band with Reconnect instead of probing.
  >
  > Detail:
  >
  > ### R-MGAHC: Protocol-fault restarts are bounded
  >
  > Beyond R-13JEK: A protocol fault (an undecodable binary frame reported by the helm client, or a decoded message the
  > terminal's grid model refuses) restarts the stream. Restarts wait the same six rungs (0.5, 1, 2, 4, 8, 15 s). The
  > seventh fault in a row stops on the red "Terminal stream error" band with Reconnect, instead of probing every 30 s.

#### 12. `R-48NJ4` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-48NJ4: Each attachment's catch-up starts with its one snapshot; a breach is a protocol fault the surface
  >   restarts on the terminal's fault ladder, ending on a red "Agent stream error" band.
  >
  > Detail:
  >
  > ### R-48NJ4: The catch-up's shape is enforced
  >
  > Beyond R-6A50T (an attach's catch-up is one snapshot, then events): an event before the attachment's snapshot, a
  > second snapshot, or the end-of-replay marker before the snapshot would build the transcript on a stale base, so the
  > surface treats each as a protocol fault, as a terminal treats a message its grid model refuses (R-13JEK): it closes
  > the stream and restarts it on R-MGAHC's six rungs, forgets the count after R-QN2WF's 15 s live, and stops on the red
  > "Agent stream error" band with Reconnect at the seventh fault in a row. A quiet catch-up ended by the stream's idle
  > bound before its snapshot is not a fault: the attachment goes live when the snapshot comes.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-48NJ4: An undecodable binary frame or a catch-up shape breach (each attachment starts with its one snapshot) is
  >   a protocol fault the surface restarts on the terminal's fault ladder, ending on a red "Agent stream error" band.
  >
  > Detail:
  >
  > ### R-48NJ4: The catch-up's shape is enforced
  >
  > Beyond R-6A50T (an attach's catch-up is one snapshot, then events): an undecodable binary frame reported by the helm
  > client, an event before the attachment's snapshot, a second snapshot, or the end-of-replay marker before the
  > snapshot is a protocol fault, handled as a terminal handles one (R-13JEK, R-MGAHC): the surface closes the stream
  > and restarts it on R-MGAHC's six rungs, forgets the count after R-QN2WF's 15 s live, and stops on the red "Agent
  > stream error" band with Reconnect at the seventh fault in a row. A quiet catch-up ended by the stream's idle bound
  > before its snapshot is not a fault: the attachment goes live when the snapshot comes.

### Planning spec-compliance findings carried into execution

- Add explicit spec-edit steps (for R-0R196, R-0SXN6, R-3VDST in CONTRACT/session-list.md and R-NY7J3, R-1JGRX in
  CONTRACT/file-links.md) and `python3 -B scripts/spec-for check` to PRs 03, 04, and 07 in the goal file once the
  maintainer approves the proposed wording.
- Lock PR 07 in the goal file to the preferred latest-click-wins approach (rewording the skipped status message and
  updating R-1JGRX and R-NY7J3 rather than deferring the clipboard-write counter), and include appending a dated entry
  to spec-lore/HISTORY.md for the maintainer-confirmed R-1JGRX/R-NY7J3 decision (R-4DGJ9).
- Resolve the pre-existing Summary-vs-Detail rule defect on R-1JGRX (Summary omits another file-contents copy from its
  cancellation list while Detail includes it) as part of PR 07's approved R-1JGRX edit, and update the pinned SKIPPED
  string/docstrings/tests in crates/gui/farhelm-gui/src/terminal/files/copy.rs and tests.rs.
- Keep crates/gui/farhelm-gui/src/session_list/menu.rs overview comments and context_menu_tests.rs docstrings/tests in
  sync with the updated R-0R196, R-0SXN6, and R-3VDST wording in PR 03 and PR 04.
- PR 02 (R-FECXS, crates/farhelm-supervisor/src/service/sweep/CONTRACT.md): Keep Delete's open-tab guard
  (SessionHosts::live_tabs in crates/farhelm-supervisor/src/service/session_hosts.rs) consistent with
  HostTab::finished() so a hidden tab whose host was confirmed ended via signal is not counted as an open tab by Delete.
- PR 02 (R-MQYER, crates/farhelm-supervisor/src/service/CONTRACT.md): Emit Supervisor::hint_sessions_changed() when
  close_host_tab marks a signal-ended tab hidden on the (Ok(()), Err(survivors)) arm, since close_host_tab returns Err
  and host.abort() suppressed runtime notifications while ListSessions output changed.
- PR 09 (missing module rule, crates/farhelm-helm-client/CONTRACT.md): Add a rule to
  crates/farhelm-helm-client/CONTRACT.md specifying that undecodable binary frames on terminal and direct-agent streams
  surface as protocol faults and stop the stream instead of reconnecting internally, and update its blast-radius
  consumers (fake/terminal.rs, parity.rs, AttachedTerminal, DirectAgentView).
- PR 01: Include crates/gui/farhelm-gui/src/session_list/delete.rs in the plan's file list (its unit test at line 596
  constructs StopTarget::Program("agent")).
- PR 03: Update crates/gui/farhelm-gui/src/layers/CONTRACT.md R-MRDFC (also fixing its summary/detail mismatch) and
  R-SH3DN (missed by outcomes.md) so both state that pointer-opened context menus (Anchor::at_point) stay at their
  opening coordinates while anchored to their row's ⋯ button for closing when the row disappears; append a 2026-12-12
  history entry in spec-lore/HISTORY.md per R-4DGJ9 once R-ZQ9X6's wording is approved.
- PR 04: Also update crates/gui/farhelm-gui/src/session_list/marking.rs:1149 (in addition to menu.rs:16-25) so its doc
  comment mentions Shift+F10 alongside right press.
- PR 07: Drop the superseded alternative ("or defer incrementing the clipboard write counter") from PR 07's goal-file
  step to match the triage Decision (latest-click-wins); update unrouted R-KB6F9 in
  crates/gui/farhelm-gui/src/components/INTERNALS.md and move it to crates/gui/farhelm-gui/src/components/CONTRACT.md so
  terminal routes it.
- PR 09: Add crates/gui/farhelm-gui/src/terminal/attached.rs, crates/gui/farhelm-gui/src/direct_agent/view.rs (omission
  left direct_agent/INTERNALS.md unrouted), and crates/farhelm-helm-client/src/fake/terminal.rs to the plan's file list;
  update crates/gui/farhelm-gui/src/terminal/CONTRACT.md R-MGAHC and crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md
  R-48NJ4 to cover wire-level binary decode faults alongside post-decode faults.
- Manifest honesty: Add "crates/gui/farhelm-gui/src/settings" to depends in
  crates/gui/farhelm-gui/src/session_list/CONTRACT.md (session_list imports crate::environment_ui owned by settings),
  and add "sessions-lifecycle", "launcher-flow", and "agent-cli-environments" to implements in
  crates/gui/farhelm-gui/src/settings/CONTRACT.md while it owns environment_ui.rs.

### Concern checklist answers

- **R-3BX7G: supervisor wire (messages, framing, hello, grid/direct-agent streams, stored launches):** No — no
  helm-supervisor wire message, framing, hello, grid/direct-agent wire format, or stored launch changes. PR 09 changes
  only how farhelm-helm-client reacts to binary decode failures on the window-helm WebSocket; PR 02 is
  supervisor-internal HostTab tracking.
- **R-6D400: terminal and agent host wire (client tag, hello, adoption/replay, snapshots/checkpoints):** No — PR 02
  records confirmed-ended state on HostTab inside the supervisor after end_launch_host has already ended the host
  process via abort() and verified signal; no terminal-host or agent-host wire frame, client tag, hello negotiation,
  adoption, replay, snapshot, or checkpoint changes.
- **R-RDJKN: release site and web (get.farhelm.io, farhelm.io, feedback endpoint):** No — none of the 9 PRs touch
  get.farhelm.io, farhelm.io, release advisories, What's new, announcements, or feedback submission.
- **R-ZM4W8: persisted state (schema, file format, state-directory layout, stored data meaning/defaults):** No — no
  SQLite schema, file format, state-directory layout, persisted preference meaning, or default value changes. All state
  changes are in-memory.
- **R-QMPWJ: running sessions (older session or resumed conversation compatibility, moved/deleted paths):** No — no
  session metadata, conversation capture, checkpoint format, or runtime path is narrowed, moved, or deleted; PR 09 stops
  infinite reconnect loops on undecodable binary frames per R-13JEK.
- **R-C5698: installer and updater layout (installer writes, updater/uninstall reads, release artifacts, Mac bundle):**
  No — none of the 9 PRs touch packaging, installer, updater, uninstall, release artifacts, or Mac bundle layout.
- **Path-independent 1: Does it change what an older or newer component sees (wire message, protocol version, persisted
  format, field meaning/default, snapshot fixtures)?:** No — no wire message, protocol version, persisted row/file
  format, field meaning/default, or snapshot fixture format changes. PR 09 changes only in-process StreamEvent handling
  of wire-decode errors.
- **Path-independent 2: Does it change what survives a restart of the helm, supervisor or desktop app, or what a running
  session needs after an update?:** No — all state changes are in-memory (HostTab confirmed-ended state, GUI frame
  snapshots, FileLinks status slots, stream protocol-fault counters) and align live state with post-restart behavior.
- **Path-independent 3: Does it change the installer's or updater's layout, the Mac bundle, or what the release site
  serves?:** No — no installer, updater, Mac bundle, or release-site files or behaviors are touched.
- **Path-independent 4: Does it change the CLI surface agents are taught, or what an agent sees in its terminal?:** No —
  no CLI commands, flags, agent-parsed output, or PTY bytes to/from agents change. All terminal changes affect only GUI
  overlays/status lines, tab-close frame snapshots, and stream-error recovery.
- **Path-independent 5: Does it add an outbound connection, a credential flow, a trust decision or a destructive
  action?:** Yes (existing destructive-action confirmation wording and guard accuracy only; no new outbound connection,
  credential flow, trust decision, or new destructive action) — PR 01 tightens Stop-and-suspend confirmation wording for
  running environment sessions without tabs, PR 02 fixes has_open_tabs_for_stop for Stop's guard, and PR 08 fixes
  shown-frame snapshot guards for shell-tab Close and Mac Cmd+W fallback to session Delete. All governing contracts were
  routed and inspected.
- **Path-independent 6: Does it add a per-harness or per-provider branch outside the places AGENTS.md, Code rules,
  names?:** No — PR 01 splits StopTarget::Program inside crates/gui/farhelm-gui/src/environment_ui.rs (the single
  exhaustive per-provider UI wording module named by AGENTS.md and R-48XTJ), with no provider branching in shared
  session-list code. PR 09 operates generically across Grid and DirectAgent stream codecs.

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
