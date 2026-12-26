# Triage outcomes

## recipe-restart-advice-keeps-old-endpoint.md

- Outcome: `fix code`
- Assessment: Confirmed by inspection. The recipe editor tells Claude Code and Codex users to restart a session. A
  session restart still uses the delivered file. R-42X20 in `CONTRACT/environments-credentials.md` says “After a recipe
  edit, an already connected host reconciles Farhelm-managed credential files at its next connection”. The recipe
  summary already says this. Following the field help alone can leave work going to the old endpoint. No live connection
  or vendor traffic was tested.
- Decision: Recorded without asking under `review_feedback_queue/.agents/triage.md`, “Preparing each item”, on
  2026-12-26. Correct the advice. Keep the existing delivery timing.
- Completion criteria: Explain for both agents that an existing sandbox or container must reconnect before a new or
  restarted session picks up the change, including removal. Check the help against the recipe summary. Bring it back if
  the diff exceeds about 100 lines across code, tests and docs, excluding queue, ledger and changelog edits.
- Execution: planned in `plans/queue/recipe-reconnect.md`

## agent-waiting-on-you-not-announced.md

- Outcome: `discard`
- Assessment: Partly verified. The open chat suppresses its waiting sound. The form has a label but no arrival
  announcement. Actual speech is untested. Typing without knowing a request arrived could grant permission. No runtime
  reproduction.
- Decision: “Should Farhelm tell screen reader users when it’s their turn, and show when there’s more to read?” settled
  three reports on 2026-12-26. The maintainer chose “Drop these reports”. Remove this report without changing Farhelm.
- Completion criteria: Remove only the report and its index entry. No code, specification or follow-up task.
- Execution: planned in `plans/queue/close-chat-speech.md`

## dialogs-hide-that-more-follows.md

- Outcome: `discard`
- Assessment: Partly verified. Scrollable bodies have no cue. A bulk deletion title warns of whole environments but the
  target list may be below the fold. Frequency at ordinary sizes is unknown. Exceptional sizes alone would be filtered.
  No runtime reproduction.
- Decision: “Should Farhelm tell screen reader users when it’s their turn, and show when there’s more to read?” settled
  three reports on 2026-12-26. The maintainer chose “Drop these reports”. Remove this report without changing Farhelm.
- Completion criteria: Remove only the report and its index entry. No code, specification or follow-up task.
- Execution: planned in `plans/queue/close-dialog-scroll.md`

## permission-request-cut-off-unmarked.md

- Outcome: `discard`
- Assessment: Confirmed by source inspection. The request shows one to twelve lines with scrolling. The answer has to be
  visible but the action itself can be partly hidden. No runtime reproduction.
- Decision: “Should Farhelm tell screen reader users when it’s their turn, and show when there’s more to read?” settled
  three reports on 2026-12-26. The maintainer chose “Drop these reports”. Remove this report without changing Farhelm.
- Completion criteria: Remove only the report and its index entry. No code, specification or follow-up task.
- Execution: planned in `plans/queue/close-request-length.md`

## agent-yolo-refusal-only-offers-loosening.md

- Outcome: `fix code`
- Assessment: Confirmed by source inspection. The refusal combines three causes and points to one host-wide setting. A
  different launch may be safe even when this particular request cannot proceed. No runtime reproduction.
- Decision: “What should Farhelm suggest when following its advice could put work at risk?” settled four reports on
  2026-12-26. The maintainer chose “All four messages”. Offer safer launch choices before loosening permissions on the
  whole host.
- Completion criteria: Distinguish the reasons a launch was refused. Offer safer modes or a fresh launch where available
  before suggesting a host-wide change. Explain when the setting is genuinely required. Keep the existing checks. Check
  the corrected guidance in the affected paths.
- Execution: planned in `plans/queue/guarded-advice.md`

## host-option-silently-drops-template-sandbox.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by inspection. Naming a host clears the template’s sandbox or container choice before the launch
  is shown for approval. The general advice for retries can lead an agent to supply a host. A session that otherwise
  satisfies the launch requirements can then start directly on the host. No live launch was attempted.
- Decision: On 2026-12-26 the maintainer chose “Refuse and explain” for “If a template says ‘use a sandbox’ but an agent
  names a host, should Farhelm refuse to start?” A separate host argument conflicts with the requested isolation. Keep
  deliberate changes of destination made by composing templates in order.
- Completion criteria: Update R-V8Z4G, R-RWJSJ and R-ZZXEG where they govern agent launches and retry guidance. Resolve
  the templates in order. If their resulting destination is a sandbox or container, refuse a separate host argument
  before starting anything. Explain how to retry without either the host argument or the retry key. Cover the refusal
  and the case where a later template explicitly replaces an earlier destination.
- Execution: planned in `plans/queue/preserve-isolation.md`

## spawn-recipe-template-advice-drops-sandbox.md

- Outcome: `fix code`
- Assessment: Confirmed by source inspection. The refusal uses the host message for a recipe too. Following that advice
  can drop isolation. A recipe can be used without naming a host. No runtime reproduction.
- Decision: “What should Farhelm suggest when following its advice could put work at risk?” settled four reports on
  2026-12-26. The maintainer chose “All four messages”. Keep the launch in its sandbox.
- Completion criteria: When a sandbox or container template prevents spawning, explain how to create the session from
  that template without naming a host or supplying a retry key. Keep the separate advice for templates that specify a
  host. Do not change placement behavior here. Check the corrected guidance in the affected paths.
- Execution: planned in `plans/queue/sandbox-advice.md`

## agent-advised-to-delete-unreadable-template.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by source inspection. The agent sees that a command exists but cannot read it back. Following
  the advice can lose it even after a user approves deletion. No runtime reproduction.
- Decision: “What should Farhelm suggest when following its advice could put work at risk?” settled four reports on
  2026-12-26. The maintainer chose “All four messages”. Suggest editing the existing template instead of deleting it.
- Completion criteria: Update R-4BFBR and R-WVMVV and the refusal and instructions they govern. Direct the user to edit
  the template in Templates instead of asking an agent to recreate a command it cannot read. Preserve command privacy
  and the refusal. Check the corrected guidance in the affected paths.
- Execution: planned in `plans/queue/edit-hidden-command.md`

## uninstall-lsof-lists-harmless-sessions.md

- Outcome: `fix code`
- Assessment: Partly verified. The suggested Mac list can include processes backing sessions that do not hold the
  uninstall lock. Ending them risks live work. Actual Mac output was not observed. No runtime reproduction.
- Decision: “What should Farhelm suggest when following its advice could put work at risk?” settled four reports on
  2026-12-26. The maintainer chose “All four messages”. Warn that the Mac list can include live sessions.
- Completion criteria: Explain that the Mac process list includes possible blockers and can include programs that keep
  sessions alive. Do not instruct users to quit every match or imply that every listed program blocks uninstall. Check
  the corrected guidance in the affected paths.
- Execution: planned in `plans/queue/mac-uninstall-list.md`

## quick-launch-inherits-last-approvals.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by inspection on main at `9657308c3`. Picking a template by name with Command-J starts from
  New’s remembered permission mode. Selecting the agent loads its remembered wrapper command. The template replaces
  these only when it supplies the fields. A template naming an agent can launch directly without either field. A prior
  explicit YOLO choice can therefore carry over even when New never opens. The host’s separate YOLO confirmation still
  applies. No live launch was performed.
- Decision: On 2026-12-26 the maintainer identified this as a bug in direct template launches, independently of the
  other reports in Q4. “That was never intended behavior, so if that is the case, that is an actual bug.” Distinguish a
  fresh launch by name from adding a template to an open form or combining templates in order. The maintainer explicitly
  extended the scope beyond mode and wrapper to every field, including the Emacs-style sequence. “The base launch, prior
  to the first template being applied, needs to be whatever the intrinsic defaults are.” They explicitly required this
  in the product spec. The sequence from outside New uses the same initial values as Command-J. Inside New it edits the
  visible form instead.
- Completion criteria: Specify in the product contract that Command-J and the Emacs-style sequence outside New start
  from intrinsic defaults before the first template. Apply templates in order. An omitted field preserves the result so
  far, never a value sourced from a previous launch. Selecting an agent during application must not reintroduce
  remembered settings. Reconcile R-2ECM7, R-NJ651, R-JAC03, R-CM2KA, R-GGHZ4, R-ATHWC, R-RMC2Y and R-XTM9M. Address the
  current open-session host and folder and recent-folder rules explicitly (R-8X97J and R-FB2G4). Use intrinsic defaults
  for omitted fields, including the agent’s default mode and no remembered wrapper. Preserve the visible New form’s
  choices when applying templates there, explicit template overrides and the host’s usual confirmation checks. Implement
  and test both direct paths with different previous launches, active sessions and history, including explicit YOLO,
  wrapper and folder choices. Verify that later templates override earlier ones and that a partial result opened in New
  still starts from the same base.
- Execution: planned in `plans/queue/fresh-template-base.md`

## enter-launches-yolo-past-warning.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by inspection. Enter on an agent choice changes the agent and attempts to launch before the
  updated mode is drawn. When the host does not separately ask about YOLO, Guarded can still be the last mode the user
  saw. No interactive launch was run.
- Decision: On 2026-12-26 the maintainer settled this part of Q4 with the rule “as long as what is visible on screen is
  what is getting launched, everything is fine.” Ordinary editing and applying templates to the visible form are fine. A
  single Enter must not launch with an unseen change from Guarded to YOLO.
- Completion criteria: Reconcile R-YPHS5 with R-2456G and R-5RZZ4. Show the changed mode and allow a fresh launch
  decision before proceeding when choosing an agent would silently increase permissions. Keep ordinary Enter launches
  where the shown choice still applies. Test with the separate host question disabled.
- Execution: planned in `plans/queue/visible-yolo.md`

## always-allow-hides-fleet-reach.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. The button names the source host. Ordinary hosts can gain lasting authority
  over eligible operations across machines. Settings explains this, the decision itself does not. No live reproduction.
- Decision: On 2026-12-26, “Should Farhelm make these three small changes to settings?” settled 3 items. The maintainer
  chose “Make all three — Explain Always allow and the template checkbox, and keep explanatory paragraphs from changing
  settings. Small to medium changes.” Explain the reach of a lasting grant before the user chooses Always allow. Update
  R-Q0PSB, R-J5RH7.
- Completion criteria: For an ordinary host, explain that agents there can manage sessions across machines and manage
  templates. Say where to revoke access. Describe narrower link and sandbox grants accurately. Keep permissions
  unchanged.
- Execution: planned in `plans/queue/grant-reach.md`

## unticked-approvals-follow-last-mode.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. The help leaves the effect of omitting the mode unclear. The visible form
  retains its selection. A quick launch can inherit the last mode, which is a separate bug. No live reproduction.
- Decision: On 2026-12-26, “Should Farhelm make these three small changes to settings?” settled 3 items. The maintainer
  chose “Make all three — Explain Always allow and the template checkbox, and keep explanatory paragraphs from changing
  settings. Small to medium changes.” Explain what leaving Approvals unchecked means when saving a template.
- Completion criteria: Say that the template leaves Guarded or YOLO unspecified. Applying it in New keeps the visible
  choice. Launching by name uses the intrinsic default for omitted settings. Keep the checkbox behavior.
- Execution: planned in `plans/queue/template-mode-help.md`

## consent-text-toggles-switch.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. The whole explanation belongs to the switch. A click saves immediately and
  can grant folder trust or enable persistent hooks. Actual slips were not measured. No live reproduction.
- Decision: On 2026-12-26, “Should Farhelm make these three small changes to settings?” settled 3 items. The maintainer
  chose “Make all three — Explain Always allow and the template checkbox, and keep explanatory paragraphs from changing
  settings. Small to medium changes.” Make it possible to read or select the explanation without giving consent.
- Completion criteria: Only the switch and short label should toggle folder trust or hook setup. Keep explanations
  accessible and paths selectable.
- Execution: planned in `plans/queue/settings-consent.md`

## stopping-turn-ends-background-commands-unsaid.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. A cancelled turn shows a generic status. Earlier background commands may
  stop too under the agent contract. Real agent behavior was not reproduced. No live reproduction.
- Decision: On 2026-12-26, “When Restart or Delete can stop a program you left running, should Farhelm warn you or check
  first?” settled 6 items. The maintainer chose “Warn about all six — Explain cancellation, suspension, Restart,
  deleting an ended session, shell exit and shared programs in help and existing questions. Keep current cleanup. Medium
  change.” Explain what cancelling an Antigravity (Farhelm) turn can stop. In the maintainer’s words, “As long as
  "warning" here means spelling out the consequences and not adding a separate dialogue that gets in your way, that's
  what. If that's what you mean by "warn about all six," we need to talk more. If "warn about all six" just means
  clarifying in the appropriate place what's going to happen, without adding an additional dialogue in your face, let's
  go.”
- Completion criteria: Use Stop help and the cancellation message to say Esc can also end commands started in earlier
  turns. Avoid claiming that a particular command stopped. Change wording only. No additional dialog, job tracking or
  change to cleanup.
- Execution: planned in `plans/queue/interrupt-jobs.md`

## suspended-container-promise-ignores-reboot.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. Suspend help and the paused card promise resumed processes. A host reboot
  can leave only files and a cold start. No reboot was performed. No live reproduction.
- Decision: On 2026-12-26, “When Restart or Delete can stop a program you left running, should Farhelm warn you or check
  first?” settled 6 items. The maintainer chose “Warn about all six — Explain cancellation, suspension, Restart,
  deleting an ended session, shell exit and shared programs in help and existing questions. Keep current cleanup. Medium
  change.” Qualify what survives Suspend. In the maintainer’s words, “As long as "warning" here means spelling out the
  consequences and not adding a separate dialogue that gets in your way, that's what. If that's what you mean by "warn
  about all six," we need to talk more. If "warn about all six" just means clarifying in the appropriate place what's
  going to happen, without adding an additional dialogue in your face, let's go.”
- Completion criteria: In container Suspend help and on the paused card, explain that a host reboot can lose running
  processes even when files survive. Keep Tensorlake’s separate behavior clear. Change wording only. No additional
  dialog, job tracking or change to cleanup.
- Execution: planned in `plans/queue/suspend-limits.md`

## restart-kills-background-jobs-unannounced.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Restart cleans up remaining jobs even when an agent is idle or exited. Help
  focuses on resuming the conversation. Separate terminal tabs survive. No live reproduction.
- Decision: On 2026-12-26, “When Restart or Delete can stop a program you left running, should Farhelm warn you or check
  first?” settled 6 items. The maintainer chose “Warn about all six — Explain cancellation, suspension, Restart,
  deleting an ended session, shell exit and shared programs in help and existing questions. Keep current cleanup. Medium
  change.” Explain the risk of ending background work when restarting. Update R-CH7N8, R-ZHVGQ. In the maintainer’s
  words, “As long as "warning" here means spelling out the consequences and not adding a separate dialogue that gets in
  your way, that's what. If that's what you mean by "warn about all six," we need to talk more. If "warn about all six"
  just means clarifying in the appropriate place what's going to happen, without adding an additional dialogue in your
  face, let's go.”
- Completion criteria: Cover Restart, Restart with and bulk restart in existing help. Even idle or exited sessions can
  have jobs that restart ends. Distinguish separate terminal tabs that survive. Change wording only. No additional
  dialog, job tracking or change to cleanup.
- Execution: planned in `plans/queue/restart-jobs.md`

## ended-session-delete-kills-background-jobs.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. Deleting an ended session can reap remaining jobs even if the row shows
  nothing running. This cleanup is intentional. A general warning is still possible without tracking jobs. No live
  reproduction.
- Decision: On 2026-12-26, “When Restart or Delete can stop a program you left running, should Farhelm warn you or check
  first?” settled 6 items. The maintainer chose “Warn about all six — Explain cancellation, suspension, Restart,
  deleting an ended session, shell exit and shared programs in help and existing questions. Keep current cleanup. Medium
  change.” Explain cleanup even after the main program exits. In the maintainer’s words, “As long as "warning" here
  means spelling out the consequences and not adding a separate dialogue that gets in your way, that's what. If that's
  what you mean by "warn about all six," we need to talk more. If "warn about all six" just means clarifying in the
  appropriate place what's going to happen, without adding an additional dialogue in your face, let's go.”
- Completion criteria: Mention remaining background jobs in existing Stop, Delete and Replace questions or help.
  Preserve the cleanup required by R-A4QZ1. Change wording only. No additional dialog, job tracking or change to
  cleanup.
- Execution: planned in `plans/queue/delete-jobs.md`

## exit-in-tab-kills-detached-jobs.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. After shell exit the tab cleanup can end detached work within its reach.
  Only explicit close warns. Some jobs can escape cleanup. No live reproduction.
- Decision: On 2026-12-26, “When Restart or Delete can stop a program you left running, should Farhelm warn you or check
  first?” settled 6 items. The maintainer chose “Warn about all six — Explain cancellation, suspension, Restart,
  deleting an ended session, shell exit and shared programs in help and existing questions. Keep current cleanup. Medium
  change.” Explain the lifetime of work started in a terminal tab. Update R-X6VMT, R-91B8Y, R-1TMAS. In the maintainer’s
  words, “As long as "warning" here means spelling out the consequences and not adding a separate dialogue that gets in
  your way, that's what. If that's what you mean by "warn about all six," we need to talk more. If "warn about all six"
  just means clarifying in the appropriate place what's going to happen, without adding an additional dialogue in your
  face, let's go.”
- Completion criteria: Use existing help available when opening the terminal to explain that exiting the shell can end
  even detached jobs. Change wording only. No additional dialog, job tracking or change to cleanup.
- Execution: planned in `plans/queue/tab-job-lifetime.md`

## tab-end-kills-users-tmux-server.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. A shared server first started in Farhelm can still belong to that session.
  Losing it can end later work from other logins. Some migrated jobs can survive. No live reproduction.
- Decision: On 2026-12-26, “When Restart or Delete can stop a program you left running, should Farhelm warn you or check
  first?” settled 6 items. The maintainer chose “Warn about all six — Explain cancellation, suspension, Restart,
  deleting an ended session, shell exit and shared programs in help and existing questions. Keep current cleanup. Medium
  change.” Explain how ending one session can affect work started elsewhere. Update R-XEDC6, R-WYGMZ, R-XV11R, R-T55JR.
  In the maintainer’s words, “As long as "warning" here means spelling out the consequences and not adding a separate
  dialogue that gets in your way, that's what. If that's what you mean by "warn about all six," we need to talk more. If
  "warn about all six" just means clarifying in the appropriate place what's going to happen, without adding an
  additional dialogue in your face, let's go.”
- Completion criteria: Explain in existing help that a shared tmux server first started in a Farhelm session or tab can
  end with it, including work added from another login. Keep ownership rules unchanged. Change wording only. No
  additional dialog, job tracking or change to cleanup.
- Execution: planned in `plans/queue/shared-job-lifetime.md`

## reboot-drops-queued-prompts-silently.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. The waiting list lives in host memory. After reboot the old run can be
  missing and the card reports only the reboot. The typed-messages plan leaves this case open. No live reproduction.
- Decision: On 2026-12-26, “Should unfinished messages survive closing Farhelm or rebooting the host?” settled 4 items.
  The maintainer chose “Keep it until you quit — Let you copy drafts and failed messages, mark uncertain delivery, and
  warn before replacing a session or quitting with unfinished work. A crash can still lose text. Medium to large
  change.” Keep the last known waiting messages available across a host reboot while the app stays open. Update R-ATSYP,
  R-F20D9.
- Completion criteria: Show the count and copyable text of messages the app last saw waiting. Mark delivery unknown when
  the host can no longer say what happened. Keep this in memory only. No new persistent storage or automatic resend.
- Execution: planned in `plans/queue/recover-waiting.md`

## unsent-draft-vanishes-when-agent-ends.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. The editor disappears on exit. Restart retains the draft under the same
  session, but Replace creates another session and can strand substantial text. No live reproduction.
- Decision: On 2026-12-26, “Should unfinished messages survive closing Farhelm or rebooting the host?” settled 4 items.
  The maintainer chose “Keep it until you quit — Let you copy drafts and failed messages, mark uncertain delivery, and
  warn before replacing a session or quitting with unfinished work. A crash can still lose text. Medium to large
  change.” Keep drafts accessible after the agent exits. Update R-F20D9, R-0HQSX, R-F8PMQ.
- Completion criteria: Let the user copy the text on the ended session and warn before Replace can strand it. Retain the
  draft on Restart. Keep this in memory only. No new persistent storage or automatic resend.
- Execution: planned in `plans/queue/ended-drafts.md`

## restart-to-update-drops-unsent-prompts.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Quit, window close and updating can lose local drafts and partial answers.
  The update says sessions keep running, which does not preserve desktop input. No live reproduction.
- Decision: On 2026-12-26, “Should unfinished messages survive closing Farhelm or rebooting the host?” settled 4 items.
  The maintainer chose “Keep it until you quit — Let you copy drafts and failed messages, mark uncertain delivery, and
  warn before replacing a session or quitting with unfinished work. A crash can still lose text. Medium to large
  change.” Give users a chance to keep unfinished input before leaving Farhelm. Update R-YC4WY, R-F8PMQ, R-WP6AH.
- Completion criteria: Warn before Quit, closing the window or restarting for an update would discard drafts or partial
  answers. Identify affected sessions and allow cancellation. Keep this in memory only. No new persistent storage or
  automatic resend.
- Execution: planned in `plans/queue/quit-drafts.md`

## undelivered-initial-prompt-lost.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Once a host accepts the session the launcher releases its text. A failed
  start may leave no editor for recovery. Some failures report non-delivery and others leave delivery uncertain. No live
  reproduction.
- Decision: On 2026-12-26, “Should unfinished messages survive closing Farhelm or rebooting the host?” settled 4 items.
  The maintainer chose “Keep it until you quit — Let you copy drafts and failed messages, mark uncertain delivery, and
  warn before replacing a session or quitting with unfinished work. A crash can still lose text. Medium to large
  change.” Keep the first message recoverable if the agent fails to start after the host accepts the session. Update
  R-1ZYR9, R-P62NG, R-VR614, R-EA1D2, R-EY9J7.
- Completion criteria: Provide copyable text even without an editor or Resume. Distinguish known non-delivery from
  uncertain delivery. Keep this in memory only. No new persistent storage or automatic resend.
- Execution: planned in `plans/queue/failed-first-message.md`

## trash-row-delete-asks-nothing.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. A settled Trash row deletes immediately. Hover help says so, but only Delete
  all asks first. Unpushed work can be lost. No live reproduction.
- Decision: On 2026-12-26, “What should get a second chance before it’s gone for good?” settled four items. The
  maintainer chose “Ask before permanent loss — Name the checkout, old template or saved key and start on Cancel. Keep
  ordinary Undo visible and explain when it ends early. Medium change.” Reverse the immediate single-checkout deletion
  rule. Update R-HVZFM, R-TJJMT.
- Completion criteria: Name the checkout, warn that uncommitted or unpushed work will be lost permanently and default to
  Cancel. Leave Delete all protected.
- Execution: planned in `plans/queue/confirm-trash-row.md`

## unsavable-template-deleted-unasked.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Older templates with retired declarations or newly forbidden characters can
  still contain useful work. Delete permanently has no confirmation or undo. No live reproduction.
- Decision: On 2026-12-26, “What should get a second chance before it’s gone for good?” settled four items. The
  maintainer chose “Ask before permanent loss — Name the checkout, old template or saved key and start on Cancel. Keep
  ordinary Undo visible and explain when it ends early. Medium change.” Ask before permanently removing a template that
  cannot be saved again. Update R-GAE06, R-NNAQK.
- Completion criteria: Name the template, explain that there is no Undo and default to Cancel. Leave ordinary template
  deletion reversible.
- Execution: planned in `plans/queue/confirm-old-template.md`

## clear-deletes-tensorlake-key-unasked.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Clear beside Test removes the saved key immediately. Losing the only copy
  can interrupt sandbox management. Additional charges are possible, not certain. No live reproduction.
- Decision: On 2026-12-26, “What should get a second chance before it’s gone for good?” settled four items. The
  maintainer chose “Ask before permanent loss — Name the checkout, old template or saved key and start on Cancel. Keep
  ordinary Undo visible and explain when it ends early. Medium change.” Ask before removing the saved Tensorlake API
  key. Update R-QAZZH.
- Completion criteria: Identify the saved Tensorlake key without exposing it. Make clear that confirming removes the
  saved credential, even if the user just pasted new text. Default to Cancel.
- Execution: planned in `plans/queue/confirm-tensorlake-key.md`

## template-undo-offer-out-of-view.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. Undo sits below the list while focus returns to the top. Closing or deleting
  again ends it early. The exact window size that hides it was not tested. No live reproduction.
- Decision: On 2026-12-26, “What should get a second chance before it’s gone for good?” settled four items. The
  maintainer chose “Ask before permanent loss — Name the checkout, old template or saved key and start on Cancel. Keep
  ordinary Undo visible and explain when it ends early. Medium change.” Make the existing Undo offer visible. Keep
  R-F116A.
- Completion criteria: Keep Undo in view even with a long list. Explain that closing Templates or deleting another
  template ends it early. Retain the single ten-second offer.
- Execution: planned in `plans/queue/visible-template-undo.md`

## first-letter-answers-permission-request.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. With an empty editor and a fresh key after 400 ms, a visible matching answer
  wins over typing. A lasting grant depends on the offered choices. No live reproduction.
- Decision: On 2026-12-26, “Should typing in chat ever count as approving an agent’s request?” settled three items. The
  maintainer chose “Tab to answer — Keep typing in chat. Tab moves to the answers and enables their shortcuts. Keep
  Option or Alt plus a number from chat. Medium change.” Separate typing from answering in Antigravity (Farhelm) chat.
  Update R-YC4WY, R-N40W8, R-K1HWE.
- Completion criteria: A request must leave focus in the editor. Plain letters and numbers type there. Tab visibly moves
  focus to the answers, where a, y, n and numbered shortcuts work for offered choices. Keep the 400 ms guard and Option
  or Alt plus a number from chat. Escape returns to the draft without answering.
- Execution: planned in `plans/queue/tab-to-answer.md`

## second-enter-approves-permission-request.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Sending text resets the pause while keeping a highlighted answer. An
  existing test expects Enter to answer after the pause. The message can still be waiting. No live reproduction.
- Decision: On 2026-12-26, “Should typing in chat ever count as approving an agent’s request?” settled three items. The
  maintainer chose “Tab to answer — Keep typing in chat. Tab moves to the answers and enables their shortcuts. Keep
  Option or Alt plus a number from chat. Medium change.” Enter in chat must never answer a permission request. Update
  R-N40W8, R-P8XKC.
- Completion criteria: Enter sends a draft. A second Enter after sending cannot approve, even after the pause. Tab moves
  to the choices with none selected. Require deliberate arrow selection before Enter answers. Keep direct keyboard
  shortcuts for answering.
- Execution: planned in `plans/queue/enter-in-chat.md`

## permission-interrupts-form-answer.md

- Outcome: `fix spec+code`
- Assessment: Partly confirmed by code inspection. The form saves its text and yields to the permission bar. Shortcuts
  can resume. Whether typing mid-field actually approves a real overlapping request remains unverified. No live
  reproduction.
- Decision: On 2026-12-26, “Should typing in chat ever count as approving an agent’s request?” settled three items. The
  maintainer chose “Tab to answer — Keep typing in chat. Tab moves to the answers and enables their shortcuts. Keep
  Option or Alt plus a number from chat. Medium change.” Let the user decide when to leave an answer in progress. Update
  R-N40W8, R-YC4WY.
- Completion criteria: Show the permission request without taking over the form. Tab deliberately moves to the answers.
  Preserve partial text and restore it on Escape or after answering without overwriting newer text. Keep keyboard access
  throughout.
- Execution: planned in `plans/queue/preserve-answer.md`

## import-erases-remote-session-groups.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Import recreates remote host records even for returning hosts. Pins, groups,
  read marks and mutes disappear with the old records. Local sessions are unaffected. No live reproduction.
- Decision: On 2026-12-26, “When you import settings or change hosts, what should Farhelm keep?” settled six items. The
  maintainer chose “Explain what changes — Say what disappears here and what stays on the host, including how to clear
  keys. Ask before Adopt or Take over, whichever way you start. Warn about import losses. Medium change.” Keep import as
  replacement and disclose the loss before proceeding. Update R-YQD2C, R-C17C9, R-JM5AR.
- Completion criteria: Say that exports omit remote session organization. The import question must name lost groups, pin
  order, mutes, read marks and recent remote folders even when the same hosts come back. Keep existing replacement
  behavior.
- Execution: planned in `plans/queue/import-losses.md`

## adopt-drops-sessions-without-asking.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Accepting a new identity resets local session listings, permissions and host
  choices. The old processes can survive. The queued wording change covers only part of this. No live reproduction.
- Decision: On 2026-12-26, “When you import settings or change hosts, what should Farhelm keep?” settled six items. The
  maintainer chose “Explain what changes — Say what disappears here and what stays on the host, including how to clear
  keys. Ask before Adopt or Take over, whichever way you start. Warn about import losses. Medium change.” Ask before
  accepting a changed host identity from any entry point. Update R-NQMYN, R-VDHBP, R-NEN0F.
- Completion criteria: Identify the change before Adopt or Accept identity. Explain that old session listings disappear,
  jobs may still run elsewhere, and host permissions, credential choices and tunnels reset. Allow backing out to correct
  the address.
- Execution: planned in `plans/queue/confirm-adopt.md`

## take-over-deletes-delivered-credentials.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. On takeover the new settings replace delivered credentials. Choosing none
  removes both files, potentially the last copies. The current warning discusses access. No live reproduction.
- Decision: On 2026-12-26, “When you import settings or change hosts, what should Farhelm keep?” settled six items. The
  maintainer chose “Explain what changes — Say what disappears here and what stays on the host, including how to clear
  keys. Ask before Adopt or Take over, whichever way you start. Warn about import losses. Medium change.” Ask before
  Take over from every entry point and explain what happens to credentials. Update R-VFXDK, R-T95MM, R-QXX9C.
- Completion criteria: Explain that this installation replaces credentials delivered by the former owner. Choosing none
  removes those copies, possibly the last ones. Keep the existing cleanup behavior.
- Execution: planned in `plans/queue/confirm-takeover.md`

## remove-host-hides-lost-settings.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. Remove mentions reconnecting. It deletes local host choices and session
  organization, while the remote processes and catalog credentials survive. No live reproduction.
- Decision: On 2026-12-26, “When you import settings or change hosts, what should Farhelm keep?” settled six items. The
  maintainer chose “Explain what changes — Say what disappears here and what stays on the host, including how to clear
  keys. Ask before Adopt or Take over, whichever way you start. Warn about import losses. Medium change.” Explain what
  removing and reconnecting a host loses. Keep R-JM5AR, R-NJ35R.
- Completion criteria: In the Remove question distinguish lost host choices and session organization from surviving
  remote work and saved catalog credentials. Reconnecting does not restore the lost choices.
- Execution: planned in `plans/queue/forget-host.md`

## uninstall-hides-lost-settings-and-sessions.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. Uninstall uses the same local removal and says host data stays. Ended
  sessions vanish locally. What a reinstall lists was not tested. No live reproduction.
- Decision: On 2026-12-26, “When you import settings or change hosts, what should Farhelm keep?” settled six items. The
  maintainer chose “Explain what changes — Say what disappears here and what stays on the host, including how to clear
  keys. Ask before Adopt or Take over, whichever way you start. Warn about import losses. Medium change.” Disclose the
  local losses when uninstalling a remote host. Keep R-8E8F5, R-D9RM5, R-790N1.
- Completion criteria: Explain which host settings, session organization and ended session listings disappear locally,
  and distinguish these from the retained data folder on the host. Make no promise of restoration.
- Execution: planned in `plans/queue/uninstall-local-loss.md`

## uninstall-leaves-tokens-unmentioned.md

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. Uninstall keeps the state folder, including any delivered credentials. The
  generic data notice does not warn someone handing over the machine. No live reproduction.
- Decision: On 2026-12-26, “When you import settings or change hosts, what should Farhelm keep?” settled six items. The
  maintainer chose “Explain what changes — Say what disappears here and what stays on the host, including how to clear
  keys. Ask before Adopt or Take over, whichever way you start. Warn about import losses. Medium change.” Make retained
  credentials explicit when uninstalling. Keep R-S8F1D, R-42X20.
- Completion criteria: Name the GitHub and API credentials that may remain on the host. Explain how to clear them before
  uninstalling and mention retained copies in the result. Keep existing retention behavior.
- Execution: planned in `plans/queue/uninstall-retained-keys.md`

## stray-tap-records-and-sends.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. A quick tap can start continuous recording. With permission and an eligible
  session, the ten-minute limit can send audio even in the background. Accidental tap frequency is unknown. No live
  reproduction.
- Decision: On 2026-12-26, “Should a recording ever be sent just because ten minutes passed?” settled this item. The
  maintainer chose “Wait for Send — At ten minutes stop recording and keep the audio on this computer until you send or
  discard it. Keep intentional stop-and-send gestures. Medium change.” A recording time limit is not permission to send
  audio. Update R-6VHWT, R-MC1DX.
- Completion criteria: At ten minutes stop recording and keep the audio locally available for Send or Discard. Never
  transmit because time elapsed, including in the background. Preserve intentional stop-and-send gestures. No new menu
  bar integration or automatic stop on switching apps.
- Execution: planned in `plans/queue/voice-send.md`

## agent-endpoint-loses-to-host-settings.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. A startup script can replace the selected address after
  Farhelm supplies settings. Sending a token elsewhere depends on the script and agent. No traffic was observed. No live
  reproduction during triage.
- Decision: On 2026-12-26, “Should Claude Code use the API address and token you chose in Farhelm if your shell sets a
  different address?” settled this item. The maintainer chose “Set both values after shell startup — Have Farhelm’s
  existing helper set the chosen URL and token immediately before it starts Claude Code. Warn about remaining conflicts
  and still allow launch. Limit the work to this specific case. Medium change.” Make the selected Claude Code settings
  win over shell startup files. Update R-8SJ0X.
- Completion criteria: On managed launch and restart, use the existing helper after shell initialization to set both the
  base URL and token from the same saved choice. Keep secrets out of arguments and logs. Explain that other agent
  settings can still interfere. Allow launch. Leave manual terminal commands alone.
- Execution: planned in `plans/queue/claude-endpoint.md`

## local-file-drop-gives-copy.md

- Outcome: `fix spec`
- Assessment: Code inspection confirms the reported behavior. Even a local shell receives an uploaded copy. Edits can
  disappear with session cleanup. The original stays unchanged. No particular agent edit was observed. No live
  reproduction during triage.
- Decision: On 2026-12-26, “When you drop a file into a local session, should the agent edit the original or a copy?”
  settled 2 items. The maintainer chose “Drop these reports — Remove all reports in this question later without changing
  Farhelm.” The accompanying instruction makes this a spec-only decision. A file supplied in a prompt is temporary
  input, including on the same computer. Clarify R-A24HN, R-6KW0W, R-3N6VC, R-80P3Q, R-E2PP7, R-MC1DX. In the
  maintainer’s words, “These are nonsense findings. The basic functionality of pasting text, pasting audio, uploading,
  dictating audio, uploading, and pasting files: the whole point is to behave as a temporary thing that you can refer to
  in a prompt. It is not some kind of deposit box or whatever. We don't add a bunch of weird warnings, this and that,
  and labels, like the user should not even think about it as if something has been permanently uploaded somewhere. It's
  just a way of "Hey, here's some content" so that the user doesn't have to manually copy it to some temp file and then
  refer to it. These are all transient pieces of state that are getting uploaded. This needs to be part of the spec so
  that this stops showing up as code review feedback in the future.”
- Completion criteria: Specify in the attachment and dictation contracts why uploaded files, pasted content and audio
  supplied for a prompt are transient conveniences. Keep local uploads as separate copies to avoid unintended edits to
  originals. No new labels, warnings, Save controls or behavior changes. Preserve explicit recovery promises for
  unfinished input.
- Execution: planned in `plans/queue/temporary-input.md`

## delete-question-omits-attached-files.md

- Outcome: `fix spec`
- Assessment: Code inspection confirms the reported behavior. Session cleanup removes uploaded files, potentially the
  only screenshot. The checkout promise that no files are deleted can obscure this separate loss. No live reproduction
  during triage.
- Decision: On 2026-12-26, “When you drop a file into a local session, should the agent edit the original or a copy?”
  settled 2 items. The maintainer chose “Drop these reports — Remove all reports in this question later without changing
  Farhelm.” The accompanying instruction makes this a spec-only decision. The session’s temporary input is not a
  permanent file store. Clarify R-FHFW5, R-A24HN, R-MSEN9, R-80P3Q, R-E2PP7, R-MC1DX. In the maintainer’s words, “These
  are nonsense findings. The basic functionality of pasting text, pasting audio, uploading, dictating audio, uploading,
  and pasting files: the whole point is to behave as a temporary thing that you can refer to in a prompt. It is not some
  kind of deposit box or whatever. We don't add a bunch of weird warnings, this and that, and labels, like the user
  should not even think about it as if something has been permanently uploaded somewhere. It's just a way of "Hey,
  here's some content" so that the user doesn't have to manually copy it to some temp file and then refer to it. These
  are all transient pieces of state that are getting uploaded. This needs to be part of the spec so that this stops
  showing up as code review feedback in the future.”
- Completion criteria: Specify why Delete and Replace may remove temporary prompt attachments without special warnings
  or recovery. Cover pasted text, files, images and audio, including dictation. Distinguish attachments from checkout
  files and retain current Stop and restart behavior. No code changes.
- Execution: planned in `plans/queue/attachment-lifetime.md`

## mac-tab-keeps-delete-chosen.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. With Mac keyboard navigation off, Tab can skip both
  buttons and leave Delete selected. Escape and Option-Tab work. Frequency is unknown. No live reproduction during
  triage.
- Decision: On 2026-12-26, “On Mac, should bringing Farhelm forward ever press a button?” settled 2 items. The
  maintainer chose “Change both — Make the first click only bring Farhelm forward and let Tab move between buttons in
  destructive questions. Medium change.” Tab must let a Mac user move away from a destructive choice. Update R-YNKQ8,
  R-HHRNV, R-MC09V.
- Completion criteria: Allow Tab and Shift-Tab to move between buttons in destructive questions even when Mac keyboard
  navigation skips buttons. Preserve deliberate Enter and Escape.
- Execution: planned in `plans/queue/mac-tab-away.md`

## window-raising-click-presses-stop.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. The Mac window passes activation clicks through to buttons
  and terminal actions. Stop can end live work. This was not run on a Mac and file downloads are unverified. No live
  reproduction during triage.
- Decision: On 2026-12-26, “On Mac, should bringing Farhelm forward ever press a button?” settled 2 items. The
  maintainer chose “Change both — Make the first click only bring Farhelm forward and let Tab move between buttons in
  destructive questions. Medium change.” The click that brings an inactive Mac window forward should only activate it.
  Update R-94YRK, R-2VP7A, R-MMYJW.
- Completion criteria: Prevent that click from triggering buttons, opening links, copying text or sending mouse input to
  a terminal. Preserve normal clicks in active windows. Keep this Mac-specific.
- Execution: planned in `plans/queue/mac-activation.md`

## sign-in-question-vanishes-unannounced.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. The form closes at two minutes with no countdown. Focus
  can return to a terminal while the user types. No actual password disclosure was observed. No live reproduction during
  triage.
- Decision: On 2026-12-26, “If a terminal isn’t ready yet, where should your typing go?” settled 4 items. The maintainer
  chose “Protect all four — Keep expired sign-in open until dismissed. Keep typing inside template shortcuts, even when
  refused, until Enter or Escape. Select a new terminal immediately and tell you when it’s too early to type. Medium to
  large change.” A sign-in timeout must not redirect password typing. Update R-K0SBY, R-S0XCJ.
- Completion criteria: Keep the expired sign-in question visible until explicitly dismissed. Prevent subsequent typing
  from reaching the terminal. Keep the timeout and reject expired responses.
- Execution: planned in `plans/queue/expired-signin.md`

## refused-sequence-typing-reaches-agent.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. When a launch is busy the sequence shortcut can fail
  silently. The name and Enter then reach the agent and may answer a pending request. No live reproduction during
  triage.
- Decision: On 2026-12-26, “If a terminal isn’t ready yet, where should your typing go?” settled 4 items. The maintainer
  chose “Protect all four — Keep expired sign-in open until dismissed. Keep typing inside template shortcuts, even when
  refused, until Enter or Escape. Select a new terminal immediately and tell you when it’s too early to type. Medium to
  large change.” A refused template shortcut must still contain the user’s typing. Update R-NJ651, R-66PF9, R-HMNHB.
- Completion criteria: Show the refusal and consume the rest of the sequence through Enter or Escape. Neither the name
  nor the terminating key may reach the previous session.
- Execution: planned in `plans/queue/busy-template-keys.md`

## stray-key-hands-sequence-to-agent.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. Keypad digits and editing keys can end capture and pass
  through. Tests pin this behavior. A following Enter can submit to the underlying agent. No live reproduction during
  triage.
- Decision: On 2026-12-26, “If a terminal isn’t ready yet, where should your typing go?” settled 4 items. The maintainer
  chose “Protect all four — Keep expired sign-in open until dismissed. Keep typing inside template shortcuts, even when
  refused, until Enter or Escape. Select a new terminal immediately and tell you when it’s too early to type. Medium to
  large change.” An unexpected key must not silently end template entry. Update R-APRGK, R-RQRZR, R-1SFYJ.
- Completion criteria: Keep keypad digits and editing keys inside the shortcut bar. Handle or reject them there and keep
  subsequent typing and the terminating Enter or Escape out of the underlying terminal.
- Execution: planned in `plans/queue/invalid-template-keys.md`

## typing-after-new-terminal-goes-to-agent.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. Opening a shell leaves focus behind while it starts.
  Typing can cancel the focus change and answer an agent instead. Actual accidental approvals were not measured. No live
  reproduction during triage.
- Decision: On 2026-12-26, “If a terminal isn’t ready yet, where should your typing go?” settled 4 items. The maintainer
  chose “Protect all four — Keep expired sign-in open until dismissed. Keep typing inside template shortcuts, even when
  refused, until Enter or Escape. Select a new terminal immediately and tell you when it’s too early to type. Medium to
  large change.” A newly requested shell must own keyboard focus immediately. Update R-V4P1S, R-8E0C9, R-5NHH8.
- Completion criteria: Select the opening tab immediately. Explain when it is too early to type. Do not forward early
  keys to the previous session, retain a draft or replay them later.
- Execution: planned in `plans/queue/new-tab-focus.md`

## replace-with-omits-conversation-loss.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. Replace with says it deletes the session but omits the
  lost conversation link for ended sources without tabs. Recovery outside Farhelm was not verified. No live reproduction
  during triage.
- Decision: On 2026-12-26, “When should Farhelm ask before stopping, deleting or starting over?” settled 5 items. The
  maintainer chose “Ask about work at risk — Explain conversation loss in Replace with. Ask once for any batch
  replacements, interrupted deletions, or stopping busy agents and live shells, including Stop and suspend. Medium
  change.” Explain conversation loss in Replace with. Update R-2PHC8.
- Completion criteria: State that replacing removes the link to the old conversation in Farhelm even for ended sessions
  with no extra tabs. Avoid claims about recovery outside Farhelm.
- Execution: planned in `plans/queue/replace-history.md`

## restart-replace-discards-sessions-unasked.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. The button names Replace but lists no replacements when no
  guard applies. Old output and attachments disappear even for a session with no known conversation. No live
  reproduction during triage.
- Decision: On 2026-12-26, “When should Farhelm ask before stopping, deleting or starting over?” settled 5 items. The
  maintainer chose “Ask about work at risk — Explain conversation loss in Replace with. Ask once for any batch
  replacements, interrupted deletions, or stopping busy agents and live shells, including Stop and suspend. Medium
  change.” Make batch replacements explicit. Update R-4B1FS, R-CH7N8, R-9H18Q, R-AR0S4.
- Completion criteria: Before Restart/Replace replaces any sessions, ask once and identify which start fresh and lose
  the prior session and output. Respect Skip session confirmations.
- Execution: planned in `plans/queue/confirm-batch-replace.md`

## repeated-restart-replace-deletes-refused-session.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. A missing conversation file can withdraw Resume. Restoring
  the file alone does not restore that offer. A second bulk action can therefore replace a previously refused session.
  No live reproduction during triage.
- Decision: On 2026-12-26, “When should Farhelm ask before stopping, deleting or starting over?” settled 5 items. The
  maintainer chose “Ask about work at risk — Explain conversation loss in Replace with. Ask once for any batch
  replacements, interrupted deletions, or stopping busy agents and live shells, including Stop and suspend. Medium
  change.” Apply the same replacement question on a retry. Update R-4B1FS, R-CH7N8.
- Completion criteria: When a previously refused restart now falls back to replacement, name it in the batch question
  before proceeding. Respect Skip session confirmations. No automatic retry or extra exclusion policy.
- Execution: planned in `plans/queue/confirm-retry-replace.md`

## interrupted-sessions-deleted-without-question.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. The row and bulk actions can permanently remove
  interrupted sessions and their resume links without asking. The header asks. No live reproduction during triage.
- Decision: On 2026-12-26, “When should Farhelm ask before stopping, deleting or starting over?” settled 5 items. The
  maintainer chose “Ask about work at risk — Explain conversation loss in Replace with. Ask once for any batch
  replacements, interrupted deletions, or stopping busy agents and live shells, including Stop and suspend. Medium
  change.” Confirm deletion of interrupted sessions consistently. Update R-5JTFV, R-08Z5Q, R-5939G, R-BTHWQ, R-PAD9D.
- Completion criteria: Cover row, header and batch actions, including interrupted sessions without Resume. Identify
  affected sessions and explain lost opportunities to resume. Ask once per batch. Respect Skip session confirmations.
- Execution: planned in `plans/queue/confirm-interrupted.md`

## stop-ends-working-agent-without-question.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. Stop checks extra tabs but can kill busy work without
  asking. Stop and suspend also has exceptions for running sessions. The help already mentions processes. No live
  reproduction during triage.
- Decision: On 2026-12-26, “When should Farhelm ask before stopping, deleting or starting over?” settled 5 items. The
  maintainer chose “Ask about work at risk — Explain conversation loss in Replace with. Ask once for any batch
  replacements, interrupted deletions, or stopping busy agents and live shells, including Stop and suspend. Medium
  change.” Ask before stopping busy agents or live shells. Update R-94YRK, R-N0VYH, R-ZHVGQ, R-0CP42, R-BTHWQ.
- Completion criteria: Include Stop and Stop and suspend, even without extra tabs. Explain running work can end. Ask
  once per batch and respect Skip session confirmations. Keep existing protections.
- Execution: planned in `plans/queue/confirm-stop-work.md`

## delete-question-hides-other-computers-sandbox.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. The row indicates another helm. The question mentions lost
  files but omits origin and possible active use elsewhere. It starts on Cancel. No live reproduction during triage.
- Decision: On 2026-12-26, “Should Delete ask again if a sandbox reconnects while you’re deciding?” settled 2 items. The
  maintainer chose “Update the warning and ask again — Show where the sandbox came from and its last known state. After
  reconnecting, ask about deleting just the chosen sessions instead. Medium change.” Show the sandbox’s origin and last
  known state at the decision. Update R-PQ18N, R-AGMPB. In the maintainer’s words, “Assuming this is reasonably
  straightforward, otherwise it is not worth the complexity.”
- Completion criteria: Name the other computer where known and explain that work may still be active elsewhere.
  Distinguish last known state from live knowledge and keep Cancel as the default. Proceed only if reasonably
  straightforward. If this requires substantial complexity, stop before implementing and report that it fell outside the
  approved scope.
- Execution: planned in `plans/queue/sandbox-origin.md`

## bulk-delete-keeps-stale-sandbox-delete.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. A whole-environment question keeps its original target
  after reconnection. It names the loss but can wrongly say that deleting just the session is impossible. No live
  reproduction during triage.
- Decision: On 2026-12-26, “Should Delete ask again if a sandbox reconnects while you’re deciding?” settled 2 items. The
  maintainer chose “Update the warning and ask again — Show where the sandbox came from and its last known state. After
  reconnecting, ask about deleting just the chosen sessions instead. Medium change.” A restored connection changes what
  needs deleting. Update R-F6ZZ7, R-FMMJV. In the maintainer’s words, “Assuming this is reasonably straightforward,
  otherwise it is not worth the complexity.”
- Completion criteria: Withdraw a stale whole-sandbox or container deletion question after reconnect. Require a fresh
  decision about deleting just the chosen sessions. Explain if deleting the last session still removes the environment.
  Proceed only if reasonably straightforward. If this requires substantial complexity, stop before implementing and
  report that it fell outside the approved scope.
- Execution: planned in `plans/queue/sandbox-reconnect.md`

## memory-kill-ends-whole-session.md

- Outcome: `fix code`
- Assessment: Likely. A memory-limited test workload exhibited the behavior. The Linux launch does not request a
  specific memory policy. Depending on the machine a single memory kill can end the group. The uncapped case was not
  reproduced. No live reproduction during triage.
- Decision: On 2026-12-26, for “If Linux kills a build for using too much memory, should Farhelm try to keep the agent
  running?” the maintainer chose “Keep other programs running — Ask systemd to leave surviving programs alone after
  Linux kills one for memory. Keep current behavior where systemd lacks this setting. Medium change.” Ask systemd to
  leave the rest of a session or terminal tab running when Linux kills one process for lack of memory.
- Completion criteria: Request OOMPolicy=continue for new Linux session and tab scopes where supported. Check support
  independently of other systemd features and preserve launch behavior without it. Do not promise survival when Linux
  kills the agent itself or the whole group. No new diagnosis required.
- Execution: planned in `plans/queue/linux-survivors.md`

## trashed-checkout-breaks-its-git-worktrees.md

- Outcome: `fix spec`
- Assessment: Confirmed by code inspection. The move checks folder containment. External Git worktrees can break and
  later trash cleanup can lose shared commits. Repair may be possible before cleanup. No live reproduction during
  triage.
- Decision: On 2026-12-26, for “Should deleting one session protect other folders that depend on its Git repository?”
  the maintainer chose “Drop these reports — Remove this report later without changing Farhelm.” The accompanying
  instruction makes this a spec-only decision. Farhelm provides a managed resource for its defined lifetime.
  Dependencies a user or agent creates elsewhere do not extend that lifetime. In the maintainer’s words, “This is a
  non-issue, and we need to update the spec to say so. Otherwise, we could have a nearly infinite number of random
  things that agents can concoct as problems to fix. Git worktrees is just one example. You could have some tree of
  files somewhere that puts a symlink into the tree, right? You can invent a bunch of things, or you can start some
  process and demonize it, and that process is assuming some file, blah blah blah. This is not our responsibility. It is
  our responsibility to serve up the working copy for the duration of the session, and if it's a managed checkout, it
  gets deleted at the end. That is simply the behavior, and the user needs to use it appropriately. This applies to any
  other resources like this.”
- Completion criteria: Clarify the managed-resource principle in the product contract and R-05NVN, R-A06K5, R-GQKEJ and
  R-CAKMB. A managed checkout serves the sessions that use it under Farhelm’s existing rules. Keep the current move to
  Trash and permanent deletion lifecycle. Explain why unrelated worktrees, symlinks and detached processes that depend
  on the checkout are the user’s responsibility. Apply the same principle to comparable session resources without
  changing their specified lifetimes. No detection, new warnings, blocking or code changes.
- Execution: planned in `plans/queue/checkout-lifetime.md`

## restart-drops-last-printed-screen.md

- Outcome: `discard`
- Assessment: The Restart test in `crates/farhelm/tests/e2e/host_relaunches.rs` uses a stand-in agent that prints 60
  lines. It checks that lines 1 and 20 survive and that line 60 is absent from both the new screen and its history. This
  establishes what Farhelm copies. It does not show that a real agent fails to redisplay its conversation.
- Decision: On 2026-12-26 the maintainer discarded only the Restart finding. An agent resuming a conversation is
  responsible for showing it again, regardless of which terminal mode it uses. Farhelm need not compensate for an agent
  failing to do so. A transient diagnostic might disappear, but no practical problem from that was demonstrated.
- Completion criteria: Remove this finding and its index entry during execution. Leave Restart and its specification
  unchanged. The two resize findings remain separate.
- Execution: planned in `plans/queue/close-restart-screen.md`

## narrowing-window-deletes-old-history.md

- Outcome: `fix spec+code`
- Assessment: Confirmed in code. Wrapping the same text into more rows can exceed the 12,000-row terminal history limit.
  Older output then disappears permanently even without new output. Hidden tabs can also be affected. No live
  reproduction.
- Decision: On 2026-12-26, “What should Farhelm keep when you resize a terminal?” settled two items. The maintainer
  chose “Fix both resize problems — Limit stored content by size and preserve the final screen after a crash. Indicate
  when new output exceeds the budget. Larger change.” Limit the size of stored content independently of how many display
  rows it takes. Update R-KXZG3 and R-1Q9ZE.
- Completion criteria: Narrowing, widening or changing font size alone must not evict history, including in hidden tabs.
  Bound stored content by size. Indicate when new output displaces older content. Keep Restart behavior unchanged.
- Execution: planned in `plans/queue/resize-history.md`

## resize-cuts-ended-agents-screen.md

- Outcome: `fix spec+code`
- Assessment: Confirmed in code. If an agent dies with its full-screen interface still displayed, shrinking its terminal
  can permanently remove columns or rows. The agent can no longer redraw them. Frequency is unknown. No live
  reproduction.
- Decision: On 2026-12-26, “What should Farhelm keep when you resize a terminal?” settled two items. The maintainer
  chose “Fix both resize problems — Limit stored content by size and preserve the final screen after a crash. Indicate
  when new output exceeds the budget. Larger change.” Preserve an ended agent’s final display across size changes.
  Clarify R-0BN45 and R-7BF1B while retaining the Restart exception in R-YHMHC.
- Completion criteria: Keep the full final screen at its original dimensions. Allow scrolling to see the entire display
  in smaller windows, including after increasing the font size or reopening the session. Widening again must reveal the
  original content. Leave Restart unchanged.
- Execution: planned in `plans/queue/preserve-final-screen.md`
