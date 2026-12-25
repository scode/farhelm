# Session cards and questions offer the right action

The cards, questions and hover texts around a session say what is true and offer the action that helps: Suspend stands
beside a failed suspend, a confirmed Stop is sent, and a question about the open session no longer disappears with its
row. A few presses and keys in the sidebar do only what the user meant.

## Goal

- When Rename shows text below its title field, Tab reaches that text and the arrow and page keys scroll it.
- When Stop and suspend stops an interrupted session but does not suspend its sandbox or container, the session's
  recovery card shows Suspend beside the message, as the sidebar row does.
- Confirming Stop sends the Stop, also when a filter has meanwhile taken the session's row out of the sidebar. If
  Farhelm cannot send it, the question stays up and says why.
- While a Restart has been waiting for about two seconds, the spinner on the session's row turns.
- A question about replacing the open session without approvals always has a place: on the row while the sidebar lists
  it (scrolled away or not), otherwise at the top of the session or on its card.
- The hover help of a host with a newer Farhelm, on the host rail and in Hosts, keeps its words in order whatever the
  reported version contains.
- A connected host that waits for a sign-in says both, for example "Connected; waiting for sign-in", or "Old version;
  waiting for sign-in" when it waits to be updated.
- After a failed deletion of a session's sandbox or container, the card over the session says to retry in Hosts.
- The hint about conversation tracking says that tracking isn't turned on for this session, and its button says that it
  also hides the setup offer at launch.
- Holding Escape a little too long while cancelling a drag keeps the marked sessions marked.
- The button that expands or collapses the host rail does what its label said, and two quick presses ask for the same.

## Outcomes

No entry states a size gate. Each gives only an estimate ("About N lines, tests included"), which is not a limit.

- `trailing-hook-band-copy-misstates-opt-in-and-suppression.md`, `fix code`, PR 1. Say that conversation tracking isn't
  turned on for this session, and that the button hides both this hint and the setup offer when launching. The
  user-facing text review applies. About 20 lines.
- `deletion-failed-card-names-missing-retry.md`, `fix code`, PR 1. Use the existing failed-deletion sentence on the
  card, with a test for the failed case. About 20 lines.
- `rail-tooltip-drops-build-string-isolation.md`, `fix code`, PR 2. Build the rail's status words as a host sentence, so
  that the version stays isolated, and extend the existing isolation test to a too-new host. About 60 lines.
- `trailing-rename-body-no-scroll-stop.md`, `fix spec+code`, PR 3. Give Rename's body the existing scroll stop when it
  is shown, and say in R-SA17S that it sits between the title and Cancel. About 30 lines.
- `slow-restart-row-spinner-frozen.md`, `fix code`, PR 3. Count a Restart as waiting work in the sidebar, as the header
  does, with a test. About 25 lines.
- `held-escape-after-drag-clears-marks.md`, `fix code`, PR 3. Arm the existing held-key guard in `catch_escape` when it
  cancelled a drag, as the sweep does, and extend the existing Escape test with a held repeat. About 25 lines.
- `rail-toggle-saves-opposite-of-label.md`, `fix code`, PR 3. Pass the wanted state from the drawn button to the save.
  Two quick presses then ask for the same state. About 25 lines.
- `avatar-sign-in-words-hide-connected-phase.md`, `fix code`, PR 3. Keep the connection words and add the sign-in words
  when the connection itself is not what waits for sign-in. About 40 lines.
- `trailing-recovery-card-omits-suspend-button.md`, `fix code`, PR 4. Build the recovery button in the pane and pass it
  to the card, which wraps its failure line as the header does. About 50 lines.
- `stop-confirm-silent-when-filter-hides-row.md`, `fix code`, PR 5. Freeze the session's host with the question and
  check that host at the answer, as bulk Stop does, so that the Stop is sent. About 50 lines.
- `hidden-row-yolo-question-disables-header.md`, `fix code`, PR 6. Draw a row question in the open session's header, or
  on its card, while its row is not listed. About 60 lines.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

From the maintainer, all on 2026-12-24:

- "Should everything work with only the keyboard, and be read out by a screen reader?": "Fix them all". Covers the
  Rename dialog, and names R-SA17S as the rule to change.
- "Should an action that fails, is refused or is dropped always say so where you are looking?": "Fix them all". Whatever
  was dropped or refused is reported where the user acted. Covers the Stop and the hidden question.
- "Should every message that says something untrue, or gives advice that can't work, be corrected?": "Fix them all",
  each with the smallest correction that makes it true. Covers the deletion card, the tracking hint and the sign-in
  words.
- "Should what's on screen catch up once the situation it describes is over?": "Fix them all". Covers the spinner.
- "Should these separate, ordinary bugs be fixed?": "Fix them all". Covers Suspend on the card.
- "How far should 'ignore stray input everywhere' reach?": "Go with the council's opinion.", which was to fix 39 of 40
  findings. Covers the held Escape and the rail button.
- The entry for the rail tooltip records its own decision, `fix code`.

From the planner:

- **The full fix, not the smaller alternative.** Three entries name one: a refusal note for the Stop, a reason on the
  disabled buttons, and a rule saying that sign-in words replace the connection words. The entries name the fix first,
  and it is small in each case.
- **"The connection itself waits" means two phases.** They are "Sign-in needed" and a connection attempt whose stage is
  waiting for sign-in. Their words are about sign-in already. Every other phase keeps its words and gains the sign-in
  words after "; ", in lower case. A host that is still connecting for another reason reads "Connecting; waiting for
  sign-in", which is true.
- **A hidden row is one the sidebar does not draw at all.** That is a row the filter leaves out, a row in a collapsed
  group, or any row while Hosts stands in the list's place. A row that is only scrolled away stays its question's place,
  since scrolling brings it back and the list already handles that.
- **A question that moves neither takes focus nor loses it.** It takes focus from no other control (R-1AA63). If one of
  its answers holds focus when the question moves, in either direction, that answer keeps it (R-ZQ9X6). Otherwise the
  next Enter, meant for Cancel, could reach the agent. Opening another session still focuses that session's terminal
  (R-CAC7H).
- **The row stays the question's first place.** Always asking at the open session would need no look at the sidebar, but
  it would change where a Replace from a visible row asks, which the outcome does not.
- **Nothing new about a question for a session that is not open.** Its row can be hidden too, and then the question
  waits unseen, as today. Opening the session shows it. The new text of R-1QBY8 says when the question is in view,
  without calling the rest accepted.
- **A Stop that is still refused says so where the user confirmed it.** The maintainer's answer asks for that, and a
  note alone could sit on a hidden row. The centered question stays up with the reason (R-GYPW2, R-X70QV), and the note
  stays on the session's row (R-FYHV7). A question beside a row closes with that row, so its note is always in view.
- **Hosts gets the version fix too.** Its row for a newer host is the only other place that uses the same words, and it
  has the same fault. Fixing the shared function costs one line there and leaves one function instead of two.
- **Rules the outcomes do not name are kept true.** R-1QBY8, R-E517W, R-CCZG5 and R-VFSWX say where a control shows,
  R-XTJN0 repeats the Tab order, R-7PYY6 says what Escape does to a drag, R-M9ES0 says which host a confirmed Stop
  checks, R-WCVME says when Replace's source counts as gone, and R-GR8HA says where the guarded answer reads it. Each
  would be incomplete or misleading after its fix.
- **The session's host cannot change under a Stop question.** The session's key contains its host entry's identity, so
  freezing the host's number beside the key loses nothing.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-1QBY8,
  R-CCZG5, R-M9ES0, R-WCVME.

## Implementation outline

All code is in `crates/gui/farhelm-gui/src/`. No message, stored value, helm or supervisor code changes. Every PR adds a
`fixed` changelog fragment.

### PR 1: true words on the card and the hint

- `environment_notice` in `session_pane/unavailable.rs` rewords only `HostStateView::Deleting { failure: None }`. Add
  the `Some(_)` case with `ui.session_deleting_help(true)`. That sentence ends with its own period, so none is added.
  Hosts and the attention list still show the reason (R-4S0RT).
- `draw` in `session_pane/hook_band.rs`: the first sentence becomes "Conversation tracking isn't turned on for this
  session." The second stays. The hover help of "Don't show again" becomes "Don't show this hint, or the setup offer
  when launching this agent, again".
- Not built: a Retry button on the card, or a separate dismissal for the hint.
- Tests: beside `a_cached_session_card_explains_deletion_in_progress`, a failed deletion shows the sentence that names
  Hosts, for a sandbox and a container. `hook_setup_hint_follows_the_reported_run_without_a_settings_read` asserts the
  hint's words; update it and check the button's help.
- Binding rules: R-4S0RT, R-HH78C, R-08DR0, R-DWXAQ, R-3D40R, R-SF10P, R-XCQ5R, R-RNA6K.

### PR 2: the rail's version stays isolated

- `state_words` returns a `String`, and `avatar` in `session_list/host_rail.rs` adds it to the host's sentence as the
  app's own words. Let `state_words` take the `HostSentence` that `identity` starts, and return it with its words added.
- `phase::hover` in `hosts/identity/phase.rs` builds a proper sentence and returns only its flat text. Let it take a
  `HostSentence` and return it with the hover words added. It has two callers: `state_words`, and `phase_status` in
  `hosts.rs`, which passes a new sentence and shows it with `HoverHelp::sentence(..).beside()`.
- The visible and spoken words do not change; add no protocol versions to them. Tests that compare strings compare the
  sentence's accessible name.
- Tests: extend `a_rail_tooltip_keeps_its_host_values_in_separate_isolates` in `host_rail/tests.rs` with a too-new host
  whose version holds right-to-left letters, connected and refused for its protocol. Each version is in an isolate of
  its own. The same for a too-new host's row in Hosts.
- Binding rules: R-N9C6S, R-V21EK, R-95RYK, R-07RYQ, R-15A3P, R-TNNA4, R-7M61P.

### PR 3: five small sidebar fixes

- **Rename.** `RenameEditor`'s render in `session_list/rename.rs` ends with `frame` or `frame.without_body()`. With a
  body, call `DialogFrame::scroll_stop` with a name: "Rename details", or "New group details" for a new group. The same
  editor serves a session, a group and a new group, so all three get it. The body holds only text, so the stop is always
  there while the body is. Tests in `session_list/rename/tests.rs`: with a refusal shown, Tab goes Close, title, body,
  Cancel, Save and wraps, and Page Down in a short window scrolls the body. Without a body, the existing test stays. If
  the body goes while its stop holds focus, focus stays in the dialog (R-KR9GC).
- **Spinner.** `any_spinner` in `SessionList::render` (`session_list.rs`) is a second copy of `header_spins` in
  `session_pane/header.rs` that lacks the Restart. Move `header_spins`'s body beside `waited_seconds` in
  `session_list/outcome.rs`, and let both use it. The list keeps its own extra case, a Delete in flight. Correct the
  comments that name only a Replace: the `spinner` field, the pass over the listing, and `session_list/row.rs`. Test: a
  Restart that has waited two seconds, with nothing else busy, changes the row's spinner step.
- **Escape.** `catch_escape` in `session_list/pin_drag.rs` gets the window in its listener and calls
  `focus::note_closing(true, window, cx)` when it cancelled a drag, as `catch_sweep_escape` below it does. Extend
  `the_escape_that_ends_a_drag_goes_no_further` with a held repeat, as `shift_drag_tests.rs` sends one: the marks stay,
  and a fresh Escape clears them.
- **Rail button.** `foot` in `session_list/host_rail.rs` knows the state it drew. Its click passes the opposite of that
  to `toggle_rail`, which hands it to `Expansion`. `Expansion::toggle` takes the wanted state instead of reading `shown`
  at the press. Rename both after what they now do. `Expansion` starts a new UI session's write from the stored value,
  not from the opposite of the wanted one, so a failed save falls back to the right width. Test in
  `host_rail/expansion/tests.rs`: a refused save followed by a press before the next frame saves what the label said,
  and two presses before a frame ask for the same.
- **Sign-in words.** `state_words` (PR 2's shape) in `session_list/host_rail/status.rs` replaces the phase with the
  sign-in words. Do that only for the two phases named under the planner's choices; otherwise append them right after
  the phase, before the work going on. The amber key and the attention list stay as they are. Test as a pure function:
  connected, connected with an older Farhelm, unreachable and managed by another Farhelm, each with a question open; and
  the two phases that are about sign-in, whose words are not doubled.
- **Comments.** Correct those that repeat the old order or words, and cite R-SA17S instead of quoting its order:
  `components/dialog.rs`, `components/tests/dialog.rs`, and the docs in `rename.rs`, `status.rs` and `expansion.rs`.
- Binding rules: R-SA17S, R-XTJN0 and R-7PYY6 (changed), R-2ZY9Q, R-CGSJ0, R-XNTH2, R-AE8SZ, R-HT9A2, R-KR9GC, R-EQEC0,
  R-NNG26, R-A06TZ, R-W4PPP, R-KNSJK, R-N3XXK, R-4WWSV, R-REG31, R-6V6DF, R-14JB5, R-DT3YT, R-G9KB0, R-JNBM8, R-2G9MF,
  R-WTXW1, R-CF9KE, R-8E8QE, R-TNNA4, R-GN80N, R-9ZQ3Y.

### PR 4: Suspend on the recovery card

- `card::draw` in `session_pane/card.rs` pushes `outcome::pane_line` alone. The header combines that line with
  `outcome::recovery` through `outcome::with_recovery`.
- `recovery` needs mutable access that `card::draw` does not have. Build the button in `SessionPane::render`
  (`session_pane.rs`), where `card::Drawn` is made and `launcher_wait` is read for the same reason. Use its own surface
  name, "session-card". Add it to `card::Drawn` as `recovery: Option<Button>`, and wrap the line with it.
- `recovery` already decides when to offer Suspend, checks again at the press, and clears. Nothing of that changes.
- Update the module docs of `session_list/outcome.rs`, which place the button on the row and the header only, those of
  `card.rs`, which name the card's Tab stops, and the golden in `goldens/session_pane.rs` that builds a `card::Drawn`.
- Tests in `session_pane/card_tests.rs`: with the marker for incomplete cleanup and with the one for a failed Suspend,
  the card shows the message and one Suspend button, which starts the activity check and never sends another Stop. An
  ordinary refused Stop shows no button. With the button's question open, the session's header shows no second line.
- Binding rules: R-CCZG5 and R-VFSWX (changed), R-ZW3YM, R-2DFP2, R-QNYE5, R-08Z5Q, R-N0VYH, R-JNWNQ, R-KJ5VF, R-FYHV7.

### PR 5: a confirmed Stop is sent

- `Frozen` in `session_list/stop.rs` gains `host: i64`, set in `question` from the row. `send` and `plain_allowed` take
  that host and ask `environment::stop_disposition(host, collections)` without looking for the row. `begin` passes the
  shown row's host. `Target::stop_exclusion` in `session_list/bulk.rs` is the precedent.
- The check itself stays: a host whose provider or registry entry no longer allows a plain Stop still refuses, with
  today's note on the session. The guards stay those of the row the question was drawn from.
- Only the centered question can outlive its row. Ask that form with the existing `prompt::ask_fallible`, whose Confirm
  keeps the question open until it is told how the action went. `send` returns the reason when it sends nothing, and
  Confirm hands it to the question; otherwise the question closes as soon as the request is on its way. It does not wait
  for the reply. `ask_about_row` in `session_list/menu.rs` chooses the form for Stop, Delete and Replace, so let its
  caller say how the centered form is asked. The form beside the row and the header's question stay ordinary, since
  `prompt` refuses a fallible answer there.
- Correct the docs of `plain_allowed`, which give a filtered row as the reason why bulk Stop checks separately, and of
  `Frozen`, which now also holds the host.
- The only other direct caller of `send` is a test in `launcher/restart_with_tests.rs`.
- Not built: anything for Delete, Replace or Restart, whose sends do not look for the row.
- Tests: beside `plain_stop_rechecks_the_host_after_confirmation`, a centered Stop question whose row leaves the
  filtered listing sends one Stop with the frozen guards when confirmed. The same with the host turned into one that
  needs Stop and suspend sends nothing, and the question stays up and shows why; Cancel then closes it. Beside a row, a
  refused Stop closes the question and leaves its note on the row, as today.
- Binding rules: R-M9ES0 (changed), R-08Z5Q, R-0GZCQ, R-97RYH, R-FYHV7, R-5939G, R-9BG71, R-MSEN9, R-5Y41Z, R-GYPW2,
  R-X70QV, R-VMEW7, R-HJR7J, R-45WFZ, R-2805S.

### PR 6: a hidden row's question shows at the open session

- `shown` in `session_list/replace_yolo.rs` decides where a question shows. It has the opposite case already: a header
  question shows on the row while its session is not open. Add the missing one: a question asked on a row shows on the
  header or the card while its session is open and the sidebar does not draw its row. It must never show twice, and
  never nowhere while its session is open.
- `SessionList` answers whether it draws a row, from what it already holds: `entries`, which leaves out filtered rows
  and collapsed groups, and `hosts_shown`. The store having the row says nothing, since it also keeps an open session
  that the list leaves out (R-3WZXD). The pane reaches the list through `window_list` in `session_list.rs`, and passes
  the answer to `header_question` and to the card, which only ask `shown`. The list itself never asks: a row it draws is
  listed. Keep no second copy of the answer (R-H800G).
- `header_question` and the card draw such a question as they draw their own. The answers, their guards and what they
  send do not change. A question from a bulk Restart/Replace is asked on its row and takes the same route.
- Add `"R-E517W"` to `implements_rules` in `session_pane/CONTRACT.md`, since the pane now draws a row's question.
- Rewrite the module docs' "Where", the docs of `Surface` and `shown`, and the closing NOTE, which says that such a
  question waits unseen. That stays true only for a session that is not open. Correct the same description in
  `docs/gpui/parity/sidebar-and-session-view.md`, and in the docs of `header_lines` (`header.rs`) and `card.rs`.
- Focus. Every place draws the same question with the same focus handles, so a question that leaves its row keeps focus
  with no code of its own. On the way back the row may be outside the list's view, where the list does not draw it, and
  focus would go home to the terminal. If an answer holds focus then, have the list scroll the row into view before it
  lays out its rows, with the reveal that `take_reveal` already counts. Without focus in the question the list does not
  scroll. Neither case moves focus, and neither applies when the user opens another session.
- Escape and Cancel stay as they are for this question: focus returns to where it was before the question opened, or to
  the terminal when that control is no longer drawn, such as the hidden row's menu button (R-DK175, R-S0XCJ). R-M8STH
  sends Escape to the terminal for the questions that hang from the header's buttons. The approval question after them
  is an inline one, whose Escape returns focus like any answer, also when it was asked from the header (`ask_inline` in
  `prompt.rs`). This plan moves it and leaves that alone.
- The list updates `entries` while it draws. By reading, the sidebar is laid out before the pane and neither is cached,
  so the pane sees this frame's `entries`; the first test checks it. If that fails, settle where the question shows
  before either view draws. Never repair focus afterwards or defer a focus move (R-MGT79, R-RW94D, R-J71VR).
- Tests in `session_list/lifecycle_tests.rs`, with a question asked from the open session's row: a filter that leaves
  the row out moves it to the header, and clearing the filter moves it back; the same for a collapsed group and for
  Hosts; each answer given in the header, the guarded one included, sends the frozen Replace once; Escape and Cancel
  there return focus to the terminal when the row's menu button held it before; with Cancel focused in the header,
  opening another session focuses that session's terminal; exactly one question is drawn in every step; the move takes
  no focus from another control; with Cancel focused on the row, a pushed status change that filters the row out leaves
  Cancel focused in the header, and Enter cancels and sends nothing to the terminal; with Cancel focused in the header,
  a pushed status change that lists the row again far outside the list's view scrolls it into view with Cancel still
  focused, and without focus in the question the list keeps its scroll position; a question that arrives while its row
  is already hidden takes focus only if the user has not moved on; with the recovery card shown, the question is on the
  card; a row that is only scrolled away keeps it.
- Binding rules: R-1QBY8, R-E517W, R-WCVME and R-GR8HA (changed), R-KB8RG, R-DK175, R-M8STH, R-CAC7H, R-7XZJY, R-WA74T,
  R-8E0C9, R-V4P1S, R-CYFE7, R-2TZ5M, R-V6G9Y, R-FYHV7, R-DEXZZ, R-G9KB0, R-45WFZ, R-4F46F, R-1AA63, R-ZQ9X6, R-DJG9G,
  R-S0XCJ, R-MGT79, R-RW94D, R-J71VR, R-M29V6, R-W7PNN, R-3WZXD, R-4J40Y, R-KFDYW, R-Z0QZC, R-Q4HRN.

## PR stack

| # | Bookmark                   | Findings                                                                                                                                                                                            | Rough size | Rule files edited                                                                                                                                                                            |
| - | -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-true-card-words`       | `trailing-hook-band-copy-misstates-opt-in-and-suppression`, `deletion-failed-card-names-missing-retry`                                                                                              | 40 lines   | `CONTRACT/session-view.md` (`enforced_by` only)                                                                                                                                              |
| 2 | `02-rail-version-isolated` | `rail-tooltip-drops-build-string-isolation`                                                                                                                                                         | 65 lines   | none                                                                                                                                                                                         |
| 3 | `03-sidebar-small-fixes`   | `trailing-rename-body-no-scroll-stop`, `slow-restart-row-spinner-frozen`, `held-escape-after-drag-clears-marks`, `rail-toggle-saves-opposite-of-label`, `avatar-sign-in-words-hide-connected-phase` | 145 lines  | `CONTRACT/sessions-lifecycle.md`, `CONTRACT/session-list.md`, `CONTRACT/sessions-restart.md` (`enforced_by` only), `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`                    |
| 4 | `04-card-suspend`          | `trailing-recovery-card-omits-suspend-button`                                                                                                                                                       | 50 lines   | `CONTRACT/environments-sandbox-sessions.md`, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`                                                                                           |
| 5 | `05-stop-is-sent`          | `stop-confirm-silent-when-filter-hides-row`                                                                                                                                                         | 80 lines   | `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`                                                                                                                                        |
| 6 | `06-hidden-row-question`   | `hidden-row-yolo-question-disables-header`                                                                                                                                                          | 120 lines  | `CONTRACT/launch-agent-options.md`, `CONTRACT/session-list.md`, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` (manifest only) |

PR 2 comes before PR 3 because both change the rail's status words. PRs 3, 4 and 6 also add to `spec-lore/HISTORY.md`.
PR 5 is larger than its estimate because a refusal stays in the question, and PR 6 because of its tests.

## Dependencies

None.

Shared text and code, with no order needed. Start from what is on main then, add only this plan's change, and keep the
other plan's words:

- `tab-closes-ask-and-report`, PR 8, shows shell tabs beside the recovery card, and the lines under the top row while
  such a tab is shown. It edits `session_pane.rs`, `card.rs`, `header.rs` and the docs of `Surface::Card`. PRs 4 and 6
  work in either order, because the header and the card each keep drawing the same line, button and question.
- `bulk-actions-cover-what-you-see` leaves a line on the row when a confirmed action finds the session busy (`stop.rs`;
  PR 5's `send` then returns the same reason to the question), adds a "Not saved" line to Rename, and changes what
  `recovery` in `outcome.rs` hands on when its question did not open.
- `always-ask-before-hidden-loss` adds Replace's own question for open tabs, before the one PR 6 moves.
- `trust-stays-with-its-machine` edits `guarded_create` in `replace_yolo.rs`.
- `settings-links-at-control` moves the tracking hint's Settings button and adds a link to the unavailable card.
- `accept-six-edge-cases` adds to the module docs of `stop.rs`.
- `rules-hosts-and-app` narrows R-15A3P, the rule for a newer host's hover help, to what the app says today, and edits a
  test comment that PR 2 may touch.
- `containers-leave-nothing-behind` and `recipes-and-containers-settings` edit `phase.rs`.
- `deletes-finish-or-say-why` changes R-FYHV7, which this plan only honors.
- Plans written at the same time as this one: `replies-match-session-changes` changes what the answers in
  `replace_yolo.rs` check and send, rewrites R-WCVME for all three answers, and adds a line to the new group dialog,
  which PR 3's stop then covers. `host-settings-keep-edits` changes other words of the unavailable card and of
  `phase.rs`. `launcher-environments-explain` changes how hosts are named in `rename.rs`, `unavailable.rs` and
  `replace_yolo.rs`. `screen-readers-reach-controls` adds the unavailable state to shared controls and edits Rename's
  tests. `screen-readers-hear-changes` turns the text of some lines in `session_pane.rs` and `session_list.rs` into
  sentences.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/session-pane-cards-offer-help`: after claiming the plan, find its directory with
`cargo xtask records path plan/session-pane-cards-offer-help`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/session-pane-cards-offer-help/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-session-pane-cards-offer-help-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-HT9A2, R-NNG26, R-F876Z, R-EQEC0, R-29D8Z, R-XRY0V, R-W077Z, R-SPGRC: when Rename has a body, what it holds, and who
  shares the dialog.
- R-FSJA7, R-KR9GC: Tab and focus stay in the dialog, also when the body goes.
- R-A06TZ, R-W4PPP, R-KNSJK, R-HHRNV, R-2ZY9Q, R-GN61V, R-4QMTF, R-N004A: every scrollable region is reachable by
  keyboard, with one kind of scroll stop.
- R-N3XXK, R-4WWSV, R-4WW0S, R-2VNK1: a slow Restart or Replace shows a spinner on the row, the header and the card.
- R-REG31, R-6V6DF, R-14JB5, R-CGSJ0, R-XNTH2, R-AE8SZ: only the held key is ignored; a fresh Escape in the list clears
  the marks.
- R-DT3YT, R-G9KB0, R-5NHH8, R-NX2GG: a control acts on what it showed.
- R-JNBM8, R-2G9MF, R-WTXW1, R-S9E1X: the rail button's names, its shared preference, and its silent failed save.
- R-CF9KE, R-8E8QE, R-TNNA4, R-X5SGW, R-13RXQ, R-A3JGM: the avatar always says its connection state.
- R-GN80N, R-9ZQ3Y: the amber key, and sign-in first in the attention list only.
- R-N9C6S, R-V21EK, R-95RYK, R-07RYQ, R-7KPFS, R-BN9KY: host text meets the app's words only in a host sentence.
- R-15A3P, R-7M61P: the words for a newer host and for a failed refresh stay.
- R-4S0RT, R-HH78C, R-C2J4H, R-48XTJ: a failed deletion waits for Retry in Hosts.
- R-08DR0, R-WHJ9X: one calm card for an unreachable host.
- R-DWXAQ, R-3D40R, R-SF10P, R-XCQ5R, R-RNA6K: when the tracking hint shows, and its one shared dismissal per agent.
- R-ZW3YM, R-2DFP2, R-S4T8H, R-2ASCV, R-CA47T, R-A8JR4, R-KE5VJ, R-C6P0Z, R-C5FE4, R-DYVAN: the recovery card's own
  offers, its explanation, and Enter on the card doing nothing.
- R-QNYE5, R-87FAP: a deadline notice gets no recovery button, and a bulk refusal stays on its row.
- R-08Z5Q, R-5Y41Z, R-S63QS, R-5Z5D9: one availability decision per action, a host check before every plain Stop, and
  nothing queued for an unreachable host.
- R-N0VYH, R-JNWNQ: Suspend checks activity afresh, and Stop and suspend says what it freezes.
- R-5939G, R-9BG71, R-MSEN9, R-C8037, R-94YRK, R-RDWSH: a Stop carries the guards of the row the user saw.
- R-0GZCQ, R-97RYH, R-FYHV7, R-DEXZZ, R-GYPW2, R-X70QV, R-VMEW7, R-HJR7J, R-2805S: no action is lost silently, and an
  open question holds the session's others.
- R-V6G9Y, R-M29V6, R-W7PNN, R-Y0FQK, R-YA7TT, R-NDFEJ, R-CYFE7, R-2TZ5M, R-JW1F1, R-W3WBW, R-6DWQA: the question's
  answers, what they send, and that nothing starts without one.
- R-45WFZ, R-4F46F, R-0WP18, R-KB8RG, R-DK175, R-M8STH, R-1AA63, R-DJG9G, R-8E0C9, R-V4P1S, R-ZQ9X6, R-S0XCJ, R-CAC7H:
  an answer waits until it is on screen, only the user moves focus, and focus follows the control that holds it.
- R-KJ5VF: the same operation behaves the same on every surface.
- R-Z0QZC, R-KFDYW, R-G9MQX, R-MQ0PF, R-Q4HRN, R-3WZXD, R-4J40Y, R-Q2579, R-JB20V, R-7XZJY, R-WA74T: a hidden row
  changes neither the open session nor its terminal, and the store may hold a session the list leaves out.
- R-PKGSY, R-HD5JQ: notices sit between the top row and the terminal.
- R-H800G, R-6A4K7: no private copies of shared state, and no redraw requested while drawing.
- R-MGT79, R-RW94D, R-J71VR: only the focus coordinator moves focus, and nothing defers a focus move.

### Must change

**R-SA17S**, `CONTRACT/sessions-lifecycle.md`, PR 3. Follows from the outcome, which names this rule.

- Current summary: "Rename editor Tab order is Close, title, Cancel, Save; focus starts in the title field; Close
  behaves like Cancel."
- Proposed summary: "Rename editor Tab order is Close, title, the body when it shows, Cancel, Save; focus starts in the
  title field; Close behaves like Cancel."
- Current detail: "Close uses the same cancellation and busy-state rules as Cancel."
- Proposed detail: "The body (R-HT9A2) holds only text, so while it shows it is one tab stop of its own, and the arrow
  and page keys scroll it (R-A06TZ). Close uses the same cancellation and busy-state rules as Cancel."

**R-XTJN0**, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, PR 3. Follows from the outcome. The detail stays.

- Current summary: "In naming dialogs the field and Close are laid out in reversed child order, so Close is drawn at the
  field's right and the keyboard keeps its Close-first traversal (Close, field, Cancel, Save)."
- Proposed summary: "In naming dialogs the field and Close are laid out in reversed child order, so Close is drawn at
  the field's right and the keyboard keeps its Close-first traversal (Close, field, the body when it shows, Cancel,
  Save)."

**R-7PYY6**, `CONTRACT/session-list.md`, PR 3. Follows from the outcome. The rule has no detail text, and gets none.

- Current summary: "Escape, interrupted pointer capture, or release outside a valid drop area cancels a drag."
- Proposed summary: "Escape, interrupted pointer capture, or release outside a valid drop area cancels a drag; still
  holding that Escape does nothing more, so marks stay."

**R-CCZG5**, `CONTRACT/environments-sandbox-sessions.md`, PR 4. Follows from the outcome. The summary stays, and so does
the rest of the detail.

- Current sentence: "The row and the banner below the open session's header offer Suspend alongside it."
- Proposed sentence: "The row offers Suspend alongside it, and so does the open session: in the banner below its header,
  or on the interrupted or missing-terminal card that shows the message in the banner's place (R-2DFP2, R-ZW3YM)."

**R-VFSWX**, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 4. Follows from the outcome. The summary stays,
and so does the rest of the detail.

- Current sentence: "Both suppress the Stop prefix and offer Suspend with a fresh activity check in the row and
  open-session header banner."
- Proposed sentence: "Both suppress the Stop prefix and offer Suspend with a fresh activity check in the row and in the
  open session's pane: its header banner, or the recovery card while that stands in for the banner."

**R-1QBY8**, `CONTRACT/launch-agent-options.md`, PR 6. Follows from the outcome. The question is asked as often as today
and nothing starts without the user's answer; only the place it shows changes.

- Current summary: "The GUI answers a YOLO refusal with a prominent confirmation at the starting control, naming the
  host and explaining the classification."
- Proposed summary: "The GUI answers a YOLO refusal with a prominent confirmation at the starting control, naming the
  host and explaining the classification. A plain Replace's question can move between the session's row and the open
  session (cases in detail)."
- Current detail: "The confirmation is shown with the control or surface that started the launch, scrolled into view,
  names the host and explains the launch's classification. A saved YOLO permission, an agent whose supported choices all
  count as YOLO, unverified custom flags, and a command asserted to be YOLO each get an explanation. Farhelm retries
  with the override only when the user confirms."
- Proposed detail: the same text, followed by a new paragraph: "A plain Replace's question has one place at a time.
  While the session is not open, that place is the session's row, whichever control asked, so the question is in view
  only while the sidebar lists that row. While the session is open, a question asked from its top or its recovery card
  stays there, and one asked on the row shows on the row while the sidebar lists it, and otherwise at the top of the
  open session or on its recovery card (for example, a filter leaves the row out, its group is collapsed, or Hosts is
  open). A row that is only scrolled away keeps its question. When the question moves, it takes focus from no other
  control. An answer that holds focus keeps it and stays in view (R-ZQ9X6), unless what the user did to move it puts
  focus elsewhere, as opening another session does (R-CAC7H)."

**R-E517W**, `CONTRACT/session-list.md`, PR 6. Follows from the outcome.

- Current summary: "Restart/Replace rows show the ordinary progress and refusals, a Replace's YOLO question asks on its
  row, and a keyboard press moves focus to the marked count."
- Proposed summary: "Restart/Replace rows show the ordinary progress and refusals, a Replace's YOLO question asks on its
  row (the open session's moves as R-1QBY8 says while that row is not listed), and a keyboard press moves focus to the
  marked count."

**R-M9ES0**, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 5. Follows from the outcome. The summary stays,
and so does the rest of the detail.

- Current sentence: "Recheck before sending, including after a question, without converting a plain Stop click into
  consent to suspend."
- Proposed sentence: "Recheck before sending, including after a question, without converting a plain Stop click into
  consent to suspend. Check the host captured with the question, so a confirmed Stop is still sent when a filter has
  hidden the session's row meanwhile. If that check refuses the Stop, a question asked from the session's row and
  centered in the window stays up with the reason. Any other question closes and leaves the reason on the session."

**R-WCVME**, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 6. Follows from the outcome. It says no more than
the app does today: the open session stays available while a filter hides its row. The rule has no detail text. If
`replies-match-session-changes` has landed, put only the new words for "the source leaves the listing" into its text.

- Current summary: "If, before the YOLO answer, the source leaves the listing, moves to another host or its saved launch
  changes, the desktop sends no guarded Replace and records the note asking the user to choose Replace again."
- Proposed summary: "If, before the YOLO answer, the helm no longer lists or carries the source (a filter alone does not
  remove the open session, R-4J40Y), the source moves to another host or its saved launch changes, the desktop sends no
  guarded Replace and records the note asking the user to choose Replace again."

**R-GR8HA**, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 6. Follows from the outcome. It matches what the
app does today. The rule has no detail text.

- Current summary: "The guarded Replace answer reads the source's title and directory from the current listing when
  answered: a concurrent rename can carry over, and the directory stays fixed for that session."
- Proposed summary: "The guarded Replace answer reads the source's title and directory from the session's current entry
  when answered, also while a filter leaves the open session's row out (R-4J40Y): a concurrent rename can carry over,
  and the directory stays fixed for that session."
- Its heading becomes "The guarded Replace reads the session's current entry".

Each changed rule's `enforced_by` gains the new test that covers it, R-N3XXK's gains the row spinner test and R-08DR0's
the failed-deletion test. PR 6 records in `spec-lore/HISTORY.md` that on 2026-12-24 the maintainer's decision on
`hidden-row-yolo-question-disables-header` let a row's question show at the open session (R-1QBY8, R-E517W). PR 3
records the one on `trailing-rename-body-no-scroll-stop` for R-SA17S and the one on
`held-escape-after-drag-clears-marks` for R-7PYY6, and PR 4 the one on `trailing-recovery-card-omits-suspend-button` for
R-CCZG5.

### Concerns

- R-3BX7G (supervisor wire): no. Only desktop app code changes, and it sends the requests it sends today.
- R-6D400 (terminal and agent host wire): no. Nothing between the supervisor and its hosts changes.
- R-RDJKN (release site and web): no. Nothing fetched or published changes.
- R-ZM4W8 (persisted state): no. The rail's preference and the hint's dismissal keep their fields and meaning.
- R-QMPWJ (running sessions): no. No input from a running session is read differently.
- R-C5698 (installer and updater layout): no.
- An older or newer component sees a different message, version, stored format, meaning or default: no.
- What survives a restart, or what a running session needs after an update: no.
- Installer or updater layout, Mac bundle, or release site: no.
- The commands agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: yes, in reach. PR 5 sends a Stop the
  user confirmed and that was dropped before, with the same guards and host check. PR 6 shows an approval question in a
  second place, with the same answers. Neither asks less often or sends anything unasked.
- A per-harness or per-provider branch outside its place: no. The deletion words come from the provider's existing text.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 250e81).
>
> ### What is done
>
> This plan fixes eleven review findings about the texts, cards and questions around a session, and about a few presses
> and keys in the sidebar. Everything is built, tested and reviewed, in six draft pull requests,
> [#6600](https://github.com/scode/farhelm/pull/6600/changes) to
> [#6605](https://github.com/scode/farhelm/pull/6605/changes). A finished draft of the delivery report is in the notes
> of the plan's record (`plan/session-pane-cards-offer-help`).
>
> One step is left that this run can't do itself: the review of the wording.
>
> ### Question: how should the wording review be settled?
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> These are the texts that change. On 2026-12-24 you decided that every message that says something untrue, or gives
> advice that can't work, gets the smallest correction that makes it true.
>
> - **The hint about conversation tracking**, before: "Farhelm couldn't track this session's conversation
>   automatically." Now: "Conversation tracking isn't turned on for this session." Its second sentence stays.
> - **The hover help of that hint's "Don't show again"**, before: "Don't show this reminder again for this agent". Now:
>   "Don't show this hint, or the setup offer when launching this agent, again".
> - **The card over a session whose sandbox or container could not be deleted** named a Retry button that isn't on it.
>   Now: "Deleting this session's sandbox failed, so its actions are unavailable. Open Hosts to retry deleting it." The
>   app already uses this sentence as the reason on the session's unavailable buttons. For a container it says
>   "container".
> - **The hover help of a host on the host rail** while it waits for a sign-in, before: "Waiting for sign-in". Now the
>   connection state stands in front of it, for example "Connected; waiting for sign-in".
> - **The Stop question in the middle of the window** now stays open when the Stop can't be sent, and shows the reason.
>   The reasons reuse words the app already has, for example "Not started: another operation was in progress. Try
>   again." One is new and should almost never show: "Farhelm couldn't send the Stop."
> - **For screen readers only**: in the Rename and New group dialogs, the text that can appear below the name field,
>   such as the reason a rename was refused, can now be reached with Tab. It is announced as "Rename details" or "New
>   group details". It had no name before.
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `888a4013343d4aadd6892b1a234889ef4f04387d..af0346ee7ec236407f99e27747b04a3e284b90ce`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. It needs
>    nothing from you while that machine is signed in, and one sign-in to Antigravity otherwise.
> 2. **Accept the texts as they are, for this plan only.** The next agent delivers without the review, and the report
>    says so. The risk is small: the texts are short, and most of them reuse words the app already has.
>
> If no machine is signed in and that can't change soon, take the second.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`888a401334..af0346ee7e`, #6600 to #6605). Its findings follow in full. The list below says which to take. Keep the
meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Take these findings as written: the first (the hover help of "Don't show again"), the third ("Not stopped:" in front
  of the busy reason) and the eighth (a card about a failed deletion must not have a heading that says the host is being
  deleted). For the eighth, use the words that Hosts already has for a failed deletion, if it has any, instead of
  "Delete failed". Change only the card, not the cause shown on the session's row.
- Don't take the second. The plan settled both sentences of the hint, and they are true: a Restart becomes available as
  soon as Farhelm learns the conversation, which can still happen.
- Fourth finding: "Farhelm couldn't send the stop request, so this session wasn't stopped." Leave out the advice to try
  again, because this message is for cases where trying again doesn't help.
- Fifth and sixth finding: change only what the question in the middle of the window shows. The note on the session's
  row and the hover help stay as they are. The two texts are "This session wasn't stopped. Close this dialog and use
  Stop and suspend instead." and "This session wasn't stopped, because Farhelm can't tell whether it runs in a billed
  sandbox. Close this dialog and check Hosts."
- Seventh finding: only add the missing period, in the question only.
- Correct the changelog drafts that the review lists: "navigation rail" instead of "host rail", "setup prompt" instead
  of "setup offer", and plain words for the Stop question.
- These changes come from the review, so they need no second one.
- Update the tests and reference pictures that repeat the old sentences, and say in the report that the review ran at
  landing's request and what it changed.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Conversation tracking hint — "Don't show again" tooltip**

- **Location**: `crates/gui/farhelm-gui/src/session_pane/hook_band.rs:167`
  (`Session pane -> Conversation tracking hint -> Don't show again button tooltip`)
- **Before**: `"Don't show this hint, or the setup offer when launching this agent, again"`
- **After**:
  `"Hide this hint and the session launcher's setup prompt for this agent. You can turn them back on in Settings."`
- **Why**: Awkward split phrasing with a stranded trailing `, again` separated from `"Don't show"` by a comma-bounded
  clause; `"setup offer"` is spec wording (`R-XCQ5R`, `R-DWXAQ`) rather than plain user-facing copy, and `"Hide ..."`
  avoids echoing the `"Don't show again"` button label while using the settled term `session launcher` and matching the
  launcher's `"Don't ask again"` tooltip (`hook_question.rs:321`) and `trust_band` (`agent_trust.rs:361`)
  (`spec: R-DWXAQ`).

2. **Conversation tracking hint — banner copy**

- **Location**: `crates/gui/farhelm-gui/src/session_pane/hook_band.rs:211-212`
  (`Session pane -> Conversation tracking hint`)
- **Before**:
  `"Conversation tracking isn't turned on for this session. Restart won't be available until Farhelm knows which conversation to resume."`
- **After**:
  `"Conversation tracking wasn't set up for this session. Restart isn't available unless Farhelm knows which conversation to resume. Turning it on in Settings applies to new sessions."`
- **Why**: Surface accuracy across states: the hint shows whenever `persistent_hook_setup` is `NotRequested` and
  `restart_offer == NotCaptured` (including after the user flips the switch on in Settings and returns to this session,
  or when pre-existing hook files remain on disk); `"isn't turned on for this session"` plus `"until"` and a `Settings`
  button falsely implies that turning the switch on enables Restart for _this_ running session or that Farhelm is merely
  waiting to learn the conversation (`spec: R-SF10P`, `R-DWXAQ`).

3. **Centered Stop dialog — busy refusal lead-in**

- **Location**: `crates/gui/farhelm-gui/src/session_list/stop.rs:320`
  (`Session list -> Centered Stop session dialog -> busy error`)
- **Before**: `"Not started: another operation was in progress. Try again."`
- **After**: `"Not stopped: another operation was in progress. Try again."`
- **Why**: Surface accuracy and busy-refusal rule: `"Not started"` on a **Stop session** dialog reads like a failed
  launch instead of telling the user the session wasn't stopped, violating the rule that the lead-in names what did not
  happen (`spec: R-NFHE1`, `R-M9ES0`).

4. **Centered Stop dialog — unsendable Stop error**

- **Location**: `crates/gui/farhelm-gui/src/session_list/stop.rs:330`
  (`Session list -> Centered Stop session dialog -> send failure`)
- **Before**: `"Farhelm couldn't send the Stop."`
- **After**:
  `"Farhelm couldn't send the stop request, so this session wasn't stopped. Close this dialog and try again."`
- **Why**: Robotic capitalized `"the Stop"`, and omits both that the session wasn't stopped (agent/tabs untouched) and
  what to do next (`spec: R-M9ES0`).

5. **Centered Stop dialog — host now requires Stop and suspend**

- **Location**: `crates/gui/farhelm-gui/src/session_list/stop.rs:344`
  (`Session list -> Centered Stop session dialog -> Stop and suspend required`)
- **Before**: `"Use Stop and suspend for this session."`
- **After**: `"This session wasn't stopped. Close this dialog and use Stop and suspend instead."` (for the dialog; use
  `"This session wasn't stopped. Use Stop and suspend instead."` for the row note so the row doesn't mention a dialog)
- **Why**: After clicking **Confirm stop**, saying only `"Use Stop and suspend for this session."` leaves unclear
  whether the session is still running and doesn't tell the user to close this plain-Stop dialog (which has no **Stop
  and suspend** button) before using **Stop and suspend** (`spec: R-M9ES0`).

6. **Centered Stop dialog — unresolved host refusal**

- **Location**: `crates/gui/farhelm-gui/src/session_list/stop.rs:345`
  (`Session list -> Centered Stop session dialog -> unresolved host error`)
- **Before**:
  `"Farhelm can't tell whether this session runs in a billed sandbox. Check Hosts before stopping the session."`
- **After**:
  `"This session wasn't stopped — Farhelm can't tell whether it runs in a billed sandbox. Close this dialog and check Hosts before trying again."`
  (for the dialog only; keep `STOP_UNRESOLVED` unchanged on the disabled button tooltip and row note)
- **Why**: Surface accuracy in a modal dialog after clicking **Confirm stop**: reusing the disabled-button tooltip
  verbatim doesn't explicitly state that the session wasn't stopped and doesn't mention closing the modal to open Hosts
  (`spec: R-M9ES0`).

7. **Centered Stop dialog — environment deleting in progress**

- **Location**: `crates/gui/farhelm-gui/src/session_list/stop.rs:319`
  (`Session list -> Centered Stop session dialog -> environment deleting error`)
- **Before**: `"This session's sandbox is being deleted, so its actions are unavailable"` (and `"container"` variant)
- **After**: `"This session's sandbox is being deleted, so you don't need to stop it. You can close this dialog."` (and
  `"container"` variant; or at minimum append `"."` as `unavailable.rs:366` does if reusing
  `session_deleting_help(false)`)
- **Why**: Composed-string hygiene and clarity: `session_deleting_help(false)` is a period-less hover tooltip (unlike
  every sibling dialog error), and telling the user they can close the dialog gives a clear next step without falsely
  claiming the agent still runs (the supervisor is already sealed).

8. **Unavailable session card — failed environment deletion heading mismatch**

- **Location**: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:369-372`
  (`Session pane -> Unavailable session card -> failed sandbox/container deletion`)
- **Before**: Heading `"Session unavailable — host being deleted"` above
  `"Deleting this session's sandbox failed, so its actions are unavailable. Open Hosts to retry deleting it."` (and
  `"container"` variant)
- **After**: Set `cause: "Delete failed"` so the heading reads `"Session unavailable — delete failed"` above the
  existing explanation
- **Why**: Surface accuracy: `environment_notice` updated the card's explanation for
  `HostStateView::Deleting { failure: Some(_) }` without overriding `cause` from `status::cause`
  (`"Host being deleted"`), so the heading contradicts the explanation right below it (`spec: R-08DR0`, `R-4S0RT`).

### Checked and clean

- **Failed-deletion card explanation** (`crates/gui/farhelm-gui/src/environment_ui.rs:1312-1319`, surfaced by
  `unavailable.rs:370`):
  `"Deleting this session's sandbox failed, so its actions are unavailable. Open Hosts to retry deleting it."` (and
  `"container"` variant) — plain, accurate on both providers, and no longer names a missing Retry button.
- **Navigation rail avatar hover help** (`crates/gui/farhelm-gui/src/session_list/host_rail/status.rs:115-133`):
  `"Connected; waiting for sign-in"` (and other phases, plus non-duplicated `"Waiting for sign-in"` /
  `"Sign-in needed"`) — matches the rail's status list format and keeps connection state first.
- **Newer-host hover help** (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:210-239`): unchanged copy,
  bidi-isolated on `HostSentence`.
- **Screen-reader scroll-stop labels** (`crates/gui/farhelm-gui/src/session_list/rename.rs:573,581,589`):
  `"Rename details"` and `"New group details"` — accurate for regions that can show an escaped title/name,
  unavailability, or a refusal.
- **Recovery Suspend button on interrupted/missing-terminal card** (`crates/gui/farhelm-gui/src/session_pane/card.rs`):
  reuses `"Suspend"` and `ProviderUi::suspend_help()`, accurate on the card.

### Notes on spec rules and changelog fragments in the range

_(Not in-app text; flagged for lockstep updates and editorial rules.)_

- **Spec rules**: None of the touched rules (`R-CCZG5`, `R-1QBY8`, `R-E517W`, `R-7PYY6`, `R-08DR0`, `R-SA17S`,
  `R-Q56DY`, `R-M9ES0`, `R-VFSWX`, `R-GR8HA`, `R-WCVME`, `R-XTJN0`) or existing rules (`R-SF10P`, `R-DWXAQ`, `R-4S0RT`,
  `R-CF9KE`) quote these in-app strings verbatim, so applying Findings 1–8 needs no spec quote updates (Finding 3 brings
  `stop.rs:320` in line with `R-NFHE1`, and Finding 8 aligns the failed-deletion heading with `R-08DR0` and `R-4S0RT`).
- `releasing/changelog.d/true-card-words.md`: paraphrases items 1 and 2 (`"tracking isn't turned on for the session"`
  and `"hides the setup offer when you launch that agent"`). Update in lockstep if Findings 1 and 2 are applied (and
  replace `"setup offer"` with `"setup prompt"`).
- `releasing/changelog.d/sidebar-small-fixes.md` (lines 13, 15) and `releasing/changelog.d/too-new-version-isolated.md`
  (line 6): use `"host rail"`, which `website/EDITORIAL_RULES.md` bans in favor of **`navigation rail`**.
  (`sidebar-small-fixes.md` line 16's quote `"Connected; waiting for sign-in"` matches the app.)
- `releasing/changelog.d/confirmed-stop-is-sent.md` (lines 5–6): uses `"send the Stop"` and
  `"a question in the middle of the window"`; worth tightening to plain user-facing wording (`"stop the session"` /
  `"Stop confirmation dialog"`) if updated alongside Findings 3–7.
