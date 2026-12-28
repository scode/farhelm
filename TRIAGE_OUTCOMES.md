# Triage outcomes

## trailing-stale-press-after-disabled-release.md

- Outcome: `fix code`
- Assessment: You press a button just as it becomes unavailable and let go. The button keeps the press, and if the very
  next mouse release lands on it after it works again, it fires. That can approve a request, stop a turn or close a
  shell. Confirmed for all grouped controls (approval answers, Add host, Stop turn, Skip in a form, Keep sessions
  running, refused confirmations, tab close, marked Restart/Replace). Checked on main (`18aa078e2`) by reading the code,
  not reproduced. A busy button drops its click listener, and `vendor/gpui/src/elements/div.rs` clears a pending press
  only while such a listener exists. Any release elsewhere clears it once the button works again. Bucket: `highest`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix code`. It follows their
  2026-12-24 ruling "Ignore stray input everywhere" (a press counts only for what it began on).
- Completion criteria: A press ends when its button becomes unavailable, for every button, preferably at the shared
  cause in the vendored GPUI (with its patch file, `vendor/README.md`) and not control by control. Tests cover an
  approval answer and a tab close: press, unavailable, release, available again, press elsewhere, release on the button.
- Execution: pending

## trailing-wayland-double-close-delay.md

- Outcome: `fix code`
- Assessment: On Linux, if the app stalls between the clicks of a double-click, the second counts as a new click. It can
  close a second tab or answer a question that just appeared. Confirmed from the calculation; how often such stalls
  happen was not measured. Checked on main (`18aa078e2`) by reading the code, not reproduced.
  `vendor/gpui_platform_linux/src/linux/wayland/client.rs` measures the time between handling two presses, not the time
  the events carry. Farhelm's Linux build has no X11. Bucket: `highest`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix code`.
- Completion criteria: Count double-clicks by the events' own timestamps, with wrapping subtraction. A test covers a
  late second press and two slow, separate clicks. Update the vendored patch file (`vendor/README.md`).
- Execution: pending

## trailing-marked-menu-shift-before-close.md

- Outcome: `fix spec+code`
- Assessment: The menu for several marked sessions sits at the bottom of the window and loses an item. For one frame it
  is drawn lower, so a click meant for Pin can hit Delete. Partly correct: running sessions and Replace now ask first
  unless confirmations are skipped, so what remains unasked by default is Delete of ended sessions without tabs. Press
  and release must both fall within that frame. Checked on main (`18aa078e2`) by reading the code
  (`session_list/marking.rs`), not reproduced. Bucket: `highest`, for Delete.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix spec+code`. Rule to change:
  R-2805S.
- Completion criteria: On the frame where the marked menu closes because its actions changed, no item can be chosen, as
  the single-session menu already does. Tests cover Delete (a session becoming unread) and Restart/Replace (a mute
  running out) in a menu at the window's bottom edge. R-2805S says so for the marked menu.
- Execution: pending

## trailing-upload-failure-shifts-discard.md

- Outcome: `fix spec+code`
- Assessment: You sent one dictated recording and are looking at a second. The first upload fails, and that recording
  takes the second's place under the same buttons just before you click Discard. The first recording, possibly the only
  copy, is deleted at once. Confirmed, and wider than the finding: the swap only has to beat the user's reaction time,
  not a single frame. Old recordings that finish loading at startup can cause the same swap. Checked on main
  (`18aa078e2`) by reading the code (`voice/recordings.rs`, `kept` and `offer`), not reproduced. Bucket: `highest`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix spec+code`. The option's
  explanation said that the recording on screen stays in place until the user deals with it. Rule to change: R-3J7J9
  ("Show the oldest first").
- Completion criteria: A recording shown in its session's bar stays there until the user deals with it. One that comes
  back or is loaded meanwhile waits behind it, and the count updates. Tests cover a failed upload and a late startup
  load.
- Execution: pending

## trailing-shared-replace-notice-changes-target.md

- Outcome: `fix spec+code`
- Assessment: Two Replace with launches fail one after the other. The second takes over the notice as the user clicks
  Open launcher, and its form opens. Mostly fixed by #6868, which names titled sessions in the notice and form. What
  remains: the button and Dismiss act on the newest failed launch, not the one shown, and for an untitled session the
  form says only "delete the current one", which may not be the session on screen. Checked on main (`18aa078e2`) by
  reading the code (`launcher/launch.rs`, `launcher/view/search.rs`), not reproduced. Bucket: `high` for the untitled
  case, otherwise `other`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix spec+code`. The item's text
  named both parts below. Rules to change: R-9JKB8, and R-G2CDR if its text needs it.
- Completion criteria: The form identifies an untitled session by folder and host. Open launcher and Dismiss act on the
  failed launch the notice showed when the press began. Tests cover both.
- Execution: pending

## trailing-collapsed-group-still-marked.md

- Outcome: `discard`
- Assessment: Collapsing a sidebar group and clicking bulk Delete before the next frame includes the group's marked
  sessions. The code does this, but whether it is a defect is doubtful: the sessions were marked and on screen in the
  last frame shown. Both clicks must fall within about 16 ms. Checked on main (`18aa078e2`) by reading the code
  (`session_list/bulk.rs`), not reproduced. Bucket: `other` suggested.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `discard`.
- Completion criteria: Remove the queue item without a spec or code change.
- Execution: pending

## trailing-delayed-cancel-new-recording.md

- Outcome: `discard`
- Assessment: A live recording fails at the instant an earlier one reopens in its place, while the mouse is already down
  on Send, and the earlier one is sent unasked. Partly correct: the loss of earlier speech on Cancel was fixed by #6840.
  Only one route remains, and it needs several events within one frame. Checked on main (`18aa078e2`) by reading the
  code (`voice/overlay.rs`, `voice/controller.rs`), not reproduced. Bucket: `other` suggested.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `discard`.
- Completion criteria: Remove the queue item without a spec or code change.
- Execution: pending

## trailing-replace-reveal-before-presentation.md

- Outcome: `discard`
- Assessment: The user scrolled a session's permission question out of view and presses Enter twice within about a
  frame. The first press brings it back and the second answers it before it is visible. Confirmed as a mechanism. The
  question was unchanged and already read, and holding Enter does not trigger it. Checked on main (`18aa078e2`) by
  reading the code (`session_list.rs`, `reveal_answer`), not reproduced. Bucket: `other` suggested.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `discard`.
- Completion criteria: Remove the queue item without a spec or code change.
- Execution: pending

## trailing-skipped-frame-clear-click.md

- Outcome: `discard`
- Assessment: The slash menu skips its 400 ms pause if it moves and returns within one frame. The harm the finding
  feared is gone: rows are frozen while the menu is open (#6821), and `/clear` is refused while work runs or messages
  wait (#6723). A mismatch with the wording of R-51AQN remains, without a known harmful result. Checked on main
  (`18aa078e2`) by reading the code (`direct_agent/slash.rs`), not reproduced. Bucket: `other`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `discard`.
- Completion criteria: Remove the queue item without a spec or code change.
- Execution: pending

## trailing-saved-take-hides-quit-warning.md

- Outcome: `fix code`
- Assessment: One undelivered recording is waiting, the disk fills, and a second is kept only in memory. The bar says "1
  of 2 recordings" and "Saved on this computer", which is true only of the first, so quitting loses the second.
  Confirmed. A warning added in #6829 shows only while recording. Checked on main (`18aa078e2`) by reading the code
  (`voice/recordings.rs`, `voice/notice.rs`), not reproduced. Bucket: `highest`.
- Decision: One question settled 4 findings: "Should Farhelm fix misleading messages about whether dictated speech is
  safe?" The maintainer chose "Fix items 10, 11, 13, drop 12" on 2026-12-28. For this finding that means `fix code`.
  R-3J7J9 already requires saying that quitting loses a recording the disk can't take.
- Completion criteria: While any recording waiting in a session isn't saved, the user is told that quitting loses it,
  also when the bar shows a saved one, and it is clear that the warning is about another recording than the one shown. A
  test covers two waiting recordings with different outcomes. Shares its fix with `trailing-dismissed-save-failure.md`.
- Execution: pending

## trailing-dismissed-save-failure.md

- Outcome: `fix spec+code`
- Assessment: The user switches sessions while dictating, is told the recording is saved, and hides the notice. Saving
  then fails and nothing tells them. Confirmed. Needs a disk that is slow for seconds and then fails. Checked on main
  (`18aa078e2`) by reading the code (`voice/recordings.rs`, `not_saved`), not reproduced. Bucket: `highest`.
- Decision: One question settled 4 findings: "Should Farhelm fix misleading messages about whether dictated speech is
  safe?" The maintainer chose "Fix items 10, 11, 13, drop 12" on 2026-12-28. For this finding that means
  `fix spec+code`. Rule to change: R-3J7J9 (how long Hide notice lasts).
- Completion criteria: A failed save brings a hidden notice back with the warning. Hiding the notice that already says
  so still works. A test covers hiding first and failing later, with another session open.
- Execution: pending

## trailing-recovery-blocks-new-recording-saves.md

- Outcome: `discard`
- Assessment: At startup Farhelm loads all undelivered recordings before saving a new one, but already says "Saved on
  this computer". Quitting or crashing before loading ends loses the new recording. Confirmed. A few old recordings are
  expected to load in well under a second, which was estimated and not measured. Checked on main (`18aa078e2`) by
  reading the code (`voice/recordings.rs`, `write_recordings`), not reproduced. Bucket: `highest`.
- Decision: One question settled 4 findings: "Should Farhelm fix misleading messages about whether dictated speech is
  safe?" The maintainer chose "Fix items 10, 11, 13, drop 12" on 2026-12-28. For this finding that means `discard`.
- Completion criteria: Remove the queue item without a spec or code change.
- Execution: pending

## trailing-escape-hint-discards-dictation.md

- Outcome: `fix spec+code`
- Assessment: While dictating in a chat, the hint below the prompt can say "Esc closes" (the slash menu) or "Esc cancels
  the turn". Escape discards the recording first. Confirmed. The hint shows only for agents that report no model, effort
  or permission setting. Checked on main (`18aa078e2`) by reading the code (`direct_agent/view/prompt_strip.rs`), not
  reproduced. Bucket: `highest`, borderline, since nobody has shown a user acting on the hint.
- Decision: One question settled 4 findings: "Should Farhelm fix misleading messages about whether dictated speech is
  safe?" The maintainer chose "Fix items 10, 11, 13, drop 12" on 2026-12-28. For this finding that means
  `fix spec+code`. The item's text said that the hint is hidden while dictating and Escape itself stays as it is. Rule
  to change: R-P8XKC.
- Completion criteria: The hint, visible and accessible, is hidden from when the microphone opens until dictation ends,
  and returns afterwards. No change to what Escape does. A test covers an open slash menu and a running turn.
- Execution: pending

## trailing-interrupted-microphone-buffer-loss.md

- Outcome: `fix code`
- Assessment: The user dictates while the app is busy and then switches sessions. Audio that the app has received but
  not yet processed is dropped, so the kept recording lacks its last words, or there is no recording at all. Confirmed.
  The loss is as long as the app is behind. Checked on main (`18aa078e2`) by reading the code (`voice/controller.rs`,
  `stop_and_keep` and its siblings; the queue in `voice/mod.rs` is unbounded and drained only by a GUI task), not
  reproduced. R-22S1P (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`): "Only cancellation discards audio already
  received". Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": a rule states the behavior, the code contradicts it, and the fix follows. The page listed it, and the
  maintainer did not object.
- Completion criteria: On every ending except Cancel, audio already received goes into the recording it belongs to
  before that is kept or uploaded, never into a later one. A test sends samples and interrupts before the GUI task runs.
  If this takes more than about 100 lines of diff (code, tests and docs, without this file, the queue removal and the
  changelog fragment), block and bring it back.
- Execution: pending

## trailing-interrupted-recipe-upload-copy.md

- Outcome: `fix code`
- Assessment: While sending a credential to a sandbox or container, Farhelm keeps it in a private temporary file on the
  user's computer. A crash leaves the file behind, and so does an ordinary Quit on macOS, which the finding doesn't
  mention. Clearing the credential later doesn't remove it. Confirmed. SSH hosts use another route. Checked on main
  (`18aa078e2`) by reading the code (`crates/farhelm-helm/src/provisioning/backend.rs`, `install_bytes`;
  `crates/farhelm-desktop/src/lib.rs`), not reproduced. Bucket: `highest`, provisionally: only the user's own account
  can read the file.
- Decision: One question settled 3 findings: "Should Farhelm close three gaps that leave a credential in place longer
  than you asked?" The maintainer chose "Close all three" on 2026-12-28 and agreed with the council's opinion. For this
  finding that means `fix code`.
- Completion criteria: Sending a credential to a sandbox or container never puts it in a named file on the user's
  computer, so neither Quit nor a crash can leave one. Covered by a test.
- Execution: pending

## trailing-moved-export-folder-keeps-copy.md

- Outcome: `fix code`
- Assessment: The user exports settings with credentials and renames the destination folder during the write. Farhelm
  reports a failure, but the hidden temporary file stays in the renamed folder and can be complete. Confirmed, and it
  needs no quit. Checked on main (`18aa078e2`) by reading the code (`crates/farhelm-helm-client/src/transfers.rs`,
  `write_private_atomically`), not reproduced. R-BX66A requires removing the file on any failure. Bucket: `highest`,
  provisionally: only the user's own account can read the file.
- Decision: One question settled 3 findings: "Should Farhelm close three gaps that leave a credential in place longer
  than you asked?" The maintainer chose "Close all three" on 2026-12-28 and agreed with the council's opinion. For this
  finding that means `fix code`. The option said: "For item 15, a failed export empties the file it can no longer find
  by name."
- Completion criteria: When an export fails and its temporary file can't be removed by name, the file is emptied through
  the handle Farhelm still has. Never touch an export that was put in place. Accepted remainders, as shown to the
  maintainer: an empty hidden file, and the full one if the user quits in the same moment as the rename. A test renames
  the folder during the write.
- Execution: pending

## trailing-stalled-sweep-delays-removal.md

- Outcome: `fix code`
- Assessment: After a recipe's credential is set to None, the next connection first looks for leftover copies on the
  sandbox or container and only then removes the credential. If the look uses up the time limit, the removal isn't
  attempted and new sessions still get the old credential. Farhelm warns and retries. Confirmed as an ordering mistake;
  that the look can stall while a plain removal would work was not shown. Checked on main (`18aa078e2`) by reading the
  code (`crates/farhelm-helm/src/provisioning/credential_delivery.rs`), not reproduced. Bucket: `highest`, doubtful.
- Decision: One question settled 3 findings: "Should Farhelm close three gaps that leave a credential in place longer
  than you asked?" The maintainer chose "Close all three" on 2026-12-28 and agreed with the council's opinion. For this
  finding that means `fix code`.
- Completion criteria: Remove the credential first, look for leftovers, then remove it again in case a late upload put
  its copy in place. All steps must succeed for the removal to count. A test covers a look that never finishes.
- Execution: pending

## trailing-bulk-replace-warning-below-fold.md

- Outcome: `fix spec+code`
- Assessment: When many sessions are replaced at once, only each session's own row says that its terminal tabs close. If
  a row out of view gains its first tab, nothing near the buttons changes. Even without such a change, a long list never
  sums up the losses, as bulk Stop and Delete do. Confirmed. A late tab is rare, a long list is ordinary. Checked on
  main (`18aa078e2`) by reading the code (`session_list/bulk.rs`, `warnings`), not reproduced. Bucket: `highest`.
- Decision: One question settled 2 findings: "Must a warning about closing a terminal stay visible while you answer a
  Replace question?" The maintainer chose "Keep the warning in view in both places" on 2026-12-28 and agreed with the
  council's opinion. For this finding that means `fix spec+code`. Rule to change: R-MVW5B.
- Completion criteria: The bulk Restart/Replace question has the same fixed summary above its list as Stop and Delete.
  It counts sessions that lose terminal tabs, unsent text or an agent that may still run. A session gaining its first
  tab changes the summary. Tests cover a long list and a late tab below the visible part.
- Execution: pending

## trailing-launcher-replace-hidden-tab-warning.md

- Outcome: `fix spec+code`
- Assessment: In Replace with, the warning about the old session is at the top of a small scrolling area and the
  permission question's answers are at the bottom. If the session gains its first terminal while the answers are in
  view, the new warning isn't seen. Confirmed from the code (`launcher/view.rs`, `components/dialog.rs`) on main
  (`18aa078e2`), not reproduced; that both don't fit at ordinary window heights is calculated. Bucket: `highest`.
- Decision: One question settled 2 findings: "Must a warning about closing a terminal stay visible while you answer a
  Replace question?" The maintainer chose "Keep the warning in view in both places" on 2026-12-28 and agreed with the
  council's opinion. For this finding that means `fix spec+code`. Rule to change: R-6DWQA or R-SK9D8, whichever governs
  where the warning is shown.
- Completion criteria: The launcher's warning about the old session stays in view while an inline question is answered.
  If the window is too small for that, a changed warning is brought into view. A test covers 720x560 with a tab
  appearing while the answers are in view. Update the reference images.
- Execution: pending

## trailing-launcher-replace-held-tab-count.md

- Outcome: `fix code`
- Assessment: The user holds the mouse on a Replace with answer while the warning changes from one terminal tab to two,
  lets go, and both close. Confirmed. Extremely unlikely. Checked on main (`18aa078e2`) by reading the code
  (`launcher/view.rs`, `SourceConsent` has no tab count; `prompt.rs`, `answer`), not reproduced. R-45WFZ
  (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): the wait starts again after "each change to the live warning", and
  "If the frame that shows the current words came between the mouse button going down and coming up, an answer other
  than Cancel does nothing." R-7KJS4 accepts losing the second tab, but not the held press. Bucket: `other` suggested.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": a rule states the behavior, the code contradicts it, and the fix follows. The page listed it, and the
  maintainer did not object.
- Completion criteria: Any change to the warning's words restarts the question's wait. Keep what the launch permits as
  it is: different tab counts still carry the same permission. A test holds a press across a change from one tab to two.
  If this takes more than about 100 lines of diff (code, tests and docs, without this file, the queue removal and the
  changelog fragment), block and bring it back.
- Execution: pending

## trailing-bulk-replace-unread-during-pinning.md

- Outcome: `fix code`
- Assessment: Farhelm reconnects to a chat agent that has just started, the first reply arrives in a gap of
  milliseconds, and the agent's host process dies right then. Bulk Replace should refuse a session with unread output,
  but Farhelm has forgotten there was any and deletes the session with its attachments and unsent prompt. Confirmed.
  Very rare, and no message sent through Farhelm had been answered yet. Checked on main (`18aa078e2`) by reading the
  code (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `serve` returns early after `pin_child`), not
  reproduced. The detail of R-M429Y already requires the refusal. Bucket: `highest`.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix code`.
- Completion criteria: When Farhelm loses the agent before finishing its check of the process, bulk Replace leaves the
  session alone unless all output is known to have been read. A test: the first answer is caught up, the second reports
  more output, the check fails and the host dies.
- Execution: pending

## trailing-replace-trimmed-opening-reply.md

- Outcome: `fix spec`
- Assessment: While Farhelm is disconnected, a newly started agent writes more than 32 MiB, so its first reply is no
  longer kept. The session shows an error, and bulk Replace then treats it as having no conversation. Confirmed in the
  code on main (`18aa078e2`, `crates/farhelm-supervisor/src/direct_agent/runtime.rs`), not reproduced. No real agent is
  known to write that much before its first prompt. Bucket: `high` suggested.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix spec`: accept it and say why. Rule to change: R-M429Y (`crates/farhelm-proto/CONTRACT.md`).
- Completion criteria: R-M429Y names this as an accepted gap with the reason: no agent is known to write that much
  before its first prompt, and no message sent through Farhelm had been answered. No code change.
- Execution: pending

## trailing-retry-after-unsettled-restore.md

- Outcome: `fix code`
- Assessment: After restoring a backup taken while a session was being created, with its records unreadable or unsavable
  at that startup, a script that repeats the original create request starts a second agent in the session. It repeats
  the prompt, and a restarted agent may keep running unseen. Partly correct: this is established for chat sessions, the
  loss of the session is not. The app never repeats requests this way. Checked on main (`18aa078e2`) by reading the code
  (`service/core.rs`, `service/core/direct_agents.rs`, `store.rs` in the supervisor), not reproduced. Bucket: `high`
  suggested.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix code`.
- Completion criteria: Before a repeated create request starts an agent, a later launch of that session, recorded or
  unreadable, counts as already started or as not yet known. The clean-up of a refused retry uses the same check. A test
  covers an unreadable later launch with a failed settlement. The same check should also fix
  `trailing-direct-retry-overlapping-agent.md`, which is still undecided: say in the PR whether it does.
- Execution: pending

## trailing-restart-stale-systemd-run.md

- Outcome: `fix spec`
- Assessment: On Linux, Farhelm uses one systemd program to check that agents can start and another to start them. If
  the second has disappeared since Farhelm started, the check passes, Restart stops the working agent and the new one
  can't start. Later starts there fail too until Farhelm restarts on that host. Confirmed. Distributions ship both
  programs together. Checked on main (`18aa078e2`) by reading the code (`crates/farhelm-supervisor/src/scope.rs`), not
  reproduced. Bucket: `highest`.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix spec`: accept it and say why. Rule to change: R-CEY1Z (`CONTRACT/process-cleanup.md`).
- Completion criteria: R-CEY1Z says that a host missing part of systemd counts as a broken host, that Restart can then
  stop an agent it can't start again, and why this is accepted. No code change.
- Execution: pending

## trailing-import-overtakes-recipe-deletion.md

- Outcome: `fix spec+code`
- Assessment: The user deletes a recipe while something slow holds up the queue, then imports a configuration with a
  recipe of the same name. The delayed Delete removes the imported one. Confirmed. The delay can last up to about 20
  seconds, and the recipe can be imported again. Checked on main (`18aa078e2`) by reading the code
  (`crates/farhelm-helm/src/environment/recipes.rs`, `crates/farhelm-helm/src/ui_channel.rs`,
  `crates/gui/farhelm-gui/src/settings/editing.rs`), not reproduced. Bucket: `highest`.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix spec+code`. The item's text said that an import waits until a recipe Delete has been answered. Rule to
  change: R-818J3 (`CONTRACT/settings-and-preferences.md`).
- Completion criteria: Importing a configuration is refused, with the reason, while a recipe Delete is unanswered,
  including one started before Settings was closed and reopened. Keep the helm's own check. A test covers a Delete still
  waiting in the queue.
- Execution: pending

## trailing-queued-replace-closes-late-tab.md

- Outcome: `fix spec`
- Assessment: The user confirms Restart/Replace for several sessions, one of which has a terminal tab. While that
  session is pending, a New terminal that had been reported as unanswered opens there after all. Both terminals close,
  although the question mentioned one. Confirmed. A session that had no terminal at the click and gains one is already
  skipped. That the user can type in the late terminal while the session is pending follows from the code and was not
  tested. Checked on main (`18aa078e2`) by reading the code (`session_list/bulk.rs`, `changed_since_press`), not
  reproduced. Bucket: `other` suggested.
- Decision: Asked on 2026-12-28 as "Replacing several sessions: should a terminal tab that opens late be closed too?"
  The maintainer chose "Leave it": both terminals close, and the rules say so and why. They agreed with the council's
  opinion. Rule to change: R-7KJS4 (`CONTRACT/destructive-consent.md`), whose reason covers only the time while the
  question is open.
- Completion criteria: R-7KJS4 also accepts a further tab that opens while a confirmed session waits for its turn, for
  bulk Stop, Delete and Replace, with the reason: the user agreed to end this session and close its terminals, and one
  more doesn't change that. A session that showed no tab at the click is still skipped. No code change.
- Execution: pending

## trailing-filtered-restart-forgets-run-change.md

- Outcome: `fix spec`
- Assessment: The user confirms Restart/Replace for several sessions, one of which had failed, and filters the sidebar
  so that it isn't listed. While it is pending, an agent or script restarts it and it fails again with its process still
  alive. Farhelm ends that process and restarts the session in the same conversation. If the session is listed, it is
  skipped. Confirmed, with little lost. Checked on main (`18aa078e2`) by reading the code (`session_list/bulk.rs`,
  `changed_since_press`), not reproduced. Bucket: `other` suggested.
- Decision: Asked on 2026-12-28 as "Restarting several sessions: what if a failed one was already restarted and failed
  again?" The maintainer chose "Leave it": the session is restarted anyway, and the rules say so and why. They agreed
  with the council's opinion. Rules to change: R-4B1FS and R-T6SEX (`CONTRACT/session-list.md`).
- Completion criteria: The rules say that a waiting Restart of a failed session whose row isn't listed goes ahead even
  if the session was restarted and failed again meanwhile, with the reason: it is still failed and its conversation
  continues. Correct the comment on `changed_since_press`, which claims the same check for hidden rows. No behavior
  change.
- Execution: pending

## trailing-sandbox-delete-late-base-change.md

- Outcome: `fix spec`
- Assessment: The question for deleting a Tensorlake sandbox says that its snapshots go, except any a recipe uses as its
  base. While the sandbox shuts down, the user switches the recipe to another base, and the old base is then deleted for
  good. The order of events is confirmed, needs no timeout, and is the same when deleting from Hosts. Whether it is a
  bug depends on how the question is read. Checked on main (`18aa078e2`) by reading the code
  (`crates/farhelm-helm/src/tensorlake/orphans.rs`, `crates/farhelm-helm/src/tensorlake/hosts.rs`), not reproduced.
  Bucket: `other` suggested.
- Decision: Asked on 2026-12-28 as "Deleting a Tensorlake sandbox: what if a recipe stops using one of its snapshots
  meanwhile?" The maintainer chose "Leave it": the snapshot is deleted, and the rules say that what counts is whether a
  recipe uses it when its turn comes. They agreed with the council's opinion. Rules to change: R-PEHDG
  (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`) and, if needed, R-NEGBF (`CONTRACT/environments-recipes.md`).
- Completion criteria: The rules say that a snapshot is spared if a recipe uses it when its turn comes, not when the
  user confirmed, with the reason: no recipe needs it any more, and keeping it would leave charges nobody tracks. No
  code change.
- Execution: pending
