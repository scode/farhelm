# Actions on several sessions cover exactly what was confirmed

Marking several sessions and acting on them does what the question said, for every session it named, and says so when it
doesn't. The same goes for single-session actions that today vanish without a word after you confirm them.

## Goal

- Sessions you confirmed a Stop, Delete, Suspend or Stop and suspend for, but which left the list while the question was
  open, are counted in one window notice that says how many were skipped and why. Sessions that leave it while Farhelm
  checks what is running are counted too, when none of their sandbox's or container's other sessions stay in the action.
- Pressing a sandbox or container action in the marked bar from the keyboard keeps focus on that button while Farhelm
  checks what is running. Cancelling the question that follows returns to the button.
- Skipped rows in the bulk Suspend and Stop and suspend question name the host as other rows do ("Local (this
  machine)").
- The bulk Delete question lists every marked session it covers, also those sharing one sandbox or container, which is
  still deleted once.
- Moving marked sessions to a group moves each of them, also one the filter hides before its turn.
- When the Delete of a shared sandbox or container is refused, every marked session that shared it shows the refusal.
- When opening Hosts, or a failed session listing, stops a marked Suspend during its check, the sessions that were being
  checked say it was not started.
- A confirmed Delete, Stop, Replace, Restart, Suspend or Rename that finds the session busy says it was not started,
  instead of closing as if it had worked.
- When the question for a single Suspend or Stop and suspend can't open because you moved on, the session's row says so,
  whether you started it from the row's menu, the open session or the recovery button.
- Deleting a session whose status Farhelm can no longer read, so that its agent may still be running, asks first even
  with session confirmations skipped. A session merely waiting for its first status after a supervisor restart is
  deleted as before.
- A Shift, Cmd or Ctrl click counts as one when the key was down at the press, even if it is released first.
- While dragging to mark a range, the range matches the row under the pointer also after the area above the list changes
  height.

## Outcomes

- `bulk-confirm-silently-skips-hidden-sessions.md` (`fix spec+code`, PR 3). After confirming, show one window notice
  saying how many sessions were skipped and why, shared by both paths (ordinary and sandbox/container). The alternative
  allowed is updating the question's count and wording as sessions leave. The rule states the behavior. Rule: R-G7ACS.
- `trailing-marked-bar-env-buttons-disabled-drops-focus.md` (`fix code`, PR 1). Draw the bar's button as busy rather
  than disabled while its own check runs, keeping disabled for other reasons, with a test that draws a frame during the
  check.
- `trailing-bulk-env-skipped-rows-raw-host-name.md` (`fix code`, PR 1). Use the shared host naming for skipped rows as
  well, with a test.
- `bulk-delete-omits-sessions-sharing-environment.md` (`fix code`, PR 4). Show a row for every marked session, while
  still deleting the shared sandbox or container once.
- `marked-group-move-leaves-hidden-rows-behind.md` (`fix code`, PR 5). At a queued row's turn, skip it only when the
  listing shows it already in the target group or retired; when the listing doesn't hold it, send the move with its
  original key. Add a test that hides a queued row.
- `shared-environment-delete-refusal-on-one-row.md` (`fix code`, PR 2). Put the refusal on every marked session that
  shared the target. The alternative allowed, keeping their marks, would need R-Q4DVY to change.
- `opening-hosts-cancels-marked-suspend-silently.md` (`fix code`, PR 1). When the recheck empties the action because
  Hosts is open or the listing failed, leave the existing "not started" line on the rows that were being checked.
- `drag-under-question-drops-confirmed-action.md` (`fix code`, PR 6). Either end a live drag when a dialog opens, or
  show "not started, another operation was in progress. Try again." on the row (and in Rename) whenever a confirmed
  action finds the session busy.
- `trailing-single-stop-suspend-moved-on-silent-drop.md` (`fix code`, PR 7). Show the line Hosts already uses on the
  session's row when the question can't open, from all three callers, keeping the existing line shown after a Stop.
- `trailing-skipped-delete-of-refused-host-shows-no-status.md` (`fix spec+code`, PR 10). Either show a status such as
  "Status unknown, may still be running" for a lasting unknown, or add that state to the ones Delete always asks about.
  The status must not flash after an ordinary supervisor restart. The rule states the behavior. Rules: R-CR7XB, R-A2A3P.
- `early-modifier-release-clears-marks.md` (`fix code`, PR 8). For mouse clicks, use the modifier keys held when the
  button went down, with tests for Shift and for Cmd or Ctrl.
- `sweep-header-growth-changes-marked-range.md` (`fix code`, PR 9). Also recheck the pointer's row when the header's
  height changes, or keep the header's height fixed.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### The maintainer's

All of 2026-12-24:

- "Should an action that fails, is refused or is dropped always say so where you are looking?": "Fix them all". What was
  dropped or refused is reported where you acted, or in the notifications if you have moved on. The maintainer added:
  "The only reason not to fix any such things would be a rarity/consequence versus extreme complexity tradeoff."
- "Should a question or approval always show everything you are agreeing to?": "Fix all". Every question shows the whole
  action and what it leads to, or says what it can't show.
- "Should everything work with only the keyboard, and be read out by a screen reader?": "Fix them all".
- "Should every message that says something untrue, or gives advice that can't work, be corrected?": "Fix them all",
  each with the smallest correction that makes it true.
- "How far should 'ignore stray input everywhere' reach?": "Go with the council's opinion." Both findings on marking
  gestures are among the 39 to fix.

### The planner's

- **A notice after Confirm, not a question that counts down.** An open question may lose targets only on conclusive
  evidence (R-G7ACS), and a filter can bring a session back before Confirm. A changing count would also reword the
  question and restart its answer. The notice is the outcome's first choice.
- **The notice covers only what no row can say.** Sessions excluded because of their host already get a line on their
  row (R-KS7NC), and one that is gone or that the user unmarked needs no report. Counting them would report twice or
  wrongly.
- **Busy is reported, and the drag stays alive.** Of the two shapes, the line also covers routes nobody has found and
  keeps the drag behavior accepted on 2026-11-21.
- **The refusal goes on every sharer; marks still clear.** The alternative needs a rule change for no extra benefit.
- **Delete asks about a lasting unknown; no new status.** The outcome allows either. Asking is one condition in the
  check that every Delete shares, and it can't flash. The question already says that the program may still be running. A
  status would need its own form on every surface: muted, blocked, selected, compact and unreachable rows. What it would
  add is an explanation for people who keep confirmations on, and they already get the question.
- **The notice covers the check before a Suspend only where the skip is certain.** A session a filter hides then is
  dropped just as silently (R-97RYH). When its host has no other session left in the action, nothing will be sent to
  that host, whatever the user answers, so the same helper counts it. When another session of the host stays, the
  outcome is still open. Following the hidden one through the question would need state that nothing else needs, and the
  sessions that are left already say what happens to their host. PR 3 names the limit.
- **A Suspend stopped by opening Hosts is not carried on.** Hidden marks are never acted on (R-PTEYX), and the outcome
  rules it out.
- **The sweep rechecks; the header's height is not fixed.** The existing resample covers any cause of movement, while a
  fixed height would clip a bar that wraps in a narrow sidebar.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-KS7NC,
  R-G7ACS, R-CR7XB, R-0CP42, R-BTHWQ, R-A2A3P, R-PAD9D, R-3VXG8, R-4MQ7F.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/` unless they start elsewhere. Everything is in the desktop app. No wire,
helm, supervisor or stored state changes. All twelve findings were checked by reading the code; nothing was run.

### PR 1: marked sandbox and container actions

- **Host name.** `Row::capture` in `session_list/bulk_environment.rs` uses the raw `host_name`. `Target::frozen_as` in
  `session_list/bulk.rs` already builds the shared name (`row_marks::locality`, `identity::named`, "Unknown host" when
  empty). Move those few lines into one helper and call it from both. Test: a skipped row on the local host reads "Local
  (this machine)", beside `one_question_includes_quiet_hosts_and_skips`.
- **Focus.** `EnvControl::draw` in `session_list/marking.rs` passes every unavailable reason to `.disabled`. For
  `Surface::Bar`, use `Button::busy` when the reason is the running check (`CHECKING` in `bulk_environment.rs`) and
  `.disabled` for the rest, as the bar's Restart/Replace does for its wait. The menu item stays as it is. Binding:
  R-0Q647, R-WDCMN, R-DK175. Test: focus the Suspend button, hold the activity reply, draw a frame, and check focus is
  still on it. A quiet reply then moves focus to the marked count, and a question's Cancel returns it to the button.
- **Hosts opened during the check.** `still_shown` clears every row when Hosts is shown or the listing isn't available,
  so `after_activity` has no rows left to explain. In that case only, call the existing `explain` with "not started. To
  confirm this action, try again." on the rows of the action before the recheck that are still marked and not proven
  gone. A row that became ineligible keeps its own reason. Marks stay. R-KS7NC gains a sentence for it. Binding:
  R-PTEYX, R-BTHWQ, R-87FAP. Tests: start the check, open Hosts, answer, close Hosts, and find the line on each row; the
  same with a failed listing; a session unmarked before Hosts opens gets no line.
- A session that a filter hides during the check still drops out of the action. PR 3 counts it when its host has no
  other session left in the action.

### PR 2: a shared Delete's refusal reaches every session

- `run_batch` in `session_list/bulk.rs` skips the later sessions of a host. Have `Batch` remember, for each whole
  Delete, the keys it stood for. When that Delete settles (`advance`'s `next`) and the sender's row holds a failure
  line, put the same words on each of the others through the operation store. Do this also for a session with other work
  in flight, as `not_started` does: the Delete still failed once that work settles.
- `settle` in `session_list/environment_delete.rs` already leaves no line for a missing session or a timeout that
  carries on (R-P529B). Reading the sender's line keeps the others in step without a second classification.
- Marks still clear (R-Q4DVY). Binding: R-87FAP, R-97RYH.
- Known limit, an accepted gap of R-AJ1SR and R-3575J that this plan leaves alone: after the timeout reply no row gets a
  line, and what follows comes from the host's state, the same for every sharing session. While the Delete runs they all
  read "Deleting…". If it then fails and the sandbox or container was already sealed when it began, they all read
  "Delete failed", with Retry in Hosts. Otherwise they go back to their ordinary state, and the reason is only in the
  helm's log.
- That limit reads the same before and after PR 9 of `deletes-finish-or-say-why`, which puts late failures into the
  notices bell. It covers the Delete of one session, also in a sandbox or container, and leaves whole-environment
  Deletes to R-3575J. A shared Delete is always a whole-environment one. Marked sessions of a connected sandbox or
  container get a Delete each: a late failure of one is only in the helm's log or on the host before that plan lands,
  and also in the bell after it. This PR adds nothing to either.
- Tests: a busy conflict shows on both rows and clears the marks; the same when the sharer has a rename in flight;
  success and a timeout leave no line on either.

### PR 3: say which confirmed sessions were skipped

- Add one variant to `Notice` in `notices.rs`, holding the action's name, the count and the reason: the list no longer
  shows them, or it couldn't be read. Suggested words: "Stop skipped 2 sessions because the list no longer shows them."
  Give each posted notice an identity of its own, as an interrupted upload's has (R-HNHN8), because `notices::post`
  merges equal notices: a second action that skips as many sessions for the same reason must show a second banner. Use
  that identity in the ids of the text and of Dismiss.
- Draw it as the voice notice's arm of `banner` in `main_view.rs` does, with a `gpui::Text` that has its own id, so that
  screen readers can read it (R-R6TZG), with the ordinary Dismiss (R-48FS7, R-M97AP). If main already draws every notice
  that way, use what is there.
- One helper counts and posts it. It compares the sessions the action was going to act on (eligible in the action as
  pressed, or in the question as last shown) with the ones left, and counts a session only when the list no longer shows
  it or can't be read. It leaves out:
  - sessions that are gone (`session::listing_proves_gone`) and ones the user unmarked;
  - sessions whose own row explains the skip, such as host-excluded ones;
  - a hidden session covered by a request that really goes out: its host's Suspend, or a whole Delete of its sandbox or
    container, sent for another listed session. If that request then fails, the hidden session gets the same line as the
    others, and shows it once the list shows the session. For the Delete, add it to the keys PR 2 remembers. For the
    Suspend, pass it to where a failure is written on the rows that were sent. Such a session is not held and isn't one
    of the batch's targets, so it keeps its mark.
- Call it from three places:
  - `confirm_bulk` in `session_list/bulk.rs`, which drops hidden targets before `run_batch`. Count after `run_batch` has
    admitted its targets, since a busy sibling can keep the whole Delete from going out;
  - `send_environments` in `bulk_environment.rs`, after its hosts are reserved, since a busy sibling can still hold back
    a host. A Stop and suspend target that is hidden counts, because its Stop is withheld;
  - `after_activity`, comparing the pressed action with what its recheck kept, whether or not a question follows. Here
    count a hidden session only when its host is no longer among the kept action's `groups()`: then that host gets
    nothing, whatever the user answers. For Stop and suspend this holds for every hidden target, because
    `require_complete_stops` withholds its host. Leave out the Hosts and failed-listing case, which PR 1 explains on the
    rows. The recheck at send starts from the shortened action, so nothing is counted twice.
- Post it also when nothing is left to send. Resume has no check to wait for and reports nothing. Skipped sessions stay
  marked, because a batch clears only the marks of the sessions it took on.
- Add `"R-G7ACS"` to `implements_rules` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md` and
  `crates/gui/farhelm-gui/CONTRACT.md`. They own `notices.rs` and `main_view.rs`, which now carry part of the rule.
- Known limit: when a filter hides one session of a host during a plain Suspend's check and another stays in the action,
  nothing is posted for the hidden one, and it gets no failure line. The rows of the sessions that stay say when their
  host is held back, refused or not asked about. If those then leave the list too, the notice counts only them.
- Not built: a list of names in the notice, a way to retry from it, or carrying a session hidden during the check
  through the question.
- The queued plan this one waits for adds Restart/Replace to the same question. The helper must cover that form too,
  leaving out the sessions that plan explains on their rows.
- Tests: extend `a_changed_target_rewords_the_question_which_never_gains_one` (a hidden, b sent, notice for one); all
  hidden; a failed listing; a collapsed group; one deleted and one hidden give a notice for one; two sessions sharing an
  unconnected sandbox with one hidden give one Delete and no notice, and a refusal shows on both; the same with the
  shown one busy gives no Delete and a notice; a hidden Suspend target shows its host's failure and no notice is posted;
  a session the question already listed as skipped isn't counted when a filter hides it; two confirmations that each
  skip two sessions show two banners, and dismissing one leaves the other; `filtering_a_stop_target_withholds_its_host`
  counts the hidden one; a hidden Suspend target counts when a busy sibling holds back its host, and not when the host
  is suspended; one of two hosts' sessions hidden during a quiet check gives a notice for one; one of two sessions on
  the same host hidden during a Suspend's check gives none, whether the question is confirmed or cancelled; the same for
  Stop and suspend gives a notice for one, and the host isn't suspended; the only marked session hidden during the
  check, which still asks nothing (`a_host_that_loses_its_only_target_asks_nothing`) and now posts the notice; and the
  notice's words are exposed as an accessible node.

### PR 4: a row for every session a Delete covers

- `drawn` in `session_list/bulk.rs` drops the second and later whole-environment targets of a host. Delete it and draw
  every target. The first of each environment carries the full warning. Later ones carry a short line, readable without
  the first row, that this session is deleted with its whole sandbox or container and everything in it. Build it from
  `ProviderUi::noun()`, as `session_list/menu.rs` does for its own sentence.
- `run_batch` already sends the Delete once and doesn't change. Update the module docs on environment sessions.
- Binding: R-MVW5B, R-FMMJV, R-F6ZZ7. `warnings-name-the-loss` may change the warning's words; keep whatever main has.
- Test: `an_unconnected_environments_marked_sessions_share_one_whole_delete` expects rows a and b, b's status and its
  line saying it is deleted, and still one request.

### PR 5: group moves reach hidden sessions

- `MarkedMoves::advance` in `session_list/groups.rs` calls `eligible_member` at each turn, which is false for a row the
  filtered listing doesn't hold. At that point, skip only a row the listing holds that is already in the target group or
  retired, and send otherwise with the original key. `Queued::changed_since_press` in `bulk.rs` is the precedent.
- Keep the strict check when the move is accepted (`move_marked`, `send_drop`).
- `pin_drag::crossed_after` returns early for a row the listing doesn't hold, so a hidden row leaves the held order
  alone.
- Binding: R-7VQSH, R-97RYH, R-TFVJE, R-C4JFM, R-F23P4.
- Tests: move a and b, hide b before a's reply, and b's request still goes out; a queued row that has meanwhile joined
  the group sends nothing.

### PR 6: a confirmed action that can't start says so

- `send_delete` (`delete.rs`), `send` in `environment_delete.rs`, `stop.rs`, `restart.rs` and `environment.rs`, and
  `send_as` (`replace.rs`), all under `session_list/`, only log a busy refusal. Call the existing `bulk::not_started`
  there for `NotStarted::Busy` only. Its words would be untrue for the other refusals these functions log. Bulk actions
  don't go through these functions, so no row gets two lines.
- Two of them return earlier without even a log. `environment_delete.rs` does so while the environment is being deleted,
  which `not_started` already words. `environment.rs` does so when a launch or a host change rules the action out
  (`lifecycle_refusal`): leave those words on the row. PR 7 writes the same line, so one helper can serve both.
- `save` in `session_list/rename.rs` logs "name not sent". Show "Not saved: another operation was in progress. Try
  again." where Rename shows a refused save, keep the typed name, and clear it on the next save. "Not saved: " plus the
  store's `BUSY_REASON` is the existing pattern (`templates/save_panel.rs`). Keep this in Rename, not in every user of
  the shared draft. Naming a group for one session uses the same editor and gets the line too.
- Binding: R-08Z5Q, R-0GZCQ, R-DEXZZ, R-97RYH, R-NFHE1, R-NX2GG, R-XRY0V, R-NNG26.
- The line survives the drag's own move when that succeeds, since a success doesn't clear a line noted during the
  request. A refused move replaces it with its own reason.
- Tests: lift a drag, open Delete by keyboard, release on a valid spot with the move's reply held, confirm: one move, no
  Delete, and the line on the row, also after the move succeeds. One each for Stop, Replace and Restart, for a Suspend
  confirmed after a launch started, and for Rename's Save.

### PR 7: a single Suspend that couldn't ask says so

- In `begin_shown` (`session_list/environment.rs`), let the `ask` closure return whether the question opened. The three
  callers already have that answer and drop it: `environment_items` (`session_list/menu.rs`), `environment_action`
  (`session_pane/header.rs`) and `recovery` (`session_list/outcome.rs`). There are no other callers. An error from a
  weak entity's `update` counts as not opened.
- When it didn't open, leave "Session check finished in the background. Choose Suspend again to confirm." on the
  session's row, with "Stop and suspend" for that action. Share the wording with `MOVED_ON` in `hosts/lifecycle.rs`.
- When a launch started meanwhile (`lifecycle_refusal`), leave that refusal's own words.
- Write it through `bulk::leave_line`, which keeps a line left after a Stop, with its button, and adds this beside it.
  Write it also while the session has other work in flight. A refusal of that work replaces it.
- Binding: R-V4P1S, R-8E0C9, R-97RYH, R-FYHV7, R-ETMN8, R-N0VYH, R-CCZG5, R-VFSWX.
- Tests: moving on from the row menu; from the open session, extending
  `a_suspend_question_waiting_on_activity_does_not_follow_the_selection`; from the recovery button, whose line and
  button stay; and a launch starting during the check.

### PR 8: the keys held at the press decide

- The row's click handler in `session_list/row.rs` reads the modifiers at release. For a mouse click, pass the ones held
  at the press (`mouse.down.modifiers`) to `Gesture::from_modifiers`. Keyboard activation doesn't change.
- Binding: R-AE8SZ, R-M35J3, R-XMZWD, R-TH1N5, R-XHXP5, R-CEG08, R-G9KB0.
- Tests: press with Shift, and with Cmd or Ctrl, release without it: a range and a toggle, and the open session stays.

### PR 9: the range follows the pointer when the list moves

- `session_list.rs` schedules `resample_sweep_after_layout` only when the listed sessions change. Schedule it after
  every frame drawn during a sweep instead. It is one hit test, and it redraws only when the endpoint changes.
- A redraw that a recheck caused schedules no further recheck. Otherwise a longer range that wraps the marked bar and a
  shorter one that unwraps it could alternate. This needs one flag on the sweep. The next pointer move or the release
  still corrects what is left.
- Binding: R-1NXGE, R-1S0AG, R-6A4K7 (schedule it after layout, as today).
- Uncertain: how much the header's height really changes and at which widths the bar wraps. Neither was measured.
- Test: in a sidebar narrow enough for the bar to wrap, move once to just inside a row's edge, draw, and compare the
  marks before and after releasing at that point. `drag_to` in `shift_drag_tests.rs` looks positions up again on each
  move, so use a fixed point. If no width reproduces it, log that and test the recheck directly.

### PR 10: Delete asks when Farhelm can never read the status

- `SessionInfo::unknown_authoritative` (`crates/farhelm-proto/src/lib.rs`) is already true only for a chat-style agent
  whose host the supervisor refused for good. In `session_list/delete.rs`, make `asks_row` ask, whatever the switch
  says, when the status is unknown and this field is set. The single and the bulk Delete both use it, and the question
  already says that the status is unknown and the program may still be running and will be killed.
- Put the condition beside `asks_despite_skipping`, not in it: that function answers for open tabs only, and the plan
  this one waits for reuses it for Replace. The header's hover help (`hover_help` in `session_pane/header.rs`) has to
  read both, so that it still says "asks to confirm".
- `skip_session_confirmations_help` in `environment_ui.rs` names the new exception, for example "or one whose status
  Farhelm has permanently lost". It must not read as covering a session that is still waiting for its first status.
- Comments that list what always asks go stale: the module docs and the docs of `asks_row` and `SessionList::delete` in
  `session_list/delete.rs`, the module docs of `session_list/bulk.rs` ("Ask once, or not at all"),
  `session_list/menu.rs`, `hover_help` in `session_pane/header.rs`, `skip_session_confirmations_help`, and the comment
  on `SkipSessionConfirmations` in `settings/choices.rs`. Where one only repeats the list, cite R-CR7XB instead.
- A session merely waiting for its first status after a supervisor restart keeps the field unset, so its Delete is
  skipped as today. So is a refused one until the supervisor has refused its host again. A refused session that failed
  keeps showing Error and follows the ordinary rules.
- Not built: a new status on the row. Stop, Replace and Restart don't change.
- Binding: R-MSEN9, R-KJ5VF, R-PAD9D, R-T55JR, R-8F034, R-PR742, R-12H9H.
- Tests, with confirmations skipped: such a session's Delete asks from the row menu, the header and its shortcut; one
  such session makes a bulk Delete ask about all; a blocked one asks too; one with a passing unknown, and a refused one
  that shows Error, are still deleted at once; Restart/Replace of an unreadable session behaves as before; the header's
  help says it asks; and the switch's help names the exception.

## PR stack

| #  | Bookmark                    | Findings                                                                                                                                                | Size | Rule files edited                                                                                                                                                                           |
| -- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-marked-suspend`         | `trailing-bulk-env-skipped-rows-raw-host-name`, `trailing-marked-bar-env-buttons-disabled-drops-focus`, `opening-hosts-cancels-marked-suspend-silently` | ~110 | `CONTRACT/session-list.md`                                                                                                                                                                  |
| 2  | `02-shared-delete-refusal`  | `shared-environment-delete-refusal-on-one-row`                                                                                                          | ~50  | none                                                                                                                                                                                        |
| 3  | `03-skip-notice`            | `bulk-confirm-silently-skips-hidden-sessions`                                                                                                           | ~200 | `CONTRACT/destructive-consent.md`; manifests of `layers` and `crates/gui/farhelm-gui`                                                                                                       |
| 4  | `04-delete-names-all`       | `bulk-delete-omits-sessions-sharing-environment`                                                                                                        | ~50  | none                                                                                                                                                                                        |
| 5  | `05-group-move-hidden`      | `marked-group-move-leaves-hidden-rows-behind`                                                                                                           | ~60  | none                                                                                                                                                                                        |
| 6  | `06-refused-after-confirm`  | `drag-under-question-drops-confirmed-action`                                                                                                            | ~90  | none                                                                                                                                                                                        |
| 7  | `07-suspend-moved-on`       | `trailing-single-stop-suspend-moved-on-silent-drop`                                                                                                     | ~80  | none                                                                                                                                                                                        |
| 8  | `08-press-modifiers`        | `early-modifier-release-clears-marks`                                                                                                                   | ~35  | none                                                                                                                                                                                        |
| 9  | `09-sweep-recheck`          | `sweep-header-growth-changes-marked-range`                                                                                                              | ~40  | none                                                                                                                                                                                        |
| 10 | `10-unreadable-delete-asks` | `trailing-skipped-delete-of-refused-host-shows-no-status`                                                                                               | ~70  | `CONTRACT/destructive-consent.md`, `CONTRACT/session-status-row.md`, `CONTRACT/agent-integration.md`, `CONTRACT/sessions-delete.md`, `CONTRACT/session-view.md`; manifest of `session_list` |

PRs 3 and 10 also add their dated entries to `spec-lore/HISTORY.md`. PRs 1, 3, 4 and 10 name their new tests in the
`enforced_by` lists of R-KS7NC, R-G7ACS, R-MVW5B, R-FMMJV, R-CR7XB and R-A2A3P. The other PRs may do the same for the
rules their tests enforce. PRs 8 and 9 stay apart because they change different code.

## Dependencies

- `always-ask-before-hidden-loss`: it changes R-CR7XB, R-G7ACS, R-BTHWQ, R-0CP42 and R-3VXG8, which this plan also
  changes, and extends the bulk question and `confirm_bulk` to Restart/Replace, which PR 3 has to cover. It waits in
  turn for `menus-act-on-what-you-chose`, which changes what a press on the marked bar admits.

The triage plan `rules-hosts-and-app` adds a line on the same lasting unknown to R-A2A3P or R-NDD3T. The two agree,
since the session still shows no status, so neither waits for the other. Whichever comes second keeps one line that says
both things. That plan also corrects R-4MQ7F's sentence on the last known status, and PR 10 changes other sentences of
the rule: keep both edits.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/bulk-actions-cover-what-you-see`: after claiming the plan, find its directory with
`cargo xtask records path plan/bulk-actions-cover-what-you-see`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/bulk-actions-cover-what-you-see/<nn>-<short-name>`.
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
`farhelm-plan-bulk-actions-cover-what-you-see-watchdog.json` in the parent directory of the executing checkout, never in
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

Consent and questions:

- R-MSEN9: a confirmation authorizes only what the question said; a skipped one only what the screen showed.
- R-9BG71, R-5939G: requests carry the shown state as a precondition, in bulk too.
- R-MVW5B, R-T55JR: the bulk question has one row per target with status, name, full host and effect, and says what it
  stops.
- R-FMMJV, R-F6ZZ7, R-V46F9, R-V1F7P, R-HE8FA, R-KDK57: a shared sandbox or container is deleted once, each row names
  that consequence, and no Delete widens to the whole one by itself.
- R-KZ5JW, R-T5Y4Q, R-PAD9D, R-HXPNJ: the questions asked even with confirmations skipped stay.
- R-P529B, R-AJ1SR, R-3575J: which Delete an environment session gets, and what a timeout and a later failure do.
- R-08Z5Q, R-0GZCQ: an answer that can't be carried out shows a refusal, and a dialog never closes as if it had worked.
- R-BW9DK, R-DAVT7, R-CYFE7, R-45WFZ, R-MND9D, R-DT3YT: how an open question is reworded and what its answer covers,
  also with PR 4's extra rows.
- R-849X5, R-NJQ00: work elsewhere doesn't lock the bulk buttons, and a line or notice blocks nothing.
- R-X3S14, R-PWN9D: the Delete shortcut and the top row ask as the header's Delete does.
- R-YNKQ8, R-4PAGG, R-16YDR: where PR 10's and PR 4's questions start, and that the keyboard reaches all their text.
- R-G9KB0, R-XRNS6, R-YT23K, R-2TZ5M: a press acts on what was shown, and live state may only refuse.
- R-K3WPG, R-1N89H, R-5ZTSZ: Delete works in any state, and its failure stays visible.
- R-HEN3Y, R-4B1FS, R-T6SEX, R-QJK5S, R-ZHVGQ, R-9H18Q: when Restart and Replace ask and which rows they explain, as the
  plan this one waits for leaves it.

Marked sessions:

- R-PTEYX, R-83Z5B, R-RBXFM: hidden marks are kept and never acted on; only a complete listing prunes marks.
- R-X4PSX, R-RY01J, R-KS7NC, R-M9ES0: which targets drop out, and which rows explain it.
- R-Q4DVY, R-EG5RF: when marks clear.
- R-87FAP, R-97RYH, R-FYHV7: failures stay on the affected rows and are never lost silently.
- R-7VQSH: an admitted target that a filter hides is still sent under its own key.
- R-YRP81: one request at a time per host for Stop and Delete, one per host for Suspend.
- R-TFVJE, R-0CXN2, R-RJ1P1, R-CGSJ0, R-C4JFM, R-F23P4: what a move of several sessions skips, reports, sends and holds.
- R-AE8SZ, R-M35J3, R-XMZWD, R-TH1N5, R-XHXP5, R-CEG08: what each click and Shift drag marks.
- R-1NXGE, R-1S0AG, R-7PYY6, R-PC5WR, R-NX2GG: how a sweep samples, what cancels a drag, and where one may land.
- R-6A4K7: a redraw asked for before layout is dropped.

Suspend, Rename, focus and notices:

- R-DEXZZ: a session with a pending action refuses a competing one.
- R-V4P1S, R-8E0C9, R-51X61, R-35JH4, R-2805S, R-1AA63, R-DJG9G: a late result opens nothing over what the user turned
  to and takes no focus; a late question starts on Cancel.
- R-0Q647, R-WDCMN, R-DK175, R-S0XCJ, R-QTNR6, R-KR9GC: where focus goes after Cancel, after Confirm, and when nothing
  holds it.
- R-9K1CK: a held Enter never answers a question that just appeared.
- R-ETMN8, R-N0VYH, R-0QQ0X: when Suspend is refused and when it asks.
- R-VFSWX, R-CCZG5: the lines and recovery button after a Stop and suspend.
- R-XRY0V, R-NNG26, R-KBJZH, R-RBT5F, R-68T9A, R-NFHE1, R-SPGRC: Rename and group naming keep the draft, never retry,
  and give the shared busy reason after their own lead-in.
- R-48FS7, R-M97AP, R-PNXHJ, R-FVDZW, R-HNHN8: notices go through the notice center in an existing style and don't move
  focus, and equal wording never hides a new one.
- R-R6TZG: consent, warning and status text reaches screen readers.
- R-2N7QS, R-KD04V, R-SWM7Z, R-B403W, R-KEJ14, R-YDC47, R-E2H8W: no action is tracked across a reset of the connection,
  and commands go in the user's order.

Status:

- R-NDD3T, R-2FVZK, R-3RDST, R-CYAAA: what a session without a status shows, and that Restart doesn't ask about it.
- R-ZXCRA, R-3N5WK, R-12H9H: a blocked session reads waiting, and no guard reads the mark.
- R-N0Z5E, R-BDDCN, R-CF6Z6, R-PR742, R-8F034: when an unknown is lasting, and how it reaches the app.

General:

- R-KJ5VF: controls that do the same thing behave the same.
- R-7KPFS, R-N9C6S: a host's name is drawn only as host text.
- R-48XTJ, R-C2J4H, R-H9ZJQ: provider wording comes from `environment_ui.rs`, with no provider branch in shared code.
- R-SMCM7, R-4DGJ9, R-F64VS: decisions are recorded in the history.

### Must change

`always-ask-before-hidden-loss` edits R-G7ACS, R-CR7XB, R-0CP42, R-BTHWQ and R-3VXG8 first. Apply each change below to
the text on main and keep that plan's additions.

- **R-KS7NC** (`CONTRACT/session-list.md`), PR 1. Follows from the outcome
  `opening-hosts-cancels-marked-suspend-silently.md`, which settles the behavior. The summary stays.
  - Current detail: "Check the marks, host phase and pending launches again after the reads and before dispatch."
  - Proposed detail: after that sentence, "If Hosts is open or the session listing failed when the reads finish, send
    nothing (R-PTEYX) and say on each checked row that is still marked that the action was not started. A row with its
    own reason shows that reason instead."
- **R-G7ACS** (`CONTRACT/destructive-consent.md`), PR 3. Follows from the outcome, which names the rule. What Confirm
  may act on doesn't change.
  - Current summary: "Confirm only the identities and effects shown (accepted same-text failed-run re-arming gap in
    detail). Changes reword in place and never dispatch. A question can lose targets but never gain them, and closes
    when none remain."
  - Proposed summary: the same, plus "After a confirmed bulk question or a finished activity check, a window notice
    reports the sessions skipped because the list no longer showed them or could not be read (exceptions in detail)."
  - Current detail: "On Confirm drop only hidden, unmarked or host-excluded targets (R-X4PSX, R-KS7NC)."
  - Proposed detail: after that sentence, "One window notice then says how many sessions an action was to cover were
    skipped and why: the list no longer showed them, or it could not be read. It appears even when nothing is sent. It
    leaves out sessions that are gone, that the user unmarked, or whose own row explains the skip. It also leaves out a
    hidden session whose host gets the request anyway for another listed session, by a Suspend or by a Delete of its
    whole sandbox or container (R-FMMJV); if that request fails, the hidden session's row says so too (R-87FAP). The
    same notice covers sessions the list stopped showing during the activity check before a Suspend or Stop and suspend,
    but only when their host has no other session left in the action. Otherwise only the sessions that are left report
    what happens to that host. When Hosts is open or the listing failed as that check ends, the rows explain it instead
    (R-KS7NC). A session already hidden when the press is handled was never part of the action and is not counted."
- **R-CR7XB** (`CONTRACT/destructive-consent.md`), PR 10. Follows from the outcome, which names the rule and allows
  adding this state to the ones Delete always asks about. It tightens consent. The summary stays.
  - Current detail: "Exceptions: an environment session's Delete (R-KZ5JW); any session Delete (single or bulk) while a
    target has an open terminal tab (R-PAD9D, the sessions-delete part); and the questions of R-HXPNJ."
  - Proposed detail: after the open terminal tab clause, add "any session Delete (single or bulk) while a target's
    status is unknown because the supervisor refused its agent's host for good (R-N0Z5E, R-A2A3P);".
- **R-0CP42** (`CONTRACT/destructive-consent.md`), PR 10. Follows from the outcome: the help lists what still asks.
  - Current detail: "notes the exclusions: YOLO, host, trash and configuration-import questions, deleting a session with
    open terminal tabs (R-PAD9D), and deleting a sandbox or container session (R-KZ5JW)."
  - Proposed detail: add "deleting a session whose status Farhelm has lost for good (R-CR7XB)" to that list. The summary
    stays.
- **R-BTHWQ** (`CONTRACT/destructive-consent.md`), PR 10. Follows from the outcome.
  - Current summary: "Bulk Stop and Delete ask once if any target needs confirmation, unless Skip session confirmations
    is on; environment Delete and bulk Delete of any target with open terminal tabs always ask. …"
  - Proposed summary, on the text `always-ask-before-hidden-loss` leaves: "… environment Delete, bulk Delete of any
    target with open terminal tabs, Restart/Replace when it would replace such a target, and bulk Delete of any target
    whose status is lost for good (R-CR7XB) always ask. …" In this order, Restart/Replace doesn't ask about the new
    case.
  - Current detail: "Any environment Delete (R-KZ5JW) or any non-excluded bulk Delete target with an open terminal tab
    (R-PAD9D) forces a question."
  - Proposed detail: after what that paragraph then says about questions being forced, "A non-excluded bulk Delete
    target whose status is lost for good (R-CR7XB) forces one too."
- **R-A2A3P** (`CONTRACT/session-status-row.md`), PR 10. Follows from the outcome, which names the rule.
  - Current summary: "A session with no cached status stays unclassified during the post-restart gap (known gap)."
  - Proposed summary: the same, plus "One whose status is unknown because the supervisor refused its agent's host for
    good also shows none, and its Delete always asks (blocked, Error and restart cases in detail)."
  - Current detail: "Known gap: a session with no cached status shows no status after a supervisor restart until new
    evidence classifies it."
  - Proposed detail: the same, plus "A session whose status is unknown because the supervisor refused its agent's host
    for good (R-N0Z5E) also shows no status, unless it is blocked and reads as waiting (R-ZXCRA). As its agent may still
    be running, its Delete asks even with session confirmations skipped (R-CR7XB). A refused session that has failed
    keeps showing Error and follows the ordinary Delete rules. After a supervisor restart, a refused session counts as
    merely waiting for its status until the new supervisor refuses its host again."
- **R-4MQ7F** (`CONTRACT/agent-integration.md`), PR 10. Follows from the same outcome: the rule lists where status
  matters, and Delete is missing.
  - Current summary: "It affects Restart and Suspend prompts (R-4ANQM, R-0AT2H), …"
  - Proposed summary: "It affects Restart, Suspend and Delete prompts (R-4ANQM, R-0AT2H, R-CR7XB), …"
  - Current detail: "A wrong status can affect whether Restart or Suspend asks, …"
  - Proposed detail: "A wrong status can affect whether Restart, Suspend or Delete asks, …"
  - Manifest: `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` adds `"R-4MQ7F"` to `implements_rules`.
- **R-PAD9D** (`CONTRACT/sessions-delete.md`), PR 10. A pointer that keeps the detail true. The summary stays.
  - Current detail: "Delete's confirmation names the main program or open tabs when present, unless session
    confirmations are skipped."
  - Proposed detail: the same, ending "… unless session confirmations are skipped (R-CR7XB lists what still asks)."
- **R-3VXG8** (`CONTRACT/session-view.md`), PR 10. Its short list of the switch's limits would be incomplete. The
  summary stays, and so does the sentence about Replace that `always-ask-before-hidden-loss` adds.
  - Current detail: "Beyond R-CR7XB (what the switch skips, and its limits for environment sessions and sessions with
    open tabs): …"
  - Proposed detail: "Beyond R-CR7XB (what the switch skips, and what it still asks about): …"
- **`spec-lore/HISTORY.md`**, under "Destructive consent", as R-SMCM7 and R-4DGJ9 ask:
  - PR 3: "2026-12-24 (R-G7ACS): the maintainer decided that an action that is dropped always says so where the user
    acted, or in the notifications. A bulk action now reports in one window notice how many listed sessions were skipped
    because the list no longer showed them or could not be read. Updating the question's count as sessions leave was the
    accepted alternative; source: triage outcome `bulk-confirm-silently-skips-hidden-sessions.md`."
  - PR 10: "2026-12-24 (R-CR7XB, R-0CP42, R-BTHWQ, R-A2A3P): the maintainer decided that a question always shows
    everything the user agrees to, or says what it can't show. Delete of a session whose agent's host the supervisor
    refused for good now asks also with session confirmations skipped. Showing a status for it was the accepted
    alternative. This extends the 2026-12-22 entry on R-PAD9D, R-CR7XB, R-0CP42 and R-BTHWQ, which otherwise stands;
    source: triage outcome `trailing-skipped-delete-of-refused-host-shows-no-status.md`."

### Concerns

Concern triggers in root `INTERNALS.md`:

- R-3BX7G (helm and supervisor messages): no. PR 10 reads a field that is already sent.
- R-6D400 (terminal and agent hosts): no. Desktop app only.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (what survives a restart): no. Lines, notices and marks stay in memory.
- R-QMPWJ (sessions started by an older version): no. A row without the field reads as a passing unknown, whose Delete
  behaves as today.
- R-C5698 (installer and updater): no.

Path-independent checklist:

- What an older or newer component sees: no.
- What survives a restart, or what a running session needs after an update: no. After a supervisor restart, a refused
  session's Delete is briefly unasked, as R-A2A3P will say.
- Installer, updater, Mac bundle or release site: no.
- The command line agents are taught, or an agent's terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: yes, `CONTRACT/destructive-consent.md`.
  Questions and results say more, one Delete asks where it didn't, and no action ends anything it didn't before. PR 5
  sends a group move that used to be dropped, which the user had already asked for.
- A per-harness or per-provider branch outside the allowed places: no. PR 4 takes the provider's word from
  `environment_ui.rs`.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-CR7XB**, PR 10: "Exceptions: an environment session's Delete (R-KZ5JW); any session Delete (single or bulk) while
  a target has an open terminal tab (R-PAD9D, the sessions-delete part); any session Delete (single or bulk) while a
  target's status is unknown because the supervisor refused its agent's host for good (R-N0Z5E, R-A2A3P); a Replace,
  single or bulk, that would close an open terminal tab; the Mac's `Cmd+W` right after a shown terminal tab went
  (R-X3S14); and the questions of R-HXPNJ."
- **R-0CP42**, PR 10: "Its help notes the exclusions: YOLO, host, trash and configuration-import questions, deleting or
  replacing a session with open terminal tabs (R-PAD9D, R-CR7XB), deleting a session whose status Farhelm has lost for
  good (R-CR7XB), deleting a sandbox or container session (R-KZ5JW), and, on a Mac, the `Cmd+W` pressed right after a
  shown terminal tab went (R-X3S14)."
- **R-BTHWQ**, PR 10: "Bulk Stop and Delete ask once if any target needs confirmation, unless Skip session confirmations
  is on; environment Delete, bulk Delete of any target with open terminal tabs, Restart/Replace when it would replace
  such a target, and bulk Delete of any target whose status is lost for good (R-CR7XB) always ask."
- **R-PAD9D**, PR 10: "Delete's confirmation names the main program or open tabs when present, unless session
  confirmations are skipped (R-CR7XB lists what still asks)."
- **R-3VXG8**, PR 10: "Beyond R-CR7XB (what the switch skips, and what it still asks about): the session view's skipped
  questions are the top row's Stop, Delete, Replace and Restart, the interrupted card's Replace, and tab Close, and each
  acts with the screen's consent and the existing guards."
- **R-4MQ7F**, PR 10: "It affects Restart, Suspend and Delete prompts (R-4ANQM, R-0AT2H, R-CR7XB), agent-requested
  prompt delivery (R-6Z7RJ), terminal dictation delivery (R-D30DP) and idle auto-suspend of billed environments
  (R-AM9XZ)."
- **R-4MQ7F**, PR 10: "A wrong status can affect whether Restart, Suspend or Delete asks, whether the supervisor
  delivers an agent-requested prompt, and whether an environment freezes after the idle timeout."

## Release note

No release note needed.
