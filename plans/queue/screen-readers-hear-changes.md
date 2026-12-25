# Screen readers hear questions, errors and progress

Someone using Farhelm with a screen reader hears warnings, failures and progress as they appear, and can read what a
question will do and why the app is waiting. A Sign in button that has to wait says so.

## Goal

Paths below are relative to `crates/gui/farhelm-gui/src/` unless they start with another top-level directory.
"Announced" means that a screen reader is told without the user going there. "Readable" means that it finds the words
when the user does go there.

- The summary, the consequences and the failure reason of every question are readable, also when they are only the app's
  own words. So are the steps of a host's setup or uninstall plan and the rows of a question about several sessions.
- The connecting, reconnecting, taken-over, refused and stopped screens are readable, and each is announced when it
  appears. So is every notice across the top of the window, also when it is reported again while it is still there. A
  redraw repeats nothing.
- The permission warning after an agent switch interrupts what is being read. A refused launch, each step of a slow
  launch and each failed attachment are announced politely as they appear. Elapsed seconds are never announced.
- When an answer to one of Farhelm's own questions fails, the reason inside the question is announced, also when it
  fails again for the same reason.
- Dictation announces "Opening microphone…" and "Listening — speak now" as they come, without the running clock. The
  hint on how to cancel is announced once.
- The card over a session that is reconnecting, "Loading sessions…" and the session list's status lines are readable.
  Reconnection attempts are not announced one by one.
- The hints about a saved ntfy token, a credential in use and a recipe's tunnels are readable.
- A host row that needs an update says in its accessible name that its sessions stay unreachable until then.
- Focus on a permission option stays there when the permission warning starts and ends.
- Sign in is unavailable, with the reason, while a session launch is pending or other work holds that host's requests. A
  sign-in question that is already open can still be answered.

## Outcomes

A size gate below means: if that finding's diff goes over about 100 lines (code, tests and docs, not counting
`TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
maintainer. Count each finding's own lines. PR 1's shared parts count toward its own finding, which has no gate.

- `trailing-voice-notice-banner-static-label.md` (`fix code`): make the notice area announce new notices politely, which
  covers every window notice at once. About 40 lines, no gate. PR 1, which is larger because it also builds what the
  later PRs use.
- `connection-screens-silent-to-screen-readers.md` (`fix code`): draw these screens' and notices' text with an exposed
  text element, and test that each is readable. About 80 lines. **Size gate.** PR 2. PR 1 has made the notices readable
  by then.
- `trailing-voice-overlay-readiness-missing-aria-live.md` (`fix code`): give the readiness status its words as a value
  and a polite live setting, leaving the running clock out. About 30 lines. PR 3.
- `danger-banner-and-alerts-not-announced.md` (`fix code`): put each message's words on a live label, assertive for the
  danger banner and polite for the others, with the ticking seconds outside. The tests check the live setting instead of
  the role. About 100 lines. **Size gate.** PR 4.
- `permission-warning-ending-moves-focus.md` (`fix code`): keep one constant element identity around the permission
  options, drawing the outline inside it, and test that focus survives the warning's start and end. About 40 lines.
  PR 5.
- `question-consequences-silent-to-screen-readers.md` (`fix code`): give the app-worded summary, lines and reason a
  labelled text node where questions and dialogs draw them, and assert it in the prompt tests. About 90 lines. **Size
  gate.** PR 6. The lines are already done on `main`.
- `trailing-tunnel-consent-refusal-missing-aria-value.md` (`fix code`): mark the reason inside a question as a live
  label, which covers every question that can fail. An alert role alone is not enough. About 35 lines. PR 7.
- `settings-token-clear-warning-silent.md` (`fix code`): draw both lines with the help helper that has a role and a
  value, with a test. About 30 lines. **Size gate.** PR 8.
- `recipe-tunnel-access-warning-silent.md` (`fix code`): give the line the note role and its words as a name, as the
  host's tunnel page does, with a test. About 20 lines. PR 8.
- `reconnect-card-details-silent.md` (`fix code`): give those lines a text role and name so that they can be read,
  without announcing every retry. About 70 lines. **Size gate.** PR 9.
- `required-update-consequence-not-accessible.md` (`fix code`): append the sentence to the row's accessible name, as the
  setup warning already is, and update the two tests. About 20 lines. **Size gate.** PR 10.
- `sign-in-button-silent-during-launch.md` (`fix code`): draw Sign in unavailable with "Wait for the pending launch to
  finish", as Update is. The entry's alternative is to let sign-in run during a launch, which would change the exclusion
  rule. About 60 lines. PR 11.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, of 2026-12-24:

- "Should everything work with only the keyboard, and be read out by a screen reader?" Answer: "Fix them all".
- "Should an action that fails, is refused or is dropped always say so where you are looking?" Answer: "Fix them all".
  It covers Sign in and the reason inside a question.
- The findings that no question covered were recorded because the rules already state the behavior (R-R6TZG and others).

The planner's:

- **The words are live, never the area around them.** A live setting is inherited by everything inside, so a live notice
  area would also read out Dismiss. macOS also announces only an element with a value. A label holding exactly the words
  works on both platforms.
- **One small way to do it.** `HostSentence` gains `announced(Live)`, and a one-line function does the same for the few
  labels that are not sentences. GPUI Kit's `LiveRegion` takes only plain text and brings its own element, so it cannot
  carry a sentence that names a host value.
- **Tests read the live setting from the accessibility tree that GPUI builds.** Its test dump leaves that one property
  out, so the vendored copy gets three more lines. The alternative, calling the element's code directly, cannot show
  that the drawn window has it.
- **The connection screens are announced, not only readable.** The finding complains that nothing is said when the
  window stops working, and the mechanism costs one call. They change rarely.
- **The reconnect card is readable only.** The outcome says not to announce every retry.
- **A notice still posted after the window reconnects is announced again.** The notices are drawn anew then. Remembering
  what was already said would be new machinery that no outcome asks for.
- **A notice reported again is announced again.** Dictation that fails twice with the same words is an example. The
  notice center already treats the second report as its latest post, and the maintainer decided that a failure always
  says so.
- **The setup plan's words and the bulk rows belong to PR 6.** The finding names both, beside the summary and the
  reason, and the outcome covers lines "where questions and dialogs draw them".
- **A launch step and its explanation are two labels.** As one, a new explanation would repeat the step.
- **Sign in waits; it does not run during a launch.** Letting it run would change when the app sends a retry, which the
  outcome names as the alternative.
- **Sign in also waits for another request for its host.** The finding describes the same silence there, and the
  decision covers every dropped press. The words exist: "Wait for the current work on this host to finish". Only what
  refuses the press today counts: a request in flight, or a setup, update or uninstall check that has not finished its
  own sign-in. A setup, update or uninstall run that is already going on does not hold it back: a press works there
  today, and the run's last step may need it (R-MX1T3, R-SWJ9D).
- **Retry in the host's menu stays as it is.** It looks available during a launch and is then refused with a line that
  only Hosts shows. It is not the same operation as Sign in, which also opens the question that follows, and the outcome
  names only Sign in. `host-setup-questions-hold` makes it unavailable.
- **The cancel hint of dictation is a live label of its own.** Inside the readiness words, as it is now, it would make
  every tap to dictate announce the same state twice, because the hint goes away when the tap ends.
- **PR 8 fixes two findings.** Both are a `choices::help` line under a settings field that has no role or name, and both
  are small.
- **Other status and alert elements stay as they are.** Many have a role and no live setting. No outcome names them, and
  each needs its own look at what repeats.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-EF4P7,
  R-E733N.

## Implementation outline

### PR 1, `01-announce-notices`

- `host_text.rs`: `HostSentence::announced(self, Live)` stores the setting, and `render` puts it on the sentence's own
  label with `a11y_synthetic_children(|b| b.parent_node().set_live(..))`, the call that `session_pane/trust_band.rs`
  uses. A sentence named by its parent (`named_by_parent`) has no label and ignores it; say so in the docs. Add a small
  function beside it that does the same for any labelled element, and use it in `trust_band.rs::copy`.
- `main_view.rs`: `banner`, `open_launcher_banner` and `open_settings_banner` draw a notice's words as
  `HostSentence::new(id).text(notice.text()).announced(Live::Polite)`, with an id made from the post's sequence number,
  which `posted_with_sequence` returns and `render` drops today. A redraw keeps the number and a repeated report gets a
  new one. The voice notice changes to this id too. The ids of Dismiss, Open launcher and Open Settings stay, so focus
  on them survives. An interrupted upload uses `upload.sentence().announced(Live::Polite)`. Build the words in one
  place, so that a new notice gets this too.
- `vendor/gpui/src/window/a11y/debug.rs`, `node_to_json`: add `live` when it is set. This is a patch layer of its own,
  with its patch file, table row, description and apply line in `vendor/README.md`.
- `test_support.rs`: move the reading of GPUI's accessibility tree here from `direct_agent/tests/reach.rs::tree`, which
  then calls it. `announced(cx, id)` turns on accessibility in the test window, draws, reads that tree, and returns the
  words and the live setting of that element. It returns nothing unless the element has the words as its value, which
  macOS needs, and as its name or label value, which Linux needs.
- Tests: post every notice that is drawn as a banner. Each one's words are announced politely, and Dismiss and Open
  launcher are not live. A second notice does not change the first one's element. The same notice posted again while its
  banner is up is one banner with a new words element, announced again, and focus on its Dismiss stays. A notice still
  posted across a lost and regained connection is drawn and announced again.
- Not built: announcing an approval that was answered too late. It comes from the same notice center but is drawn among
  the approvals.
- `CONTRACT/index.md` gives the number of rules in `CONTRACT/keyboard-focus.md` in two allowances, for size and for
  summary. Raise both by one, and correct the sizes they state.
- `vendor/CONTRACT.md`: add the new rule's ID to `implements_rules`, after R-R6TZG. The vendored toolkit carries the
  live setting to the platform.
- Correct the comment in `HostSentence::render` that says a live region sets the priority.
- Rules: the new rule, R-R6TZG (changed), R-1SNM2, R-SF10P, R-SWM7Z, R-HNHN8, R-M97AP, R-48FS7, R-V5WP6, R-53H0K,
  R-SAMRN, R-GMSQZ.

### PR 2, `02-connection-screens`

- `main_view.rs::inert`: draw `message` as a sentence with a constant id, polite. A change of state changes the words of
  the same element, which is announced once.
- Test all five texts through the connection's states, in the style of
  `session_tests.rs::a_displaced_window_waits_for_take_back_then_rebuilds`.
- Uncertain: whether macOS announces the first screen of a starting app, since a screen reader may connect later. It can
  be read either way.
- Rules: the new rule (extended), R-R6TZG, R-7V291, R-F6GJV, R-BGYHC.

### PR 3, `03-voice-readiness`

- `voice/overlay.rs`: the name and value of the `voice-readiness` element become the state, error or note alone, and it
  is polite. The hint moves out of that name onto the `voice-cancel-hint` element, as a polite label. Correct the
  comment above `announcement`. The clock and the level meter are separate elements and stay out. The same element shows
  a microphone error or a note, which are then announced as well.
- Tests: extend `session_pane/tests.rs::voice_pill_waits_for_ready_and_keeps_the_mic_after_refusal` and
  `voice_cancel_hint_follows_the_hold`: both states and the hint are announced politely, and the clock's element is not
  live. The readiness words are the same before and after a tap is released. `check_hint` follows the hint to its own
  element.
- Accepted: a second press that is refused with the same words while they are still shown is not announced again.
- Rules: R-EF4P7 (changed), R-43P5B.

### PR 4, `04-launch-and-upload-alerts`

- `launcher/view/escalation.rs::escalation_band`: the message becomes an assertive sentence. The band's element, its
  role and its id with the generation stay, so a second warning is a new element and is announced again.
- `launcher/view.rs::refusal_alert`: the inner sentence becomes polite.
- `launcher/pill.rs::Report::draw`: the step's words and the explanation become two polite sentences with constant ids.
  The message line and the seconds stay as they are (R-E733N).
- `terminal/attachments.rs::strip_lines`: each failure or refusal line becomes polite. The `Attaching …` line does not.
  This covers the terminal and the Farhelm interface, which share the function.
- Tests check the live setting instead of the role: `view_tests.rs::the_refusal_beside_launch_is_an_alert`,
  `escalation_tests.rs::an_escalating_switch_shows_the_banner_and_undo_restores_the_draft`,
  `launch_tests.rs::a_slow_launch_shows_its_progress_pill_after_two_seconds` (seconds pass and the announced words stay
  the same), `environment_launch_tests.rs::the_progress_pill_names_the_runs_step`,
  `sandbox_view_tests.rs::the_pill_explains_a_sandboxs_preparation` (the step and the explanation are each announced;
  the message is not, and a new message announces neither again), and
  `terminal/attachments/tests.rs::each_failure_says_whether_the_file_was_attached`.
- Correct the docs that say the status role announces: the module docs of `launcher/pill.rs` and the strip's docs in
  `terminal/attachments.rs`.
- Accepted: an attachment failure is announced again when its line is drawn anew: when the user comes back to its tab or
  its session, when it moves to another terminal of its session, or when the window reconnects to the helm. Pressing
  Launch again while the same reason is still shown beside it announces nothing new.
- Not built: announcing the "Session started" pill, the pill for resuming or starting a host, the launcher's plain
  warning line, the refusal of files beside a direct agent's prompt, or other alerts.
- Rules: R-E733N, R-EDBS2, R-2ZY9Q and R-7Q1B1 (all four changed), R-2456G, R-Q8HQG, R-XVXMX, R-R7J8W, R-YHQG8.

### PR 5, `05-outline-keeps-focus`

- `launcher/view/escalation.rs::with_escalation_outline`: always return the same wrapper around `control`, now
  `relative`. While a warning shows, add a second child: an absolutely placed box over the wrapper with the border and
  the selector `launcher-escalation-outline`, inside `outline_fade`. Today `outline_fade` wraps the control, so its id
  becomes part of the options' identity and they lose focus when the warning comes and goes. The box takes no pointer
  input and has no size of its own.
- Test in `launcher/escalation_tests.rs`: focus a permission option, start the warning by a switch that keeps focus
  there, let it run out, and start and undo another one. Then apply templates by their shortcuts that switch the agent
  and keep the option, one that raises the warning and one that removes it. The same option has focus after each step.
  Add the test to R-ESBSE's `enforced_by`.
- `launcher/launch/CONTRACT.md`: add `crates/gui/farhelm-gui/src/launcher/search` to `depends`. `escalation.rs` already
  imports from it, and the manifest leaves it out.
- Rules: R-8GH0R, R-ZQ9X6, R-ESBSE, R-VYHXV, R-2456G, R-R7J8W, R-3Z621, R-Y86XV.

### PR 6, `06-question-words`

- `host_text.rs`: `Line::sentence(self, id) -> HostSentence` turns the app's words into a sentence with that id and
  leaves a sentence as it is.
- `components/dialog.rs`: the dialog frame draws its summary through it. `prompt.rs`: so do `inline` for the summary and
  `Prompt::reason`. It replaces `own_words`, whose two callers keep the id made from the words. The anchored one needs a
  wrapper that keeps its `flex_none`.
- `hosts/setup.rs`: the plan's lead, step names and explanations become sentences holding that host value (R-V21EK).
  `Step` keeps the `id` of its `PlanStep`, which it drops today, and the sentences' ids are made from it. The path chips
  get the label role, their full path as the name, and an id made from the step's id and the path instead of from two
  positions.
- `session_list/bulk.rs`: a row's status words and "Unknown host" go through `Line::sentence`.
- Tests: extend `prompt_tests.rs::a_questions_own_words_reach_a_screen_reader_however_it_is_asked` with a summary and a
  failure reason for each way of asking. One test for the setup plan and one for a bulk row read the words by id, with a
  hidden character in a host value shown escaped.
- If the gate comes near, share test setup before leaving anything out. All of it belongs to the finding, so over the
  gate the item blocks.
- Rules: R-R6TZG, R-N9C6S, R-BHA03, R-07RYQ, R-V21EK, R-TRNS6, R-N8YZF, R-SAMRN, R-JG3W4, R-0GMZM, R-D9RM5.

### PR 7, `07-failed-answers`

- `prompt.rs::Prompt::reason`: the sentence becomes polite. The same failure twice is announced twice. Clearing the
  reason when an attempt starts is not enough for that: an answer refused inside its own press, such as Remove during a
  launch, sets the same reason again before a frame is drawn. So the element around the sentence gets an id made from a
  count of the question's failed attempts, raised in `settle`, and each failure is a new element. The sentence keeps its
  own id. `wording` is the wrong count, since a reword raises it too.
- Tests in `prompt_tests.rs`: for an inline and a centered question, a failed answer's reason is announced, it is gone
  while the next attempt runs, and it is announced again when that one fails. An answer refused inside its own press
  twice, with the same words, gives a new element the second time, while a redraw or a reword does not.
- Not built: announcing a refused answer on an approval card, which draws its own, or a failure that is reported
  somewhere other than a window banner because its question had closed.
- Rules: the new rule (extended), R-2JEE1, R-GYPW2, R-45WFZ, R-VMEW7, R-HJR7J (focus moves as today).

### PR 8, `08-settings-hints`

- `settings/ntfy.rs` (`ntfy-token-origin-hint`, same id) and the "Delete is unavailable…" line in
  `settings/credentials/editor.rs` use `card::help`. Its lines are about two pixels closer together, so reference
  pictures may change.
- `settings/recipes/editor.rs`: the sentence under "Tunnels to your side" gets an id, `Role::Note` and its words as the
  name, as `hosts/settings/tunnels.rs` has.
- Tests: each of the three is readable with `test_support::label`, in the existing test files of these pages.
- Not built: the other `choices::help` texts.
- Rules: R-R6TZG, R-FN3SH, R-CQFT2, R-Q5RRJ, R-2743Q.

### PR 9, `09-reconnect-readable`

- `terminal/chrome.rs::reconnect_card`: the explanation and the line about the attempt become sentences with constant
  ids and no live setting.
- `session_pane.rs::empty`: "Loading sessions…" becomes a sentence. `session_list.rs::status_line`: so does its text.
- Tests: the two lines of the card, "Loading sessions…" and one status line are readable, and `announced` returns
  nothing for the card's lines.
- Rules: the new rule, whose detail leaves this card out already, R-R6TZG, R-W4PPP, R-GRV1B, R-W4RZH, R-S7722, R-5XCGX.

### PR 10, `10-update-consequence`

- `session_list/attention.rs::row_element`: for `Kind::Update { required: true }`, the accessible name ends with the
  sentence that the row draws, after the setup warning if there is one. Both use the one constant.
- Update `the_list_draws_one_row_per_host_with_its_words_and_action` and
  `a_required_update_row_keeps_its_update_and_names_its_warning` in `session_list/attention/tests.rs`.
- Rules: R-X9NQB, R-R6TZG.

### PR 11, `11-sign-in-waits`

- `sign_in.rs`, `Action::render`: with no open question for the host, the button is `busy` while
  `hosts::launch_in_flight(cx)`, with `LAUNCH_PENDING` (`session_list/menu.rs`) as its help, or while the operation
  store has work in flight on `OpKey::host`, which includes the hold of a check that waits for its own sign-in, with the
  words `hosts/settings.rs::settings_button` uses. Share both strings.
- Its accessible name says why, "Sign in unavailable: wait for the pending launch to finish". Make `waiting` in
  `session_list/attention.rs` take the reason and use it here.
- The attention row, the Hosts row and the unavailable card share `Action`, so all three get this. The press keeps its
  own check for a launch that starts before the next frame.
- Tests: extend the launch-pending test in `session_list/attention/tests.rs` with a host that needs sign-in. In
  `sign_in/tests.rs`, on each of the three surfaces: during a launch on another host the button gives the reason and a
  click sends nothing; after it, a click retries. It gives the other reason with a request for the host in flight, and
  with a setup check that holds the host between two sign-in questions. With a setup, update or uninstall run going on
  and no request in flight, it stays available and a click retries. With an open question, Answer opens it during a
  launch. Add these tests to R-9ZQ3Y's `enforced_by`.
- Correct the docs of `sign_in.rs` and `hosts/remedies.rs` where they describe a silent refusal, and cite R-9ZQ3Y. Add
  Sign in to the docs that list what a launch makes unavailable, in `session_list/attention.rs` and at `LAUNCH_PENDING`.
- Uncertain: that Hosts and the card are drawn again when a launch starts and ends. The session list follows the
  operations, and no view is cached, so a redraw of the window reaches them; the tests show it.
- If `host-setup-questions-hold` landed first, it has built the launch half. Keep that and add the request in flight.
- Rules: R-9ZQ3Y and R-X9EF2 (both changed), R-1DB87, R-KJ5VF, R-0762X, R-XTSRJ, R-0GZCQ, R-K0SBY, R-AMC9A, R-MX1T3,
  R-SWJ9D.

## PR stack

| #  | Bookmark                      | Findings                                                                     | Size | Rule files                                                                                                                                                          |
| -- | ----------------------------- | ---------------------------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-announce-notices`         | `trailing-voice-notice-banner-static-label`                                  | 125  | `CONTRACT/keyboard-focus.md`, `CONTRACT/index.md`, `vendor/CONTRACT.md` (manifest)                                                                                  |
| 2  | `02-connection-screens`       | `connection-screens-silent-to-screen-readers`                                | 55   | `CONTRACT/keyboard-focus.md`                                                                                                                                        |
| 3  | `03-voice-readiness`          | `trailing-voice-overlay-readiness-missing-aria-live`                         | 30   | `CONTRACT/voice-dictation.md`                                                                                                                                       |
| 4  | `04-launch-and-upload-alerts` | `danger-banner-and-alerts-not-announced`                                     | 95   | `CONTRACT/launcher-flow.md`, `CONTRACT/attachments.md`, `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` |
| 5  | `05-outline-keeps-focus`      | `permission-warning-ending-moves-focus`                                      | 45   | `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (manifest)                                                                                                 |
| 6  | `06-question-words`           | `question-consequences-silent-to-screen-readers`                             | 90   | none                                                                                                                                                                |
| 7  | `07-failed-answers`           | `trailing-tunnel-consent-refusal-missing-aria-value`                         | 45   | `CONTRACT/keyboard-focus.md`                                                                                                                                        |
| 8  | `08-settings-hints`           | `settings-token-clear-warning-silent`, `recipe-tunnel-access-warning-silent` | 50   | none                                                                                                                                                                |
| 9  | `09-reconnect-readable`       | `reconnect-card-details-silent`                                              | 60   | none                                                                                                                                                                |
| 10 | `10-update-consequence`       | `required-update-consequence-not-accessible`                                 | 20   | none                                                                                                                                                                |
| 11 | `11-sign-in-waits`            | `sign-in-button-silent-during-launch`                                        | 75   | `CONTRACT/hosts-ui.md`, `CONTRACT/launcher-flow.md`                                                                                                                 |

Sizes are lines with tests, without the bookkeeping. "None" leaves out test names added to `enforced_by`. A PR that adds
a test to R-R6TZG's `enforced_by` also extends its sentence on what the cited tests cover.

History entries: PRs 1, 3 and 4 in `spec-lore/HISTORY.md` for the rules they change under `CONTRACT/`. PR 4 also in
`spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md` (R-2ZY9Q) and
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (R-7Q1B1). PR 11 in `spec-lore/HISTORY.md`, "Hosts and
host entries": the maintainer decided on 2026-12-24 that an action that is refused or dropped says so where the user
acted. Sign in is therefore unavailable, with the reason, while a session launch is pending; letting it run then was the
alternative and was not taken. The plan applied the same to another request for the host in flight and to a check that
has not finished its own sign-in, but not to a run that is going on, which may need the sign-in. The same entry says
that R-X9EF2's general wording now names the changes that wait for a launch on any host, as they already did.

## Dependencies

None.

Shared text or code only. Each works in either order: start from what is then on `main`, make only this plan's change
and keep the other plan's words.

- `host-setup-questions-hold`: also makes Sign in unavailable during a launch, and shares `waiting`. PR 11 says what is
  left then. It makes Retry in the host's menu unavailable as well.
- `screen-readers-reach-controls`: adds to R-R6TZG that a control's unavailable state is exposed, and edits the same
  sentence on what the cited tests cover. Keep both changes. It adds a vendored patch layer of its own
  (`vendor/README.md`): whichever lands second puts its layer last. It changes the docs of `waiting`.
- `bulk-actions-cover-what-you-see`, `tab-closes-ask-and-report`, `keep-dictated-speech`, `config-transfer-is-safe`,
  `host-setup-questions-hold`: add window notices. Each goes through the one place that builds a notice's words.
- `keep-dictated-speech`: `voice/overlay.rs` and R-EF4P7's detail.
- `voice-stops-and-sends`: adds a notice that names a microphone, drawn by `banner`. It gets PR 1's treatment.
- `launch-answers-tell-the-truth`, `templates-apply-what-they-show`, `launcher-environments-explain`: the refusal beside
  Launch, the permission warning's docs and the progress pill's message line.
- `files-arrive-whole`: the upload strip gets a limited height and R-2ZY9Q's exception covers a terminal's strip too.
- `config-transfer-is-safe`: draws a question's reason in another place of the dialog.
- `hosts-reconnect-with-reasons`: adds a line to the reconnect card.
- `ssh-sign-in-completes`: the sign-in form and handoff in `sign_in.rs`.
- `app-updates-keep-choices`: uses GPUI Kit's live region for the version's status.
- `recipes-and-containers-settings`, `settings-pages-keep-edits`, `session-pane-cards-offer-help`: other parts of the
  same settings pages and cards.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/screen-readers-hear-changes`: after claiming the plan, find its directory with
`cargo xtask records path plan/screen-readers-hear-changes`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/screen-readers-hear-changes/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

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
`farhelm-plan-screen-readers-hear-changes-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-R6TZG, R-R42A3: consent, warning and status text reaches assistive technology; the named approval gaps stay.
- R-BHA03, R-07RYQ, R-7KPFS, R-N9C6S, R-V21EK, R-TRNS6: host text is escaped, also in names, and meets the app's words
  only in a `HostSentence`.
- R-SAMRN: element ids name the thing, never its position.
- R-SWM7Z, R-HNHN8, R-DYVZK, R-48FS7, R-M97AP, R-V5WP6, R-PNXHJ, R-53H0K, R-6YTCT, R-P79B4: notices keep their words,
  look, number, owner and lifetime.
- R-1ZYR9, R-G2CDR, R-JEQ5E: launch notices keep what they do and offer.
- R-1AA63, R-GF2M4, R-V4P1S, R-8GH0R, R-ZQ9X6: an announcement moves no focus and opens nothing, and focus follows the
  thing.
- R-54J4H: how other waiting items announce themselves stays an open gap.
- R-1SNM2, R-45MFK, R-AB9VF, R-SF10P: the trust question and the hook setup hint stay announced without taking focus.
- R-ESBSE, R-VYHXV, R-KR9GC, R-RBT5F: a template shortcut leaves focus on a permission option that survives it.
- R-ZQNZD, R-S0XCJ, R-RVVD7, R-R9CNH, R-QTNR6, R-DK175, R-C6Q1P: where focus rests does not change.
- R-2JEE1, R-9K1CK, R-DJG9G, R-GYPW2, R-45WFZ, R-VMEW7, R-HJR7J, R-53Q3V, R-8E0C9, R-N8YZF, R-X70QV: how a question
  fails, re-arms and keeps focus; what a body shows.
- R-1QBY8, R-V6G9Y, R-W3WBW: the unrestricted-permissions question keeps its answers, focus and failure reason.
- R-JG3W4, R-0GMZM, R-GR876, R-KTTYS, R-QS055, R-7FTA7, R-D9RM5, R-45V35, R-E05H7, R-MVW5B, R-X4PSX: what the setup and
  uninstall questions say, every path they name, and their layout.
- R-7VQSH, R-87FAP, R-HEN3Y, R-QJK5S: what a bulk question's rows say.
- R-2456G, R-R7J8W, R-R29H5, R-3Z621, R-Y86XV, R-MWZE0, R-V6FWR, R-188T6, R-HQQK0, R-5RZZ4: when the warning shows, its
  timing, outline and motion.
- R-Q8HQG, R-EZ7S8: the refusal's place and words.
- R-XVXMX, R-778KG, R-6J06Y, R-TFC91, R-HPPWE, R-EZK2T: the step, explanation, message and reason stay exposed, also
  without a host; the preparation pill stays as it is.
- R-FQ0R9, R-8WQ97, R-KYPFG, R-T05PQ: pills take no input and keep their slots.
- R-YHQG8, R-43P5B, R-S3PJN: clocks and animation; no new timer.
- R-EDBS2, R-7Q1B1, R-2ZY9Q, R-A06TZ, R-W4PPP, R-KNSJK: failures stay visible, and the strip stays a named stop.
- R-PRYFD, R-1S9PD, R-ZQQ17, R-9A5T9: refusals of attachments stay visible where they are.
- R-22S1P, R-PPJJJ, R-2P4J5, R-MC1DX, R-6VHWT, R-D30DP, R-27FD6: listening starts with the first audio, and capture does
  not change.
- R-30C28, R-XC6EG, R-GRV1B, R-F6GJV, R-BGYHC, R-X2Z4P, R-7V291, R-J76YW, R-D7RP7, R-ZN7G5, R-D7EJM: the connection
  screens, the loading line and the reconnect card keep showing what they show.
- R-W4RZH, R-S7722, R-5XCGX: the session list's status lines keep their words and when they show.
- R-0762X, R-XTSRJ, R-9XYC5, R-V608W, R-S5F31, R-ETMN8: launches and host changes still exclude each other, and settings
  saves wait for launches.
- R-0GZCQ, R-KJ5VF, R-NFHE1, R-97RYH, R-4J7VJ, R-NJES0: a press on Sign in that can do nothing says why, the same on its
  three surfaces.
- R-2A0B1, R-AMC9A, R-1V053, R-1DB87, R-K0SBY, R-RRYM6, R-1664T, R-17698: when a sign-in question opens and where, and
  that a failed sign-in waits for an explicit retry.
- R-XERNH, R-SWJ9D, R-MX1T3: a question asked during a setup, update or uninstall can be answered meanwhile, a run does
  not end the wait for a fresh sign-in, and its last step waits for an open question.
- R-RKE1Q: Remove still works while such a check waits for an answer.
- R-D7K2G, R-7G71N: the holds around a sign-in question.
- R-X9NQB, R-2CZJV, R-JPHQX, R-936S3, R-EQYJ5, R-M37S7: which rows show, what they say, and what closes a menu.
- R-FPE95: only drawn session rows are in the accessibility tree.
- R-FN3SH, R-CQFT2, R-Q5RRJ, R-2743Q, R-HFHJS: what the settings hints say and when they show.
- R-GMSQZ, R-N5DRS, R-BN6N3: vendored GPUI changes come with their patch file; versions stay; GPUI Kit's use stays.
- R-RQX27, R-T7BJX: tests take no branch in drawing code and draw a frame before they look.

### Must change

**New rule**, `CONTRACT/keyboard-focus.md`, after R-R6TZG in "The rulebook and its gaps"; `scripts/spec-for new-id`
makes the ID when PR 1 is built. No current rule. Follows from the outcomes ("make the notice area announce new notices
politely", "mark the reason inside a question as a live label", "without announcing every retry").

- Title: "What is announced as it appears".
- Proposed summary, final text: "The banners across the top of the window, the screens shown without a helm connection
  and the reason shown inside one of Farhelm's own questions (R-2JEE1) after an answer fails are announced politely to a
  screen reader each time they appear, also when a notice is reported again or an answer fails again with the same words
  (limits in detail)."
- Proposed detail, final text: "Announced means that the user is told without going there. Only the words are announced,
  not buttons, clocks or counters, and a redraw does not repeat them. A status or alert role alone is not enough. Words
  already on screen when a screen reader connects, such as the first screen of a starting app, may only be readable. A
  banner still posted when the window reconnects to the helm appears again, so it is announced again. So is a notice
  reported again while its banner is still up, and the reason of an answer that fails again, even in the same words. A
  session's reconnect card is not announced, because each attempt would interrupt. Neither is a failure reported
  somewhere other than those banners because its question had closed, nor the reason an answer on an approval card was
  refused. Other announcements have their own rules."
- PR 1 writes the detail without the clause on an answer that fails again, and the summary for the banners only: "The
  banners across the top of the window are announced politely to a screen reader each time they appear or their notice
  is reported again (limits in detail)." PR 2 adds the connection screens to the summary. PR 7 adds the reason to the
  summary and that clause to the detail. `enforced_by` gains the tests of PRs 1, 2, 7 and 9.

**R-R6TZG**, `CONTRACT/keyboard-focus.md`, detail only, PR 1. The new rule beside it says that a role does not announce,
so this rule's description of a test must not call it that. What the rule promises stays the same. The maintainer
confirmed the rulebook this rule is in.

- Current: "a status line announced as a status"
- Proposed: "a status line exposed with the status role"

**R-EF4P7**, `CONTRACT/voice-dictation.md`, PR 3. Follows from the outcome ("give the readiness status its words as a
value and a polite live setting [...] leaving the running clock out"). The maintainer confirmed the cancel hint in this
rule on 2026-12-21; it stays.

- Current, in the summary: "Expose both states to assistive technology."
- Proposed, in the summary: "Expose both states, and an error or note shown in their place, to assistive technology and
  announce each as it appears, without the elapsed time or the level."
- Current, also in the summary: "While a lone modifier is held to record, show and expose to assistive technology that
  pressing another key cancels the recording."
- Proposed, also in the summary: "While a lone modifier is held to record, show, expose to assistive technology and
  announce once that pressing another key cancels the recording."
- Current, in the detail: "Expose both states as an accessible status (`Role::Status`)."
- Proposed, in the detail: "Expose both states as an accessible status (`Role::Status`) and announce each politely when
  it appears, without the elapsed time or the level. A microphone error or a note shown in its place is exposed and
  announced the same way. The cancel hint is announced once, when it appears."

**R-E733N**, `CONTRACT/launcher-flow.md`, PR 4. Follows from the outcome ("put each message's words on a live label
[...] with the ticking seconds kept outside"). The maintainer confirmed other parts of this rule on 2026-12-21; they
stay.

- Current, the end of the summary: "For a new environment with live provisioning progress, show its step, elapsed
  seconds and any waiting explanation instead, including places without a host."
- Proposed, the end of the summary: "For a new environment with live provisioning progress, show its step, elapsed
  seconds and any waiting explanation instead, including places without a host. Announce the status, each new step and
  each new explanation once, never the seconds or a step's message."
- Current, in the detail: "Each step is announced once."
- Proposed, in the detail: "Each step is announced once, and so is an explanation when it appears."

**R-EDBS2**, `CONTRACT/attachments.md`, PR 4. Follows from the same outcome, whose assessment names "when an attachment
fails". Without it, only the rules about a direct agent's strip would promise the announcement.

- Current summary: "Upload failures must be visible; an attachment must never disappear silently."
- Proposed summary: "Upload failures must be visible, and those shown in an upload strip are announced to assistive
  technology; an attachment must never disappear silently."
- Current detail: none, only its tests.
- Proposed detail: "Each failure or refusal line in a terminal's or a directly integrated agent's upload strip is
  announced politely when it appears. The `Attaching …` line is not announced. A line drawn anew, because the user came
  back to its tab or its session, it moved to another terminal of its session or the window reconnected to the helm, may
  be announced again. A refusal shown beside a directly integrated agent's prompt instead of in the strip (R-PRYFD,
  R-1S9PD) is readable but not announced."

**R-2ZY9Q**, `crates/gui/farhelm-gui/src/components/CONTRACT.md`, detail only, PR 4. Follows from the outcome; the role
never announced anything.

- Current: "The one exception to the role is a direct agent's upload strip (R-7Q1B1), which takes the status role: it is
  a live status, so a screen reader announces a failure as it arrives (R-R6TZG, R-EDBS2), and as a region it would be
  read only when the user went to it."
- Proposed: "The one exception to the role is a direct agent's upload strip (R-7Q1B1), which takes the status role,
  since what it holds is a status. Each failure line in it is announced as it arrives (R-EDBS2)."
- If `files-arrive-whole` landed first, keep its words about a terminal's strip.

**R-7Q1B1**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, detail only, PR 4, for the same reason.

- Current: "Its stop is named by every line it holds, under the status role rather than the region role other scroll
  stops take (R-2ZY9Q's exception), so a new failure is announced."
- Proposed: "Its stop is named by every line it holds, under the status role rather than the region role other scroll
  stops take (R-2ZY9Q's exception). Each failure line is a polite live label of its own, so a new failure is announced;
  the `Attaching …` line is not."

**R-9ZQ3Y**, `CONTRACT/hosts-ui.md`, PR 11. Follows from the outcome ("Draw Sign in unavailable with "Wait for the
pending launch to finish"") and from the decision that a dropped press says so where the user acted.

- Current summary: "SSH sign-in rows (Waiting for sign-in / Answer; Sign-in needed / Sign in) count as problems and take
  precedence over the host's other status."
- Proposed summary: "SSH sign-in rows (Waiting for sign-in / Answer; Sign-in needed / Sign in) count as problems and
  take precedence over the host's other status; with no question open, Sign in is unavailable and says why while a
  session launch is pending, another request that holds that host's actions is in flight, or a setup, update or
  uninstall check the user started on that host has not finished its own sign-in."
- Current detail: "An open SSH question shows **Waiting for sign-in** with **Answer**. A connection that needs a fresh
  sign-in shows **Sign-in needed** with **Sign in**. These rows appear among the problems and take precedence over the
  rest of the host's status."
- Proposed detail: "An open SSH question shows **Waiting for sign-in** with **Answer**. A connection that needs a fresh
  sign-in shows **Sign-in needed** with **Sign in**. These rows appear among the problems and take precedence over the
  rest of the host's status. With no question open, **Sign in** retries the connection. Farhelm does not start that
  while a session launch is pending, while another request that holds the host's actions is in flight (R-RY5HT), or
  while a setup, update or uninstall check the user started on the host has not finished its own sign-in. The button
  then stays in place but is unavailable and says why, here, in Hosts and on the unavailable session card. A setup,
  update or uninstall run that is already going on does not by itself make it unavailable, because the run may need that
  sign-in to finish (R-MX1T3, R-SWJ9D). An open question can still be answered."

**R-X9EF2**, `CONTRACT/launcher-flow.md`, PR 11. Its general wording says that host changes elsewhere proceed during a
launch, which other rules and today's code already contradict, and which would contradict R-9ZQ3Y. The same outcome
decides that Sign in waits. What the app allows does not change.

- Current summary: "Launches on other hosts and host changes elsewhere proceed during a pending launch; same-host
  launches follow availability and the lifecycle lock."
- Proposed summary: "Launches on other hosts and host changes elsewhere proceed during a pending launch, except the
  changes another rule holds back (R-0762X, R-9XYC5, R-9ZQ3Y); same-host launches follow availability and the lifecycle
  lock."
- Current detail: none, only its tests.
- Proposed detail: "A Suspend or Resume on another host proceeds, for example. Host-registry changes (R-0762X), settings
  saves that reconnect a host (R-9XYC5) and Sign in (R-9ZQ3Y) wait for a launch on any host."

No change needs the maintainer under "Rules that need the maintainer". No rule about security, consent or approvals
changes its meaning.

### Concerns

- R-3BX7G (supervisor wire): no. No message changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. Nothing is stored.
- R-QMPWJ (running sessions): no. Only drawing in the app changes.
- R-C5698 (installer and updater layout): no.
- An older or newer component sees something else: no.
- What survives a restart or what a running session needs: no.
- The installer's, updater's or bundle's layout, or what the release site serves: no.
- The command line, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: nothing new. PR 11 only holds back a
  retry that is refused today, while a launch is pending, a request for the host is in flight or a check has not
  finished its own sign-in. The questions' answers do not change.
- A branch on one harness or provider outside its place: no.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim b51e1e).
>
> ### What is done
>
> This plan lets someone who uses Farhelm with a screen reader hear warnings, failures and progress as they appear, and
> read what a question will do before answering it. It fixes twelve review findings from the triage of 2026-12-24. All
> twelve are built, tested and reviewed, in eleven draft pull requests
> ([#6660](https://github.com/scode/farhelm/pull/6660/changes) to
> [#6670](https://github.com/scode/farhelm/pull/6670/changes)).
>
> Nobody has tried any of this with a real screen reader. The tests check what Farhelm hands to the operating system for
> one. That holds for the whole plan, and the changelog says so.
>
> Ten of the twelve are finished. The other two are complete and pass their tests, but each is larger than the limit its
> triage gave it: if a fix goes over about 100 lines, counting code, tests and docs, it comes back to you. The first
> adds 153 lines and removes 57, the second adds 145 and removes 75. Only the net growth (96 and 70) would be within the
> limit, and no earlier plan counted that way. You don't need to settle how to count. I only need an answer for each
> fix.
>
> ### Question: may these two fixes be larger than their limit?
>
> **1. Warnings and failures that nobody hears** ([#6663](https://github.com/scode/farhelm/pull/6663/changes)). When
> switching agents made permissions riskier, when starting a session was refused or took long, or when a file could not
> be attached, Farhelm showed a message but a screen reader was told nothing. The warning about riskier permissions
> disappears by itself after a few seconds, so it could be missed entirely. Now each of these is marked to be spoken
> when it appears. A file refused beside the prompt in the Farhelm interface is still only shown; the plan left that out
> on purpose.
>
> - **Size.** Of the 153 added lines, 43 are code, 70 are tests, and 40 are the written product rules and the record of
>   why they changed.
> - **Why it is larger.** The estimate was "about 100 lines", so it had no room. Four separate places show these
>   messages. Each needed its change and a test that it is marked to be spoken. For two of them, the slow start and the
>   attachments, the written rules also had to say what is spoken and what is not (the running seconds, for example).
>
> **2. Questions that a screen reader can only partly read**
> ([#6665](https://github.com/scode/farhelm/pull/6665/changes)). Farhelm's warnings about what a delete or a stop
> destroys could already be read; an earlier change fixed that. A screen reader still could not find the line under the
> title of many questions, or the reason when an answer failed. The same went for the steps shown before Farhelm sets up
> a host or uninstalls itself from one (the uninstall steps say what is removed), the address of a host you are about to
> remove or forget, and the status of each session when you act on several. Now all of it can be found.
>
> - **Size.** Of the 145 added lines, 65 are code, 72 are tests, and 8 are written product rules.
> - **Why it is larger.** Triage estimated about 90 lines. The plan included the host setup steps and the list of
>   sessions, because the finding names them too, and kept the estimate at 90, which was too low. Those two parts are
>   about 50 of the added lines. I also added the host's address, which was hidden in the same way (about 20 lines with
>   its tests).
>
> Farhelm's rules already required this behavior, though for the line under a title that is a matter of reading. So both
> findings were recorded in triage without asking you.
>
> The options, for each of the two:
>
> 1. **Accept it at this size** (recommended for both). It is built, its tests pass, and the reviews found no bug in it.
>    About half of the added lines are tests. Nothing about the rest of the plan changes, and the next agent only has to
>    finish the report and hand the plan over for landing.
> 2. **Drop it.** The next agent takes this fix out and puts its finding back in the review queue to be triaged again,
>    or discards it if you say so. The messages stay silent, or the questions stay partly unreadable. The next fix in
>    the plan, which has the reason for a failed answer spoken, builds on the second one, so taking that one out means
>    some rework.
> 3. **Cut it down.** This would get both to about the limit or below. For the first, leaving out the progress of a slow
>    start gives about 95 added lines, and leaving out failed attachments as well gives about 45. For the second,
>    leaving out the host setup steps, the host's address and the list of sessions gives about 75. I don't recommend it:
>    the parts left out are built and tested, they would stay silent or unreadable, and they would need another fix
>    later.
>
> On 2026-12-25 the landing monitor accepted another fix with the same limit, for the microphone name in dictation, at
> about 175 changed lines.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option for both fixes: accept each at the size it has.**

- **Warnings and failures that nobody hears** (#6663) stays as built, at 153 added lines. That includes speaking the
  progress of a slow start and a failed attachment.
- **Questions that a screen reader can only partly read** (#6665) stays as built, at 145 added lines. That includes the
  steps shown before a host is set up or Farhelm is uninstalled from it, the host's address, and the status of each
  session when you act on several.

The limit was there to catch a fix that grows into a different change. Neither did. About half of the added lines are
tests, the rest does what the findings describe, and leaving parts out would keep messages silent that are easy to miss.

This covers the two fixes at about their present size. Small corrections while you finish the plan are fine. If either
fix has to grow by much more, block again. In the report, say how large each fix is and that the landing monitor
accepted it for the maintainer.
