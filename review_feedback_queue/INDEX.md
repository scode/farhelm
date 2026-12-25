# Review feedback queue index

One line per open item. This file must always match the feedback files in this directory.

Each file identifies its reviewed commit, confidence, caveats, and provenance for triage. Findings retained from the
review at `bd8d5d76439f8f36bbc2637b44d7ba4026b65675` have not all been reassessed against later product changes; that
review also had known coverage gaps. An entry records an open finding, not a clean verdict for the surrounding code.

Collection record for the abbreviated review through `00de0b6c`:
[complete findings, candidates, withdrawals, leads and returned proposals](records/review-through-00de0b6c/README.md).
This record is bookkeeping, not an additional feedback item. Provisional buckets preserve unresolved stronger
consequences.

## Highest priority: security or data loss

- [`trailing-bulk-replace-loses-unpublished-conversation.md`](trailing-bulk-replace-loses-unpublished-conversation.md) —
  If a direct agent names its first conversation while no supervisor runs and its host ends too, bulk Replace sees no
  conversation and deletes a resumable session (what is left of a finding fixed otherwise; refusing would refuse every
  such session after a reboot; `R-XJFA6` may accept it; borderline, elevated from reviewer's `other`).

- [`trailing-closed-run-discards-later-in-flight-prompts.md`](trailing-closed-run-discards-later-in-flight-prompts.md) —
  When a direct agent ends with prompts unanswered, `DirectAgentView::drop_unsendable` names the first and counts the
  others, but keeps the text of none of them (`direct_agent/view.rs:3092`).

- [`trailing-reattach-snapshot-before-old-link-removed.md`](trailing-reattach-snapshot-before-old-link-removed.md) —
  After a helm restart or a redialed host link, input on the old connection is accepted after the new snapshot is taken
  (`service/handlers.rs:1891`): a prompt runs after being handed back as not received, and a take-back loses its text.

- [`trailing-bulk-replace-skipped-confirm-closes-tabs.md`](trailing-bulk-replace-skipped-confirm-closes-tabs.md) — With
  Skip session confirmations on, the marked bar's Restart/Replace ends open terminal tabs on one click
  (`session_list/bulk.rs:488`), while Delete now always asks; `R-HEN3Y` and `R-CR7XB` describe this without a reason.

- [`trailing-bind-run-clears-retracting-on-replacement.md`](trailing-bind-run-clears-retracting-on-replacement.md) —
  `DirectAgentView::bind_run` unconditionally clears `self.retracting = None` on replacement runs, silently losing a
  prompt if the host retracted it before Restart (so Restart emits no dropped-prompt warning).

- [`trailing-multiple-before-clear-in-flight-dropped.md`](trailing-multiple-before-clear-in-flight-dropped.md) —
  Multiple prompts in flight before `/clear` drop `before_clear[1..]` from `UNCERTAIN_ID` and `self.cleared`, and
  `direct_agent/tests.rs:9441` enshrines that omission.

- [`lost-microphone-discards-dictation.md`](lost-microphone-discards-dictation.md) — If a microphone disconnects or
  stalls mid-dictation, `voice.rs:205` drops up to ten minutes of recorded speech that is still intact in memory; no
  rule lists this as a discard (borderline `highest`/`other`, raised from `other`).

- [`approval-buttons-shift-without-pause.md`](approval-buttons-shift-without-pause.md) — The approval card's 700 ms
  pause ignores moves (`approvals/answers.rs:73`), so when a band above the terminal goes away in a narrow pane, a click
  aimed at Allow can land on Always allow (positions not measured).

- [`linux-card-answer-moves-focus-to-delete.md`](linux-card-answer-moves-focus-to-delete.md) — On Linux, clicking Deny
  on an approval card over a Delete sandbox question can move focus from Cancel to Delete with no ring, so the next
  Enter deletes the machine (`focus.rs:2071`; layout computed, not measured).

- [`ctrl-c-interrupts-next-queued-turn.md`](ctrl-c-interrupts-next-queued-turn.md) — `DirectAgentView::interrupt`
  (`direct_agent/view.rs:4084`) cancels whichever turn is live, so Ctrl+C aimed at a turn that just ended stops the
  queued prompt that replaced it (`R-HCKBW` describes this without accepting it).

- [`set-aside-draft-lost-on-session-switch.md`](set-aside-draft-lost-on-session-switch.md) — `HistoryExit::apply`
  (`direct_agent/view.rs:1955`) keeps a set-aside draft only in the view's `cleared`, and `parks_on_switch` (`:2555`)
  ignores that, so opening another session and coming back loses it.

- [`recalled-agent-clear-runs-farhelm-clear.md`](recalled-agent-clear-runs-farhelm-clear.md) — `HistoryExit::apply`
  (`direct_agent/view.rs:1972`) drops an arrow pick when Ctrl+C saves the draft, so the agent's `/clear` recalled with
  Up runs Farhelm's and discards queued prompts (`R-F8PMQ` may accept it).

- [`screen-reader-press-hits-control-on-top.md`](screen-reader-press-hits-control-on-top.md) — A screen reader's press
  is replayed as a click at the control's center, so for a covered or scrolled-away control it can allow an agent's
  request or delete a trashed folder (`vendor/gpui/src/window.rs:8329`; overlaps calculated).

- [`sent-dictation-lost-on-quick-switch.md`](sent-dictation-lost-on-quick-switch.md) — Switching session or tab right
  after Send, before the recorder hands over its last audio, silently discards the whole dictated prompt
  (`voice/controller.rs:521`; `R-MC1DX` and `R-D30DP` against `R-2P4J5`).

- [`dictation-lost-when-agent-exits.md`](dictation-lost-when-agent-exits.md) — If the agent exits, or the open session
  is deleted elsewhere, during dictation, up to ten minutes of unsent speech is discarded with no message
  (`voice/controller.rs:521`; `R-2P4J5` discards it on losing the target).

- [`just-opened-tab-closed-uncounted.md`](just-opened-tab-closed-uncounted.md) — `DeleteGuard::for_session`
  (`farhelm-proto/src/lib.rs:3519`) and `stop::guard` protect open tabs only when the row listed none, so a second tab
  not listed yet is closed uncounted (`R-7KJS4` accepts nearly this).

- [`card-replace-ends-hidden-shell-tabs.md`](card-replace-ends-hidden-shell-tabs.md) — With Skip session confirmations
  on, Replace on the recovery card or in the header (`session_pane/card.rs:622`) ends running shell tabs that the card
  itself hides, against `R-MSEN9`; `R-CR7XB` may cover it.

- [`credential-delete-asks-nothing.md`](credential-delete-asks-nothing.md) — Credential Delete
  (`settings/credentials/editor.rs:255`) destroys a write-only saved token on one click, next to Cancel and Save, while
  recipe and custom agent Delete ask first (may be intended).

- [`failed-voice-upload-loses-recording.md`](failed-voice-upload-loses-recording.md) — `finished()` and `hand_over()`
  (`terminal/attachments.rs:1019`, `:1073`) keep no copy of a recording's bytes, so a failed upload or a session switch
  loses up to ten minutes of speech (borderline `highest`/`high`).

- [`close-shortcut-ends-unseen-session-tab.md`](close-shortcut-ends-unseen-session-tab.md) — `SessionPane::park` never
  clears the parked set's `shown_choice` (`terminal/set.rs:2773`), so on return the close-tab shortcut can end a shell
  tab not yet on screen, unasked with confirmations skipped (`R-M0DN7`).

- [`cmd-w-after-tab-exit-deletes-session.md`](cmd-w-after-tab-exit-deletes-session.md) — Once the main terminal has
  shown for one frame, a Cmd+W aimed at a shell tab that just went deletes the session unasked with confirmations
  skipped (`terminal/set.rs:2782`; `R-X3S14` and `R-M0DN7` may accept it).

- [`mac-uninstall-deletes-oddly-named-mount.md`](mac-uninstall-deletes-oddly-named-mount.md) — On a remote Mac,
  Uninstall's mount check (`provisioning/macos.rs:407`) silently skips a volume whose mount line has a second `on` or
  ` (`, so `rm -rf` deletes the files on it when it sits in Farhelm's folder (`R-KKKEH`).

- [`agent-stop-approval-ends-newer-run.md`](agent-stop-approval-ends-newer-run.md) — An approved agent Stop
  (`agent_requests.rs:654`) carries no run or status guard, so Allow ends an agent restarted while the card waited
  (`R-2ABHP` and `R-1K60C` may specify it; borderline `highest`/`other`).

- [`restart-unwritten-prompt-unnamed.md`](restart-unwritten-prompt-unnamed.md) — `Core::carried_run`
  (`direct_agent/runtime.rs:2321`) reports only queued prompts, not ones released but not yet written, so Restart shows
  such a prompt as sent although the agent never got it, and gives no warning.

- [`waiting-delete-runs-after-takeover.md`](waiting-delete-runs-after-takeover.md) — A Delete waiting on a session's
  request fence (`service/handlers.rs:1371`) never checks the owner again, so it runs after another Farhelm takes the
  host over, and the take-over itself can release the fence.

- [`slash-menu-silent-to-screen-readers.md`](slash-menu-silent-to-screen-readers.md) — A screen reader user who types /
  in an agent's prompt is not told that a menu opened or which command is highlighted, though Enter runs that command,
  by default /clear.

- [`agent-waiting-on-you-not-announced.md`](agent-waiting-on-you-not-announced.md) — When the agent in the open session
  asks a question or for permission, a screen reader user hears nothing. The agent waits, and the next key they press in
  the prompt can answer something they never heard.

- [`agent-yolo-refusal-only-offers-loosening.md`](agent-yolo-refusal-only-offers-loosening.md) — An agent's launch
  refused as YOLO, even plain `--agent goose` or a copy of an older Guarded session, gets one text for all causes, whose
  only advice is to let every agent there start YOLO sessions.

- [`host-option-silently-drops-template-sandbox.md`](host-option-silently-drops-template-sandbox.md) — An agent that
  follows the manual (always a retry key, and with it `--host`) turns the user's sandbox or container template into an
  ordinary session on that machine, and nothing says that the sandbox was dropped.

- [`spawn-recipe-template-advice-drops-sandbox.md`](spawn-recipe-template-advice-drops-sandbox.md) — `farhelm spawn`
  with a template that starts a sandbox says the template "sets a host" and to use `farhelm agent create --host`, which
  starts the session on that host without the sandbox.

- [`agent-advised-to-delete-unreadable-template.md`](agent-advised-to-delete-unreadable-template.md) — An agent's edit
  that sets a model on a command template is refused with "delete it and create it again", although agents are never
  shown the command, so following the advice loses the user's command line.

- [`dialogs-hide-that-more-follows.md`](dialogs-hide-that-more-follows.md) — Dialogs that scroll draw no scrollbar, fade
  or other mark, so in Settings, long forms and confirmations a cut list can look complete and a user can confirm
  without knowing there was more to read.

- [`always-allow-hides-fleet-reach.md`](always-allow-hides-fleet-reach.md) — 'Always allow from <host>' lets that host's
  agents stop and delete sessions on every host and rewrite launch templates. The button's help says only that it stops
  asking about commands from this host, and nothing names the setting that undoes it.

- [`stopping-turn-ends-background-commands-unsaid.md`](stopping-turn-ends-background-commands-unsaid.md) — Pressing
  Escape to stop an Antigravity (Farhelm) turn also ends commands left running from earlier turns, such as a dev server;
  the transcript says only 'Turn cancelled' and no help text warns of it.

- [`reboot-drops-queued-prompts-silently.md`](reboot-drops-queued-prompts-silently.md) — When a host reboots while
  prompts wait for a directly integrated agent, they are gone, and neither the recovery card nor the restarted
  conversation says that there were any.

- [`bare-slash-enter-runs-clear.md`](bare-slash-enter-runs-clear.md) — In a directly integrated agent's prompt, typing
  `/` or `/c` and pressing Enter runs `/clear`: the conversation is replaced or queued prompts are deleted, with no
  question and no way back on screen.

- [`blocked-clear-still-deletes-prompts.md`](blocked-clear-still-deletes-prompts.md) — Running `/clear` while an
  Antigravity (Farhelm) agent waits for an approval or answer deletes every queued prompt for good but keeps the
  conversation, and only a count of the prompts is shown.

- [`unsent-draft-vanishes-when-agent-ends.md`](unsent-draft-vanishes-when-agent-ends.md) — When an Antigravity (Farhelm)
  agent exits or fails while you are typing, your text vanishes from the screen, nothing says it is kept for a Restart,
  and Replace opens a new session without it.

- [`first-letter-answers-permission-request.md`](first-letter-answers-permission-request.md) — While an agent's
  permission request waits, a message begun in the empty prompt editor answers it: a first `a` allows always, `y` allows
  once and `n` rejects, without confirmation or undo.

- [`permission-request-cut-off-unmarked.md`](permission-request-cut-off-unmarked.md) — A permission request from an
  agent in the Farhelm interface shows at most 12 lines, fewer in a short window, and nothing says that the rest is
  hidden, so the user can approve a command or edit they never saw in full.

- [`second-enter-approves-permission-request.md`](second-enter-approves-permission-request.md) — A user who objects to
  an agent's permission request in words sees it still waiting and presses Enter again, which picks the highlighted
  first answer, normally Allow, for the very action they objected to.

- [`permission-interrupts-form-answer.md`](permission-interrupts-form-answer.md) — When an agent's permission request
  arrives while the user types an answer into its question form, the form goes away, the next letters go to the prompt
  or answer the request, and the form does not come back afterwards.

- [`trash-row-delete-asks-nothing.md`](trash-row-delete-asks-nothing.md) — In Trash, a row's Delete permanently deletes
  the checkout at once, uncommitted and unpushed work included (`trash/dialog.rs:485`); Delete all beside it asks first,
  and only hover help says that this one does not.

- [`import-erases-remote-session-groups.md`](import-erases-remote-session-groups.md) — Restoring your own export
  permanently erases the groups, pins, mutes and read marks of all remote sessions, plus those hosts' recent folders,
  though the same hosts return. The question never mentions it (borderline `highest`/`high`).

- [`suspended-container-promise-ignores-reboot.md`](suspended-container-promise-ignores-reboot.md) — A suspended
  container's page says its processes are preserved and will continue on resume, with no warning that a reboot of the
  host machine ends them.

- [`recipe-restart-advice-keeps-old-endpoint.md`](recipe-restart-advice-keeps-old-endpoint.md) — The recipe editor says
  to restart a running session to pick up a changed endpoint, but on a connected sandbox or container the restart
  silently keeps the old endpoint and token.

- [`agent-endpoint-loses-to-host-settings.md`](agent-endpoint-loses-to-host-settings.md) — A Claude endpoint or token
  chosen for an SSH host loses to exports in the host's shell startup files, and probably to Claude's own settings,
  while Farhelm reports it saved and sent.

- [`stray-tap-records-and-sends.md`](stray-tap-records-and-sends.md) — Brushing Right Option starts a hands-free
  recording that continues behind other apps; if unnoticed, ten minutes of room sound is uploaded and submitted to the
  agent as a prompt.

- [`unsavable-template-deleted-unasked.md`](unsavable-template-deleted-unasked.md) — A template that Farhelm can still
  launch but no longer save is deleted for good by one press where other templates offer Undo; only the button's words
  warn, and its settings and prompt cannot be brought back.

- [`local-file-drop-gives-copy.md`](local-file-drop-gives-copy.md) — In a session on the user's own computer, dropping a
  project file types the path of a private copy, so an agent told to fix "this file" edits the copy; nothing says it is
  a copy, and it goes away with the session.

- [`mac-tab-keeps-delete-chosen.md`](mac-tab-keeps-delete-chosen.md) — With a Mac's default settings, Tab in a Delete
  question does not move from Delete to Cancel, so a user who presses Tab to back out and then Enter deletes the
  session.

- [`key-after-shell-exit-hits-next-terminal.md`](key-after-shell-exit-hits-next-terminal.md) — When a terminal tab's
  shell exits, the tab to its left or the agent takes its place and the keyboard at once, so a repeated Ctrl+D can end
  the next shell with its background jobs, and an Enter can go to the agent.

- [`adopt-drops-sessions-without-asking.md`](adopt-drops-sessions-without-asking.md) — Choosing Adopt on a host that
  reports a new ID acts at once: its listed sessions vanish and its credential choices, tunnels and permissions are
  cleared. No text mentions the sessions, and the menu shows only "Accept identity".

- [`sign-in-question-vanishes-unannounced.md`](sign-in-question-vanishes-unannounced.md) — An SSH password or code
  question closes itself after two minutes with no limit shown and no word that it expired; if that happens while the
  user types, the rest of the secret and Enter can go into the terminal behind it.

- [`take-over-deletes-delivered-credentials.md`](take-over-deletes-delivered-credentials.md) — Take over, the documented
  way to recover hosts on a new Mac, removes the GitHub token and API endpoint credentials the old Farhelm delivered to
  the host; neither the question, the menu, the docs nor any later message says so.

- [`host-setup-warning-hidden-after-success.md`](host-setup-warning-hidden-after-success.md) — A setup or update that
  ends with a warning, such as that sessions there may end at logout, folds shut and looks like a clean success; no mark
  or message shows afterwards, so the user can lose running agents without having seen it.

- [`remove-host-hides-lost-settings.md`](remove-host-hides-lost-settings.md) — The Remove question says you can add the
  host again anytime to reconnect, but not that its name, permissions, credentials choice, tunnels, pins, groups and
  mutes are deleted for good.

- [`uninstall-hides-lost-settings-and-sessions.md`](uninstall-hides-lost-settings-and-sessions.md) — Uninstall says it
  keeps the host's data, but not that the host's settings in the app, its pins and groups are deleted, or that its ended
  sessions leave the list.

- [`uninstall-leaves-tokens-unmentioned.md`](uninstall-leaves-tokens-unmentioned.md) — Uninstalling Farhelm from an SSH
  host leaves the GitHub token and API credentials it delivered there, and the question calls them only "the host's
  Farhelm data".

- [`restart-to-update-drops-unsent-prompts.md`](restart-to-update-drops-unsent-prompts.md) — Restart to update says
  'Your sessions keep running' and quits at once. Prompts typed but not sent to agents Farhelm runs directly,
  half-filled answers to their questions and open tunnels are gone, with no question or mention.

- [`uninstall-lsof-lists-harmless-sessions.md`](uninstall-lsof-lists-harmless-sessions.md) — When a program blocks
  uninstall, the user is told to run lsof and quit what it lists. That also lists the processes that keep sessions
  alive, which don't block anything, so following the advice can end a working agent for nothing.

- [`undelivered-initial-prompt-lost.md`](undelivered-initial-prompt-lost.md) — When a session is created but its agent
  cannot start (not installed, failed clone, broken shell startup), the initial prompt the user typed is gone: no agent
  got it, the failed session does not show it, and Replace and Clone come up without it.

- [`enter-launches-yolo-past-warning.md`](enter-launches-yolo-past-warning.md) — When Enter on an agent button switches
  a Guarded setup to an agent that only runs in YOLO mode, the same key press launches it, so on a host set not to ask
  the red warning and Undo are never seen.

- [`claude-command-settings-flag-clash.md`](claude-command-settings-flag-clash.md) — If a custom command declared as
  Claude has its own --settings, Claude keeps only one of it and Farhelm's: either the user's deny rules are silently
  dropped, or Restart never becomes available.

- [`codex-example-approval-first-only.md`](codex-example-approval-first-only.md) — The docs recommend codex
  {farhelm_args} --approve-for-me as a custom command, but that flag covers only the first conversation; after /new or
  /clear Codex uses the user's own, possibly looser, settings.

- [`unticked-approvals-follow-last-mode.md`](unticked-approvals-follow-last-mode.md) — Save as template lists
  'Approvals: Guarded' unticked and doesn't say that launches will then use the mode last chosen in New, which can later
  be YOLO (`templates/save.rs:143`).

- [`memory-kill-ends-whole-session.md`](memory-kill-ends-whole-session.md) — On Linux, when a build an agent started is
  killed for lack of memory, the agent and everything else in that session or shell tab is ended too, unlike in an SSH
  login, and nothing says that memory was the cause.

- [`replace-with-omits-conversation-loss.md`](replace-with-omits-conversation-loss.md) — Replace with on an ended or
  interrupted session does not say that the conversation, which Restart could still resume, goes too, although plain
  Replace on the same session asks and says so.

- [`restart-kills-background-jobs-unannounced.md`](restart-kills-background-jobs-unannounced.md) — One click on Restart
  for an idle or exited agent also kills the dev server or long job it left running in the background, with no question,
  no mention beforehand and no notice afterwards.

- [`delete-question-hides-other-computers-sandbox.md`](delete-question-hides-other-computers-sandbox.md) — With one
  Tensorlake project used from two computers, Settings lists the other computer's working sandboxes among leftovers, and
  the Delete question does not say that another Farhelm may be using them (`settings/tensorlake_sandboxes.rs:324`).

- [`clear-deletes-tensorlake-key-unasked.md`](clear-deletes-tensorlake-key-unasked.md) — 'Clear' under the Tensorlake
  API key field deletes the saved key at once, with no question; it reads like emptying the field, and Farhelm can then
  no longer suspend or delete the user's sandboxes (`settings/tensorlake_key.rs:501`).

- [`restart-replace-discards-sessions-unasked.md`](restart-replace-discards-sessions-unasked.md) — One click on
  Restart/Replace deletes every marked session that can't resume and starts an empty one in its place. Nothing asks, and
  nothing says which ones, though a single session's Replace asks first.

- [`bulk-delete-keeps-stale-sandbox-delete.md`](bulk-delete-keeps-stale-sandbox-delete.md) — A Delete question, for one
  session or several, that was opened while a sandbox was reconnecting still says Farhelm can't reach it once it is
  back. Confirming destroys the whole sandbox, though the marked session alone could now be deleted.

- [`repeated-restart-replace-deletes-refused-session.md`](repeated-restart-replace-deletes-refused-session.md) — If
  Restart/Replace can't find a session's saved conversation, it refuses and says to refresh. Pressing it again deletes
  that session and starts an empty one, without asking and with no hint that the button now does something else.

- [`consent-text-toggles-switch.md`](consent-text-toggles-switch.md) — The paragraphs explaining an agent's folder trust
  or hook setup are part of the switch: a click in the text, for example to select the file path it names, turns the
  permission on or off for all hosts at once, without a question.

- [`interrupted-sessions-deleted-without-question.md`](interrupted-sessions-deleted-without-question.md) — After a host
  reboot, Delete in a session's row menu, or on any number of marked interrupted sessions, removes them on one click
  with no question and no undo, although Restart could have resumed them. The open session's Delete asks.

- [`stop-ends-working-agent-without-question.md`](stop-ends-working-agent-without-question.md) — With no terminal tabs
  open, one click on Stop ends a working agent and everything it started, such as a build, without asking. Restart of
  the same agent, which resumes the conversation, asks first.

- [`trashed-checkout-breaks-its-git-worktrees.md`](trashed-checkout-breaks-its-git-worktrees.md) — Deleting a checkout's
  last session moves its repository to the trash. A git worktree made from it elsewhere stops working, even under
  another session, and emptying the trash destroys commits that exist only there. Nothing warns.

- [`delete-question-omits-attached-files.md`](delete-question-omits-attached-files.md) — Delete and Replace permanently
  remove the files that the user attached to the session. Neither question says so, and for a managed checkout the
  Delete question adds "no files are deleted".

- [`ended-session-delete-kills-background-jobs.md`](ended-session-delete-kills-background-jobs.md) — An agent can leave
  a server or long job running when it exits. The session then shows only as exited, and deleting or stopping it kills
  that job at once, without a question or any sign that the job exists.

- [`template-undo-offer-out-of-view.md`](template-undo-offer-out-of-view.md) — With about seven or more templates, or in
  a small window, the ten-second Undo after Delete is drawn out of sight; closing the dialog or deleting another
  template also ends it early, and the template is then gone for good.

- [`quick-launch-inherits-last-approvals.md`](quick-launch-inherits-last-approvals.md) — A template that sets no
  permissions or wrapper starts with those of the last launch, so one key can start YOLO or inside another wrapper after
  unrelated work, with nothing shown before it starts.

- [`refused-sequence-typing-reaches-agent.md`](refused-sequence-typing-reaches-agent.md) — While a launch or host change
  is under way the template sequence shortcut does nothing and says nothing, so the template name or number and Enter
  typed next go to the agent in the open terminal.

- [`stray-key-hands-sequence-to-agent.md`](stray-key-hands-sequence-to-agent.md) — In a template sequence, a keypad
  digit, an arrow or Shift+Backspace ends the sequence without a word; that key, the rest of the typing and Enter go to
  the agent in the open terminal.

- [`restart-drops-last-printed-screen.md`](restart-drops-last-printed-screen.md) — Restart keeps the older scrollback
  but drops the lines that were on screen, such as the error the agent died with, when the agent prints into the
  ordinary terminal. Nothing says that they are gone.

- [`narrowing-window-deletes-old-history.md`](narrowing-window-deletes-old-history.md) — In a terminal with a nearly
  full history of long lines, narrowing the window or enlarging the text deletes the oldest lines for good. Going back
  does not restore them, and nothing says so.

- [`resize-cuts-ended-agents-screen.md`](resize-cuts-ended-agents-screen.md) — After a full-screen agent dies without
  leaving full screen, narrowing the window or enlarging the text cuts off the right side of its last screen for good,
  though that screen is the only copy of its last words.

- [`window-raising-click-presses-stop.md`](window-raising-click-presses-stop.md) — On a Mac, the click that brings
  Farhelm to the front also acts on what is under the pointer: it can stop a working agent without a question, open a
  web link, or replace the clipboard with the session's command.

- [`close-question-names-renumbered-tab.md`](close-question-names-renumbered-tab.md) — If an earlier tab ends while
  "Close Terminal 2?" is open, the question keeps that name, so confirming ends the shell now labelled Terminal 1 while
  another tab is called Terminal 2.

- [`typing-after-new-terminal-goes-to-agent.md`](typing-after-new-terminal-goes-to-agent.md) — A command typed right
  after New terminal goes to the agent and Enter submits it, and because a key was pressed the new shell then stays in
  the background.

- [`exit-in-tab-kills-detached-jobs.md`](exit-in-tab-kills-detached-jobs.md) — Typing exit in a terminal tab silently
  ends jobs the user left running on purpose with nohup, disown or tmux; only the tab's close button warns.

- [`tab-end-kills-users-tmux-server.md`](tab-end-kills-users-tmux-server.md) — If the user's tmux server was first
  started in a Farhelm tab or session, ending that tab or session ends all their tmux windows, also ones opened over
  SSH, with no warning.

## High priority: material UX degradation

- [`trailing-grok-enrichment-overwrites-resumable.md`](trailing-grok-enrichment-overwrites-resumable.md) —
  `evidence::at_admission` collapses `ConcurrentChange` and transient `io::Error` into `resumable = false` with
  `Ok(Accepted)`, durably withdrawing verified Grok Build 2.x Resume readiness and deleting waiting `enrichment.json`
  reports instead of returning `ErrorKind::Internal` for retry.

- [`trailing-retired-grok-launcher-search-hides-grok-build.md`](trailing-retired-grok-launcher-search-hides-grok-build.md)
  — `launcher/search.rs:608` keeps a retired `inputs.harness` active for search scoping on the Agent tab, so typing
  `grok` while replacing or cloning an old Grok session enters `Scope::Model`, hides Grok Build 2.x, and shows "No model
  matches" (borderline `high`/`other`).

- [`trailing-parked-direct-agent-stops-pruning.md`](trailing-parked-direct-agent-stops-pruning.md) — `card::Follow`
  (`session_pane/card.rs:361`) watches only `local_state::selected(cx)`, so after any normal store push on the active
  session, parked direct-agent sets are no longer pruned when deleted, retired, or entering recovery (borderline
  `high`/`other`).

- [`trailing-config-import-modeless-open-panel.md`](trailing-config-import-modeless-open-panel.md) — Interacting with
  Settings while the modeless Open file panel is up can open the import question over another section or Close prompt,
  leave the visible page blank, and hide the import outcome/warning.

- [`trailing-direct-agent-scroller-missing-hover-modality.md`](trailing-direct-agent-scroller-missing-hover-modality.md)
  — Direct-agent transcript scroller omits InputModalityIndependent hover mode, so any key press drops hover, breaks
  Escape dismissal, disables wheel/output hover tracking, and lowers raised refusals.

- [`trailing-failed-retired-yolo-write-silently-dropped.md`](trailing-failed-retired-yolo-write-silently-dropped.md) —
  Failed YOLO 'don't ask again' host write after a draft edit is silently dropped in the launcher and leaks raw refusal
  to Hosts panel (borderline `high`/`other`, elevated from `other`).

- [`trailing-launcher-start-recents-slot-keyed.md`](trailing-launcher-start-recents-slot-keyed.md) — Empty-field recent
  setups in launcher start pane remain slot-keyed (`launcher-recent-{index}`), allowing mid-press shift clicks and stale
  hover tooltips.

- [`trailing-sweep-roots-misses-host-ended.md`](trailing-sweep-roots-misses-host-ended.md) — Guarded Delete still
  refuses a signal-ended tab whose aborted runtime reads unavailable because SessionHosts::sweep_roots misses
  !tab.host_ended (borderline `high`/`other`).

- [`trailing-escape-frame-reuse-across-reconnect-and-overlays.md`](trailing-escape-frame-reuse-across-reconnect-and-overlays.md)
  — `escape_frame` omits `self.connection` and clears on `stream_changed()` / `reconnecting()` / `inert`, letting Escape
  retract an unseen prompt after supervisor-restart ID reuse or cancel an unseen turn behind covering overlays
  (borderline `high`/`other`; the tab-switch and park half is fixed).

- [`trailing-stale-report-file-terminal-less-spin-loop.md`](trailing-stale-report-file-terminal-less-spin-loop.md) —
  Removing `TerminalKind::Tmux => Conflict` in `owned_terminal_anchor` (`core.rs:17454-17471`) returns
  `ErrorKind::Internal` on terminal-less `Interrupted`/`Exited` `Host` rows (including schema-42 migrated tmux rows),
  causing `report_watch` to enter a permanent ~10 Hz rename/read/SQLite/relink spin loop and permanently blocking bulk
  Replace for that session (borderline `high`/`other`).

- [`trailing-host-own-sessions-help-contradicts-commands.md`](trailing-host-own-sessions-help-contradicts-commands.md) —
  `Permission::OwnSessions` help (`hosts/settings.rs:567-581`) unconditionally says agents must ask for same-host,
  other-host, and template actions even when "Run farhelm commands without asking" is on, contradicting active
  permissions (`R-4WE27`/`R-532BN`; borderline `high`/`other`, elevated from reviewer's `other`).

- [`trailing-adoption-discards-pin-child-info.md`](trailing-adoption-discards-pin-child-info.md) — Direct-agent
  `serve()` (`direct_agent/runtime.rs:3637`) discards `pin_child`'s fresher `Info` (which updates
  `connection.input.drained`), leaving `Delivery::Inherited` intents permanently unsettled if pending input drains or
  stdin closes while the child stays running during child pinning.

- [`trailing-transfer-export-frame-not-cleared.md`](trailing-transfer-export-frame-not-cleared.md) —
  `Transfer::export_frame` (`settings/transfer.rs:1197`) is never cleared when leaving Export & import or entering
  Settings search, bypassing the `ActionFrame` presentation gate on return (borderline `high`/`other`, elevated from
  reviewer's `other`).

- [`trailing-single-stop-suspend-moved-on-silent-drop.md`](trailing-single-stop-suspend-moved-on-silent-drop.md) —
  Single-session Stop and suspend / Suspend (`session_list/environment.rs:502`) silently drops without recording any row
  or header notice when the user moves on during `read_activity`, leaving a billed sandbox running (`R-V4P1S`;
  borderline `high`/`other`).

- [`trailing-tensorlake-resume-on-suspending-stalls-120s.md`](trailing-tensorlake-resume-on-suspending-stalls-120s.md) —
  Tensorlake Resume (`tensorlake/lifecycle.rs:290-346`) does not reject a `Suspending` sandbox, overwriting observed
  `Suspending` with `Resuming…`, swallowing 409 Conflict, and stalling 120s while holding the host lock (borderline
  `high`/`other`, elevated from reviewer's `other`).

- [`trailing-macos-modifier-dedup-drops-post-focus-press.md`](trailing-macos-modifier-dedup-drops-post-focus-press.md) —
  `MacWindowState::previous_modifier_flags` (`vendor/gpui_platform_macos/src/window.rs`) is never cleared on
  `windowDidResignKey:`/`windowDidBecomeKey:`, dropping the first lone-modifier press after losing and regaining focus
  while that modifier was held (borderline `high`/`other`).

- [`trailing-lone-modifier-chord-leaves-voice-error-pill.md`](trailing-lone-modifier-chord-leaves-voice-error-pill.md) —
  `actions::voice_modifiers` (`actions.rs:846`) filters `keys.lone` on `controller::active(cx)`, clearing
  `LonePress::Started` on synchronous refusals so lone-modifier chords or Option-drags in shell tabs or refused surfaces
  leave an 8-second voice error pill on screen (`R-6VHWT`; borderline `high`/`other`).

- [`trailing-voice-overlay-readiness-missing-aria-live.md`](trailing-voice-overlay-readiness-missing-aria-live.md) —
  `voice-readiness` (`Role::Status`, `voice/overlay.rs`) has no accessible value and no live setting, so macOS VoiceOver
  does not announce when the microphone is ready (`R-EF4P7`; borderline `high`/`other`, elevated from the reviewer's
  `other`).

- [`trailing-voice-notice-banner-static-label.md`](trailing-voice-notice-banner-static-label.md) —
  `Notice::VoiceInputFailed` (`main_view.rs:598`) renders via `gpui::Text::new` (`Role::Label`, static text) inside
  `Role::Region` instead of a live `Role::Status`/`Role::Alert`, leaving async voice discards and mic-shutdown warnings
  unannounced by screen readers on arrival (borderline `high`/`other`, elevated from reviewer's `other`).

- [`trailing-cancelled-sandbox-inline-ghost-tab-stop.md`](trailing-cancelled-sandbox-inline-ghost-tab-stop.md) —
  `Launcher::sandbox_inline` (`launcher/view/sandbox_question.rs:188-192`) omits `.filter(|inline| inline.is_open(cx))`,
  so cancelling the launcher's inline sandbox creation prompt leaves a ghost `"Creation confirmation"` tab stop in Tab
  order and swallows subsequent `apply_batch` refusal alerts (`R-0GZCQ`; borderline `high`/`other`).

- [`trailing-scrollable-question-drawn-bounds-clipping.md`](trailing-scrollable-question-drawn-bounds-clipping.md) —
  `scrollable_question` / `focus::fully_clipped` (`launcher/view/sandbox_question.rs:198-213`, `focus.rs:1264-1287`)
  checks drawn bounds rather than shown frames and checks only full clipping, letting a fast double Enter/Space (or
  End/PageDown + Enter) or a 1 px partially visible button confirm a billed sandbox before it is shown (`R-TS3VJ`,
  `R-G9KB0`; borderline `high`/`other`, elevated from reviewer's `other`).

- [`trailing-snapshot-build-buttons-missing-action-frame.md`](trailing-snapshot-build-buttons-missing-action-frame.md) —
  `SnapshotBuild::button` in Settings → Recipes (`settings/recipes/places.rs:285-292`, `build.rs:253-339`) and Launcher
  → New sandbox (`launcher/view/recipe_build.rs:124-160,297-305`) omits `prompt::ActionFrame` presentation gating
  against unpresented dirty redraws, letting Enter/Space turn Build into a billed Rebuild or flip busy Building to
  Retry, or a click after a key-triggered dirty draw hit a shifted recipe (`R-G9KB0`, `R-YT23K`, `R-B0KFE`;
  `possible_cover`: `R-5NHH8`, `R-XRNS6`; retained after `DR4` `DISAGREE`; borderline `high`/`other`, elevated from
  reviewer's `other`).

- [`trailing-reopened-runtime-lost-prompt-unwarned.md`](trailing-reopened-runtime-lost-prompt-unwarned.md) — A runtime
  reopened after a failed Delete or Restart never compares the closed run's queue with the checkpoint it adopts
  (`direct_agent/runtime.rs:4110`), so a prompt the host had not saved vanishes without the warning `R-650Q4` requires.

- [`trailing-cutoff-prompt-note-claims-not-received.md`](trailing-cutoff-prompt-note-claims-not-received.md) — After a
  reconnect whose snapshot omits earlier rows, a prompt the agent may have run returns to the editor as "not received"
  (`direct_agent/view.rs:596`, `:2997`), inviting a second run; `R-A70GF` and `R-6A50T` disagree about it.

- [`trailing-broken-line-permission-request-unanswered.md`](trailing-broken-line-permission-request-unanswered.md) — A
  `session/request_permission` or an answer on a line that does not parse is skipped like a notification
  (`direct_agent/acp.rs:4722`), so the agent waits forever while the session shows Working.

- [`trailing-retracting-missing-before-clear.md`](trailing-retracting-missing-before-clear.md) — `Retracting` lacks
  `before_clear` tracking in `run_slash`, so this viewer's own `/clear` after Escape retraction followed by reconnect
  can put a pre-`/clear` prompt back into the empty editor with `UNSENT_TEXT`.

- [`trailing-rehydrate-failed-discards-recovery-warnings.md`](trailing-rehydrate-failed-discards-recovery-warnings.md) —
  `Rehydrate::Failed` in `Core::apply` restores `set_aside` over `transcript` without re-emitting
  `repeat_recovery_warnings`, wiping lost-input warnings added during a mid-`session/load` reconnect (`R-650Q4`).

- [`trailing-restart-fallback-stale-queued-warnings.md`](trailing-restart-fallback-stale-queued-warnings.md) —
  `restart_direct_agent`'s `.unwrap_or(decided)` fallback when `/clear` finishes during settle drops close-time
  `old.carried_run().queued` warnings and reuses stale decision-time warnings (`R-ATSYP`/`R-ACCKR`).

- [`trailing-hung-shell-tab-blocks-close-and-delete.md`](trailing-hung-shell-tab-blocks-close-and-delete.md) — When a
  session's agent has ended and a shell tab's host hangs, closing the tab says to delete the session and Delete refuses
  because of the tab (`service/core.rs:14897`); a session that cannot restart is stuck until the host answers (older
  than the range).

- [`hung-checkout-mount-blocks-host-startup.md`](hung-checkout-mount-blocks-host-startup.md) — Startup cleanup opens
  recorded checkout roots with no time limit before the supervisor accepts connections (`service/core.rs:8906`), so a
  hung network mount keeps the whole host offline (`R-DCCV6` may accept it).

- [`old-checkout-folder-gone-stops-spares.md`](old-checkout-folder-gone-stops-spares.md) — After the old checkout folder
  is deleted or its drive is gone, `attempt()` (`service/spare_builder.rs:337`) fails on every launch before it prepares
  a spare or tidies the cache, with only a log line.

- [`downloads-need-hard-link-support.md`](downloads-need-hard-link-support.md) — `publish_no_clobber`
  (`farhelm-common/src/files.rs:665`) publishes only by hard link, so every desktop download fails when Downloads is on
  exFAT, FAT or some network shares (`R-M10FN`; borderline `high`/`other`).

- [`unrecorded-supervisor-blocks-updated-app.md`](unrecorded-supervisor-blocks-updated-app.md) — If the app dies between
  starting its supervisor and recording it (`farhelm-desktop/src/lib.rs:1444`), a later update with a new protocol
  refuses every launch and tells the user to stop a supervisor they never started.

- [`owned-elsewhere-blocks-desktop-startup.md`](owned-elsewhere-blocks-desktop-startup.md) — `local_supervisor_refusal`
  (`farhelm-desktop/src/lib.rs:1670`) has no case for a machine another Farhelm took over, so the app refuses to open on
  every launch and Take over, inside the window, can't be reached.

- [`cjk-punctuation-joins-printed-links.md`](cjk-punctuation-joins-printed-links.md) — `URLS` and `SENTENCE_END`
  (`farhelm-grid-model/src/links.rs:21`, `paths.rs:66`) know only ASCII punctuation, so in Chinese or Japanese replies a
  following `，` or `。` breaks the web or file link (borderline `high`/`other`).

- [`compose-key-types-intermediate-keys.md`](compose-key-types-intermediate-keys.md) — On Linux without an input method,
  `map_key` (`farhelm-input-mapping/src/keys.rs:151`) sends a Compose sequence's intermediate keys to the program, so
  Compose `'` `e` types `'é` instead of `é` (`R-CAP7W`).

- [`mac-ascii-dead-keys-sent-uncomposed.md`](mac-ascii-dead-keys-sent-uncomposed.md) — On macOS, dead keys with an ASCII
  accent go straight to the program (`farhelm-input-mapping/src/keys.rs:151`), so on French or US International layouts
  `^` then `e` types `^e` instead of `ê` (`R-CAP7W`; not tried on a Mac).

- [`alt-letters-dead-on-non-latin-layouts.md`](alt-letters-dead-on-non-latin-layouts.md) — `map_key`
  (`farhelm-input-mapping/src/keys.rs:170`) treats Alt plus a non-ASCII letter as text that Linux then drops, so Alt
  shortcuts do nothing on Cyrillic, Greek and similar layouts (borderline `high`/`other`).

- [`smooth-scroll-sends-full-steps.md`](smooth-scroll-sends-full-steps.md) — `WheelAccumulator::consume`
  (`farhelm-input-mapping/src/pointer.rs:189`) does not add up fractions of a line, so on Linux an X11 touchpad or
  high-resolution wheel sends a full-screen program a whole step per tiny move.

- [`agent-delete-card-omits-checkout-trash.md`](agent-delete-card-omits-checkout-trash.md) — An agent's Delete card
  never says that the session's managed checkout can move to the trash, as the app's own Delete question does
  (`approvals/model.rs:595`; could be `highest` under `R-MSEN9`).

- [`choosing-waiting-request-sends-focus-to-terminal.md`](choosing-waiting-request-sends-focus-to-terminal.md) —
  Pressing Enter on a waiting request opens its card but sends focus to the session's terminal, so the next keys go to
  that session's agent (`approvals/region.rs:287`; `R-S0XCJ` may accept it).

- [`one-line-code-fence-hides-reply-text.md`](one-line-code-fence-hides-reply-text.md) — `ReplyBlocks::read`
  (`direct_agent/transcript.rs:2676`) takes any line starting with three backticks as a fence, so a one-line fenced
  command vanishes from the reply and later text is drawn as code (`R-Z6HX9`).

- [`exact-command-name-loses-to-longer-one.md`](exact-command-name-loses-to-longer-one.md) — `default_highlight`
  (`direct_agent/slash.rs:426`) prefers an exact name only for choices, so typing `/review` in full and Enter runs
  `/review-pr` if the agent lists that first.

- [`host-menu-opens-on-remove.md`](host-menu-opens-on-remove.md) — While a host's setup, update or uninstall check waits
  for a sign-in answer, its menu opens on Remove (`hosts/menu.rs:194`), so Enter starts forgetting the host, at once if
  removal questions are off (borderline `high`/`other`).

- [`host-command-refusal-hidden-from-rail.md`](host-command-refusal-hidden-from-rail.md) — During a session launch,
  Update, Re-run, Uninstall, Remove, Retry, Adopt and Take over chosen from a sidebar host do nothing, with the reason
  only in the closed Hosts panel (`hosts/remedies.rs:225`; borderline `high`/`other`).

- [`failed-sandbox-setup-stranded-by-restart.md`](failed-sandbox-setup-stranded-by-restart.md) — Quitting the app loses
  Re-run for a sandbox whose first setup failed (`hosts/offers.rs:590`); its errors still say 'run setup again', and
  deleting it is the only way out (`R-RHMWC`; borderline `high`/`other`).

- [`mac-saved-key-not-noticed-in-add-host.md`](mac-saved-key-not-noticed-in-add-host.md) — On macOS, saving a Tensorlake
  key through Add host's Open Settings button leaves the form saying none is saved, because it rereads only when focus
  returns to the button (`hosts/add/tensorlake.rs:233`).

- [`refused-host-setup-silent-from-rail.md`](refused-host-setup-silent-from-rail.md) — If setup of a host added from the
  sidebar is refused after the user moved on, the only message is in the closed Hosts panel (`hosts/setup.rs:582`), and
  opening Add host again erases it unread (borderline `high`/`other`).

- [`clone-and-browse-folders-not-tied-to-machine.md`](clone-and-browse-folders-not-tied-to-machine.md) — Clone
  (launcher/draft.rs:625) and Browse (view/browse.rs:138) leave folder_install empty, so a refused launch reopened after
  its host was adopted onto another machine starts in the same-named folder there (R-YX48Z, R-EJQPF).

- [`checkout-detour-drops-folder-machine-check.md`](checkout-detour-drops-folder-machine-check.md) — choose_destination
  and choose_repository (launcher/draft.rs:1296, 1336) clear a history folder's installation but keep its path, so after
  a return to Folder a launch on an adopted host is no longer refused (R-EJQPF, R-AQDRR).

- [`recent-folder-click-binds-live-machine.md`](recent-folder-click-binds-live-machine.md) — A click in the launcher's
  folder dropdown binds the folder to the live host row (launcher/view/history.rs:389), not the installation that
  offered it, so the wrong-machine refusal is off for that folder (R-CK99T, R-GTHSB).

- [`pasted-line-endings-lock-prompt.md`](pasted-line-endings-lock-prompt.md) — The launcher
  (launcher/view/shown_text.rs:173) and the template editor (templates/editor.rs:495) lock an initial prompt the user is
  writing once it holds a pasted \r, a joined emoji or a ZWNJ; clearing it is the only way to edit.

- [`typed-model-dropped-by-launch-press.md`](typed-model-dropped-by-launch-press.md) — Leaving the launcher's model
  field resets the typed text before the button acts, so model_pending (launcher/view/model_field.rs:137) is false and
  Launch or Restart goes out on the old model with no message.

- [`template-folder-follows-host-to-new-machine.md`](template-folder-follows-host-to-new-machine.md) — Applying a
  template that names both a host and a folder calls edit_folder (templates/apply.rs:689), which records no
  installation, so a launch after the host is adopted onto another machine is not refused (R-N5PTQ, R-YX48Z).

- [`dismissed-launch-notice-blocks-quick-launch.md`](dismissed-launch-notice-blocks-quick-launch.md) — The launch
  notice's Dismiss (main_view.rs) withdraws only the banner; a failed New form stays held, so quick-launch chords and
  Cmd+J do nothing without a word until New brings it back.

- [`waiting-template-dropped-by-launch.md`](waiting-template-dropped-by-launch.md) — A template picked while the model
  catalog loads only waits in a queue (launcher/view.rs:1172) that nothing shows and Launch clears, so the session
  starts or replaces its source without it (R-TZDNA specifies the drop, not the silence).

- [`waiting-template-overwrites-later-choices.md`](waiting-template-overwrites-later-choices.md) — Templates waiting for
  the model catalog (launcher/view.rs:1172) are applied to the draft as it stands when the read answers, over any edits
  made since, so a later Guarded choice can turn back into YOLO (R-DSP39).

- [`fractional-scaling-refuses-links-at-edge.md`](fractional-scaling-refuses-links-at-edge.md) — On Linux at 125% or
  150% scaling, a link preview pushed against the right edge rounds a pixel past it, so the click is refused every time
  as 'preview isn't visible' (`layers.rs:2990`; not observed running).

- [`held-escape-on-launcher-list-discards-draft.md`](held-escape-on-launcher-list-discards-draft.md) — Holding Escape to
  close New session's folder, model, host or branch list goes on to close the dialog and discards the draft, a typed
  prompt included (`layers.rs:1704`; `R-X7RG1`).

- [`input-method-typing-not-counted-as-moving-on.md`](input-method-typing-not-counted-as-moving-on.md) — Typing
  Japanese, Chinese or Korean doesn't count as moving on, so a finishing launch or new terminal switches the view and
  the rest goes to another agent (`focus.rs:348`; `R-8E0C9`).

- [`delete-notice-band-drops-left-behind-paths.md`](delete-notice-band-drops-left-behind-paths.md) — The one-slot Delete
  notice band (`session_list/delete_notice.rs:114`) lets a bulk Delete, a later Delete or a sandbox 'stays' count erase
  an unread 'checkout was not archived' path (`R-74JV4`; borderline `high`/`other`).

- [`bulk-confirm-silently-skips-hidden-sessions.md`](bulk-confirm-silently-skips-hidden-sessions.md) — `confirm_bulk`
  (`session_list/bulk.rs:1153`) and `send_environments` (`bulk_environment.rs:607`) drop targets hidden by a filter,
  collapse or failed listing silently, though the question lists them (`R-97RYH`; borderline `high`/`other`).

- [`filter-change-waits-for-slow-commands.md`](filter-change-waits-for-slow-commands.md) — The helm runs a session-list
  filter change only after earlier ordered commands answer (`ui_channel.rs:1035`), so a slow Restart holds the list and
  mutes status sounds for up to 20 s (`R-1QVQG` vs `R-RQCY2`; borderline `high`/`other`).

- [`early-modifier-release-clears-marks.md`](early-modifier-release-clears-marks.md) — The row click handler
  (`session_list/row.rs:531`) reads the modifiers at mouse-up, so a Shift or Cmd/Ctrl click whose key is released first
  opens the session and clears every mark (`R-AE8SZ`; borderline `high`/`other`).

- [`right-to-left-paragraph-lines-reversed.md`](right-to-left-paragraph-lines-reversed.md) — Hebrew or Arabic text that
  wraps in a direct agent's transcript or a dialog shows its last line first (`host_text.rs:909`), because GPUI wraps
  after reordering.

- [`trash-recheck-disables-buttons-and-moves-focus.md`](trash-recheck-disables-buttons-and-moves-focus.md) — While any
  host frees space, the open Trash dialog disables every Delete and Retry about every 3 seconds and throws keyboard
  focus off them (`trash/dialog.rs:398`, `R-1AA63`; borderline `high`/`other`).

- [`take-over-question-loses-cancel-focus.md`](take-over-question-loses-cancel-focus.md) — In the Take over host and
  host settings discard questions, a click on empty space moves focus off Cancel, and Enter then presses the risky
  answer (`hosts/add.rs:653`, `hosts/settings.rs:1211`; `R-K8WN2`).

- [`recovery-card-strands-live-shell-tabs.md`](recovery-card-strands-live-shell-tabs.md) — `SessionPane::sync`
  (`session_pane.rs:581`) drops the whole terminal set behind the recovery card, so shell tabs that still run are
  unreachable, and without Resume every way forward ends them (`R-S4T8H` requires the hiding).

- [`export-panel-outlives-settings-silently.md`](export-panel-outlives-settings-silently.md) — On a Mac, if Settings
  closes while the export's Save panel is open (`settings/transfer.rs:240`), the panel stays usable but Save writes no
  file and says nothing (panel behavior not observed).

- [`connection-screens-silent-to-screen-readers.md`](connection-screens-silent-to-screen-readers.md) — The Reconnecting,
  taken-over and refused screens and the lost-connection and launch notices reach no assistive technology
  (`main_view.rs:501`), so a screen reader finds an empty window or a bare Retry (`R-R6TZG`).

- [`sign-in-button-silent-during-launch.md`](sign-in-button-silent-during-launch.md) — Sign in on a sidebar host or an
  unavailable session silently does nothing while any session launches or that host has other work (`sign_in.rs:549`),
  though the button stays enabled (borderline `high`/`other`).

- [`danger-banner-and-alerts-not-announced.md`](danger-banner-and-alerts-not-announced.md) — The launcher's danger
  banner (`launcher/view/escalation.rs:218`), refused-launch alert, progress pill and upload failures set a role but no
  live priority, so no screen reader announces them (borderline `high`/`other`).

- [`home-folder-template-keeps-old-repository.md`](home-folder-template-keeps-old-repository.md) — `replay`
  (`templates/apply.rs:689`) calls `edit_folder`, which does nothing once an environment is chosen
  (`launcher/draft.rs:1272`), so a template's home folder never clears a chosen repository and Launch clones it.

- [`session-click-redirects-pending-quick-launch.md`](session-click-redirects-pending-quick-launch.md) —
  `settle_folder_default` (`launcher/view/history.rs:369`) reads the live selection while a hidden quick launch waits,
  so opening another session on the host redirects the launch into its folder; only host-resuming launches are
  protected.

- [`stacked-templates-raise-permission-unwarned.md`](stacked-templates-raise-permission-unwarned.md) —
  `escalation_since` (`launcher/draft.rs:1076`) returns nothing when a batch ends on the agent it began with, so Goose
  on Approve becomes YOLO with no red banner (`R-2456G`, `R-4XYRN`; borderline `high`/`other`).

- [`completed-name-launches-longer-named-template.md`](completed-name-launches-longer-named-template.md) —
  `Sequence::enter` (`templates/sequence.rs:223`) prefix-matches a Tab-completed name again, so if that template is
  gone, a longer-named one launches unseen (`R-RJXBB` and a test may accept it; borderline `high`/`other`).

- [`session-switch-cancels-download-silently.md`](session-switch-cancels-download-silently.md) — A save's task lives in
  the terminal's `FileLinks` (`terminal/files/download.rs:140`), so switching sessions or closing the tab cancels it
  with no notice, unlike a cut-off upload (`R-97RYH`; borderline `high`/`other`).

- [`zshenv-path-breaks-proxyjump-sign-in.md`](zshenv-path-breaks-proxyjump-sign-in.md) — Interactive sign-in finds its
  jump helper only through PATH (`ssh_sign_in.rs:242`), so a `~/.zshenv` that sets PATH outright makes every ProxyJump
  host unreachable from Farhelm, though plain ssh works.

- [`tailscale-ssh-browser-check-link-hidden.md`](tailscale-ssh-browser-check-link-hidden.md) — Sign-in turns only
  askpass requests into questions (`ssh_sign_in.rs:794`), so the browser-check link a Tailscale SSH server prints
  appears only in the timeout error, after Farhelm has ended the attempt.

- [`slow-link-never-opens-long-direct-transcript.md`](slow-link-never-opens-long-direct-transcript.md) — The client
  gives an attach 5 s to deliver its first whole message (`farhelm-helm-client/src/terminal.rs:810`), but a direct
  agent's first message can be about 1 MiB, so under about 210 KB/s every attempt restarts forever.

- [`import-before-takeover-keeps-remote-entry-trust.md`](import-before-takeover-keeps-remote-entry-trust.md) —
  `collides_with` (`store/config_bundle.rs:1512`) compares with an identity that is stored only after Take over, so an
  import before it keeps the imported entry's trust and locks this machine's own entry out as a duplicate.

- [`container-start-failure-reason-discarded.md`](container-start-failure-reason-discarded.md) — When `podman run`
  creates a container but cannot start it, `create` drops Podman's error (`environment/podman.rs:1557`) and says 'the
  container is created; use Resume', though Farhelm then deletes the container.

- [`stuck-image-tag-blocks-image-cleanup.md`](stuck-image-tag-blocks-image-cleanup.md) — `retire_images_unlocked`
  (`podman/build.rs:1030`) returns at the first tag Podman reports absent, so after one interrupted capture every later
  superseded image of that recipe stays on the host's disk.

- [`stopped-container-waits-for-host-farhelm.md`](stopped-container-waits-for-host-farhelm.md) — The Stopped arm
  (`manager.rs:5383`) requires the container host's own Farhelm to be connected, so on a Podman-only, version-skewed or
  taken-over host a stopped container gets no start and no Resume.

- [`gone-container-host-cannot-be-removed.md`](gone-container-host-cannot-be-removed.md) — A dead or reinstalled
  container host cannot be removed (`store/podman.rs:380`), nor its recipes deleted, since both need cleanup on that
  machine first; configuration import stays blocked too.

- [`mac-sessions-lack-utf-locale.md`](mac-sessions-lack-utf-locale.md) — Sessions on a Mac, remote
  (`provisioning/macos.rs:93`) or local, get no `LANG` or `LC_*` from Farhelm, so without one in startup files programs
  likely run as plain ASCII, unlike over SSH (`R-06JRG`; macOS premise unverified).

- [`tailscale-setup-reresolves-peer-each-step.md`](tailscale-setup-reresolves-peer-each-step.md) — Each setup or Update
  step looks a Tailscale node name up again (`provisioning/backend.rs:1090`), so if the name moves to another machine
  mid-run, the rest runs there; only Uninstall pins the peer (`R-HG9BC`; `R-MXNY1` may accept it).

- [`uninstall-ignores-containers-until-last-step.md`](uninstall-ignores-containers-until-last-step.md) — Uninstall does
  not check for containers on the host (`provisioning/service.rs:2446`): it stops the supervisor and deletes the
  program, then fails at the last step because containers block removal, leaving a listed host without Farhelm.

- [`older-protocol-host-hides-other-owner.md`](older-protocol-host-hides-other-owner.md) — A protocol refusal never
  reports the owner, so Update (automatic by default) replaces the supervisor of a host another Farhelm owns
  (`provisioning/service.rs:3745`) and locks that Farhelm out (`R-QPEP8`).

- [`automatic-update-reverses-failed-uninstall.md`](automatic-update-reverses-failed-uninstall.md) — The
  automatic-update scan (`provisioning/automatic.rs:237`) ignores a failed Uninstall, so it can reinstall Farhelm on an
  out-of-date host the user asked to remove it from and replace the record of what was left (`R-C8FF5`).

- [`update-succeeds-with-old-build-answering.md`](update-succeeds-with-old-build-answering.md) — `attach_supervisor`
  (`provisioning/service.rs:4138`) never compares the answering build with the installed one, so on a host with a
  hand-started old supervisor Update falsely succeeds and automatic updates can repeat, dropping sessions.

- [`update-installs-on-unverified-silent-host.md`](update-installs-on-unverified-silent-host.md) — Update never compares
  the recorded identity when no supervisor answers (`provisioning/service.rs:2091`, `3522`), so it can install Farhelm
  on another machine now behind the destination before failing with the identity message.

- [`update-downgrades-stopped-host.md`](update-downgrades-stopped-host.md) — With no supervisor answering, Update and
  Update all (`provisioning/service.rs:2091`) skip the version, schema, upgrade-floor and owner checks, so an older
  build can replace a newer one that then cannot open its database (`R-V0PFN`).

- [`slow-host-check-stalls-other-actions.md`](slow-host-check-stalls-other-actions.md) — Host checks and the Settings
  container and Tensorlake requests use the ordered lane (`operations.rs:262`), so one slow host stalls launch, restart,
  rename, tabs and saves everywhere for up to 20 s each, adding up in Update all (`R-AHFM9`).

- [`late-delete-replace-failure-only-logged.md`](late-delete-replace-failure-only-logged.md) — After the 20-second
  reply, a failed Delete or Replace is only logged (`log_late_failure`, `sessions.rs:4081`), so the row keeps saying it
  is still running and Replace's 'both sessions exist' is lost (borderline `high`/`other`).

- [`replace-with-says-not-launched-after-create.md`](replace-with-says-not-launched-after-create.md) — When Replace with
  created its session but couldn't remove the source, the launcher (`launcher/launch.rs:861`) says 'Not launched.' and
  keeps the draft armed, so Launch again starts a duplicate agent (`R-WBB7X`).

- [`launch-lost-host-answer-says-not-launched.md`](launch-lost-host-answer-says-not-launched.md) — New, Clone and
  Replace with say 'Not launched.' (`launcher/launch.rs:865`) when the host link drops after the create was sent, though
  the session may be starting; Launch again can duplicate it (`R-QH0VN`).

- [`one-failed-poll-discards-snapshot-build.md`](one-failed-poll-discards-snapshot-build.md) — `take_snapshot` and the
  other build waits (`tensorlake/build.rs:1176`) treat any single failed status read as a failed build, then delete the
  builder and its snapshot, so the billed build starts over.

- [`replaced-tensorlake-key-forgets-live-sandboxes.md`](replaced-tensorlake-key-forgets-live-sandboxes.md) — After
  saving another account's Tensorlake key, Delete takes a 404 as proof of deletion (`tensorlake/hosts.rs:675`,
  `build.rs:1238`) and forgets sandboxes and snapshots that still exist and bill (404 unverified).

- [`recipe-cleanup-misses-late-snapshot.md`](recipe-cleanup-misses-late-snapshot.md) — `sweep_owned_sandbox_with_limit`
  (`tensorlake/build.rs:1237`) lists snapshots without waiting for termination, so a suspend snapshot still being
  written is missed, forgotten and billed out of sight.

- [`manual-reinstall-reuses-old-supervisor.md`](manual-reinstall-reuses-old-supervisor.md) — After Trash and reinstall
  on a Mac, `observe` (`managed_supervisor.rs:270`) likely sees the old supervisor as foreign, so the new app reuses it
  and local sessions fail (macOS premise unverified; borderline `high`/`other`).

- [`codex-large-header-blocks-capture.md`](codex-large-header-blocks-capture.md) — `CodexLocator::verify` caps the
  transcript's first record at 64 KiB (`agent_kind/codex.rs:211`), and Codex writes a custom `model_instructions_file`
  into it, so a large one refuses every report and Restart is unavailable or stale.

- [`claude-moved-transcript-restarts-fresh.md`](claude-moved-transcript-restarts-fresh.md) — `claude::transcript`
  (`agent_kind/claude.rs:73`) treats a missing reported file as never saved, so a Restart after Claude's `/cd` moved the
  transcript can start fresh and forget the conversation (whether `/cd` sends a report is open).

- [`claude-restart-blank-behind-home-wrapper.md`](claude-restart-blank-behind-home-wrapper.md) — Restart of a Claude
  session behind a home-remapping wrapper finds no transcript (`agent_kind/mod.rs:2811`), so it silently starts a blank
  conversation and forgets the real one (`R-JVJKA` names it a known gap without accepting it).

- [`delete-waits-for-agent-environment-launch.md`](delete-waits-for-agent-environment-launch.md) — A user's Delete or
  Replace waits without limit on the session's request fence (`service/handlers.rs:1371`), so an allowed sandbox or
  container launch its agent asked for can hold it for 30 minutes while the agent keeps working.

- [`claude-remapped-home-restart-starts-fresh.md`](claude-remapped-home-restart-starts-fresh.md) — If a wrapper gives
  Claude a different view of its home, Restart can't see the saved transcript, silently starts a new conversation and
  clears the saved link (`service/core.rs`, `R-JVJKA` calls it a known gap without a reason).

- [`repeated-tool-start-blanks-approval-action.md`](repeated-tool-start-blanks-approval-action.md) — `start_tool`
  rebuilds a running call's kept action from an empty base (`direct_agent/acp.rs:4353`), so a sparse repeated start
  blanks it or marks a lost one known, and Allow can be offered without the command (`R-2G0T3`).

- [`restart-during-load-drops-set-aside-history.md`](restart-during-load-drops-set-aside-history.md) —
  `Core::carried_run` (`direct_agent/runtime.rs:2321`) ignores `set_aside`, so a Restart during `session/load` carries
  only the partial replay and loses the earlier history and the undelivered-prompt warnings.

- [`cut-diff-shows-untouched-lines-changed.md`](cut-diff-shows-untouched-lines-changed.md) — `fit_body`
  (`direct_agent/transcript.rs:206`) cuts a diff's old and new text separately before the desktop compares them, so an
  edit to a file over about 16 KB can show untouched lines as changed or hide the edit.

- [`echoed-prompt-lost-at-supervisor-stop.md`](echoed-prompt-lost-at-supervisor-stop.md) — `DirectAgentHandle::input`
  (`direct_agent/runtime.rs:3218`) shows a prompt as sent or queued before any checkpoint holds it, so one sent just
  before the supervisor stops vanishes unnamed (`R-4TAK1` may accept it).

- [`stale-tab-sockets-delay-startup.md`](stale-tab-sockets-delay-startup.md) — After a power loss, `remove_ended_socket`
  (`host_reclaim.rs:748`) clears dead tabs' sockets one at a time, 3 s each, before the supervisor serves, so with about
  seven tabs the desktop app gives up at 35 s.

- [`wide-keycap-past-cap-breaks-terminal-view.md`](wide-keycap-past-cap-breaks-terminal-view.md) — Past the 64 MiB
  cell-extras cap, a widened keycap base becomes a wide ASCII cell that `row_from_cells` (`grid_output.rs:210`) cannot
  encode, so every attach fails and the app reattaches twice a second.

- [`spare-checkout-moved-tag-fails-launch.md`](spare-checkout-moved-tag-fails-launch.md) — The ready checkout's
  `fetch --prune --prune-tags` (`spare_take.rs:88`) does not force tags, so a moved `nightly` or `v1` tag likely fails
  the launch with no fallback clone (Git behavior read, not run).

- [`unscoped-stop-misses-sudo-processes.md`](unscoped-stop-misses-sudo-processes.md) — Without systemd scopes, cleanup
  drops processes owned by other users (`procs.rs:1536`, `sweep.rs:661`), so Stop, Restart and Delete report success
  while an agent or program run through sudo keeps running.

- [`torn-pi-omp-extension-never-repaired.md`](torn-pi-omp-extension-never-repaired.md) — `materialize_asset`
  (`pi_extension.rs:100`) publishes the shared Pi/OMP extension without fsync and refuses a mismatch forever, so a crash
  after the first launch can end conversation capture and Restart on that host.

- [`codex-wrapper-prompt-blocks-launch.md`](codex-wrapper-prompt-blocks-launch.md) — The Codex home probe runs the
  wrapper in a background process group (`bounded_command.rs:85`), so one that prompts on the terminal is stopped and
  every launch is refused after 30 s (job control assumed; `high`/`other`).

- [`refused-create-retry-deletes-used-session.md`](refused-create-retry-deletes-used-session.md) — `rollback_delete`
  (`supervisor/src/store.rs:7078`) checks only the pending key and generation 0, so a refused create retry can delete a
  session that ran and was stopped (several faults; `R-XJFA6` may accept it).

- [`app-started-in-session-dies-with-it.md`](app-started-in-session-dies-with-it.md) — The desktop app starts its
  supervisor without removing inherited session markers (`farhelm-desktop/src/lib.rs:1407`), so ending the session it
  was started from makes the sweep signal the supervisor and the app.

- [`output-after-gap-swallowed-by-cut-sequence.md`](output-after-gap-swallowed-by-cut-sequence.md) — `on_gap`
  (`farhelm-supervisor/src/hosts/terminal.rs:4024`) leaves the parser inside a cut title, link or clipboard sequence, so
  plain output after the gap vanishes until the next escape (`R-RVW58`; borderline `high`/`other`).

- [`late-whole-environment-delete-failure-only-logged.md`](late-whole-environment-delete-failure-only-logged.md) — a
  whole sandbox or container Delete that fails after the 20-second bound, before the environment is sealed, goes only to
  `log_late_failure` (`sessions.rs:4059`), though the reply says the hosts list will show the result (accepted today by
  R-AJ1SR, R-3575J, R-19PR4 and R-HH78C; borderline `high`/`other`).

- [`setup-rerun-downgrades-silent-host.md`](setup-rerun-downgrades-silent-host.md) — rerunning a failed setup on a host
  whose supervisor doesn't answer plans an Add (`provisioning/service.rs:1360`) with no version, database or owner
  check, so it can install an older Farhelm or miss another owner (R-QPEP8).

- [`approval-hides-right-to-left-prompt.md`](approval-hides-right-to-left-prompt.md) — On Linux, a long line that starts
  in Hebrew or Arabic is drawn almost entirely outside its box in an agent's Add host dialog, notices, session titles
  and other places (`host_text.rs`); on approval cards it is visible, with its wrapped lines in reverse order
  (`R-V21EK`).

- [`hung-exited-chat-session-undeletable.md`](hung-exited-chat-session-undeletable.md) — after a supervisor restart, a
  direct agent's session that shows as exited but whose agent host hangs refuses every Delete the app offers
  (`service/core.rs:15081`); only an unconditional Delete ends the host, and no client sends one for such a row (R-1P2ZG
  accepts a close neighbor; borderline `high`/`other`).

- [`full-width-opening-bracket-breaks-path-link.md`](full-width-opening-bracket-breaks-path-link.md) — `DELIMITERS`
  (`farhelm-grid-model/src/paths.rs:66`) lists ASCII brackets only, so a path right after `（` or `「` takes the bracket
  in and is not clickable (R-E1B0S).

- [`full-width-marks-join-printed-links.md`](full-width-marks-join-printed-links.md) — `URLS` (`links.rs:21`) and
  `path_tokens` (`paths.rs:143`) don't end at `！`, `？`, `：` or `；`, so a web address with one after it opens wrongly
  and a path is not clickable (R-N67K8).

- [`marking-sessions-needs-a-mouse.md`](marking-sessions-needs-a-mouse.md) — A keyboard user cannot mark sessions, so
  every bulk action (Stop, Delete, Restart, Replace, moving to a group, muting) is out of reach, including restarting
  all interrupted sessions after a reboot.

- [`no-key-leaves-a-focused-terminal.md`](no-key-leaves-a-focused-terminal.md) — Once a session's terminal has focus, a
  keyboard user has no key that reaches the sidebar, the filters, the session's buttons, the hints above the terminal,
  Hosts or Settings. They need a mouse.

- [`no-shortcut-reaches-approval-cards.md`](no-shortcut-reaches-approval-cards.md) — When an agent asks for approval
  while the user is typing in a terminal or a dialog, no key moves to the card. Without a mouse it cannot be answered
  there, and it is refused after nine minutes.

- [`quick-switcher-highlight-silent.md`](quick-switcher-highlight-silent.md) — A screen reader user moving through the
  quick switcher with the arrow keys is not told which session Enter will open, and two sessions with the same title
  sound alike because the rows give no host or folder.

- [`folded-agent-work-mouse-only.md`](folded-agent-work-mouse-only.md) — Everything a directly shown agent does is
  folded by default, and only a mouse unfolds it. A keyboard user sees that a command failed but cannot read its output
  or the error.

- [`approval-card-warnings-still-silent.md`](approval-card-warnings-still-silent.md) — On an agent's approval card a
  screen reader still misses the fixed warnings, the count of waiting requests and the names of long fields, and in an
  agent's Add host request who asks and what Add approves.

- [`keyed-refusal-repeats-after-cause-fixed.md`](keyed-refusal-repeats-after-cause-fixed.md) — After an agent's create
  with a retry key is refused, for example for a missing folder, fixing the cause and running it again repeats the old,
  now false error for 24 hours, without saying it is a stored answer.

- [`agent-clone-shares-managed-checkout.md`](agent-clone-shares-managed-checkout.md) — Clone in the app gives a
  managed-checkout session its own new checkout, but an agent's clone starts a second agent in the same folder under the
  same title, and neither card nor manual says so.

- [`codex-endpoint-change-breaks-restart.md`](codex-endpoint-change-breaks-restart.md) — After a Codex API endpoint is
  added to or removed from a host, Restart stops running Codex sessions and Codex then refuses to resume conversations
  started before the change.

- [`pi-first-turn-interruption-loses-restart.md`](pi-first-turn-interruption-loses-restart.md) — If the host reboots or
  the agent dies during a long first turn of Pi or OMP, Restart is unavailable and says the conversation was never
  captured, although it is saved.

- [`declared-grok-command-never-restarts.md`](declared-grok-command-never-restarts.md) — A command such as grok
  {farhelm_args} declared as Grok Build runs well but can never be restarted, because it lacks --no-leader, which the
  guide says Farhelm always supplies.

- [`missing-agent-shows-raw-exec-error.md`](missing-agent-shows-raw-exec-error.md) — Starting an agent that is not
  installed on the host shows `exec_failed argv0=claude errno=2: No such file or directory (os error 2)`
  (`supervisor/src/launch.rs:1685`), which never says the agent is missing and reads like a problem with the project
  folder.

- [`missing-codex-blamed-on-config-folder.md`](missing-codex-blamed-on-config-folder.md) — Starting Codex on a host
  without it says Farhelm could not ask Codex where its configuration folder is and to check
  `app-server --listen stdio://` pass-through (`supervisor/src/launch.rs:2035`), never that Codex was not found.

- [`codex-saved-choices-lost-with-profile.md`](codex-saved-choices-lost-with-profile.md) — Codex saves the user's own
  choices, such as "Trust and continue" and the default model, into Farhelm's temporary per-session profile, which
  Restart and Delete remove (`supervisor/src/launch.rs:2174`), so Codex asks about the same folder in every new session.

- [`startup-shell-switch-blocks-app.md`](startup-shell-switch-blocks-app.md) — If `.zshrc` ends in `exec fish` or starts
  tmux, the Mac app refuses to open, so remote hosts are out of reach too, and tells the user to check that startup
  files set PATH and finish without errors (`login_path.rs:61`), which they do.

- [`startup-shell-switch-hides-agent.md`](startup-shell-switch-hides-agent.md) — On a host whose `.bashrc` or `.zshrc`
  starts tmux or runs `exec zsh`, every launch opens that shell instead of the agent, the session shows as live, and
  Farhelm explains it only after the shell ends (`launch_artifacts.rs:196`).

- [`shell-tab-typing-clears-blocked-mark.md`](shell-tab-typing-clears-blocked-mark.md) — While the user types in a
  session's shell tab, the next key clears its agent's blocked mark and withdraws its phone alert; the agent's own
  terminal is hidden and nothing on the tab strip says that it needs help.

- [`codex-title-setting-hides-work.md`](codex-title-setting-hides-work.md) — A Codex user who removed the spinner from
  Codex's terminal title, or put it later, sees the session as Idle while it writes a reply; the finished sound can come
  early and Restart stops the agent without asking.

- [`claude-checklist-hides-working-spinner.md`](claude-checklist-hides-working-spinner.md) — When Claude shows a
  checklist of about five items under its spinner, the spinner falls outside the rows Farhelm looks at, so a busy
  session reads Idle, the finished sound can play and Restart does not ask.

- [`codex-numbered-menus-read-idle.md`](codex-numbered-menus-read-idle.md) — When Codex asks 'Implement this plan?',
  whether to leave a retiring model, or whether to switch near a rate limit, the session reads Idle, so no waiting mark,
  sound or phone alert says that Codex is stuck.

- [`sign-in-screen-reads-idle.md`](sign-in-screen-reads-idle.md) — When Codex, and probably Claude, opens on its sign-in
  screen on a host where the user is not signed in, the session reads Idle, so someone who sent a first message and
  looked away is not told that the agent needs them.

- [`open-transcript-view-freezes-running.md`](open-transcript-view-freezes-running.md) — If the user opens Claude's
  detailed transcript (Ctrl+O) during a turn and switches away, the session goes on reading Running after Claude
  finishes, with no unread mark or finished sound, until someone closes the view.

- [`checkout-sign-in-prompt-reads-idle.md`](checkout-sign-in-prompt-reads-idle.md) — While a new checkout's clone waits
  for a Git user name, password or passphrase, or for another clone, the session reads Idle like a finished agent, and
  no waiting mark, sound or alert says that the user is needed.

- [`mac-window-forgets-second-display.md`](mac-window-forgets-second-display.md) — A Mac user who keeps Farhelm on a
  second monitor finds it on the primary display after every relaunch or update restart, often also shrunk to the
  default size.

- [`shown-shortcuts-wrong-non-us-keyboards.md`](shown-shortcuts-wrong-non-us-keyboards.md) — On a German or similar
  keyboard, shortcuts work by US key position but are shown as US characters: on a Mac the shown larger-text keys switch
  terminal tab, and the Keyboard shortcuts key as shown does nothing.

- [`sidebar-drag-steals-typing.md`](sidebar-drag-steals-typing.md) — After dragging or clicking the sidebar's edge, what
  the user types to the agent goes nowhere, and Left and Right resize the sidebar until they click back into the
  terminal.

- [`agent-request-expires-without-trace.md`](agent-request-expires-without-trace.md) — An agent's approval card
  disappears after nine minutes, or when the asking host disconnects. The card never says there is a limit, and nothing
  in the window later tells a returning user that an agent asked and was refused.

- [`approval-permission-chip-explains-nothing.md`](approval-permission-chip-explains-nothing.md) — A launch card
  explains a YOLO chip only as 'Subject to the host's YOLO setting', and Smart approve as 'Smart approve permission
  mode'. A user deciding on Allow is not told whether the new agent will act without asking.

- [`template-edit-card-hides-changes.md`](template-edit-card-hides-changes.md) — When an agent asks to change a launch
  template, the card lists the whole new template without marking what differs or what was removed. The user can't see
  that, say, permissions became YOLO, and Allow overwrites the old version.

- [`remote-sign-in-link-dead-ends.md`](remote-sign-in-link-dead-ends.md) — A remote tool's sign-in link opens in the
  user's browser, but the sign-in then returns to localhost on the remote host, which the browser can't reach. The card
  gives no hint, so the user signs in and lands on an error page.

- [`approved-agent-action-fails-silently.md`](approved-agent-action-fails-silently.md) — After Allow, the card
  disappears the same way whether the action worked or failed. If the session can't be started, the link can't be opened
  or the change is refused, only the agent's command is told, and it may be gone already.

- [`approval-card-cannot-be-folded.md`](approval-card-cannot-be-folded.md) — An agent's approval card covers up to three
  quarters of the open session, or the dialog the user is typing in, and can't be folded or moved. To read why the agent
  asks, or to finish their own work, the user must answer first.

- [`agent-stop-card-omits-running-work.md`](agent-stop-card-omits-running-work.md) — An agent's Stop card names the
  session but not whether its agent is working or how many terminal tabs are open. The user can allow it believing the
  session is idle and end a task, a build or a server they didn't know was running.

- [`running-turn-shows-no-stop-control.md`](running-turn-shows-no-stop-control.md) — While an Antigravity (Farhelm)
  agent works there is no button to stop the turn and normally no hint that Escape does it, Escape does nothing once
  text is typed, and the only visible Stop ends the whole session.

- [`clear-leaves-no-way-back.md`](clear-leaves-no-way-back.md) — /clear replaces a chat with an empty pane, without
  saying that a new conversation began or giving the old one's ID, which Restart with… would need to reopen it, so a
  slip or a change of mind looks like lost work.

- [`interrupting-chat-agent-shows-no-response.md`](interrupting-chat-agent-shows-no-response.md) — After Escape or
  Ctrl+C the pane keeps saying Working until the agent itself reports the stop, further presses do nothing, new prompts
  wait without a reason, and a press made while disconnected is dropped without a word.

- [`unreachable-host-blocks-reading-chat.md`](unreachable-host-blocks-reading-chat.md) — When the host becomes
  unreachable, a chat already on screen can no longer be scrolled, selected or copied, and the half-written prompt
  disappears from view with no word that it is kept.

- [`chat-sign-in-failure-lacks-remedy.md`](chat-sign-in-failure-lacks-remedy.md) — Starting Antigravity (Farhelm) on a
  host where the agent is not signed in or not installed ends in a failed session with the agent's raw error; nothing
  says to sign in or install it there, or that Replace is then the way on.

- [`agent-error-details-dropped.md`](agent-error-details-dropped.md) — When a chat agent answers with a general error
  such as 'Internal error' and puts the cause in the error's details, Farhelm shows only the general part, so a failed
  turn, start or Restart leaves nothing to act on.

- [`failed-restart-advises-abandoning-conversation.md`](failed-restart-advises-abandoning-conversation.md) — When a chat
  agent can't resume its conversation because of a passing failure or a mistyped ID, the error names only Replace, which
  starts over, and never says that pressing Restart again can still continue the old conversation.

- [`resumed-conversation-opens-blank.md`](resumed-conversation-opens-blank.md) — After a host reboot, or when a session
  is started on an existing conversation ID, the agent continues the old conversation but the chat is completely blank
  and says nothing, so it looks lost.

- [`restart-other-conversation-keeps-old-transcript.md`](restart-other-conversation-keeps-old-transcript.md) — Restart
  with another conversation's ID keeps the old conversation on screen and adds 'Restarted: the conversation continues
  below', though the agent is now in the other one, which is not shown.

- [`clear-row-hides-new-conversation.md`](clear-row-hides-new-conversation.md) — The slash menu cuts `/clear`'s
  description after its first words, so with nothing queued it reads as a harmless discard of queued prompts and hides
  that the conversation is replaced.

- [`restored-prompt-caret-at-start.md`](restored-prompt-caret-at-start.md) — After a switch back to a half-written
  prompt, an Up recall or a take-back, the caret sits before the first letter, so what you type next lands in front of
  the text.

- [`up-in-wrapped-prompt-swaps-draft.md`](up-in-wrapped-prompt-swaps-draft.md) — In a prompt that wraps over several
  rows without line breaks, Up swaps the whole draft for an earlier prompt when the user only meant to move the caret up
  a row.

- [`discarded-draft-always-first-under-up.md`](discarded-draft-always-first-under-up.md) — After one draft is cleared
  with Ctrl+C, Up always recalls that draft first, however many prompts were sent since, so Up then Enter sends an
  instruction the user had decided against.

- [`clear-empties-prompt-history.md`](clear-empties-prompt-history.md) — Starting over with `/clear` drops every earlier
  prompt from Up, so a user who wants to improve and resend the last request must write it again.

- [`up-swaps-prompt-attachments.md`](up-swaps-prompt-attachments.md) — A prompt recalled with Up silently lacks the
  files or voice recording it was sent with, and goes out with any files attached to the draft being written.

- [`undelivered-prompt-unseen-from-list.md`](undelivered-prompt-unseen-from-list.md) — If a sent prompt is cut off or
  refused after you move to another session, the session list just shows that session as idle, so you take the work for
  done until you open it.

- [`form-enter-ignores-highlighted-option.md`](form-enter-ignores-highlighted-option.md) — In an agent's question form,
  moving to an option with the arrows and pressing Enter skips the question, or sends the option marked earlier for
  good, although a permission request in the same place takes the highlighted one.

- [`form-back-click-lands-on-decline.md`](form-back-click-lands-on-decline.md) — In an agent's multi-question form the
  first question has no Back button, so Decline moves into its place. One Back click too many declines the whole form at
  once and discards every answer.

- [`reply-to-permission-waits-unexplained.md`](reply-to-permission-waits-unexplained.md) — A user who answers an agent's
  permission request in words sees the message marked only `queued` while the agent goes on waiting, and nothing says
  that it won't be read until an answer is chosen.

- [`transcript-selects-whole-lines-only.md`](transcript-selects-whole-lines-only.md) — In a directly integrated agent's
  conversation a drag always selects and copies whole lines, so one command, address, path or table cell inside a
  paragraph cannot be copied by itself.

- [`copied-reply-carries-its-age.md`](copied-reply-carries-its-age.md) — Copying the first line of an agent's reply adds
  the reply's age, so a one-line command pastes into a shell as `npm install foo 3m`, with an extra argument the user
  did not select.

- [`transcript-drag-does-not-scroll.md`](transcript-drag-does-not-scroll.md) — Dragging a selection past the edge of an
  agent's conversation does not scroll it, and there is no copy control for a reply, so a long answer copies only the
  part that was on screen.

- [`copied-code-loses-tabs.md`](copied-code-loses-tabs.md) — Copying a Makefile rule, tab-separated data or a patch from
  an agent's reply gives spaces where the agent wrote tabs, so the pasted text fails and nothing says it was changed.

- [`transcript-has-no-scrollbar.md`](transcript-has-no-scrollbar.md) — An agent's conversation in the Farhelm interface
  has no scrollbar, so in a long one the user can't see where they are, drag to an earlier part, or get back to the end
  with a click when nothing new arrived.

- [`reply-markdown-cannot-be-copied.md`](reply-markdown-cannot-be-copied.md) — Copying an agent's reply gives the drawn
  text without its Markdown, so a pull request description or README pasted elsewhere has lost its headings, code
  fences, tables and links, and nothing offers the original.

- [`distant-edits-drawn-as-rewrite.md`](distant-edits-drawn-as-rewrite.md) — An edit that changes two far-apart lines of
  a file is drawn, counted and put up for approval as if every line between them were removed and re-added, so a 2-line
  change reads `+400 -400`.

- [`whitespace-edit-looks-unchanged.md`](whitespace-edit-looks-unchanged.md) — An edit that changes only tabs, line
  endings or the final newline is put up for approval as identical red and green lines, with nothing saying what
  differs.

- [`long-output-loses-its-end.md`](long-output-loses-its-end.md) — When a command the agent ran prints more than about
  32 KB, the conversation keeps only the start, so the end, where a build or test run says what failed, can't be read
  anywhere.

- [`reattach-shows-less-history.md`](reattach-shows-less-history.md) — In a long direct-agent session, switching to
  another session and back, or reconnecting, can cut off up to half of the conversation the user could read before,
  although the host still has it.

- [`edits-shown-without-line-numbers.md`](edits-shown-without-line-numbers.md) — An edit is shown, and put up for
  approval, as bare changed lines with no line number or surrounding line, so the user can't see which part of the file
  it changes.

- [`folded-work-hides-file-edits.md`](folded-work-hides-file-edits.md) — The one line that stands for an agent's
  finished work says only `Worked for 48s`, and counts edits and deletions as `tool calls` before that, so the user
  can't see that files were changed.

- [`multi-line-command-cut-without-sign.md`](multi-line-command-cut-without-sign.md) — A command of several lines shows
  only its first line when folded and in the line that records its approval, with no sign that there was more.

- [`session-switch-loses-reading-place.md`](session-switch-loses-reading-place.md) — Switching to another session and
  back puts an agent's conversation at its newest line again, with every work row and output the user had opened closed
  and nothing marking what arrived meanwhile.

- [`replace-after-failed-clone-skips-cloning.md`](replace-after-failed-clone-skips-cloning.md) — When a managed
  checkout's clone fails or is stopped, the app says Replace starts the session over, but Replace starts the agent in
  the empty or partial folder without cloning (`sessions.rs:5190`); Clone, which works, is never named.

- [`failed-checkout-error-hides-cause.md`](failed-checkout-error-hides-cause.md) — A clone that fails for a wrong name,
  missing access or no network shows 'repository cache <path>: cache fetch exited with status 128' (`launch.rs:3264`),
  naming neither the repository nor the cause, nor saying Git's reason is in the terminal.

- [`absolute-checkout-folder-breaks-other-hosts.md`](absolute-checkout-folder-breaks-other-hosts.md) — A default
  checkout folder such as `/Users/me/src` is used on every host and in every new sandbox, where launches fail late with
  'could not create the checkout folder on this host: Permission denied' (`core.rs:10512`), naming no folder or setting.

- [`confirmed-delete-all-fails-unseen.md`](confirmed-delete-all-fails-unseen.md) — Trash closes as soon as Delete all is
  confirmed, and if a host then refuses or does not answer, only the Trash button's hover help says so
  (`trash/listing.rs:622`), so the user believes the space was freed.

- [`stuck-trash-names-no-real-location.md`](stuck-trash-names-no-real-location.md) — A failed trash removal says to
  check permissions (`trash_remover.rs:243`) but not of which file, and the folder was renamed to a hidden `.rm:` name
  that Trash and the bell do not show, so the user cannot fix it.

- [`trash-promises-safety-for-sandbox-checkouts.md`](trash-promises-safety-for-sandbox-checkouts.md) — The Trash dialog
  (`trash/dialog.rs:609`) and the empty Trash button say that managed checkouts move there when their last session is
  deleted, with no exception for sandboxes and containers, where they are erased.

- [`case-twin-branches-fail-mac-checkout.md`](case-twin-branches-fail-mac-checkout.md) — Farhelm first fetches every
  branch into a bare cache (`launch.rs:3273`), which likely fails on a Mac's case-insensitive disk when two names differ
  only in case, so every launch of that repository fails though `git clone` works.

- [`import-drops-token-choices-and-alerts.md`](import-drops-token-choices-and-alerts.md) — A default export arrives with
  phone alerts off and with no token selected on any host or recipe, and the app never says so. Adding the tokens again
  under the same names doesn't reconnect them, so agents fail and alerts stay silent later.

- [`export-silently-drops-sandboxes.md`](export-silently-drops-sandboxes.md) — Export & import never says that sandboxes
  and containers stay behind. A user can retire the old computer, the only one that manages them, while they still hold
  agents' work and may still bill; the new one offers only Delete.

- [`mistyped-container-user-gives-no-reason.md`](mistyped-container-user-gives-no-reason.md) — If a container recipe
  names a login user that its image lacks, the build fails with 'container setup failed (exit status 2): no error
  output', which does not mention the user.

- [`rebuild-reuses-old-base-image.md`](rebuild-reuses-old-base-image.md) — Rebuild on a container recipe keeps using the
  base image already on the host, so a tag such as ':latest' stays at the old version however often the user rebuilds.

- [`interrupted-container-work-blocks-retries.md`](interrupted-container-work-blocks-retries.md) — If Farhelm quits
  during a container image build or launch, launching, rebuilding and deleting are refused for up to 15 minutes with an
  internal sentence that never says to wait.

- [`one-check-blocks-existing-containers.md`](one-check-blocks-existing-containers.md) — If a container host stops
  meeting a requirement for new containers, Farhelm can no longer connect to, suspend, resume or delete the containers
  already there, though they still run.

- [`no-per-host-recipe-image-cleanup.md`](no-per-host-recipe-image-cleanup.md) — Removing a container host asks the user
  to clean up recipes 'on this host', but no such action exists; the only way is to delete the recipe itself, and first
  its containers on every host.

- [`container-image-env-not-applied.md`](container-image-env-not-applied.md) — Sessions in a container do not get the
  PATH and other variables that the image sets, so tools that work with 'podman run' are not found by the agent, and
  nothing says so.

- [`leftover-container-delete-names-no-host.md`](leftover-container-delete-names-no-host.md) — Settings, Containers
  lists leftover containers by generated name only, so the user confirms a permanent Delete without knowing which host
  the container is on, what it was for, its age or its state.

- [`host-errors-show-line-break-codes.md`](host-errors-show-line-break-codes.md) — When a recipe build or a
  leftover-container request fails with several lines of output, Settings joins them into one block with the literal
  text '<U+000A>' between the lines.

- [`replaced-token-needs-restart-unsaid.md`](replaced-token-needs-restart-unsaid.md) — After replacing an expired token,
  running agents and open tabs keep failing with the old one; the app reports success and never says to restart.

- [`missing-token-forces-abandoning-host-form.md`](missing-token-forces-abandoning-host-form.md) — Host settings and Add
  host's recipe form list only saved tokens and offer no way to add one from there, so the first token means closing the
  dialog and starting its form over.

- [`old-gh-marks-hosts-undelivered.md`](old-gh-marks-hosts-undelivered.md) — Every sandbox or container from an Ubuntu
  22.04 or Debian 12 recipe with a GitHub token stays marked 'Credentials not delivered', though the token arrived and
  works; nothing clears it.

- [`ssh-key-users-asked-for-password.md`](ssh-key-users-asked-for-password.md) — Managed checkouts always clone over
  HTTPS, so people who use GitHub with SSH keys get a password prompt or a failed clone for private repositories, with
  no reason or remedy named.

- [`right-option-typing-loses-character.md`](right-option-typing-loses-character.md) — On a Mac, characters typed with
  Right Option (@, [ or accented letters on many keyboards) are swallowed in an agent prompt because the default
  dictation key takes the first key of each press.

- [`dictation-needs-listening-model-unsaid.md`](dictation-needs-listening-model-unsaid.md) — Dictation sends a sound
  file, not text; the app offers it for every agent and never says that a model without audio input cannot use it, so
  the spoken prompt is wasted.

- [`no-recipes-launcher-dead-end.md`](no-recipes-launcher-dead-end.md) — A first-time user picks New container or New
  sandbox, the Recipe list does not open, Launch says "Choose a recipe before launching", and nothing says that recipes
  are made in Settings.

- [`new-container-help-implies-host-files.md`](new-container-help-implies-host-files.md) — New container's help promises
  "your checkout and files inside it" and Folder's help says "an existing folder on this host", but the container sees
  none of the host's files and the agent starts in an empty home.

- [`quit-drops-environment-launch-silently.md`](quit-drops-environment-launch-silently.md) — If Farhelm quits while a
  new sandbox or container is being set up, the launch and its draft are gone and nothing says so. Hosts keeps an
  unreachable leftover whose text does not say to delete it.

- [`environments-offer-agents-not-installed.md`](environments-offer-agents-not-installed.md) — A Managed Ubuntu recipe
  contains only Claude Code and Codex, but the launcher offers every agent for it without a warning. The session fails
  only after the sandbox or container has been made.

- [`session-switch-cancels-running-upload.md`](session-switch-cancels-running-upload.md) — Opening another session while
  a file uploads cancels it and every file queued behind it, with no warning first; the notice afterwards does not say
  that nothing was inserted or that the file must be attached again.

- [`upload-has-no-progress-or-cancel.md`](upload-has-no-progress-or-cancel.md) — A slow attachment shows only "Attaching
  name…": no progress and no Cancel, and every later paste in that terminal, even a small screenshot, waits behind it,
  so one wrong drop blocks attaching.

- [`prompt-sent-before-upload-finishes.md`](prompt-sent-before-upload-finishes.md) — Pressing Enter while a file is
  still uploading sends the prompt without it and says nothing; the agent answers without the file, which then turns up
  in the next prompt.

- [`opening-local-file-opens-copy.md`](opening-local-file-opens-copy.md) — In a session on the user's own computer,
  Cmd-clicking a file opens a copy in Downloads, so edits made there never reach the project or the agent, and each
  click adds another numbered copy.

- [`stopped-host-advice-omits-update.md`](stopped-host-advice-omits-update.md) — After every reboot of a remote Mac, or
  when Farhelm is stopped or missing on a host, the app says it is retrying and suggests a command to run by hand,
  although choosing Update in the host's menu is the fix.

- [`slow-host-holds-healthy-host-actions.md`](slow-host-holds-healthy-host-actions.md) — While a launch, restart,
  rename, new tab or folder check waits for a host that stopped answering, approval answers, sign-in answers and actions
  on healthy hosts wait behind it, up to 20 seconds each, with no reason shown.

- [`shell-configured-ssh-agent-ignored.md`](shell-configured-ssh-agent-ignored.md) — If the user selects an SSH key
  agent such as 1Password or gpg-agent in a shell startup file, Farhelm opened from the Dock does not see it: hosts that
  work with ssh in Terminal refuse Farhelm, and nothing says why.

- [`retry-on-unreachable-host-shows-nothing.md`](retry-on-unreachable-host-shows-nothing.md) — Choosing Retry on an
  unreachable host changes nothing on screen while the attempt runs, for 20 seconds or more, or when it fails; pressing
  it again silently cancels the attempt that was running.

- [`offline-host-blamed-on-sign-in.md`](offline-host-blamed-on-sign-in.md) — When a remote machine is off, its name is
  wrong or the network is down, Farhelm's explanation starts with "SSH sign-in failed", which sends the user to check
  passwords and keys instead of the machine or the network.

- [`unreachable-host-reads-connecting-for-minutes.md`](unreachable-host-reads-connecting-for-minutes.md) — After Farhelm
  starts or a host drops, a machine that does not answer keeps the neutral "Connecting" for about three minutes and 20
  seconds, although each try has already failed; only then does it appear in the attention list.

- [`tailscale-switch-breaks-plain-ssh-host.md`](tailscale-switch-breaks-plain-ssh-host.md) — Ticking "Tailscale host"
  for a tailnet machine that runs ordinary SSH always fails with "Tailscale does not advertise SSH host keys for that
  node" and no way out; turning it on for a working host disconnects it.

- [`phone-approved-logins-expire-and-repeat.md`](phone-approved-logins-expire-and-repeat.md) — If a login needs a tap on
  a phone or in a password manager without an SSH question, Farhelm gives up after 20 seconds (15 in setup) and starts a
  new login about every minute, so prompts keep coming even while the user is away.

- [`login-instructions-hidden-while-waiting.md`](login-instructions-hidden-while-waiting.md) — Some servers print a web
  address or a code to finish the login and then wait or ask "Press Enter when done"; Farhelm shows only the question,
  or nothing, so the user cannot complete the login from the app.

- [`jump-host-errors-discarded.md`](jump-host-errors-discarded.md) — For a host reached through a jump host or a proxy
  command, any failure on the way reads only as a closed connection to "UNKNOWN port 65535"; the real reason, such as an
  expired cloud login, is discarded, though ssh in a terminal can show it.

- [`failed-required-update-looks-untried.md`](failed-required-update-looks-untried.md) — When an update fails on a host
  whose sessions are unreachable until it is updated, the attention list still says only 'Update required', so the user
  does not learn that the update was tried and failed.

- [`refused-automatic-update-only-logged.md`](refused-automatic-update-only-logged.md) — With automatic host updates on,
  a host that Farhelm decided it cannot update keeps saying 'Update available' or 'Update required'; the refusal and its
  reason go only to the log, and it is not retried on that connection.

- [`new-sandbox-key-offered-billed-setup.md`](new-sandbox-key-offered-billed-setup.md) — When adding a first Tensorlake
  sandbox, Farhelm creates an SSH key and at once offers billed setup, which then fails because the key was never
  registered; the only hint is a fixed note that everyone sees.

- [`running-host-setup-cannot-be-cancelled.md`](running-host-setup-cannot-be-cancelled.md) — Once a host's setup or
  update runs there is no way to stop it; on a slow link or with the wrong machine the user can only wait, and the host
  cannot be removed or changed meanwhile.

- [`failed-setup-text-doubled-and-coded.md`](failed-setup-text-doubled-and-coded.md) — When a host's setup or update
  fails, the user reads the same long message twice, with an internal step code and 'rerun provisioning to continue',
  which matches no control; a failed first check is blamed on step 1, which never ran.

- [`add-known-machine-refused-by-number.md`](add-known-machine-refused-by-number.md) — Adding a machine that is already
  in the list under another address answers 'host 3 already holds discovered identity "..."', which neither says that it
  is the same machine nor names the host the user knows.

- [`first-setup-shows-connection-error.md`](first-setup-shows-connection-error.md) — While a new SSH host is being set
  up normally, its row shows connection errors such as 'Farhelm could not be found at ...' above the steps, because
  Farhelm already tries to connect before it has installed anything.

- [`slow-host-check-never-completes.md`](slow-host-check-never-completes.md) — If checking a host takes over 20 seconds,
  Add, Update, Re-run and Uninstall end with 'try again'; the finished check is thrown away and the next try starts from
  zero, so on a slow host they can never succeed.

- [`silent-machine-called-sign-in-timeout.md`](silent-machine-called-sign-in-timeout.md) — Adding, updating or
  uninstalling a machine that is off, behind a dropped VPN or at a wrong address fails with 'SSH sign-in timed out',
  which sends the user to passwords and keys although nothing ever answered.

- [`yolo-switch-help-omits-agents.md`](yolo-switch-help-omits-agents.md) — "Start YOLO sessions without asking" never
  mentions agents: turning it on also lets agents start YOLO sessions and command launches there, which the user is not
  told.

- [`uninstall-stops-work-then-refuses-anyway.md`](uninstall-stops-work-then-refuses-anyway.md) — On a host whose Farhelm
  it can never remove, Uninstall first tells the user to stop all sessions and refuses for the real reason only after
  they have.

- [`attention-details-opens-folded-row.md`](attention-details-opens-folded-row.md) — Pressing Details for a changed
  identity, a duplicate, undelivered credentials or failed tunnels opens Hosts on a folded row with neither the reason
  nor the remedy.

- [`hosts-rows-never-name-their-sessions.md`](hosts-rows-never-name-their-sessions.md) — With several sandboxes from one
  recipe, the rows in Hosts differ only by four random characters, and neither the row nor the Delete question names the
  sessions inside.

- [`uninstall-check-invisible-outside-hosts.md`](uninstall-check-invisible-outside-hosts.md) — After Uninstall or Re-run
  is chosen from a host's sidebar icon, nothing shows for up to 20 seconds, and any click or key meanwhile silently
  drops the question.

- [`failed-update-points-to-missing-log.md`](failed-update-points-to-missing-log.md) — When the installer refuses or
  fails inside an app update, the hover says only 'the installer exited with exit status: 1 (see the app log for
  details)'. The installer's own reason and remedy are discarded, and the installed app keeps no log.

- [`reinstall-command-only-in-hover.md`](reinstall-command-only-in-hover.md) — When the app can no longer update itself,
  the steps and the terminal command are shown only while hovering the version. They can't be selected or copied, and
  one variant says to quit Farhelm first, which removes them.

- [`startup-alert-names-no-way-out.md`](startup-alert-names-no-way-out.md) — A failed start shows 'farhelm-desktop
  cannot start' with text such as 'embedded helm did not become ready within 30 seconds' and no next step. Such a
  version can't update itself either, and the alert never mentions the installer.

- [`withdrawn-update-warning-omits-steps.md`](withdrawn-update-warning-omits-steps.md) — If an installed update is
  withdrawn before the restart, Farhelm says 'Reinstall manually before restarting' with no command, version or link.
  The ordinary install command may put the withdrawn version back, and a plain quit may open it.

- [`uninstall-leaves-agents-without-owner.md`](uninstall-leaves-agents-without-owner.md) — Someone who quits Farhelm
  with sessions running and uninstalls leaves the agents working unseen. The warning is one dense paragraph that doesn't
  say how to stop them, and 'Farhelm uninstalled' doesn't mention them.

- [`installer-accepts-sudo-silently.md`](installer-accepts-sudo-silently.md) — The installer runs under sudo without a
  warning and says Farhelm is installed, but the files belong to root. Farhelm may not open, can't update or uninstall,
  and no later message mentions sudo or ownership as the cause.

- [`older-app-on-newer-data-unexplained.md`](older-app-on-newer-data-unexplained.md) — After going back to an earlier
  Farhelm, the app won't open. The alert speaks of database schema versions and never says that the data is intact or
  that installing the newer version fixes it. The attempt also stops the running background service.

- [`installer-silent-about-downgrade.md`](installer-silent-about-downgrade.md) — Installing an older Farhelm over a
  newer one ends with 'ready, quit and reopen to finish updating'. Nothing warns that the older app usually can't open
  data the newer one has already converted, so the user finds out when Farhelm no longer starts.

- [`moved-app-stops-updating-silently.md`](moved-app-stops-updating-silently.md) — Dragging Farhelm from the home
  Applications folder to the Mac's main one ends updates for good. The version readout, Settings and ? menu just lose
  their update controls, and running the installer again adds a second Farhelm.

- [`too-old-refusal-omits-stepping-release.md`](too-old-refusal-omits-stepping-release.md) — An installation from before
  0.39.0 is told to end its sessions, uninstall and accept that data may not carry over. The documented way that updates
  in place, installing 0.39.0 first, isn't mentioned in the installer or the app.

- [`one-failed-update-stops-all-updates.md`](one-failed-update-stops-all-updates.md) — If an automatic update fails
  after it starts, say on a nearly full disk, Farhelm stops updating for good. Later checks and Check for updates refuse
  until the user runs the installer in a terminal, although trying again would repair it.

- [`local-service-fault-hides-remote-hosts.md`](local-service-fault-hides-remote-hosts.md) — If the background service
  on the user's own computer can't connect at startup, Farhelm shows an alert and quits. The user can't reach agents on
  healthy remote hosts either, although the window could show that one machine as unavailable.

- [`shell-startup-failure-locks-user-out.md`](shell-startup-failure-locks-user-out.md) — If the user's shell startup
  files hang, exit early or need a terminal, Farhelm refuses to open. All sessions, remote ones included, are out of
  reach until the files are fixed. There is no way to open it anyway.

- [`new-button-grey-without-reason.md`](new-button-grey-without-reason.md) — While a launch or a host change runs, for
  minutes with a new sandbox or container, New and Welcome's Start a session are grey with their ordinary hover text and
  Cmd+N does nothing, although Clone and Replace with say what to wait for.

- [`environment-launch-blocks-all-launches.md`](environment-launch-blocks-all-launches.md) — Until a new container or
  sandbox is ready, which can take many minutes for a first image build, no other session can be started on any host, no
  host can be added, updated or removed, and the launch cannot be cancelled.

- [`launch-pill-covers-agent-prompt.md`](launch-pill-covers-agent-prompt.md) — While a new container or sandbox is
  prepared, its progress box lies over the bottom middle of the window, where agents draw their input line, for the
  whole wait, and it cannot be closed, moved or shrunk.

- [`checkout-wait-leaves-terminal-blank.md`](checkout-wait-leaves-terminal-blank.md) — When another checkout of the same
  repository is being prepared on a host, a new session waits for it with an empty terminal and soon reads Idle, with
  nothing saying that it waits, for minutes or without limit if the other one is at a password prompt.

- [`model-filter-enter-stores-fragment.md`](model-filter-enter-stores-fragment.md) — Typing part of a model's name in
  the launcher narrows the list to it, but Enter stores the fragment as a custom model ID without a word, and Down then
  Enter picks Harness default instead of the match.

- [`agent-switch-erases-typed-options.md`](agent-switch-erases-typed-options.md) — Clicking another agent, or choosing
  one after filling in More options, silently erases a typed wrapper prefix, conversation ID and Custom flags; clicking
  Guarded and back also empties the flags.

- [`model-choice-forces-openrouter-unsaid.md`](model-choice-forces-openrouter-unsaid.md) — Picking any model for Pi, OMP
  or Goose makes Farhelm start it against OpenRouter, whatever provider the user has set up, and the launcher never
  mentions it.

- [`escape-discards-long-typed-prompt.md`](escape-discards-long-typed-prompt.md) — Escape in New's Initial prompt box,
  or Cancel, closes the launcher and discards a long typed message with no question and no way back, although the
  template editor asks before discarding less (`launcher/view.rs:236`).

- [`restart-with-reverts-switched-model.md`](restart-with-reverts-switched-model.md) — In a direct agent's session,
  Restart with shows the launch model and effort instead of those chosen with /model or /effort, and restarting to
  change anything else puts the old ones back without a word (`launcher/draft.rs:607`).

- [`save-as-template-refusal-below-fold.md`](save-as-template-refusal-below-fold.md) — In the default window, Enter on a
  taken or spaced name in Save as template shows its refusal under the whole checklist, below the visible part, so the
  save seems to do nothing (`templates/save_panel.rs:457`).

- [`restart-with-ignores-edited-start-command.md`](restart-with-ignores-edited-start-command.md) — On a Command session,
  editing Agent command in Restart with is marked Changed and restarts the agent, but only the Resume command runs, so
  the edit has no effect and nothing says so (`launcher/view.rs:2370`).

- [`browse-result-hidden-below-form.md`](browse-result-hidden-below-form.md) — Pressing Browse beside Folder shows
  nothing while the host is asked, and the folder list or error then appears at the very end of the form, below all
  agent options and without scrolling, so the button looks broken.

- [`browse-closes-at-every-folder.md`](browse-closes-at-every-folder.md) — Every row in the Browse list, including
  Parent, picks that folder and closes the list, so reaching a folder four levels down means pressing Browse, scrolling
  and choosing again at each level.

- [`typed-repository-not-selected.md`](typed-repository-not-selected.md) — A user who types `acme/bar` in Repository and
  presses Tab sees the field filled in, yet Launch answers "Select a GitHub repository before launching" until they go
  back and press Enter or click the same text in the list.

- [`unwritable-checkout-folder-previewed-as-ready.md`](unwritable-checkout-folder-previewed-as-ready.md) — With a
  checkout folder that the account cannot write to, the launcher shows a normal path, then Launch fails with "allocation
  outcome is uncertain: Permission denied" and leaves a dead session behind that keeps the checkout name taken.

- [`bare-host-name-names-session.md`](bare-host-name-names-session.md) — The command box says 'type an agent, host,
  folder...', but typing a host's name preselects 'Set session name'; Enter twice launches on the original host
  (`launcher/search.rs:670`, `launcher/view.rs:866`).

- [`recent-setup-enter-launches-says-pick.md`](recent-setup-enter-launches-says-pick.md) — The launcher's side list says
  Enter is 'to pick', but on a recent setup it launches at once; on a template, or with a click, it only fills the form
  (`launcher/view/search/start.rs:451`).

- [`slash-text-becomes-unusable-folder.md`](slash-text-becomes-unusable-folder.md) — Typing `feat/login` as a session
  name, or `acme/widgets`, and pressing Enter replaces the chosen folder with that text; the launch is then refused as
  'not absolute' (`launcher/search.rs:515`).

- [`launch-ignores-unconfirmed-search-text.md`](launch-ignores-unconfirmed-search-text.md) — Typing a name,
  `host:build-box` or `guarded` in the launcher and clicking Launch starts the session without it and says nothing; only
  a `gh:` query holds Launch (`launcher/view.rs:1418`).

- [`sidebar-filter-silences-waiting-bell.md`](sidebar-filter-silences-waiting-bell.md) — With the sidebar filtered to
  Running, Idle or one host, an agent that starts waiting for an answer rings no bell and is not in the list either;
  Settings promises the bell and names only the open session as an exception.

- [`no-phone-alert-for-approvals.md`](no-phone-alert-for-approvals.md) — A user who turned on phone alerts and stepped
  away is not alerted when an agent needs their approval in Farhelm; after nine minutes the request is refused and its
  card vanishes, while Settings says waiting alerts cover "questions and approvals".

- [`refused-settings-save-shows-no-reason.md`](refused-settings-save-shows-no-reason.md) — Turning on ntfy alerts
  without a topic and pressing Save looks like nothing happened: the refusal is drawn at the bottom of the long
  Notifications page and the page does not scroll to it. Other Settings pages do the same.

- [`failing-phone-alerts-never-reported.md`](failing-phone-alerts-never-reported.md) — When phone alerts start failing
  (expired token, server moved, network down), Farhelm only writes to its log: Settings still shows alerts on, and the
  user away from the desk takes the silence to mean no agent needs them.

- [`wait-begun-offline-never-alerts.md`](wait-begun-offline-never-alerts.md) — If an agent asks something while its
  host's connection is briefly down, the phone alert for that wait is never sent, not even after Farhelm reconnects and
  shows the session as waiting.

- [`stray-click-makes-enter-send-feedback.md`](stray-click-makes-enter-send-feedback.md) — Clicking blank space in Send
  feedback, or on a Mac its checkbox or Discord link, silently ends typing in the message, and the next Enter, meant as
  a new line, sends the half-written message for good.

- [`late-restart-launch-failure-only-logged.md`](late-restart-launch-failure-only-logged.md) — When a slow or
  disconnected host takes over 20 seconds, Farhelm says the session list will show the result of a Launch, Restart, Stop
  or Rename, but a later failure and its reason reach only a log file.

- [`slow-replace-opens-another-session.md`](slow-replace-opens-another-session.md) — When Replace of the open session
  takes over 20 seconds, the old session later vanishes and Farhelm opens another existing session instead of the
  replacement, so the user's typing can go to an unrelated agent.

- [`offline-host-refusal-names-number.md`](offline-host-refusal-names-number.md) — Restart, Replace, Rename or Delete of
  a session on an offline host fails with "host 3 is unreachable-reprobing, so this operation is refused and nothing was
  queued", an internal number and state the app shows nowhere else.

- [`replace-starts-command-before-stopping-old.md`](replace-starts-command-before-stopping-old.md) — Farhelm tells users
  to rerun a command session with Replace, but Replace starts the new copy before stopping the old one, so a dev server
  can find its port taken and exit or move to another port.

- [`sleeping-laptop-freezes-working-sandbox-agent.md`](sleeping-laptop-freezes-working-sandbox-agent.md) — Thirty
  minutes after the computer sleeps or Farhelm quits, Tensorlake freezes a session's sandbox even while its agent works;
  the creation question says only that 'the idle sandbox' is suspended (`environment_ui.rs:388`).

- [`sandbox-in-use-suspended-as-idle.md`](sandbox-in-use-suspended-as-idle.md) — Using a sandbox's web app through a
  tunnel, downloading from it or running a job in a shell tab does not count as use, so Farhelm suspends it after 30
  minutes and calls it idle; no warning comes first (`environment/auto_suspend.rs:26`).

- [`failed-idle-suspend-only-logged.md`](failed-idle-suspend-only-logged.md) — If Farhelm cannot suspend an idle
  sandbox, for example because the API key was cleared or expired, nothing on screen says so, and the sandbox goes on
  running and billing (`environment/auto_suspend.rs:195`).

- [`slow-bulk-suspend-looks-finished.md`](slow-bulk-suspend-looks-finished.md) — A bulk Suspend or Resume that takes
  longer than 20 seconds clears the marks and progress as if it had worked. If it then fails, no session says so, and
  the sandboxes go on costing money.

- [`queued-restarts-look-ignored.md`](queued-restarts-look-ignored.md) — After Restart/Replace on many sessions of one
  host, only the one being restarted shows progress. The others look untouched, their actions are greyed out, and a
  second press does nothing.

- [`mac-escape-after-marking-reaches-agent.md`](mac-escape-after-marking-reaches-agent.md) — On a Mac, a user who marks
  sessions with Cmd+click or Shift+drag and presses Escape to clear them sends Escape to the open session's terminal.
  The marks stay, and the agent there may stop its current turn.

- [`bulk-delete-question-buries-running-session.md`](bulk-delete-question-buries-running-session.md) — A bulk Delete
  that catches one running session among many ended ones asks only "Delete 25 sessions?". The running one may be below
  the visible rows, and Enter confirms and kills its agent.

- [`drag-handle-press-steals-typing.md`](drag-handle-press-steals-typing.md) — Clicking the left edge of a session row,
  or dropping a dragged row nowhere, opens nothing and leaves the keyboard on an invisible drag handle, so what the user
  types next goes nowhere until they click the terminal.

- [`logout-ended-sessions-give-no-cause.md`](logout-ended-sessions-give-no-cause.md) — On a Linux host that ends
  programs at logout, agents killed when the last login ended come back as "Exited" with a vague guess, so the user
  restarts them and loses them again.

- [`quick-answer-never-marked-unread.md`](quick-answer-never-marked-unread.md) — The user sends a quick prompt and
  switches away. If the agent finishes within a minute of the session's last recorded activity, the session turns to the
  grey "read" idle mark and stays so, and the finished answer is easy to miss.

- [`timed-out-action-line-never-settles.md`](timed-out-action-line-never-settles.md) — When a Stop, Restart or Rename
  takes over 20 seconds, a red line says it is still being carried out. The line stays after the action succeeds, and if
  it fails the reason goes only to the log, so an agent the user believes stopped can keep running.

- [`late-suspend-resume-failure-shown-nowhere.md`](late-suspend-resume-failure-shown-nowhere.md) — If suspending a
  sandbox takes over 20 seconds and then fails, "Suspending…" turns back into a running session with no message in the
  list, Hosts or the bell. The sandbox keeps running and billing while the user believes it is suspended. Resume is just
  as silent.

- [`slow-environment-session-delete-goes-quiet.md`](slow-environment-session-delete-goes-quiet.md) — After 20 seconds,
  the Delete of one session in a sandbox or container loses its progress mark and the session looks untouched. The user
  presses Delete again or goes back to work in a session that may then disappear.

- [`late-stop-suspend-failure-keeps-notice.md`](late-stop-suspend-failure-keeps-notice.md) — If Stop and suspend takes
  over 20 seconds and the suspension then fails, the session keeps saying it "may or may not still be running". The
  reason and the Suspend button a quick failure offers never appear, and the sandbox stays on.

- [`reconnecting-environment-delete-gives-wrong-advice.md`](reconnecting-environment-delete-gives-wrong-advice.md) —
  While a sandbox or container is only reconnecting, Delete on one session offers to destroy the whole environment and
  says to resume or update it first. Neither exists for a running sandbox; waiting a few seconds is what helps, and
  nothing says so.

- [`refused-template-save-reason-hidden.md`](refused-template-save-reason-hidden.md) — When the Templates dialog is tall
  enough to scroll, the reason a save was refused appears below the visible area, so Save looks as if it did nothing.

- [`effort-only-template-refused-without-agent.md`](effort-only-template-refused-without-agent.md) — A small template
  that sets only effort, permissions or a wrapper is refused on its own key and when typed before the agent's template,
  though its help promises it will open New applied or combine with others.

- [`second-template-key-ignored-during-launch.md`](second-template-key-ignored-during-launch.md) — Pressing two template
  shortcuts in a row starts one session: the second press is ignored without a word, and because of it the first session
  is not opened when it is ready.

- [`template-overwrites-typed-prompt.md`](template-overwrites-typed-prompt.md) — Applying a template that stores an
  initial prompt replaces the prompt already typed in New, without a word, and Undo in the box does nothing; a typed
  command is lost the same way.

- [`quick-launch-beside-sandbox-runs-locally.md`](quick-launch-beside-sandbox-runs-locally.md) — With a sandbox or
  container session open, a quick launch starts the agent on the user's own machine while New would offer a fresh
  sandbox, and nothing in the app says so beforehand.

- [`terminal-forgets-reading-place.md`](terminal-forgets-reading-place.md) — Someone scrolled far back in a terminal is
  thrown to the newest output, and loses the selection, when they enlarge the text, resize the window, reconnect, or
  click to another session and back.

- [`current-screen-hidden-until-history-loads.md`](current-screen-hidden-until-history-loads.md) — Opening or returning
  to a remote session with a long history shows only a "Connecting" line until all old output has downloaded, though the
  current screen arrived first. Keys typed meanwhile are dropped silently.

- [`dead-host-link-looks-live.md`](dead-host-link-looks-live.md) — When a laptop wakes or changes network, a remote
  session's terminal and host still look connected for up to about a minute. Typing shows nothing and can be lost, and
  nothing says the host is not answering.

- [`joined-emoji-shown-as-codes.md`](joined-emoji-shown-as-codes.md) — Session titles, labels and a direct agent's
  replies spell out the invisible joiners in everyday text: a woman technologist emoji shows as `👩<U+200D>💻`, and
  Persian words are cut by `<U+200C>`. Copying gives the codes too.

- [`terminal-hides-input-method-composition.md`](terminal-hides-input-method-composition.md) — Someone writing Chinese,
  Japanese or Korean into a terminal does not see the text they are composing, and the candidate window is given no
  cursor position (`terminal/attached.rs:4550`, `:4653`).

- [`mac-line-editing-keys-not-translated.md`](mac-line-editing-keys-not-translated.md) — In a Mac shell tab,
  Option+Left/Right likely do not move by word in zsh and may leave stray text, Cmd+Left/Right do nothing and
  Cmd+Backspace deletes one character; no setting changes it (`grid_input.rs:409`, `:377`).

- [`mac-cyrillic-shifted-punctuation-wrong.md`](mac-cyrillic-shifted-punctuation-wrong.md) — On a Mac with a Russian
  layout, Shift+7 in a terminal types & instead of a full stop, because a shifted ASCII character that differs from the
  key's name is ignored (`farhelm-input-mapping/src/keys.rs:163`).

- [`mac-caps-lock-ignored-in-terminal.md`](mac-caps-lock-ignored-in-terminal.md) — On a Mac with Caps Lock on, Latin
  letters typed in a terminal still arrive in lower case, because the key's text is rebuilt without Caps Lock and the
  terminal sends it directly (`gpui_platform_macos/src/events.rs:478`).

- [`ctrl-z-freezes-agent-without-shell.md`](ctrl-z-freezes-agent-without-shell.md) — Pressing Ctrl+Z in Claude Code
  likely suspends it and says to run `fg`, but a Farhelm agent has no shell above it, so the terminal stays frozen until
  Stop or Restart (`terminal-host/src/spawn.rs:556`).

- [`program-wrapped-address-opens-truncated.md`](program-wrapped-address-opens-truncated.md) — When an agent wraps a
  long printed web address itself, only the first line is a link, so a click opens a truncated address with no hint, and
  copying the text puts line breaks in it.

- [`linux-second-shift-drag-extends-first.md`](linux-second-shift-drag-extends-first.md) — On Linux, Shift is both the
  key that forces a local selection and the one that extends it, so a second Shift-drag in a mouse-using agent copies
  everything from the first selection's start.

- [`drag-from-link-copies-nothing.md`](drag-from-link-copies-nothing.md) — In an agent that uses the mouse, dragging
  across a web address from its start to copy it does nothing: no highlight, no copy, and none of the hint that other
  drags get.

- [`wobbly-click-overwrites-clipboard.md`](wobbly-click-overwrites-clipboard.md) — Clicking in a terminal while the hand
  moves a pixel or two can select and copy one character, silently replacing what the user had copied, so the next paste
  is wrong.

- [`option-click-types-arrow-keys.md`](option-click-types-arrow-keys.md) — On a Mac, Option is the key Farhelm says to
  hold to select text in an agent that uses the mouse, but a quick Option-click also types arrow keys, moving the
  agent's menu choice or prompt.

- [`shell-tabs-renumber-when-one-closes.md`](shell-tabs-renumber-when-one-closes.md) — Shell tabs are named by their
  place, so closing one renames every later tab, and nothing says what runs in a tab, so users open or close the wrong
  shell.

- [`dead-dev-server-tunnel-fails-silently.md`](dead-dev-server-tunnel-fails-silently.md) — Opening a remote localhost
  link whose server has stopped shows a bare browser error on an unfamiliar port, while Farhelm knows nothing is
  listening there and says nothing.

- [`tunnels-up-while-target-unreachable.md`](tunnels-up-while-target-unreachable.md) — When an outbound tunnel's target
  is mistyped or not running, every connection is dropped, yet Hosts says 'Tunnels up' and the known reason goes only to
  a debug log.

## Other: correctness, diagnostics, cleanup, or convenience

- [`trailing-r-pryfd-summary-omits-warning-fields.md`](trailing-r-pryfd-summary-omits-warning-fields.md) — Spec text:
  `CONTRACT/attachments.md` `R-PRYFD` summary omits the required refused-count and free-slot warning fields from its
  detail and narrows outstanding uploads (queued/checking/uploading) to "in-flight".

- [`trailing-grok-drift-wrapper-bypasses-version-gate.md`](trailing-grok-drift-wrapper-bypasses-version-gate.md) — Test
  gap: `drift/mod.rs:1634` wraps every Grok Build 2.x drift case in `selection.wrapper_prefix = [env, GROK_HOME=...]`,
  making `requires_grok_build` false so neither `shim_grok_version_ok` nor `grok_restart_version_ok` ever runs against
  the real `grok` binary.

- [`trailing-grok-require-offered-leaks-cli-flag.md`](trailing-grok-require-offered-leaks-cli-flag.md) —
  `LaunchHarness::require_offered` hardcodes "For Grok Build 2.x use --agent grok-build." and is rendered verbatim
  across seven desktop GUI launcher and template error/tooltip surfaces.

- [`trailing-grok-build-ended-never-captured-wording.md`](trailing-grok-build-ended-never-captured-wording.md) — Ended
  Grok Build 2.x sessions with `NotCaptured` say Farhelm "never captured" the conversation in both
  `session_list/restart.rs:279` (disagreeing with `launcher/entry.rs:477`) and `RestartOffer::unavailable_reason`
  (`proto/src/lib.rs:1761-1765`; `R-1DHJ0`/`R-C34JG` also omit an ended Grok Build carve-out).

- [`trailing-grok-restart-version-4k-rc-stdout-cap.md`](trailing-grok-restart-version-4k-rc-stdout-cap.md) —
  `grok_restart_version_ok` runs `-l -i -c` through `grok_version_output`'s 4096-byte stdout cap, so interactive rc
  banners over 4 KiB trip `OutputOverCap` and refuse Restart on hosts where Create succeeded.

- [`trailing-manifests-omit-grok-and-delete-consent.md`](trailing-manifests-omit-grok-and-delete-consent.md) — Spec
  routing: `session_list/CONTRACT.md` omits `harness-grok`, `sessions-restart`, and `crates/farhelm-proto/src/launch`
  after adding `R-BW23J`, `hosts/CONTRACT.md` omits `destructive-consent`, and it, `hosts/terminal/CONTRACT.md` and
  `host_handover/CONTRACT.md` omit `sessions-delete`, after adding no-tabs Delete rules.

- [`trailing-failed-run-delete-hides-undeletable-host.md`](trailing-failed-run-delete-hides-undeletable-host.md) —
  `undeletable_direct_host` is unreachable after `check_failed_run` in `DeleteGuard::FailedRun`
  (`service/core.rs:14611-14616`), hiding the `NewerTag`/`Foreign` cause and remedy.

- [`trailing-host-launch-manifest-omits-destructive-consent.md`](trailing-host-launch-manifest-omits-destructive-consent.md)
  — Spec manifest: `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:4` omits `destructive-consent`
  from `implements` despite owning `R-BB0YW`.

- [`trailing-fit-event-omits-json-envelope-headroom.md`](trailing-fit-event-omits-json-envelope-headroom.md) —
  `fit_event` (`direct_agent/transcript.rs`) chunks thought, notice and prompt text at `MAX_EVENT_BYTES / 6` without
  subtracting JSON envelope headroom, so control-character-heavy events of those kinds exceed `MAX_EVENT_BYTES` and drop
  on checkpoint restore (reply text was fixed).

- [`trailing-template-editor-paste-leaves-hidden-chars-unescaped.md`](trailing-template-editor-paste-leaves-hidden-chars-unescaped.md)
  — `Editor::typed` (`templates/editor.rs:466`) leaves pasted hidden characters in template Custom permission flags (or
  other text fields) unescaped and editable until a later keystroke or Save (while the warning hint and escaped argument
  pills already appear).

- [`trailing-r-1p2zg-contradicts-ended-direct-error-delete.md`](trailing-r-1p2zg-contradicts-ended-direct-error-delete.md)
  — Spec text: `R-1P2ZG` (`service/sweep/CONTRACT.md:385`) still says sandbox/container Error sessions never delete with
  consent to stop their agent, contradicting `R-399SH` and `R-P529B` for ended direct Errors.

- [`trailing-discarded-refresh-sets-refresh-health-ok.md`](trailing-discarded-refresh-sets-refresh-health-ok.md) — A
  discarded first or post-failure host refresh (`seed_epoch` mismatch in `manager.rs`) still publishes
  `RefreshHealth::Ok`, letting `seen_mark_time` (`session_mute.rs:56`) vouch for unfetched pre-outage activity.

- [`trailing-spec-for-since-omits-newly-routed-tag-on-escalation.md`](trailing-spec-for-since-omits-newly-routed-tag-on-escalation.md)
  — Maintainer tooling: `scripts/spec-for:3311` (`--diff --since`) omits the `(newly routed since <prev>)` reason tag
  when a path escalates tier (`INDEX` -> `SUMMARY`) with an unchanged reason string.

- [`trailing-spec-for-check12-exempts-frozen-spec-citations.md`](trailing-spec-for-check12-exempts-frozen-spec-citations.md)
  — Maintainer tooling: `scripts/spec-for:4302` check 12's partial exemption for nested legacy-spec directories also
  exempts explicit citations to the frozen root spec under `spec-lore/frozen/`.

- [`trailing-spec-for-since-pinned-rules-merge-bugs.md`](trailing-spec-for-since-pinned-rules-merge-bugs.md) —
  Maintainer tooling: `scripts/spec-for:3305` (`--diff --since`) drops newly routed `pinned_rules` and base-only pin
  text on merge, and duplicates tagged/untagged reasons when `is_pin_widened` calls `merge_entry`.

- [`trailing-spec-for-warnings-diff-skips-rev-check.md`](trailing-spec-for-warnings-diff-skips-rev-check.md) —
  Maintainer tooling: `scripts/spec-for:3536` (`check --warnings --diff`) skips revision validation and `--`, silently
  accepting file paths or git flags as diff specs.

- [`trailing-spec-for-warnings-diff-hides-check14-on-narrow.md`](trailing-spec-for-warnings-diff-hides-check14-on-narrow.md)
  — Maintainer tooling: `scripts/spec-for:5099` (`check --warnings --diff`) filters check-14 warnings to diff-changed
  source files, hiding newly introduced warnings on unmodified source files when a manifest narrows
  `implements`/`implements_rules`.

- [`trailing-spec-for-since-keeps-stale-base-mapping-text.md`](trailing-spec-for-since-keeps-stale-base-mapping-text.md)
  — Maintainer tooling: `resolve_diff_since.merge_entry` (`scripts/spec-for:3135`) never upgrades a `mapping="base"`
  entry to `mapping="head"` at equal tier, leaving stale `--summaries`/`--index` text on follow-up manifest edits.

- [`trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs.md`](trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs.md)
  — Spec text: `R-JC44E` (`farhelm-helm/CONTRACT.md:104`) tightened its `Only ...` list of 202 Accepted handoffs in a
  way that omits confirmed host uninstall and interactive SSH sign-in handoffs.

- [`trailing-service-core-manifest-omits-agent-credentials.md`](trailing-service-core-manifest-omits-agent-credentials.md)
  — Spec manifest: `crates/farhelm-supervisor/src/service/core/CONTRACT.md:4` still omits `environments-credentials` and
  `crates/SHARED/agent-credentials.md` participation after `#5366`.

- [`trailing-5366-manifests-omit-direct-depends-edges.md`](trailing-5366-manifests-omit-direct-depends-edges.md) — Spec
  manifests: four manifests touched in `#5366` (`service/core/host_launch`, `service/capture`, `procs`, `layers`) still
  omit direct production `depends` edges.

- [`trailing-launcher-split-underdeclares-and-breaks-routing.md`](trailing-launcher-split-underdeclares-and-breaks-routing.md)
  — Spec manifests: splitting `launcher/` (`#5461`) left `launcher/launch` and `launcher/search` under-declared and
  broke launcher contract routing for `templates`, `hosts`, `session_list`, and `session_pane` (parent `exports` is not
  transitive).

- [`trailing-gui-split-internals-unrouted-for-parent-files.md`](trailing-gui-split-internals-unrouted-for-parent-files.md)
  — Spec manifests: moving `INTERNALS.md` rules into `launcher/*` and `settings/*` child modules (`#5461`) made them
  unrouted when editing the parent and sibling files that implement them.

- [`trailing-settings-split-drops-security-and-tensorlake-routing.md`](trailing-settings-split-drops-security-and-tensorlake-routing.md)
  — Spec manifests: splitting `settings/` (`#5461`) dropped `security` and `tensorlake` routing from `settings`,
  `settings/ntfy`, `settings/credentials`, and `settings/recipes`.

- [`trailing-r-p529b-and-r-kfy26-dropped-obligations.md`](trailing-r-p529b-and-r-kfy26-dropped-obligations.md) — Spec
  text: tightening `R-P529B` (`session_list/CONTRACT.md:149`) and `R-KFY26` (`CONTRACT/sessions-restart.md`) in `#5463`
  dropped 504 carry-on and Restart-with obligations without moving them to detail.

- [`trailing-hosts-terminal-split-omits-depends-and-implements.md`](trailing-hosts-terminal-split-omits-depends-and-implements.md)
  — Spec manifests: the `hosts` -> `hosts/terminal` split (`#5461`) omits the `hosts` -> `hosts/terminal` `depends`
  edge, several `hosts/terminal` `implements` parts, and `SHARED/running-sessions` participation.

- [`trailing-hosts-terminal-split-leaves-stale-path-citations.md`](trailing-hosts-terminal-split-leaves-stale-path-citations.md)
  — Spec text: six spec citations (plus `agent-host/CONTRACT.md:188`) still name `hosts/CONTRACT.md` or
  `hosts/INTERNALS.md` for rules moved into `hosts/terminal` in `#5461`.

- [`trailing-service-core-vendor-manifest-underdeclares.md`](trailing-service-core-vendor-manifest-underdeclares.md) —
  Spec manifest: `service/core/vendor/CONTRACT.md` under-declares `implements`, `depends`, and `SHARED/running-sessions`
  participation after the `#5461` split (and `service/core/CONTRACT.md` keeps a stale `INTERNALS.md` allowance count).

- [`trailing-r-mt5qx-dropped-template-name-bounds.md`](trailing-r-mt5qx-dropped-template-name-bounds.md) — Spec text:
  tightening `R-MT5QX` (`crates/SHARED/agent-relay.md:96`) in `#5463` dropped template-name doorway validation bounds
  without moving them to `## Rules`.

- [`trailing-r-yrx91-dropped-github-token-4096-bound.md`](trailing-r-yrx91-dropped-github-token-4096-bound.md) — Spec
  text: tightening `R-YRX91` (`crates/farhelm-proto/CONTRACT.md:205`) in `#5463` dropped the 4096-byte `github_token`
  wire-content bound without moving it to `## Rules`.

- [`trailing-service-core-vendor-internals-unrouted-for-core-rs.md`](trailing-service-core-vendor-internals-unrouted-for-core-rs.md)
  — Spec manifests: moving shared/parent-implemented report-admission rules into `service/core/vendor/INTERNALS.md`
  (`#5461`) made them unrouted when editing `service/core.rs`.

- [`trailing-r-a6jec-summary-reverted-unsupported-setting-exception.md`](trailing-r-a6jec-summary-reverted-unsupported-setting-exception.md)
  — Spec text: tightening `R-A6JEC` (`direct_agent/CONTRACT.md:242`) in `#5463` reverted `#5383`'s summary fix for the
  unsupported model/effort warning exception (also absent from `### R-A6JEC` detail).

- [`trailing-hosts-terminal-split-breaks-grid-and-agent-kind-routing.md`](trailing-hosts-terminal-split-breaks-grid-and-agent-kind-routing.md)
  — Spec manifests: `#5461` omitted `hosts/terminal` from `depends` in `grid/CONTRACT.md` (`grid_stream.rs`) and
  `agent_kind/CONTRACT.md` (`agent_screen.rs`), breaking terminal-runtime contract routing.

- [`trailing-boat-tests-renew-toctou-usable-members.md`](trailing-boat-tests-renew-toctou-usable-members.md) —
  boat-tests.ts runRenew does not re-check usable members under the second pool lock.

- [`trailing-bounded-cmd-ended-skips-kill-group.md`](trailing-bounded-cmd-ended-skips-kill-group.md) —
  run_until_answered leaves same-group descendants running when the probe exits without answering.

- [`trailing-config-export-wrong-read-error-msg.md`](trailing-config-export-wrong-read-error-msg.md) — Export write
  failures and non-UTF-8 destination refusals report 'the file could not be read'.

- [`trailing-config-replaced-stale-refusals.md`](trailing-config-replaced-stale-refusals.md) —
  `SettingsDialog::configuration_replaced` leaves stale switch/radio and `idle_auto_suspend` (`#5840`) refusals and
  lacks a generation guard for in-flight spare/trust/hook reads.

- [`trailing-config-update-clears-deferred-effort-unknown.md`](trailing-config-update-clears-deferred-effort-unknown.md)
  — `reported_config_options` during startup (both async `config_option_update` and `#5860`'s mandatory Guarded
  `session/set_config_option` reply, plus Guarded `/clear` omitting `configOptions`) clears `unknown` on deferred effort
  before the model change answers, letting effort be skipped (`R-A6JEC`).

- [`trailing-custom-agent-discard-while-busy.md`](trailing-custom-agent-discard-while-busy.md) — Custom agent footer
  Discard runs restore() while a save or delete is in flight.

- [`trailing-direct-agent-second-click-refused-file-silent.md`](trailing-direct-agent-second-click-refused-file-silent.md)
  — A second stationary click on a covered or clipped file link in a direct-agent transcript clears the refusal and
  stays silent instead of refusing again.

- [`trailing-drift-codex-home-login-shell-escape.md`](trailing-drift-codex-home-login-shell-escape.md) — Private-home
  Codex drift cases regress CODEX_HOME isolation when login-shell startup files export CODEX_HOME.

- [`trailing-e2e-codex-tests-leak-real-codex-home.md`](trailing-e2e-codex-tests-leak-real-codex-home.md) — Ordinary E2E
  Codex tests using harness() leak orphaned profile files into real CODEX_HOME when login-shell startup files export
  CODEX_HOME.

- [`trailing-launcher-reset-choices-missing-busy-guard.md`](trailing-launcher-reset-choices-missing-busy-guard.md) —
  Launcher::reset_choices lacks the busy guard for in-flight YOLO/hook writes on pre-redraw clicks.

- [`trailing-launcher-template-heading-id-collision.md`](trailing-launcher-template-heading-id-collision.md) —
  Empty-field template rows (`launcher-template-{name}`) can collide with sibling `launcher-template-heading` element
  ID.

- [`trailing-load-resume-skip-session-result.md`](trailing-load-resume-skip-session-result.md) — session/resume and
  session/load still use parse() instead of session_result(), bypassing opening sessionId validation when another field
  is malformed.

- [`trailing-model-enter-empty-leaves-stale-row-error.md`](trailing-model-enter-empty-leaves-stale-row-error.md) —
  Pressing Enter on an empty model field after #5504's stale-row refusal closes the list while leaving STALE_ROW stuck
  under the field.

- [`trailing-prompt-contract-manifest-overdeclare.md`](trailing-prompt-contract-manifest-overdeclare.md) — Manifest
  over-declaration: prompt/CONTRACT.md adds whole-part `terminal-tabs` to `implements` instead of
  `implements_rules = ["R-M0DN7"]`.

- [`trailing-r-5pk8w-still-promises-probe-isolation.md`](trailing-r-5pk8w-still-promises-probe-isolation.md) — R-5PK8W
  summary still promises automatic updates cannot starve probes after #5512 narrowed R-WWEPC.

- [`trailing-r-c6p0z-still-scopes-non-restartable.md`](trailing-r-c6p0z-still-scopes-non-restartable.md) — R-C6P0Z in
  CONTRACT/durability-and-upgrades.md still scopes interrupted-card Replace with to non-restartable legacy sessions.

- [`trailing-r-dk175-omits-r-jv4t2-exception.md`](trailing-r-dk175-omits-r-jv4t2-exception.md) —
  CONTRACT/keyboard-focus.md R-DK175 enumerates its exceptions (R-M8STH, R-W310D) while omitting R-JV4T2
  (shortcut-opened Rename returns to terminal via ReturnTo::Home).

- [`trailing-r-ey4z6-stale-agent-clone-remedy.md`](trailing-r-ey4z6-stale-agent-clone-remedy.md) — R-EY4Z6 in
  CONTRACT/durability-and-upgrades.md was made stale by changing agent clone's legacy-session remedy to name Clone only.

- [`trailing-r-w310d-lists-duplicate-outside-editor.md`](trailing-r-w310d-lists-duplicate-outside-editor.md) —
  CONTRACT/templates.md R-W310D lists Duplicate as an example of a control outside the editor, contradicting code,
  R-1AB5B, and leave_tests.rs.

- [`trailing-rename-body-no-scroll-stop.md`](trailing-rename-body-no-scroll-stop.md) — Rename dialog's scrollable body
  (escaped current title / unavailability / refusal) has no keyboard scroll stop.

- [`trailing-spec-for-check16-bare-basename-false-positive.md`](trailing-spec-for-check16-bare-basename-false-positive.md)
  — spec-for Check 16 bare-basename fallback misattributes runtime/external filenames to unrelated repo files.

- [`trailing-tunnel-consent-refusal-missing-aria-value.md`](trailing-tunnel-consent-refusal-missing-aria-value.md) — The
  reason a tunnel consent save was refused is readable but no longer an alert, so nothing announces it (R-R6TZG).

- [`trailing-tunnel-open-clears-failures-before-consent.md`](trailing-tunnel-open-clears-failures-before-consent.md) —
  Declining the tunnel consent warning clears an earlier undismissed tunnel failure notice.

- [`trailing-closed-run-cutoff-retraction-maybe-sent.md`](trailing-closed-run-cutoff-retraction-maybe-sent.md) —
  `DirectAgentView::settle_stale` names a take-back it can't settle by ID (earlier rows trimmed, or a prompt saved
  without an ID) in the open-run note even on a closed run, rather than as dropped, and `drop_unsendable` overwrites
  that note when another prompt was cut off. With an earlier note up, the prompt is only counted and its text never
  shown.

- [`trailing-status-line-hints-highlighted-row-when-none.md`](trailing-status-line-hints-highlighted-row-when-none.md) —
  `status_line_element` displays `"Enter runs the highlighted row · Tab completes it · Esc closes the menu"` whenever
  the slash menu is open, even when no row is highlighted (empty menu, withdrawn pick, or `#5641` omitting the sole
  advertised setting).

- [`trailing-direct-agent-async-text-paste-closed.md`](trailing-direct-agent-async-text-paste-closed.md) —
  `DirectAgentView::composer_pasted` calls `target.paste_via_kit` without checking `self.closed().is_some()` (or
  `self.inert`/`self.retired`), letting an async text paste arriving after closure and before the next redraw mutate and
  persist the hidden closed draft against `R-5W6NH`.

- [`trailing-screenshot-scenes-stale-5669-waits.md`](trailing-screenshot-scenes-stale-5669-waits.md) — Maintainer
  tooling: 15 scenes in `docs/gpui/screenshot-scenes.json` still wait (`--text`/`--gone`) on pre-`#5669` strings across
  launcher/templates, Containers settings, session list/sort menus, Add host, host menu, host settings, and host
  remove/uninstall.

- [`trailing-r-ejqpf-pick-vs-choose.md`](trailing-r-ejqpf-pick-vs-choose.md) — Spec text:
  `CONTRACT/launcher-flow.md:243` (`R-EJQPF`) quotes "Pick the host or folder again" while `launcher/draft.rs:467`
  (`FOLDER_INSTALLATION_MOVED`) renders "Choose the host or folder again".

- [`trailing-permission-help-omits-always-allow-and-yolo-claim.md`](trailing-permission-help-omits-always-allow-and-yolo-claim.md)
  — `permission/words.rs:103,116-119` dropped "always-allow answers" from the Guarded caveat (`R-X68AF`) and states YOLO
  as an unqualified runtime claim rather than Farhelm's classification (`R-PE5YE`).

- [`trailing-template-shortcut-help-drops-uniqueness.md`](trailing-template-shortcut-help-drops-uniqueness.md) —
  `templates/shortcuts.rs:198-248` and `templates/editor.rs:1219` drop key uniqueness and ineligible-bolt context
  (`R-MMHY4`) and blur Agent vs Command quick-launch eligibility (`R-W7W3F`).

- [`trailing-yolo-refusal-hardcodes-press-launch-again.md`](trailing-yolo-refusal-hardcodes-press-launch-again.md) —
  `launcher/view/yolo_question.rs:382,501` hardcode "Press Launch again" instead of interpolating `launcher.verb(cx)` in
  Replace with and Restart with modes.

- [`trailing-restart-with-hardcodes-conversation-id.md`](trailing-restart-with-hardcodes-conversation-id.md) —
  `launcher/request.rs:404` and `launcher/view.rs:3199` hardcode "conversation ID" even for session-file agents (Pi,
  OMP) whose field is labeled "Session file" (`R-2H1PS`/`R-QD59H`).

- [`trailing-updater-warnings-claim-only-automatic-paused.md`](trailing-updater-warnings-claim-only-automatic-paused.md)
  — `farhelm-desktop/src/updater.rs:563,569,586,1084` claim only automatic updates are paused or disabled when all
  self-updates (automatic and manual) are blocked (`R-D93D2`/`R-VJ0SC`).

- [`trailing-feedback-close-tooltip-after-sent.md`](trailing-feedback-close-tooltip-after-sent.md) — `feedback.rs:809`
  unconditionally sets the header Close (×) tooltip to "Close without sending" even in `Phase::Sent` (unlike the footer
  button at line 757).

- [`trailing-spec-rules-stale-after-5669-wording.md`](trailing-spec-rules-stale-after-5669-wording.md) — Spec text:
  `R-B54V2`, `R-RGF7Y`, and `R-VCW6N` still cite pre-`#5669` UI labels and idle-readout hover text
  (`welcome/content.rs:126`, `update_readout.rs:272`).

- [`trailing-shortcuts-dialog-launch-sequence-digits.md`](trailing-shortcuts-dialog-launch-sequence-digits.md) —
  `shortcuts.rs:223-231` lists "Letters / digits" right above "1–9, 0" for launch sequences without explaining when
  digits continue a name versus queue a numbered template, and omits punctuation (`R-93XYS`).

- [`trailing-hook-band-copy-misstates-opt-in-and-suppression.md`](trailing-hook-band-copy-misstates-opt-in-and-suppression.md)
  — `session_pane/hook_band.rs:163-209` says Farhelm "couldn't" track when opt-in was not enabled and omits that "Don't
  show again" also suppresses the launcher's setup prompt (`R-DWXAQ`).

- [`trailing-attachment-bad-reply-contradicts-itself.md`](trailing-attachment-bad-reply-contradicts-itself.md) —
  `terminal/attachments.rs:249` (`NO_PATH_TEXT`) combines "Upload succeeded" with `UNKNOWN_TEXT` ("couldn't confirm
  whether it uploaded") on `TransferError::BadReply` (`R-632BV`).

- [`trailing-tunnel-list-offline-note-contradicts-r-psnsb.md`](trailing-tunnel-list-offline-note-contradicts-r-psnsb.md)
  — `terminal/tunnels.rs:1357` tells users open tunnels "stay active even if the host goes offline", contradicting
  `R-PSNSB` (relays end while offline; only local listeners stay open).

- [`trailing-trash-confirmation-dangling-also.md`](trailing-trash-confirmation-dangling-also.md) —
  `trash/listing.rs:274` (`confirmation_text`) unconditionally emits "Also try to delete ..." even when `count == 0` and
  nothing precedes it.

- [`trailing-too-new-host-hover-drops-protocol-version.md`](trailing-too-new-host-hover-drops-protocol-version.md) —
  `hosts/identity/phase.rs:233-244` dropped `PROTOCOL_VERSION` from the same-protocol "Too new" hover (violating
  `R-15A3P`) and weakened its enforcing test (`phase/tests.rs:179-189`).

- [`trailing-host-credentials-first-contact-replaced-alert.md`](trailing-host-credentials-first-contact-replaced-alert.md)
  — `hosts/settings/credentials.rs:900,946` display "This host was replaced or reinstalled while settings were open"
  (and "before the host changed") on ordinary `None -> Some` first contact.

- [`trailing-host-credentials-save-frame-omits-discard-offer.md`](trailing-host-credentials-save-frame-omits-discard-offer.md)
  — `HostCredentialsSection::save_frame` (`hosts/settings/credentials.rs:212`) omits `!self.saving` (Discard presence)
  from its `ActionFrame` `Offer`, letting an unpresented Discard fire after identity arrival/change + save refusal
  (`R-G9KB0`/`R-2JC9M`/`R-VJ0D4`).

- [`trailing-host-settings-connection-sidebar-omits-unsaved-dot.md`](trailing-host-settings-connection-sidebar-omits-unsaved-dot.md)
  — `HostSettingsDialog::page_edited` (`hosts/settings.rs:1609-1620`) unconditionally returns `false` for
  `Page::Connection` despite `#5705` keeping off-screen saving/refused Destination/Alias drafts in the close guard
  (`R-VJ0D4`).

- [`trailing-overview-pillar-svg-advertises-retired-cursor.md`](trailing-overview-pillar-svg-advertises-retired-cursor.md)
  — `website/scripts/render-svgs.mjs:238-240` (rewritten in `#5672`) and its rendered `pillars-{dark,light}.svg` still
  advertise built-in integration for retired Cursor (`R-WQSFF`).

- [`trailing-spec-for-since-bookkeeping-suppresses-escalation.md`](trailing-spec-for-since-bookkeeping-suppresses-escalation.md)
  — Maintainer tooling: `scripts/spec-for:3350-3363` (`is_bookkeeping_only_expansion`) suppresses a real
  `INDEX -> SUMMARY` escalation from `newly_routed` when a `[[bookkeeping]]` file is also added in that module.

- [`trailing-trial-override-races-updater-startup-log.md`](trailing-trial-override-races-updater-startup-log.md) —
  Maintainer tooling: `releasing/mac-vm-test/trial_guest.py:124-132` checks `update_logs` once immediately after
  `wait_running()` (which the reused detached supervisor satisfies before `updater::start()` logs), spuriously aborting
  `p0-updater-upgrade` pairs.

- [`trailing-trial-staging-failure-wedges-pair.md`](trailing-trial-staging-failure-wedges-pair.md) — Maintainer tooling:
  `releasing/mac-vm-test/trial.py:345-359` persists `pending_task` before `root.mkdir()`, wedging `ask`, `collect`,
  `inspect`, and `stop` when staging fails early.

- [`trailing-trial-ps-lstart-tz-and-width-mismatch.md`](trailing-trial-ps-lstart-tz-and-width-mismatch.md) — Maintainer
  tooling: `releasing/mac-vm-test/trial_commands.py:55-61` preserves ambient `TZ` and omits `-ww`, while
  `trial_monitor.py:44-45` strips `TZ` and passes `-ww`, breaking `observed_prefix()` restart matching when `TZ` differs
  from `/etc/localtime`.

- [`trailing-r-9a5tq-rewrite-and-r-bq832-miscitation.md`](trailing-r-9a5tq-rewrite-and-r-bq832-miscitation.md) — Spec
  text: `#5732` rewrote `R-9A5TQ` (`service/core/host_launch/CONTRACT.md:148-152,516-528`) to narrow direct-agent
  deleted-row cleanup to match code without a recorded decision and cited `R-BQ832` for an exemption `R-BQ832` does not
  state.

- [`trailing-todo-picker-read-efforts-unfenced-status.md`](trailing-todo-picker-read-efforts-unfenced-status.md) —
  Maintainer tooling: `read_efforts` (`scripts/todo-picker.py:224`) scans whole effort briefs unfenced for `^Status: `,
  failing on quoted `Status:` lines and accepting fenced `Status: open` for a missing header.

- [`trailing-todo-picker-plan-links-ignores-open-fence.md`](trailing-todo-picker-plan-links-ignores-open-fence.md) —
  Maintainer tooling: `plan_links` (`scripts/todo-picker.py:245-248`) discards `plans_queue._scan_fences`'s
  `open_fence`, silently dropping `## Effort` links and bypassing review-page recommendation and `landing.py approve`
  review-record guards.

- [`trailing-todo-picker-bold-before-colon-links.md`](trailing-todo-picker-bold-before-colon-links.md) — Maintainer
  tooling: `parse_bucket` (`scripts/todo-picker.py:156,160`) checks `[*]*` only after the colon, missing `**Plan**:` and
  `**Effort**:` malformed-link labels.

- [`trailing-todo-picker-indented-blank-line-plan.md`](trailing-todo-picker-indented-blank-line-plan.md) — Maintainer
  tooling: `parse_bucket` (`scripts/todo-picker.py:157,179-185`) checks `line.startswith("  ")` before
  `line.strip() == ""` and checks `text[plan.end():]` without `.strip()`, rejecting a valid `Plan:` assignment followed
  by a whitespace-only indented line.

- [`trailing-clear-bare-model-skips-effort.md`](trailing-clear-bare-model-skips-effort.md) — `next_startup_step`
  (`direct_agent/acp.rs:2159`) gates `*unknown = true` on `Phase::Configuring` only, so `/clear` skips re-applying a
  carried effort after a bare `{}` model-switch reply.

- [`trailing-acp-drift-outer-timeout-preempts-inner.md`](trailing-acp-drift-outer-timeout-preempts-inner.md) —
  Maintainer drift test: outer `START_LIMIT` timeout in `drift/acp_base.rs:346-371` preempts inner `START_LIMIT` viewer
  waits, discarding startup diagnostics and `COULD NOT RUN` refusal classification.

- [`trailing-setup-ssh-signin-drops-stdout-and-master-check.md`](trailing-setup-ssh-signin-drops-stdout-and-master-check.md)
  — Setup SSH sign-in (`ssh_sign_in.rs:253-257,304-310`) leaves `sessions`-only guards on stdout piping and post-exit-0
  `check_master` `explain_missing`, discarding stdout and `ssh -O check` diagnostics for
  `SharedConnection::Provisioning`.

- [`trailing-cleanup-temporary-failure-drops-safe-refusal.md`](trailing-cleanup-temporary-failure-drops-safe-refusal.md)
  — `cleanup_temporary_failure` (`provisioning/backend.rs:1756-1769`) constructs `BackendFailure::new` with
  `safe_refusal: None`, dropping `SessionLimitRefusal` when temp cleanup also fails on a full SSH master.

- [`trailing-recovery-card-omits-suspend-button.md`](trailing-recovery-card-omits-suspend-button.md) — Recovery card
  (`session_pane/card.rs:444`) renders `outcome::pane_line` without `outcome::recovery`, omitting the post-Stop Suspend
  recovery button when `header_lines` defers to the recovery card (`R-CCZG5`, `R-VFSWX`).

- [`trailing-marked-bar-env-buttons-disabled-drops-focus.md`](trailing-marked-bar-env-buttons-disabled-drops-focus.md) —
  Marked-bar environment buttons (`session_list/marking.rs:593`) pass `.disabled(disabled)` instead of `.busy(disabled)`
  during `CHECKING` activity checks, dropping keyboard focus and defeating `after_activity` focus transfer (`R-0Q647`).

- [`trailing-bulk-env-skipped-rows-raw-host-name.md`](trailing-bulk-env-skipped-rows-raw-host-name.md) — Skipped rows in
  the bulk environment confirmation (`session_list/bulk_environment.rs:145`) render raw `row.host_name` (`"local"` /
  empty gap) instead of full host identity (`"Local (this machine)"` / `"Unknown host"`, `R-MVW5B`).

- [`trailing-seen-dot-hardcodes-busy-on-delete-failure.md`](trailing-seen-dot-hardcodes-busy-on-delete-failure.md) —
  `seen::dot` (`session_list/seen.rs:165`) hardcodes `Blocker::Busy.reason()` whenever `menu::refused` is true, telling
  users to wait for a current action even when environment deletion failed
  (`HostStateView::Deleting { failure: Some(_) }`).

- [`trailing-skydive-p1-p2-error-latches-automation-failure.md`](trailing-skydive-p1-p2-error-latches-automation-failure.md)
  — Maintainer tooling: `releasing/mac-vm-test/skydive.py:249-261` latches `entry['automation_failure']` for
  non-permission P1/P2 helper errors on `p0-installer-upgrade`, blocking P2 and ordinary cleanup.

- [`trailing-skydive-bonus-upgrade-skips-supervisor-wait.md`](trailing-skydive-bonus-upgrade-skips-supervisor-wait.md) —
  Maintainer tooling: `releasing/mac-vm-test/trial_commands.py:165` runs bonus `upgrade-*` `restarted` with
  `supervisor=False`, so the immediately following `preserved` check fails if the local supervisor is still upgrading.

- [`trailing-skydive-reconcile-skips-non-common-desktop-track.md`](trailing-skydive-reconcile-skips-non-common-desktop-track.md)
  — Maintainer tooling: `releasing/mac-vm-test/skydive.py:136-140` skips `track_desktop` for all non-`COMMON` actions
  (including P2 announcement relaunches and bonus reopen/window frames), letting contradictory PIDs pass host import.

- [`trailing-skydive-validate-addendum-raw-read-text.md`](trailing-skydive-validate-addendum-raw-read-text.md) —
  Maintainer tooling: `releasing/mac-vm-test/skydive_commands.py:422-424` reads `addendum.md` directly via
  `.read_text()` instead of `artifact()`, raising unhandled `OSError` that escapes `reconcile` and bypassing symlink/32
  KiB bounds.

- [`trailing-skydive-before-remove-omits-captured-check.md`](trailing-skydive-before-remove-omits-captured-check.md) —
  Maintainer tooling: `releasing/mac-vm-test/skydive_commands.py:187-188` (`before-remove`) does not verify
  `captured_conversation` on both remote sessions while `require_readded` (`skydive_commands.py:322-327`) does, causing
  a late failure after Remove/re-add.

- [`trailing-voice-host-text-drops-bidi-isolation.md`](trailing-voice-host-text-drops-bidi-isolation.md) —
  `voice/controller.rs:177,661-664` and `voice/overlay.rs:331-344,363-375,454,475-483` flatten `HostText` via
  `HostSentence::accessible_name()` into plain strings concatenated with app prose, dropping LRI/PDI BiDi isolation in
  picker tooltips and error banners (`R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-N9C6S`, `R-95RYK`).

- [`trailing-terminal-voice-fails-open-on-ended-status.md`](trailing-terminal-voice-fails-open-on-ended-status.md) —
  `AttachedTerminal::voice_destination_status` and `upload_input` (`terminal/attached.rs:1707-1799`) do not check
  `row.stale` or match `SessionStatus` exhaustively, failing open on `Exited`, `Error`, and `Interrupted` rows and
  hiding the landed WAV path during exit races (`R-D30DP`).

- [`trailing-direct-agent-clear-allows-voice-autosubmit.md`](trailing-direct-agent-clear-allows-voice-autosubmit.md) —
  `DirectAgentView` `/clear` (`direct_agent/view.rs:4238-4269,4488-4559`) empties the editor without bumping
  `voice_generation`, letting pre-`/clear` voice uploads auto-submit into the new conversation or cleared queue.

- [`trailing-acp-bare-mode-reply-omits-warning.md`](trailing-acp-bare-mode-reply-omits-warning.md) — `None if is_mode`
  in `Call::SetConfig` (`direct_agent/acp.rs:3421`) emits no warning when a user mode switch gets a bare `{}` reply
  omitting `configOptions` (`R-A6JEC`, `R-0GZCQ`).

- [`trailing-acp-drift-test-requires-deprecated-modes.md`](trailing-acp-drift-test-requires-deprecated-modes.md) —
  Maintainer drift test: `Wire::record` (`crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:119`) still
  requires deprecated `session/new` `modes.availableModes` instead of `configOptions` entry `mode` (`R-3CZP5`).

- [`trailing-brick-pool-serve-catches-exception.md`](trailing-brick-pool-serve-catches-exception.md) — Maintainer
  tooling: `brick_pool.serve` (`releasing/mac-vm-test/brick_pool.py:253`) catches `Exception` instead of
  `BaseException`, leaving `workflow.json` reporting `pool: "running"` without a journal decision or stderr notice when
  interrupted.

- [`trailing-dead-warmed-peer-boots-mac-guest.md`](trailing-dead-warmed-peer-boots-mac-guest.md) — Maintainer tooling:
  `control.py:start_pair` (`releasing/mac-vm-test/control.py:306-314`) checks warmed peer liveness inside `_parallel`
  alongside `start('mac')`, while `brick_pool.serve` ignores exited children, spawning and booting a doomed graphical
  Mac VM before refusing activation.

- [`trailing-tensorlake-cleanup-rebuild-drops-storage-error.md`](trailing-tensorlake-cleanup-rebuild-drops-storage-error.md)
  — `Tensorlake::clean_recipe` and `Tensorlake::rebuild_recipe` (`tensorlake/hosts.rs:167-189`) drop
  `CleanupRefusal::Storage(_error)` and `StartRefusal::Storage(_)` without logging via `tracing::warn!`.

- [`trailing-stale-unavailable-place-promises-renewal.md`](trailing-stale-unavailable-place-promises-renewal.md) —
  `RecipeBuilds::place_view` (`environment/build.rs:580-599`) formats stale-preparation `"runs at next launch"` promises
  whenever `supported` is true without checking `unavailable_reason.is_none()`, displaying launch-renewal promises on
  unavailable or removed container host rows in Settings → Recipes.

- [`trailing-proto-direct-agent-manifest-omits-r-mc1dx.md`](trailing-proto-direct-agent-manifest-omits-r-mc1dx.md) —
  Spec manifest: `crates/farhelm-proto/src/direct_agent/CONTRACT.md` omits `implements_rules = ["R-MC1DX"]` despite
  enforcing the 10-minute (`600_000` ms) voice recording cap (`DIRECT_AGENT_MAX_RECORDING_MS`).

- [`trailing-prompt-parts-misses-crlf-after-instruction.md`](trailing-prompt-parts-misses-crlf-after-instruction.md) —
  `prompt_parts` (`direct_agent/transcript.rs:2051-2055`) strips `'\n'` but not `"\r\n"` after a folded voice
  instruction, adding a spurious blank leading prompt row on CRLF text.

- [`trailing-inline-markdown-unclosed-link-whitespace-break.md`](trailing-inline-markdown-unclosed-link-whitespace-break.md)
  — `transcript::inline` (`direct_agent/transcript.rs:2292-2304`) executes `break;` after narrowing an unclosed
  `[label](...` to whitespace, dropping later Markdown/links on the line and stripping `literal_link` protection from
  later unfinished/unsupported links (`R-Z6HX9`).

- [`trailing-links-linked-adjacent-label-touching-skips-path.md`](trailing-links-linked-adjacent-label-touching-skips-path.md)
  — `links::linked` (`direct_agent/links.rs:176-192`) checks containment only on the first touching Markdown label,
  skipping path shortening inside a second adjacent label when the first ends in a delimiter.

- [`trailing-ensure-snapshot-passes-build-intent-always.md`](trailing-ensure-snapshot-passes-build-intent-always.md) —
  `RecipeBuilds::ensure_snapshot` (`tensorlake/build.rs:559-574`) passes `BuildIntent::Always` with `Some(frozen)` after
  checking `is_building` and `state.snapshot` outside the registry lock, allowing a concurrent finished build or rebuild
  to trigger a second billed snapshot build and overwrite a freshly rebuilt snapshot with the older frozen Add-host
  definition (`R-AM4NQ`).

- [`trailing-hidden-launcher-retains-recipe-build-pulse.md`](trailing-hidden-launcher-retains-recipe-build-pulse.md) —
  Hidden launcher retains `self.recipe_builds.pulse` (`launcher/view/recipe_build.rs:162-166`,
  `launcher/view.rs:1704-1710,3426-3428`) while `LaunchSlot::held` keeps the entity alive during a pending launch or
  behind `Notice::LaunchNotStarted`, keeping the animation timer awake off-screen (`R-YHQG8`).

- [`trailing-window-geometry-zoom-regression-downgraded.md`](trailing-window-geometry-zoom-regression-downgraded.md) —
  Maintainer tooling: `require_frame_changes()` (`releasing/mac-vm-test/window_geometry.py:200-207`) breaks as
  `NoGestureEffect` on `same(zoomed, restored, rectangle)` before checking whether `zoomed` enlarged over `before`,
  downgrading a non-enlarging zoom regression when restore stays put, and its `break` leaves `states[4..6]` unchecked
  for shrinking or bogus resizing.

- [`trailing-brick-transition-progress-undeleted-failed.md`](trailing-brick-transition-progress-undeleted-failed.md) —
  Maintainer tooling: `brick_transition.progress` (`releasing/mac-vm-test/brick_transition.py:143-155`) short-circuits
  on `entry['phase'] != 'deleted'`, reporting unreachable checks on failed or stopped undeleted pairs as `Not yet run`
  instead of `Could not run` with the stopping cause.

- [`trailing-gui-hand-writes-build-snapshot-json.md`](trailing-gui-hand-writes-build-snapshot-json.md) — `build_command`
  (`settings/recipes/build.rs:48`) hand-writes `serde_json::json!({ "only_missing": true })` instead of serializing
  shared `farhelm_proto::recipes::BuildSnapshot` (`R-5MTN3`, `R-MV2BV`).

- [`trailing-progress-pill-line-clamp-missing-ellipsis.md`](trailing-progress-pill-line-clamp-missing-ellipsis.md) —
  `ProgressPill` (`launcher/pill.rs:70-71,256`) draws step messages with `host_text::element(now).line_clamp(2)` without
  `.text_ellipsis()`, hard-clipping messages longer than two lines with no ellipsis.

- [`trailing-restart-with-wakes-host-shown-connected.md`](trailing-restart-with-wakes-host-shown-connected.md) —
  `SourceAction` (`launcher/view.rs:627`) omits the wake offer, so Restart with or Replace with pressed just as a
  sandbox is suspended starts it again, billed, although the screen still showed it as connected (`R-XRNS6`).

- [`trailing-registered-sandbox-disk-advice-cannot-work.md`](trailing-registered-sandbox-disk-advice-cannot-work.md) —
  `RecipeBuilds::ensure_snapshot` (`tensorlake/build.rs:568,614`) tells the user to increase the recipe's disk size even
  for a registered host, whose fixed size no recipe edit changes.

- [`trailing-recipe-label-truncates-sandbox-size.md`](trailing-recipe-label-truncates-sandbox-size.md) — The launcher's
  closed Recipe control truncates "name (label) · size" from the end and keeps the general help, so a label of about 28
  characters can hide the billed sandbox's size (`R-X40DV`; character widths assumed, not rendered).

- [`trailing-review-page-unknown-fields-untested.md`](trailing-review-page-unknown-fields-untested.md) — Maintainer
  tooling: `test-landing.py` claims the review page's unknown-field refusals are covered but never passes an unknown
  plan or leftover field.

- [`trailing-consent-rules-misstate-replace-and-gaps.md`](trailing-consent-rules-misstate-replace-and-gaps.md) — Spec
  text: `R-SBZ3E` says every refused Replace has already created its new session (contradicting `R-2PHC8`), and
  `R-MSEN9` calls accepted gaps that last as long as the question "1-frame".

- [`trailing-r-53q3v-omits-refusal-wait.md`](trailing-r-53q3v-omits-refusal-wait.md) — Spec text: `R-53Q3V` still says a
  fresh Enter on a refused answer retries at once, without the wait for the refusal to be shown that #5941 added
  (`R-VMEW7`).

- [`trailing-upgraded-checkpoint-keeps-misread-approval-details.md`](trailing-upgraded-checkpoint-keeps-misread-approval-details.md)
  — `restore` (`direct_agent/acp.rs:1514`) trusts tool details saved before #5959 and #5963 fixed how they are read, so
  a question carried across the update can still show a wrong edit or an older command.

- [`trailing-stop-guard-passes-failed-direct-launch.md`](trailing-stop-guard-passes-failed-direct-launch.md) — Stop's
  ended-agent guard (`service/handlers.rs:930`) passes for a failed direct launch whose host may still exist, against
  `R-JGQCF`, `R-Y0HXW` and `R-2ABHP`; no route to a running agent was found.

- [`trailing-enter-sends-fragment-when-default-withdrawn.md`](trailing-enter-sends-fragment-when-default-withdrawn.md) —
  When an agent withdraws the highlighted slash command just before Enter and nothing else matches
  (`direct_agent/view.rs:4871`), the unfinished text and attached files are sent as a prompt (`R-51AQN` is unclear,
  `R-5NHH8` may accept it).

- [`trailing-wider-pane-moves-panned-table-links.md`](trailing-wider-pane-moves-panned-table-links.md) —
  `Tables::columns_moved` (`direct_agent/grid.rs:368`) compares column widths but not the pan, so a link that a wider
  pane slides under a still pointer can be clicked at once, against `R-NFHM0` and `R-Z6HX9`.

- [`trailing-sideways-swipe-test-cannot-scroll.md`](trailing-sideways-swipe-test-cannot-scroll.md) — Test gap:
  `a_sideways_swipe_pans_one_table` (`direct_agent/tests/tables.rs:168`) asserts that the transcript stays put, but its
  content seems to fit on screen, so the check cannot fail (sizes estimated, not measured).

- [`trailing-raw-input-approval-spec-conflict.md`](trailing-raw-input-approval-spec-conflict.md) — `R-2G0T3` accepts
  approvals that don't show parameters found only in `rawInput` or `_meta`, but the governing product rule `R-N40W8`
  still promises the exact action, and the ask bar doesn't say anything was left out.

- [`trailing-refused-host-unknown-product-spec-conflict.md`](trailing-refused-host-unknown-product-spec-conflict.md) — A
  session whose agent host is refused for good now lists as Unknown even after a recorded exit, but `R-CZ0W6` and
  `R-4MQ7F` still promise the known status is kept.

- [`trailing-linux-remote-loopback-link-unwarned.md`](trailing-linux-remote-loopback-link-unwarned.md) —
  `Tunnels::destination` opens every loopback link directly off a Mac (`terminal/tunnels.rs:569`), also for remote
  sessions, and the new test's stated reason for that is untrue on Linux.

- [`trailing-skipped-delete-of-refused-host-shows-no-status.md`](trailing-skipped-delete-of-refused-host-shows-no-status.md)
  — A session whose agent host is refused for good shows a blank status (`session_list/status.rs:324`), so with Skip
  session confirmations on, one click deletes it and ends an agent nothing said might still run.

- [`trailing-launcher-search-farhelm-picks-antigravity.md`](trailing-launcher-search-farhelm-picks-antigravity.md) —
  Since the rename to "Antigravity (Farhelm)", launcher searches such as `helm` or `farhelm` preselect that agent ahead
  of matching folders and hide the session-name row (`launcher/search.rs:510`).

- [`trailing-restart-resends-custom-operands.md`](trailing-restart-resends-custom-operands.md) — Resume commands now
  carry the user's words after `--` (`launches.rs:707`), so each Restart likely submits them again, and Muse's resume
  may refuse them (vendor handling unverified).

- [`trailing-host-length-test-path-echo-check.md`](trailing-host-length-test-path-echo-check.md) —
  `host_values_over_the_length_limit_are_refused_everywhere` (`farhelm-helm/src/store.rs:23507`) searches for `xx`,
  which its path fixture never contains, so an error echoing a path would pass.

- [`trailing-refused-host-exited-after-supervisor-restart.md`](trailing-refused-host-exited-after-supervisor-restart.md)
  — The permanent refusal of an agent host is kept only in memory, so after a supervisor restart its session lists as
  Exited again (`service/status.rs:331`) and Uninstall stops refusing for as long as the host hangs.

- [`delete-notice-points-to-trash-when-nothing-moved.md`](delete-notice-points-to-trash-when-nothing-moved.md) —
  Delete's not-archived notice (`service/teardown.rs:1273`) says the checkout may be in the archive folder when Farhelm
  refused before moving anything, for example because `.farhelm-trash` is a symlink or cannot be created.

- [`environment-delete-false-trash-failure.md`](environment-delete-false-trash-failure.md) — An environment Delete that
  discards its checkout (`service/teardown.rs:947`) never marks its journal-to-queue window, so a trash listing at that
  moment records a false cleanup failure and a bell notice.

- [`undeletable-spare-blocks-preparation.md`](undeletable-spare-blocks-preparation.md) — One spare that cannot be
  removed (over 32 folders deep, or with a mount inside) makes `sweep_namespace` (`spare_checkouts.rs:557`) fail every
  time, which ends spare preparation and cache cleanup for that repository.

- [`spare-record-limit-test-uses-invalid-json.md`](spare-record-limit-test-uses-invalid-json.md) — Test gap:
  `oversized_record_and_incomplete_namespace_scan_fail_closed` (`spare_checkouts.rs:1336`) pads the record with NUL
  bytes, which JSON parsing refuses anyway, so removing the 16 MiB limit would not fail it.

- [`long-prompt-file-refused-as-not-utf-eight.md`](long-prompt-file-refused-as-not-utf-eight.md) — `read_initial_prompt`
  (`farhelm/src/main.rs:1264`) cuts a prompt file at 64 KiB before decoding it, so a too-long file with non-ASCII text
  can be refused as not UTF-8 and the limit is never named.

- [`stdio-proxy-drops-connection-error-cause.md`](stdio-proxy-drops-connection-error-cause.md) — `stdio_proxy`'s exit
  path (`farhelm/src/main.rs:3208`) prints its error with `{e}`, so a dropped host connection leaves only "copying stdin
  to supervisor" and not the cause (reset, broken pipe).

- [`approval-notice-panics-on-closed-stderr.md`](approval-notice-panics-on-closed-stderr.md) — The "waiting for
  approval" notice uses `eprintln!` (`agent_client.rs:554`), which panics on a closed stderr, so an approved create
  still happens but the agent gets a failure and no session id, and may create a second.

- [`agent-json-listings-print-raw-hidden-characters.md`](agent-json-listings-print-raw-hidden-characters.md) —
  `print_agent_listing` (`farhelm/src/main.rs:2977`) leaves DEL, C1 controls and bidi or invisible characters from other
  hosts' titles and folders raw in `--json`, though the table form escapes them.

- [`agent-clone-help-says-this-session.md`](agent-clone-help-says-this-session.md) — The clone help
  (`farhelm/src/main.rs:483`, 486) says omitted `--cwd` and `--title` copy "this session's", which elsewhere means the
  caller, while the clone copies the source session's.

- [`licenses-output-panics-on-closed-pipe.md`](licenses-output-panics-on-closed-pipe.md) — `farhelm licenses` prints
  about 900 KB with `print!` (`farhelm/src/main.rs:2046`), so piping it into `head` or quitting a pager early ends with
  a Rust panic message and exit 101; long listings do the same.

- [`checkout-config-host-number-not-shown.md`](checkout-config-host-number-not-shown.md) —
  `farhelm helm checkout-config --host` takes an internal number (`farhelm/src/main.rs:1349`) that no listing shows, and
  refusals and confirmations name no host, so a post-clone command can be saved for the wrong machine.

- [`agent-manual-omits-open-url-approval-wait.md`](agent-manual-omits-open-url-approval-wait.md) — The agent manual
  (`agent_instructions.rs:255`) lists the commands that wait for approval without `open-url`, so an agent can run it
  with a short timeout and be cut off while the user's card is still up (`R-RS4TZ`).

- [`mac-hook-prints-error-during-uninstall.md`](mac-hook-prints-error-during-uninstall.md) — While a version is held for
  uninstall, the Mac forwarder in `scripts/install.sh` prints a line and exits 127 for agent hooks, though `R-6XA7Y`
  promises silence and status 0; `R-7340V` and `R-YMYVG` contradict it.

- [`uninstall-leaves-grok-and-antigravity-hooks.md`](uninstall-leaves-grok-and-antigravity-hooks.md) — Local and remote
  uninstall (`uninstall.rs:103`, `provisioning/plan.rs:914`) neither remove nor name Farhelm's global Grok and
  Antigravity hook files, so later sessions of those agents keep running a missing program.

- [`mac-test-sweep-misses-private-tmp-hosts.md`](mac-test-sweep-misses-private-tmp-hosts.md) — Maintainer tooling:
  `serving_process` (`farhelm-teststate/src/hosts.rs:347`) compares `/tmp` paths with the host's `/private/tmp` command
  line on macOS, so the sweep strands a live but refusing host (`R-B7SE2`).

- [`two-stream-flood-test-writes-too-little.md`](two-stream-flood-test-writes-too-little.md) — Test gap:
  `bounds_stdout_and_stderr_floods` (`farhelm-teststate/src/process.rs:769`) writes 20,000 bytes per stream, below a
  pipe's 64 KiB, so a runner that reads one stream to its end first would pass.

- [`launch-test-helpers-leave-trace-slots.md`](launch-test-helpers-leave-trace-slots.md) — Maintainer tooling: helper
  copies re-executed by supervisor launch tests (`launch.rs:5435`, `:5661`) never finish their trace session, using
  about 79 of 128 trace slots in every passing recorded run.

- [`startup-refuses-supervisor-still-sweeping.md`](startup-refuses-supervisor-still-sweeping.md) —
  `await_managed_supervisor_serving` (`farhelm-desktop/src/lib.rs:1532`) gives up on the first probe error instead of
  waiting its full time, so the app refuses to open when startup cleanup takes over 15 seconds.

- [`supervisor-exit-reason-only-in-log.md`](supervisor-exit-reason-only-in-log.md) — Startup errors for a supervisor
  that exits (`farhelm-desktop/src/lib.rs:1530`, 1475) give only its status, neither the reason nor `supervisor.log`, so
  after a downgrade every launch fails unexplained (`R-0GZCQ`).

- [`update-installs-after-automatic-updates-off.md`](update-installs-after-automatic-updates-off.md) — The updater
  checks the automatic-updates setting for the last time before the install step (`updater.rs:1192`), so an update
  already downloading in the background is still fetched and installed after the user turns updates off.

- [`update-check-silent-after-app-moved.md`](update-check-silent-after-app-moved.md) — Once the running app has left
  `~/Applications`, `check_and_install` (`updater.rs:1090`) ends quietly, so Check for updates shows Checking and then
  nothing, and the user never learns that Farhelm can't update.

- [`reinstall-warning-survives-automatic-check.md`](reinstall-warning-survives-automatic-check.md) — With an update
  waiting, `check_and_install` (`updater.rs:1177`) returns before the branch that clears the reinstall notice, so an
  automatic check that finds nothing newer leaves the warning up (`R-B4A43`, `R-VJ0SC`).

- [`unfitting-frame-reopens-maximized.md`](unfitting-frame-reopens-maximized.md) — `FrameKeeper::placement`
  (`window_state.rs:347`) keeps the maximized flag when it falls back to a safe size, against `R-PQG7D`'s summary, and
  the test that claims otherwise never saves a maximized frame.

- [`busy-user-check-cancels-automatic-retry.md`](busy-user-check-cancels-automatic-retry.md) — A user's update check
  that finds the installation busy leaves `last_check` set (`updater.rs:964`), so the pending one-minute automatic retry
  is dropped and the next automatic check comes a day later (`R-ZM85R`).

- [`busy-installer-retry-not-tested.md`](busy-installer-retry-not-tested.md) — Test gap: two updater tests
  (`updater.rs:2769`, 2824) claim that a busy or changed installer is retried at the next tick but check only that
  nothing is shown, so a retry a day later would pass (`R-ZM85R`, `R-S32AJ`).

- [`waiting-update-test-cannot-fail.md`](waiting-update-test-cannot-fail.md) — Test gap:
  `one_update_waits_at_a_time_unless_the_user_asks` (`updater.rs:3775`) checks installs only after the user's check, so
  an automatic install over a waiting update gives the same list (`R-03PZA`, `R-A2W40`).

- [`slow-microphone-refused-after-five-seconds.md`](slow-microphone-refused-after-five-seconds.md) — `record()`
  (`farhelm-desktop/src/voice.rs:751`) fails a microphone that delivers no audio for five seconds after it starts, while
  `R-2P4J5` and `R-22S1P` give each opening ten minutes.

- [`changed-installation-refusal-claims-no-changes.md`](changed-installation-refusal-claims-no-changes.md) — Exit 75's
  "nothing was changed" (`installation/install.rs:311`) and `R-S32AJ` are inaccurate after a killed install: recovery
  has already deleted leftovers and may have put the previous app back.

- [`stale-update-answer-tests-cannot-fail.md`](stale-update-answer-tests-cannot-fail.md) — Test gap: two updater tests
  (`updater.rs:3991`) say an automatic run clears the user's previous answer when it starts, but something else in each
  scenario clears it, so removing the code would pass (`R-KQ5YV`).

- [`asking-host-marker-test-gap.md`](asking-host-marker-test-gap.md) — Test gap: two tests of `farhelm agent hosts`
  (`agent_listing_real_stack.rs:1712`, `agent_requests.rs:7129`) ask from the local, first-listed host, so always
  marking the first row would pass.

- [`upload-slot-test-never-fills-connection.md`](upload-slot-test-never-fills-connection.md) — Test gap:
  `a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends` (`attachment_uploads.rs:1911`) opens one
  transfer and never tries a ninth, so freeing the slot at commit would pass.

- [`upload-abort-log-untested.md`](upload-abort-log-untested.md) — Test gap:
  `the_transfer_trail_carries_identifiers_and_byte_counts` (`attachment_uploads.rs:2371`) triggers a failed commit, not
  an abort, and looks for leaked content only in events it picked by message.

- [`impersonation-test-ignores-forwarding.md`](impersonation-test-ignores-forwarding.md) — Test gap:
  `a_peer_may_not_ask_as_another_session` (`agent_relay.rs:679`) checks only the error, so relaying another session's
  request to the helm before refusing it would pass.

- [`codex-nested-pending-clear-test-gap.md`](codex-nested-pending-clear-test-gap.md) — Test gap: while a cleared Codex
  conversation is pending, `codex_identity.rs:1181` sends a nested report that is invalid anyway and never compares the
  binding, so a takeover would pass.

- [`download-abort-untested.md`](download-abort-untested.md) — Test gap:
  `paused_download_allows_control_and_abort_allows_a_fresh_read` (`file_downloads.rs:118`) only shows that a second
  download can start, which works even if the first never stopped.

- [`codex-mismatch-withdrawal-untested.md`](codex-mismatch-withdrawal-untested.md) — Test gap: `codex_identity.rs:1494`
  says a different saved conversation withdraws Resume silently, but checks only the silence (`R-816JY`, `R-GPBTV`).

- [`cancelled-relay-channel-test-masks-reuse.md`](cancelled-relay-channel-test-masks-reuse.md) — Test gap:
  `cancelled_tcp_channel_cannot_become_a_file_or_terminal_stream` (`tcp_relays.rs:307`) downloads a missing file, which
  is refused the same way and masks the upload and attach cases (`R-4B8XT`).

- [`drift-refusal-after-turn-could-not-run.md`](drift-refusal-after-turn-could-not-run.md) — Maintainer tooling: the
  Codex base probes (`drift/base.rs:347`) and the hooks-off half of `capture_timing_hooks.rs` pass `turned=false`, so a
  refusal after a successful turn is not reported as FAILED.

- [`codex-retirement-notice-read-as-composer.md`](codex-retirement-notice-read-as-composer.md) — Maintainer tooling: the
  Codex cue list (`drift/mod.rs:226`) counts the model retirement notice as ready, so most cases type into it, or one
  mode passes, instead of reporting COULD NOT RUN.

- [`drift-stops-agent-mid-turn.md`](drift-stops-agent-mid-turn.md) — Maintainer tooling: the rotation,
  named-conversation, initial-prompt and permission-mode cases skip `wait_until_settled` before Stop
  (`conversation_rotation.rs:1209`), so Codex can resume as interrupted.

- [`goose-permission-drift-unverified.md`](goose-permission-drift-unverified.md) — Maintainer tooling: `check_mode`
  (`drift/permission_modes.rs:125`) compares only Farhelm's own launch words, so Goose's approve, smart approve and chat
  modes read as confirmed even if Goose ignored `GOOSE_MODE`.

- [`new-permission-mode-guard-test-gap.md`](new-permission-mode-guard-test-gap.md) — Test gap:
  `permission_modes_cover_agents_with_permission_choices` (`drift/permission_modes.rs:400`) never walks the offered
  permissions, so an agent can gain a mode without a drift case.

- [`claude-bypass-question-typed-into.md`](claude-bypass-question-typed-into.md) — Unverified, maintainer tooling:
  `drift/subagent_rejection.rs:1062` starts Claude without permission checks and would take a first-run bypass question
  for the composer, so a typed digit could accept it.

- [`codex-trust-drift-outside-git.md`](codex-trust-drift-outside-git.md) — Maintainer tooling, unverified:
  `drift/workspace_trust.rs:41` runs trusted Codex in a plain directory, while `screen_status.rs:192-194` says Codex
  asks only about a git repository; one of the two is wrong.

- [`codex-status-drift-answers-model-menu.md`](codex-status-drift-answers-model-menu.md) — Maintainer tooling: when the
  reworded `/model` menu reads as Idle, `Session::submit` (`drift/screen_status.rs:740`) presses Enter up to five more
  times, picking a model and hiding the misread menu.

- [`mouse-mode-forwarding-untested.md`](mouse-mode-forwarding-untested.md) — Test gap: the mapping in `terminal_state`
  (`grid_output.rs:541`) could swap mouse modes or always send Off unnoticed; the `mouse-modes` fixture written for it
  is unused.

- [`agent-relay-fixture-unused.md`](agent-relay-fixture-unused.md) — Spec text and fixture: no test runs the fake
  agent's `agent-relay` script (`fake_agent.rs:539`), which `R-1W173` calls the relay tests' only stand-in.

- [`restart-seed-wait-untested.md`](restart-seed-wait-untested.md) — Test gap: `R-E956A` cites two tests
  (`host_relaunches.rs:1786` and a direct `history_seed` call), but neither depends on the wait in `restart_seed`, nor
  on its five-second bound.

- [`delete-unreadable-host-record-untested.md`](delete-unreadable-host-record-untested.md) — Test gap: `R-M9NRD` says
  Delete must refuse on an unreadable launch record, but its tests cover only decoding and direct agents, not the
  terminal and tab branch (`session_hosts.rs:437`).

- [`damaged-tab-close-advice-cannot-work.md`](damaged-tab-close-advice-cannot-work.md) — Close of a tab with an
  unreadable launch record, or whose socket serves another session's host, says "deleting the session ends it"
  (`core/host_tabs.rs:1018`), but every Delete refuses; `R-06A3M` repeats it.

- [`tab-input-duplicate-delivery-test-gap.md`](tab-input-duplicate-delivery-test-gap.md) — Test gap:
  `input_reaches_only_the_terminal_it_was_sent_to` (`terminal_tabs.rs:1456`) looks in the agent's transcript for the
  command's output, never its text, so duplicated input would pass.

- [`tab-delete-race-tests-miss-hosts.md`](tab-delete-race-tests-miss-hosts.md) — Test gap: the open-tab and close-tab
  versus Delete race tests (`tab_lifecycle_edges.rs:711`) scan only marked processes, and terminal hosts carry no marker
  (`R-DCQ1C`), so an orphaned host would pass.

- [`displaced-client-input-test-gap.md`](displaced-client-input-test-gap.md) — Test gap: three takeover tests
  (`session_lifecycle.rs:389`, `:2045`, `:2089`) type through a client that already dropped the channel, so nothing
  reaches the supervisor's ownership check; direct agents likewise.

- [`displaced-client-resize-test-gap.md`](displaced-client-resize-test-gap.md) — Test gap: in
  `session_lifecycle.rs:1643` and `:1693` the old client has detached before its resize arrives, so the ownership check
  is never reached; `R-0BN45` cites one as proof.

- [`process-tree-tests-pass-on-hangup.md`](process-tree-tests-pass-on-hangup.md) — Test evidence: the Stop, Delete and
  wrapper process-tree tests (`session_lifecycle.rs:3723`, `:3037`, `wrapper_launch.rs:830`) use children the terminal
  hangup ends anyway; four rules cite two of them.

- [`startup-failure-excerpt-check-inert.md`](startup-failure-excerpt-check-inert.md) — Test gap: the last step of
  `an_unscoped_login_shell_startup_failure_classifies_as_error` (`session_lifecycle.rs:5106`) rereads a stored value
  that nothing in between could change.

- [`default-launch-flag-test-misses-bypass.md`](default-launch-flag-test-misses-bypass.md) — Test gap:
  `structured_launches.rs:1112` does not look for `--dangerously-skip-permissions` (Claude, Antigravity), Codex's `-m`
  or Muse's `--reasoning-effort`.

- [`structured-launch-test-never-restarts.md`](structured-launch-test-never-restarts.md) — Test gap:
  `structured_launches.rs:1078` only sees refused Restarts, so no test found covers a restart that keeps a stored model,
  effort or permission choice for Muse, Grok Build or Antigravity.

- [`omp-permission-test-checks-helper.md`](omp-permission-test-checks-helper.md) — Test evidence:
  `omp_approval_mode_witness_rejects_wrong_shapes` (`structured_launches.rs:2908`), cited by `R-Z7D9B`, never runs
  launch code and expects `yolo` as the default where the product uses `write`.

- [`restart-with-refusal-liveness-untested.md`](restart-with-refusal-liveness-untested.md) — Test gap:
  `assert_restart_with_refused` (`restart_with_resume.rs:588`) never checks process, status or generation, though
  `R-8J5JV` cites it for refusing "before anything is stopped".

- [`reboot-retry-identity-unchecked.md`](reboot-retry-identity-unchecked.md) — Test gap: `create_idempotency.rs:868`
  checks only that one live session exists, so a retry that replaced the listed session, and lost a name the user gave
  it, would pass.

- [`ambient-tab-marker-test-inert.md`](ambient-tab-marker-test-inert.md) — Test gap: `marker_model.rs`'s agent never
  carries the outer tab's marker its test is about, because the launch removes it; the wrapper Stop test in
  `wrapper_launch.rs` cannot tell the process walk from the marker scan.

- [`exit-code-classification-untested.md`](exit-code-classification-untested.md) — Test gap:
  `launch_sentinel_error_status.rs:226` lists sessions without reconciling, so nothing checks that a program exiting
  with 126 is not recorded as a failed launch; three rules cite the test.

- [`stop-annotation-race-test-inert.md`](stop-annotation-race-test-inert.md) — Test: `boot_id_durable_outcome.rs:594`
  races Stop against listings, which no longer record exits; other tests cover the behavior, but `R-V9P78` cites this
  one.

- [`tab-marker-scrub-untested.md`](tab-marker-scrub-untested.md) — Test evidence: `R-17VA6` cites `marker_model.rs:152`
  and a `procs.rs` test that never call shipped launch code; no test was found that a tab drops `FARHELM_AGENT_ID`.

- [`restart-annotation-test-never-records-exit.md`](restart-annotation-test-never-records-exit.md) — Test gap:
  `restart_under_concurrency.rs:490` never reconciles after the second run ends, so its last check cannot catch an old
  annotation coming back; store unit tests cover the pieces.

- [`vanished-directory-restart-liveness-untested.md`](vanished-directory-restart-liveness-untested.md) — Test gap: both
  tests of a Restart refused because the folder vanished or was repointed (`restart_with_resume.rs:1083`,
  `restart_under_concurrency.rs`) stop the agent first, so checking too late would pass.

- [`reboot-launch-error-test-outdated.md`](reboot-launch-error-test-outdated.md) — Test and comments:
  `launch_sentinel_error_status.rs:182` says an Interrupted row can never be reclassified, but the same startup now
  corrects it; two code comments repeat the outdated claim.

- [`cosmic-paste-skips-files-with-brackets.md`](cosmic-paste-skips-files-with-brackets.md) — On Wayland,
  `local_file_uri` (gpui_platform_linux `clipboard.rs:577`) rejects `[ ] ^ |` in file addresses, so files copied in
  COSMIC Files with such names are left out of a paste silently; dropping them works.

- [`cleared-scrollback-moves-selection.md`](cleared-scrollback-moves-selection.md) — After `CSI 3 J`, or an attach with
  no scrollback, the client numbers the screen from 0 (`farhelm-grid-model/src/lib.rs:485`), so the first scroll moves
  or drops a selection and copying takes the wrong text.

- [`dot-lookalikes-missing-from-table.md`](dot-lookalikes-missing-from-table.md) — `lookalike()`
  (`link_claims/fold.rs:55`) knows four characters that look like a full stop but not others such as U+A4F8, so a site
  name written with one of them names no address and gets no warning (`R-S42ZX`).

- [`long-wrapped-address-opens-cut-short.md`](long-wrapped-address-opens-cut-short.md) — `url_window`
  (`farhelm-grid-model/src/links.rs:525`) reads about 2,048 characters either way, so a longer wrapped address opens as
  a prefix, or as a nested `https://` address, depending on the row clicked.

- [`trailing-colon-blocks-file-link.md`](trailing-colon-blocks-file-link.md) — `path_tokens`
  (`farhelm-grid-model/src/paths.rs:155`) keeps the location in the path when a colon follows it, so files in gcc, clang
  and grep style output (`src/a.c:12:5: error`) never become links (`R-N67K8`).

- [`two-long-paths-joined-as-one.md`](two-long-paths-joined-as-one.md) — `cut_path_link`
  (`farhelm-grid-model/src/paths.rs:503`) joins two long paths on consecutive rows into one that does not exist, so
  neither links; exactly two rows of `git diff --name-only` output can hit it (`R-1TGWM`).

- [`parenthesis-cuts-printed-address.md`](parenthesis-cuts-printed-address.md) — `URLS`
  (`farhelm-grid-model/src/links.rs:21`) ends a printed address at `(`, `)`, `!`, `*` or `'`, so clicking a Wikipedia
  address such as `.../Rust_(programming_language)` opens `.../Rust_` instead.

- [`bold-markdown-address-keeps-asterisk.md`](bold-markdown-address-keeps-asterisk.md) — The last character class of
  `URLS` (`farhelm-grid-model/src/links.rs:23`) allows `*`, so clicking `**https://example.test/a**` opens `.../a*`, and
  a bold `http://localhost:5173` is not a link.

- [`mac-ctrl-option-enter-not-sent.md`](mac-ctrl-option-enter-not-sent.md) — On macOS the Ctrl+Alt text rule
  (`farhelm-input-mapping/src/keys.rs:175`) also catches named keys, so Ctrl+Option+Enter and Ctrl+Option+Tab are not
  sent to the program, though the pinned key table sends them.

- [`alt-symbols-wrong-on-non-us-layouts.md`](alt-symbols-wrong-on-non-us-layouts.md) — `map_key`
  (`farhelm-input-mapping/src/keys.rs:156`) pairs a US key code with the real Shift state, so on a French Linux layout
  Alt+1 sends Alt+! and Alt+& sends Alt+7 (`R-CAP7W`).

- [`ctrl-slash-sends-nothing.md`](ctrl-slash-sends-nothing.md) — Ctrl+/ is passed over
  (`farhelm-input-mapping/src/keys.rs:446`), so the undo character common terminals send never arrives; on Linux
  `R-Y5AV7` also gives Ctrl+_ to text size, so neither undo chord works.

- [`wheel-notch-scrolls-history-threefold.md`](wheel-notch-scrolls-history-threefold.md) — `wheel_pixels`
  (`farhelm-input-mapping/src/pointer.rs:214`) takes one line as one notch, but GPUI on Linux sends three lines per
  notch, so the wheel moves history 150 pixels instead of 50 and Alt+wheel 750.

- [`agent-host-remove-card-words-differ.md`](agent-host-remove-card-words-differ.md) — An agent's host remove card words
  the consequence differently from the app's Remove question, although `R-H5QRN` says it repeats that question's words
  (`approvals/model.rs:1209`).

- [`stale-tunnel-busy-line-hides-refusal.md`](stale-tunnel-busy-line-hides-refusal.md) — After a second Tunnel and open
  press, the card keeps saying that another tunnel action is in progress, and that line hides the reason if the card's
  own answer is then refused (`approvals/region.rs:310`; `R-0GZCQ`).

- [`approval-refusal-reason-below-fold.md`](approval-refusal-reason-below-fold.md) — On a tall approval card a refused
  answer's reason is drawn at the end of the scrolling body, out of sight, and nothing scrolls to it
  (`approvals/card.rs:158`; `R-J5RH7`; heights estimated).

- [`agent-restart-card-omits-fresh-start.md`](agent-restart-card-omits-fresh-start.md) — An agent's Restart card for
  Claude shows only the resume command, but Allow runs the start command and a new conversation when the transcript is
  missing (`approvals/model.rs:821`; `R-6CE4M`).

- [`review-host-double-click-advises-denying.md`](review-host-double-click-advises-denying.md) — A second press on
  Review host… tells the user to close the open Add host dialog and try again, but that dialog is the request's own and
  closing it denies the request (`approvals/region.rs:369`).

- [`disabled-checkbox-test-presses-cancel-out.md`](disabled-checkbox-test-presses-cancel-out.md) — Test gap: the
  disabled-checkbox test presses twice and checks once, so two wrong toggles cancel out and it passes with `disabled`
  broken (`components/tests/checkbox.rs:113`).

- [`suspended-card-golden-readiness-check-inert.md`](suspended-card-golden-readiness-check-inert.md) — Test harness:
  `session_pane_unready` waits for an enabled Resume by reading a `disabled` field nothing ever sets, so an early frame
  passes (`goldens/session_pane.rs:308`).

- [`settings-token-clear-warning-silent.md`](settings-token-clear-warning-silent.md) — Two Settings lines are bare text
  for screen readers: that changing the alert server clears the saved token, and why a credential's Delete is
  unavailable (`settings/ntfy.rs:1293`, `credentials/editor.rs:543`; `R-R6TZG`).

- [`launcher-failure-text-not-keyboard-scrollable.md`](launcher-failure-text-not-keyboard-scrollable.md) — A long launch
  failure in New session shows its first lines in a small scrolling area that the keyboard cannot reach
  (`launcher/view.rs:3348`; `R-A06TZ`; overflow estimated).

- [`unavailable-menu-item-shows-no-focus.md`](unavailable-menu-item-shows-no-focus.md) — An unavailable menu item that
  has focus shows neither the highlight nor the focus ring, so a keyboard user loses their place in the menu
  (`components/menu_item.rs:277`; `R-QA2VK`, `R-TB8SP` accepts only the fill).

- [`unavailable-controls-read-as-available.md`](unavailable-controls-read-as-available.md) — No shared control marks
  itself disabled for assistive technology, so greyed-out buttons, menu items, checkboxes and selects read as usable
  (`components/menu_item.rs:278`, `button.rs:1137`, `select.rs:534`).

- [`menu-help-never-reaches-screen-readers.md`](menu-help-never-reaches-screen-readers.md) — Menu items don't expose
  their hover help, so a screen reader isn't told why a host's Suspend or Resume is off, or that Adopt clears its
  credentials and tunnels (`components/menu_item.rs:441`; `R-R6TZG`).

- [`launcher-tab-strip-rule-stale.md`](launcher-tab-strip-rule-stale.md) — Spec text: `R-XBXJ6` says the launcher draws
  its own Agent/Command tab strip, but the code uses the shared `TabStrip`, and the rule's cited test covers a stand-in
  tab (`components/CONTRACT.md:422`).

- [`question-consequences-silent-to-screen-readers.md`](question-consequences-silent-to-screen-readers.md) — The line
  under a dialog's title (`components/dialog.rs:453`) and a failed answer's reason in the app's own words (`reason` in
  `prompt.rs`) are bare text, so a screen reader doesn't get them (`R-R6TZG`).

- [`template-hint-and-loading-lines-silent.md`](template-hint-and-loading-lines-silent.md) — The Templates dialog's
  shortcut hint and the recipes, credentials and credential-picker loading lines are statuses with no text for screen
  readers (`templates/dialog.rs:1457`; `R-R6TZG`).

- [`reconnect-card-details-silent.md`](reconnect-card-details-silent.md) — A dropped session's reconnect card exposes
  its heading but not that it retries by itself, the attempt count or the wait; 'Loading sessions…' lines are silent too
  (`terminal/chrome.rs:289`; `R-R6TZG`).

- [`quick-launch-pill-silent-to-screen-readers.md`](quick-launch-pill-silent-to-screen-readers.md) — The quick-launch
  sequence pill gives screen readers an empty status: not the queued templates, the typed word, an unbound key or which
  keys work (`components/sequence_pill.rs:238`; `R-R6TZG`).

- [`focus-help-stays-after-empty-space-press.md`](focus-help-stays-after-empty-space-press.md) — In dialogs that keep
  focus on an empty-space click, that click leaves the focused control's help card up, though a press should put it away
  (`layers/tooltip.rs:622`; `R-MJM9P`, `R-QA2VK`).

- [`block-selection-with-empty-top-row-ignored.md`](block-selection-with-empty-top-row-ignored.md) — A block selection
  whose top row is empty counts as no selection, so Cmd+X in the launcher's prompt starts a template sequence and Ctrl+C
  in an agent's editor clears the draft (`components/text_input.rs:557`; `R-NJ651`).

- [`recipe-tunnel-access-warning-silent.md`](recipe-tunnel-access-warning-silent.md) — The recipe editor's sentence that
  anything inside the sandbox, agents included, can use its tunnels is bare text for screen readers; Host settings
  exposes the same warning (`settings/recipes/editor.rs:1300`; `R-R6TZG`).

- [`ctrl-insert-interrupts-direct-agent.md`](ctrl-insert-interrupts-direct-agent.md) — On Linux, Ctrl+Insert (the other
  Copy key) with nothing selected acts like Ctrl+C in a direct agent's editor: it clears the draft or interrupts the
  turn (`components/text_input.rs:1378`; `R-DBDAA`).

- [`permission-warning-ending-moves-focus.md`](permission-warning-ending-moves-focus.md) — When the launcher's red
  permission warning appears or goes, the focused permission choice loses focus, and a template shortcut then sends
  focus to the search box (`launcher/view/escalation.rs:291`; `R-ESBSE`).

- [`catch-up-shape-breaches-untested.md`](catch-up-shape-breaches-untested.md) — Test gap: `R-48NJ4` makes a second
  snapshot and a replay marker before the snapshot faults (`direct_agent/view.rs:2954`, `:3427`), but tests cover only
  an event before the snapshot.

- [`late-paste-test-leaves-read-unanswered.md`](late-paste-test-leaves-read-unanswered.md) — Test gap:
  `a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept` (`direct_agent/tests.rs:12979`) never
  counts the second clipboard read, so its 'left the editor' step cannot fail.

- [`enter-on-closing-choice-menu-sends-command.md`](enter-on-closing-choice-menu-sends-command.md) — When the agent
  offers a Tab-completed command again, the deferred menu close (`direct_agent/view.rs:9486`) lets Enter over the
  still-shown model choice send that command (`R-51AQN`; `R-XRNS6` may accept it).

- [`enter-follows-unshown-menu-visibility.md`](enter-follows-unshown-menu-visibility.md) — `slash_shown_open`
  (`direct_agent/view.rs:4879`) uses the last drawn frame, so in a window below the minimum size Enter can run `/clear`
  with no menu shown, or send the fragment with the menu shown.

- [`recording-clock-test-misses-second-clock.md`](recording-clock-test-misses-second-clock.md) — Test gap:
  `a_recording_beside_reply_ages_shares_the_one_second_clock` (`direct_agent/tests.rs:30114`) counts only the view's
  clock handles, not a second one held by the recording.

- [`thought-fold-moves-after-reattach.md`](thought-fold-moves-after-reattach.md) — Thoughts are keyed by turn and
  ordinal (`direct_agent/transcript.rs:1055`), so refused input that split a thought, or a snapshot cut inside a turn,
  moves an opened thought's fold to another thought (`R-W4Y0S`).

- [`refused-input-splits-streaming-reply.md`](refused-input-splits-streaming-reply.md) — A live refusal notice
  (`direct_agent/transcript.rs:1262`) splits the reply still streaming, so an open code block is forgotten and the text
  after it is drawn as code until a reconnect.

- [`between-turns-call-runs-after-agent-end.md`](between-turns-call-runs-after-agent-end.md) — `on_end`
  (`crates/farhelm-supervisor/src/direct_agent/acp.rs:5113`) cancels running calls only with a turn open, so a call
  started between turns still reads `running` after the agent ended (route `likely`).

- [`double-backtick-code-loses-backticks.md`](double-backtick-code-loses-backticks.md) — `transcript::inline`
  (`direct_agent/transcript.rs:2985`) pairs backticks singly, so code in double backticks loses the backticks inside it
  and a shown or copied command changes meaning.

- [`overtaken-prompt-shows-turn-complete.md`](overtaken-prompt-shows-turn-complete.md) — A mid-turn prompt ends the open
  turn as finished (`acp.rs:3315`), so a prompt overtaken before the agent reacted shows `Turn complete · 0s`
  (`direct_agent/transcript.rs:1955`) though work on it goes on.

- [`narrow-heading-test-skips-unfinished-count.md`](narrow-heading-test-skips-unfinished-count.md) — Test gap:
  `a_narrow_heading_keeps_its_failures_and_copies_everything` (`direct_agent/tests/work.rs:836`) skips the trailing
  text, so dropping `N unfinished` first would pass (`R-F20D9`).

- [`notice-mid-thought-ends-thinking-label.md`](notice-mid-thought-ends-thinking-label.md) — `Transcript::work`
  (`direct_agent/transcript/work.rs:359`) counts a notice as newer activity, so the heading says `Thinking details`
  while the activity line still says `Thinking` (`R-F20D9`).

- [`indented-reply-table-stays-raw.md`](indented-reply-table-stays-raw.md) — `table.rs` (`direct_agent/table.rs:240`)
  refuses a table indented four or more columns as code, though the transcript draws those lines as prose, so tables in
  nested lists stay raw pipes (`R-PW8TS`).

- [`table-pan-wiring-untested.md`](table-pan-wiring-untested.md) — Test gap: no view-level test sends Shift, a touch
  phase or a pointer move to table panning (`direct_agent/view.rs:7677`, `:9244`), so that wiring could break unnoticed
  (`R-PW8TS`).

- [`key-press-helper-self-test-cannot-fail.md`](key-press-helper-self-test-cannot-fail.md) — Test gap:
  `self_tests::keys_checks` (`test_support.rs:1722`) panics in the check that `show_next_frame` makes before any key is
  sent, so `keys` could lose its own check unnoticed.

- [`experimental-badge-highlight-not-pictured.md`](experimental-badge-highlight-not-pictured.md) — Test gap: the
  experimental-agent launcher scenes (`goldens/launcher.rs:879`) claim to pin the inverse badge on a marked or
  highlighted row, but never highlight one.

- [`flags-block-and-divider-ring-not-pictured.md`](flags-block-and-divider-ring-not-pictured.md) — Test gap:
  `CustomFlags` (`components/custom_flags.rs:26`) and the divider's focus ring (`components/divider.rs:229`) have no
  golden, although `R-ZXHK1` says every component has one.

- [`host-retry-can-send-deletion.md`](host-retry-can-send-deletion.md) — `remedies::retry` (`hosts/remedies.rs:180`)
  picks reconnect or delete-again from live state at the press, so Retry on a sandbox or container can send the one the
  menu did not name (`R-DT3YT`; `R-NX2GG` may accept it).

- [`host-phase-words-test-omits-sign-in.md`](host-phase-words-test-omits-sign-in.md) — Test gap:
  `every_phase_has_its_words_and_tone` (`hosts/identity/phase/tests.rs:47`) claims every phase but has no case for a
  host that needs or waits for SSH sign-in.

- [`sandbox-identity-advice-names-ssh-settings.md`](sandbox-identity-advice-names-ssh-settings.md) — `remedy()`
  (`hosts/identity/phase.rs:669`) ignores the host kind, so a sandbox or container with a changed identity is told to
  edit an SSH destination it does not have and to expect credential and tunnel resets that do not apply.

- [`duplicate-host-advice-removes-local-host.md`](duplicate-host-advice-removes-local-host.md) — An SSH entry that
  reaches this machine reads Duplicate and advises 'Remove Local (this machine)' (`hosts/identity/phase.rs:712`), which
  has no Remove, and does not mention removing the new entry (`R-JWFRY` needs an exception).

- [`host-menu-items-move-under-click.md`](host-menu-items-move-under-click.md) — An open host menu rereads its commands
  on every draw (`hosts/menu.rs:311`), so items move as the host changes and a click aimed at Settings can start Update,
  which asks nothing.

- [`slow-machine-deletion-reported-as-refused.md`](slow-machine-deletion-reported-as-refused.md) — A Delete sandbox or
  container still running after 20 seconds is shown as "Couldn't remove this host" with a "Keep this host" Cancel
  (`hosts/remove.rs:399`), though the deletion goes on (`R-KJ5VF`).

- [`host-switch-refusal-after-settings-close.md`](host-switch-refusal-after-settings-close.md) — A host switch or
  Tailscale change refused after Host settings closed is reported only in the Hosts view, which may be closed
  (`hosts/settings.rs:1128`), so the user believes it took effect (`R-0GZCQ` against `R-VJ0D4`).

- [`commands-permission-help-untested.md`](commands-permission-help-untested.md) — Test gap:
  `each_permissions_help_follows_its_switch` (`hosts/settings/tests.rs:1532`) never checks the help of 'Run farhelm
  commands without asking', so swapping its on and off texts would pass.

- [`always-update-rule-describes-missing-save.md`](always-update-rule-describes-missing-save.md) — Spec text: `R-4NQ49`
  (`CONTRACT/hosts-ui.md:785`) says Always update uses Settings' optimistic save, newest-choice rollback and corrective
  read; none of these exists, and `R-898GY` rules them out.

- [`confirmed-uninstall-dropped-by-quick-launch.md`](confirmed-uninstall-dropped-by-quick-launch.md) — A quick launch
  still preparing can start under an open Uninstall question; confirming then closes it and uninstalls nothing
  (`hosts/uninstall.rs:356`), with the reason only in the closed Hosts panel (`R-0GZCQ`).

- [`add-host-hides-take-over-remedy.md`](add-host-hides-take-over-remedy.md) — If the user presses anything while Add
  host checks a host owned by another Farhelm, the dialog says only that it is managed elsewhere (`hosts/add.rs:1258`),
  not that pressing Add again offers Take over (`R-0GZCQ`).

- [`unread-host-list-claims-zero-hosts.md`](unread-host-list-claims-zero-hosts.md) — When the first read of the host
  list fails, the Hosts heading still shows '0' and is named '0 hosts' beside the error (`hosts.rs:552`), though the
  number is unknown.

- [`cancelled-add-host-install-untested.md`](cancelled-add-host-install-untested.md) — Test gap: with 'Set up new hosts
  without asking' on, nothing tests that closing Add host during its check stops the install; the late-plan test
  (`hosts/add/tests.rs:868`) passes for another reason.

- [`closed-add-host-probe-test-reads-early.md`](closed-add-host-probe-test-reads-early.md) — Test gap:
  `escape_and_cancel_close_the_dialog_while_a_probe_is_out` (`hosts/add/tests.rs:838`) reads the in-flight check before
  closing, so it passes even if closing cancels it.

- [`cancelled-sandbox-creation-untested.md`](cancelled-sandbox-creation-untested.md) — Test gap: with 'Create Tensorlake
  sandboxes without asking' on, nothing tests that closing Add host during Continue's check stops the billed creation
  (`hosts/add/tensorlake_tests.rs:1528`).

- [`setup-question-outlives-removed-host.md`](setup-question-outlives-removed-host.md) — The setup question for an
  existing host passes no subject (`hosts/setup.rs:341`), so it stays after the host is removed, and pressing Set up
  closes it with nothing done and no message anywhere (`R-2805S`).

- [`step-explanation-rules-contradict.md`](step-explanation-rules-contradict.md) — Spec text: `R-CM77P` wants every
  step's explanation on the progress card, while `R-EZSBF` and `R-38S1R` say only the snapshot step's enters live
  progress; the code sends all of them.

- [`progress-rule-cites-removed-check.md`](progress-rule-cites-removed-check.md) — Spec text: the `R-EZSBF` summary
  (`hosts/INTERNALS.md:15`) ends with 'its displayed geometry counts in movement equality', a check that nothing
  implements any more.

- [`guarded-answer-launches-in-unseen-checkout-folder.md`](guarded-answer-launches-in-unseen-checkout-folder.md) — The
  guarded answer to the launcher's YOLO question launches an unnamed managed checkout on any ready preview
  (launcher/view/checkout.rs:479), so it can start in a folder the user never saw (R-3AJV4, R-2FHV4).

- [`failed-checkout-preview-says-wait.md`](failed-checkout-preview-says-wait.md) — launcher/request.rs:465 gives a
  failed checkout preview the same 'Wait for the checkout folder path to load' refusal as a pending one, though nothing
  asks again and there is no Retry (R-0GZCQ).

- [`dropped-checkout-launch-gives-no-reason.md`](dropped-checkout-launch-gives-no-reason.md) — settle_waiting_launch
  (launcher/view/checkout.rs:474) drops a waiting checkout launch without words when the host reconnects, the name moves
  on or a guarded answer's preview fails (R-Q8HQG, R-QHP63, R-12PKE).

- [`second-launch-press-contradicts-answered-launch.md`](second-launch-press-contradicts-answered-launch.md) — press_at
  (launcher/view.rs:1572) does not check for an answered checkout launch still waiting for its preview, so a second
  press shows a refusal while the first still launches, and the session is left unopened.

- [`container-build-status-checks-forever.md`](container-build-status-checks-forever.md) — place_note
  (launcher/view/placement.rs:249) treats a missing recipe row as not arrived yet, so New container shows 'Checking
  build status…' forever when no recipe is chosen or the chosen one is gone.

- [`folder-refusal-mark-survives-reconnect.md`](folder-refusal-mark-survives-reconnect.md) — folder_problem
  (launcher/view/folder_check.rs:203) falls back to the last refused launch's words even when the new connection's check
  answered Ok, so the bad-folder mark outlives the connection R-6F1W6 ties it to.

- [`restart-with-omits-changed-marks.md`](restart-with-omits-changed-marks.md) — The Changed markers in Restart with
  (launcher/view/changed.rs:25) omit the wrapper prefix and custom permission flags, although either edit alone enables
  Restart and is sent (R-RXD4A).

- [`app-switch-wipes-typed-model.md`](app-switch-wipes-typed-model.md) — The launcher's model field treats window
  deactivation as leaving it (launcher/view/model_field.rs:143), so switching apps drops half-typed text and its refusal
  line, and shows a chosen model as blank.

- [`model-list-does-not-reopen.md`](model-list-does-not-reopen.md) — The launcher's model list opens only on focus or
  typing (launcher/view/model_field.rs:143), so after a pick or Escape a click, Down or Up in the still focused field
  does nothing.

- [`leaving-new-environment-leaves-folder-at-home.md`](leaving-new-environment-leaves-folder-at-home.md) — choose_host
  returns early for the host the draft still holds (launcher/draft.rs:1147), so leaving New sandbox or New container
  keeps '\~' instead of the prefilled, typed or cloned folder (R-FB2G4, R-QNDMB).

- [`new-folder-field-shows-hidden-characters-raw.md`](new-folder-field-shows-hidden-characters-raw.md) — Input::spelling
  (launcher/view/shown_text.rs:164) escapes Folder and Name only in Clone, so New's host-supplied folder and Replace
  with's copied name show invisible or reordering characters raw (R-07RYQ).

- [`model-typing-joins-harness-default-label.md`](model-typing-joins-harness-default-label.md) — After Escape or an
  Enter pick the model field keeps focus on its display text (launcher/view/model_field.rs:262), so typing 'opus' yields
  'Harness defaultopus', which Enter stores as the model.

- [`model-refusal-outlives-its-fix.md`](model-refusal-outlives-its-fix.md) — ModelField::error
  (launcher/view/model_field.rs:73) is cleared only inside the field, so choosing the agent it names, a search pick, a
  template or Reset leaves a false line, and Restart with stays refused.

- [`busy-wake-minute-limit-untested.md`](busy-wake-minute-limit-untested.md) — Test gap:
  a_busy_wake_retries_then_fails_on_a_new_suspension (launcher/wake_tests.rs:801) sends one busy reply, so neither the
  one-minute limit nor a Resume finishing elsewhere is tested (R-6J06Y, R-4EK5D).

- [`launch-without-setup-does-nothing-silently.md`](launch-without-setup-does-nothing-silently.md) — continue_launch
  (launcher/view/hook_question.rs:373) clears the Restart setup question and sets no message when the draft can't
  launch, so 'Launch without' does nothing silently (R-Q8HQG).

- [`woken-host-needing-user-told-to-wait.md`](woken-host-needing-user-told-to-wait.md) — A launch wake words every
  blocking host state alike (launcher/launch/wake_state.rs:237), so a host needing Take over, an identity decision or an
  update says only to wait for it to reconnect (R-0GZCQ, R-7H7DZ).

- [`enter-on-hook-agent-chip-never-launches.md`](enter-on-hook-agent-chip-never-launches.md) — Enter on the Grok or
  Antigravity chip (launcher/view/choices.rs:132) starts a setup read that swallows the launch press and is repeated on
  each Enter, so it never launches from there (R-YPHS5).

- [`replace-with-checkout-hint-test-cannot-fail.md`](replace-with-checkout-hint-test-cannot-fail.md) — Test gap:
  replace_with_of_an_unmanaged_source_has_no_checkout_hint (launcher/replace_with_tests.rs:221) uses a fixture whose
  canonical folder differs, so the hint is absent for a managed source too.

- [`permission-undo-leaves-folder-list-filtered.md`](permission-undo-leaves-folder-list-filtered.md) — undo_escalation
  (launcher/view/escalation.rs:171) restores the folder but not the dropdown's filtering flag, so the recent folders
  stay filtered by the untouched prefill (R-ZW3TV); a template's folder has the same effect.

- [`neon-search-agent-choice-untested.md`](neon-search-agent-choice-untested.md) — Test gap: R-5N5HH cites
  launcher/search_tests.rs:167 for `neon` picking Antigravity (TUI) with no agent chosen, but no test there searches a
  borrowed catalog.

- [`history-search-says-no-match-while-unread.md`](history-search-says-no-match-while-unread.md) — empty_message
  (launcher/search.rs:975) has no loading, failed or not-connected case for launch history, so `recent:` and `folder:`
  claim nothing matches when nothing was read (R-PZ31S, R-0GZCQ).

- [`shell-chosen-search-cannot-switch-to-grok.md`](shell-chosen-search-cannot-switch-to-grok.md) — Launcher search
  counts Bash and Zsh as a chosen agent (launcher/search.rs:633), so `grok` becomes a model search that can never match
  and `opus` offers to name the session (R-5N5HH, R-8TXJ4).

- [`effort-word-names-session-while-models-load.md`](effort-word-names-session-while-models-load.md) — With an agent
  chosen and the model list pending or failed, launcher search offers an effort word such as `high` as the session name,
  and `effort:high` warns of no match (launcher/search.rs:867, 973).

- [`refused-side-column-row-silent-on-enter.md`](refused-side-column-row-silent-on-enter.md) — take_start_row
  (launcher/view/search/start.rs:143) drops the reason a side-column row is refused, so Enter on a grayed recent or
  template in Replace with or Restart with is silent (R-NY78N).

- [`refused-search-row-unreadable-on-highlight.md`](refused-search-row-unreadable-on-highlight.md) — typed_choice
  (launcher/view/search/start.rs:618) picks resting inks for a refused row that is drawn with the selection fill, so its
  second line has a calculated contrast of about 1.3 to 1 in light mode.

- [`retired-container-refusal-hidden-on-command-tab.md`](retired-container-refusal-hidden-on-command-tab.md) — The side
  column writes the retired-container refusal to a line only the Agent tab draws (launcher/view/search/start.rs:163,
  view.rs:2290), so on the Command tab the pick does nothing silently (R-TWC9W).

- [`recent-setups-vanish-for-other-spelling.md`](recent-setups-vanish-for-other-spelling.md) — canonical_destination
  (launcher/recents.rs:94) knows only each folder's newest spelling, so \~/project no longer matches setups last used
  under the full path, and a clicked setup drops out of the list (R-7Y3X4).

- [`menu-stays-open-over-scrolled-away-row.md`](menu-stays-open-over-scrolled-away-row.md) — After an open row menu's
  row scrolls out of the list, a press where its hidden button lies runs the control there but leaves the menu open
  (`layers.rs:1642`; `R-RWZ0K`).

- [`screen-reader-focus-escapes-open-dialog.md`](screen-reader-focus-escapes-open-dialog.md) — A screen reader's focus
  request can put the keyboard on a control or terminal behind an open dialog, and nothing in the running app moves it
  back (`focus.rs:975`; `R-KR9GC`, `R-XBPQ5`).

- [`submenu-hover-rule-cites-placement-test.md`](submenu-hover-rule-cites-placement-test.md) — Spec text: `R-PQ8Y1`
  (when a hover may replace a submenu) cites `submenu_help_leaves_the_parent_menu_clear`, a placement test that never
  opens a layer (`layers/CONTRACT.md:495`).

- [`second-press-on-tab-close-stacks-question.md`](second-press-on-tab-close-stacks-question.md) — A double click on a
  shell tab's × opens two identical close questions on top of each other, so one Cancel seems to do nothing
  (`terminal/set.rs:720`).

- [`sidebar-help-covers-open-menu.md`](sidebar-help-covers-open-menu.md) — With a row's menu open beside the sidebar,
  resting the pointer on a row draws its 310-pixel summary card over the menu (`layers/beside.rs:177`; `R-3Q60E`,
  `R-N5WFK`).

- [`transcript-help-gone-after-crossing-link.md`](transcript-help-gone-after-crossing-link.md) — In a direct agent's
  transcript, a line's hover help stops appearing once the pointer has crossed a link in it, as does a wide table
  arrow's after panning to its end and back (`direct_agent/view.rs:7114`; `R-7WYCK`).

- [`recovery-preference-moved-on-test-cannot-fail.md`](recovery-preference-moved-on-test-cannot-fail.md) — Test gap:
  `a_recovery_preference_is_refused_once_the_user_moved_on` draws a frame that ends the preference first, so it passes
  without the `has_moved_on` check (`focus_tests.rs:3327`; `R-RW94D`).

- [`automatic-pick-opens-session-being-deleted.md`](automatic-pick-opens-session-being-deleted.md) —
  `selection::automatic` (`session_list/selection.rs:211`) stops excluding a session once its Delete passed the 20 s
  reply bound, so the list can open a session that is still being deleted, against `R-Y9ZAR`.

- [`stop-confirm-silent-when-filter-hides-row.md`](stop-confirm-silent-when-filter-hides-row.md) — `stop::confirm`
  (`session_list/stop.rs:275`) returns silently when the filtered list no longer holds the session's row, so a confirmed
  Stop closes as if it worked but is never sent (`R-08Z5Q`).

- [`slow-restart-row-spinner-frozen.md`](slow-restart-row-spinner-frozen.md) — `any_spinner` (`session_list.rs:978`)
  asks only for a waiting Replace, not Restart, so a slow Restart's spinner on the sidebar row stands still (`R-N3XXK`).

- [`hidden-row-yolo-question-disables-header.md`](hidden-row-yolo-question-disables-header.md) — `replace_yolo::shown`
  (`session_list/replace_yolo.rs:141`) draws a row's YOLO question only on that row, so hiding the row leaves it nowhere
  while it still disables every action in the open session's header.

- [`replace-yolo-answer-launches-changed-settings.md`](replace-yolo-answer-launches-changed-settings.md) — A plain
  Replace's YOLO answers (`session_list/replace_yolo.rs:212`) resend with consent whatever launch the source has by
  then, for example after a Restart with that outlived its 20 s reply; only the guarded answer checks.

- [`new-terminal-during-yolo-question-drops-replace.md`](new-terminal-during-yolo-question-drops-replace.md) — New
  terminal (`terminal/set.rs:2072`) ignores the inline YOLO question that `R-DEXZZ` says must block it; answering while
  the tab opens closes the question and drops the Replace with only a debug log.

- [`drag-under-question-drops-confirmed-action.md`](drag-under-question-drops-confirmed-action.md) — A drag released
  under an open question starts a move on the same session, so the confirmed Delete, Stop, Replace or Restart
  (`session_list/delete.rs:398`) or a Rename Save is refused as busy with only a debug log (`R-08Z5Q`).

- [`new-group-dead-end-when-session-gone.md`](new-group-dead-end-when-session-gone.md) — `Subject::NewGroup`
  (`session_list/rename.rs:358`) keeps sending its original list, so one session deleted while the dialog is open makes
  every Create fail without naming it, and the marks are already cleared.

- [`naming-dialog-loses-selection-on-rename.md`](naming-dialog-loses-selection-on-rename.md) — `RenameEditor::pushed`
  (`session_list/rename.rs:445`) puts a pushed title into the untouched quick-launch naming dialog without selecting it
  again, so typing adds to the name instead of replacing it (`R-GSGD4`).

- [`bulk-delete-omits-sessions-sharing-environment.md`](bulk-delete-omits-sessions-sharing-environment.md) — `drawn`
  (`session_list/bulk.rs:1580`) leaves out every marked session but the first in an unreachable sandbox or container,
  though `R-MVW5B` wants one row per target; a test pins the omission.

- [`marked-group-move-leaves-hidden-rows-behind.md`](marked-group-move-leaves-hidden-rows-behind.md) —
  `MarkedMoves::advance` (`session_list/groups.rs:582`) treats a row hidden by a filter as if it needed no move, so a
  marked move to a group silently leaves it behind (`R-7VQSH`).

- [`shared-environment-delete-refusal-on-one-row.md`](shared-environment-delete-refusal-on-one-row.md) — `run_batch`
  (`session_list/bulk.rs:1190`) sends one whole-environment Delete for several marked sessions, so a refusal shows on
  the first row only while the others silently lose their marks (`R-87FAP`).

- [`opening-hosts-cancels-marked-suspend-silently.md`](opening-hosts-cancels-marked-suspend-silently.md) — `still_shown`
  (`session_list/bulk_environment.rs:405`) clears every row when Hosts opens or the listing fails during the activity
  check, so a marked Suspend ends with no line on any row (`R-BTHWQ`).

- [`required-update-consequence-not-accessible.md`](required-update-consequence-not-accessible.md) — `identity_line`
  (`session_list/attention.rs:1070`) draws 'Sessions stay unreachable until this host is updated.' with no role or name,
  so screen readers never get it (`R-R6TZG`).

- [`attention-rule-lists-unrecognized-omits-ownership.md`](attention-rule-lists-unrecognized-omits-ownership.md) — Spec
  text and test gap: `R-JPHQX` (`CONTRACT/hosts-ui.md:673`) lists 'Unrecognized', which no longer exists, and omits
  'Managed by another Farhelm', which the attention list shows and no test there covers.

- [`cut-session-list-wording-differs-from-spec.md`](cut-session-list-wording-differs-from-spec.md) — Spec text:
  `R-39S32` (`CONTRACT/session-list.md:1222`) and `R-CTQCG` promise 'could not read to the end' for a cut list, but
  since #5669 the app says 'list truncated' (`session_list.rs:1497`).

- [`compact-row-hides-failed-environment-delete.md`](compact-row-hides-failed-environment-delete.md) — The compact row
  (`session_list/row.rs:505`) draws only the generic 'Host being deleted' cause, so a failed sandbox or container
  deletion never shows as failed or says to retry in Hosts.

- [`narrow-row-test-cannot-see-age-pushed-out.md`](narrow-row-test-cannot-see-age-pushed-out.md) — Test gap:
  `a_long_title_directory_and_error_stay_inside_the_row_at_the_narrowest_sidebar` (`session_list/row_tests.rs:690`)
  compares clipped bounds, so it passes even when a long title pushes the age out.

- [`manual-unread-erased-by-app-restart.md`](manual-unread-erased-by-app-restart.md) — The memory that keeps a manual
  Mark unread (`session_list.rs:428`) starts empty after an app restart or window reset, so the reopened session is
  marked read again (`R-S6QD9`, `R-91S3P`); two tests pin the reset half.

- [`host-state-cause-test-skips-sign-in-states.md`](host-state-cause-test-skips-sign-in-states.md) — Test gap:
  `each_host_state_names_its_cause` (`session_list/row_tests.rs:409`) omits both sign-in states, `OwnedElsewhere` and
  the open-question override in `status::stale_cause`.

- [`held-escape-after-drag-clears-marks.md`](held-escape-after-drag-clears-marks.md) — `catch_escape`
  (`session_list/pin_drag.rs:994`) cancels a grip drag without arming the held-key guard, so a held Escape's repeats go
  on to clear every mark.

- [`sweep-header-growth-changes-marked-range.md`](sweep-header-growth-changes-marked-range.md) — A Shift sweep is
  re-sampled only when the listed keys change (`session_list.rs:1018`), not when the marked bar pushes rows down, so on
  Linux releasing without moving can change the marked range (shift size unverified).

- [`switcher-search-misses-home-abbreviation.md`](switcher-search-misses-home-abbreviation.md) — The quick switcher
  shows `~/src/app` but matches only the full path (`session_list/quick_switcher.rs:341`), so a query typed with `~`
  finds nothing and offers New.

- [`switcher-launch-rows-silent-while-launcher-busy.md`](switcher-launch-rows-silent-while-launcher-busy.md) — The quick
  switcher's New, template and Quick launch rows (`session_list/quick_switcher.rs:841`) look enabled while the launcher
  is busy, but a pick closes the switcher and does nothing with no reason (`R-0GZCQ`).

- [`quick-launch-row-starts-other-template.md`](quick-launch-row-starts-other-template.md) — The switcher's 'Quick
  launch: name' row (`session_list/quick_switcher.rs:1048`) carries no name to its dispatch, so a mark moved just before
  the press starts the other template (`R-DT3YT`; `R-5NHH8` may accept it).

- [`switcher-hint-says-enter-starts-session.md`](switcher-hint-says-enter-starts-session.md) — The quick switcher's
  drawn hint 'on no match starts a session with that name' (`session_list/quick_switcher.rs:1323`) is wrong: Enter only
  opens New, as `R-C13SA` and its own spoken hint say.

- [`local-host-named-two-ways.md`](local-host-named-two-ways.md) — Restart with (`launcher/view.rs:2141`), the wait
  line, Rename, the unavailable card and the quick switcher draw the helm's raw 'this machine' instead of
  `identity::named`, and a switcher search for `local` misses local hosts.

- [`environment-sessions-show-internal-resource-name.md`](environment-sessions-show-internal-resource-name.md) — The
  quick switcher (`session_list/quick_switcher.rs:1587`), Rename (`rename.rs:708`) and the restart wait line
  (`outcome.rs:377`) show an environment's internal resource name instead of '\<recipe> sandbox' (`R-9V9W1`, `R-G5AX6`).

- [`switcher-template-highlight-moves-on-push.md`](switcher-template-highlight-moves-on-push.md) — The quick switcher's
  `tl:` results keep the highlight as a row position (`session_list/quick_switcher.rs:739`), so a template added or
  removed elsewhere moves it, and Enter, to another template; Cmd+J keeps a name.

- [`cmd-j-choice-lost-after-failed-template-read.md`](cmd-j-choice-lost-after-failed-template-read.md) — The Cmd+J list
  (`session_list/quick_switcher.rs:872`) drops its chosen template while templates are unavailable, then highlights the
  first row, which Enter starts (`R-WN9TW`).

- [`switcher-pick-of-gone-session-is-silent.md`](switcher-pick-of-gone-session-is-silent.md) — `pick`
  (`session_list/quick_switcher.rs:817`) never checks that the session still exists, so picking a deleted one closes the
  switcher, reopens the previous session with no message and can reset the sidebar filters (`R-0GZCQ`).

- [`rail-toggle-saves-opposite-of-label.md`](rail-toggle-saves-opposite-of-label.md) — The rail's Expand/Collapse
  handler (`host_rail/expansion.rs:113`) negates the live state at the press instead of using the drawn label, so it can
  save the opposite (`R-DT3YT`; `R-5NHH8` and `R-NX2GG` may accept it).

- [`rail-tooltip-drops-build-string-isolation.md`](rail-tooltip-drops-build-string-isolation.md) — `state_words`
  (`host_rail/status.rs:93`) flattens a too-new host's build string into app text, losing its text-direction isolation
  in the avatar's tooltip (`R-N9C6S`).

- [`avatar-sign-in-words-hide-connected-phase.md`](avatar-sign-in-words-hide-connected-phase.md) — `state_words`
  (`host_rail/status.rs:69`) lets any open SSH question replace the host's phase, so a connected host with an update
  sign-in pending reads only 'Waiting for sign-in' (`R-CF9KE`).

- [`avatar-marks-test-ignores-sign-in-key.md`](avatar-marks-test-ignores-sign-in-key.md) — Test gap:
  `each_avatar_draws_its_dot_and_names_its_phase` (`host_rail/tests.rs:1778`) claims 'no other mark' but never checks
  the sign-in key; only the opt-in goldens draw it.

- [`one-cpu-shown-as-plural.md`](one-cpu-shown-as-plural.md) — A one-CPU recipe or sandbox is listed as "1 CPUs" in the
  launcher's Recipe list (`environment_ui.rs:1088`) and in Hosts details (`hosts/identity/phase.rs:352`).

- [`right-to-left-row-cut-to-few-characters.md`](right-to-left-row-cut-to-few-characters.md) —
  `HostSentence::folded_title` (`host_text.rs:763`) cuts a right-to-left row at the text index under the right edge, so
  a slightly long Hebrew or Arabic row keeps only its first few characters.

- [`startup-chime-for-old-remote-status.md`](startup-chime-for-old-remote-status.md) — At app start the waiting or
  turn-finished sound plays for remote sessions that changed while the app was closed (`sounds/owner.rs:119`), because
  stale rows count as known history (`R-J5VZS`).

- [`notification-time-called-last-activity.md`](notification-time-called-last-activity.md) — A session's notification
  list labels each entry's full time 'Last activity \<time>' (`notices_bell.rs:636`), although it is when the
  notification was recorded; a test pins the wrong words.

- [`notifications-panel-not-keyboard-scrollable.md`](notifications-panel-not-keyboard-scrollable.md) — The sidebar's
  notifications panel (`rail_notices.rs:597`) has no scroll keys, so a keyboard user can't reach notices without a
  button; closing still marks them read (`R-W4PPP`; `R-R42A3` names only the session bell).

- [`trash-delete-warning-never-clears.md`](trash-delete-warning-never-clears.md) — After a trash delete times out but
  succeeds, the Trash button and dialog keep saying checkouts could not be deleted until the app restarts
  (`trash.rs:701`); no control clears it, nor a refusal for a checkout later cleaned.

- [`trash-help-names-one-freeing-host.md`](trash-help-names-one-freeing-host.md) — While Delete all runs on several
  hosts, the Trash button's help names only the last one whose request is in flight (`trash.rs:428`), because `snapshot`
  keeps a single host (`R-E07VN`).

- [`trash-reading-shown-as-failed-check.md`](trash-reading-shown-as-failed-check.md) — The Trash button's help says some
  hosts 'couldn't be checked' during every read (`trash/listing.rs:556`), so it flips on and off about every 3 seconds
  while a host frees space.

- [`delete-all-repeats-running-trash-removals.md`](delete-all-repeats-running-trash-removals.md) — Trash's Delete all
  counts and resends checkouts already being removed (`trash/listing.rs:457`); one that finishes before the user
  confirms is then reported as 'could not be deleted', and the message stays (`R-3N7MJ`).

- [`delete-all-question-outlives-trash.md`](delete-all-question-outlives-trash.md) — The Trash's global Delete all
  question stays open after its checkouts are gone (`trash/dialog.rs:551`), and confirming it leaves false 'could not be
  deleted' messages (`R-2805S`).

- [`trash-help-cuts-off-failure-sentence.md`](trash-help-cuts-off-failure-sentence.md) — With several hosts freeing
  space, the Trash button's help is cut at 8 lines before its last sentence, that some checkouts could not be deleted
  (`trash/listing.rs:623`; widths estimated).

- [`voice-send-waits-forever-for-microphone.md`](voice-send-waits-forever-for-microphone.md) — After Send, nothing
  bounds the wait for the recorder to close the microphone (`voice/controller.rs:677`); if macOS blocks there, the
  prompt never arrives and nothing says so (the hang itself is unverified).

- [`import-refusal-reason-below-fold.md`](import-refusal-reason-below-fold.md) — In a small window a refused
  configuration import adds its reason below the dialog's fold, so nothing visible changes, yet the answers work again
  (`prompt.rs:1180`; `R-45WFZ`; heights estimated).

- [`restart-with-keeps-recovery-card.md`](restart-with-keeps-recovery-card.md) — The launcher's Restart with…
  (`launcher/launch.rs:830`) never calls `restart_finished`, so the recovery card stays up after a successful restart
  until the host's next listing; a plain Restart clears it at once.

- [`unavailable-card-claims-session-running.md`](unavailable-card-claims-session-running.md) — The unreachable-host card
  (`session_pane/unavailable.rs:296`) says "The session is still running there" for ended or interrupted sessions,
  deleted or missing sandboxes and standalone hosts being deleted.

- [`deletion-failed-card-names-missing-retry.md`](deletion-failed-card-names-missing-retry.md) — After a sandbox or
  container Delete fails, the session's card (`session_pane/unavailable.rs:293`) reuses the Hosts text "Choose Retry",
  but it has no Retry and doesn't mention Hosts (`R-4S0RT`).

- [`held-interaction-signal-drop-untested.md`](held-interaction-signal-drop-untested.md) — Test gap:
  `the_interaction_signal_is_throttled_but_not_lost` (`session_pane/interaction_tests.rs:159`) keeps the session
  waiting, so removing the check that drops the signal (`R-11XY6`) fails nothing.

- [`ssh-destination-shown-behind-alias.md`](ssh-destination-shown-behind-alias.md) — An aliased host's real SSH
  destination shows on the session card (`unavailable.rs:240`) and in refusals to agents, from `skew_remediation`
  (`manager.rs:7891`) and dial errors, against `R-SD8RV`.

- [`parked-session-waits-out-reconnect.md`](parked-session-waits-out-reconnect.md) — `SessionPane::sync`
  (`session_pane.rs:633`) nudges only the open session when its host returns, so a parked direct-agent session, and the
  same one reopened, waits out a retry of up to 30 seconds (`R-58N4A`).

- [`unavailable-card-tests-skip-host-states.md`](unavailable-card-tests-skip-host-states.md) — Test gap:
  `the_cards_words_name_the_cause_the_remedy_and_the_evidence` (`session_pane/unavailable_tests.rs:914`) claims every
  cause but skips five host states and three evidence lines.

- [`late-tab-closed-by-open-delete-question.md`](late-tab-closed-by-open-delete-question.md) — Delete after a question
  that named open tabs is sent without a tab guard (`session_list/delete.rs:376`), so a tab that finishes opening behind
  the question is closed unnamed (`R-7KJS4` calls it an accepted gap without a reason).

- [`voice-blur-and-tab-switch-untested.md`](voice-blur-and-tab-switch-untested.md) — Test gap: the tests for ending
  dictation on window blur (`session_pane/tests.rs:3233`, `:4278`) call `controller::blur` directly, and no test covers
  a live recording on a switch to a shell tab (`R-2P4J5`).

- [`spare-help-overstates-discard.md`](spare-help-overstates-discard.md) — The ready-checkout switch's help
  (`settings/checkouts.rs:50`) says any cached clone goes with the next checkout on a host, but only that repository's
  clone does (`R-9D6XX`).

- [`switch-save-test-covers-six-of-eighteen.md`](switch-save-test-covers-six-of-eighteen.md) — Test gap:
  `each_switch_saves_its_own_preference_field_under_the_preferences_key` (`settings/tests.rs:2165`) covers 6 of 18
  switches; the Muse and Antigravity hint writes are checked nowhere.

- [`unsaved-setting-rules-disagree.md`](unsaved-setting-rules-disagree.md) — Spec text: `R-51HMW`, `R-H800G` and
  `R-898GY` forbid showing an unsaved setting, which Settings' switches do on purpose, while `R-MX3GK`, `R-P8E54` and
  `R-GP73S` assume an app-wide unsaved copy.

- [`settings-footer-claims-switches-save.md`](settings-footer-claims-switches-save.md) — `FOOTER_NOTE`
  (`settings.rs:220`) says "Switches save right away" on the Notifications page, where the ntfy, Blocked agents and
  Quiet hours switches wait for Save (`R-2743Q`).

- [`discard-keeps-failed-save-error.md`](discard-keeps-failed-save-error.md) — Discard on the file types list
  (`settings/file_types.rs:206`) and the voice preamble (`voice.rs:407`) restores the text but leaves the refused save's
  red error under it.

- [`close-rule-omits-recipe-delete-exception.md`](close-rule-omits-recipe-delete-exception.md) — Spec text: `R-4EZSC`
  (`settings/INTERNALS.md:60`) says closing waits for every editor Delete, while `R-NR1D5` and the code exempt a
  recipe's; neither says what happens to its unsaved edits.

- [`refused-page-save-steals-page-and-focus.md`](refused-page-save-steals-page-and-focus.md) — `edit_finished`
  (`settings/editing.rs:932`) shows the failed page after a refused footer Save even when the user has moved to another
  page and is typing, moving focus and clearing search (`R-V4P1S`).

- [`checkouts-page-claims-live-updates.md`](checkouts-page-claims-live-updates.md) — `Section::has_live_choices`
  (`settings/frame.rs:156`) makes the Checkouts heading promise live command line changes, but its folder, command and
  spare switch are read once per opening.

- [`discard-not-withdrawn-from-close-save.md`](discard-not-withdrawn-from-close-save.md) — A page discarded while queued
  in a closing Save (`settings/editing.rs:707`) is still sent: the save loop stops with no error, or the default file
  types are stored as an explicit choice.

- [`discard-revives-saved-line.md`](discard-revives-saved-line.md) — Discard on the ntfy form (`settings/ntfy.rs:867`),
  file types and both checkout fields brings back the earlier "… saved" line, as if the discarded change had been saved.

- [`ntfy-lock-tests-click-hidden-switch.md`](ntfy-lock-tests-click-hidden-switch.md) — Test gap: two tests that the ntfy
  switch is locked during a save or Send test (`settings/tests.rs:6301`, `:6579`) click it without scrolling it into
  view, so they probably cannot fail.

- [`credential-delete-says-saving.md`](credential-delete-says-saving.md) — The credential editor's footer
  (`settings/credentials/editor.rs:411`) says "Saving…" while a Delete is running.

- [`undelivered-credential-wording-drift.md`](undelivered-credential-wording-drift.md) — Spec text: `R-GS2BM` quotes
  "Saved; not delivered to \<host>: \<reason>", but Settings (`settings/credentials.rs:658`) shows "Saved, but couldn't
  deliver to \<host>: \<reason>" since #5669.

- [`container-delete-drops-keyboard-focus.md`](container-delete-drops-keyboard-focus.md) — Leftover container Delete and
  Refresh are drawn disabled, not busy, while a deletion runs (`settings/containers.rs:457`), so a confirmed Delete
  loses keyboard focus (`R-DK175`); the sandbox list does it right.

- [`close-during-recipe-delete-drops-edits.md`](close-during-recipe-delete-drops-edits.md) — Closing Settings while a
  recipe Delete is out drops its unsaved edits unasked (`recipes/editor/leaving.rs:105`), though the Delete can still be
  refused and the recipe kept (`R-NS0X3`, `R-H6N07`).

- [`container-recipe-told-to-rebuild-snapshot.md`](container-recipe-told-to-rebuild-snapshot.md) — `snapshot_status`
  (`settings/recipes.rs:347`) says to rebuild the Tensorlake snapshot of a recipe switched to a container image,
  although the same row says that base can't run there and offers no rebuild.

- [`recipe-line-hides-running-preparation.md`](recipe-line-hides-running-preparation.md) — While a stale container image
  is being prepared again, Settings (`recipes/places.rs:331`) and New container (`launcher/view/placement.rs:265`) still
  say it "runs at next launch" instead of "Preparing…".

- [`recipe-editor-misses-new-credential.md`](recipe-editor-misses-new-credential.md) — The recipe editor reads saved
  credentials once (`settings/recipes/editor.rs:381`), so a token added in Credentials, as its own help directs, isn't
  offered until it is reopened (a recorded port decision, not a rule).

- [`leftover-cleanup-message-never-clears.md`](leftover-cleanup-message-never-clears.md) — In Settings, Containers
  (`settings/containers.rs:299`) and Tensorlake (`tensorlake_sandboxes.rs:252`), a failed or timed-out Delete's message
  stays after Refresh shows the container or sandbox is gone.

- [`older-listing-revives-deleted-container.md`](older-listing-revives-deleted-container.md) — `read_leftovers`
  (`settings/containers.rs:265`) accepts an answer from before a successful Delete, so the deleted container can come
  back in the list until the next read.

- [`sandbox-cleanup-end-not-shown.md`](sandbox-cleanup-end-not-shown.md) — After a leftover sandbox's Delete outlasts 20
  seconds, the open list (`tensorlake_sandboxes.rs:213`) says "Cleaning up" until Refresh, even when the cleanup failed
  and the sandbox may still be billed.

- [`key-conflict-message-outlives-conflict.md`](key-conflict-message-outlives-conflict.md) — The "two different
  Tensorlake keys" message (`settings.rs:1971`) is drawn from a flag that editing or clearing a key field doesn't reset,
  so it stays after the conflict is resolved.

- [`key-form-keeps-outcome-of-replaced-key.md`](key-form-keeps-outcome-of-replaced-key.md) — `outcome()`
  (`settings/tensorlake_key.rs:371`) is not tied to the key it was about, so one key form keeps saying "The key works"
  after the other form replaced or cleared the key.

- [`leftover-delete-buttons-keyed-by-position.md`](leftover-delete-buttons-keyed-by-position.md) — Leftover sandbox and
  container Delete buttons are keyed by row index (`tensorlake_sandboxes.rs:436`, `containers.rs:451`), so focus or a
  held press moves to another item when the list refreshes (`R-SAMRN`).

- [`unreadable-ssh-key-test-missing-case.md`](unreadable-ssh-key-test-missing-case.md) — Test gap:
  `without_a_readable_ssh_key_build_is_unavailable_and_says_why` (`settings/recipe_tests.rs:1127`) claims to cover an
  unreadable key but checks only a missing one (`R-VBYPY`).

- [`held-shortcut-tests-bind-own-chords.md`](held-shortcut-tests-bind-own-chords.md) — Test gap: `session_shortcuts`
  (`actions_tests.rs:337`) binds Delete, Rename and the switcher itself, so the tests cited by `R-SSWX3` and `R-17VXP`
  pass if the app binds a wrong chord or none.

- [`helm-crash-alert-says-cannot-start.md`](helm-crash-alert-says-cannot-start.md) — If the embedded helm dies while the
  Mac app runs, the window vanishes and the alert is titled 'farhelm-desktop cannot start'
  (`farhelm-desktop/src/lib.rs:1824`); it doesn't say that sessions keep running.

- [`notices-window-not-keyboard-scrollable.md`](notices-window-not-keyboard-scrollable.md) — The Open-Source Notices
  window (`desktop/licenses.rs:243`) has no tab stop or scroll keys, so a keyboard user sees about 35 of its 16,600
  lines (`R-W4PPP`, `R-A06TZ`, `R-KNSJK`).

- [`update-results-not-announced.md`](update-results-not-announced.md) — Update checks, their results and 'Update ready'
  are never announced to screen readers (`update_readout/view.rs:423`), although `R-CN3TN`, `R-2F4JF` and `R-6JCBQ` say
  they are.

- [`version-hover-tests-check-unused-function.md`](version-hover-tests-check-unused-function.md) — Test gap: the tests
  cited for `R-VA304`, `R-WE2S2` and `R-VCW6N` exercise `version_tooltip` (`update_readout.rs:287`), which only tests
  call, so a wrong shipped hover would pass.

- [`linux-title-bar-missing-from-spec.md`](linux-title-bar-missing-from-spec.md) — Spec text: no rule describes the
  title bar the Linux window draws for itself (`desktop/linux_title_bar.rs`), and `R-ZF97Y` read literally forbids its
  drag and zoom; only a migration record has the decision.

- [`harness-marks-ship-without-licenses.md`](harness-marks-ship-without-licenses.md) — The desktop app ships the
  OpenCode, OMP and Muse marks without their MIT notices: `licenses_text` (`farhelm-desktop/src/lib.rs:140`), the
  notices window and the archive all lack them (`R-973H7`).

- [`whats-new-over-typing-untested.md`](whats-new-over-typing-untested.md) — Test gap: both tests cited by `R-8863Y`
  (`whats_new/tests.rs:256`) require that there was no input, so nothing checks that What's new stays closed once the
  user types or clicks.

- [`announcement-wait-rules-contradict.md`](announcement-wait-rules-contradict.md) — Spec text: `R-QKS1Y` says a ready
  announcement batch waits for another modal to close, `R-6MZVY` that it stays pending until a later start or reset; the
  code (`welcome.rs:177`) does only the latter.

- [`feedback-failure-claims-nothing-sent.md`](feedback-failure-claims-nothing-sent.md) — Every failed feedback send
  shows "Nothing was sent" (`feedback.rs:817`), also after a timeout or lost connection, when the message and contact
  may already have been delivered.

- [`held-cut-key-starts-template-sequence.md`](held-cut-key-starts-template-sequence.md) — The launcher fields' prefix
  handlers (`components/text_input.rs:1334`, `:1344`) ignore whether the key is held, so a held Cmd+X cuts and then arms
  a sequence (`R-NJ651`).

- [`second-base-name-inherits-number.md`](second-base-name-inherits-number.md) — `replay` (`templates/apply.rs:691`)
  changes the base name but keeps the checkout's number (`launcher/draft.rs:192`), so a free `fix` launches as `fix-2`
  with a false "(fix is taken)" (`R-YT3JS`, `R-DAS1X`).

- [`refused-template-undo-hidden-by-old-message.md`](refused-template-undo-hidden-by-old-message.md) — `TemplatesDialog`
  draws the editor's status over its own (`templates/dialog.rs:1477`), so a refused Undo of a deletion stays hidden
  behind an earlier refused save (`R-0GZCQ`).

- [`refused-shortcut-tests-check-wrong-field.md`](refused-shortcut-tests-check-wrong-field.md) — Test gap: three
  refused-shortcut tests (`templates/dispatch_tests.rs:570`, `:1365`, `:2406`) check only the folder, which the refused
  template never sets, so a partly applied template would pass (`R-2CBD0`).

- [`second-shortcut-press-test-cannot-fail.md`](second-shortcut-press-test-cannot-fail.md) — Test gap:
  `presses_during_a_preparation_wait_…` (`templates/dispatch_tests.rs:1125`) checks only that nothing is open yet, which
  holds whether or not a second preparation started.

- [`launch-sends-template-applied-after-frame.md`](launch-sends-template-applied-after-frame.md) — `apply_now` raises
  `template_revision` only in Restart with and Replace with (`launcher/view.rs:1208`), so in New and Clone a Launch
  press can send a waiting template that applied after the drawn frame (`R-DT3YT`).

- [`template-editor-saves-invalid-repository.md`](template-editor-saves-invalid-repository.md) — `Draft::refusal`
  (`templates/fields.rs:534`) does not parse a template's repository, so a pasted GitHub URL saves and every use of the
  template is then refused (`R-BKGDB`).

- [`template-editor-saves-model-grok-build-refuses.md`](template-editor-saves-model-grok-build-refuses.md) —
  `Field::refusal` (`templates/fields.rs:293`) lets a model stand on any non-shell agent, so a template switched to Grok
  Build saves and is refused at every use (`R-BKGDB`; `R-72V1B` may accept it).

- [`template-editor-saves-missing-recipe.md`](template-editor-saves-missing-recipe.md) — `Draft::refusal`
  (`templates/fields.rs:524`) never checks an environment's recipe, so a template left on "Choose a recipe" saves and
  every use is refused as naming an unavailable recipe (`R-BKGDB`).

- [`template-editor-saves-folder-with-new-environment.md`](template-editor-saves-folder-with-new-environment.md) —
  `Field::refusal` (`templates/fields.rs:233`) never compares the folder with the environment, so a template with a new
  sandbox or container and a non-home folder saves and is refused at every use (`R-43XN2`, `R-BKGDB`).

- [`wrapper-refusal-test-matches-field-label.md`](wrapper-refusal-test-matches-field-label.md) — Test gap:
  `a_wrapper_prefix_that_does_not_parse_refuses_save` (`templates/editor_tests.rs:2324`) looks for "Wrapper prefix",
  which the field's label always paints, so any status text passes.

- [`template-name-with-slash-stuck.md`](template-name-with-slash-stuck.md) — No name check refuses `/` or `\`
  (`farhelm-proto/src/launcher.rs:714`), but the UI channel refuses paths that encode one, so the app can't save, rename
  away or delete such a template, which an agent or an import can create.

- [`cloned-checkout-saves-numbered-base-name.md`](cloned-checkout-saves-numbered-base-name.md) — `from_draft`
  (`templates/save.rs:52`) offers a Clone's numbered default name as a template's base name, so later sessions become
  `fix-clone-2-2` (`R-XHRZ4`: a base is never the numbered name).

- [`interrupted-template-rename-cannot-resume.md`](interrupted-template-rename-cannot-resume.md) — A template rename
  that stops after its first step (`templates/editor.rs:954`) can't be resumed, because Save refuses the name it just
  stored; `keys_renamed` (`shortcuts.rs:146`) causes such a stop when the new name holds a leftover key.

- [`cloned-command-preselects-template-approvals.md`](cloned-command-preselects-template-approvals.md) — `seed_command`
  (`launcher/draft.rs:730`) marks permissions as chosen when cloning a command session, so Save as template pre-ticks
  Approvals after a switch to an agent (`R-VB8K5`).

- [`incomplete-marked-template-help-promises-launch.md`](incomplete-marked-template-help-promises-launch.md) —
  `bolt_help` (`templates/shortcuts.rs:198`) and `quick_state` (`templates/editor.rs:1204`) promise an immediate launch
  for a marked but incomplete template, although the shortcut opens New (`R-4FH5Z`, `R-MMHY4`).

- [`held-enter-shows-template-name-error.md`](held-enter-shows-template-name-error.md) — `SavePanel::new`
  (`templates/save_panel.rs:104`) saves on held Enter repeats, so a save the helm refuses is sent again on each repeat
  while Enter is held in the name field (likely).

- [`tab-switch-sends-no-focus-report.md`](tab-switch-sends-no-focus-report.md) — `tab_hidden`
  (`terminal/attached.rs:1743`) leaves `window_focus` true, so a program in mode 1004 gets no focus-out when its tab is
  left and no focus-in on return; the existing test uses a layout the product lacks.

- [`upload-into-ended-terminal-vanishes.md`](upload-into-ended-terminal-vanishes.md) — `offer` and `attachment_uploaded`
  (`terminal/attached.rs:1697`, `:1892`) check only that the stream is live, not that the program exited, so an upload's
  path is typed to nobody and never shown (`R-EDBS2`).

- [`scrollbar-stuck-after-tab-switch.md`](scrollbar-stuck-after-tab-switch.md) — `tab_hidden`
  (`terminal/attached.rs:1743`) does not reset `pointer_over`, so a tab left by shortcut and returned to with the
  pointer elsewhere keeps its scrollbar showing; cosmetic.

- [`fault-count-forgotten-while-link-down.md`](fault-count-forgotten-while-link-down.md) — `stream_changed`
  (`terminal/attached.rs:1224`) leaves the 15 s fault-forgetting timer running through a link drop, against `R-QN2WF`;
  the module docs say this is intended, and the direct-agent surface does the same.

- [`scrollback-rule-contradicts-full-screen.md`](scrollback-rule-contradicts-full-screen.md) — Spec text: `R-DQE5Y`
  (`CONTRACT/terminal-core.md:111`) says every retained line can be scrolled to, but `hides_primary_history` hides it
  behind a running full-screen program, and the rule's own enforcing test asserts that.

- [`wheel-dead-on-disconnected-terminal.md`](wheel-dead-on-disconnected-terminal.md) — `wheel()`
  (`terminal/attached.rs:1485`) drops the event when the program had mouse reporting on and the terminal is not live,
  instead of scrolling the kept history as the module docs promise.

- [`pointer-motion-counts-as-typing.md`](pointer-motion-counts-as-typing.md) — In mode 1003 `hover_moved`
  (`terminal/attached.rs:4002`) reports moves through `send_user`, so a move suppresses a voice prompt's Enter and
  scrolls a scrolled-back view down (no supported agent shown to use 1003).

- [`double-click-opens-link-twice.md`](double-click-opens-link-twice.md) — `AttachedTerminal::press`
  (`terminal/attached.rs:4208`) records a link press whatever its click count, so under mouse reporting a double-click
  on a printed address opens it twice (`likely`, not run).

- [`option-click-link-sends-arrow-keys.md`](option-click-link-sends-arrow-keys.md) — On release `end_selection` runs
  `alt_click` and then `link_released` opens the link (`terminal/attached.rs:2424`), so one Option/Alt-click on a link
  both moves the program's cursor and opens the browser.

- [`attachment-failure-strip-unbounded.md`](attachment-failure-strip-unbounded.md) — `attachments::strip`
  (`terminal/attachments.rs:317`) has no height limit, scrolling or dismiss control, so a large failed drop covers the
  terminal and clips its oldest failures (`R-EDBS2`); the direct agent's strip is capped.

- [`changed-path-click-test-draws-first.md`](changed-path-click-test-draws-first.md) — Test gap:
  `a_click_right_after_output_changed_the_path_is_judged_on_the_new_text` (`terminal/files/tests.rs:1373`) lets GPUI
  draw before the click, so the guards it names (`R-M5XPE`) never decide.

- [`attachment-message-click-opens-link.md`](attachment-message-click-opens-link.md) — `attachments::strip`
  (`terminal/attachments.rs:317`) takes no pointer input, so a click on the attachment message opens a printed address
  it hides, or goes to a program using the mouse (`R-2VP7A`, `R-G9KB0`).

- [`top-message-click-acts-underneath.md`](top-message-click-acts-underneath.md) — `message_line`
  (`terminal/disclosure.rs:289`) does not occlude, so the click that dismisses a failed download or refused link also
  opens a printed address, or toggles a transcript heading, hidden under it (`R-G9KB0`).

- [`non-utf-file-name-altered-on-upload.md`](non-utf-file-name-altered-on-upload.md) — `Attachments::attach`
  (`terminal/attachments.rs:858`) takes the name with `to_string_lossy()`, so a file with a non-UTF-8 name uploads under
  an altered one instead of being refused (`R-039HR` may cover it).

- [`tunnel-open-holds-command-lane.md`](tunnel-open-holds-command-lane.md) — `open_from`
  (`farhelm-helm/src/tunnels.rs:469`) awaits the synchronous browser launch with no time limit on the ordered lane, so
  later commands wait and a launch over 30 s resets the window (`R-FECK4`, `R-JC44E`).

- [`reset-upload-report-rules-conflict.md`](reset-upload-report-rules-conflict.md) — `hand_over()`
  (`terminal/attachments.rs:1073`) carries cut-off uploads across a reset and reports each, as `R-6YTCT` requires, while
  `R-2N7QS` and `R-EYM56` allow only the generic notice.

- [`refused-drop-erases-uploaded-path.md`](refused-drop-erases-uploaded-path.md) — `Attachments::refuse()`
  (`terminal/attachments.rs:922`) clears every earlier line, so a file refused during a reconnect erases the shown path
  of one that uploaded (`R-EDBS2`); the direct agent's surface keeps it.

- [`upload-path-typed-into-open-question.md`](upload-path-typed-into-open-question.md) — `upload_input()`
  (`terminal/attached.rs:1864`) types a file's path even when the agent is waiting on a question, which the voice path
  refuses; `highest` if an agent is shown to take it as an answer.

- [`text-size-step-garbles-kept-screen.md`](text-size-step-garbles-kept-screen.md) — `TerminalView::set_metrics`
  (`terminal.rs:396`) keeps the shaped rows, so a text size step on a terminal that is not live draws old-size glyphs in
  new-size cells until it reattaches (`R-1G35Z`).

- [`all-tabs-close-question-outlives-tab.md`](all-tabs-close-question-outlives-tab.md) — `ask_to_close`
  (`terminal/set.rs:755`) makes the whole tab set the question's subject, so one asked from the all-tabs list outlives
  its tab, and confirming it silently does nothing (`R-GQ2XD`, `R-2805S`).

- [`stop-and-tab-replies-beat-list.md`](stop-and-tab-replies-beat-list.md) — Stop, tab open and tab close
  (`farhelm-helm/src/sessions.rs:3216`, `:5536`) answer without recording the change, so the closed tab or running agent
  still shows until the next listing (`R-86HKJ`, `R-E2H8W`).

- [`unconfirmed-tab-close-error-dropped.md`](unconfirmed-tab-close-error-dropped.md) — Close failures are drawn only for
  listed tabs (`terminal/set.rs:2886`), but a close that ended the shell without confirming its leftovers hides the tab
  at once, so its error is lost (`R-W9PAV`, `R-A2RY0`).

- [`tab-close-error-never-wraps.md`](tab-close-error-never-wraps.md) — The "Close tab:" line (`terminal/set.rs:2895`) is
  a flex row without `min_w_0`, so a long failure stays on one line and its cause, which comes last, runs past the
  pane's edge (`R-0GZCQ`).

- [`tab-close-error-hidden-from-screen-reader.md`](tab-close-error-hidden-from-screen-reader.md) — The "Close tab:"
  failure (`terminal/set.rs:2895`) and the notice for a tab past the 32-tab limit (`:2912`) are divs with no role, so
  neither reaches assistive technology (`R-R6TZG`).

- [`copy-key-suppresses-drag-notice.md`](copy-key-suppresses-drag-notice.md) — Any key within 1.5 s of a drag cancels
  the drag-copy notice (`terminal/attached.rs:3627`), just when the user tries to copy; `R-5QGED` says it shows on every
  such drag, `R-35JH4` causes the refusal.

- [`confined-agent-template-edit-untested.md`](confined-agent-template-edit-untested.md) — Test gap:
  `confined_agents_reach_only_their_own_environment` (`agent_requests.rs:16460`) says every template verb is refused but
  never sends `TemplateEdit`, whose only gate is one arm at line 529.

- [`current-host-marker-test-asks-from-local-only.md`](current-host-marker-test-asks-from-local-only.md) — Test gap:
  `the_production_handler_marks_the_asking_hosts_row` (`agent_requests.rs:7138`) asks only from the local host, so
  marking the local or first row would pass.

- [`agent-stop-reconnected-target-untested.md`](agent-stop-reconnected-target-untested.md) — Test gap:
  `a_waiting_stop_never_reaches_a_removed_entries_replacement` (`agent_requests.rs:11166`) fails in routing with
  `NotFound`, so it never reaches the connection comparison `R-YART0` promises.

- [`approved-request-origin-recheck-untested.md`](approved-request-origin-recheck-untested.md) — Test gap: neither test
  `R-XC261` cites reaches the origin recheck in `approved()` (`agent_requests.rs:3199`), so removing it would pass.

- [`agent-template-listing-shortcuts-untested.md`](agent-template-listing-shortcuts-untested.md) — Test gap:
  `agent_template_shortcut_only_edit_and_listing` (`agent_requests.rs:15597`) lists only after clearing the mark and
  key, so dropping them from the listing (`R-W5QJT`) would pass.

- [`environment-clone-repository-untested.md`](environment-clone-repository-untested.md) — Test gap: no
  environment-clone test (`agent_requests.rs:17330`, `:17910`, `:18035`) gives its source a repository, so losing it on
  clone (`R-PQX7A`) would pass.

- [`agent-environment-launch-success-untested.md`](agent-environment-launch-success-untested.md) — Test gap: every test
  that allows an agent's environment launch ends in failure (such as `agent_requests.rs:17173`, the only one `R-4K56R`
  cites), so the reply with the new session ID is never checked.

- [`template-aimed-at-environment-host-untested.md`](template-aimed-at-environment-host-untested.md) — Test gap:
  `ordinary_agents_cannot_delete_or_target_other_environments` (`agent_requests.rs:16872`) never uses a template aimed
  at a session-owned host, so removing that filter (`agent_launch.rs:71`) would pass.

- [`host-remove-card-wording-drift.md`](host-remove-card-wording-drift.md) — The host-remove approval card
  (`approvals/model.rs:1212`) kept its old words when #5669 reworded the Remove dialog (`hosts/remove.rs:114`), against
  `R-H5QRN`; its test compares with a literal.

- [`upload-short-frames-overflow-receive-queue.md`](upload-short-frames-overflow-receive-queue.md) — The upload sender
  limits unacknowledged bytes (`client.rs:4611`) but the supervisor's queue holds 129 frames (`service/uploads.rs:39`),
  so short frames can overflow it during a slow disk write and abort the upload.

- [`open-url-lost-answer-says-retry-free.md`](open-url-lost-answer-says-retry-free.md) —
  `connection_lost_after_queueing` (`agent_relay.rs:528`) answers a lost open-url as `Unavailable`, which means a retry
  is free, so an approved link can open twice; `R-8K281` and `R-66SF7` do not cover a verb that acts.

- [`openssh-floor-contradiction-blocks-overrides.md`](openssh-floor-contradiction-blocks-overrides.md) — `R-07TAA` and
  `R-VBQB6` keep an OpenSSH 7.6 floor against `R-8VFFN`'s Ubuntu 24.04 client; for that alone `ssh.rs:113` leaves
  `SessionType`, `StdinNull` and `ForkAfterAuthentication` able to cut a host off.

- [`late-ssh-answer-cut-off-by-question-deadline.md`](late-ssh-answer-cut-off-by-question-deadline.md) —
  `InteractiveChild::run` (`ssh_sign_in.rs:722`) does not renew the question's two-minute deadline after an answer, so a
  late but valid answer leaves SSH only seconds to log in before the host is frozen.

- [`tailscale-mode-skips-match-host-blocks.md`](tailscale-mode-skips-match-host-blocks.md) —
  `TailscaleSshAccess::options` passes `-o HostName=` with the Tailscale IP (`ssh/tailscale.rs:153`), so `Match host`
  blocks and `%h` in the user's SSH config no longer see the host's name and their login, key or port is ignored.

- [`reconnect-card-hides-host-refusal-reason.md`](reconnect-card-hides-host-refusal-reason.md) — The client logs an
  `other` detach reason only at debug (`farhelm-helm-client/src/terminal.rs:880`), so a terminal that stays unreadable
  until the host's service restarts shows an endless reconnect card that blames the network.

- [`upload-starves-session-attach-on-slow-uplink.md`](upload-starves-session-attach-on-slow-uplink.md) — An attach waits
  behind up to a few MiB of upload data on the host's one connection, and the client gives up after 5 s
  (`farhelm-helm-client/src/terminal.rs:810`), so no session on that host opens until the upload ends.

- [`transfer-redirect-test-lacks-location.md`](transfer-redirect-test-lacks-location.md) — Test gap:
  `a_refusal_carries_the_helms_status_and_words` (`transfers/tests.rs:459`) answers 302 without a Location header, so it
  would pass even if transfers followed redirects.

- [`export-write-failure-cleanup-untested.md`](export-write-failure-cleanup-untested.md) — Test gap: all three cases of
  `a_failed_export_leaves_the_destination_alone` (`transfers/tests.rs:905`) fail before the file is created, so removing
  the partial credential file (`R-BX66A`) is untested.

- [`lost-transfer-error-shows-loopback-url.md`](lost-transfer-error-shows-loopback-url.md) — `send_failed` and
  `read_capped` (`transfers.rs:592`, `:666`) show reqwest's own text, so a broken upload, download, copy, hover check or
  import names a loopback URL and drops the cause, against `R-0GZCQ`.

- [`real-helm-tests-skip-collections-and-config.md`](real-helm-tests-skip-collections-and-config.md) — Test gap:
  `tests/real_helm.rs:188` claims all pushed collections and transfer routes but omits `SshQuestions`,
  `SshSignInCompletions`, `CustomAgents` and configuration export, inspection and import.

- [`fake-terminal-repeats-replay-complete.md`](fake-terminal-repeats-replay-complete.md) — Test gap: the fake's
  `replay_complete` (`farhelm-helm-client/src/fake/terminal.rs:307`) emits a second or late end-of-replay event that the
  real stream drops, and `parity.rs` never sends one.

- [`quit-leaves-partial-credential-export.md`](quit-leaves-partial-credential-export.md) — Quit does not wait for or
  clean up `write_private_atomically` (`transfers.rs:799`), so quitting mid-export can leave a hidden `.partial` file in
  the chosen folder, possibly with unencrypted credentials.

- [`config-schema-check-folds-unicode-spaces.md`](config-schema-check-folds-unicode-spaces.md) — `normalize`
  (`store/config_bundle.rs:1858`) folds Unicode spaces that SQLite reads as part of a name, so a crafted import can pass
  the exact-schema check with a broken foreign key; no harm was found.

- [`export-vacuum-spills-to-shared-temp-dir.md`](export-vacuum-spills-to-shared-temp-dir.md) — `build_bundle` runs a
  plain `VACUUM` (`store/config_bundle.rs:976`), which spills copies over about 2 MB, saved secrets included, to
  SQLite's default temporary directory, against `R-JVDBW`.

- [`import-column-order-untested.md`](import-column-order-untested.md) — Test gap: the import binds grants, switches and
  35 preferences by position (`store/config_bundle.rs` near 3248), and the grant test only sums the five permissions, so
  a swap would pass.

- [`import-removed-host-case-masked.md`](import-removed-host-case-masked.md) — Test gap: the removed-host case in
  `store/config_bundle.rs:5642` also has an unexpected added host, so it would pass if the check no longer noticed a
  missing host.

- [`podman-claim-images-helpers-untested.md`](podman-claim-images-helpers-untested.md) — Test gap: the test cited by
  `R-H69T6` pins a container host's claim with a session container only (`store/podman.rs:888`), so the images and
  helpers half of the guard is untested.

- [`podman-prepared-create-wrong-claim-untested.md`](podman-prepared-create-wrong-claim-untested.md) — Test gap:
  `pending_login_and_selected_facts_are_admitted_atomically_before_send` (`store/podman.rs:1140`) tries only a host with
  no claim, so accepting a claim for the wrong account would pass.

- [`import-digest-order-untested.md`](import-digest-order-untested.md) — Test gap:
  `an_import_refuses_a_bundle_other_than_the_confirmed_one` (`store/config_bundle.rs:5659`) uses a valid file, so it
  would also pass if the digest were compared only after unpacking (`R-XQSR9`).

- [`recipe-accepts-farhelm-software-image-base.md`](recipe-accepts-farhelm-software-image-base.md) — `pull_base`
  (`podman/build.rs:1128`) refuses only `prepared` images as a recipe base, so another recipe's `software` image is
  accepted and later deleted as superseded, breaking the next rebuild.

- [`container-recipe-ready-after-edit.md`](container-recipe-ready-after-edit.md) — After a recipe's base or packages
  change, `place_view` (`environment/build.rs:552`) still says Ready for container hosts and new sessions run the old
  image; only Tensorlake snapshots get a rebuild warning.

- [`unreachable-host-hides-all-leftover-containers.md`](unreachable-host-hides-all-leftover-containers.md) — One
  unreachable container host with a container entry makes `leftovers` (`environment/podman.rs:1074`) fail as a whole,
  without naming the host, so leftovers on healthy hosts cannot be listed or deleted.

- [`container-second-create-test-cannot-fail.md`](container-second-create-test-cannot-fail.md) — Test gap:
  `lost_session_create_records_login_and_refuses_an_automatic_second_run` (`podman/tests.rs:530`) retries with `None`,
  which fails anyway, so it passes without the settle-window refusal it names.

- [`leftover-containers-falsely-none-found.md`](leftover-containers-falsely-none-found.md) — After a start,
  `Podman::leftovers` (`environment/podman.rs:1059`) silently skips container hosts without a finished check, so
  Settings -> Containers says 'None found' until the user presses Refresh.

- [`untouched-destination-save-reverts-pending-change.md`](untouched-destination-save-reverts-pending-change.md) —
  `save_field` skips an untouched alias but not an untouched destination (`hosts/settings.rs:993`), so saving the old
  address again queues behind a waiting change and reverts it.

- [`agent-host-remove-rename-rules-disagree.md`](agent-host-remove-rename-rules-disagree.md) — Spec text: `R-ZC715` and
  `R-4H358`'s summary refuse an agent's host remove when any shown field changed, while `R-4H358`'s detail, `R-N4JZD`
  and the code let it go ahead after a rename.

- [`session-ids-logged-unescaped.md`](session-ids-logged-unescaped.md) — `ntfy.rs:257`-`270` and `uploads.rs:273`-`357`
  log host-chosen session IDs unescaped, so an ID with invisible or direction-changing characters can disguise itself in
  the helm's log, against `R-RJVZX`.

- [`tunnel-port-survives-lost-session-delete.md`](tunnel-port-survives-lost-session-delete.md) — Only an acknowledged
  Delete closes a session's tunnels (`sessions.rs:4396`), so a lost or late Delete answer, or adopting a new
  installation, leaves the Mac port open with no Close button until quit.

- [`tunnel-origin-binding-untested.md`](tunnel-origin-binding-untested.md) — Test gap: the test `R-GR4N4` cites
  (`tunnels.rs:2032`) gets NotFound before the connection comparison, so nothing tests that a tunnel approval ends when
  its host reconnects.

- [`upload-filename-forwarding-untested.md`](upload-filename-forwarding-untested.md) — Test gap: the upload route tests
  send `?filename=` but ignore the name the peer receives (`uploads.rs:470`), so a helm that dropped every name would
  pass.

- [`saved-files-lack-macos-quarantine.md`](saved-files-lack-macos-quarantine.md) — `save_download` (`downloads.rs:376`)
  sets no macOS quarantine attribute, so opening a file saved from a host shows no download prompt; `R-4NRBB` states
  this as deliberate but gives no reason.

- [`ssh-sign-in-collections-round-trip-untested.md`](ssh-sign-in-collections-round-trip-untested.md) — Test gap:
  `every_pushed_collection_round_trips_through_its_proto_type` (`ui_channel_tests.rs:3698`) omits `SshQuestions` and
  `SshSignInCompletions`, and no channel test pushes a sign-in completion.

- [`retry-rules-misstate-respawn-and-writes.md`](retry-rules-misstate-respawn-and-writes.md) — Spec text: `R-2K0SM` says
  only Retry respawns a retired actor, but `sync_registry` (`manager.rs:2246`) does too, and `R-VW8VG` says Retry writes
  nothing, but it clears the saved sign-in freeze (`:3874`).

- [`status-pair-test-single-threaded.md`](status-pair-test-single-threaded.md) — Test gap:
  `the_status_pair_is_coherent_across_a_transition` (`manager.rs:16720`) runs on a paused single-threaded clock, so the
  split read or publish it names (`R-VDBMV`) can never be sampled.

- [`container-auto-start-spent-on-busy-host.md`](container-auto-start-spent-on-busy-host.md) — The Stopped arm
  (`manager.rs:5412`) marks the automatic start as attempted before `lifecycle.rs:29` can refuse it as `HostBusy`, so a
  container that stops during an update is never started (`R-3B3G0`).

- [`no-further-dial-tests-look-too-early.md`](no-further-dial-tests-look-too-early.md) — Test gap: seven dial-count
  checks (such as `manager.rs:12441`) and two automatic-start checks yield once after advancing the clock, before a
  store read on another thread lets a wrong attempt show.

- [`stale-sign-in-freeze-repair-untested.md`](stale-sign-in-freeze-repair-untested.md) — Test gap:
  `a_stale_persisted_freeze_is_cleared_on_the_next_pass` (`manager.rs:11889`) uses `retry_now`, which clears the column
  first, so deleting `lift_stale_sign_in_freeze` (`:4986`) would pass.

- [`flicker-alert-test-uses-quiet-baseline.md`](flicker-alert-test-uses-quiet-baseline.md) — Test gap: in
  `ntfy_tests.rs:1397` the first wait is the quiet baseline, which never alerts, so the flicker check cannot fail.

- [`batched-ntfy-alerts-ignore-late-changes.md`](batched-ntfy-alerts-ignore-late-changes.md) — The ntfy sender takes
  every due alert and reads the settings once per batch (`ntfy.rs:731`), so with a slow server later alerts still go out
  after a switch-off, a server change or the end of the wait.

- [`abandoned-download-sweep-test-misses-part-files.md`](abandoned-download-sweep-test-misses-part-files.md) — Test gap:
  `abandoned_staging_files_are_removed_on_first_use` (`provisioning/release_payloads.rs:2970`) plants `.part` files of
  the asset it then downloads, so it passes even if the sweep ignores `.part` files.

- [`checksum-size-limit-tests-pass-without-limit.md`](checksum-size-limit-tests-pass-without-limit.md) — Test gap: two
  size-limit tests for the release checksum files (`provisioning/release_payloads.rs:2798`, `:3704`) still pass when the
  early length checks they name are removed.

- [`release-download-shows-no-progress.md`](release-download-shows-no-progress.md) — `execute_actions` awaits the
  release download (`provisioning/service.rs:3867`) before marking any step Running, so on a cold cache a host row shows
  zero steps and no current step, for minutes on a slow link (`R-0JGEP`, `R-ZCG2R`).

- [`last-host-checks-precede-release-download.md`](last-host-checks-precede-release-download.md) — Owner, identity,
  version and Mac-app checks run in `revalidate` before the release download (`provisioning/service.rs:3867`), and no
  step repeats them, so a change made on the host during a slow download is overwritten.

- [`unreadable-cached-binary-test-never-reads.md`](unreadable-cached-binary-test-never-reads.md) — Test gap:
  `an_unhashable_cached_binary_is_discarded_and_refetched` (`provisioning/release_payloads.rs:2943`) plants a directory,
  which an earlier check refuses, so a read failure turned into a permanent setup error would pass.

- [`second-ssh-spelling-times-out-behind-question.md`](second-ssh-spelling-times-out-behind-question.md) — A second SSH
  spelling of a machine waits only 15 s behind the first one's open sign-in question (`ssh_sign_in.rs:204`), then fails
  with "waiting for an SSH sign-in turn" instead of naming that question (`R-0GZCQ`).

- [`mac-supervisor-plist-test-omits-settings.md`](mac-supervisor-plist-test-omits-settings.md) — Test gap:
  `plist_preserves_children_and_escapes_arguments` (`provisioning/macos.rs:560`), the only named enforcement of
  `R-PRQAD`, does not check PATH, `RunAtLoad`, the Background session type or two of the three stripped markers.

- [`mac-reboot-measurement-last-observation-times-out.md`](mac-reboot-measurement-last-observation-times-out.md) —
  Maintainer test: `remote_macos_reboot_job_measurement` (`provisioning/tests/macos_real_tests.rs:1171`) can give its
  last observation a fraction of a second and panic, in the documented case where the job stays unloaded.

- [`uninstall-stops-unmatched-supervisor.md`](uninstall-stops-unmatched-supervisor.md) — Uninstall compares only unit
  state and file (`provisioning/backend.rs:3637`), not whose data folder the unit uses, so with two supervisors in one
  account it can stop one whose sessions it never listed (`R-Y1A56`).

- [`timeout-kill-test-asserts-only-text.md`](timeout-kill-test-asserts-only-text.md) — Test gap:
  `child_capture_bounds_output_and_reaps_timeouts` (`provisioning.rs:9922`) promises that a timed-out or oversized
  command is killed and reaped but asserts only the error text, so removing the kill would pass.

- [`uninstall-leaves-host-tunnels-listening.md`](uninstall-leaves-host-tunnels-listening.md) — Uninstall's last step
  (`provisioning/service.rs:4063`) forgets the host without closing its sessions' tunnels, as Remove does, so a dead
  port keeps listening on the user's Mac with no control left to close it (`R-790N1`).

- [`release-download-outlasts-ssh-sign-in.md`](release-download-outlasts-ssh-sign-in.md) — Setup and Update sign in,
  then download the release (`provisioning/service.rs:3867`); if that outlasts the 60 s shared connection, the first
  step cannot ask again and the run fails right after the user answered.

- [`helm-errors-quoted-as-host-stderr.md`](helm-errors-quoted-as-host-stderr.md) — Attach timeouts, identity refusals
  and local file errors are passed as host stderr (`provisioning/service.rs:4129`, `backend.rs:1797`), so Farhelm's own
  text reads as host output and the real connection error is dropped.

- [`linux-setup-skips-host-recheck.md`](linux-setup-skips-host-recheck.md) — At confirmation only Macs are inspected
  again (`provisioning/service.rs:3378`, `:3524`), so a Linux host whose home or processor changed gets the old plan and
  fails at the last step without naming the cause (`R-1NQV8`, `R-FPR86`).

- [`identity-refusal-shown-as-host-error.md`](identity-refusal-shown-as-host-error.md) — `require_update_trusted`
  (`provisioning/service.rs:3727`) passes Farhelm's own identity advice as host stderr, so Update shows it as an escaped
  quote from the host and answers 502 instead of 409.

- [`add-host-takeover-test-omits-request.md`](add-host-takeover-test-omits-request.md) — Test gap:
  `takeover_discovery_waits_for_one_user_confirmation` (`provisioning.rs:5870`), cited by `R-T95MM`, never checks that
  the connection asks to take over, so it passes if the host is only registered.

- [`stale-update-plan-lifecycle-check-untested.md`](stale-update-plan-lifecycle-check-untested.md) — Test gap: no test
  confirms an earlier Update plan once its sandbox or container is suspended, stopped or being deleted
  (`provisioning.rs:5608`), though `R-C4QBW`, `R-WP8W5` and a cited test's name claim it.

- [`offline-uninstall-peer-check-untested.md`](offline-uninstall-peer-check-untested.md) — Test gap:
  `tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift` (`provisioning.rs:8248`) covers only connected
  hosts, so the peer check of a disconnected retry (`service.rs:2558`) could be lost unnoticed (`R-HMDVC`).

- [`uninstall-different-identity-untested.md`](uninstall-different-identity-untested.md) — Test gap: no uninstall test
  has the fresh probe report an identity different from the recorded one (`provisioning.rs:9182`), the main case of
  `R-G0382`; checking only that both exist would pass.

- [`remote-update-test-accepts-skipped-install.md`](remote-update-test-accepts-skipped-install.md) — Test gap: the
  remote leg of `real_provisioning_case` (`provisioning.rs:15612`) treats a Completed run as proof of an update, but
  skipped upload and install steps also end Completed, so an update that changes nothing passes.

- [`unit-guard-failure-cleanup-untested.md`](unit-guard-failure-cleanup-untested.md) — Test gap:
  `teardown_guard_runs_on_failure` (`provisioning.rs:15880`) calls the clean-up before its planted failure, so it passes
  even if clean-up on failure does nothing and test supervisors are left running.

- [`staging-sweep-hard-link-test-too-fresh.md`](staging-sweep-hard-link-test-too-fresh.md) — Test gap:
  `directory_payloads_sweeps_only_idle_farhelm_staging_files` (`provisioning.rs:16489`) plants a fresh hard link and
  symlink, which the age check keeps, so the shared-file rule could be removed unnoticed.

- [`step-progress-test-ignores-feed.md`](step-progress-test-ignores-feed.md) — Test gap:
  `per_step_progress_and_feed_transitions_are_observable` (`provisioning.rs:14242`) is satisfied by the run's admission,
  so it passes even if setup steps stop notifying the window.

- [`replace-says-deleted-source-still-exists.md`](replace-says-deleted-source-still-exists.md) — On an ordinary host,
  `finish_replacement` (`sessions.rs:5344`, `:5372`) treats `NotFound` for Replace's source as a definite refusal and
  says 'both sessions still exist', though the source is gone (`R-WBB7X`).

- [`forged-launch-yolo-test-already-yolo.md`](forged-launch-yolo-test-already-yolo.md) — Test gap:
  `the_agent_rule_vouches_only_for_launches_farhelm_composed` (`yolo_guard.rs:360`) forges a launch that is already YOLO
  by its choices, so the command-line comparison `R-6HYAQ` needs is never reached.

- [`late-refusal-log-keeps-line-breaks.md`](late-refusal-log-keeps-line-breaks.md) — `log_late_failure`
  (`sessions.rs:4098`) logs a host's refusal text cut to 400 characters but not escaped, so a compromised host can add
  forged lines to the helm's log.

- [`workspace-trust-default-tests-check-retired-field.md`](workspace-trust-default-tests-check-retired-field.md) — Test
  gap: `sessions_tests.rs:1964` and `:4815` assert that `remembered_workspace_trust` is not set, but that retired field
  always reads as unset (`store.rs:7139`), so neither check can fail.

- [`late-stop-drops-unclosed-tab-notice.md`](late-stop-drops-unclosed-tab-notice.md) — `log_late_failure`
  (`sessions.rs:4089`) returns on success, so a Stop that finishes after 20 seconds loses its notice about tabs it could
  not close; it is neither shown nor logged (`R-PHXYW`).

- [`keyed-retry-rule-promises-too-much.md`](keyed-retry-rule-promises-too-much.md) — Spec text: `R-58387` says current
  settings can't refuse a keyed retry (true only for managed checkouts; see `R-WS66A`) and that a replacement's identity
  names its source, which no code does.

- [`global-post-clone-clear-says-this-host.md`](global-post-clone-clear-says-this-host.md) — Setting an empty all-hosts
  post-clone command from the CLI prints 'disables the hook for this host' (`checkout_config.rs:1797`), though it turns
  the command off for every host without its own.

- [`late-mute-expiry-marks-later-output-seen.md`](late-mute-expiry-marks-later-output-seen.md) — A timed mute's late
  expiry (`session_mute.rs:75`) stamps the newest activity uncapped, so output from after the deadline reads as seen
  when a list refresh lands first on wake (`R-5PHKR`).

- [`custom-permission-clears-default-untested.md`](custom-permission-clears-default-untested.md) — Test gap:
  `only_an_explicit_selection_shapes_history_and_remembered_defaults` (`store.rs:13788`) checks that Custom clears the
  remembered permission when none was set, and through a read that hides `custom`.

- [`host-edit-groups-and-mutes-untested.md`](host-edit-groups-and-mutes-untested.md) — Test gap:
  `viewer_state_is_paired_and_follows_only_the_entry_lifetime` (`store.rs:18399`), the only test `R-JM5AR` cites, never
  checks that groups and mutes survive a retarget or adoption.

- [`agent-creates-evict-recent-setups.md`](agent-creates-evict-recent-setups.md) — Agent creates and plain Replaces
  enter the 100-launch window (`sessions.rs:2290`, `store.rs:11190`), so they evict the user's recent setups from New
  and add their folders; `R-0S4WZ` and `R-6AHDZ` disagree.

- [`malformed-local-row-test-hits-unique-index.md`](malformed-local-row-test-hits-unique-index.md) — Test gap:
  `schema_check_rejects_a_malformed_row_shape` (`store.rs:23245`) inserts a second local row, which the one-local-row
  index refuses even without the CHECK the test names.

- [`aliased-host-add-refused-for-destination.md`](aliased-host-add-refused-for-destination.md) —
  `register_probed_ssh_host_with_mode` (`store.rs:8831`) checks a new host's destination against other hosts' names even
  when it has its own alias, refusing it after contact and setup (`R-4V6T5`).

- [`record-before-delete-tests-miss-order.md`](record-before-delete-tests-miss-order.md) — Test gap: three tests named
  for recording an ID before a destructive Tensorlake call (`build_tests.rs:961`, `:2037`, `hosts_tests.rs:700`) check
  only the end state and pass if the write comes after.

- [`one-failed-poll-aborts-sandbox-start.md`](one-failed-poll-aborts-sandbox-start.md) — `create_recorded`
  (`tensorlake/hosts.rs:531`) ends its 15-minute start wait on the first failed status read, so a brief network error
  fails the launch and deletes a sandbox that was starting normally.

- [`failed-sandbox-launch-names-deleted-host.md`](failed-sandbox-launch-names-deleted-host.md) — When a new session's
  sandbox is terminated, suspended or never starts, `create_recorded` (`tensorlake/hosts.rs:534`) advises deleting the
  host or rerunning setup, though the launch has deleted that host.

- [`leftover-cleanup-error-names-missing-host.md`](leftover-cleanup-error-names-missing-host.md) — A leftover sandbox
  cleanup that fails while waiting for termination (`tensorlake/orphans.rs:292`) reuses host-removal wording and says to
  remove a host the user does not have, instead of Retry cleanup.

- [`one-failed-poll-reports-resume-failed.md`](one-failed-poll-reports-resume-failed.md) — After Tensorlake accepts a
  Resume or Suspend, one failed status read (`tensorlake/lifecycle.rs:276`) reports it as failed and returns the waiting
  launch, though the sandbox goes on to start and connect.

- [`recipe-delete-create-wait-test-cannot-fail.md`](recipe-delete-create-wait-test-cannot-fail.md) — Test gap:
  `delete_waits_for_preparer_create_and_durable_record` (`tensorlake/prepared_tests.rs:616`) would still pass if
  deleting the recipe dropped the outstanding sandbox create it claims to protect.

- [`permanent-setup-failure-says-run-again.md`](permanent-setup-failure-says-run-again.md) — `execute_tensorlake_add`
  (`tensorlake_add.rs:1214`) appends 'run setup again to continue' to every failure, even when the sandbox is gone or
  the message just said to delete the host.

- [`setup-rerun-confirmation-contradicts-itself.md`](setup-rerun-confirmation-contradicts-itself.md) —
  `prepared_host_steps` (`tensorlake_add.rs:261`) ignores a recorded sandbox, so rerunning setup lists steps that may
  create a sandbox or build a snapshot while the billing text says that it will not.

- [`sandbox-ssh-wait-stops-at-first-hang.md`](sandbox-ssh-wait-stops-at-first-hang.md) — `wait_sandbox_ssh`
  (`tensorlake_backend.rs:67`) retries for 60 s only when an attempt fails fast; one that hangs hits its 15 s limit and
  ends the wait, failing the setup or launch (`R-40V4W`).

- [`failed-setup-still-shows-setting-up.md`](failed-setup-still-shows-setting-up.md) — After a failed first setup, the
  kept connection hold (`tensorlake_add.rs:1204`) still shows 'Unreachable, retrying' and 'Farhelm is setting up this
  Tensorlake sandbox', and Retry reports success but does nothing.

- [`dropped-connection-reported-as-copied-farhelm.md`](dropped-connection-reported-as-copied-farhelm.md) —
  `check_copied_state` (`tensorlake_backend.rs:202`) reports a dropped SSH connection as 'already contains Farhelm
  supervisor state', telling the user to replace an image that is fine.

- [`host-flush-deadline-wakeup-untested.md`](host-flush-deadline-wakeup-untested.md) — Test gap: no test covers
  `flush_deadline` in `poll_timeout` (`terminal-host/src/host.rs:426`, `agent-host/src/host.rs:553`); the tests of that
  limit force the deadline or run in a mode that wakes every 20 ms.

- [`memory-pressure-kill-can-end-all-sessions.md`](memory-pressure-kill-can-end-all-sessions.md) — On Linux all terminal
  and agent hosts share the supervisor's control group (`units/farhelm-supervisor.service.in:9`), so one systemd-oomd
  kill of it would end every session (premises unverified; would be `highest`).

- [`typing-test-passes-on-terminal-echo.md`](typing-test-passes-on-terminal-echo.md) — Test gap:
  `input_is_written_acknowledged_and_echoed` (`terminal-host/tests/host_lifecycle.rs:71`) is satisfied by the kernel's
  terminal echo, so it passes even if the program never reads its input.

- [`terminal-host-spec-read-limit-off-by-one.md`](terminal-host-spec-read-limit-off-by-one.md) — Spec text:
  `terminal-host/SPEC.md` says the host reads at most `MAX_SPEC + 4` bytes from stdin, but `start()` (`spawn.rs:55`)
  reads up to `MAX_SPEC + 5`, as the agent host's `R-B3W16` correctly says.

- [`terminal-host-decoder-limits-untested.md`](terminal-host-decoder-limits-untested.md) — Test gap:
  `terminal-host/tests/protocol_codec.rs:579,670` claim every refusal, but no test covers the tag, snapshot, dimension
  and host-field limits or the edges of the journal cap.

- [`agent-input-order-tests-use-one-letter.md`](agent-input-order-tests-use-one-letter.md) — Test gap:
  `accepted_input_outlives_its_connection` (`agent-host/src/host.rs:2795`, `tests/host_lifecycle.rs:119`) sends
  identical bytes, so resuming a partial write from the wrong place passes (`R-2EFTN`).

- [`agent-input-budget-across-takeover-untested.md`](agent-input-budget-across-takeover-untested.md) — Test gap:
  `accepted_input_outlives_its_connection` (`agent-host/src/host.rs:2784`) says a new client "sees its room under the
  bound", but no test reaches the input budget across two connections (`R-2EFTN`).

- [`agent-host-group-hangup-untested.md`](agent-host-group-hangup-untested.md) — Test gap:
  `ending_the_host_hangs_up_the_child` (`agent-host/tests/host_lifecycle.rs:996`) has a lone child, so neither the
  process-group signal nor the guard for a reaped child is tested (`R-QKWRB`).

- [`agent-host-sweep-test-races-process-exit.md`](agent-host-sweep-test-races-process-exit.md) — Test race:
  `the_test_state_sweep_ends_agent_hosts` (`farhelm/tests/agent_host_entry.rs:315`) asserts the process is gone when the
  sweep returns, but the sweep waits only for the socket file to go.

- [`stale-installer-lock-cleanup-untested.md`](stale-installer-lock-cleanup-untested.md) — Test gap:
  `locks_held_by_others_refuse_before_anything_changes` (`installation/install/tests.rs:864`) never creates a marked
  lock folder, and the one test that does can skip itself (`R-3WG6J`, `R-1172X`).

- [`installer-trash-folder-cleanup-untested.md`](installer-trash-folder-cleanup-untested.md) — Test gap:
  `cleanup_touches_only_this_modules_own_leftovers` (`installation/install/tests.rs:724`) checks only trash folders that
  must stay, so nothing shows that a real one is deleted (`R-1172X`).

- [`installer-recovery-order-rules-contradict.md`](installer-recovery-order-rules-contradict.md) — Spec text: `R-7G5AM`
  clears a killed run's staging and trash folders after writing the "installing" record, while `R-3BARK` and `run()`
  (`installation/install.rs:301`) do so before inspecting anything.

- [`installer-follows-linked-applications-folder.md`](installer-follows-linked-applications-folder.md) — Spec text:
  `R-792JG` says the installer opens `~/Applications` without following links, but `lock_installation`
  (`installation/mod.rs:197`) opens it by path without `NOFOLLOW` (no harm found).

- [`version-lock-busy-retry-untested.md`](version-lock-busy-retry-untested.md) — Test gap:
  `the_helper_asks_for_a_retry_when_the_version_is_gone` (`version_lock.rs:430`) claims the held-version case (status
  75), but only the renamed and bad-descriptor cases run (`R-7340V`).

- [`uninstall-refusal-says-incomplete.md`](uninstall-refusal-says-incomplete.md) — `run_with_inputs`
  (`farhelm/src/uninstall.rs:200`) treats every `remove_app_locked` error as a partial removal, so a refusal with
  nothing removed also prints "Uninstall is incomplete" (`R-T36TS`, `R-697Z8`).

- [`uninstall-lsof-command-escapes-accents.md`](uninstall-lsof-command-escapes-accents.md) — The `lsof` commands
  uninstall prints (`farhelm/src/uninstall.rs:269`, `uninstall/locks.rs:325`) use `path_text`'s `\xNN` escapes instead
  of shell quoting, so they fail for non-ASCII paths (`R-697Z8`, `R-5P1FX`).

- [`linux-uninstall-ownership-tests-too-loose.md`](linux-uninstall-ownership-tests-too-loose.md) — Test gap: four tests
  in `farhelm/src/uninstall/ownership.rs` (`:541`, `:597`, `:618`, `:664`) would pass without the program type check,
  the record size limit or the record's owner check (`R-FNGF0`, `R-K6457`).

- [`uninstall-stops-supervisor-before-noticing-app.md`](uninstall-stops-supervisor-before-noticing-app.md) —
  `lock_and_recheck` (`farhelm/src/uninstall.rs:430`) checks for an open app in two state folders only, so with another
  folder it stops the supervisor before `hold_versions` refuses (`R-VXAVN`).

- [`failed-uninstall-advises-opening-deleted-app.md`](failed-uninstall-advises-opening-deleted-app.md) — `after_stop`
  (`farhelm/src/uninstall.rs:185`) wraps errors from a partial removal too, so the user is told that opening Farhelm
  restarts the supervisor after `farhelm-desktop` was deleted (`R-TN1R7`).

- [`uninstall-omits-retained-data-locations.md`](uninstall-omits-retained-data-locations.md) — Uninstall's completion
  text (`farhelm/src/uninstall.rs:205`) does not name where data was kept, against `R-S2GM6`, and the preview omits the
  default folder when the shell sets `XDG_STATE_HOME`.

- [`uninstall-refusal-hides-stopped-supervisor.md`](uninstall-refusal-hides-stopped-supervisor.md) —
  `stop_app_supervisors` (`farhelm/src/uninstall.rs:430`, `:536`) returns a bare error when a second supervisor fails to
  stop, so the refusal does not say the first was already stopped (`R-TN1R7`).

- [`linux-uninstall-advises-refused-installer.md`](linux-uninstall-advises-refused-installer.md) — Linux uninstall
  refusals (`uninstall/locks.rs:91`, `ownership.rs:190`, `:342`) advise re-running the installer, which exits on Linux
  (`install.sh:715`); the route to this version is unverified (`R-K6457`).

- [`host-setup-probe-hides-hello-error.md`](host-setup-probe-hides-hello-error.md) — `handshake_io_failure`
  (`provisioning/backend.rs:2768`) treats every malformed or refused hello as a transport failure, so host setup reports
  'closed before hello completion' and drops the real error.

- [`hello-helm-field-checks-untested.md`](hello-helm-field-checks-untested.md) — Test gap:
  `handshake_refuses_over_long_hello_fields` (`farhelm-proto/src/io.rs:723`) always sends `helm: None`, so none of the
  helm and owner-refusal checks `R-GC02T` cites it for is tested.

- [`agent-open-url-request-unbounded.md`](agent-open-url-request-unbounded.md) — `validate_agent_verb`
  (`service/handlers.rs:3921`) does not bound `OpenUrl`, and `HelmLink::upcall` never checks the frame size, so a
  request near 8 MiB drops the whole host connection.

- [`oversized-checkout-launch-drops-host-connection.md`](oversized-checkout-launch-drops-host-connection.md) —
  `request_with_receiver` (`farhelm-helm/src/client.rs:3058`) never checks the frame size, so a managed-checkout launch
  with very large permission flags drops the host connection instead of being refused.

- [`upward-message-rule-omits-tunnels.md`](upward-message-rule-omits-tunnels.md) — Spec text: `R-V4HZN`
  (`SHARED/agent-relay.md:145`) allows only agent requests and the change hint unprompted, contradicting `R-37Z8X`'s
  `TcpTunnelAccepted`; `farhelm-proto/src/lib.rs:291` omits `SessionsChanged`.

- [`unknown-terminal-kind-test-lacks-stream.md`](unknown-terminal-kind-test-lacks-stream.md) — Test gap:
  `unknown_terminal_selector_kind_fails_decode` (`farhelm-proto/src/lib.rs:9605`) leaves out the required `stream`
  field, so it would pass if unknown kinds were accepted.

- [`environment-launch-wait-untested-for-create.md`](environment-launch-wait-untested-for-create.md) — Test gap:
  `create_environment_has_its_own_tag_and_the_launch_wait` (`farhelm-proto/src/lib.rs:7299`) never checks
  `AgentVerb::Create`, and no test covers the relay adding the wait (`agent_relay.rs:725`).

- [`open-extensions-caps-untested.md`](open-extensions-caps-untested.md) — Test gap: the over-long input in
  `open_extensions.rs:188` is refused by the per-entry cap, so neither the 512-byte cap on the text nor the 32-type cap
  is tested.

- [`voice-shortcut-can-take-undo.md`](voice-shortcut-can-take-undo.md) — `RESERVED_VOICE_SHORTCUTS`
  (`farhelm-proto/src/voice.rs:15`) leaves out Undo and Redo, so Cmd+Z can be saved for dictation and then starts the
  microphone in the prompt editor, against `R-AM5N4`.

- [`permission-wire-word-test-skips-two.md`](permission-wire-word-test-skips-two.md) — Test gap:
  `permission_wire_words_match_serde` (`farhelm-proto/src/launch.rs:2068`) claims every permission but checks only four,
  leaving out Guarded and Custom.

- [`agent-create-recipe-refusal-names-no-flag.md`](agent-create-recipe-refusal-names-no-flag.md) — `flag_for`
  (`agent_launch.rs:92`) has no entry for `host` or `folder`, so a mistyped `--recipe` or a non-home `--cwd` is refused
  with a garbled 'a flag ...' message, against `R-64YSH`.

- [`template-resume-edit-keeps-yolo-answer.md`](template-resume-edit-keeps-yolo-answer.md) — `write_template_for_agent`
  (`agent_requests.rs:3507`) asks for a YOLO answer only with a new `--command`, so an edit of only the resume command
  keeps the old 'not YOLO' answer (`R-HC4R4`, `R-TFMRJ`).

- [`yolo-provenance-switch-back-untested.md`](yolo-provenance-switch-back-untested.md) — Test gap: the only test
  `R-05AM3` names (`farhelm-proto/src/launcher.rs:1733`) never starts from YOLO and never switches back, so a silent
  return of YOLO could pass it.

- [`session-file-selector-length-limit.md`](session-file-selector-length-limit.md) — `is_plausible_conversation_id`
  (`farhelm-proto/src/conversation.rs:45`) applies the 128-byte limit for bare IDs to Pi and OMP session file paths, and
  the refusal names neither length nor the ASCII-only rule.

- [`wrapper-words-count-toward-resume-limit.md`](wrapper-words-count-toward-resume-limit.md) — The 64-element limit on
  resume commands (`session_launch.rs:872`) also counts wrapper words, so a saved wrapper of about 60 to 256 words makes
  every launch of a resumable agent fail with an unrelated message.

- [`grok-restart-permission-test-cannot-fail.md`](grok-restart-permission-test-cannot-fail.md) — Test gap:
  `grok_restart_with_permission_uses_replacement_resume_template` (`agent_kind/mod.rs:4730`) builds both snapshots by
  hand and never runs the Restart with path, so it cannot catch a kept permission.

- [`omp-custom-system-prompt-overridden.md`](omp-custom-system-prompt-overridden.md) — New OMP launches append Farhelm's
  `--append-system-prompt` after a user's in Custom flags (`agent_kind/mod.rs:1753`); OMP keeps only the last, so the
  user's instructions vanish. The legacy path avoids this.

- [`codex-custom-flags-repeat-farhelm-flags.md`](codex-custom-flags-repeat-farhelm-flags.md) — `validate_custom_options`
  (`launches.rs:800`) reserves only `-p`/`--profile` for Codex, though Farhelm also passes `--no-daemon` and
  `--dangerously-bypass-hook-trust`; a user's copy likely fails the launch (Codex's handling unverified).

- [`omp-offer-test-passes-on-version-gate.md`](omp-offer-test-passes-on-version-gate.md) — Test gap:
  `locator_round_trips_hostile_paths_and_controls_the_offer` (`agent_kind/mod.rs:4876`) checks OMP offers at ownership
  version 0, where every OMP token is refused, so three assertions are vacuous.

- [`conversation-report-dropped-on-unreadable-process.md`](conversation-report-dropped-on-unreadable-process.md) — When
  `judge_report_pin` cannot read whether the old agent process lives, callers answer `Conflict`
  (`service/core/vendor/codex.rs:151`), so the report is deleted instead of retried and Restart may resume the old
  conversation.

- [`narrow-claude-question-reads-idle.md`](narrow-claude-question-reads-idle.md) — `ClaudeReader::read` looks for 'esc
  to cancel' in each footer row separately (`screen_reader.rs:950`), so at about 39 to 48 columns a wrapped or clipped
  question footer reads idle and no waiting alert comes.

- [`agent-command-hangs-on-dead-link.md`](agent-command-hangs-on-dead-link.md) — `owning_helm_link`
  (`service/agent_relay.rs:683`) falls back to a dead older connection once the newest one ends, so `farhelm agent`
  commands hang for up to 39.5 minutes instead of being refused as not connected.

- [`upload-tests-miss-their-property.md`](upload-tests-miss-their-property.md) — Test gap: three tests in
  `e2e/attachment_uploads.rs` (`:507`, `:1914`, `:2141`) do not observe that overrun bytes are never written, that a
  commit keeps its slot, or that Delete waits for every upload.

- [`download-refusal-shows-code-word.md`](download-refusal-shows-code-word.md) — `start()` (`service/downloads.rs:223`)
  formats the file status with `{:?}`, so a file that changed between hover and click gives 'Download failed: file is
  not downloadable: NotRegular' (R-0GZCQ).

- [`definite-upload-failure-reported-unknown.md`](definite-upload-failure-reported-unknown.md) — Definite upload
  failures (full disk, stall, lost connection, refused publication) reach the app as a bare 500, which `upload_outcome`
  (`farhelm-helm-client/src/transfers.rs:156`) reads as unknown (R-632BV).

- [`checkout-retry-tests-miss-duplicate-record.md`](checkout-retry-tests-miss-duplicate-record.md) — Test gap: two
  managed-checkout retry tests (`service/core.rs:37910`, `:41322`) claim no second ownership record is made, but
  `member_working_copy(...).is_some()` passes with any number of records.

- [`create-retry-tests-skip-stored-session.md`](create-retry-tests-skip-stored-session.md) — Test gap: the create-retry
  tests for the first prompt and extra instructions (`service/core.rs:18651`, `:18695`) store no session row, so the
  path they claim to cover never runs; `R-6K6BY` and `R-NCDCD` rest on them.

- [`oversized-wrapper-restart-test-skips-prefix-check.md`](oversized-wrapper-restart-test-skips-prefix-check.md) — Test
  gap: `a_stored_wrapper_prefix_over_the_limits_still_restarts` (`service/core.rs:20252`) publishes a plain unwrapped
  session in memory, so it would pass even if Restart applied the new wrapper limits.

- [`unknown-ownership-version-test-cannot-fail.md`](unknown-ownership-version-test-cannot-fail.md) — Test gap:
  `an_unknown_provenance_version_is_preserved_with_no_resume` (`service/core.rs:25170`) seeds a token that is not
  resumable at any version, so removing the version gate `R-YNEAA` requires would still pass.

- [`omp-missing-reporter-test-cannot-fail.md`](omp-missing-reporter-test-cannot-fail.md) — Test gap:
  `omp_report_with_an_unverifiable_asset_file_fails_closed` (`service/core.rs:26489`) would still pass if a missing OMP
  reporter file were accepted, because the next check refuses the test process with the same error kind.

- [`mac-forwarder-test-checks-legacy-hooks-only.md`](mac-forwarder-test-checks-legacy-hooks-only.md) — Test gap:
  `a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder` (`service/core.rs:29049`) checks hook commands
  only through a test-only legacy function, so new launches naming a removable version folder would pass (`R-ND8DR`).

- [`create-fingerprint-test-pins-one-form.md`](create-fingerprint-test-pins-one-form.md) — Test gap:
  `the_persisted_fingerprint_encoding_is_pinned` (`service/core.rs`) checks literals for the plain and named-start forms
  but not for the prompt form, so changing that encoding, which `R-W1XCE` freezes, could pass.

- [`codex-report-dropped-on-transcript-read-error.md`](codex-report-dropped-on-transcript-read-error.md) — A passing
  read error on a Codex transcript while its conversation report is applied (`vendor/codex.rs:216`) deletes the report,
  so Restart stays missing or reopens the conversation the user left.

- [`restart-races-conversation-switch.md`](restart-races-conversation-switch.md) — A conversation switch while Restart
  stops a terminal agent (`service/core.rs:13302`) can leave the agent stopped, the Restart refused and, for an unsaved
  Codex or Grok conversation, no Restart on offer (`R-BPTZ2` covers part).

- [`grok-clock-step-back-keeps-old-conversation.md`](grok-clock-step-back-keeps-old-conversation.md) — After a host's
  clock steps back, `GrokLocator::merge_report` (`agent_kind/grok.rs:235`) refuses a new Grok conversation until the
  clock catches up, so Restart silently resumes the old one (wall-clock stamps unverified).

- [`failed-direct-create-skips-pinning-agent.md`](failed-direct-create-skips-pinning-agent.md) — `start_direct_create`
  (`core/direct_agents.rs:1755`) ends a leftover agent host without pinning its child, as a failed Restart does, so on a
  launch without a scope an unmarked agent could outlive the rollback; a terminal agent's create does the same (route
  not shown).

- [`closed-run-carry-test-never-closes.md`](closed-run-carry-test-never-closes.md) — Test gap:
  `a_restart_carries_the_prompts_still_held` (`direct_agent/runtime/tests.rs:3559`) never closes the run, and no test
  covers an event after the close or a clear that changes conversation during a Restart.

- [`reload-first-stage-test-stand-in-unsignalable.md`](reload-first-stage-test-stand-in-unsignalable.md) — Test gap:
  `a_reload_leaves_an_unconfirmed_launch_whose_first_stage_still_runs` (`service/core/tests/direct_agents.rs:7032`) uses
  a `sleep` that `terminate_verified` never signals, so it passes even if a start ends launches.

- [`failed-terminal-restart-sweeps-without-root.md`](failed-terminal-restart-sweeps-without-root.md) —
  `unwind_failed_host_relaunch` (`service/core/host_restart.rs:797`) ends the new host without pinning its agent, so
  without systemd containment an unmarked agent that ignores hangup survives; no shipped agent was shown to do both.

- [`agent-protocol-version-not-checked.md`](agent-protocol-version-not-checked.md) — `on_response` opens the session
  without reading the `protocolVersion` the agent answered (`direct_agent/acp.rs:3509`), so an incompatible agent is
  driven as version 1 instead of refused (`R-EF0DR`; no such agent shown).

- [`permission-after-turn-hides-reported-action.md`](permission-after-turn-hides-reported-action.md) —
  `cancel_running_calls` at the turn's end drops each call's kept action (`direct_agent/acp.rs:3436`), so a later
  permission request about such a call can show only its summary with Allow (`highest` if an agent sends one).

- [`permission-choices-cut-or-left-out.md`](permission-choices-cut-or-left-out.md) — `on_request` cuts option labels at
  1 KiB and drops options past 64 without a notice (`direct_agent/acp.rs:4004`), although `R-N40W8` promises exact
  untruncated options (`highest` if an agent puts the scope in such a label).

- [`tool-between-turns-stays-running-after-exit.md`](tool-between-turns-stays-running-after-exit.md) — `on_end` cancels
  running tool calls only through an open turn's end (`direct_agent/acp.rs:5113`), so a call the agent started between
  turns stays drawn as running after the agent has exited.

- [`restart-adopts-different-conversation-silently.md`](restart-adopts-different-conversation-silently.md) — `opened`
  takes whatever conversation ID a resume or load answer names (`direct_agent/acp.rs:2124`) without comparing it to the
  one asked for, so Restart can move and re-record silently (`R-3VMY2`; no such agent shown).

- [`bytes-cut-marker-reports-whole-size.md`](bytes-cut-marker-reports-whole-size.md) — `clamp_text`
  (`direct_agent/transcript.rs:92`) puts the text's whole length into "[N bytes cut]", so a label one byte over its
  limit claims about 1025 bytes were cut.

- [`direct-reconnect-backoff-never-resets.md`](direct-reconnect-backoff-never-resets.md) — `backoff` in the direct
  runtime's `run()` (`direct_agent/runtime.rs:3591`, `:3692`) is never reset after a successful adoption, so after about
  six losses in a run's life each later one costs up to 10 s.

- [`long-stderr-line-dropped-from-error.md`](long-stderr-line-dropped-from-error.md) — `on_output`
  (`direct_agent/runtime.rs:999`) discards an agent stderr line over 4 KiB whole and silently, so a failed start's Error
  quotes an older line or nothing (`R-8SQ2T`).

- [`shell-tab-upload-during-restart-says-no-session.md`](shell-tab-upload-during-restart-says-no-session.md) —
  `handle_begin_upload` (`service/handlers.rs:2760`) refuses a file dropped into a shell tab during Restart with 'no
  such session', though the session exists and waiting for the restart would have worked.

- [`checkout-dispatch-test-wrong-refusal.md`](checkout-dispatch-test-wrong-refusal.md) — Test gap:
  `github_checkout_dispatch_paths_preserve_authority_and_require_configuration` (`service/handlers.rs:8130`) is refused
  for a stale name, not a missing root, and never asserts that no checkout is left.

- [`readopted-host-sends-no-change-hint.md`](readopted-host-sends-no-change-hint.md) — `install_readopted`
  (`service/core/host_handover.rs:1674`) never calls `hint_sessions_changed`, so a recovered or vanished agent terminal
  reaches the app only at the 30-second poll (R-MQYER).

- [`missing-socket-rules-contradict.md`](missing-socket-rules-contradict.md) — Spec text: `R-HR1TV` calls a host absent
  when its socket file is missing, while `R-HQRVS` never judges a socket gone while a live process names it; the code
  (`host_handover.rs:1259`) follows the first.

- [`input-encoded-before-replay-ends.md`](input-encoded-before-replay-ends.md) — `HostAttach::send_input`
  (`service/grid_stream.rs:1073`) never checks `caught_up`, so just after a supervisor restart a multi-line paste can be
  encoded from past modes and run line by line (window length unverified).

- [`resize-drag-test-skips-settle-rule.md`](resize-drag-test-skips-settle-rule.md) — Test gap:
  `a_resize_drag_resets_history_once_it_settles` (`grid_stream/tests.rs:638`), cited by R-7MX1P, can finish its eight
  resizes within one or two sender cycles, so it likely passes without the settle rule.

- [`half-paste-tests-cancel-before-pump.md`](half-paste-tests-cancel-before-pump.md) — Test gap: both tests R-FV73M
  cites for unfinished pastes (`grid_stream/tests.rs:1091`) cancel the input pump before it first runs, so they would
  pass even if paste parts were written one by one.

- [`grok-restart-refused-by-slow-shell.md`](grok-restart-refused-by-slow-shell.md) — `grok_version_output`
  (`launch.rs:2252`) gives login-shell startup, `grok --version` and end of output one 5-second deadline, so slow or
  backgrounding startup files make every Grok Restart fail with a misleading error.

- [`spare-checkout-dirty-file-fails-launch.md`](spare-checkout-dirty-file-fails-launch.md) — `take_with_rename`
  (`spare_take.rs:182`) moves a ready checkout into place before `merge --ff-only` can fail on files the user's Git hook
  changed, so the launch errors where a plain clone would work (`R-WM8AM`).

- [`spare-checkout-signature-setting-fails-launch.md`](spare-checkout-signature-setting-fails-launch.md) — The ready
  checkout's final `merge --ff-only` (`spare_take.rs:182`) obeys the user's `merge.verifySignatures`, so an unsigned
  newer upstream commit fails the launch after the files moved (Git behavior read, not run).

- [`process-reader-tests-cannot-fail.md`](process-reader-tests-cannot-fail.md) — Test gap: `procs.rs:2362` accepts any
  non-empty argv, `procs.rs:2159` asserts something always true, and Linux's over-budget and unterminated argv refusals
  (`procs.rs:1113`) have no test in that module.

- [`grok-build-parent-correction-untested.md`](grok-build-parent-correction-untested.md) — Test gap:
  `grok_parent_corrects_a_child_first_selection` (`hook_identity.rs:3616`) and its unit test cover only the retired Grok
  type, so nothing tests `R-5JY58`'s correction for Grok Build 2.x.

- [`direct-agent-activity-dated-by-any-line.md`](direct-agent-activity-dated-by-any-line.md) — `Core::on_stdout_line`
  stamps activity for every line (`direct_agent/runtime.rs:1092`), so replayed output after downtime and an idle agent's
  setting replies read as active now and can turn a seen row unseen (`R-4WQD3`).

- [`viewer-resize-counts-as-agent-activity.md`](viewer-resize-counts-as-agent-activity.md) — The screen sampler ignores
  terminal size (`service/ticker.rs:600`), so a viewer's resize of an idle session read by change counting looks like
  work: the row moves up, its age resets, and it can turn unread (`R-4WQD3`).

- [`oversized-report-test-ignores-size-limit.md`](oversized-report-test-ignores-size-limit.md) — Test gap:
  `reading_rebounds_the_file_and_its_evidence` (`hook_report.rs:1123`) uses a file of spaces, which fails as invalid
  JSON whatever its size, so removing the size check would pass.

- [`report-format-pin-omits-optional-fields.md`](report-format-pin-omits-optional-fields.md) — Test gap:
  `the_report_file_shape_is_pinned` (`hook_report.rs:1017`) never sets `transcript_path`, `agent_id` or
  `ancestry_ended`, so renaming one passes and older reports would silently lose it (`R-HP63B`, `R-1Q22S`).

- [`slash-command-triggers-silent-hook-warning.md`](slash-command-triggers-silent-hook-warning.md) — `submits_a_line`
  counts any Enter (`service/capture.rs:262`), so in Codex, Muse or Antigravity a first line that is a slash command
  raises a false silent-hook warning a minute later (`R-C7QWK`, `R-JWRWJ` need the same change).

- [`older-supervisor-says-database-needs-upgrade.md`](older-supervisor-says-database-needs-upgrade.md) — `apply_schema`
  (`supervisor/src/store.rs:1825`) checks the missing right to migrate before the direction, so an older supervisor
  beside a newer one says the newer database 'needs upgrading' to the older version.

- [`session-outcome-policy-test-not-exhaustive.md`](session-outcome-policy-test-not-exhaustive.md) — Test gap:
  `transition_policy_covers_every_state_and_transition` (`supervisor/src/store.rs:8248`) claims to be exhaustive but is
  a hand-written list missing 12 of 36 pairs, and a new variant would still compile.

- [`seal-test-misses-empty-metadata.md`](seal-test-misses-empty-metadata.md) — Test gap: the seal test
  (`supervisor/src/store.rs:9016`) claims to cover a missing `supervisor_meta` row, but its two inserts create the row
  before the first seal.

- [`stale-generation-admission-untested.md`](stale-generation-admission-untested.md) — Test gap: no test isolates the
  `generation = ?2` condition in `admit_ownership_proven_conversation` and `admit_pinned_conversation`
  (`supervisor/src/store.rs:9696`), though two claim to (`R-BT97N`, `R-ARM0G`).

- [`upgraded-schema-constraints-unchecked.md`](upgraded-schema-constraints-unchecked.md) — Test gap:
  `migrated_and_fresh_schemas_agree` (`supervisor/src/store.rs:9323`) never probes the owner-record CHECK or the
  `failed_before_host` 0/1 CHECK, so an upgrade step that lost either would pass.

- [`seal-test-omits-launching-sessions.md`](seal-test-omits-launching-sessions.md) — Test gap: the seal test
  (`supervisor/src/store.rs:9016`) counts only an Exited other session, never a Launching one, though `R-NE49M` and
  `R-5HNEH` cite it for 'any state'.

- [`sealed-refusal-cannot-be-read-back.md`](sealed-refusal-cannot-be-read-back.md) — `error_kind_from_column`
  (`supervisor/src/store.rs:1129`) has no arm for `sealed`, and the test that claims to try every `ErrorKind`
  (`store.rs:14516`) omits `Sealed` and `TakenOver`; no shipped path writes `sealed` yet.

- [`failed-delete-test-runs-test-only-code.md`](failed-delete-test-runs-test-only-code.md) — Test gap:
  `a_failed_delete_leaves_both_the_session_and_its_reservation` (`supervisor/src/store.rs:14956`) runs a test-only
  delete, so the shipped `delete_session_archiving_memberships` is unchecked (`R-GYT7W`).

- [`schema-migration-test-skips-command.md`](schema-migration-test-skips-command.md) — Test gap:
  `schema_25_drops_profile_snapshots_and_keeps_the_session` (`supervisor/src/store.rs:16959`) promises the command and
  the rest of the row survive but asserts only the conversation and the dropped columns.

- [`stale-launch-notice-untested.md`](stale-launch-notice-untested.md) — Test gap:
  `session_notifications_cap_once_per_launch_and_follow_the_session` (`supervisor/src/store.rs:13716`) refuses only
  `generation + 1`, never an older launch, though its doc promises the latter.

- [`refused-archive-trust-test-reads-early.md`](refused-archive-trust-test-reads-early.md) — Test gap:
  `claude_trust_survives_a_refused_archive` (`service/teardown.rs:2444`) reads `.claude.json` without waiting for the
  background trust worker, so the regression it guards against (R-TG45F) can pass.

- [`failed-delete-tells-upload-session-deleted.md`](failed-delete-tells-upload-session-deleted.md) — Delete cancels
  uploads with 'the session was deleted' (`service/teardown.rs:593`) before steps that can still refuse, so after a
  failed Delete the attachment line says a listed session is gone.

- [`stopped-container-reported-maybe-running.md`](stopped-container-reported-maybe-running.md) — For a `--rm` container,
  `stop()` (`service/sweep/podman.rs:253`) returns the result of `podman rm`, so a container confirmed stopped is
  reported as possibly still running, against R-78MJ0; a test pins this.

- [`recycled-pid-test-uses-absent-pid.md`](recycled-pid-test-uses-absent-pid.md) — Test gap:
  `a_dead_root_pid_is_never_seeded_into_the_sweep` (`service/sweep.rs:3820`), cited by R-E9QT5, uses a pid no process
  holds, so it would pass without the start-time check it is meant to prove.

- [`direct-agent-restart-drops-podman-warning.md`](direct-agent-restart-drops-podman-warning.md) —
  `sweep_before_direct_restart` (`service/core/direct_agents.rs:2559`) drops the Podman failures of a successful sweep,
  so a direct agent's Restart never gives the container warning R-WJ1HG promises.

- [`wide-character-over-erased-half-vanishes.md`](wide-character-over-erased-half-vanishes.md) — `write_at_cursor`
  (`vendor/alacritty_terminal/src/term/mod.rs:1303`) blanks a wide character or widened emoji just written over the
  orphaned right half of an erased one (`R-CAP7W`, not on `R-PT2FR`'s list).

- [`screen-text-tab-over-styled-blanks.md`](screen-text-tab-over-styled-blanks.md) — `is_blank`
  (`farhelm-terminal-emulator/src/screen.rs:122`) treats a space with a link or underline color as not blank, so a tab
  over it prints as spaces in the screen text (`R-DRWQE`; no known effect).

- [`clipboard-write-naming-two-selections-lost.md`](clipboard-write-naming-two-selections-lost.md) — The vendored parser
  reads only the first letter of an OSC 52 target (`vendor/vte/src/ansi.rs:1553`), so a write to `pc` or `sc` never
  reaches the system clipboard and no notice appears (`R-FARNY`).

- [`snapshot-reader-accepts-impossible-cells.md`](snapshot-reader-accepts-impossible-cells.md) — `Reader::cell`
  (`snapshot/v1/wire.rs:609`) accepts control characters, letters as combining marks and impossible flag combinations,
  although `R-2YXHK` allows only cells that live output can make.

- [`snapshot-fuzz-omits-emoji-and-jamo-input.md`](snapshot-fuzz-omits-emoji-and-jamo-input.md) — Test gap: the operation
  list in `farhelm-terminal-emulator/tests/snapshot_fuzz.rs:26` has no emoji selector or jamo continuation, the patched
  inputs that edit neighboring cells directly (`R-4QTDA`).

- [`cut-wide-character-blanks-left-neighbor.md`](cut-wide-character-blanks-left-neighbor.md) — `write_at_cursor`
  (`vendor/alacritty_terminal/src/term/mod.rs:1304`) treats a wide lead cut off in the last column as a spacer and
  blanks the unrelated character to its left (`R-CAP7W`).

- [`insert-mode-blanks-character-before-cursor.md`](insert-mode-blanks-character-before-cursor.md) — In insert mode
  `Term::input` (`vendor/alacritty_terminal/src/term/mod.rs:1572`) rotates a stale wide-character spacer to the cursor,
  so the write that follows blanks the character on its left (`R-CAP7W`).

- [`delete-characters-overrun-erases-left.md`](delete-characters-overrun-erases-left.md) — `delete_chars`
  (`vendor/alacritty_terminal/src/term/mod.rs:2043`) limits the count to the full width, not to what remains right of
  the cursor, so an over-large `CSI P` also blanks text left of it (`R-CAP7W`).

- [`failed-chat-delete-ends-unreadable-tab.md`](failed-chat-delete-ends-unreadable-tab.md) — `still_alive_for_delete`
  (`service/core.rs:15018`) lets a failed chat's Delete or Replace go ahead over an unreadable shell tab when the row
  listed tabs, where R-9BG71 says unreadable recorded hosts still refuse.

- [`manual-removal-messages-omit-background-service.md`](manual-removal-messages-omit-background-service.md) — the
  installer's too-old refusal (`install.rs:612`) and `farhelm uninstall`'s volume-lock refusal
  (`uninstall/locks.rs:176`) tell the user to delete Farhelm by hand without saying its supervisor keeps running after
  the app quits (R-QG9WJ).

- [`automatic-update-logs-host-error-text.md`](automatic-update-logs-host-error-text.md) — `refused`
  (`provisioning/automatic.rs:412`) logs a failed update plan with the SSH or host error text in it, which R-H3RQE may
  forbid; no route for a sign-in answer was found (R-9AFPY).

- [`session-switch-drops-contents-copy-silently.md`](session-switch-drops-contents-copy-silently.md) — `FileLinks::copy`
  (`terminal/files/copy.rs:225`) keeps its read in the terminal, so a session switch drops a running contents copy with
  no notice and the clipboard keeps its old contents (R-97RYH).

- [`template-editor-status-lines-silent.md`](template-editor-status-lines-silent.md) — The template editor's "Unsaved
  changes" and quick-launch lines (`templates/editor.rs:1194`, 1226) are plain text without a role or name, so a screen
  reader finds neither (`R-R6TZG`).

- [`failed-preparation-skips-cache-cleanup.md`](failed-preparation-skips-cache-cleanup.md) — `attempt`
  (`service/spare_builder.rs:347`) returns `prepare`'s error before the helper that consolidates the repository cache,
  so where preparing always fails (Linux without `openat2`) the cache keeps growing (`R-3FFNQ`).

- [`goose-conversations-call-uninstalled-farhelm.md`](goose-conversations-call-uninstalled-farhelm.md) — Goose saves
  Farhelm's reporter command with the conversation (`agent_kind/goose.rs:161`), so a manual resume after an uninstall
  still tries to run `farhelm`, and uninstall doesn't say so (`R-4XC14`; what Goose shows is unverified).

- [`update-check-unanswered-as-run-stops.md`](update-check-unanswered-as-run-stops.md) — A user's update check that
  joins a background run just as it stops because automatic updates were turned off (`updater.rs:1192`) ends with no
  answer and starts no new run (`R-BYZY5`, `R-A2W40`).

- [`reinstall-warning-outlives-withdrawn-update.md`](reinstall-warning-outlives-withdrawn-update.md) — With a withdrawn
  update waiting, `check_and_install` returns (`updater.rs:1174`) before the branch that clears the reinstall warning,
  so it stays after a check finds nothing newer (`R-VJ0SC`, `R-B4A43`).

- [`spec-for-keeps-only-last-part.md`](spec-for-keeps-only-last-part.md) — Maintainer tooling: `scripts/spec-for:5525`
  takes one `--part`, so a command naming several lists only the last part's rules, says nothing and exits 0.

- [`bundle-read-spills-to-shared-temp-dir.md`](bundle-read-spills-to-shared-temp-dir.md) — `open_untrusted`
  (`store/config_bundle.rs:1768`) doesn't set `temp_store`, so migrating an older configuration file could write parts
  of it to the shared temporary folder; no current route established (R-JVDBW, R-XQSR9).

- [`omp-trusted-extension-flag-breaks-launch.md`](omp-trusted-extension-flag-breaks-launch.md) —
  `validate_custom_options` (`launches.rs:782`) accepts `--trusted-extension` for OMP, then new launches add `-e`
  (`agent_kind/mod.rs:915`), which OMP refuses beside it according to the repository's docs (R-QTED7; R-QXYF0 may accept
  it).

- [`restart-with-says-wait-for-host-needing-user.md`](restart-with-says-wait-for-host-needing-user.md) — `host_refusal`
  (`launcher/request.rs:546`) tells Restart with… to wait for the host to reconnect also when it needs a sign-in, a
  decision about its ID or a take-over (R-0GZCQ, R-7H7DZ).

- [`helm-refusal-names-destination-of-environments.md`](helm-refusal-names-destination-of-environments.md) —
  `refusal_text` (`farhelm-helm/src/sessions.rs:884`) tells every kind of host to fix or change its destination, which
  sandboxes and containers don't have (R-0GZCQ, R-NEN0F).

- [`terminal-second-click-refused-file-silent.md`](terminal-second-click-refused-file-silent.md) — `link_released`
  (`terminal/attached.rs:2890`) doesn't mark a refused file link as held back, so a second click without moving the
  pointer clears the explanation and shows nothing (R-FAJVX; R-M5XPE read strictly allows it).

- [`host-suspend-dropped-when-session-starts.md`](host-suspend-dropped-when-session-starts.md) — `ask` and `send`
  (`hosts/lifecycle.rs:176`, `:257`) drop a Suspend without a message when a launch takes the host during the activity
  check, so the sandbox keeps billing (R-ETMN8, R-97RYH, R-0GZCQ).

- [`failed-uninstall-reported-only-in-hosts.md`](failed-uninstall-reported-only-in-hosts.md) — an uninstall run that
  fails with Hosts closed raises no warning mark, attention row or notice (`hosts/status.rs:258`,
  `hosts/uninstall.rs:483`) (R-0GZCQ, R-C8FF5; R-6V03Q leaves uninstall out; borderline `high`/`other`).

- [`unconfirmed-trash-delete-called-failed.md`](unconfirmed-trash-delete-called-failed.md) — `help`
  (`trash/listing.rs:591`) says "Some checkouts could not be deleted" also when the answer never came or the helm only
  failed to save its notices (R-S3KCS, R-WC0GZ).

- [`checkout-deleted-elsewhere-stays-failed.md`](checkout-deleted-elsewhere-stays-failed.md) — a checkout already
  deleted by another client is answered with "no recorded archive with this id" (`checkout_trash.rs:685`), which
  `record_outcome` (`trash/listing.rs:321`) keeps as a refusal that nothing in the dialog clears (R-WC0GZ, R-4D4AN).

- [`trash-total-turns-partial-while-reading.md`](trash-total-turns-partial-while-reading.md) — `total`
  (`trash/listing.rs:630`) calls the sum partial during every read, also when all sizes are held from the last one
  (R-DNR1S).

- [`discard-keeps-already-saving-line.md`](discard-keeps-already-saving-line.md) — `discard` in the ntfy, Tensorlake key
  and checkout forms (`settings/ntfy.rs:867`, `tensorlake_key.rs:457`, `checkout_field.rs:432`) leaves "Not saved:
  another change was already saving. Try again." on the page (no rule covers it).

- [`refused-close-save-pulls-user-back.md`](refused-close-save-pulls-user-back.md) — `edit_finished`
  (`settings/editing.rs:909`) switches to the refused page and clears the search even if the user moved on after
  choosing Save in the close question (R-MBG7X and R-4ZHP5 against R-V4P1S and R-8E0C9; needs a decision).

- [`tensorlake-page-claims-live-updates.md`](tensorlake-page-claims-live-updates.md) — `has_live_choices`
  (`settings/frame.rs:156`) makes the Tensorlake heading promise live changes from the command line or an agent; the
  page reads its values once, and no such command was found (R-A39SS covers preferences only).

- [`one-cpu-plural-in-sandbox-setup-steps.md`](one-cpu-plural-in-sandbox-setup-steps.md) — `steps`
  (`provisioning/tensorlake_add.rs:204`) always writes "CPUs", so the setup steps of a one-CPU sandbox say "with 1 CPUs"
  (no rule covers it).

- [`app-switch-closes-launcher-search.md`](app-switch-closes-launcher-search.md) — The launcher's `search_blur`
  (`launcher/view.rs:882`) treats the window losing activation as leaving the field, so switching apps closes the search
  results and forgets the row picked with the arrows (R-W091R; R-9TKH5 names only Escape and outside clicks).

- [`app-switch-resets-launcher-lists.md`](app-switch-resets-launcher-lists.md) — Switching apps drops the highlighted
  row in the launcher's folder, host and repository lists, closes the host list and reopens the other two even after
  Escape (`launcher/view.rs:891`, `:930`, `launcher/view/checkout.rs:223`; R-NE0C2 may accept part of it).

- [`model-search-says-no-match-after-failed-list.md`](model-search-says-no-match-after-failed-list.md) — `empty_message`
  (`launcher/search.rs:970`) answers a model search with "No model matches" also when the model list could not be loaded
  (R-PZ31S).

- [`switcher-field-says-name-starts-session.md`](switcher-field-says-name-starts-session.md) — The quick switcher's
  empty field says "type a name to start one" (`quick_switcher.rs:555`), but Enter only opens New with that name
  (R-C13SA); the hint below it has its own item.

- [`approval-cards-name-local-host-differently.md`](approval-cards-name-local-host-differently.md) — Approval cards draw
  the helm's raw host name (`approvals/model.rs:180`, `approvals/region.rs:549`), so the local host reads "this machine"
  instead of "Local (this machine)" (R-TNNA4, R-Y12FT).

- [`trash-names-local-host-differently.md`](trash-names-local-host-differently.md) — The Trash takes the registry's raw
  host name (`trash.rs:437`), so its headings, delete buttons and questions say "this machine" instead of "Local (this
  machine)" (R-TNNA4, R-Y12FT).

- [`capture-refresh-rule-names-two-agents.md`](capture-refresh-rule-names-two-agents.md) — Spec text: R-GFACF says that
  capture passes reconcile Goose and Pi only, but `refresh_report_only_captures` (`service/capture.rs:298`) covers every
  kind whose conversation came from a hook.

- [`spec-for-hides-dropped-dependency-warning.md`](spec-for-hides-dropped-dependency-warning.md) — Maintainer tooling:
  `scripts/spec-for check --warnings --diff` hides check 17's warnings when a change only removes a manifest's `depends`
  entry, since their text (`:4856`) doesn't name the manifest.

- [`spec-for-diff-fails-on-folder-named-branch.md`](spec-for-diff-fails-on-folder-named-branch.md) — Maintainer tooling:
  `diff_inputs` (`scripts/spec-for:2958`) calls `git diff` without `--`, so `--diff` with a branch named like a
  top-level folder ends in git's ambiguous-argument error.

- [`input-method-typing-counts-as-idle.md`](input-method-typing-counts-as-idle.md) — `note_ime_press` (`focus.rs:455`)
  doesn't record activity, so typing only through an input method on a Mac holds back the 15-minute update reminder
  until the next click or ordinary key (R-EJ3YB).

- [`linux-ctrl-alt-non-ascii-keys-dead.md`](linux-ctrl-alt-non-ascii-keys-dead.md) — On Linux, `map_key`
  (`farhelm-input-mapping/src/keys.rs:175`) leaves Ctrl+Alt with a non-Latin or accented letter to text input, which
  drops it, so the terminal gets nothing (R-CAP7W; not in R-PT2FR's list).

- [`right-to-left-style-runs-misplaced.md`](right-to-left-style-runs-misplaced.md) — `paint_line`
  (`vendor/gpui/src/text_system/line.rs:642`) only moves forward through the style runs, so a stretch of Hebrew or
  Arabic text takes the color of its last part and underlines go missing (no rule covers it).

- [`pushed-rename-moves-caret-in-rename-field.md`](pushed-rename-moves-caret-in-rename-field.md) — A rename pushed into
  an untouched Rename field moves the caret to its start (`session_list/rename.rs:439`, `drafts.rs:291`), so the next
  letters land there (R-W077Z, R-RBT5F; needs a small decision).

- [`unopened-session-yolo-question-unseen.md`](unopened-session-yolo-question-unseen.md) — `replace_yolo::shown`
  (`session_list/replace_yolo.rs:148`) draws the YOLO question of a session that isn't open only on its row, so while
  the row is hidden the question shows nowhere (R-1QBY8; needs a small decision).

- [`ordinary-help-covers-open-menu.md`](ordinary-help-covers-open-menu.md) — `vertical_panels` (`layers.rs:2786`) is
  empty for ordinary hover help, so the help of a control next to an open menu or select list can cover its choices
  (R-3Q60E).

- [`launcher-permission-help-cut-before-warning.md`](launcher-permission-help-cut-before-warning.md) — The launcher's
  `?` beside Permissions uses the short help form (`launcher/view/choices.rs:649`), cut at eight lines, so the closing
  warning can be missing (R-5TBDD, R-X68AF).

- [`permission-help-names-wrong-docs-section.md`](permission-help-names-wrong-docs-section.md) — `permission_help`
  (`permission/words.rs:118`) points to "About permission modes" in the docs, where the section is called "Permission
  modes".

- [`unavailable-card-lowercases-farhelm.md`](unavailable-card-lowercases-farhelm.md) — `Notice::heading`
  (`session_pane/unavailable.rs:205`) lowers the whole cause, so the card says "host managed by another farhelm".

- [`reset-choices-rule-omits-restart-with.md`](reset-choices-rule-omits-restart-with.md) — R-QGM1Z
  (`CONTRACT/launch-agent-options.md:104`) says that Reset choices returns to remembered values, but in Restart with it
  restores the session's own settings (`launcher/draft.rs:1001`), as its help says.

- [`results-and-refusals-never-announced.md`](results-and-refusals-never-announced.md) — Settings results
  (`settings/choices.rs:669`), feedback, template saves, the Started pill and other lines have a role but no live
  setting, so no screen reader announces them (needs a small decision).

- [`settings-help-text-silent.md`](settings-help-text-silent.md) — The plain help helpers of Settings
  (`settings/choices.rs:706`), Host settings (`hosts/settings.rs:2235`) and Add host give their text no role, so a
  screen reader can't find it (R-R6TZG for lines that state a consequence).

- [`rule-says-silent-microphone-unnoticed.md`](rule-says-silent-microphone-unnoticed.md) — R-AM9XZ
  (`CONTRACT/environments-sandbox-sessions.md:505`) accepts that a microphone gone silent keeps a sandbox awake without
  limit, but the recording loop fails after five seconds without audio (`farhelm-desktop/src/voice.rs:751`).

- [`uninstall-misses-app-with-override.md`](uninstall-misses-app-with-override.md) — On a Mac, an app opened with
  `FARHELM_DESKTOP_FARHELM` and another data folder holds no lock that `lock_and_recheck` or `hold_versions`
  (`farhelm/src/uninstall.rs:358`, `:264`) tries, so uninstall removes Farhelm while it is open (R-KRH2Q, R-NZQBG; needs
  a small decision).

- [`launcher-rules-not-shown-for-view.md`](launcher-rules-not-shown-for-view.md) — Maintainer tooling:
  `scripts/spec-for` on `launcher/view.rs` does not list `launcher/search/INTERNALS.md`, whose R-RJ347, R-SSYB3, R-N11WK
  and R-GCKJP that file helps implement.

- [`hosts-contract-introduction-outdated.md`](hosts-contract-introduction-outdated.md) — Spec text: the introductions of
  the supervisor's `hosts/CONTRACT.md:65` and `hosts/INTERNALS.md:3` still list a host terminal's runtime and other
  subjects that moved to `hosts/terminal`.

- [`group-count-rule-differs-in-cut-list.md`](group-count-rule-differs-in-cut-list.md) — R-DCSD3
  (`CONTRACT/session-list.md:200`) says that an incomplete group count carries the warning, but in a cut list the app
  shows no group count (`session_list/groups.rs:794`) and warns above the list.

- [`grok-new-race-missing-from-accepted-gaps.md`](grok-new-race-missing-from-accepted-gaps.md) — R-75ND8 and R-3XDE5
  (`CONTRACT/sessions-restart.md:160`, `:171`) list Restart's accepted gaps by ID without R-YA6QK, the Grok `/new` that
  Grok never got to report, so they still call it a bug.

- [`stop-restart-failures-not-announced.md`](stop-restart-failures-not-announced.md) — Someone using a screen reader who
  stops or restarts a session is not told when the host refuses. A red line appears on the row and in the header,
  silently, so a failure sounds the same as success.

- [`attention-update-sends-focus-to-terminal.md`](attention-update-sends-focus-to-terminal.md) — A keyboard user who
  presses Update in the attention list loses the button at once, and focus jumps to the open session's terminal. The Tab
  and Enter meant for the next host go to the agent there.

- [`restart-button-announced-as-resume.md`](restart-button-announced-as-resume.md) — The button that reads Restart is
  called "Resume conversation" for assistive technology, so a person who looks for Restart with a screen reader or says
  "click Restart" may not find it.

- [`transcript-links-and-copying-mouse-only.md`](transcript-links-and-copying-mouse-only.md) — In the transcript of a
  directly shown agent, a keyboard user can scroll but cannot open a link, save a file the agent names, or select and
  copy a reply. Only whole tables can be copied.

- [`transcript-tables-crowd-tab-order.md`](transcript-tables-crowd-tab-order.md) — In a session with many tables, a
  keyboard user tabbing to the prompt stops at each table in the history, one or two presses per table, and the
  transcript scrolls away from the newest output each time.

- [`terminal-links-and-selection-mouse-only.md`](terminal-links-and-selection-mouse-only.md) — A keyboard user cannot
  open a link, download a file an agent printed, or select part of the text in a terminal. For a path Farhelm does not
  recognise there is no command or menu for anyone.

- [`answered-approval-sends-focus-to-terminal.md`](answered-approval-sends-focus-to-terminal.md) — A keyboard user who
  answers one of several waiting requests is moved into the session's terminal and not to the next card, so they lose
  their place, and another Enter goes to the agent there.

- [`build-snapshot-button-loses-focus.md`](build-snapshot-button-loses-focus.md) — When a keyboard user starts Build
  snapshot in Settings, the button disappears and focus jumps to the nearest control, probably another recipe's Build
  button, where a second Enter starts another billed build.

- [`tensorlake-settings-warning-silent.md`](tensorlake-settings-warning-silent.md) — On the Tensorlake page of Settings
  a screen reader gets only "Tensorlake support is experimental", not that the user is responsible for sandboxes that
  keep running and billing, nor the page's help.

- [`leftover-names-missing-for-screen-readers.md`](leftover-names-missing-for-screen-readers.md) — In the Settings lists
  of leftover sandboxes and containers a screen reader gets no names, and every button is just "Delete", so the user
  cannot tell which one they are about to delete until the question opens.

- [`settings-section-leaves-focus-far-away.md`](settings-section-leaves-focus-far-away.md) — A keyboard user who picks a
  section in Settings stays on its button and has to tab past every section below it, 22 presses from Appearance, to
  reach the page's first control. No key leads into the page.

- [`closing-settings-editor-loses-place.md`](closing-settings-editor-loses-place.md) — A keyboard user who closes the
  editor of one credential or recipe lands on the button that adds a new one, not on the item they edited, so they tab
  through the list again and Enter opens a blank form.

- [`template-editor-ignores-enter.md`](template-editor-ignores-enter.md) — Pressing Enter in a template's Name or
  another one-line field does nothing, although it saves in Rename and in Save as template, so a keyboard user has to
  tab past every field and suggestion to reach Save.

- [`shortcuts-dialog-silent-to-screen-readers.md`](shortcuts-dialog-silent-to-screen-readers.md) — Someone using a
  screen reader opens Keyboard shortcuts and gets the group headings but neither the actions nor their keys, so they
  cannot learn a single shortcut from the app.

- [`sidebar-edge-help-omits-keys.md`](sidebar-edge-help-omits-keys.md) — A keyboard user who tabs to the sidebar's edge
  is told to drag it or double-click it, not that Left and Right resize it, and no key resets the width.

- [`some-menus-ignore-home-and-end.md`](some-menus-ignore-home-and-end.md) — Home and End jump to the first and last
  entry in session menus but do nothing in host, Help and template shortcut menus or in any dropdown. Dropdowns also
  ignore typed letters, so choosing an hour takes up to a dozen presses.

- [`menu-key-does-nothing.md`](menu-key-does-nothing.md) — On Linux the Menu key does nothing on a session, a group or a
  host icon. Only Shift+F10 opens their menu, and the Keyboard shortcuts dialog does not list it.

- [`too-new-host-help-hover-only.md`](too-new-host-help-hover-only.md) — A connected host marked "Too new" explains the
  word and the remedy, updating Farhelm on this machine, only when the mouse rests on it. A keyboard user can reach
  neither, and the host's details do not say it.

- [`text-field-help-silent.md`](text-field-help-silent.md) — A screen reader gives a text field's name but not its help,
  so a rule stated only there, such as that a credential's name can't be changed after saving, is learned too late.

- [`agent-help-prints-developer-notes.md`](agent-help-prints-developer-notes.md) — `farhelm agent --help` and
  `farhelm agent create --help` print source-code notes (a Rust attribute, "a plain `String`, not a `PathBuf`"), and the
  one fact a user needs about `--cwd` is buried in them.

- [`notify-says-user-notified-without-alert.md`](notify-says-user-notified-without-alert.md) — An agent that reports
  itself blocked is told "Notified the user." even when no phone alert goes out, which is the default, so it waits for a
  user who is away and was never alerted.

- [`rename-refuses-title-cut-in-table.md`](rename-refuses-title-cut-in-table.md) — The session table cuts titles at 48
  characters, so a rename that copies one is refused, after the user approved it, with "has changed title", and listing
  again shows the same cut title.

- [`agent-command-outside-session-unexplained.md`](agent-command-outside-session-unexplained.md) — Typing
  `farhelm agent sessions` or `farhelm spawn` in an ordinary terminal answers "FARHELM_SUPERVISOR_SOCK is required; …
  will not guess which supervisor to dial" and never says the command works only inside a session.

- [`agent-command-supervisor-down-no-remedy.md`](agent-command-supervisor-down-no-remedy.md) — When Farhelm's service on
  a host is not running, every in-session `farhelm` command prints only a socket path and "Connection refused", without
  saying that sessions are fine or that opening the app brings it back.

- [`lost-reply-says-check-the-session.md`](lost-reply-says-check-the-session.md) — When the answer to a create, clone,
  spawn, template or host change is lost, the advice is to check "the session's current state", but no such session
  exists or is known, so a retry can make a second session.

- [`recipe-create-silent-while-building.md`](recipe-create-silent-while-building.md) — After the user allows
  `farhelm agent create --recipe`, nothing is printed while the sandbox or container is built, and the only line on
  screen says Farhelm waits up to 9 minutes, so a normal build looks stuck.

- [`agent-template-list-hides-recipe-templates.md`](agent-template-list-hides-recipe-templates.md) —
  `farhelm agent templates` leaves out templates that start a sandbox or container without saying so, although agents
  may launch them, so an agent asked to use one tells the user it does not exist.

- [`agent-create-relative-folder-refused-late.md`](agent-create-relative-folder-refused-late.md) —
  `farhelm agent create --cwd ./api` asks the user for approval and then fails with "a relative path would resolve
  against the supervisor process, not the client", without saying to give the full path.

- [`crlf-prompt-file-refused-misleadingly.md`](crlf-prompt-file-refused-misleadingly.md) — A prompt file saved with
  Windows line endings is refused because it contains "control characters other than newline and tab", which does not
  tell the user that the line endings are the problem.

- [`keyed-retry-reports-old-session-created.md`](keyed-retry-reports-old-session-created.md) — When an agent repeats a
  create with a key it used before, the user approves it and the command prints "created …", but the reply is the old
  session, which may have failed or ended long ago.

- [`intent-key-wording-in-create-refusals.md`](intent-key-wording-in-create-refusals.md) — Refusals of a repeated
  create, clone or spawn speak of an "intent key" and "a client bug rather than a merge", words no command, help or
  manual uses for `--idempotency-key`.

- [`agent-restart-refusal-omits-stop-option.md`](agent-restart-refusal-omits-stop-option.md) — `farhelm agent restart`
  on a working session is refused, after the user approved it, with "confirm stopping it and send the restart again with
  that consent", without naming `--stop-if-running`.

- [`agent-host-states-use-internal-words.md`](agent-host-states-use-internal-words.md) — `farhelm agent hosts` prints
  "version-skew" or "unreachable-reprobing" where the app says "Needs update", "Too new" or "Unreachable, retrying", so
  an agent cannot say what to do and the user cannot match its answer.

- [`agent-model-names-not-listed.md`](agent-model-names-not-listed.md) — No agent command lists model names, and
  `--model sol` or a misspelled model is passed on literally without a remark, although the app turns the short name
  into the right model.

- [`agent-session-list-has-no-times.md`](agent-session-list-has-no-times.md) — Agents asked to clean up sessions unused
  for a week cannot do it: `farhelm agent sessions`, even with `--json`, gives no creation or last-activity time,
  although the app shows an age on every row.

- [`agent-manual-never-spells-spawn-command.md`](agent-manual-never-spells-spawn-command.md) — The agent manual lists
  only `farhelm agent …` commands and then talks about "spawn", never writing `farhelm spawn`, so an agent types
  `farhelm agent spawn` and gets a usage error.

- [`custom-permissions-advice-goes-in-circle.md`](custom-permissions-advice-goes-in-circle.md) — `--permissions custom`
  is refused with "custom permission flags are available through launch templates", also while creating a template, and
  no command can set such flags.

- [`wrapper-default-runs-program-named-default.md`](wrapper-default-runs-program-named-default.md) — The agent manual
  says to pass `default` to undo a choice a template set, but `--wrapper default` is taken as a program called
  `default`, and no option removes a template's wrapper.

- [`spawn-refusal-offers-missing-gh-option.md`](spawn-refusal-offers-missing-gh-option.md) — `farhelm spawn` without a
  folder is refused with "--cwd or --gh is required", but spawn has no `--gh` option, so following half of the advice
  fails again.

- [`farhelm-phrase-unknown-to-some-agents.md`](farhelm-phrase-unknown-to-some-agents.md) — The README and the approvals
  guide tell users to type `$farhelm …` to an agent, but OpenCode, Grok, Antigravity in the terminal and custom agents
  are never told what it means, and neither page says so.

- [`agent-session-list-stale-status.md`](agent-session-list-stale-status.md) — `farhelm agent sessions` prints an empty
  STATUS for a session whose state is not known yet and "(stale)" for one on a disconnected host, and neither the manual
  nor the help explains either.

- [`checkout-config-says-start-the-helm.md`](checkout-config-says-start-the-helm.md) — When
  `farhelm helm checkout-config` finds no settings or a different version, it says to "start (or update) the helm",
  which users cannot do, and which is wrong when the command itself is the old part.

- [`second-supervisor-refusal-cites-spec-file.md`](second-supervisor-refusal-cites-spec-file.md) — Running
  `farhelm supervisor run` where Farhelm's service already runs warns about "starting read-only" and fails by citing a
  specification file that users do not have, instead of saying that nothing needs doing.

- [`set-root-home-path-shell-expanded.md`](set-root-home-path-shell-expanded.md) — Typing
  `checkout-config set-root ~/work` as the help suggests stores this computer's own home path for all hosts, because the
  shell replaces `~`, so checkouts on other hosts fail or land in the wrong folder.

- [`empty-first-message-reported-as-started.md`](empty-first-message-reported-as-started.md) — A create or spawn whose
  prompt file or piped input is empty is accepted without a remark, so the caller reports that work has started in a
  session that never got its instructions.

- [`command-refusals-use-launcher-words.md`](command-refusals-use-launcher-words.md) — `--agent claude --yolo` is
  refused with "the launcher is on the agent launch kind", and `--command … --agent bash` with "Choose one on the Agent
  tab", without naming the option that would work.

- [`agent-template-saved-with-unoffered-choices.md`](agent-template-saved-with-unoffered-choices.md) — An agent's
  template write keeps or accepts a model, permission, effort or prompt that the chosen agent type does not offer; the
  user approves it, it is saved, and every later use is refused.

- [`this-machine-misleads-remote-agents.md`](this-machine-misleads-remote-agents.md) — Agents on every host see the
  desktop's computer listed as "this machine", so one asked on a remote host to start something "on this machine" can
  aim at the wrong computer, and the card repeats the same words.

- [`template-first-message-dropped-silently.md`](template-first-message-dropped-silently.md) — Launching a template that
  carries a first message with an agent type that takes none drops the message silently: the session starts idle, and
  neither the card nor the command says so.

- [`agent-create-hides-failed-start.md`](agent-create-hides-failed-start.md) — When a new session's program is missing
  or its clone fails, the agent that asked is told "created", its manual does not say to check, and the session list
  shows only "error", so it tells the user work is under way.

- [`template-host-refusal-omits-host-option.md`](template-host-refusal-omits-host-option.md) — After a host is set up
  afresh, an agent using a template pinned to it gets "its host names an install no host here has", without learning
  that `--host` makes the template work or how to re-pin it.

- [`blocked-session-listed-idle-to-agents.md`](blocked-session-listed-idle-to-agents.md) — A session whose agent
  reported itself blocked is Waiting in the app, but `farhelm agent sessions` lists it as idle or running with no hint,
  so an agent asked "which sessions need me?" leaves it out.

- [`agent-list-calls-many-agents-custom.md`](agent-list-calls-many-agents-custom.md) — The agents' session list labels
  OpenCode, Cursor, Bash, Zsh and every registered custom agent "custom", so an agent asked to act on "my OpenCode
  session" cannot tell which one it is.

- [`agent-container-launch-needs-podman-check.md`](agent-container-launch-needs-podman-check.md) — After a Farhelm
  restart, an agent's request for a container session is refused with "this host needs a Podman check; nothing was
  started" until the user opens New or Settings, which the message does not say.

- [`agent-manual-calls-clone-a-copy.md`](agent-manual-calls-clone-a-copy.md) — The manual and help tell agents that
  clone "copies" a session, not that the conversation, or a sandbox's files, stay behind, so an agent reports a copy
  that knows nothing of the work.

- [`aliased-host-address-called-unregistered.md`](aliased-host-address-called-unregistered.md) — Once a host has an
  alias, an agent or script naming it by its SSH address is told that no such host is registered, though it is, and no
  command shows which listed host has that address.

- [`deleted-session-refusal-says-host-entry.md`](deleted-session-refusal-says-host-entry.md) — Acting on a session that
  was deleted, or whose host was removed, answers only "no such session on this host entry", which names an unknown term
  and says neither what happened nor where to find current sessions.

- [`agent-checkout-refusal-mentions-preview.md`](agent-checkout-refusal-mentions-preview.md) — When a checkout's folder
  is taken while the approval card waits, the agent is told after Allow to "obtain a new preview", which no command
  does; running the same command again would work.

- [`agent-edit-keeps-old-resume-command.md`](agent-edit-keeps-old-resume-command.md) — An agent's edit of a template's
  command leaves its resume command unchanged without a warning, so new sessions run the new command and Restart later
  goes back to the old program or model.

- [`agent-template-name-taken-refusal-unclear.md`](agent-template-name-taken-refusal-unclear.md) — An agent saving an
  ordinary template under a name that a sandbox or container template already uses is told to "Manage recipe templates
  in Farhelm's GUI", never that the name is taken.

- [`environment-scope-refusal-hides-real-reason.md`](environment-scope-refusal-hides-real-reason.md) — In a sandbox or
  container, cloning a neighbouring session or using a template that sets a host is refused with "can only act within
  their own sandbox or container", which hides the reason and what would work.

- [`agent-clone-of-suspended-sandbox-refused.md`](agent-clone-of-suspended-sandbox-refused.md) — An agent's clone of a
  suspended sandbox session is refused until the sandbox is resumed, which no agent command does, while Clone in the app
  works on the same session.

- [`agent-stop-leaves-sandbox-billing-unmentioned.md`](agent-stop-leaves-sandbox-billing-unmentioned.md) — An agent's
  stop of a sandbox session ends the program but leaves the sandbox billing, by default for about 30 minutes and without
  limit if the idle timer is off, and neither card nor reply says so.

- [`mistyped-template-advice-refused-in-environment.md`](mistyped-template-advice-refused-in-environment.md) — An agent
  in a sandbox or container that mistypes a template name is told that `farhelm agent templates` lists them, but that
  command is always refused there.

- [`create-size-refusal-omits-first-message.md`](create-size-refusal-omits-first-message.md) — When a long first message
  puts a create just over the size limit, the refusal names the folder, command, resume command and title, and not the
  message, the only large part.

- [`environment-build-blocks-agents-other-changes.md`](environment-build-blocks-agents-other-changes.md) — While a
  sandbox or container an agent asked for is being built, up to 30 minutes, every other change by that agent is refused,
  so "start three sandboxes" runs one by one, each needing its own approval.

- [`four-environment-builds-silence-host-agents.md`](four-environment-builds-silence-host-agents.md) — While four
  sandboxes or containers requested by agents on one host are being built, every other agent there is refused all
  Farhelm commands, even reporting itself blocked, for up to 30 minutes, and told only to retry.

- [`old-grok-restart-lacks-next-step.md`](old-grok-restart-lacks-next-step.md) — `farhelm agent restart` of an old Grok
  session explains only that Restart is unavailable, while the app and the same refusal for Cursor both say what to do
  instead.

- [`listing-timeout-warns-against-harmless-retry.md`](listing-timeout-warns-against-harmless-retry.md) — A read-only
  agent command that times out, for example because the laptop running Farhelm is asleep, warns that "a retry may or may
  not repeat the request" and gives no next step.

- [`custom-agent-hook-fails-outside-farhelm.md`](custom-agent-hook-fails-outside-farhelm.md) — The guide's sample
  reporting hook for custom agents claims to exit silently outside Farhelm, but where `farhelm` is not on PATH, as on
  every host Farhelm sets up, it fails with "farhelm: not found".

- [`restart-setup-question-hides-benefit.md`](restart-setup-question-hides-benefit.md) — The Restart setup question for
  Grok and Antigravity explains the lasting configuration change but never what declining costs, and Settings calls the
  same thing by other names.

- [`launch-dead-during-setup-check.md`](launch-dead-during-setup-check.md) — After picking Grok or Antigravity, Launch
  can stay grey for up to about twenty seconds with no reason shown when another host is slow.

- [`setup-question-takes-search-typing.md`](setup-question-takes-search-typing.md) — After choosing Grok or Antigravity
  from the launcher's search with Enter, the setup question can take the keyboard, so the next word is lost and Enter
  cancels the question unread.

- [`replace-with-setup-answers-say-launch.md`](replace-with-setup-answers-say-launch.md) — In Replace with, the Restart
  setup question offers Set up and launch and Launch without, although both start the new session and delete the old
  one.

- [`uncaptured-restart-hides-restart-with.md`](uncaptured-restart-hides-restart-with.md) — When Farhelm did not capture
  a terminal agent's conversation, every message offers only Replace, although Restart with can reopen the conversation
  by its ID.

- [`reporter-setup-failure-gives-no-cause.md`](reporter-setup-failure-gives-no-cause.md) — When Farhelm cannot set up
  tracking for a Pi or OMP session, the notification says Restart won't work but gives neither the cause, which Farhelm
  knows, nor a fix.

- [`custom-agent-report-mistakes-blame-farhelm.md`](custom-agent-report-mistakes-blame-farhelm.md) — When a custom
  agent's own script reports its conversation wrongly, the command stays silent and the app asks for feedback instead of
  pointing at the log that holds the reason.

- [`codex-clear-switches-only-at-prompt.md`](codex-clear-switches-only-at-prompt.md) — After switching conversation
  inside Codex without sending a prompt, Restart reopens the previous one while promising to resume this one, and the
  Codex guide says the switch is immediate.

- [`withdrawn-conversation-called-never-captured.md`](withdrawn-conversation-called-never-captured.md) — Once a known
  conversation can no longer be resumed, Farhelm says it never captured it or that a first prompt is still needed, and
  both statements are false.

- [`restored-transcript-does-not-restore-restart.md`](restored-transcript-does-not-restore-restart.md) — After Restart
  is refused because the conversation file was missing, restoring the file does not help, and Restart with asks for an
  ID that Farhelm knows and never shows.

- [`disabled-hooks-restart-promises-availability.md`](disabled-hooks-restart-promises-availability.md) — On a host where
  conversation hooks are turned off, the greyed Restart says it becomes available after the first prompt and asks for
  feedback, though Farhelm knows it never will.

- [`omp-guide-recommends-replace-after-update.md`](omp-guide-recommends-replace-after-update.md) — After an update that
  changes OMP tracking, the guide tells users to use Replace, which starts over, while Farhelm's own notification says
  Restart keeps the conversation.

- [`hook-log-guide-misses-skipped-launches.md`](hook-log-guide-misses-skipped-launches.md) — The guide says a session's
  hook log shows whether hooks were added or skipped, but Farhelm never writes that there and the guide does not say how
  to find the session's ID.

- [`old-muse-restart-help-omits-update.md`](old-muse-restart-help-omits-update.md) — On a host with a Muse older than
  1.4.14, Restart never becomes available, and Farhelm blames a custom command or asks for feedback instead of naming
  the version.

- [`undeclared-command-called-unsupported-agent.md`](undeclared-command-called-unsupported-agent.md) — A session started
  from the Command tab with no agent type, such as plain claude, says that Farhelm can't resume this agent and never
  names the missing agent type as the reason.

- [`corrected-conversation-notice-speaks-ancestors.md`](corrected-conversation-notice-speaks-ancestors.md) — When
  Farhelm corrects which conversation it follows, the notification talks of a process's ancestors, does not say whether
  anything is needed, and never becomes resolved.

- [`claude-disabled-hooks-warning-misleads.md`](claude-disabled-hooks-warning-misleads.md) — For users whose Claude
  settings disable hooks, Farhelm warns in every Claude session and suggests a custom command or feedback, never the
  setting that stops Restart from working.

- [`goose-session-id-forgets-conversation.md`](goose-session-id-forgets-conversation.md) — Entering a session ID in a
  Goose session's Restart with makes Farhelm forget the current conversation, and a mistyped or outside ID leaves
  Restart unavailable without any warning.

- [`unsupported-omp-start-promises-restart.md`](unsupported-omp-start-promises-restart.md) — When OMP is started in a
  way Farhelm cannot follow, such as an npm script, Restart keeps promising to become available and nothing names the
  start command as the reason.

- [`grok-restart-reason-too-technical.md`](grok-restart-reason-too-technical.md) — Hovering over the greyed Restart of a
  new Grok Build session shows several sentences about verified records and IDs instead of saying to wait for the first
  reply.

- [`grok-home-mismatch-hides-hook-failure.md`](grok-home-mismatch-hides-hook-failure.md) — If GROK_HOME is set only in
  the shell's startup file, Farhelm installs Grok's hooks in the wrong folder, reports success, and Restart never works,
  with no hint about the folder.

- [`slow-codex-wrapper-stopped-in-silence.md`](slow-codex-wrapper-stopped-in-silence.md) — A Codex wrapper that
  downloads or starts something on first use runs unseen, reads Idle after a few seconds, and is stopped after 30
  seconds (`supervisor/src/launch.rs:1819`) with advice about argument pass-through instead of the time limit.

- [`remote-mac-claude-reads-signed-out.md`](remote-mac-claude-reads-signed-out.md) — On a remote Mac, a Claude login
  made at the Mac's own screen is in its keychain, which Farhelm's background service (`provisioning/macos.rs:95`)
  likely cannot read, so sessions may ask for a login again with no explanation in the app or docs.

- [`claude-lock-delays-trusted-folder-launch.md`](claude-lock-delays-trusted-folder-launch.md) — With Claude folder
  trust on and a leftover `~/.claude.json.lock`, starting Claude in an already trusted folder stays blank for 12
  seconds, then says Farhelm did not mark it trusted (`claude/trust.rs:281`) without naming the lock.

- [`mac-sessions-keep-terminal-exports.md`](mac-sessions-keep-terminal-exports.md) — If the Mac app is opened from a
  terminal, every variable exported there reaches all local sessions until the background service is replaced
  (`farhelm-desktop/src/lib.rs:1409`), even after reopening Farhelm normally or removing the line from the shell's
  startup files.

- [`grok-launch-refusal-hides-missing-program.md`](grok-launch-refusal-hides-missing-program.md) — Launching Grok where
  it is not installed, or where its first start takes over 5 seconds, says to check `grok --version` and upgrade from
  1.x (`supervisor/src/launch.rs:2222`), never that it was not found or ran out of time.

- [`changed-login-shell-not-picked-up.md`](changed-login-shell-not-picked-up.md) — After `chsh` on a Linux host with
  systemd 255 or later, new sessions and tabs keep using the old login shell, likely until the host restarts, because
  Farhelm trusts its service's own `SHELL` (`supervisor/src/launch.rs:615`) over the account's setting.

- [`shell-aliases-ignored-without-saying.md`](shell-aliases-ignored-without-saying.md) — An agent started through a
  shell alias, or a post-clone command using a function such as `nvm` (`supervisor/src/launch.rs:3138`), works in the
  user's terminal but is not found by Farhelm, and no message, setting or docs page mentions aliases or functions.

- [`bash-startup-noise-blamed-for-failure.md`](bash-startup-noise-blamed-for-failure.md) — On hosts with bash, agents
  Farhelm draws itself likely show bash's harmless "cannot set terminal process group" and "no job control in this
  shell" at each start, and a silent start failure quotes them as its cause (`launch_artifacts.rs:77`,
  `direct_agent/runtime.rs:1121`).

- [`glance-clears-blocked-agent-mark.md`](glance-clears-blocked-agent-mark.md) — Clicking a session whose agent reported
  itself blocked clears its red Waiting mark at once, though nothing was answered; it then reads Idle like finished work
  and leaves the Waiting filter, so the stuck agent is easily forgotten.

- [`waiting-session-opens-on-shell-tab.md`](waiting-session-opens-on-shell-tab.md) — Clicking a session because its
  agent waits or is blocked opens the shell tab last used there, focused, with no mark on the Agent tab; a blocked
  agent's red mark is then cleared though the user never saw the agent.

- [`waiting-limits-named-only-under-ntfy.md`](waiting-limits-named-only-under-ntfy.md) — The Session waiting sound
  promises a bell when a session waits, and the Waiting filter says 'No waiting sessions', but for Grok, OMP, Goose, Pi
  and custom agents Farhelm cannot tell; only the ntfy form says so.

- [`shell-pause-rings-turn-finished.md`](shell-pause-rings-turn-finished.md) — With the Turn finished sound on, a shell
  or plain command rings whenever its screen has been still for a few seconds: after a half-typed command, or each time
  a log pauses, though the setting speaks of an agent.

- [`older-claude-plan-approval-reads-idle.md`](older-claude-plan-approval-reads-idle.md) — On Claude versions up to
  about 2.1.339, a finished plan waiting for approval reads Idle instead of Waiting, so no sound or phone alert tells
  the user; newer versions word the screen in a way Farhelm recognizes.

- [`open-claude-menu-reads-waiting.md`](open-claude-menu-reads-waiting.md) — Leaving some Claude menus open, such as
  /permissions on older versions, makes the session read Waiting, rings the bell and can send a phone alert, though
  Claude asked nothing.

- [`restart-startup-marks-session-unread.md`](restart-startup-marks-session-unread.md) — Restarting old sessions without
  opening them, such as several marked ones after a reboot, can turn them unread with an age of seconds and play the
  finished sound, though each agent only drew its start screen.

- [`quick-second-question-not-announced.md`](quick-second-question-not-announced.md) — If the user answers an agent's
  question and leaves, and the agent asks again within about two seconds, Farhelm sees one long wait: no bell rings and
  no phone alert is sent for the second question.

- [`failed-turn-looks-finished.md`](failed-turn-looks-finished.md) — When an Antigravity (Farhelm) turn fails, for
  example on a quota limit, its row goes to Idle and rings the finished sound like a completed one; only the transcript
  says that it failed.

- [`text-size-buttons-hide-limit.md`](text-size-buttons-hide-limit.md) — At the smallest (9) and largest (28) terminal
  text size the minus or plus button looks and explains itself as usual, but pressing it does nothing, so it seems
  stuck.

- [`window-past-edge-loses-size.md`](window-past-edge-loses-size.md) — If the Mac window hangs even slightly over a
  screen edge when Farhelm quits, the next launch drops its size as well as its place and opens a centered 1100 by 760
  window.

- [`mac-menu-lacks-settings.md`](mac-menu-lacks-settings.md) — A Mac user who presses Cmd+, or opens the app menu to
  find Settings finds nothing there; Check for Updates and Help are missing from the menu bar too, and Settings has no
  shortcut at all.

- [`full-screen-lost-at-relaunch.md`](full-screen-lost-at-relaunch.md) — A user who keeps Farhelm in full screen gets an
  ordinary window after every relaunch, including Restart to update, and has to enter full screen again.

- [`open-dialog-freezes-window-bar.md`](open-dialog-freezes-window-bar.md) — With any dialog open the window cannot be
  dragged by its top, so a user cannot uncover what they need for the dialog; where Farhelm draws its own title bar on
  Linux, Minimize and Close are dead too.

- [`title-double-click-ignores-mac-setting.md`](title-double-click-ignores-mac-setting.md) — A Mac user who set title
  bar double-clicks to minimize or do nothing still gets Farhelm's window zoomed.

- [`cmd-w-listed-twice-unexplained.md`](cmd-w-listed-twice-unexplained.md) — On a Mac, Keyboard shortcuts shows Cmd+W
  beside both Delete session and Close terminal tab without saying when it does which, so a user can press it for a tab
  and hit Delete.

- [`shortcut-list-omits-paste-and-scroll.md`](shortcut-list-omits-paste-and-scroll.md) — The in-app shortcut list omits
  the only keys that scroll a terminal's history, and on Linux ordinary paste too, without saying the list is
  incomplete, so users conclude they do not exist.

- [`linux-has-no-new-session-shortcut.md`](linux-has-no-new-session-shortcut.md) — Linux users have shortcuts for
  templates, rename, delete and tabs but none for New session, and the shortcut list just leaves the row out without
  naming the quick switcher as another way.

- [`welcome-denies-remote-macs.md`](welcome-denies-remote-macs.md) — Welcome says agents run on your Mac and on any
  Linux box you can SSH to, so a new user with a second Mac concludes it is not supported, although it is.

- [`rail-notices-lack-date-and-session.md`](rail-notices-lack-date-and-session.md) — Most entries in the rail's
  notifications show no date, and a Delete's cleanup notice names only the host, so after some time away the user cannot
  tell which deleted session it is about.

- [`wide-sidebar-hides-terminal.md`](wide-sidebar-hides-terminal.md) — After the sidebar is widened on a big screen, a
  half-screen window leaves most of the terminal past its right edge, with no scrollbar or other sign that it can be
  scrolled sideways.

- [`sidebar-drag-dead-when-rail-expanded.md`](sidebar-drag-dead-when-rail-expanded.md) — With host names showing in a
  window under about 880 pixels, dragging the sidebar's edge moves nothing for a long stretch, yet the width is saved
  and the session list is a different size later.

- [`text-fields-lack-right-click-menu.md`](text-fields-lack-right-click-menu.md) — Right-clicking any text field shows
  no Cut, Copy, Paste or Select All, so a mouse user who wants to paste a token or an address gets no response and may
  think pasting is blocked.

- [`reconnect-discards-typed-text.md`](reconnect-discards-typed-text.md) — When the app's internal connection breaks and
  recovers, the open dialog closes and a half-typed prompt, template or feedback message is gone; the notice speaks only
  of actions that may not have gone through.

- [`shown-hover-help-goes-stale.md`](shown-hover-help-goes-stale.md) — Hover help keeps the words it opened with: a user
  waiting over Start still reads "Loading recipes…" after the button is ready, and a status dot's help goes on naming
  the old status.

- [`click-hides-disabled-button-reason.md`](click-hides-disabled-button-reason.md) — Many greyed buttons explain
  themselves only in hover help, and a click removes that help until the pointer leaves and returns, so a user who tries
  the button gets no answer.

- [`reconnected-banner-reads-as-disconnected.md`](reconnected-banner-reads-as-disconnected.md) — Once the window has
  reconnected by itself, a banner that stays until dismissed says "Lost connection to the helm", so the user thinks it
  is still disconnected.

- [`interface-text-cannot-be-enlarged.md`](interface-text-cannot-be-enlarged.md) — Only terminal text can be enlarged;
  the session list, menus, dialogs and Settings stay at 11 to 14 pixels, so a user with weak eyesight must rescale the
  whole display.

- [`add-host-dialog-closes-unexplained.md`](add-host-dialog-closes-unexplained.md) — While the user checks or edits the
  host an agent asked to add, the Add host dialog can close by itself when the request runs out, taking the edited
  address with it. No message says the request expired or that no host was added.

- [`always-allow-leaves-waiting-cards.md`](always-allow-leaves-waiting-cards.md) — After 'Always allow' the next card
  already waiting from the same host opens with the same question and the same button. Nothing says the setting is now
  on and covers only later requests, so the choice looks as if it failed.

- [`custom-flags-card-says-yolo.md`](custom-flags-card-says-yolo.md) — A launch or restart card for an agent with custom
  permission flags is labelled YOLO even when the flags make it read-only. The card never says that Farhelm simply has
  not read the flags.

- [`closing-review-host-denies-request.md`](closing-review-host-denies-request.md) — After 'Review host…' on an agent's
  request, closing the Add host dialog to check something declines the request for good. Cancel's help says only 'Close
  without adding a host', and the agent is told the user said no.

- [`approval-cards-use-internal-agent-names.md`](approval-cards-use-internal-agent-names.md) — Approval cards call
  agents 'antigravity-acp', 'grok' or 'custom' plus a registration ID, where the app says 'Antigravity (Farhelm)', 'Grok
  (old)' or the user's own name. The user can't be sure which agent they are allowing.

- [`approval-count-always-says-one.md`](approval-count-always-says-one.md) — The approval card's counter always reads '1
  of 3 waiting', even after the user opens the second or third request. It looks like a position that never moves, as if
  the press had not worked.

- [`add-host-shows-blank-alias.md`](add-host-shows-blank-alias.md) — When an agent asks to add a host without an alias,
  the Add host dialog lists 'Alias to add' with nothing under it, which reads as something that failed to load. It
  doesn't say what the host will be called.

- [`take-over-advice-names-open-dialog.md`](take-over-advice-names-open-dialog.md) — If another Farhelm manages the host
  an agent asked to add, the dialog titled Add host says 'Add it yourself with Add host to take it over'. Pressing Add
  again only repeats that; nothing says to close it and start again.

- [`restart-card-omits-busy-state.md`](restart-card-omits-busy-state.md) — A Restart card says only 'If busy: Cancel' or
  'If busy: Stop it first'. It doesn't say the session is working now, so Allow may do nothing or cut off work in
  progress, and 'Cancel' can be read as cancelling that work.

- [`template-card-yolo-unwarned.md`](template-card-yolo-unwarned.md) — When an agent sets a launch template's
  permissions to YOLO, the card shows a small grey 'YOLO' like any other value. On a launch card the same choice is
  amber with a shield, so the lasting change gets less warning.

- [`waiting-request-headers-look-identical.md`](waiting-request-headers-look-identical.md) — The list of other waiting
  requests shows only the kind of action and the host. Three requests from one machine read word for word the same, and
  the user must open each to learn which session asks and about what.

- [`add-host-refusal-line-stays-stale.md`](add-host-refusal-line-stays-stale.md) — If 'Review host…' is refused because
  a dialog is open or a host change is running, the card's red line stays after that has ended. The card keeps reporting
  a block that is gone until the user presses the button again.

- [`impossible-agent-restart-still-asks.md`](impossible-agent-restart-still-asks.md) — An agent's restart of a session
  that can't resume, such as a shell, still asks the user under the heading 'Restart a session, resuming its
  conversation'. The user allows it and it is then refused, without the window saying so.

- [`doomed-agent-requests-still-ask.md`](doomed-agent-requests-still-ask.md) — Farhelm asks the user to allow agent
  requests it already knows will be refused: a session on an offline host, a rename based on an old title, a host alias
  already in use. The user allows, and nothing happens.

- [`missing-launch-folder-still-asks.md`](missing-launch-folder-still-asks.md) — When an agent mistypes the folder for a
  new session, the user usually gets a card, allows it, and only then is the launch refused because the folder doesn't
  exist. The corrected attempt then needs a second approval.

- [`agent-adds-host-already-listed.md`](agent-adds-host-already-listed.md) — An agent asks to add a host that is already
  in the list. The user gets a card and the Add host dialog, is refused there and cancels. The agent is then told the
  user declined, and never learns that the host exists.

- [`agent-removes-host-holding-containers.md`](agent-removes-host-holding-containers.md) — An agent's request to remove
  a host that still has containers or recipe images asks the user, and the card promises that Farhelm will forget the
  host. After Allow it is always refused, and only the agent hears why.

- [`approval-card-cannot-open-asker.md`](approval-card-cannot-open-asker.md) — An approval card names the asking session
  as plain text that can't be clicked, the session list doesn't mark it, and its copied ID finds nothing in the quick
  switcher. To see why an agent asks, the user must hunt for it by title.

- [`clone-card-promises-full-copy.md`](clone-card-promises-full-copy.md) — An agent's clone request is headed 'Start a
  copy of a session', but only the launch settings are copied. The card never says that the conversation, and a
  sandbox's files, stay behind.

- [`sandbox-card-offers-equal-grants.md`](sandbox-card-offers-equal-grants.md) — For an agent inside a sandbox or
  container, a session card offers both 'Always allow on <host> only' and 'Always allow from <host>'. Both grant the
  same there, but the first one's help suggests the other reaches further.

- [`delete-card-claims-saved-history.md`](delete-card-claims-saved-history.md) — An agent's Delete card is headed
  'Delete a session and its saved history'. On an ordinary host Farhelm removes only its own records, and the agent's
  saved conversation stays on disk, so the user may refuse or allow for a wrong reason.

- [`retried-create-card-looks-new.md`](retried-create-card-looks-new.md) — When an agent's command times out after the
  user allowed it, the retry that Farhelm recommends shows a second, equal 'Start a new session' card. If the user
  denies it, the agent is told nothing was done, although the session runs.

- [`inherited-wrapper-blamed-on-agent.md`](inherited-wrapper-blamed-on-agent.md) — When an agent copies a session that
  the user started through their own wrapper command, the card says 'The agent supplied this wrapper'. The user is
  warned about their own setting as if the agent had added it.

- [`clone-refusal-blames-owner-change.md`](clone-refusal-blames-owner-change.md) — If the source session's host briefly
  reconnects while a clone waits for approval, the allowed clone fails with 'the source session's owner changed while it
  was being read'. No owner changed; only the connection dropped and came back.

- [`reconnect-voids-waiting-launch-approval.md`](reconnect-voids-waiting-launch-approval.md) — If the host a session is
  to start on briefly reconnects while the launch card waits, the card stays up and looks normal but can't succeed.
  Allow is taken, nothing starts, and a retry brings an identical card.

- [`agent-batches-ask-one-by-one.md`](agent-batches-ask-one-by-one.md) — 'Restart all sessions that run codex', an
  example Farhelm gives, asks for each session on its own card, one after the other, and never says more will follow. A
  user who allows the first and leaves finds the job undone.

- [`template-delete-card-omits-shortcuts.md`](template-delete-card-omits-shortcuts.md) — Allowing an agent to delete a
  launch template also removes its quick launch mark and number key. The card doesn't say so, and agents are told to
  delete and recreate a template for some edits, so a shortcut can vanish unexplained.

- [`commands-switch-help-omits-exceptions.md`](commands-switch-help-omits-exceptions.md) — The help for 'Run farhelm
  commands without asking' says only host changes still ask. New sandboxes, agent-chosen wrappers and some template
  edits still ask too, on cards that don't say why, so the setting looks broken.

- [`interrupted-agent-request-stays-approvable.md`](interrupted-agent-request-stays-approvable.md) — After the user
  interrupts or stops an agent that was waiting for approval, its card stays and Allow still acts. Until it is answered
  or expires, that session's corrected request is refused, and the user may allow the wrong one.

- [`link-card-text-unreachable-by-keyboard.md`](link-card-text-unreachable-by-keyboard.md) — When an agent asks to open
  a very long link, the end of the address can be hidden below the visible part of the card. No key scrolls it, so a
  keyboard user can press Allow but can't read the rest.

- [`enter-promises-reconnect-that-needs-button.md`](enter-promises-reconnect-that-needs-button.md) — When a chat
  session's connection has stopped for good and waits for the Reconnect button, pressing Enter still says 'Try again
  once it reconnects', so the user waits for something that will not happen by itself.

- [`launch-prompt-hidden-while-agent-starts.md`](launch-prompt-hidden-while-agent-starts.md) — While an Antigravity
  (Farhelm) session starts, the prompt typed in the launcher is shown nowhere although later prompts are listed as
  queued, so the user may type the task again and both copies are sent.

- [`hung-agent-start-shows-only-starting.md`](hung-agent-start-shows-only-starting.md) — While an Antigravity (Farhelm)
  agent starts, the pane shows a motionless 'Starting…' with no elapsed time, and nothing ever says that the start is
  taking too long or that Stop is the way out, while prompts go on being queued.

- [`loaded-conversation-loses-approvals-and-files.md`](loaded-conversation-loses-approvals-and-files.md) — When Restart
  has the agent replay its conversation, the chat loses the user's approvals and refusals, form answers, times and
  attached files without saying so, and a replayed attachment reads 'unhandled user_message_chunk content'.

- [`closed-chat-line-lacks-next-step.md`](closed-chat-line-lacks-next-step.md) — When a chat agent failed to start or
  its session was lost, the line in the editor's place names no next step, and 'Lost connection to the agent' reads like
  a network drop that will mend itself although it is final.

- [`guarded-failure-recommends-yolo-misleadingly.md`](guarded-failure-recommends-yolo-misleadingly.md) — When Guarded
  can't be applied, a chat agent's error names only a YOLO launch as the way on and says it runs the agent 'in that
  mode', for example plan, although YOLO starts it with permission checks off.

- [`first-prompt-runs-on-other-model.md`](first-prompt-runs-on-other-model.md) — If a chat agent does not offer the
  model chosen in the launcher, Farhelm shows one line that doesn't name the model in use and sends the first prompt at
  once, so the work runs on a model the user did not choose.

- [`stopped-turn-releases-queued-prompts.md`](stopped-turn-releases-queued-prompts.md) — Ctrl+C or Stop turn while
  prompts are queued behind a question ends the turn and immediately sends those prompts, so the agent the user just
  stopped goes back to work without a word that this would happen.

- [`user-stop-shown-as-failed-turn.md`](user-stop-shown-as-failed-turn.md) — After the user stops a working Antigravity
  (Farhelm) session, the chat ends with 'the agent ended before it finished the turn' and 'The turn failed' in red, and
  nothing there says that the user stopped it.

- [`failed-clear-sends-waiting-prompt.md`](failed-clear-sends-waiting-prompt.md) — If the agent can't open a new
  conversation, a prompt typed right after /clear is sent to the old conversation in the same step that reports the
  failure, so the user can't take it back first.

- [`restart-help-cites-missing-conversation-id.md`](restart-help-cites-missing-conversation-id.md) — When a new
  Antigravity (Farhelm) session never started, the greyed-out Restart sends the user to Restart with… for a conversation
  ID that 'its error message includes', but there is no conversation and no ID; Replace comes last.

- [`agent-host-wording-blames-machine.md`](agent-host-wording-blames-machine.md) — Warnings and refusals in Antigravity
  (Farhelm) sessions say 'the agent's host' for a hidden helper process, while a host is a machine everywhere else in
  Farhelm, so users look for a network problem that does not exist.

- [`terminal-host-start-error-unreadable.md`](terminal-host-start-error-unreadable.md) — On an overloaded machine,
  launching or restarting a chat agent fails with 'the terminal host did not start: it did not report readiness within
  20s', which names nothing the user knows and doesn't say to try again.

- [`start-failure-uses-protocol-terms.md`](start-failure-uses-protocol-terms.md) — When a chat agent dies while
  starting, the session's error reads 'the agent ended before its session opened', about a session the user has open,
  and doesn't say that Replace is what to do next.

- [`crashed-chat-agent-hides-error-output.md`](crashed-chat-agent-hides-error-output.md) — A chat agent that dies in the
  middle of a conversation leaves only 'The agent ended (exit code 1)', although Farhelm holds the last lines it wrote
  about why and shows them nowhere.

- [`lost-chat-agent-called-missing-terminal.md`](lost-chat-agent-called-missing-terminal.md) — If the process holding a
  chat agent dies, the conversation disappears behind a card about 'this session's terminal', which this session never
  had, and nothing says that the text on screen a moment ago can't come back.

- [`startup-output-stops-at-forty-lines.md`](startup-output-stops-at-forty-lines.md) — While a new checkout for a chat
  agent is prepared, the pane stops showing output after 40 lines without saying so, so a long dependency install looks
  stuck behind a still 'Starting…'.

- [`restarted-line-shown-before-restart-succeeds.md`](restarted-line-shown-before-restart-succeeds.md) — A Restart
  writes 'Restarted: the conversation continues below' before the agent has answered, so when it can't resume, the chat
  shows that line directly above 'Restart could not continue conversation', once more per attempt.

- [`restart-erases-waiting-question-unrecorded.md`](restart-erases-waiting-question-unrecorded.md) — Restarting a chat
  agent that is waiting on a question or approval removes the card and leaves no record of what was asked, and the agent
  then sits idle although the chat says the conversation continues.

- [`clear-hold-refusal-advises-discarding-prompts.md`](clear-hold-refusal-advises-discarding-prompts.md) — When Restart
  is refused because prompts wait for a /clear to finish, it says to 'stop the agent to give them up' and doesn't
  mention that Escape puts each prompt back in the editor, after which Restart works.

- [`returned-prompt-loses-its-files.md`](returned-prompt-loses-its-files.md) — When a prompt is taken back or refused
  after you have started typing, only its words are kept: you are told how many files to attach again but not which,
  though the app still has them.

- [`unconfirmed-prompt-note-omits-up.md`](unconfirmed-prompt-note-omits-up.md) — After a dropped connection or a
  restart, the note beside a draft reads "Connection dropped before confirmation" and a quote, without saying the prompt
  may have run or that Up recalls it.

- [`too-long-refusal-names-no-limit.md`](too-long-refusal-names-no-limit.md) — Pasting a long log into an Antigravity
  (Farhelm) prompt gives "This prompt is too long to send. Shorten it and try again.", without the limit, the size, or
  the hint that it can go as a file.

- [`queue-refusals-advise-pointless-waiting.md`](queue-refusals-advise-pointless-waiting.md) — When queued prompts hit a
  limit behind a permission request, Farhelm says to try again once the turn finishes, but nothing will finish until the
  user answers the request.

- [`size-refusal-outlives-its-cause.md`](size-refusal-outlives-its-cause.md) — The warning that a prompt is too long, or
  that too many are queued, stays up after the draft is shortened or cleared or the queue empties, so the prompt still
  looks impossible to send.

- [`queued-prompt-shows-first-line-only.md`](queued-prompt-shows-first-line-only.md) — A multi-line prompt waiting for a
  directly integrated agent shrinks to its first line, with no mark that there is more and no way to open it.

- [`queued-prompt-take-back-undiscoverable.md`](queued-prompt-take-back-undiscoverable.md) — A queued prompt has no
  button, menu or hint for removing it; Escape does so, but only for the newest and only into an empty editor, and
  nothing on screen says it.

- [`up-copies-queued-prompt-instead.md`](up-copies-queued-prompt-instead.md) — Up shows a copy of a prompt that is still
  queued; correcting it and pressing Enter leaves the wrong one waiting ahead, so the agent gets both.

- [`ctrl-c-leaves-files-stops-turn.md`](ctrl-c-leaves-files-stops-turn.md) — Ctrl+C clears a draft's text but leaves its
  attached files; pressing it again to clear those stops the agent's running turn instead.

- [`escape-dead-with-file-and-queue.md`](escape-dead-with-file-and-queue.md) — With a file attached and a prompt queued,
  Escape neither takes the prompt back nor stops the turn, and nothing says why.

- [`undo-lost-after-ctrl-c.md`](undo-lost-after-ctrl-c.md) — In the prompt editor, Undo does nothing after Ctrl+C clears
  a draft, and stepping through old prompts with Up and Down erases the draft's undo history.

- [`returned-prompt-note-not-dismissible.md`](returned-prompt-note-not-dismissible.md) — An amber note such as "Rejected
  by the host (Up recalls it)" stays above the prompt editor until the next prompt is sent; the user can't close it
  after reading it.

- [`failed-attachment-talks-of-paths.md`](failed-attachment-talks-of-paths.md) — In an Antigravity (Farhelm) prompt, a
  failed upload ends with "not uploaded, and no path was inserted", though files there are attached and never inserted
  as paths.

- [`attachment-limit-message-goes-stale.md`](attachment-limit-message-goes-stale.md) — Adding a file to a full prompt
  says "only 0 of 32 attachment slots left", with no advice, and still says so after the user removes attachments to
  make room.

- [`closed-session-file-refusal-unnamed.md`](closed-session-file-refusal-unnamed.md) — Dropping a file on a session
  whose agent has ended repeats the sentence already on screen and never says that the file was not attached.

- [`attachment-chip-click-removes-it.md`](attachment-chip-click-removes-it.md) — The whole label of an attached file is
  its remove button, with no undo, no preview and no way to read a long name, so users can't check which screenshot they
  attached.

- [`attached-files-hidden-without-cue.md`](attached-files-hidden-without-cue.md) — The list of attached files shows
  three rows, or one while a permission request waits, and hides the rest with no scrollbar or count, so files look lost
  or go out unnoticed.

- [`removed-recording-leaves-its-instruction.md`](removed-recording-leaves-its-instruction.md) — Taking a voice
  recording off a draft leaves Farhelm's own "listen to the recording" instruction in the text, and Enter sends it to
  the agent with no recording.

- [`agent-command-descriptions-unreadable.md`](agent-command-descriptions-unreadable.md) — The slash menu cuts an agent
  command's name and description to about 40 characters, and hovering shows only "Send this command to the agent as a
  prompt", so users can't read what the command does.

- [`capitalized-model-command-sent-as-prompt.md`](capitalized-model-command-sent-as-prompt.md) — The slash menu lists
  `/model` for `/Model`, but adding a value closes the menu and Enter sends the text to the agent as a prompt instead of
  changing the model.

- [`slash-command-gives-no-progress-sign.md`](slash-command-gives-no-progress-sign.md) — After `/clear` or `/model`, the
  command vanishes and the old conversation and model stay on screen until the agent answers; if the connection drops
  first, nothing says the command was lost.

- [`agent-command-argument-hint-dropped.md`](agent-command-argument-hint-dropped.md) — Farhelm drops an agent command's
  argument hint, so the menu shows it like any other and Enter sends the bare command at once, spending a turn on an
  incomplete request.

- [`prompt-strip-explains-nothing-on-hover.md`](prompt-strip-explains-nothing-on-hover.md) — On an Antigravity (Farhelm)
  session's prompt strip, nothing explains "exp", shows a cut model name in full or says that `/model` and `/effort`
  change the settings; hovering and clicking do nothing.

- [`recalled-slash-prompt-shows-emoji-codes.md`](recalled-slash-prompt-shows-emoji-codes.md) — Up on an old prompt that
  starts with a slash shows joined emoji and the joining marks of some scripts as codes such as `<U+200D>`, and Enter
  sends the codes to the agent.

- [`refused-setting-reported-out-of-sight.md`](refused-setting-reported-out-of-sight.md) — Choosing a model or effort
  empties the editor as if it worked; if the host or agent refuses, the reason appears only at the end of the
  conversation, unseen by anyone who has scrolled up.

- [`menu-lists-settings-agent-lacks.md`](menu-lists-settings-agent-lacks.md) — The slash menu always lists `/model` and
  `/effort`; for an agent or model without that setting, picking one only then says that it doesn't exist.

- [`effort-refusal-blames-agent-not-model.md`](effort-refusal-blames-agent-not-model.md) — When only the current model
  takes no effort, `/effort` answers "This agent doesn't have an effort setting.", which hides that another model would
  offer one.

- [`closed-slash-menu-never-returns.md`](closed-slash-menu-never-returns.md) — After a click elsewhere or a session
  switch closes the slash menu, Enter on `/model ` does nothing, `/mod` goes out as a prompt, or a message says to
  "Choose again" with no list to choose from.

- [`slash-menu-key-hint-never-shown.md`](slash-menu-key-hint-never-shown.md) — The line "Enter runs · Tab completes ·
  Esc closes" appears only while the agent reports no settings and nothing is queued, so the menu doesn't say that Enter
  runs a command at once.

- [`agent-commands-past-sixty-four-missing.md`](agent-commands-past-sixty-four-missing.md) — If an agent offers more
  than 64 commands, the rest never appear in the slash menu and nothing says so, so a user takes a custom command for
  not installed.

- [`refused-setting-warning-shows-raw-ids.md`](refused-setting-warning-shows-raw-ids.md) — When an agent refuses a
  `/effort` or `/model` change, the warning names the setting and the choice by internal IDs such as `thought_level`,
  not by the words the menu used.

- [`permission-mode-shown-not-changeable.md`](permission-mode-shown-not-changeable.md) — An Antigravity (Farhelm)
  session shows Permissions beside Model and Effort, but unlike those it has no command to change it, and nothing says
  that Restart with is the way.

- [`undelivered-prompt-quote-escapes-apostrophes.md`](undelivered-prompt-quote-escapes-apostrophes.md) — The warning
  that names an undelivered prompt shows `don\'t` for "don't" and codes for some accents and joined emoji, so the only
  surviving piece of the prompt looks corrupted.

- [`queued-prompts-released-all-at-once.md`](queued-prompts-released-all-at-once.md) — When a permission request is
  answered, all prompts queued behind it go to Antigravity in one step, each marking the one before as finished, instead
  of being worked through in order.

- [`form-hides-answer-limits.md`](form-hides-answer-limits.md) — An agent's question form knows the limits of an answer
  (date notation, number range, number of choices) but tells the user only after refusing one, and says
  `Select all that apply` when only two may be chosen.

- [`number-answer-refuses-usual-spellings.md`](number-answer-refuses-usual-spellings.md) — In an agent's number
  question, `.5`, `5.`, `+2.5` or `1,000` is refused with only `Enter a number`, so the user is not told what is wrong
  with the number they entered.

- [`form-text-cannot-be-copied.md`](form-text-cannot-be-copied.md) — While an agent's question waits, none of its text
  can be selected or copied, so an address, path or command it asks about has to be retyped before the user can look it
  up.

- [`form-key-line-misstates-keys.md`](form-key-line-misstates-keys.md) — A question form's key line never says that Tab
  reaches the `Other` box or that Shift+Enter breaks a line, and with focus on a button it still offers Space as
  `Select`, although Space then presses that button.

- [`form-and-menu-overflow-unmarked.md`](form-and-menu-overflow-unmarked.md) — An agent's question form or command menu
  that is taller than its space is cut off with nothing to show that more follows, so options go unnoticed, and Enter
  can send a suggested option that was never in view.

- [`form-double-click-skips-question.md`](form-double-click-skips-question.md) — Double-clicking Next or Skip in an
  agent's multi-question form moves on two questions, so the one in between goes by unanswered, and a double-clicked
  Skip also erases an answer it already had.

- [`permission-request-text-cannot-be-copied.md`](permission-request-text-cannot-be-copied.md) — The text of a waiting
  permission request from an agent in the Farhelm interface can't be selected or copied, so a user who wants to check a
  command before allowing it has to retype it or allow it unchecked.

- [`repeated-approve-key-types-in-prompt.md`](repeated-approve-key-types-in-prompt.md) — A user approving several
  requests in a row with `y` who presses it a moment too early types a `y` into the prompt editor; the answer keys then
  stop working, and Enter sends the stray letter to the agent.

- [`click-on-permission-text-takes-keys.md`](click-on-permission-text-takes-keys.md) — After a click on the text of an
  agent's permission request, the arrows and Enter no longer choose an answer and typing goes nowhere, while the request
  still says `↑↓ then Enter`.

- [`approval-card-silences-question-form.md`](approval-card-silences-question-form.md) — While one of Farhelm's approval
  cards waits, Submit, Decline and Cancel question in an open question form look usable but do nothing, and nothing says
  that the approval has to be answered first.

- [`form-answers-lost-when-dropped.md`](form-answers-lost-when-dropped.md) — What a user typed into an agent's question
  form is gone for good when the agent takes the question back or its turn ends, and one click on `Cancel question` or
  `Decline`, two buttons that don't say how they differ, discards it too.

- [`cancelled-permission-notice-names-nothing.md`](cancelled-permission-notice-names-nothing.md) — When Farhelm cancels
  an agent's permission request by itself, for example for a very large change, the warning names neither the file or
  command nor a way to get the work done, and asking again ends the same way.

- [`form-text-reopens-with-caret-first.md`](form-text-reopens-with-caret-first.md) — Returning to a half-written answer
  in an agent's question form (Edit, Back, or Answer after Minimize) puts the caret at its start, so what the user types
  next lands in front of it.

- [`form-dropped-file-joins-prompt.md`](form-dropped-file-joins-prompt.md) — A file dropped on the session while the
  user answers an agent's question uploads as if it belonged to the answer, but is attached out of sight to the next
  prompt, and pasting a screenshot into the answer does nothing.

- [`form-drops-typing-while-reconnecting.md`](form-drops-typing-while-reconnecting.md) — If the connection to a host
  drops while the user types an answer into an agent's question form, the words typed until it returns are lost without
  a word, while the prompt editor would have kept them.

- [`pasted-address-refused-for-space.md`](pasted-address-refused-for-space.md) — An agent's question refuses a correct
  email address, date or web address pasted with a space before or after it, saying only `Enter an email address`, and
  the space can't be seen.

- [`right-option-digit-answers-nothing.md`](right-option-digit-answers-nothing.md) — On a Mac, a permission request
  tells a user with a draft to press Option and a digit, but with the right Option key, the default dictation key, that
  starts and cancels a recording and answers nothing.

- [`batch-form-steps-named-other.md`](batch-form-steps-named-other.md) — When Antigravity asks three questions at once,
  the step buttons and the final review list three entries named only `Other`, without saying which question each
  belongs to, or that a picked and a typed answer will both be sent.

- [`form-skip-erases-given-answer.md`](form-skip-erases-given-answer.md) — In an agent's multi-question form, pressing
  Skip on a question that already has an answer erases that answer, typed text included, although the user may mean only
  to move past it.

- [`withdrawn-permission-stays-answerable.md`](withdrawn-permission-stays-answerable.md) — If an agent takes back a
  permission request, Farhelm goes on showing it and holding new prompts behind it, and records the user's Allow as
  given although the agent no longer acts on it.

- [`required-multi-choice-needs-pick.md`](required-multi-choice-needs-pick.md) — When an agent requires an answer to a
  pick-several question and none of the choices applies, the form says `This answer is required`, and the only way out
  is to pick something untrue or decline the whole form.

- [`unanswered-question-choices-unreadable.md`](unanswered-question-choices-unreadable.md) — Once an agent's question is
  declined, cancelled or taken back, its individual questions and choices can't be read anywhere, so a user who wants to
  answer in a prompt has to remember them.

- [`question-after-turn-cancelled-unseen.md`](question-after-turn-cancelled-unseen.md) — A question from an agent's
  background work that comes after its turn has ended is cancelled without being shown, and the notice says only
  `outside a turn`, although a permission request at the same moment would be shown.

- [`ran-command-has-no-clean-copy.md`](ran-command-has-no-clean-copy.md) — Copying the row of a command the agent ran
  gives `run cargo test 84 lines · failed 0:12`, and opening the row never shows the bare command, so rerunning it means
  editing the paste.

- [`shortened-paths-copy-with-ellipsis.md`](shortened-paths-copy-with-ellipsis.md) — File paths over 38 characters in a
  reply are cut in the middle even in a wide window, and copying the line or table pastes the path with `…` in it, which
  works nowhere.

- [`ctrl-c-ignores-highlighted-transcript.md`](ctrl-c-ignores-highlighted-transcript.md) — On Linux, pressing Ctrl+C
  while lines of an agent's conversation are highlighted clears the draft or, with an empty editor, stops the agent's
  turn, instead of copying the lines.

- [`slipped-click-copies-whole-paragraph.md`](slipped-click-copies-whole-paragraph.md) — A click on an agent's
  conversation that slips more than 4 pixels copies the whole line under it over what was on the clipboard, says
  nothing, and does not open the row that was clicked.

- [`own-answer-row-names-question-other.md`](own-answer-row-names-question-other.md) — When the user answers an
  Antigravity question in their own words, the line kept in the conversation names the question `Other`, so later nobody
  can tell what was asked without opening it.

- [`copy-table-gives-no-confirmation.md`](copy-table-gives-no-confirmation.md) — Clicking Copy table under a table in an
  agent's reply changes nothing on screen, so the user cannot tell whether it was copied without pasting it somewhere.

- [`sideways-swipe-scrolls-transcript.md`](sideways-swipe-scrolls-transcript.md) — A purely sideways scroll over prose
  or a table that fits moves an agent's conversation up or down, which loses the reader's place and can stop it
  following new output.

- [`growing-reply-drops-selection-silently.md`](growing-reply-drops-selection-silently.md) — If the user drags down to a
  line the agent is still writing, the highlight vanishes when the line grows and the release copies nothing, so the
  next paste is whatever was copied before.

- [`revealed-link-address-not-clickable.md`](revealed-link-address-not-clickable.md) — A named link to a `file://`
  address, or to a path with a line and column, looks like any link, but clicking it only reveals text that cannot be
  clicked either, with no reason given.

- [`new-lines-button-undercounts-output.md`](new-lines-button-undercounts-output.md) — A reader who scrolled up in an
  agent's conversation is told `1 new line` when a whole paragraph has arrived, and gets no button at all while a
  paragraph already begun keeps growing.

- [`following-moves-text-during-drag.md`](following-moves-text-during-drag.md) — While the user drags a selection at the
  end of an agent's conversation, new output keeps scrolling the text under the pointer, so the release copies other
  lines than intended.

- [`showing-more-lines-jumps-to-end.md`](showing-more-lines-jumps-to-end.md) — Clicking `… N more lines` while at the
  bottom of an agent's conversation scrolls to the end of the output, so the line the user was reading and everything
  they asked for is above the view.

- [`table-cells-show-literal-br.md`](table-cells-show-literal-br.md) — Line breaks that agents write as `<br>` inside
  table cells appear as that literal text on screen and in Copy table, so several points in one cell run together.

- [`named-link-needs-two-clicks.md`](named-link-needs-two-clicks.md) — Clicking a named link such as `PR 123` in an
  agent's reply does not open it: the line grows to show the address, and the user must then aim at that and click
  again.

- [`copy-table-drops-link-addresses.md`](copy-table-drops-link-addresses.md) — Copy table promises to copy every row,
  but a table of named links arrives as names only, with no address and no word that anything was left out.

- [`wrapped-lines-lose-indent.md`](wrapped-lines-lose-indent.md) — Long list items and code lines in an agent's reply
  wrap back to the left edge, so nested lists lose their shape and one long command looks like two separate lines.

- [`table-arrows-ignore-clicks.md`](table-arrows-ignore-clicks.md) — The arrows at the ends of a wide reply table's
  scrollbar look like scroll buttons and explain themselves on hover, but clicking them does nothing.

- [`conversation-cannot-be-searched.md`](conversation-cannot-be-searched.md) — Ctrl+F or Cmd+F does nothing in a
  directly integrated agent's conversation and nothing else searches it, so finding an earlier command or answer means
  scrolling through everything.

- [`heading-levels-look-alike.md`](heading-levels-look-alike.md) — Every heading in an agent's reply is drawn in the
  same weight and color with its `#` marks removed, so in a long structured answer a section can't be told from its
  subsections.

- [`refused-request-gets-green-check.md`](refused-request-gets-green-check.md) — A permission request the user rejected,
  or that was taken away unanswered, stays in the conversation with the same green check mark as one they allowed.

- [`refused-action-row-hides-refusal.md`](refused-action-row-hides-refusal.md) — After the user refuses an edit or
  command, its row reads `failed`, or, if the agent reports it completed, `+3 -1` like an edit that was made.

- [`repeated-call-start-stays-running.md`](repeated-call-start-stays-running.md) — If the agent announces a running step
  a second time, the opened work shows it twice and the first row says `running` forever, also after the step and the
  turn have ended.

- [`earlier-history-gone-without-reason.md`](earlier-history-gone-without-reason.md) — In a long session the start of
  the conversation is removed for good behind a dim line, `Earlier transcript not shown`, which gives no reason and
  reads as if the text could still be opened.

- [`thought-preview-blank-or-raw.md`](thought-preview-blank-or-raw.md) — A folded thought that begins with a blank line
  shows as an empty `thinking: `, and one that begins with a Markdown title shows its raw asterisks.

- [`plan-steps-shown-nowhere.md`](plan-steps-shown-nowhere.md) — While an agent works through a plan the user sees only
  a count such as `plan 3/7`; the steps reach the app but are shown nowhere, and an old plan's count can return in later
  turns.

- [`stopped-command-counts-as-failed.md`](stopped-command-counts-as-failed.md) — When the user stops a turn, the command
  that was running is shown as a red `failed` row and an amber `1 failed`, as if the command itself had gone wrong.

- [`protocol-jargon-notices-in-conversation.md`](protocol-jargon-notices-in-conversation.md) — Messages Farhelm can't
  read appear in an agent's conversation in protocol terms, such as `unhandled agent_message_chunk content`, once per
  run, so the user can't tell whether part of the answer is missing.

- [`empty-tool-drawer-says-nothing.md`](empty-tool-drawer-says-nothing.md) — Opening a tool call that has no output, or
  whose output is an image, only flips its arrow, so the user can't tell an empty result from a broken click or from
  output Farhelm left out.

- [`recorded-notice-splits-streaming-reply.md`](recorded-notice-splits-streaming-reply.md) — When a system line that
  Farhelm keeps, such as a failed setting change, arrives while the agent is writing, it cuts the reply in two, and
  inside a code block the rest is drawn as prose and the prose as code.

- [`exit-unknown-label-unexplained.md`](exit-unknown-label-unexplained.md) — Every command Antigravity completes is
  marked `exit unknown`, which reads as if something went wrong, and nothing in the app says that the agent never
  reports an exit status.

- [`folded-work-drops-exit-unknown.md`](folded-work-drops-exit-unknown.md) — A turn whose commands exited with errors
  can read as a clean `Worked for 48s`, because the caution `exit unknown` is only on the rows inside the folded work.

- [`reads-group-repeats-its-heading.md`](reads-group-repeats-its-heading.md) — When the agent only read or searched,
  opening the work row `2 reads` shows a second closed row with the same words, so the first click seems to do nothing.

- [`waiting-counted-as-worked-time.md`](waiting-counted-as-worked-time.md) — A turn that waited hours for the user's
  approval can read `Worked for 8h 00m`, although the agent did almost nothing.

- [`failed-command-preview-shows-start.md`](failed-command-preview-shows-start.md) — A failed or running command shows
  the first 12 lines of its output, so for a long build or test run the user sees the preamble and must open and scroll
  through everything to find the error.

- [`single-step-work-row-unnamed.md`](single-step-work-row-unnamed.md) — When a stretch of work is one step, the folded
  row says only `1 command` or `1 read`, so the user must click to learn what the same single line could have said.

- [`work-cannot-stay-open.md`](work-cannot-stay-open.md) — Opening an agent's work lasts only until its next message or
  approval; the next steps start closed again, and no setting or command keeps them open.

- [`unapproved-action-shows-running.md`](unapproved-action-shows-running.md) — An edit or command that still waits for
  the user's approval can already be listed in the opened work as `running` with its clock counting, and its final time
  then includes the wait.

- [`transcript-has-no-right-click-menu.md`](transcript-has-no-right-click-menu.md) — Right-clicking a link, a path,
  highlighted text or the prompt box of a directly integrated agent does nothing, so a mouse user finds no Copy or Paste
  and can't copy just a link's address.

- [`colour-codes-litter-output.md`](colour-codes-litter-output.md) — Colored startup messages, start errors and command
  output appear in a directly integrated agent's session with their control codes spelled out, such as
  `<U+001B>[31merror`, and progress bars as one long line.

- [`long-command-cut-in-its-row.md`](long-command-cut-in-its-row.md) — A command over about 1 KB, such as an inline
  script, is cut in its row, so when no approval was asked the user can never read all of what the agent ran.

- [`lost-output-marks-running-command-cancelled.md`](lost-output-marks-running-command-cancelled.md) — After Farhelm
  misses some of the agent's output, a command that is still running is shown as `cancelled`, and following the advice
  beside it, to cancel a stuck turn, would really end the command.

- [`context-usage-never-shown.md`](context-usage-never-shown.md) — Antigravity reports its context usage throughout a
  turn, but Farhelm discards it, so a user in a long conversation gets no hint that it is time to start a fresh one.

- [`interrupted-checkout-error-gives-no-remedy.md`](interrupted-checkout-error-gives-no-remedy.md) — After Ctrl+C or a
  reboot during a new checkout's setup, the session says 'clone and post-clone hook will not be repeated automatically'
  (`service/status.rs:833`) in internal words, with no next step and no mention that the folder may be incomplete.

- [`post-clone-ignores-earlier-line-failures.md`](post-clone-ignores-earlier-line-failures.md) — A failed `npm ci` on
  the first line of the post-clone command is ignored when a later line works (`launch.rs:3138`), so the agent starts in
  a half-prepared checkout; Settings offers a multi-line box and never says so.

- [`post-clone-command-breaks-other-repositories.md`](post-clone-command-breaks-other-repositories.md) — The post-clone
  command is the same for all repositories, and its failure stops the agent (`launch.rs:3028`), so `npm ci`, the use the
  docs suggest, makes every checkout of a Go or Rust project end in an error.

- [`managed-checkout-leaves-submodules-empty.md`](managed-checkout-leaves-submodules-empty.md) — Farhelm clones without
  submodules (`launch.rs:3255`) and nothing in the launcher, Settings, docs or terminal says so, so in a repository that
  uses them the agent starts with empty folders and its first build fails.

- [`pasted-post-clone-keeps-carriage-returns.md`](pasted-post-clone-keeps-carriage-returns.md) — Text pasted into the
  multi-line settings box keeps the carriage return of each Windows line ending (`text_input.rs:62`), Save accepts it,
  and the script then fails in every new checkout with no visible cause.

- [`hidden-repository-cache-never-disclosed.md`](hidden-repository-cache-never-disclosed.md) — Beside the ready
  checkout, each host keeps a Git cache of every repository (`repo_cache.rs:24`) that the settings and docs do not
  count; turning ready checkouts off frees nothing by itself, and 30-day cleanup runs only when the supervisor starts.

- [`refused-checkout-save-erases-typed-text.md`](refused-checkout-save-erases-typed-text.md) — When Farhelm refuses a
  checkout folder or post-clone command, the field goes back to the saved value (`checkout_field.rs:534`), so a small
  typo means typing it all again and a long script is gone, with no undo.

- [`checkout-errors-use-unknown-names.md`](checkout-errors-use-unknown-names.md) — A refused Default checkout folder is
  called a 'checkout root' (`checkout_config.rs:1681`) and a failed ready-checkout switch 'the cached checkout setting'
  (`settings/checkouts.rs:98`), names that appear nowhere on the page.

- [`host-post-clone-override-is-invisible.md`](host-post-clone-override-is-invisible.md) — Settings says some hosts may
  keep a post-clone command 'set via the CLI' (`checkout_field.rs:60`), but no screen, listing or doc says which hosts
  do or names the command, so one host silently keeps running an old one.

- [`trash-retry-now-shows-no-progress.md`](trash-retry-now-shows-no-progress.md) — After Retry now in the notifications
  panel the button only greys, its help says it 'can't retry right now' (`rail_notices.rs:963`), and the old failure
  stays, so the user cannot tell that a retry is running.

- [`left-behind-folder-path-not-copyable.md`](left-behind-folder-path-not-copyable.md) — After a Delete that could not
  archive its checkout, the bell names the folder left on the host, but the path cannot be selected or copied
  (`rail_notices.rs:660`), so the user retypes it for SSH.

- [`unreadable-host-blocks-trash-delete-all.md`](unreadable-host-blocks-trash-delete-all.md) — If one connected host's
  trash read fails, Delete all stays grey for every host with its usual help (`trash/dialog.rs:705`), the failed host
  offers no Retry, and nothing says that reopening Trash reads it again.

- [`trash-rows-hide-session-and-path.md`](trash-rows-hide-session-and-path.md) — Trash tells users to copy files out on
  the host, but a row shows only a timestamped folder name, never the session or full path (`trash/dialog.rs:918`), and
  nothing can be copied, so they guess and retype.

- [`trash-cannot-restore-a-checkout.md`](trash-cannot-restore-a-checkout.md) — After deleting the wrong session, a user
  finds only Delete in Trash and a sentence about copying files on the host (`trash/dialog.rs:609`); a checkout cannot
  be put back or opened from there.

- [`trash-hides-unmeasured-checkout-sizes.md`](trash-hides-unmeasured-checkout-sizes.md) — A host measures all its trash
  in 2 seconds and 100,000 files together (`checkout_trash.rs:31`), so large checkouts have no size, the row does not
  say so, and a total can read '0 B measured'.

- [`unchecked-trash-entry-has-no-action.md`](unchecked-trash-entry-has-no-action.md) — An entry Trash cannot verify, for
  example after its folder was moved, has no button (`trash/dialog.rs:909`); only Delete all on that host clears it,
  which also deletes every good checkout there.

- [`trash-size-never-mentioned-outside-dialog.md`](trash-size-never-mentioned-outside-dialog.md) — Every deleted
  session's checkout stays in Trash for good, but the Trash button shows only a count (`trash/listing.rs:591`), so a
  user whose disk fills up gets no pointer to the gigabytes there.

- [`trash-lists-sleeping-sandboxes-as-unreachable.md`](trash-lists-sleeping-sandboxes-as-unreachable.md) — Trash shows a
  card for each suspended sandbox or container saying it 'isn't reachable' (`trash/dialog.rs:779`), and says the same of
  hosts that only need a sign-in or update, so the user hunts for trash or faults that are not there.

- [`trash-refusal-omits-blocking-session.md`](trash-refusal-omits-blocking-session.md) — Trash answers 'a session uses
  this archive or a folder inside it' (`checkout_trash.rs:833`) without naming the session or saying that a stopped one
  counts, so the user has to search all their sessions.

- [`trash-delete-press-shows-nothing.md`](trash-delete-press-shows-nothing.md) — After a row's Delete in Trash the row
  looks unchanged for up to 20 seconds, while every Delete on every host goes dim without a reason
  (`trash/dialog.rs:1026`), so the user cannot tell whether the press counted.

- [`checkout-mark-help-cuts-loss-warning.md`](checkout-mark-help-cuts-loss-warning.md) — In a sandbox or container
  session, the branch mark's help puts the paths first and is cut at eight lines (`session_pane/details.rs:451`), which
  can hide its ending, that unpushed work is permanently deleted.

- [`deeply-nested-checkout-never-deletes.md`](deeply-nested-checkout-never-deletes.md) — Trash cannot delete a checkout
  nested more than 32 folders deep (`checkout_trash.rs:35`); each Retry fails the same way, and nothing says to remove
  the folder by hand.

- [`failed-cache-update-redownloads-repository.md`](failed-cache-update-redownloads-repository.md) — If the small update
  before a clone fails, from a network drop or mistyped password, Farhelm starts a full download of the repository or
  asks to sign in again (`repo_cache.rs:81`) and does not say why.

- [`old-linux-host-cannot-empty-trash.md`](old-linux-host-cannot-empty-trash.md) — On a Linux host without the `openat2`
  system call, every permanent delete from Trash is refused in kernel terms (`checkout_trash.rs:236`), and nothing says
  to remove the folders by hand, which does work.

- [`direct-agent-clone-shows-only-starting.md`](direct-agent-clone-shows-only-starting.md) — When Antigravity (Farhelm)
  starts in a new checkout, the pane likely shows a fixed 'Starting' for the whole download
  (`direct_agent/view.rs:541`), with no progress or time, so a slow clone looks hung.

- [`export-omits-machine-specific-setup.md`](export-omits-machine-specific-setup.md) — Export & import never says that
  SSH keys, `~/.ssh/config` and the programs custom agents run stay behind, or that an absolute checkout folder arrives
  unchanged, so imported hosts, agents and checkouts fail on the new machine with no hint why.

- [`import-question-hides-lost-hosts.md`](import-question-hides-lost-hosts.md) — Importing over existing remote hosts
  drops them and their sessions from the list. The question names no host and speaks only of local sessions, so the user
  can't tell whether remote agents will be killed. They keep running.

- [`export-result-below-fold.md`](export-result-below-fold.md) — After Export configuration, progress, success and
  failure are drawn at the very bottom of the page under the separate Import card and are never scrolled to, so a failed
  export can look as if nothing happened.

- [`import-blockers-hard-to-act-on.md`](import-blockers-hard-to-act-on.md) — When sandboxes, containers or recipes block
  an import, the question doesn't say where to delete them, uses names the Hosts panel doesn't show, and must be
  cancelled first, after which the list is gone.

- [`import-renames-this-computer.md`](import-renames-this-computer.md) — An import gives this computer the exported
  machine's name, icon and color, or erases the name it had, while the page and question say its host identity stays as
  it is.

- [`import-result-says-hosts-removed.md`](import-result-says-hosts-removed.md) — Restoring your own export reports
  'Removed 3 previous remote SSH hosts' even when the same three hosts are back in the list, so a complete restore reads
  like a loss and a host really missing from the file looks no different.

- [`transfer-storage-failure-hides-cause.md`](transfer-storage-failure-hides-cause.md) — If Farhelm's own folder can't
  take the working copy, as on a full disk, export gives no cause, choosing a file to import blames the file, and a
  confirmed import says settings may have been replaced when nothing was touched.

- [`cut-short-export-called-foreign.md`](cut-short-export-called-foreign.md) — An exported file that was cut short while
  copying, or that a browser unpacked to `.tar`, is refused as 'not a Farhelm configuration file', so the user suspects
  the export or the version instead of copying it again.

- [`welcome-omits-configuration-import.md`](welcome-omits-configuration-import.md) — On a new computer neither Welcome
  nor the install pages mention Import configuration, and the docs passage about moving to a new Mac says to add each
  host again, so users re-enter everything by hand.

- [`import-lists-this-machine-twice.md`](import-lists-this-machine-twice.md) — If the old computer managed this machine
  over SSH, an import adds this machine again as a remote host, strips that entry's permissions, tokens and tunnels,
  counts it as an ordinary import and says none of it.

- [`container-image-field-keeps-spaces.md`](container-image-field-keeps-spaces.md) — A space pasted before or after a
  container recipe's image name or user is saved as typed and fails only when an image is built, though the Tensorlake
  fields drop such spaces.

- [`failed-container-build-looks-normal.md`](failed-container-build-looks-normal.md) — When a container image build
  fails, Settings shows the raw reason in ordinary text beside 'Rebuild', without the word 'failed' or an error color,
  so a failure is easy to miss.

- [`container-users-promised-tensorlake-setup.md`](container-users-promised-tensorlake-setup.md) — Someone who uses only
  containers still sees Tensorlake snapshot lines on Managed Ubuntu, including a promise that the first session will
  prepare one, which a container session never does.

- [`podman-warning-ids-cannot-be-copied.md`](podman-warning-ids-cannot-be-copied.md) — The warning that Podman may have
  left containers running tells the user to remove them by ID, but its 64-character IDs cannot be selected or copied
  from the notification list.

- [`interrupted-container-build-says-not-built.md`](interrupted-container-build-says-not-built.md) — If Farhelm stops
  during a container image build, Settings later says 'Not built' and that image cleanup is unfinished, but never that
  the build was interrupted.

- [`large-container-delete-gives-up-early.md`](large-container-delete-gives-up-early.md) — Removing a container has a
  fixed 30-second limit, and the app stops waiting at 20, so a deletion that needs longer fails without the user being
  told.

- [`no-way-to-shut-down-container.md`](no-way-to-shut-down-container.md) — Farhelm can suspend a container, which keeps
  its memory in use, or delete it, but cannot shut it down, and it restarts one that the user stops with Podman.

- [`day-old-container-image-refused.md`](day-old-container-image-refused.md) — When a container image is over a day old
  and renewing it fails, for example during a network outage, new sessions fail although a working image is on the host.

- [`recipe-delete-names-host-by-number.md`](recipe-delete-names-host-by-number.md) — When a recipe cannot be deleted,
  the error names a container host by an internal number and says to delete 'their containers' without saying which
  ones.

- [`successful-rebuild-shows-cleanup-error.md`](successful-rebuild-shows-cleanup-error.md) — If Farhelm cannot remove
  the old image after a successful container rebuild, the host line shows that cleanup error where it should say the new
  image is ready.

- [`unsuitable-base-image-fails-unclearly.md`](unsuitable-base-image-fails-unclearly.md) — A recipe on an ordinary
  container image, which usually has no systemd, fails with a raw Podman start error, and other missing requirements are
  described as 'the sandbox's'.

- [`container-build-cannot-be-cancelled.md`](container-build-cannot-be-cancelled.md) — A container image build started
  by a launch or Rebuild has no Cancel and may run for a long time, even after the user notices the recipe is wrong.

- [`recipe-delete-waits-out-build-step.md`](recipe-delete-waits-out-build-step.md) — Deleting a recipe says running
  builds will be cancelled, but a container build finishes its current step first, up to 30 minutes, while a second
  Delete only says it is already being deleted.

- [`kept-old-image-called-unfinished-cleanup.md`](kept-old-image-called-unfinished-cleanup.md) — After a rebuild,
  'Previous image cleanup is unfinished' stays on the recipe for as long as any older container uses the old image,
  though nothing is wrong and nothing can be done.

- [`container-build-failure-omits-step.md`](container-build-failure-omits-step.md) — While a container image builds, the
  app names each step, but a failure says only 'container setup failed', so a download error does not show whether
  Claude Code, Codex or a package caused it.

- [`private-or-short-image-names-unguided.md`](private-or-short-image-names-unguided.md) — The container image field
  does not say that the container host itself downloads the image, that a private image needs a Podman login there, or
  that a registry name is needed.

- [`old-agent-versions-hidden-in-images.md`](old-agent-versions-hidden-in-images.md) — A container recipe's line shows
  only when the image was last prepared, not when its agents were installed, so it can say 'Prepared' today while Claude
  Code and Codex in it are months old.

- [`loopback-proxy-breaks-containers.md`](loopback-proxy-breaks-containers.md) — If a container host uses a proxy at
  127.0.0.1, Farhelm copies that address into builds and sessions, where it points at the container itself, so downloads
  fail without a hint.

- [`shell-only-proxy-missing-in-containers.md`](shell-only-proxy-missing-in-containers.md) — On a machine whose proxy is
  set in .bashrc or .profile, ordinary sessions work, but container builds go out without a proxy and fail, with no word
  that none was found.

- [`delete-anyway-hides-leftover-image.md`](delete-anyway-hides-leftover-image.md) — Deleting a recipe with an
  unconfirmed image save warns that an image may be left 'on a container host' for manual cleanup, but names neither the
  host nor the image.

- [`recipe-build-replaces-image-agent.md`](recipe-build-replaces-image-agent.md) — If the user's base image already has
  its own claude or codex, a pinned version or a company wrapper, the recipe build replaces it with the vendor's current
  release and does not say so.

- [`unreachable-container-host-called-unknown-system.md`](unreachable-container-host-called-unknown-system.md) — When a
  container host cannot be reached, a launch or Rebuild fails with 'could not identify the container host's operating
  system' and leaves out the connection error that explains it.

- [`container-host-check-omits-fix.md`](container-host-check-omits-fix.md) — Reasons such as 'Podman is not rootless'
  and 'Podman requires cgroup v2' state a fact and give no next step, and 'could not find Podman' appears even when
  Podman works in the user's own shell.

- [`container-host-sign-in-not-mentioned.md`](container-host-sign-in-not-mentioned.md) — When a container host is
  waiting for the user to sign in, Settings, Containers and the launcher show a connection error from the Podman check
  and do not mention the sign-in.

- [`shell-greeting-reported-as-not-linux.md`](shell-greeting-reported-as-not-linux.md) — If a machine's shell startup
  file prints text, the container check says 'containers require a Linux host', though it is a Linux host and Farhelm
  may already be connected to it.

- [`recipe-save-hides-disk-full.md`](recipe-save-hides-disk-full.md) — If saving a recipe fails, for example because the
  disk is full, the user reads only 'could not save the Tensorlake recipe', even for a container recipe.

- [`uninstalled-podman-blocks-recipe-delete.md`](uninstalled-podman-blocks-recipe-delete.md) — If the user has
  uninstalled Podman on a machine, deleting a recipe fails with 'could not find Podman on this host', removing the host
  is refused too, and nothing says to reinstall it.

- [`leftover-heading-says-not-this-helm.md`](leftover-heading-says-not-this-helm.md) — The heading 'Containers not on
  this helm' promises other installations' containers, but the list holds only this Farhelm's own, so after moving to a
  new machine it says 'None found' while the old containers keep running.

- [`leftover-delete-shows-no-progress.md`](leftover-delete-shows-no-progress.md) — After the user confirms Delete on a
  leftover container, the question closes and the row stays unchanged for up to 20 seconds with every button greyed out
  and no word that a deletion is running.

- [`leftover-refresh-gives-no-sign.md`](leftover-refresh-gives-no-sign.md) — Pressing Refresh in Settings, Containers
  leaves the old leftover list, 'None found' or an old error unchanged while it is read again, and the button stands
  beside a different heading.

- [`leftover-container-delete-speaks-of-host.md`](leftover-container-delete-speaks-of-host.md) — A slow Delete of a
  leftover container in Settings answers 'removing the host did not finish', and a second try says 'host 14 is busy with
  another operation', though the user deleted a container.

- [`offline-credential-save-reads-as-fault.md`](offline-credential-save-reads-as-fault.md) — Saving credentials for an
  offline SSH host says only that delivery 'couldn't be confirmed', never that the host is offline or that Farhelm sends
  them when it reconnects.

- [`endpoint-example-means-remote-host.md`](endpoint-example-means-remote-host.md) — An SSH host's base URL field
  suggests http://127.0.0.1:8080 without saying it is opened from the remote host, so a proxy on the user's own computer
  cannot be reached.

- [`undelivered-credentials-no-way-back.md`](undelivered-credentials-no-way-back.md) — When credentials fail to reach a
  connected host, no message names the way to resend them, Save is unavailable, and the host's Credentials page shows
  nothing wrong.

- [`subscription-sign-in-option-unexplained.md`](subscription-sign-in-option-unexplained.md) — The recipe editor offers
  only None or API endpoint for agent sign-in and never says that a Claude or ChatGPT subscriber picks None and signs in
  inside each new sandbox.

- [`blank-credential-save-looks-like-retry.md`](blank-credential-save-looks-like-retry.md) — A replaced token that
  missed a host leaves a line that names neither the token nor a next step, and pressing Save again with the field empty
  closes as success and sends nothing.

- [`token-with-space-called-too-long.md`](token-with-space-called-too-long.md) — A GitHub or endpoint token pasted with
  a space or line break inside is refused with 'a token can contain at most 4096 visible ASCII characters', which reads
  as a length limit.

- [`saved-token-next-step-missing.md`](saved-token-next-step-missing.md) — After saving a token, Settings says only that
  no recipes or SSH hosts use it; it never says the token does nothing until chosen in a host's settings or a recipe, or
  where.

- [`saved-secret-cannot-be-checked.md`](saved-secret-cannot-be-checked.md) — The credential, Tensorlake key and ntfy
  token fields show only dots with no Show button, so a wrong paste is noticed only when an agent fails; the SSH sign-in
  box has one.

- [`credential-warning-words-mislead.md`](credential-warning-words-mislead.md) — Host warnings such as 'Claude recipe
  credential cleanup is pending', 'managed launch credentials' and 'SSH timeout' name neither the user's choice nor what
  to do.

- [`extra-step-flagged-as-undelivered-credentials.md`](extra-step-flagged-as-undelivered-credentials.md) — A sandbox or
  container is flagged 'Credentials not delivered' when only Claude's first-run setting or gh's Git setup failed, even
  if the recipe selects no credentials.

- [`private-repo-recipe-without-token-unflagged.md`](private-repo-recipe-without-token-unflagged.md) — Launching a
  private repository in a new sandbox or container whose recipe has no GitHub token stops at a bare Git username prompt;
  nothing before or after names the token setting.

- [`environment-credential-failure-reason-hidden.md`](environment-credential-failure-reason-hidden.md) — When a token
  cannot be written to a sandbox or container, Farhelm says only 'could not install the GitHub token', hiding whether
  the disk was full, the link dropped or a command failed.

- [`rotated-token-blames-valid-recipe.md`](rotated-token-blames-valid-recipe.md) — After a recipe moves to a new token
  and the old one is deleted, the next token replacement flags connected sandboxes with 'could not resolve the recipe's
  ... credential' and withholds the other agent's new token.

- [`slow-delivery-reported-as-failed.md`](slow-delivery-reported-as-failed.md) — After replacing a token, a host that
  needs over 20 seconds is listed as 'couldn't deliver', in the same sentence that says delivery goes on, and the line
  stays after it succeeds.

- [`ssh-agent-forwarding-off-unsaid.md`](ssh-agent-forwarding-off-unsaid.md) — Users whose SSH config forwards their key
  agent find git over SSH refused in every Farhelm session on that host; neither the app nor the docs says that
  forwarding is off or what to do.

- [`private-checkout-asks-sign-in-twice.md`](private-checkout-asks-sign-in-twice.md) — On a host without a saved Git
  sign-in, one managed checkout asks for the GitHub user name and token twice with no explanation, so the first answer
  looks rejected.

- [`endpoint-address-refusal-names-wrong-fault.md`](endpoint-address-refusal-names-wrong-fault.md) — An endpoint URL
  with an underscore in its host name or a mistyped port is refused with 'use an http or https base URL without
  credentials, query or fragment', which it already satisfies.

- [`claude-codex-base-urls-differ.md`](claude-codex-base-urls-differ.md) — Both endpoint fields show the same example,
  but Claude Code adds /v1/messages and Codex only /responses, so one address in both usually breaks an agent after a
  successful save.

- [`dictation-limit-gives-no-warning.md`](dictation-limit-gives-no-warning.md) — A long dictation is cut off
  mid-sentence at ten minutes and submitted, and neither the recording pill nor Settings mentions the limit before it is
  hit.

- [`dictation-key-silent-in-question-form.md`](dictation-key-silent-in-question-form.md) — With an Antigravity question
  open, the dictation key neither records nor explains why, so a user may speak a whole answer to nothing.

- [`withheld-dictation-send-unexplained.md`](withheld-dictation-send-unexplained.md) — Dictated prompts normally send
  themselves; when Farhelm leaves one in the input instead, nothing says so, and the user waits for an agent that never
  started.

- [`dictating-to-waiting-agent-unwarned.md`](dictating-to-waiting-agent-unwarned.md) — When a terminal agent is waiting
  for an answer, dictation starts normally, and only after the user has spoken does Farhelm say the prompt was not given
  to the agent.

- [`dictation-cannot-be-turned-off.md`](dictation-cannot-be-turned-off.md) — A Mac user who does not want dictation can
  only move it to another key, and after refusing microphone access sees an error on every press of Right Option.

- [`voice-preamble-refuses-other-languages.md`](voice-preamble-refuses-other-languages.md) — Settings refuses a voice
  preamble with any accented or non-Latin letter, a curly quote or a trailing line break, says so only on Save, and
  never names the character at fault.

- [`voice-shortcut-steals-typing-key.md`](voice-shortcut-steals-typing-key.md) — Choosing Left Shift, Left Command or a
  chord such as Ctrl+R as the voice shortcut saves without a word, after which capitals or that chord no longer reach
  the agent.

- [`level-bar-empty-under-reduce-motion.md`](level-bar-empty-under-reduce-motion.md) — Users with macOS Reduce Motion
  see an empty level bar however loudly they speak, so a working microphone looks dead.

- [`default-microphone-never-named.md`](default-microphone-never-named.md) — With the default choice, neither the pill,
  the microphone menu nor Settings names the device in use, so a user on the wrong microphone cannot see it.

- [`microphone-menu-closes-while-choosing.md`](microphone-menu-closes-while-choosing.md) — When the chosen microphone is
  missing, the message and the open list of replacements both vanish eight seconds after the message appeared.

- [`microphone-permission-prompt-ends-dictation.md`](microphone-permission-prompt-ends-dictation.md) — On first use,
  letting go of the key to click Allow leaves the user with nothing, or with "No audio recorded. Wait for Listening
  before speaking.", and nothing says access is now granted.

- [`microphone-button-cannot-start-dictation.md`](microphone-button-cannot-start-dictation.md) — On a Mac the microphone
  button in the session bar only lists input devices; neither it nor its menu names the key that starts dictation, and
  there is no other visible control.

- [`missing-microphone-not-named.md`](missing-microphone-not-named.md) — If a saved microphone is unplugged, the pill
  says "Unavailable" and Settings says to reconnect "it", with no name to go by.

- [`no-second-session-in-session-sandbox.md`](no-second-session-in-session-sandbox.md) — New leaves the sandbox or
  container of a running session out of its Host menu without saying so, so a user cannot start a second agent on the
  same files there; New and Clone build a new, empty environment instead.

- [`enter-after-checkout-name-refused.md`](enter-after-checkout-name-refused.md) — After typing a new checkout's name,
  pressing Enter straight away answers 'Not launched. Wait for the checkout folder path to load before launching', and
  the user must press again, although other launches wait by themselves.

- [`launcher-list-highlight-silent.md`](launcher-list-highlight-silent.md) — A screen reader user moving through recent
  setups, templates and results in the launcher's command box is not told which row is highlighted, though Enter acts on
  it and can start a session.

- [`effort-hides-levels-without-model-list.md`](effort-hides-levels-without-model-list.md) — While the launcher's model
  list is loading or after it failed to load, Effort shows only Default, as if the agent had no other levels, so a user
  can launch at the default without knowing that more exist.

- [`optional-update-dismissal-overpromises.md`](optional-update-dismissal-overpromises.md) — The × on optional host
  updates says it hides them until another host has one or Farhelm updates, but they are back after any restart of the
  app or lost connection.

- [`markdown-escapes-shown-in-replies.md`](markdown-escapes-shown-in-replies.md) — In an agent's reply drawn by Farhelm,
  Markdown such as `my\_file` or `2 \* 3` keeps its backslash on screen and in what is copied, so a pasted name is
  wrong.

- [`terminal-output-moves-drag-selection.md`](terminal-output-moves-drag-selection.md) — While a user drags over text at
  the bottom of a terminal that is still printing, the rows slide up under the pointer, so the release copies other
  lines than intended over the clipboard.

- [`trackpad-crawls-in-mouse-programs.md`](trackpad-crawls-in-mouse-programs.md) — In a program that takes the mouse, a
  trackpad sends one scroll step for about three rows of finger travel and never more than one per event, so Claude
  Code's conversation probably crawls.

- [`tunnel-card-cannot-be-remembered.md`](tunnel-card-cannot-be-remembered.md) — Each time a tool on a remote host opens
  its localhost page, a card asks again, and unlike other link cards it offers no way to stop asking, even after the
  user has accepted tunnels.

- [`silent-recording-sent-as-prompt.md`](silent-recording-sent-as-prompt.md) — With a muted microphone, dictation shows
  a green 'Listening — speak now' and then sends the silence to the agent as a prompt; only an empty level bar hints
  that nothing was heard.

- [`microphone-error-outlives-retry.md`](microphone-error-outlives-retry.md) — When choosing a microphone fails once,
  the red banner 'Couldn't change the microphone' stays after a second try succeeds, so the user cannot tell that it
  worked.

- [`company-certificate-missing-in-containers.md`](company-certificate-missing-in-containers.md) — On a network that
  inspects encrypted traffic, a Managed Ubuntu container build probably stops at the agent installers with a certificate
  error, and neither the recipe nor the docs offers a way to add the certificate.

- [`mute-does-not-mention-waiting-alerts.md`](mute-does-not-mention-waiting-alerts.md) — A session muted 'Until tomorrow
  morning' still plays its waiting sound and sends a phone alert when its agent asks something, and the menu does not
  say so.

- [`old-resume-warning-never-resolves.md`](old-resume-warning-never-resolves.md) — After a user follows a
  missing-conversation warning with Restart with, the session's bell keeps saying that Restart cannot resume the
  conversation, although it now can.

- [`no-reset-for-stuck-mouse-mode.md`](no-reset-for-stuck-mouse-mode.md) — If ssh drops while tmux or vim is using the
  mouse in a shell tab, clicks and scrolling type codes into the local shell and a plain drag no longer selects; Farhelm
  has no Reset terminal action and no advice.

- [`container-quick-launch-ignores-running-check.md`](container-quick-launch-ignores-running-check.md) — After Farhelm
  restarts, a quick launch of a container template opens New with "This host needs a Podman check", although the same
  press started that check and Launch works moments later.

- [`new-container-missing-without-reason.md`](new-container-missing-without-reason.md) — When no host passes its Podman
  check, or none has answered since Farhelm started, the Host menu leaves out New container and nothing says why, though
  the reason is known.

- [`environment-recipe-choice-not-remembered.md`](environment-recipe-choice-not-remembered.md) — New container remembers
  the last container host but always fills in the first recipe, so someone with several recipes can easily launch, and
  for a sandbox pay for, the wrong one.

- [`container-host-advice-names-missing-refresh.md`](container-host-advice-names-missing-refresh.md) — Several reasons a
  container host cannot be used end in "press Refresh". In the launcher there is no such button, and nothing says that
  it is in Settings under Containers.

- [`failed-container-build-hides-recipe-route.md`](failed-container-build-hides-recipe-route.md) — A wrong package name
  in a container recipe fails the launch with build output, but the launcher only offers Launch again and never mentions
  that recipes are edited in Settings.

- [`new-sandbox-hides-outdated-snapshot.md`](new-sandbox-hides-outdated-snapshot.md) — After a recipe edit without a
  rebuild, Settings warns that the snapshot is outdated, but New sandbox offers the recipe without a word and the billed
  sandbox starts without the new packages.

- [`container-host-reason-cut-off.md`](container-host-reason-cut-off.md) — In New container's host list, an unusable
  host's reason is clipped to one line and hovering shows only a general sentence about Podman, so the user cannot read
  why the host is unavailable.

- [`missing-recipe-shown-without-name.md`](missing-recipe-shown-without-name.md) — When a template uses a deleted
  recipe, the Recipe control says only "Unavailable recipe", so the user cannot tell which recipe to recreate or
  replace.

- [`failed-launch-cleanup-names-missing-command.md`](failed-launch-cleanup-names-missing-command.md) — When a failed
  launch leaves its sandbox or container behind, the message says to retry "Delete environment" in Hosts, a command that
  does not exist, and never says a sandbox may still be billing.

- [`environment-launch-cannot-be-cancelled.md`](environment-launch-cannot-be-cancelled.md) — After launching with the
  wrong recipe, or creating the wrong sandbox in Add host, nothing stops the work: the pill has no Cancel and Delete is
  unavailable until setup ends.

- [`environment-launch-timeout-hides-cause.md`](environment-launch-timeout-hides-cause.md) — When a new sandbox or
  container does not connect within 30 seconds, the launch says only "timed out" and the machine is deleted, along with
  the host entry that held the real connection error.

- [`queued-environment-launch-looks-stuck.md`](queued-environment-launch-looks-stuck.md) — When four other setups or
  updates are running, a new sandbox or container launch just counts seconds and names no step, so a queued launch looks
  stuck.

- [`failed-launch-step-shown-running.md`](failed-launch-step-shown-running.md) — When a new sandbox or container launch
  fails, the pill goes on counting seconds on the failed step while Farhelm deletes the machine, so the user keeps
  waiting for something already lost.

- [`session-sandbox-rerun-starts-no-session.md`](session-sandbox-rerun-starts-no-session.md) — After a failed launch
  leaves its sandbox in Hosts, Re-run offers to "try the failed setup again", but it starts no session, and New does not
  list the sandbox. All that is left is to delete it.

- [`sandbox-question-ignores-idle-setting.md`](sandbox-question-ignores-idle-setting.md) — The question about a billed
  sandbox always says idle sandboxes are suspended after 30 minutes by default, even when the user has turned that off
  or changed the delay.

- [`container-guide-promises-launch-on-stopped.md`](container-guide-promises-launch-on-stopped.md) — The container guide
  says you can start a stopped container "by launching on it", but New and Clone never list a session's container, so a
  user following the guide finds no such choice.

- [`environment-agents-start-signed-out.md`](environment-agents-start-signed-out.md) — With a Claude or Codex
  subscription, the agent in every new container opens signed out and needs a fresh sign-in. The launcher, the recipe
  editor and the container guide do not say so.

- [`failed-rebuild-fails-waiting-launch.md`](failed-rebuild-fails-waiting-launch.md) — A container launch made while its
  recipe is being rebuilt waits for the rebuild and fails if it fails. The previous image still works and launching
  again would use it, but the error does not say so.

- [`closed-file-preview-says-enlarge-window.md`](closed-file-preview-says-enlarge-window.md) — After Escape closes a
  file preview, the path still looks clickable, and a click says to enlarge the window, which does not help; moving the
  pointer off the path and back does.

- [`unchecked-file-path-stays-silent.md`](unchecked-file-path-stays-silent.md) — When the host is slow or a file path's
  check fails, pointing at or clicking the path does nothing and says nothing, so the user cannot tell a connection
  problem from a missing file.

- [`download-has-no-progress-or-cancel.md`](download-has-no-progress-or-cancel.md) — A download of up to 100 MB shows
  only "Downloading…": no file name, size or progress, and no way to cancel, so a slow link looks the same as a stuck
  one and a wrong click cannot be stopped.

- [`download-result-fades-unseen.md`](download-result-fades-unseen.md) — "Saved to …" shows for five seconds even if the
  user is in another app, then leaves no trace; while shown, it cannot be clicked to open or reveal the file, and its
  path cannot be copied.

- [`download-failure-names-no-file.md`](download-failure-names-no-file.md) — With several downloads running, "Download
  failed: …" names no file and hides the later successes, so the user cannot tell which file is missing.

- [`attachment-failure-line-cannot-be-dismissed.md`](attachment-failure-line-cannot-be-dismissed.md) — After a failed
  paste or drop, a red message stays over the bottom right of the terminal, where agents draw their prompt, until the
  user attaches something else; it has no close button.

- [`uploaded-path-cannot-be-copied.md`](uploaded-path-cannot-be-copied.md) — When an upload lands but its path could not
  be typed, Farhelm shows the long host path in text that cannot be selected, copied or inserted, and the next paste
  erases it.

- [`uploaded-path-joins-typed-word.md`](uploaded-path-joins-typed-word.md) — Farhelm types an attached file's path with
  a space after it but none before, so "look at" becomes "look at/home/…", and a slow upload can land in the middle of a
  word.

- [`dropped-folder-says-nothing-uploaded.md`](dropped-folder-says-nothing-uploaded.md) — When a folder is dropped
  together with files, the message says "nothing was uploaded" although the files uploaded, so the user may drop them
  again and make second copies.

- [`dragged-file-shows-no-target.md`](dragged-file-shows-no-target.md) — Nothing marks the terminal while a file is
  dragged over it, and a file dropped elsewhere in the window, such as on a session's row, is ignored without a word.

- [`mac-drop-needs-saved-file.md`](mac-drop-needs-saved-file.md) — On a Mac, dragging a picture from Photos or a web
  page, a mail attachment, or selected text onto a session is ignored without a word; only files already on disk are
  accepted.

- [`finished-upload-moves-the-view.md`](finished-upload-moves-the-view.md) — When an upload finishes while the user is
  reading history or selecting text, the terminal jumps to the bottom and the selection is lost, although the user did
  nothing.

- [`unlisted-file-type-hides-setting.md`](unlisted-file-type-hides-setting.md) — Cmd-clicking a file such as a PDF says
  "this file type can't be opened automatically", although the user can add the type in Settings; the message never
  mentions that.

- [`copy-offered-for-uncopyable-files.md`](copy-offered-for-uncopyable-files.md) — The file preview offers "copy
  contents" for PDFs, archives and AVIF images, but that copy always fails, and only after the whole file has been read
  from the host.

- [`refused-large-upload-hides-reason.md`](refused-large-upload-hides-reason.md) — When a host refuses a large upload
  partway, for example because its disk is full, Farhelm may say that "the connection to the helm" was lost instead of
  giving the reason.

- [`local-save-error-omits-computer.md`](local-save-error-omits-computer.md) — When a download fails because the user's
  own disk is full or Downloads is not writable, the message is a bare system error that reads as a problem on the
  remote host.

- [`text-encoding-called-not-text.md`](text-encoding-called-not-text.md) — Copying the contents of a text file that is
  not UTF-8, such as a spreadsheet export or a Windows log, fails with "the file is not text", which is untrue and does
  not suggest downloading it.

- [`linked-file-takes-target-name.md`](linked-file-takes-target-name.md) — Clicking a path that is a symbolic link saves
  the file under the target's name, which can be a long hash with no extension, and copying an image through such a link
  fails as not an image.

- [`mac-open-failure-shows-status.md`](mac-open-failure-shows-status.md) — On a Mac, Cmd-clicking a file whose type has
  no app says "not opened: the default-app opener exited with exit status: 1", which does not tell the user to choose an
  app.

- [`linux-downloads-folder-not-found.md`](linux-downloads-folder-not-found.md) — On a Linux desktop with no configured
  Downloads folder, every file download fails with "native Downloads save is unavailable", which names neither the cause
  nor the fix.

- [`non-latin-attachment-names-lost.md`](non-latin-attachment-names-lost.md) — A file named in Japanese, Cyrillic or
  another non-Latin script is attached as a row of underscores, so neither the user nor the agent can tell two such
  files apart.

- [`growing-log-cannot-be-attached.md`](growing-log-cannot-be-attached.md) — Attaching a log that a program is still
  writing fails at the end of the upload because the file grew; trying again fails too, and nothing suggests attaching a
  copy.

- [`multi-line-paste-runs-lines-unwarned.md`](multi-line-paste-runs-lines-unwarned.md) — Pasting several lines into a
  program that does not ask for bracketed paste, such as an older shell on a remote host, runs each line at once, and
  Farhelm gives no warning.

- [`leftover-sandbox-delete-omits-unpushed-work.md`](leftover-sandbox-delete-omits-unpushed-work.md) — Deleting a
  leftover Tensorlake sandbox in Settings says that its files, sessions and snapshots go, but not that unpushed changes
  and running processes go too, which the same question for a container does say.

- [`restart-with-form-names-no-session.md`](restart-with-form-names-no-session.md) — The Restart with form is titled
  only 'Restart session' and shows agent, host and folder. Opened later from a notice, it looks the same for two
  sessions of one agent in one folder.

- [`failed-session-refresh-looks-healthy.md`](failed-session-refresh-looks-healthy.md) — When Farhelm stays connected to
  a host but can no longer save or read its session list, the host stays green and "Connected" and its sessions keep old
  statuses, with the reason only in Hosts details.

- [`adopt-breaks-templates-and-recents.md`](adopt-breaks-templates-and-recents.md) — After Adopt, launch templates that
  name the host are refused with "names an install no host here has", although the same host is listed and connected,
  and its recent folders and setups are gone; no text warned of either.

- [`local-supervisor-error-leads-with-internals.md`](local-supervisor-error-leads-with-internals.md) — If Farhelm's
  background process on this computer is not running, its row in Hosts opens with a quoted internal error naming a
  supervisor, a socket path and an error number, and the one helpful sentence comes last.

- [`hosts-details-repeat-the-same-error.md`](hosts-details-repeat-the-same-error.md) — With Details on, an unreachable
  SSH host shows its long connection error under "Last connection error" and then the same text again a few lines below,
  which fills the narrow sidebar.

- [`duplicate-advice-omits-removing-this-entry.md`](duplicate-advice-omits-removing-this-entry.md) — When two entries
  reach one machine, the red duplicate row tells the user to remove the other, working entry or change this address; it
  never says that this extra entry can simply be removed.

- [`removed-duplicate-named-by-number.md`](removed-duplicate-named-by-number.md) — After the user removes one of two
  entries for the same machine, the other stays "Duplicate" and says it is the same machine as "host 3", a number shown
  nowhere, instead of saying that Retry will now connect it.

- [`menu-take-over-skips-question.md`](menu-take-over-skips-question.md) — Take over in a host's menu acts at once and
  never says that the other Farhelm loses the host and its sessions; the same action in Add host asks, warns and starts
  on Cancel.

- [`owner-shown-as-unknown-code.md`](owner-shown-as-unknown-code.md) — Before Take over, the user sees only that a host
  is managed by "helm ab12"; no window shows any Farhelm its own code, so the user cannot tell which of their computers
  has the host.

- [`menu-actions-hide-sign-in-question.md`](menu-actions-hide-sign-in-question.md) — Choosing Retry on a host that needs
  sign-in starts the same sign-in as the Sign in button but never opens the password box, so the question can expire
  unseen after two minutes; Adopt and Take over behave the same.

- [`host-settings-lacks-sign-in-button.md`](host-settings-lacks-sign-in-button.md) — After a new SSH destination is
  saved in Host settings, the host may ask for a password; the dialog only changes to "Waiting for sign-in", covers the
  Answer button, and the question expires after two minutes.

- [`host-refusals-use-internal-numbers.md`](host-refusals-use-internal-numbers.md) — When Farhelm refuses Adopt, Retry
  or Take over, the dialog says things like "host 7 already holds identity ...; host 2 cannot adopt it", with numbers
  shown nowhere in the app, so the user cannot tell which host to fix.

- [`refused-password-never-named.md`](refused-password-never-named.md) — When SSH refuses a mistyped password, code or
  key passphrase, the box just closes, or comes back empty; the host reads "Sign-in needed", the same as after a cancel
  or an expired question, and the reason is only in detail text.

- [`host-key-question-looks-like-password.md`](host-key-question-looks-like-password.md) — The first question for a new
  SSH host is SSH's "continue connecting (yes/no/[fingerprint])?" over a field that shows dots, with no Yes or No
  button, so the user must work out that the word yes has to be typed.

- [`security-key-notice-lacks-touch-instruction.md`](security-key-notice-lacks-touch-instruction.md) — When SSH waits
  for a tap on a hardware security key, the box shows only "Confirm user presence for key ..." with a fingerprint and a
  Cancel button, and nothing says to touch the key.

- [`second-sign-in-question-unexplained.md`](second-sign-in-question-unexplained.md) — A host that needs a password or
  code asks once "For setup and updates" and soon again "For sessions"; the app does not say that these are two
  connections, so the first answer looks rejected.

- [`stray-click-discards-sign-in-answer.md`](stray-click-discards-sign-in-answer.md) — One click outside the SSH sign-in
  box, or Escape, closes it and throws away a half-typed password, while the host still waits and the two minutes keep
  running unseen.

- [`local-supervisor-needs-app-restart.md`](local-supervisor-needs-app-restart.md) — When Farhelm's background process
  on this computer dies while the app is open, the only remedy offered is to quit and reopen Farhelm, which discards
  unsent text and interrupts work on every other host.

- [`startup-file-output-gives-protocol-error.md`](startup-file-output-gives-protocol-error.md) — If a line in .bashrc on
  a host starts printing text, the host becomes unreachable with "frame length ... exceeds maximum" and words that blame
  Farhelm; nothing says that startup output is the cause.

- [`last-connection-error-buries-reason.md`](last-connection-error-buries-reason.md) — The "Last connection error" for
  an SSH host opens with "SSH started: yes" and a long ssh command the user never typed; the reason, such as "Connection
  refused", is at the end of one unbroken grey paragraph.

- [`retry-reuses-dead-ssh-connection.md`](retry-reuses-dead-ssh-connection.md) — After a network change, choosing Retry
  ("Reconnect to this host now") reuses the dead SSH connection and times out for up to about a minute, although a fresh
  connection would work at once.

- [`cloned-machine-called-same-machine.md`](cloned-machine-called-same-machine.md) — If a machine that already ran
  Farhelm is cloned, the copy carries the same Farhelm ID; Farhelm says that both addresses are one machine and offers
  only remedies that leave one of the two unusable.

- [`ssh-errors-shown-as-escaped-strings.md`](ssh-errors-shown-as-escaped-strings.md) — Nearly every SSH connection
  failure is shown wrapped in quotation marks, with backslashes before SSH's own quoted words and the cause repeated, so
  the one useful phrase is hard to find and is copied with the noise.

- [`retry-on-suspended-host-promises-reconnect.md`](retry-on-suspended-host-promises-reconnect.md) — On a suspended
  sandbox or container the first item in the host menu is Retry, "Reconnect to this host now"; it only checks again,
  finds the host still suspended and says nothing, while Resume is what the user needs.

- [`connection-attempt-count-off-by-one.md`](connection-attempt-count-off-by-one.md) — While a host reconnects, Hosts
  details count wrong: the first and second tries both read "Attempt 1", and the last of seven reads "Attempt 6".

- [`dropped-connection-reason-only-logged.md`](dropped-connection-reason-only-logged.md) — If Farhelm drops a connected
  host, for example because the host took over 30 seconds to list its sessions, the reason is never shown; a host that
  keeps dropping just alternates between Connected and Connecting.

- [`owner-connected-now-is-stale.md`](owner-connected-now-is-stale.md) — A host owned by another Farhelm shows
  "connected now" from a single earlier check that is never repeated, so it still says so days after the other Farhelm
  was closed and discourages a harmless Take over.

- [`unreachable-host-shows-no-since-time.md`](unreachable-host-shows-no-since-time.md) — "Unreachable, retrying" looks
  the same after one minute and after a week, so the user cannot tell a short drop from a long outage or judge how old
  the shown session states are.

- [`container-error-hides-offline-host-machine.md`](container-error-hides-offline-host-machine.md) — If the computer
  that runs a container is off or unreachable, the container's sessions say only "the connection attempt did not
  complete within 20s: checking host status"; nothing says which machine did not answer.

- [`mismatch-advice-omits-retry.md`](mismatch-advice-omits-retry.md) — A host with a changed ID stays stuck after its
  address is corrected in the SSH config or DNS; the advice names only Adopt or a new destination, and Adopt then clears
  the host's settings for the wrong machine.

- [`error-advises-unsupported-state-dir-flag.md`](error-advises-unsupported-state-dir-flag.md) — If the home folder's
  path contains a character SSH cannot take, Tailscale and sandbox connections fail with advice to move Farhelm's state
  directory with --state-dir; the desktop app has no such option and silently ignores it.

- [`long-account-name-message-misleads.md`](long-account-name-message-misleads.md) — On a Mac whose account name has 18
  or more characters, every failed connection to a host starts with "The SSH socket needs 104 bytes ... and the limit is
  103", which hides the real cause and offers no way out.

- [`deleted-environment-reads-as-retrying.md`](deleted-environment-reads-as-retrying.md) — Farhelm learns at the first
  check that a sandbox or container no longer exists, but its status says for a minute that it is connecting and then
  retries forever; the advice to delete the entry is only in the details.

- [`signed-out-tailscale-called-not-running.md`](signed-out-tailscale-called-not-running.md) — When Tailscale runs but
  is signed out, waits for approval or is still starting, Farhelm says "Tailscale is not running. Start Tailscale and
  retry.", which is false and sends the user to start something already started.

- [`changed-host-key-error-drops-fix.md`](changed-host-key-error-drops-fix.md) — When a reinstalled server has a new SSH
  host key, Farhelm shows only SSH's last two lines and drops the ones that name the known_hosts entry to remove, then
  retries forever; the user learns the fix only by running ssh in a terminal.

- [`offline-tailscale-machine-not-named.md`](offline-tailscale-machine-not-named.md) — When a Tailscale host is asleep,
  Farhelm looks it up in Tailscale, waits 20 seconds and reports a failed SSH sign-in, although Tailscale's own answer
  can say that the machine is offline.

- [`broken-ssh-setup-reported-as-internals.md`](broken-ssh-setup-reported-as-internals.md) — A typo in ~/.ssh/config
  makes hosts unreachable with "could not read the shared SSH socket path", and a missing ssh program gives only "No
  such file or directory (os error 2)"; neither names the SSH config or ssh.

- [`refused-logins-retried-without-limit.md`](refused-logins-retried-without-limit.md) — When a server stops accepting
  the user's key or login name, Farhelm tries about seven times in the first minute and then every 45 seconds without
  end; servers that ban repeated failures may block the user's address, terminal included.

- [`last-connected-time-is-connection-start.md`](last-connected-time-is-connection-start.md) — Before Take over, Farhelm
  says when the other Farhelm "was last connected", but the time is when its last connection started, so one that was
  connected for five days until two minutes ago looks five days old.

- [`reboot-guide-omits-remote-macs.md`](reboot-guide-omits-remote-macs.md) — The website's "After a reboot" section
  covers remote Linux hosts and the user's own Mac but not remote Macs, the one kind that stays down until the user
  chooses Update in the host's menu.

- [`host-failure-warning-names-neither-action.md`](host-failure-warning-names-neither-action.md) — After a failed setup
  or update the session list says 'Setup or update needs attention', which names neither the action nor the failure,
  although Farhelm knows both.

- [`host-failures-acknowledged-unseen.md`](host-failures-acknowledged-unseen.md) — Failure marks for all hosts disappear
  as soon as the Hosts panel opens, and a setup or update that fails while the panel is open but scrolled elsewhere is
  never marked, so a failed host can go unnoticed.

- [`host-sign-in-blocks-all-launches.md`](host-sign-in-blocks-all-launches.md) — While a host's setup or update waits
  for an SSH password, New, Restart, Replace and Clone are blocked for every host with only 'Wait for the host change to
  finish', although Farhelm is waiting for the user.

- [`ssh-destination-keeps-stray-spaces.md`](ssh-destination-keeps-stray-spaces.md) — A space pasted before or after an
  SSH destination is kept in Add host and Host settings, so SSH fails on a name that looks right, and saving it can
  disconnect a host that worked.

- [`ssh-destination-form-omits-ports.md`](ssh-destination-form-omits-ports.md) — A user whose SSH server uses another
  port is never told how to enter it: 'host:2222' fails like an unknown machine, and '-p 2222 host' or an empty field
  gets only '... is not a usable ssh destination'.

- [`add-host-cancel-may-still-add.md`](add-host-cancel-may-still-add.md) — Cancel in Add host promises 'Close without
  adding a host', but pressed during the check it does not stop it, so a machine that already runs Farhelm is added
  anyway; a confirmed takeover also completes.

- [`sandbox-continue-disabled-without-reason.md`](sandbox-continue-disabled-without-reason.md) — In Add host's sandbox
  form Continue is greyed out with no reason, and a recipe the user just wrote that Tensorlake cannot run comes back
  unselected without a word.

- [`add-host-kind-switch-clears-sandbox.md`](add-host-kind-switch-clears-sandbox.md) — In Add host, switching from the
  sandbox form to SSH and back clears the sandbox name and recipe, while the SSH fields survive the same round trip.

- [`add-host-refused-during-any-launch.md`](add-host-refused-during-any-launch.md) — While any session is starting,
  which can take minutes for a sandbox, Add host refuses to check an unrelated machine; the user must guess when to try
  again, and the message stays after the launch has ended.

- [`add-host-promises-missing-setup-item.md`](add-host-promises-missing-setup-item.md) — Adding a listed SSH host again
  answers 'To set it up again, open its menu in Hosts', but that menu has no such item; a machine that lost Farhelm, or
  whose setup was cut off, never gets told that Update is what restores it.

- [`folded-host-steps-cannot-reopen.md`](folded-host-steps-cannot-reopen.md) — Collapse on a running host setup has no
  way back except the switch that opens every host's details, and a failed run's block can be neither folded nor
  dismissed.

- [`failed-host-run-outlives-recovery.md`](failed-host-run-outlives-recovery.md) — If the last step of a setup or update
  gives up waiting and the host connects a little later, its row stays open with a red 'Failed' block and advice to run
  it again, until another run replaces it or the app restarts.

- [`queued-host-updates-look-stuck.md`](queued-host-updates-look-stuck.md) — Update all works on four hosts at a time;
  the others show 0 steps done and a running clock with no word that they are waiting their turn, so they look broken.

- [`host-upload-shows-no-amount.md`](host-upload-shows-no-amount.md) — While Farhelm is copied to a slow host the row
  shows only the step and a clock; the helm knows how many bytes have arrived but does not show it, so slow and stuck
  look alike.

- [`reinstalled-host-update-gives-two-remedies.md`](reinstalled-host-update-gives-two-remedies.md) — After a machine was
  wiped, Update installs Farhelm there but ends as failed and tells the user both to adopt the new identity and to run
  the update again; running it again is always refused until they adopt.

- [`host-refusals-use-internal-words.md`](host-refusals-use-internal-words.md) — When something changes between a click
  and the work, messages say 'Plan again', 'probe again', 'ADD used it as-is' or 'changed after UPDATE planning', naming
  steps the app has no control for; after an identity change the advice cannot work.

- [`host-refusals-number-hosts.md`](host-refusals-number-hosts.md) — Several setup and update refusals say 'host 3' or
  show raw values such as Some("..."), but the app lists hosts by name, so the user cannot tell which host to remove or
  change.

- [`hosts-update-all-includes-current-hosts.md`](hosts-update-all-includes-current-hosts.md) — Update all in Hosts
  promises to update hosts 'with an available update' but also reinstalls hosts that are already current and tries
  machines that are off, each of which is then marked as failed.

- [`host-refusal-text-cannot-be-copied.md`](host-refusal-text-cannot-be-copied.md) — A refused update's dialog or a
  failed setup step can hold paths and remote errors that the user needs in a terminal or a search, but the text cannot
  be selected and has no Copy button.

- [`read-update-refusal-still-warns.md`](read-update-refusal-still-warns.md) — After the user reads and closes the
  reason an update was refused, the host still gets a 'Setup or update needs attention' warning, and its Details opens
  Hosts, which shows no reason.

- [`mac-setup-says-startup-unverified.md`](mac-setup-says-startup-unverified.md) — The question for setting up a remote
  Mac says 'Automatic startup at screen login is unverified.', a developer's note, and only small text says that every
  reboot of that Mac needs a manual Update.

- [`host-update-omits-sessions-survive.md`](host-update-omits-sessions-survive.md) — Update starts on one click, and
  neither its help nor the automatic update setting says that sessions on the host keep running, so a user with agents
  working there puts it off or stops them for nothing.

- [`declined-update-sign-in-reported-failed.md`](declined-update-sign-in-reported-failed.md) — Cancelling or missing the
  SSH question of an update is shown as a failed update with a warning, and a question that an automatic update opened
  never says that it is for an update.

- [`ssh-setup-question-has-no-back.md`](ssh-setup-question-has-no-back.md) — In the question after Add host, a user who
  spots a mistake in the SSH destination or a missing alias can only cancel, which discards everything they typed; the
  sandbox version of the question has Back.

- [`leaving-new-recipe-closes-add-host.md`](leaving-new-recipe-closes-add-host.md) — Pressing Escape on an unsaved new
  recipe in Add host asks to save or discard and says both 'go back', but either answer closes Add host, so the user
  starts again.

- [`add-host-tabs-dead-while-checking.md`](add-host-tabs-dead-while-checking.md) — While Add host checks an SSH address,
  the choice between SSH and sandbox looks normal but ignores clicks and arrow keys, with no word why.

- [`old-host-cleanup-names-no-command.md`](old-host-cleanup-names-no-command.md) — For a host too old to update, Farhelm
  tells the user to stop 'its Farhelm supervisor service' and delete files by hand, but gives neither the service's name
  nor a command, in one dense paragraph.

- [`docs-old-host-steps-circular.md`](docs-old-host-steps-circular.md) — The website tells users with a remote host
  older than 0.39.0 to remove it from Hosts and add it again, but its old Farhelm keeps running, is found again, and
  Update refuses it as before.

- [`mac-missing-command-lacks-guidance.md`](mac-missing-command-lacks-guidance.md) — Setting up or updating a Mac that
  lacks a command Farhelm needs says only 'remote Mac provisioning requires the command sha256sum', with no hint that
  macOS may be too old or how to provide it.

- [`unsupported-host-told-to-run-manually.md`](unsupported-host-told-to-run-manually.md) — Adding a host with an
  unsupported processor or system ends with 'Run the supervisor manually', although no Farhelm build exists for it, and
  for the other refusals nothing explains how to do that.

- [`automatic-host-update-interrupts-launch.md`](automatic-host-update-interrupts-launch.md) — An automatic host update
  does not check whether a session is being launched or a file uploaded there; its restart makes that fail with a lost
  connection, while a manual Update refuses to start during a launch.

- [`updating-host-shown-as-not-responding.md`](updating-host-shown-as-not-responding.md) — While Farhelm updates a host,
  an open session there is covered by a card that says the host 'isn't responding', with no word that Farhelm is
  restarting it for an update.

- [`declined-update-sign-in-returns.md`](declined-update-sign-in-returns.md) — A user who declines the sign-in for an
  automatic host update is asked again after every reconnect and restart, although the website promises it stops; the
  only way out is to turn automatic updates off for all hosts.

- [`failed-host-upload-names-local-file.md`](failed-host-upload-names-local-file.md) — When copying Farhelm to a host
  fails, the only path shown is a random temporary file on the user's own computer, and a dropped connection reads only
  'the payload transfer stalled'.

- [`mac-app-refusal-omits-opening-it.md`](mac-app-refusal-omits-opening-it.md) — Adding a Mac that has the Farhelm app
  installed but not running says setup is not supported and to update Farhelm there, when opening the app on that Mac is
  what would help.

- [`host-step-errors-shown-escaped.md`](host-step-errors-shown-escaped.md) — When a setup, update or uninstall step
  fails on the host, the host's error is shown as one string with literal \n and backslashed quotes, so advice of
  several lines and commands in it are hard to read and wrong when copied.

- [`host-download-failure-blames-add-host.md`](host-download-failure-blames-add-host.md) — When Farhelm cannot download
  its program for a host, the error always says 'add host needs farhelm's vX release assets ... this machine could not
  reach it', also for updates, so it names the wrong action and leaves unclear which computer has no connection.

- [`local-disk-full-blamed-on-host.md`](local-disk-full-blamed-on-host.md) — When the user's own computer runs out of
  disk space while preparing a setup or update, the failure appears on the remote host's upload step and does not say
  whose disk is full, so the user cleans up the wrong machine.

- [`restart-supervisor-advice-has-no-way.md`](restart-supervisor-advice-has-no-way.md) — The website, and one error in
  the app, say to restart the supervisor on a host, but no control, command or page says how, and quitting the app does
  not do it.

- [`section-switch-drops-typed-destination.md`](section-switch-drops-typed-destination.md) — A new SSH destination or
  alias typed in Host settings is thrown away without a word when the user looks at another section, while every other
  section keeps its draft.

- [`host-settings-close-dead-during-save.md`](host-settings-close-dead-during-save.md) — While Host settings is saving,
  which can take 20 seconds, Close, the x and Escape do nothing and nothing says why; for a destination or alias the
  dialog does not even say that it is saving.

- [`launch-refusal-misworded-for-saves.md`](launch-refusal-misworded-for-saves.md) — Saving a destination, tunnels or
  the Tailscale switch while a session launches answers that it "can't start while a session is launching"; it never
  says "not saved", and it stays after the launch.

- [`uninstall-refusals-hide-the-way-out.md`](uninstall-refusals-hide-the-way-out.md) — Uninstall on a host that is
  reachable but not connected says only to try again once it is connected, not that Update starts its stopped service,
  or that Remove drops the host.

- [`uninstall-plan-says-agent-hosts.md`](uninstall-plan-says-agent-hosts.md) — The uninstall question says that it will
  "Stop the supervisor and its terminal and agent hosts", where "hosts" means background processes, although everywhere
  else a host is a machine.

- [`uninstall-refusal-doubles-title-quotes.md`](uninstall-refusal-doubles-title-quotes.md) — When Uninstall is refused
  because sessions are running, each session's title appears as ""fix login"", and quotes inside a title are escaped
  with backslashes.

- [`automatic-update-starts-behind-uninstall-question.md`](automatic-update-starts-behind-uninstall-question.md) — While
  the user reads the Uninstall question, an automatic update of that host can start; pressing Uninstall is then refused,
  and Farhelm is busy updating the host being removed.

- [`waiting-host-edit-shown-as-refused.md`](waiting-host-edit-shown-as-refused.md) — Changing a host's destination or
  alias during its update shows an error that stays after the change has applied, and Cancel closes the field although
  the change is still coming.

- [`confirmed-question-freezes-without-progress.md`](confirmed-question-freezes-without-progress.md) — After confirming
  a slow action such as Delete sandbox, the question only greys its buttons for up to 20 seconds, with no progress
  words, and Escape and Cancel do nothing.

- [`unreachable-host-row-cannot-be-dismissed.md`](unreachable-host-row-cannot-be-dismissed.md) — A host that the user
  has switched off on purpose keeps a "1 host needs attention: Unreachable, retrying" panel above the sessions for as
  long as it is off.

- [`offline-machine-lists-every-container.md`](offline-machine-lists-every-container.md) — When a machine that runs
  containers goes offline, the sidebar lists it and every container on it, suspended ones too, as separate hosts that
  are "Unreachable, retrying".

- [`attention-heading-counts-working-hosts.md`](attention-heading-counts-working-hosts.md) — The sidebar says "1 host
  needs attention" while the only listed host is being set up, updated or deleted normally, or has an optional update.

- [`same-short-name-hosts-indistinguishable.md`](same-short-name-hosts-indistinguishable.md) — Hosts such as
  devbox.east.example and devbox.west.example both appear as "devbox" in the attention list, the filter chip and the
  empty message, beside buttons that act at once.

- [`host-list-change-closes-session-menu.md`](host-list-change-closes-session-menu.md) — When an unrelated host starts
  or finishes an update or drops off the network, the list above the sessions changes height, moves every session row
  and closes an open session menu.

- [`metered-warning-opens-wrong-host.md`](metered-warning-opens-wrong-host.md) — When one of several billed sandboxes is
  empty or failed to delete, the amber button in the sidebar names none and opens Hosts at the first billed one, which
  may be fine.

- [`rail-captions-cut-to-same-text.md`](rail-captions-cut-to-same-text.md) — In the narrow sidebar, gpu-box-1 and
  gpu-box-2, or two LAN addresses, show the same cloud icon and a caption cut off before the part that differs.

- [`connected-row-hides-failed-tunnels.md`](connected-row-hides-failed-tunnels.md) — In Hosts, a host whose tunnels
  failed or whose credentials were not delivered says only "Connected" beside an amber dot, and one whose session list
  cannot be read shows a green dot.

- [`settings-refusal-stays-as-red-line.md`](settings-refusal-stays-as-red-line.md) — A refusal the user already read in
  Host settings stays under the host's row as a red line that names no action and cannot be dismissed; routine notes are
  drawn in the same red.

- [`suspend-question-hides-what-it-found.md`](suspend-question-hides-what-it-found.md) — Before suspending, Farhelm says
  that a session "is still active, or Farhelm couldn't check its status", although it knows which of the two applies and
  which session it is.

- [`update-offered-as-newer-version-always.md`](update-offered-as-newer-version-always.md) — Every remote host's menu
  describes Update as "Install the newer Farhelm version", even on a host that is up to date or one where Update's use
  is to start a stopped Farhelm.

- [`busy-host-menu-greys-without-reason.md`](busy-host-menu-greys-without-reason.md) — While a host is being set up or
  updated, its menu greys Retry, Settings, Uninstall, Remove and Delete, but each still describes what it does and none
  says why or for how long.

- [`failed-deletion-line-garbles-its-reason.md`](failed-deletion-line-garbles-its-reason.md) — When deleting a sandbox
  or container fails, Hosts says "Click Retry to try again: <reason>", as if the retry had failed, and the row has no
  Retry button.

- [`retry-on-connected-host-drops-connection.md`](retry-on-connected-host-drops-connection.md) — The first item in a
  healthy host's menu is Retry, "Try the connection again"; choosing it disconnects the host and interrupts its open
  terminals.

- [`update-offered-despite-identity-refusal.md`](update-offered-despite-identity-refusal.md) — On a host with a changed,
  duplicate or unverified identity the menu offers Update as usual, but choosing it can only end in a refusal.

- [`settings-menu-item-misnames-sections.md`](settings-menu-item-misnames-sections.md) — A host's menu describes
  Settings with a "Name" that the dialog calls Alias, and for an SSH host it never mentions the Credentials and Tunnels
  sections.

- [`removing-host-strands-trashed-checkouts.md`](removing-host-strands-trashed-checkouts.md) — Removing a host, or
  uninstalling Farhelm from it, drops its Trash from the app while the trashed checkouts stay on that machine's disk,
  and neither question says so.

- [`row-says-uninstalling-while-checking.md`](row-says-uninstalling-while-checking.md) — Choosing Uninstall makes the
  host's row in Hosts say "Uninstalling…" while Farhelm is only checking the host and has not asked yet.

- [`busy-host-refusals-use-internal-number.md`](busy-host-refusals-use-internal-number.md) — When a host is busy,
  Remove, the Tailscale switch and Uninstall are refused with "host 3 is busy" or "host 3 already has a provisioning
  operation in flight", an internal number.

- [`settings-update-check-shows-no-result.md`](settings-update-check-shows-no-result.md) — Settings, App, Check for
  updates goes back to its old label whatever happened. Up to date, Check failed and an installed update show only
  beside the version behind the dimmed dialog, and the failure's reason can't be read until Settings closes.

- [`failed-restart-to-update-shows-nothing.md`](failed-restart-to-update-shows-nothing.md) — When Restart to update
  can't start its helper, or the update was withdrawn a moment earlier, the menu closes and the app stays open. The
  advice to quit and reopen is only in the version's hover text.

- [`update-reminder-cannot-be-snoozed.md`](update-reminder-cannot-be-snoozed.md) — Once an update waits, the version
  pill flashes and an arrow bounces every 15 minutes of active use until the user restarts. Opening the menu doesn't
  count as having seen it, and there is no Later or setting.

- [`clicking-check-failed-erases-it.md`](clicking-check-failed-erases-it.md) — The amber 'Check failed' beside the
  version is a button that only dismisses itself. Its hover gives the reason but not that a click removes it, so a user
  who clicks for details or a retry may think the problem is solved.

- [`version-hover-promises-updates-while-off.md`](version-hover-promises-updates-while-off.md) — With automatic updates
  off, or while a warning says updates are paused, the version's hover still ends 'When a newer version is ready, this
  highlights so you can restart to update'. Nothing will find one by itself.

- [`settings-claims-updates-work-when-blocked.md`](settings-claims-updates-work-when-blocked.md) — While the version's
  warning says updates are paused or can't be verified, Settings, App still shows 'Install updates automatically' on and
  says Farhelm installs releases in the background, with no hint of the problem.

- [`failed-install-reported-as-failed-check.md`](failed-install-reported-as-failed-check.md) — When an update is found
  but its installation fails or is refused as withdrawn, the sidebar says 'Check failed' and the hover 'The update check
  failed: installing Farhelm X failed', so users suspect their network and check again.

- [`uninstall-refuses-over-stray-file.md`](uninstall-refuses-over-stray-file.md) — If anything unexpected, such as a
  Finder .DS_Store, sits inside Farhelm.app, uninstall stops with 'bundle directory ... contains unexpected entry ...'.
  It doesn't say that nothing was removed or that moving the file out and retrying fixes it.

- [`uninstall-hides-spare-repository-copies.md`](uninstall-hides-spare-repository-copies.md) — Farhelm keeps a ready
  clone of each repository in a hidden folder inside the checkout folder. Both uninstalls name only the data folder as
  kept, so these copies, possibly gigabytes, stay unnoticed with nothing left to clean them up.

- [`uninstall-leaves-stopped-session-processes.md`](uninstall-leaves-stopped-session-processes.md) — A stopped session
  keeps a Farhelm process until it is deleted. Users told to 'stop' their sessions before uninstalling are left with one
  hidden process per stopped session, with no word about it and no program left to end them.

- [`uninstall-silent-while-stopping-supervisor.md`](uninstall-silent-while-stopping-supervisor.md) — After answering y,
  nothing is printed until everything is over. Waiting for the background supervisor to stop can take up to 15 seconds,
  so the terminal looks hung in the middle of a deletion.

- [`uninstall-dry-run-reads-like-removal.md`](uninstall-dry-run-reads-like-removal.md) — 'farhelm uninstall --dry-run'
  prints 'remove the app ...' and 'stop the desktop app's supervisor ...' and exits without a heading or a closing line,
  so its output reads like a log of what was done.

- [`moved-app-uninstall-command-dead.md`](moved-app-uninstall-command-dead.md) — If Farhelm.app was dragged to
  /Applications, the documented ~/.local/bin/farhelm uninstall can't start. Uninstalling from inside the app works but
  leaves the dead link, saying it no longer belongs to this installation.

- [`open-app-uninstall-refusal-unclear.md`](open-app-uninstall-refusal-unclear.md) — Running uninstall with Farhelm
  open, the likeliest mistake, fails after the confirmation with a sentence about a held lock file. It doesn't say that
  nothing was removed or that sessions should be stopped before quitting.

- [`uninstall-silent-about-remote-leftovers.md`](uninstall-silent-about-remote-leftovers.md) — Uninstall's plan and
  closing message say nothing about remote hosts, where Farhelm and agents keep running, or Tensorlake sandboxes, whose
  storage keeps billing. Both are removed from the app, which is gone afterwards.

- [`damaged-install-record-advice-circular.md`](damaged-install-record-advice-circular.md) — If the app's ownership
  record is missing, damaged or unreadable, uninstall says to rerun the installer, and the installer denies having built
  the app and refuses. Neither says that moving the app to the Trash is safe.

- [`uninstall-command-not-on-path.md`](uninstall-command-not-on-path.md) — The refusal for a too-old installation, the
  app's hover for the same case and the website's update page say to run 'farhelm uninstall'. On a default Mac that
  answers 'command not found', because ~/.local/bin isn't on the PATH.

- [`pinned-version-replaced-without-warning.md`](pinned-version-replaced-without-warning.md) — If the user installs an
  older release on purpose and it opens, automatic updates install the latest one over it moments later. Neither the
  installer nor the website says so or names the setting that stops it.

- [`same-version-reinstall-called-update.md`](same-version-reinstall-called-update.md) — A user who runs the installer
  to make sure they have the latest version is told that Farhelm is ready and to quit and reopen it to finish updating,
  even when that version was already installed and running.

- [`background-update-replaces-own-command.md`](background-update-replaces-own-command.md) — If the user keeps their own
  wrapper or link at ~/.local/bin/farhelm, every automatic update renames it and puts Farhelm's link there. Only the
  app's log says so, so the typed command changes with no explanation.

- [`failed-install-leaves-user-guessing.md`](failed-install-leaves-user-guessing.md) — When an update fails partway, for
  example on a full disk, the installer names an internal step such as 'flushing MacOS' and says only to run it again.
  It doesn't say that Farhelm still opens or what to fix first.

- [`repaired-install-still-shows-warning.md`](repaired-install-still-shows-warning.md) — After the user runs the command
  the warning gives, and it succeeds, Farhelm keeps saying that the install didn't finish for up to a day, or until a
  check by hand when automatic updates are off. It can stand beside 'update ready'.

- [`unsupported-login-shell-not-mentioned.md`](unsupported-login-shell-not-mentioned.md) — Farhelm supports only bash
  and zsh as login shells. The installer doesn't mention it, and the alert that can follow tells the user to check
  startup files that are fine.

- [`installer-network-failure-says-http-000.md`](installer-network-failure-says-http-000.md) — If the installer can't
  reach its site, it says 'could not determine the latest release (HTTP 000)' and to set FARHELM_VERSION, which fails
  the same way. It hides the real reason and doesn't say that it ignores proxy settings in ~/.curlrc.

- [`installer-download-failure-shows-raw-error.md`](installer-download-failure-shows-raw-error.md) — If the main
  download fails or the disk fills, the installer stops with only curl's or tar's own line. It doesn't say whether
  anything was installed or to run it again. On a very slow line a 10-minute limit means it can never finish.

- [`installer-folder-permission-error-bare.md`](installer-folder-permission-error-bare.md) — When ~/.local or
  ~/.local/bin belongs to root, for example after another tool's sudo install, the installer ends with 'mkdir:
  Permission denied'. It doesn't say what it needed there or how to repair the folder.

- [`installer-intel-mac-refusal-unclear.md`](installer-intel-mac-refusal-unclear.md) — On an Intel Mac the installer
  says 'farhelm has no release build for Darwin x86_64' and links to the releases page. It never says that Intel Macs
  aren't supported, and the only x86_64 file there is for Linux.

- [`installer-version-advice-easily-misapplied.md`](installer-version-advice-easily-misapplied.md) — The installer says
  'set FARHELM_VERSION=vX.Y.Z to pick one'. Typed in front of the documented curl command, the variable never reaches
  the installer, which then installs the latest version without a word about the one asked for.

- [`installer-linux-refusal-omits-host-setup.md`](installer-linux-refusal-omits-host-setup.md) — Someone who pastes the
  install command on the Linux machine where agents should run reads that Linux is supported for 'session hosts'. It
  doesn't say to add the machine from the Mac app and that nothing needs installing there by hand.

- [`updates-fail-behind-system-proxy.md`](updates-fail-behind-system-proxy.md) — On a Mac whose network needs the proxy
  from System Settings, every update fails. The check uses that proxy, but the installer it starts doesn't. The hover
  gives only an exit status, day after day.

- [`startup-alert-advises-developer-setting.md`](startup-alert-advises-developer-setting.md) — If a program is missing
  from Farhelm.app, the alert says to reinstall or set FARHELM_DESKTOP_FARHELM, a developer variable that an app opened
  from the Dock never sees. It doesn't give the install command.

- [`slow-startup-shows-nothing.md`](slow-startup-shows-nothing.md) — Farhelm waits up to 30 seconds for the login shell,
  and longer for its background service, before any window opens. With slow shell startup files it looks at every launch
  as if it had not started.

- [`shell-failure-alert-omits-last-error.md`](shell-failure-alert-omits-last-error.md) — When the login shell fails,
  Farhelm quotes the first 1 KB of its error output. Harmless early warnings can fill that and push out the last line,
  which usually names the failure. Line breaks show as codes such as <U+000A>.

- [`failed-update-check-hides-cause.md`](failed-update-check-hides-cause.md) — Whether the user is offline, behind a
  blocking proxy or on hotel Wi-Fi with a login page, a failed check says only that it couldn't check get.farhelm.io.
  The real cause is known and written only to a log that the user can't open.

- [`damaged-update-setting-blocks-startup.md`](damaged-update-setting-blocks-startup.md) — If the small file with the
  automatic-updates choice can't be read or rewritten, Farhelm refuses to open with a raw file or parse error. It
  doesn't say that the file can be deleted at the cost of only that choice.

- [`restart-installs-already-outdated-update.md`](restart-installs-already-outdated-update.md) — While an update waits
  for a restart, Farhelm learns of newer releases but doesn't say so. After restarting, the user is soon asked to
  restart again for a version that was already known.

- [`whats-new-claims-zero-fixes.md`](whats-new-claims-zero-fixes.md) — After an update, the header of What's new counts
  only the featured entries and doesn't say so. For v0.47.0 it would say '0 fixed', although the changelog lists many
  fixes.

- [`withdrawn-version-reported-up-to-date.md`](withdrawn-version-reported-up-to-date.md) — If the version a user runs is
  withdrawn and no fixed one exists yet, they get only a small mark beside the version. Its hover gives the reason but
  no next step, and Check for updates answers 'Up to date'.

- [`database-mismatch-advice-incomplete.md`](database-mismatch-advice-incomplete.md) — When Farhelm's two databases no
  longer match, it won't open and says only to restore both from one backup. Without a backup there is no next step, and
  it doesn't say that agents started since the backup keep running unseen.

- [`wake-pill-shows-no-elapsed-time.md`](wake-pill-shows-no-elapsed-time.md) — A launch that first resumes a suspended
  sandbox or container shows one fixed line for a wait that can pass two minutes, with no elapsed time, no session name
  and no cancel, so a slow resume looks the same as a stuck one.

- [`launch-notice-calls-question-a-failure.md`](launch-notice-calls-question-a-failure.md) — After the user moved on,
  one banner, "Session didn't start", covers a launch that only needs a yes or no, a refused Restart with whose agent is
  still running, and a refused Replace with, and it never says which session it means.

- [`checkout-quick-launch-shows-nothing.md`](checkout-quick-launch-shows-nothing.md) — A quick-launch key for a template
  with a new GitHub checkout shows no sign of life while a slow host answers about the folder, for up to 20 seconds, and
  New is meanwhile refused because a launch is pending.

- [`slow-launch-warning-outlives-success.md`](slow-launch-warning-outlives-success.md) — When a session starts after the
  app's 20-second wait, the launcher or its banner goes on saying that the start timed out, the session is not opened,
  and Launch stays ready, which invites a second agent in the same folder.

- [`checkout-refusal-blames-folder-path.md`](checkout-refusal-blames-folder-path.md) — With a new GitHub checkout, a
  launch refused for a mistyped model or a similar reason opens with "managed checkout was not accepted" and ends with
  advice to review the folder path, which is fine, so pressing Launch again fails the same way.

- [`wake-refusal-stays-after-host-connects.md`](wake-refusal-stays-after-host-connects.md) — After a launch fails to
  wake a sandbox or container, the red "This host is unavailable. Wait for it to reconnect" stays when the host comes
  back, so a user who waits as told is not told that they can go on.

- [`reset-forgets-environment-launch.md`](reset-forgets-environment-launch.md) — If the window loses its connection to
  the helm while a new container or sandbox is being made, it forgets the launch: the progress box goes, and if the
  launch then fails, no message, notice or host shows it.

- [`switcher-new-row-drops-typed-name.md`](switcher-new-row-drops-typed-name.md) — When an earlier failed launch is
  still waiting, picking "New session named X" in the quick switcher opens that old launch with its old name, folder and
  error, and the name just typed is dropped without a word.

- [`first-launch-ends-in-blank-pane.md`](first-launch-ends-in-blank-pane.md) — If a new user clicks or types while their
  first session starts, the welcome text goes, the session does not open, and the main area stays empty with nothing
  saying to click the session in the sidebar.

- [`compact-row-cuts-launch-error.md`](compact-row-cuts-launch-error.md) — In compact rows a failed launch's reason
  shows only as hover help cut at eight short lines, and the part lost is the end, where Farhelm puts the terminal's
  last output. The bar above it cuts the same text.

- [`custom-agent-switch-blames-missing-support.md`](custom-agent-switch-blames-missing-support.md) — Choosing a custom
  agent after picking a model says 'Cleared model because this agent doesn't support it' above a Model field that
  accepts one, and moving between two custom agents empties both fields silently.

- [`permission-undo-discards-later-typing.md`](permission-undo-discards-later-typing.md) — Undo on the launcher's red
  'Permissions changed' banner restores the whole form from before the agent switch, so a prompt, name or folder typed
  since then vanishes and cannot be brought back.

- [`model-id-space-refused-at-launch.md`](model-id-space-refused-at-launch.md) — A model ID pasted with a trailing space
  looks accepted in the launcher; Launch then fails with 'model id must be one literal non-option argument without
  whitespace or control characters'.

- [`custom-model-id-not-editable.md`](custom-model-id-not-editable.md) — Clicking into the launcher's Model field to fix
  one character of a long custom model ID empties the field, so the ID can be neither edited nor copied and has to be
  typed again.

- [`custom-command-yolo-lock-unexplained.md`](custom-command-yolo-lock-unexplained.md) — In a command launch, setting
  Agent type to a custom agent changes the user's 'Runs in YOLO mode: No' to Yes and makes No do nothing, with no reason
  shown; the YOLO question then says 'You marked this command' as YOLO.

- [`custom-agent-model-names-refused.md`](custom-agent-model-names-refused.md) — The Model field for a user's own agent
  refuses dots, slashes, colons and capitals, so ordinary names such as gpt-5.5 or vendor/model cannot be used, and
  nothing in the app says a wrapper can map a short name.

- [`command-agent-without-resume-unwarned.md`](command-agent-without-resume-unwarned.md) — The Command tab says
  declaring the agent type lets Farhelm 'track and resume it', but without also ticking Resume and writing a resume
  command the session can never be restarted, and nothing says so before Launch.

- [`restart-with-suggests-switching-agent.md`](restart-with-suggests-switching-agent.md) — In Restart with, entering
  another agent's model answers 'Switch to Claude to use it', but the agent is fixed in that dialog, and nothing points
  to Replace with, which can do it.

- [`restart-with-id-request-lacks-guidance.md`](restart-with-id-request-lacks-guidance.md) — When Farhelm has no saved
  conversation, Restart with asks for 'its ID or session file' but does not say where to find it, which of the two the
  agent takes, or that Replace with works without one.

- [`clone-to-command-loses-tracking.md`](clone-to-command-loses-tracking.md) — Cloning an agent session and moving to
  the Command tab fills in the agent's command but leaves the agent type unset, so the copy has no conversation tracking
  or Restart, and nothing says so.

- [`deleted-custom-agent-refusal-lacks-remedy.md`](deleted-custom-agent-refusal-lacks-remedy.md) — With a deleted custom
  agent selected, Launch answers 'The selected custom agent is no longer registered' and gives no next step, although
  the Command tab and the agent's own help do.

- [`opencode-provider-refused-without-remedy.md`](opencode-provider-refused-without-remedy.md) — Entering a model such
  as anthropic/claude-x for OpenCode is accepted by the form and refused at Launch with 'only the opencode provider is
  supported', without saying that a blank Model uses the user's own OpenCode setup.

- [`codex-higher-efforts-not-offered.md`](codex-higher-efforts-not-offered.md) — For Codex the launcher offers only low,
  medium and high effort, even for models that support more, and does not say that a higher level set in the user's
  Codex configuration applies if Effort is left on Default.

- [`custom-flags-tilde-not-expanded.md`](custom-flags-tilde-not-expanded.md) — A path such as ~/lib in Custom permission
  flags reaches the agent as a literal tilde, while the Wrapper prefix in the same form expands it, and the field does
  not mention the difference.

- [`default-permission-launch-erases-remembered-choice.md`](default-permission-launch-erases-remembered-choice.md) —
  After one Pi or OpenCode session, the launcher forgets that the user runs Claude in YOLO mode and preselects Guarded
  next time; a remembered Guarded or Approve choice can be lost the same way.

- [`custom-flags-clash-omp-muse.md`](custom-flags-clash-omp-muse.md) — OMP's --trusted-extension or a Muse hooks setting
  in Custom permission flags clashes with flags Farhelm adds itself, so the launch fails with an agent error about
  something the user never typed.

- [`codex-profile-refused-without-alternative.md`](codex-profile-refused-without-alternative.md) — Farhelm refuses -p or
  --profile in Codex's Custom flags and says to remove it, but does not say how to use the profile's settings, and a
  declared custom command with a profile fails in Codex instead.

- [`placeholder-before-semicolon-refusal-misleads.md`](placeholder-before-semicolon-refusal-misleads.md) — A valid
  command such as cd {cwd}; make is refused with 'write {cwd} unquoted as its own word', which it already is in Bash;
  nothing says a space is needed before the semicolon.

- [`conversation-id-folder-requirement-unsaid.md`](conversation-id-folder-requirement-unsaid.md) — Pasting a Claude
  conversation ID while another folder is selected starts a session that ends with 'no conversation found', and neither
  the field nor the docs say the folder has to match.

- [`wrapper-memory-shared-across-hosts.md`](wrapper-memory-shared-across-hosts.md) — The wrapper prefix last used for an
  agent is filled in for every host, so a wrapper that exists only on one machine makes the next launch on another
  machine fail with a command that is not found there.

- [`clone-host-note-names-nothing.md`](clone-host-note-names-nothing.md) — When Clone can't keep the original session's
  host, the launcher says to check the host 'selected below', but the host field is above, and it names neither the old
  host nor why it wasn't used (`launcher/entry.rs:512`).

- [`yolo-answers-say-start-for-restart.md`](yolo-answers-say-start-for-restart.md) — After pressing Restart or Replace
  in the launcher, the YOLO question's answers say 'Start YOLO session anyway' and 'Start guarded session instead', as
  if a second session would start (`launcher/view/yolo_question.rs:301`).

- [`launcher-mixes-harness-and-agent.md`](launcher-mixes-harness-and-agent.md) — New says 'Harness default', 'Choose a
  harness' and 'Choose a harness first' beside an Agent tab and messages that say 'Choose an agent', so a new user is
  told to pick something nothing on screen is called (`launcher/view/model_field.rs:52`).

- [`templates-dead-while-saving-template.md`](templates-dead-while-saving-template.md) — While Save as template is open,
  templates in the launcher's side list and search still look available, but a click or Enter on one does nothing and
  gives no reason (`launcher/view/search.rs:443`, `search/start.rs:122`).

- [`clear-prompt-button-cannot-be-undone.md`](clear-prompt-button-cannot-be-undone.md) — The launcher shows Clear
  initial prompt under any typed prompt; one mistaken click erases the text and Undo can't restore it, unlike selecting
  it all and deleting (`launcher/view.rs:1796`).

- [`agent-switch-hides-prompt-silently.md`](agent-switch-hides-prompt-silently.md) — After a first message is typed,
  choosing Goose, Pi, a custom agent or a shell hides the box, and Launch starts the session without the message and
  never says so (`launcher/request.rs:608`).

- [`restart-with-hides-command-mistake.md`](restart-with-hides-command-mistake.md) — Restart with answers a mistake in a
  command or resume command with only 'Correct the command before restarting'; New names the field and the exact problem
  (`launcher/request.rs:478`).

- [`saved-choice-refusal-names-neither.md`](saved-choice-refusal-names-neither.md) — Cloning a session whose effort its
  model no longer offers says 'The saved model or effort is no longer supported' and marks neither, while the form shows
  the old effort as an ordinary button (`launcher/request.rs:446`).

- [`save-as-template-discards-launch.md`](save-as-template-discards-launch.md) — Save as template sits beside Launch,
  but a successful save closes the launcher, drops the form with any unticked values and opens Templates, so the user
  has to build the launch again (`launcher/view/save.rs:117`).

- [`yolo-stop-asking-hides-the-undo.md`](yolo-stop-asking-hides-the-undo.md) — 'Start, and don't ask again on this host'
  turns the YOLO question off for a host for good and doesn't say that this can be undone or where, unlike the app's
  other such answers (`launcher/view/yolo_question.rs:646`).

- [`save-as-template-ignores-later-edits.md`](save-as-template-ignores-later-edits.md) — With Save as template open the
  launcher can still be edited, but the panel keeps the old values: choosing the recipe it asks for changes nothing, and
  Save stores the earlier choices (`templates/save.rs:36`).

- [`save-as-template-misreports-broken-flags.md`](save-as-template-misreports-broken-flags.md) — With an unclosed quote
  in the custom permission flags, Save as template lists just 'Custom' and then refuses with 'Custom permissions need
  permission flags', although flags were typed (`templates/apply.rs:123`).

- [`save-as-template-omits-unpicked-repository.md`](save-as-template-omits-unpicked-repository.md) — If a repository is
  typed but not picked from the list, Save as template shows no Destination row and doesn't say why, so the saved
  template lacks the repository (`templates/save.rs:98`).

- [`save-as-template-refusal-outlives-fix.md`](save-as-template-refusal-outlives-fix.md) — In Save as template, 'A
  template named X already exists' stays on screen after the name is changed or the refused field is unticked, so the
  new choice looks refused too (`templates/save_panel.rs:105`).

- [`templates-show-custom-agent-id.md`](templates-show-custom-agent-id.md) — Save as template and every template list
  name a custom agent by its fixed ID, not the display name on the launcher's button, so after a rename they show the
  old name (`templates/save.rs:203`, `templates/summary.rs:80`).

- [`save-as-template-gives-editor-advice.md`](save-as-template-gives-editor-advice.md) — Save as template can refuse
  with 'Enter a resume command, or remove this field', but the panel has only tick boxes and nothing to fill in or
  remove (`templates/fields.rs:553`).

- [`restart-with-refuses-updated-agent-settings.md`](restart-with-refuses-updated-agent-settings.md) — After a custom
  agent's command or a folder-trust switch changes in Settings, Restart with is the documented way to apply it, but it
  refuses with 'Change a setting before restarting' (`launcher/request.rs:472`).

- [`launch-refused-while-host-resumes.md`](launch-refused-while-host-resumes.md) — If the user has already pressed
  Resume on a sandbox or container and then opens New, Launch is refused with "Choose a connected host before
  launching", as if the host were unusable, although it will be connected soon.

- [`browse-narrow-advice-does-not-work.md`](browse-narrow-advice-does-not-work.md) — In a folder with more than 200
  subfolders or 1,024 entries, Browse leaves folders out and says "Narrow the path and browse again", but typing part of
  a name is refused as a folder that does not exist.

- [`browse-lists-hidden-folders-first.md`](browse-lists-hidden-folders-first.md) — Browse usually starts in the home
  folder, where it lists `.cache`, `.config`, `.ssh` and every other hidden folder first, each as a full path, so the
  user has to scroll past them to find a project.

- [`folder-field-never-completes-paths.md`](folder-field-never-completes-paths.md) — The Folder field opens a list that
  filters as the user types, but it knows only folders used before, so a new folder's whole path has to be typed from
  memory even though the product contract promises completion.

- [`offline-host-says-resolving-folder.md`](offline-host-says-resolving-folder.md) — With a disconnected or not yet
  verified host, the Folder line of a managed checkout says "Resolving checkout folder…" for as long as the form is
  open, although nothing was asked and only a Launch press reveals why.

- [`git-suffix-repository-clones-wrong-address.md`](git-suffix-repository-clones-wrong-address.md) — `acme/bar.git`, as
  left over from a clone address, is offered as a valid repository with a ready folder, but the session then clones
  `https://github.com/acme/bar.git.git` and fails in its terminal.

- [`stale-checkout-preview-refusal-confusing.md`](stale-checkout-preview-refusal-confusing.md) — If another launch takes
  the shown checkout folder first, Launch answers "the checkout preview is no longer current; obtain a new preview
  before resubmitting" and then a second instruction, although the launcher has already fetched the new folder.

- [`checkout-refusals-omit-path-and-setting.md`](checkout-refusals-omit-path-and-setting.md) — When a new checkout's
  folder is refused, the launcher says things like "choose another title", "the checkout root is not a directory" or
  only "Permission denied (os error 13)", without naming the folder, the Name field or the Checkout folder setting.

- [`non-latin-checkout-name-refused.md`](non-latin-checkout-name-refused.md) — Typing a session name in a non-Latin
  script for a managed checkout is refused with "the name contains no usable characters; use letters, digits or
  hyphens", although it consists of letters and leaving Name empty would work.

- [`destination-switch-drops-repository.md`](destination-switch-drops-repository.md) — Clicking Folder to compare and
  then Managed checkout again empties Repository, while the folder survives the same round trip; in a Clone this drops
  the repository that the form had filled in.

- [`unchecked-repository-looks-ready.md`](unchecked-repository-looks-ready.md) — A mistyped or inaccessible repository
  is offered like a known one with an exact folder path, and only after the session exists does Git fail or ask for a
  GitHub username, which reads as a login problem.

- [`folder-with-stray-space-reported-missing.md`](folder-with-stray-space-reported-missing.md) — If a pasted folder path
  ends with a space, the launcher says "This folder does not exist" and the launch is refused, although the folder is
  there and nothing on screen shows the space.

- [`folder-list-claims-no-recent-folders.md`](folder-list-claims-no-recent-folders.md) — The list under Folder says "No
  recent folders" while the history is still loading, after it could not be read, when the host is offline and when the
  typed text matches none, so users think Farhelm forgot their folders.

- [`missing-folder-cannot-be-created.md`](missing-folder-cannot-be-created.md) — Typing a folder for a new project gets
  only "This folder does not exist" and a refused launch, with no offer to create it, and the warning stays even after
  the user has made the folder on the host.

- [`repository-enter-loops-without-launching.md`](repository-enter-loops-without-launching.md) — After choosing a
  repository, Enter only reopens the suggestion list and the next Enter picks a repository again and restarts the folder
  lookup, while in Folder and Name Enter launches; in an empty field Enter picks the newest repository unasked.

- [`checkout-save-error-follows-host-change.md`](checkout-save-error-follows-host-change.md) — After a refused save of
  the checkout folder for one host, the error stays in the launcher when the user picks another host whose checkout
  folder is fine, and nothing on the form dismisses it.

- [`relative-folder-refused-in-internal-words.md`](relative-folder-refused-in-internal-words.md) — Typing `projects/app`
  in Folder gives no warning, and Launch then answers "a relative path would resolve against the supervisor process, not
  the client" without saying to start with `/` or `~/` or marking the field.

- [`failed-clone-repository-stays-suggested.md`](failed-clone-repository-stays-suggested.md) — Farhelm remembers a
  repository before it tries to clone it, so a typing mistake such as `acme/wbesite` is suggested in later launches
  beside the right name, and nothing in the app removes it.

- [`clone-host-round-trip-loses-folder.md`](clone-host-round-trip-loses-folder.md) — When cloning a session that is not
  the open one, picking another host and then the original host again fills Folder with the open session's folder, the
  host's latest folder or `~`, so the clone can start in the wrong project.

- [`checkout-guide-misdescribes-repository-suggestions.md`](checkout-guide-misdescribes-repository-suggestions.md) — The
  guide says that suggestions include clones under the host's checkout folder, but Farhelm suggests only repositories
  launched from it before, so a user who points it at a folder full of clones sees none of them.

- [`missing-checkout-folder-name-called-taken.md`](missing-checkout-folder-name-called-taken.md) — If a checkout's
  folder was deleted by hand but its session is still listed, reusing the name is refused with "a directory with that
  checkout name already exists", which is false and does not mention the session to delete.

- [`managed-github-account-repository-refused.md`](managed-github-account-repository-refused.md) — Repositories whose
  owner has an underscore in the name, as company-managed GitHub accounts such as `jdoe_acme` do, are refused, and the
  launcher answers the exact owner/repo with "No repository matches. Type owner/repo directly."

- [`setting-word-becomes-session-name.md`](setting-word-becomes-session-name.md) — Typing `approve`, `chat`, `custom` or
  an effort the agent lacks says 'Choose a harness first'; once an agent is chosen, the same word only offers to name
  the session (`launcher/search.rs:869`).

- [`agent-chosen-hides-other-agents-models.md`](agent-chosen-hides-other-agents-models.md) — With Codex chosen, typing
  `opus` in the launcher preselects 'Set session name: opus'; `claude opus` and `opus high` do the same with or without
  an agent (`launcher/search.rs:867`).

- [`search-empty-message-names-missing-control.md`](search-empty-message-names-missing-control.md) — `model:` with Grok
  or a shell sends the user to a Model field that is not shown; `effort:` with Cursor, OpenCode or Grok and `perms:yolo`
  on the Command tab say 'No ... matches' (`launcher/search.rs:968`).

- [`host-search-cannot-find-new-environments.md`](host-search-cannot-find-new-environments.md) — Typing `host:sandbox`
  or `host:container` in the launcher answers 'No host matches', while the Host picker in the same form lists New
  sandbox and New container (`launcher/search.rs:670`).

- [`recent-search-misses-words-on-row.md`](recent-search-misses-words-on-row.md) — `recent:` finds nothing for an
  effort, permission, recipe or `~/` path printed on the row, or for two words such as `codex widgets`
  (`launcher/search.rs:843`).

- [`recent-list-leaves-out-setups-unsaid.md`](recent-list-leaves-out-setups-unsaid.md) — The Recent list shows only this
  folder's setups plus any repository or sandbox setup, cut to three; nothing says more exist or mentions `recent:`, and
  a narrow window shows no list (`launcher/recents.rs:177`).

- [`clicking-recent-setup-hides-the-others.md`](clicking-recent-setup-hides-the-others.md) — Taking a recent setup
  filters the Recent list by the choices it just filled in, so after a wrong click the right one is gone, and Reset
  choices may not bring it back (`launcher/view/recents.rs:40`).

- [`grok-word-cannot-switch-agents.md`](grok-word-cannot-switch-agents.md) — With Codex or Claude chosen, `grok` answers
  'No model matches. Enter a custom model ID...', though `claude` and `codex` typed there switch agents
  (`launcher/search.rs:634`).

- [`agent-search-misses-common-names.md`](agent-search-misses-common-names.md) — The launcher's search knows agents only
  by their short label, so `claude code`, `shell` and `terminal` preselect 'Set session name' and no agent is chosen
  (`launcher/search.rs:510`).

- [`pasted-github-address-offered-as-folder.md`](pasted-github-address-offered-as-folder.md) — Pasting
  `https://github.com/acme/widgets` or a `git@` address into the launcher preselects 'Use this path'; the launch is
  refused as 'not absolute', and `gh:` before the address finds nothing (`launcher/search.rs:515`).

- [`unusable-recent-setups-look-usable.md`](unusable-recent-setups-look-usable.md) — The Recent list offers setups whose
  recipe or container host is gone, unmarked and named 'on host 7'; only taking one shows that it cannot launch
  (`launcher/recents.rs:178`).

- [`command-launches-missing-from-recents.md`](command-launches-missing-from-recents.md) — A user who launches their own
  command from New's Command tab finds it neither in the Recent list nor under `recent:`, with no hint that Clone or a
  template would keep it (`store.rs:218`).

- [`recent-setup-enter-drops-hidden-prompt.md`](recent-setup-enter-drops-hidden-prompt.md) — After Reset choices, a
  typed initial prompt is kept but hidden; Enter on a recent Pi, Goose or shell setup then launches without it and
  closes the launcher unsaid (`launcher/view/search/start.rs:158`).

- [`command-box-omits-name-label.md`](command-box-omits-name-label.md) — Typing `website` to name a session offers only
  a saved folder or recent setups if one contains the word; 'Set session name' is missing and the launcher never
  mentions `name:` (`launcher/search.rs:868`).

- [`arrow-keys-ignore-clicked-start-row.md`](arrow-keys-ignore-clicked-start-row.md) — The clicked recent setup or
  template keeps the selection color, but Down highlights the first row, so two rows look selected and Enter may launch
  the wrong one (`launcher/view/search/start.rs:297`).

- [`recent-setup-details-cut-without-cue.md`](recent-setup-details-cut-without-cue.md) — Below a highlighted recent
  setup, long permission flags push the wrapper prefix out of a 140-pixel area; nothing shows that more is hidden or
  mentions Page Down (`launcher/view/search.rs:1298`).

- [`retired-container-setup-refusal-misleads.md`](retired-container-setup-refusal-misleads.md) — A recent setup from the
  retired container support looks usable, but choosing it answers 'Containerized sessions are retired and support Delete
  only', which is about sessions, not setups (`launcher/view/search.rs:487`).

- [`search-refusal-outlives-its-cause.md`](search-refusal-outlives-its-cause.md) — 'New containers and sandboxes always
  start in their home folder' and similar refusals stay under the command box after the user changes the form, because
  form edits do not clear them (`launcher/view.rs:1116`).

- [`command-tab-switch-raises-yolo-unwarned.md`](command-tab-switch-raises-yolo-unwarned.md) — With Guarded chosen for
  Codex, typing `opencode` while the Command tab is open lands on the Agent tab with YOLO and no red 'Permissions
  changed' banner (`launcher/draft.rs:1093`).

- [`command-box-invites-fixed-fields.md`](command-box-invites-fixed-fields.md) — Restart with's box says 'type an agent,
  host, folder, model or name…' though all but the model are refused, and its hint says Enter 'launches' where it
  restarts (`launcher/view.rs:866`, `launcher/view/search.rs:773`).

- [`command-pane-blank-with-leftover-text.md`](command-pane-blank-with-leftover-text.md) — After typing in the launcher
  and clicking into the form, the side column shows neither matches nor recent setups, and clicking the box again does
  not bring them back (`launcher/view/search/start.rs:213`).

- [`recent-list-omits-latest-setup.md`](recent-list-omits-latest-setup.md) — 'Recent' ranks by number of launches and
  shows three, so a setup launched a minute ago is absent until it is used as often as older habits
  (`launcher/recents.rs:199`).

- [`terminal-bell-does-nothing.md`](terminal-bell-does-nothing.md) — A command or program that rings the terminal bell
  to say it is done produces no sound, flash or mark in Farhelm, and nothing says that bells are ignored.

- [`sound-preview-silent-without-pw-play.md`](sound-preview-silent-without-pw-play.md) — On a Linux desktop without
  PipeWire's pw-play, Farhelm's sounds never play and the preview buttons in Settings do nothing, with no word about the
  missing program.

- [`clear-token-discards-typed-token.md`](clear-token-discards-typed-token.md) — A user who pastes a new ntfy token and
  also turns on "Clear saved token" to get rid of the old one ends up with no token saved, while the form says the
  settings were saved.

- [`ntfy-setup-refusals-miss-the-slip.md`](ntfy-setup-refusals-miss-the-slip.md) — Small ntfy setup slips get unhelpful
  answers: a topic pasted with a trailing space is refused as if it had bad letters, and a server typed without https://
  gets "enter a valid server URL" with no mention of what is missing.

- [`blocked-alert-switch-asks-no-agent.md`](blocked-alert-switch-asks-no-agent.md) — Turning on the "Agent is blocked"
  phone alert usually sends nothing, because agents are told to report being blocked only by a second switch that is off
  by default; the form shows no warning about it.

- [`blocked-criteria-lose-line-breaks.md`](blocked-criteria-lose-line-breaks.md) — The box for "What counts as blocked"
  invites a list, but Save turns every line break into a space and shows the rules run together; neither that nor the
  1000-character limit is mentioned.

- [`phone-alerts-stop-while-asleep.md`](phone-alerts-stop-while-asleep.md) — Phone alerts stop when the computer running
  Farhelm goes to sleep, although agents on other machines keep working and asking; Settings and the docs say only to
  keep the window open.

- [`open-session-silent-when-user-away.md`](open-session-silent-when-user-away.md) — A user who leaves Farhelm in front
  and steps away hears no waiting or approval sound from the open session: an active window counts as watching, even if
  nobody has touched it.

- [`no-attention-sign-outside-window.md`](no-attention-sign-outside-window.md) — With the computer muted and Farhelm
  behind another window, nothing shows that an agent is waiting: no Dock badge, attention request or title change, only
  a sound played once.

- [`quiet-hours-do-not-silence-sounds.md`](quiet-hours-do-not-silence-sounds.md) — A user who wants Farhelm's sounds off
  for a call or the night finds only Quiet hours, which silences phone alerts alone and does not say so; the computer
  keeps chiming, probably also under Do Not Disturb.

- [`lost-host-sends-no-phone-alert.md`](lost-host-sends-no-phone-alert.md) — When Farhelm loses a remote host, phone
  alerts for its sessions stop and no alert or Settings text says so, so an absent user reads the silence as progress.

- [`read-announcement-entry-says-resolved.md`](read-announcement-entry-says-resolved.md) — The bell's entry for an
  announcement says only "New announcement"; once read it says "Resolved" with no button, so a user who wants to read it
  again finds a dead entry.

- [`alerts-past-five-a-minute-lost.md`](alerts-past-five-a-minute-lost.md) — When more than five sessions start waiting
  within a minute, the rest send no phone alert; the only trace is "(and 3 more)" on some later alert, perhaps hours
  later, and the app never mentions the limit.

- [`refused-test-alert-shows-raw-reply.md`](refused-test-alert-shows-raw-reply.md) — When Send test is refused, the user
  reads up to 512 characters of the server's raw JSON or HTML, with line breaks shown as "<U+003C>U+000A>", and no hint
  to check the token or address.

- [`phone-alert-says-this-machine.md`](phone-alert-says-this-machine.md) — Phone alerts for sessions on the user's own
  computer read "<title> on this machine is waiting for you"; read on a phone that names no computer, and two computers
  sharing a topic cannot be told apart.

- [`ntfy-setup-omits-subscribing.md`](ntfy-setup-omits-subscribing.md) — A first-time ntfy user fills in the form, sees
  "Test alert sent" and gets nothing on the phone: that the ntfy app must be installed and subscribed to the topic is
  said only in a hover tooltip.

- [`closing-bell-resolves-unseen-notices.md`](closing-bell-resolves-unseen-notices.md) — Closing the notifications panel
  marks entries below the visible part read; for a deleted session's leftover files that also resolves them, so Clear
  resolved can remove the only mention of where the files are, unseen.

- [`closing-feedback-discards-typed-message.md`](closing-feedback-discards-typed-message.md) — One Escape, Cancel or ×
  in Send feedback discards a long typed message with no question, and reopening the dialog starts blank, even after a
  failed send that said "Your text is still here".

- [`feedback-thanks-vanishes-too-soon.md`](feedback-thanks-vanishes-too-soon.md) — The thanks after sending feedback
  shows for 1.5 seconds and then the dialog closes, so a user who looked away during the send, or reads slowly, never
  sees a confirmation.

- [`feedback-refusal-shows-only-http-number.md`](feedback-refusal-shows-only-http-number.md) — A refused feedback send
  reads "returned an error (HTTP 429)" or "(HTTP 503)" with advice to try again, so a user who hit the send limit is not
  told that waiting about ten minutes is what helps.

- [`feedback-length-limit-hides-count.md`](feedback-length-limit-hides-count.md) — Pasting a log into Send feedback
  disables Send and says only that the message is longer than 4000 characters, so the user cuts text by guesswork until
  the line goes away.

- [`copy-buttons-never-confirm-click.md`](copy-buttons-never-confirm-click.md) — Copy on a host setup plan, a host's
  last connection error, the uninstall notice and approval cards changes nothing on screen, while other copy controls
  say "Copied", so the user cannot tell whether the click worked.

- [`feedback-dialog-ignores-enter-to-send.md`](feedback-dialog-ignores-enter-to-send.md) — In Send feedback, Cmd+Enter
  (Ctrl+Enter on Linux) in the message and Enter in the contact line do nothing, with no hint, and on a Mac plain Tab
  skips Send by default.

- [`expired-announcement-shown-without-date.md`](expired-announcement-shown-without-date.md) — An unread announcement
  opens at the next start even after its expiry or after the update it asked for, and neither that dialog nor the
  history shows a date, so old advice looks current.

- [`finished-sessions-keep-terminals-in-memory.md`](finished-sessions-keep-terminals-in-memory.md) — A finished session
  keeps its terminal in memory, up to about 56 MB with a full history, until it is deleted, so a user who keeps old
  sessions can use gigabytes on a Mac or small server without being told why.

- [`survival-guide-links-to-stub.md`](survival-guide-links-to-stub.md) — Ten docs pages link to "What survives what" for
  what quitting, updating or rebooting ends, some promising the full answer, but that page is a stub without it.

- [`replace-with-form-outlives-its-source.md`](replace-with-form-outlives-its-source.md) — After a slow Replace with
  succeeds, or the old session is deleted meanwhile, the form still offers Replace for a session that no longer exists,
  then refuses with an internal phrase and cannot launch what was typed.

- [`repeated-slow-replace-starts-two-agents.md`](repeated-slow-replace-starts-two-agents.md) — After a slow Replace
  times out, its button works again with no warning, and a second press can start a second replacement with the same
  title and folder while the first is still under way.

- [`half-finished-replace-names-raw-ids.md`](half-finished-replace-names-raw-ids.md) — When Replace starts the new
  session but cannot remove the old one, its message names both only by long internal ids that the app shows nowhere,
  while the two rows have the same title.

- [`row-menu-lacks-restart.md`](row-menu-lacks-restart.md) — The row menu of an ended or interrupted session offers
  Clone, Replace with, Replace, Stop and Delete but no Restart, so a user who wants the conversation back is led to
  Replace, which discards it.

- [`replace-question-omits-folder-stays.md`](replace-question-omits-folder-stays.md) — Replace's question lists what is
  killed and discarded but never says that the new session opens in the same folder with uncommitted work in place,
  which Delete's question on the same session gives reason to doubt.

- [`command-sessions-called-agents.md`](command-sessions-called-agents.md) — For a session that runs a plain command
  such as a dev server, Stop, Replace and Restart speak of "the agent" and of discarding a conversation, neither of
  which exists.

- [`restart-question-omits-what-stays.md`](restart-question-omits-what-stays.md) — Restart's question says only that it
  stops the agent and its processes, ends in a colon with nothing after it, and does not say that the conversation
  continues and terminal tabs stay open.

- [`restart-refusals-address-programs.md`](restart-refusals-address-programs.md) — Refused Restarts tell the user to
  "refresh the session", "re-present the offer" or "send the restart again with that consent", none of which the app can
  do, and several leave out what would work.

- [`old-session-refusals-say-launch-kinds.md`](old-session-refusals-say-launch-kinds.md) — A session from an early
  release that cannot be restarted with changed settings or copied is refused as "created before launch kinds", a term
  that exists only inside the project.

- [`dropped-link-error-hides-unknown-outcome.md`](dropped-link-error-hides-unknown-outcome.md) — If a host's connection
  drops during a Stop, Restart, Rename or Delete, the session says only "the supervisor connection closed after the
  request was sent", not that the action may have happened.

- [`reconnected-host-refuses-guarded-replace-answer.md`](reconnected-host-refuses-guarded-replace-answer.md) — If the
  host reconnects while Replace's question about running without approvals is open, the guarded answer is refused with
  internal host and connection numbers and the advice to "re-read the host".

- [`recloned-checkout-refuses-restart.md`](recloned-checkout-refuses-restart.md) — If the user clones a Farhelm-made
  checkout again at the same path or moves it behind a link, Restart of its session always fails with an internal
  "identity" message that offers no way on, though the folder is there.

- [`missing-checkout-restart-error-unnamed.md`](missing-checkout-restart-error-unnamed.md) — When a checkout's folder
  was renamed, deleted or is on an unplugged disk, Restart says only "No such file or directory (os error 2)" or
  "identity no longer matches (Missing)", without naming the folder.

- [`moved-folder-blocks-restart.md`](moved-folder-blocks-restart.md) — After the user moves or renames a project folder,
  even with a link left at the old path, Restart refuses every session there for good and names no way to continue the
  conversation.

- [`failed-restart-hides-stopped-agent.md`](failed-restart-hides-stopped-agent.md) — When Restart has stopped the agent
  and the new one cannot start, the error speaks of terminal hosts and launch specs and never says that the agent was
  stopped, the conversation is kept and Restart can be tried again.

- [`restart-discards-unsent-terminal-prompt.md`](restart-discards-unsent-terminal-prompt.md) — One click on Restart
  discards text the user has typed into an idle terminal agent but not yet sent, without a warning, and it is not in the
  restarted terminal's scrollback either.

- [`replace-creates-before-unremovable-source-check.md`](replace-creates-before-unremovable-source-check.md) — When an
  ended session's terminal can no longer be read, Replace starts the new session first and only then finds that the old
  one cannot be removed, so both remain and every further press adds another.

- [`replace-drops-mid-session-model-choice.md`](replace-drops-mid-session-model-choice.md) — Replace of an Antigravity
  (Farhelm) session promises a fresh session "with the same settings" but goes back to the model and effort from launch,
  dropping what the user chose since with /model and /effort.

- [`restart-reverts-terminal-model-change.md`](restart-reverts-terminal-model-change.md) — Restart of a terminal agent
  such as Claude or Codex passes the model and effort chosen at launch again, which can silently undo a change the user
  made inside the agent since then.

- [`named-restart-reopens-previous-conversation.md`](named-restart-reopens-previous-conversation.md) — After Restart
  with switched a Codex, Muse or Antigravity (TUI) session to another conversation, a Restart before the first message
  reopens the previous one although the button says it "resumes this conversation".

- [`unbuilt-recipe-promises-automatic-preparation.md`](unbuilt-recipe-promises-automatic-preparation.md) — A new
  recipe's row says the first new host or session will prepare it in about a minute, but a sandbox session is refused
  with 'No snapshot yet' until the user builds the snapshot (`settings/recipes/prepared.rs:123`).

- [`snapshot-build-cannot-be-stopped.md`](snapshot-build-cannot-be-stopped.md) — While a billed snapshot build runs, its
  recipe row offers no way to stop it short of deleting the recipe, and shows no elapsed time, so a stuck step looks
  like a slow one (`settings/recipes.rs:373`).

- [`late-recipe-delete-failure-never-shown.md`](late-recipe-delete-failure-never-shown.md) — When a slow recipe Delete
  fails after 20 seconds, the row goes on saying that the deletion carries on; the reason reaches only the log, and the
  user must delete again to learn it (`environment/recipes.rs:1282`).

- [`recipe-delete-omits-launch-templates.md`](recipe-delete-omits-launch-templates.md) — The question before deleting a
  recipe names hosts, builds and images but not the launch templates that use it, so a template later fails with 'Recipe
  "name" is unavailable' (`settings/recipes/editor/leaving.rs:226`).

- [`recipe-cannot-be-duplicated.md`](recipe-cannot-be-duplicated.md) — Recipe names are permanent and there is no
  Duplicate, so fixing a mistyped name or making a variant means retyping every package, tunnel, endpoint and credential
  choice (`settings/recipes/editor.rs:327`).

- [`recipe-delete-shows-no-progress.md`](recipe-delete-shows-no-progress.md) — After the user confirms Delete on a
  recipe, the editor only greys out for up to 20 seconds; the button still reads 'Delete' and no line says that a
  deletion is running (`settings/recipes/editor.rs:745`).

- [`leftover-build-cleanup-no-retry.md`](leftover-build-cleanup-no-retry.md) — When deleting an old build sandbox or
  snapshot fails, the recipe row says so in quiet text without mentioning cost, and the only remedies are another billed
  build or deleting the recipe (`settings/recipes.rs:414`).

- [`damaged-tensorlake-ssh-key-no-recheck.md`](damaged-tensorlake-ssh-key-no-recheck.md) — With a damaged Tensorlake SSH
  key, Settings says to remove a folder and create a new key, but shows no Create button and no way to check again until
  Settings is reopened (`settings/tensorlake_ssh_key.rs:274`).

- [`tensorlake-setup-omits-tl-instructions.md`](tensorlake-setup-omits-tl-instructions.md) — Setting up Tensorlake
  requires a command from its separate `tl` tool, but neither Settings nor the docs link to it or say how to install it
  and sign in (`settings/tensorlake_ssh_key.rs:75`).

- [`key-test-ignores-unsaved-key.md`](key-test-ignores-unsaved-key.md) — With a replacement Tensorlake key typed but not
  saved, Test checks the old key and answers 'The key works' beside the new one, without saying which key it tested
  (`settings/tensorlake_key.rs:562`).

- [`restart-drops-unfinished-sandbox-cleanup.md`](restart-drops-unfinished-sandbox-cleanup.md) — If a leftover sandbox
  is deleted but its snapshots are not, restarting Farhelm drops the row with Retry cleanup, and the list says 'None
  found' while the snapshots may still bill (`tensorlake/orphans.rs:44`).

- [`old-preparation-failure-shows-no-time.md`](old-preparation-failure-shows-no-time.md) — A recipe's red 'Preparation
  failed' line gives no time and stays until the next new host or session, so an old failure looks like a current one
  (`settings/recipes/prepared.rs:104`).

- [`leftover-sandbox-delete-shows-no-progress.md`](leftover-sandbox-delete-shows-no-progress.md) — After the user
  confirms Delete on a leftover sandbox, the row still reads as before and buttons only turn unavailable, for up to 20
  seconds (`settings/tensorlake_sandboxes.rs:413`).

- [`failed-sandbox-setup-keeps-rejected-size.md`](failed-sandbox-setup-keeps-rejected-size.md) — After a sandbox setup
  fails over its CPU, memory or disk size, changing the recipe and re-running uses the old size again, though no sandbox
  exists yet, and nothing says to delete the host and add it again (`provisioning/tensorlake_add.rs:907`).

- [`add-host-shows-raw-build-steps.md`](add-host-shows-raw-build-steps.md) — While Add host builds a snapshot, Hosts
  shows internal names such as 'Snapshot build: ClaudeCode' without a step count, and a failure does not say which step
  failed (`tensorlake/build.rs:605`).

- [`create-wait-says-few-minutes.md`](create-wait-says-few-minutes.md) — If the connection drops while Farhelm asks
  Tensorlake for a sandbox, Retry, setup and Delete are refused for up to 15 minutes, but each message says to try again
  'in a few minutes' (`tensorlake/build.rs:2090`).

- [`sandbox-capacity-wait-hides-reason.md`](sandbox-capacity-wait-hides-reason.md) — When Tensorlake has no room for a
  sandbox, a launch, setup or build sits at 'creating' for many minutes without a reason, and the failure afterwards
  drops or codes the reason Tensorlake gave (`tensorlake/hosts.rs:520`).

- [`rejected-key-message-omits-settings.md`](rejected-key-message-omits-settings.md) — When the Tensorlake key has
  expired, setup, launch and Delete say only 'Tensorlake rejected the API key (HTTP 401)' and to try again, not that it
  must be replaced in Settings (`tensorlake/api.rs:237`).

- [`preparation-name-clash-names-no-sandbox.md`](preparation-name-clash-names-no-sandbox.md) — When a leftover sandbox
  blocks snapshot preparation, the message says to remove 'a sandbox' in Tensorlake without naming it, and Settings'
  list of leftovers leaves it out (`tensorlake/build.rs:1792`).

- [`add-host-fails-with-rebuild.md`](add-host-fails-with-rebuild.md) — Adding a Tensorlake host while its recipe is
  being rebuilt waits for the whole rebuild and fails if it fails, although the recipe's previous snapshot is still good
  (`tensorlake/build.rs:573`).

- [`older-debian-base-fails-on-gh.md`](older-debian-base-fails-on-gh.md) — On an older Debian or Ubuntu base that meets
  every listed requirement, the build can fail with 'Unable to locate package gh', a package that Farhelm adds and the
  editor never mentions (`tensorlake/build_script.rs:146`).

- [`setup-rerun-shows-internal-snapshot-note.md`](setup-rerun-shows-internal-snapshot-note.md) — Re-running a sandbox's
  setup after its sandbox was requested shows the step note 'recover the host's recorded prepared-snapshot create',
  which means nothing to a user (`provisioning/tensorlake_add.rs:1608`).

- [`quitting-kills-snapshot-build-unwarned.md`](quitting-kills-snapshot-build-unwarned.md) — Closing Farhelm or
  restarting it to update ends a running billed snapshot build without a warning, though sessions survive a quit; the
  row later says the build 'stopped when the helm stopped' (`desktop.rs:85`).

- [`snapshot-build-end-not-announced.md`](snapshot-build-end-not-announced.md) — When a snapshot build that takes many
  minutes finishes or fails, nothing outside the recipe screens says so, so an early failure can go unnoticed until the
  sandbox is wanted (`tensorlake/build.rs:655`).

- [`farhelm-snapshot-base-builds-then-fails.md`](farhelm-snapshot-base-builds-then-fails.md) — A recipe based on a
  snapshot of a sandbox that ran Farhelm passes the whole billed build and reads 'Snapshot built', but every host or
  session made from it is then refused (`tensorlake/build_script.rs:109`).

- [`deleted-snapshot-still-shown-ready.md`](deleted-snapshot-still-shown-ready.md) — If a recipe's snapshot is deleted
  in Tensorlake, Farhelm still says 'Snapshot built' or 'Ready' while every new host and session fails with 'no such
  sandbox or snapshot', and nothing says to rebuild (`tensorlake/build.rs:2010`).

- [`timed-out-build-step-drops-log.md`](timed-out-build-step-drops-log.md) — When a build step times out, after 45
  minutes for packages, Farhelm says only that the command did not finish and deletes the sandbox with the log, so the
  user cannot tell what was stuck (`tensorlake/shell.rs:48`).

- [`one-agent-installer-fails-whole-build.md`](one-agent-installer-fails-whole-build.md) — Every snapshot build installs
  both Claude Code and Codex, and a failure of either installer fails the whole billed build, with no way to leave one
  out (`tensorlake/build.rs:772`).

- [`failed-sandbox-delete-advises-remove-host.md`](failed-sandbox-delete-advises-remove-host.md) — When deleting a
  sandbox fails, the message says to 'remove the host again', but the button is called Delete sandbox or Retry, and
  Remove means something else for SSH hosts (`tensorlake/hosts.rs:786`).

- [`ended-sandbox-blamed-on-outside-deletion.md`](ended-sandbox-blamed-on-outside-deletion.md) — A sandbox that
  Tensorlake itself ended is reported as 'deleted outside Farhelm', and the reason that Tensorlake gave is dropped
  (`tensorlake/hosts.rs:110`).

- [`half-deleted-sandbox-blamed-on-outsider.md`](half-deleted-sandbox-blamed-on-outsider.md) — If Delete sandbox ends
  the sandbox but cannot delete its snapshots, the host comes back as 'deleted outside Farhelm', and nothing on it says
  that snapshots are left and may bill (`tensorlake/hosts.rs:709`).

- [`sandbox-delete-offered-while-suspending.md`](sandbox-delete-offered-while-suspending.md) — While a sandbox is slowly
  suspending or resuming, Hosts offers Delete sandbox, and confirming it is refused with 'host 7 is busy' and a list
  that names neither Suspend nor Resume (`hosts/offers.rs:617`).

- [`new-key-cannot-retry-sandbox-cleanup.md`](new-key-cannot-retry-sandbox-cleanup.md) — If deleting a leftover sandbox
  fails because of the API key, saving a working key does not help: Retry cleanup demands the old key back, and only
  restarting Farhelm clears the row (`tensorlake/orphans.rs:55`).

- [`already-gone-leftover-shows-404.md`](already-gone-leftover-shows-404.md) — Deleting a leftover sandbox that has
  meanwhile disappeared removes its row but leaves a red 'no such sandbox or snapshot (HTTP 404)' under the list, though
  nothing is left to do (`tensorlake/orphans.rs:211`).

- [`refused-ssh-key-unexplained-on-reconnect.md`](refused-ssh-key-unexplained-on-reconnect.md) — When Tensorlake no
  longer accepts Farhelm's SSH key, every existing sandbox becomes unreachable with raw 'Permission denied (publickey)'
  text; only new sandboxes get the advice to register the key again (`tensorlake/ssh.rs:182`).

- [`quiet-command-sandbox-suspended-unwarned.md`](quiet-command-sandbox-suspended-unwarned.md) — A long command that
  prints nothing in a sandbox session's main terminal reads Idle and is suspended after 30 minutes, while the setting's
  help warns only about extra shell tabs (`environment_ui.rs:1682`).

- [`unreadable-session-blocks-auto-suspend-silently.md`](unreadable-session-blocks-auto-suspend-silently.md) — One
  session whose terminal Farhelm cannot read stops a sandbox from ever auto-suspending while connected, and nothing says
  why it stays awake and bills (`environment/auto_suspend.rs:26`).

- [`skipped-sessions-get-red-lines.md`](skipped-sessions-get-red-lines.md) — Pressing Resume or Suspend on a mixed
  selection leaves a red "skipped" line on every marked session that doesn't run in a sandbox or container, and the line
  can't be dismissed.

- [`batch-yolo-questions-outlive-permanent-answer.md`](batch-yolo-questions-outlive-permanent-answer.md) —
  Restart/Replace on several YOLO sessions puts one large question under each. "Start, and don't ask again on this host"
  starts only that session, and the others go on asking, so some never start.

- [`running-mark-hides-restart-replace.md`](running-mark-hides-restart-replace.md) — After a reboot, one still-running
  session among the marked ones makes Restart/Replace disappear from the marked bar and menu, and nothing says why or
  which session is the cause.

- [`disabled-restart-replace-help-misleads.md`](disabled-restart-replace-help-misleads.md) — When marked sessions only
  need their container resumed, the disabled Restart/Replace says something is running or the host "isn't ready". In
  mixed selections it sends "retired" sessions to a command they don't have.

- [`bulk-delete-rows-end-mid-sentence.md`](bulk-delete-rows-end-mid-sentence.md) — In the question for deleting several
  sessions, each row ends in a colon with nothing after it. An ended session's row says only "Delete anyway:", so the
  text looks cut off and doesn't say what happens.

- [`second-stop-press-claims-not-started.md`](second-stop-press-claims-not-started.md) — A double-click on Stop in the
  marked bar leaves a red "not started, another operation was in progress. Try again." on a session whose Stop is
  running and then succeeds.

- [`failed-environment-deletion-called-running.md`](failed-environment-deletion-called-running.md) — When deleting a
  sandbox has failed, the marked bar's disabled buttons still say it is being deleted. The user waits, though nothing
  will happen until they press Retry in Hosts and the sandbox may go on costing money.

- [`failed-bulk-rows-lose-their-marks.md`](failed-bulk-rows-lose-their-marks.md) — When some sessions of a bulk Stop or
  Delete fail, all marks are cleared and no count of failures appears. The user has to find the red rows, which may be
  out of view, and mark them again to retry.

- [`suspend-skip-reason-hides-already-suspended.md`](suspend-skip-reason-hides-already-suspended.md) — When a marked
  sandbox is already suspended, bulk Suspend lists it as skipped because the action "is unavailable in the host's
  current state", without saying that the sandbox is already suspended.

- [`quitting-drops-queued-bulk-work.md`](quitting-drops-queued-bulk-work.md) — A confirmed bulk Stop, Delete or
  Restart/Replace sends one session at a time per host. Quitting or losing the connection to the helm partway drops the
  rest, and nothing says so, then or at the next start.

- [`marked-stop-offered-for-offline-hosts.md`](marked-stop-offered-for-offline-hosts.md) — When a host is offline, each
  of its sessions' own Stop is disabled until it reconnects. The marked bar's Stop is enabled for the same sessions,
  then fails on each of them and clears the marks.

- [`bulk-skip-overwrites-earlier-failure.md`](bulk-skip-overwrites-earlier-failure.md) — Each session shows one message.
  When a bulk action leaves a session out, its "skipped" line replaces an earlier failure there, such as a Replace that
  created a new session but couldn't remove the old one.

- [`host-change-drops-queued-restarts.md`](host-change-drops-queued-restarts.md) — If a host is being added while a bulk
  Restart/Replace works through its queue, sessions reached then are dropped with "Wait for the host change to finish".
  The user waits, and those sessions never start.

- [`shift-click-marks-from-open-session.md`](shift-click-marks-from-open-session.md) — Shift+click always marks from the
  open session, not from the row last clicked, and drops earlier marks. Cmd+click on row 10 and Shift+click on row 15
  can mark rows 2 to 15, which a bulk Stop or Delete then acts on.

- [`small-marked-actions-clear-the-marks.md`](small-marked-actions-clear-the-marks.md) — Pin, Mute, Move to group and
  Mark read clear the marks as soon as they are chosen. A user who wants to move nine sessions to a group and then mute
  them has to mark all nine again.

- [`marked-menu-mixes-marked-and-selected.md`](marked-menu-mixes-marked-and-selected.md) — In the menu for marked
  sessions, one item says "selected sessions" where all others say "marked", so it may seem to mean the open session.
  The heading, "Session metadata", is an internal term.

- [`replace-refusal-uses-unexplained-terms.md`](replace-refusal-uses-unexplained-terms.md) — When Restart/Replace on
  marked sessions can't tell whether one can resume, the error speaks of "conversation reports" and a "Resume link",
  terms the app never explains, and doesn't say what to do.

- [`ungroup-dissolves-group-in-one-click.md`](ungroup-dissolves-group-in-one-click.md) — Ungroup sits directly under
  Move down in a group's menu and acts at once, so one slip scatters a hand-built group's sessions with no question and
  no undo, and the user has to find and regroup every member.

- [`pin-to-top-stays-inside-group.md`](pin-to-top-stays-inside-group.md) — Pin to top says it keeps the session above
  unpinned ones, but a session in a group moves only to the top of that group, below other groups' unpinned sessions and
  out of sight when the group is collapsed.

- [`global-pins-replaces-remove-from-group.md`](global-pins-replaces-remove-from-group.md) — For a pinned session, Move
  to group offers Global pins where every other session gets Remove from group. The name appears nowhere else in the app
  and looks like one more group, so the way out of the group is hard to recognize.

- [`menu-group-changes-look-ignored.md`](menu-group-changes-look-ignored.md) — When Move to group or Ungroup is chosen
  with the pointer over the list, the rows stay in their old place for 5 seconds or until the pointer leaves, with no
  message, so the command looks failed. An ungrouped heading stays but ignores clicks.

- [`group-vanishes-with-last-session.md`](group-vanishes-with-last-session.md) — Deleting or moving out a group's last
  session removes the group with its name, position and folded state, and nothing at the Delete says so. A user who
  clears finished sessions has to rebuild the project's group the next day.

- [`new-sessions-start-outside-groups.md`](new-sessions-start-outside-groups.md) — New and Clone offer no group, and
  even a clone of a grouped session appears among the ungrouped ones, as do sessions its agent starts. A user who groups
  by project has to move every new session in by hand.

- [`collapsed-group-hides-member-failures.md`](collapsed-group-hides-member-failures.md) — A folded group's heading
  shows nothing when a session inside it ended in an error, was interrupted, or refused a Stop, Delete or Restart. The
  user finds out only on opening the group, and a running member even shows a green dot.

- [`drag-handle-without-any-destination.md`](drag-handle-without-any-destination.md) — With no groups, every session
  still has a handle that says it moves the session into or out of a group. The row lifts, no destination appears and
  the drop does nothing, with no word on how to make a group.

- [`marked-drag-offers-pointless-destination.md`](marked-drag-offers-pointless-destination.md) — With two pins marked,
  dragging one no longer reorders: a whole area lights up, and letting go does nothing. Marked ungrouped sessions are
  even offered a strip to remove them from a group they are not in.

- [`group-drag-cannot-land-last.md`](group-drag-cannot-land-last.md) — To move a group last, the user has to drop it on
  the lower half of the last group's name. Below that group's sessions, where it would land, nothing happens, and the
  line at the working spot is drawn inside the other group.

- [`pinned-drag-refused-by-collapsed-group.md`](pinned-drag-refused-by-collapsed-group.md) — Dragging an unpinned
  session onto a folded group, or out of its group onto the loose sessions, moves it. The same drag of a pinned session
  is ignored with no highlight and no reason, though its menu can do both.

- [`refused-unpin-reported-as-pin.md`](refused-unpin-reported-as-pin.md) — When Unpin, Unmute or Remove from group
  fails, the session's row says Pin:, Mute: or Move to group: before the reason, so the message names an action the user
  did not take.

- [`adopted-host-leaves-invisible-group.md`](adopted-host-leaves-invisible-group.md) — Adopting a reinstalled host
  removes its old sessions but not their group memberships. A group that held only those sessions is never drawn again,
  yet New group refuses its name with 'a group already has that name'.

- [`launch-under-filter-hides-new-session.md`](launch-under-filter-hides-new-session.md) — With the list filtered to
  Waiting or to one host, a newly launched or cloned session is missing from the sidebar and nothing says the filter
  hides it. If it did not open, only a four-second pill mentions it.

- [`host-filter-omits-its-containers.md`](host-filter-omits-its-containers.md) — Clicking a machine on the host rail
  leaves out the container sessions running on it and can say 'No sessions on' that machine, though the app calls them
  containers on that machine. No filter shows them.

- [`filter-stays-on-removed-host.md`](filter-stays-on-removed-host.md) — After the user removes the host the list is
  filtered to, the list stays empty and says 'No sessions on ? Host 7 (removed).', an internal number they have never
  seen, and all their other sessions stay hidden.

- [`status-filters-include-unreachable-hosts.md`](status-filters-include-unreachable-hosts.md) — Running promises
  'sessions whose agents are working' but also lists sessions on a machine that has been off for days, by their last
  known status. Waiting lists questions there that cannot be answered.

- [`unread-host-said-to-have-none.md`](unread-host-said-to-have-none.md) — Choosing a host whose sessions Farhelm has
  never read, because it needs Take over, sign-in or an update, says 'No sessions on devbox.' as a fact. After moving to
  a new Mac this looks as if the sessions were lost.

- [`status-filter-drops-row-under-pointer.md`](status-filter-drops-row-under-pointer.md) — Under a status filter, a
  session whose status changes vanishes at once, so rows jump under the pointer, a clicked Waiting session loses its own
  row, and an open menu or Delete question closes unanswered with no word why.

- [`no-filter-shows-ended-sessions.md`](no-filter-shows-ended-sessions.md) — The status filter offers All, Running,
  Waiting and Idle. After a host restart, or when cleaning up, the user has to pick interrupted and finished sessions
  out of the whole list one by one to restart or delete them.

- [`opened-session-row-stays-off-screen.md`](opened-session-row-stays-off-screen.md) — In a list longer than the window,
  a session opened from the quick switcher or just launched can have its row out of view. The list stays where it was,
  with no highlighted row to show where the open session is.

- [`new-order-opens-list-midway.md`](new-order-opens-list-midway.md) — After scrolling down and choosing another order,
  host or status, the list shows the middle of the new list, not its top, with no scrollbar or other sign that rows are
  above. The first visible row looks like the newest one.

- [`title-order-puts-ten-before-two.md`](title-order-puts-ten-before-two.md) — Title A-Z compares numbers character by
  character, so repo-10 comes before repo-2. Farhelm names unnamed checkouts with such numbers itself, so a user
  scanning for one looks in the wrong place.

- [`unmuted-running-session-stays-down.md`](unmuted-running-session-stays-down.md) — Unmuting a session whose agent is
  working does not bring it back up to the active sessions, although the order promises them first. It stays among idle
  and finished ones until its next task starts, perhaps hours later.

- [`finished-long-task-sorts-below-older.md`](finished-long-task-sorts-below-older.md) — The default order sorts
  finished sessions by when their work began, so the longer a task ran, the further down its fresh result lands. With
  many sessions it is out of view, below ages like 2h and 5h.

- [`main-area-blank-after-filtered-delete.md`](main-area-blank-after-filtered-delete.md) — Deleting the open session
  when a filter shows no other leaves the whole main area empty, with no text or button, though other sessions exist.
  Clearing the filter then opens a session the user did not pick.

- [`session-limit-notice-omits-remedy.md`](session-limit-notice-omits-remedy.md) — When a host has more than 500
  sessions, the notice says older ones aren't accessible in Farhelm and offers only Send feedback. It never says that
  deleting listed sessions brings the older ones back.

- [`switcher-matches-hidden-home-prefix.md`](switcher-matches-hidden-home-prefix.md) — The quick switcher searches the
  home folder part that its rows show as ~, so a word like home, or the user's account name, matches every session with
  nothing highlighted, and Enter opens one where a new name was meant.

- [`switcher-search-cannot-combine-words.md`](switcher-search-cannot-combine-words.md) — Typing 'login devbox' to pick
  one of two login sessions by its host finds nothing in the quick switcher, because the whole text must fit in the
  title, the host or the folder alone. The list says 'No sessions match'.

- [`empty-switcher-blames-the-search.md`](empty-switcher-blames-the-search.md) — On a new installation the template list
  says 'No templates match' and the quick switcher 'No sessions match' although nothing was typed. The template list
  does not say what a template is or where to create one.

- [`switcher-does-not-mark-open-session.md`](switcher-does-not-mark-open-session.md) — The quick switcher lists the open
  session like any other and often has it selected first, so opening the switcher and pressing Enter returns the user to
  where they already are, with no sign of it.

- [`switcher-cuts-folder-at-its-end.md`](switcher-cuts-folder-at-its-end.md) — Long folders in the quick switcher lose
  their last part, the project name that tells similar sessions apart, and hovering does not show the path. The sidebar
  cuts the same path at its start.

- [`switcher-pick-clears-both-filters.md`](switcher-pick-clears-both-filters.md) — Picking a session in the quick
  switcher that only the status filter hides also throws away the chosen host, even when the session is on that host.
  Nothing says the filters changed, and both have to be chosen again.

- [`hidden-character-copy-warning-vanishes.md`](hidden-character-copy-warning-vanishes.md) — Copying a command or folder
  that holds invisible characters or a line break shows a warning that vanishes after 1.5 seconds, before most people
  can read it.

- [`linux-toolbar-click-takes-terminal-keyboard.md`](linux-toolbar-click-takes-terminal-keyboard.md) — On Linux,
  clicking a text size button or a copy field moves the keyboard there: further typing never reaches the agent, and each
  space or Enter presses the button again.

- [`details-bar-omits-unknown-exit-code.md`](details-bar-omits-unknown-exit-code.md) — When an agent was killed, the
  open session's bottom bar says only "Exited", without the "(code unknown)" its row shows, beside an age that looks
  like the time it ended.

- [`narrow-window-clips-session-toolbar.md`](narrow-window-clips-session-toolbar.md) — At the smallest window size
  Farhelm allows, the right end of an open session's toolbar, Delete first, is cut off, and with a tunnel open the
  terminal tabs disappear at 900 pixels.

- [`retired-container-card-contradicts-itself.md`](retired-container-card-contradicts-itself.md) — Opening a container
  session from an early version says that containerized sessions are retired and to create a new container session. It
  doesn't say that its agent may still run or what Delete does.

- [`reboot-loses-shell-tabs-silently.md`](reboot-loses-shell-tabs-silently.md) — After a host reboots, an interrupted
  session's card says only that the agent ended. Its shell tabs, and the servers or watchers in them, are gone without a
  word.

- [`open-session-deleted-elsewhere-unannounced.md`](open-session-deleted-elsewhere-unannounced.md) — When an agent or
  the command line deletes the session the user has open, the window switches to a different session and never says that
  the first one was deleted or that the view changed.

- [`first-connection-says-not-responding.md`](first-connection-says-not-responding.md) — Opening Farhelm on a remote
  session says the host isn't responding while the first connection is still being made, so a healthy host looks broken.

- [`outdated-host-card-advises-manual-update.md`](outdated-host-card-advises-manual-update.md) — The card for a session
  on a host with an older Farhelm says to update a "binary" so two programs "speak the same protocol version". It never
  mentions Update or an update already running.

- [`session-card-names-absent-controls.md`](session-card-names-absent-controls.md) — For a duplicate, changed,
  disconnected or otherwise-managed host, the session's card tells the user to choose a control that is not on the card
  and gives no way to reach it.

- [`card-spinner-turns-while-nothing-runs.md`](card-spinner-turns-while-nothing-runs.md) — The card over an unavailable
  session shows a turning spinner for problems that only the user can fix, such as a needed sign-in or a removed host,
  so it looks as if waiting will help.

- [`unreachable-card-offers-no-retry.md`](unreachable-card-offers-no-retry.md) — A user who has just fixed the network
  can only wait at the session's card, for up to 45 seconds plus the connection time; the card has no Retry and doesn't
  say when the next try is.

- [`ended-session-card-guesses-cause.md`](ended-session-card-guesses-cause.md) — After a host reboots, a session that
  had finished or been stopped says its terminal "may have exited outside Farhelm, never started, or been lost", though
  Farhelm knows how it ended.

- [`menu-items-greyed-without-reason.md`](menu-items-greyed-without-reason.md) — While a session is held (a request in
  flight, an unanswered question, a sandbox changing state or one that failed to delete), Rename, Mark read, Pin, Mute
  and Move to group are greyed with their ordinary help. A muted session's bell still says Unmute and ignores the click.

- [`ended-session-menu-describes-running-agent.md`](ended-session-menu-describes-running-agent.md) — On a session that
  has already ended, the menu still offers a red Stop that "Ends the agent and its processes" and a Clone that "keeps
  this session running". The user picks Stop to be sure, sees "Stopping…" for a moment, and is told nothing.

- [`command-menu-names-env-variable.md`](command-menu-names-env-variable.md) — A session launched from a command such as
  `PORT=3000 npm run dev` is described as "PORT=3000" in its menu header, the quick switcher's help, Rename and the
  hover card. A quoted path with a space shows only a fragment.

- [`cancelled-rename-leaves-unlabelled-error.md`](cancelled-rename-leaves-unlabelled-error.md) — When a rename is
  refused and the user closes the dialog, the refusal stays in red on the session's row and across the top of the open
  session, without saying it was about a rename, until another action on that session starts.

- [`slow-rename-locks-whole-window.md`](slow-rename-locks-whole-window.md) — While a rename waits for a slow or silent
  host, the Rename dialog covers the window and Cancel, Close and Escape do nothing for up to 20 seconds, so no other
  session can be reached. The dialog does not say it is waiting for the host.

- [`rename-accepts-blank-title.md`](rename-accepts-blank-title.md) — Clearing the title in Rename, or saving only
  spaces, succeeds without a word. The row then has no name, and the Stop, Replace and Delete questions quote an empty
  pair of quotation marks.

- [`rename-shortcut-silently-refused.md`](rename-shortcut-silently-refused.md) — Pressing the Rename shortcut does
  nothing and says nothing while the open session has a slow request pending, an unanswered question, or a sandbox that
  is suspending or failed to delete.

- [`rename-paste-hides-line-break.md`](rename-paste-hides-line-break.md) — Pasting a title copied with its line ending
  leaves the Rename field looking empty, and saving is refused with "title must not contain control characters", which
  does not tell the user that an invisible line break is the cause.

- [`switcher-hides-unreachable-host.md`](switcher-hides-unreachable-host.md) — For a session on an unreachable,
  suspended or signed-out host, the quick switcher's hover states the last known status, such as "Running", as if it
  were current. The reason that the sidebar shows is missing.

- [`unreachable-host-rows-name-supervisor.md`](unreachable-host-rows-name-supervisor.md) — When a host is off or the
  network is down, its sessions say "Waiting for supervisor", an internal term that names the wrong culprit, while Hosts
  says "Unreachable, retrying" for the same host. A normal first connection reads the same.

- [`killed-agent-says-code-unknown.md`](killed-agent-says-code-unknown.md) — An agent killed for memory, crashed or
  ended by Stop's own signal is listed as "Exited (code unknown)", as if Farhelm had lost track, while its terminal says
  "Process ended by signal 9". Neither place explains the signal in words.

- [`timed-mute-end-hides-finished-work.md`](timed-mute-end-hides-finished-work.md) — When a mute "For 1 hour" or "Until
  tomorrow morning" runs out, everything the session did meanwhile is marked as already read, so nothing tells the user
  that the agent finished. The menu does not mention it.

- [`mark-unread-invisible-on-running-session.md`](mark-unread-invisible-on-running-session.md) — Choosing Mark unread on
  a running or waiting session, or clicking its dot, changes nothing on screen, so it looks broken. Mark read likewise
  offers to clear an unread indicator that is not shown.

- [`ended-while-away-gets-no-notice.md`](ended-while-away-gets-no-notice.md) — An agent that exits or crashes while the
  user is elsewhere gets no unread mark and no sound, and its row leaves the Running, Waiting and Idle filters and a
  collapsed group's mark. Its end is easier to miss than an ordinary finished turn.

- [`hover-card-omits-failure-reason.md`](hover-card-omits-failure-reason.md) — The session hover card says only "Error"
  for a failed session and "Running" for one whose host is unreachable or suspended. In compact view the reason is only
  in the hover of a tiny icon, which the keyboard cannot reach.

- [`yolo-shield-hover-hides-latch.md`](yolo-shield-hover-hides-latch.md) — After an agent is switched out of its
  no-checks mode, the amber shield stays until a restart by design, but its hover says only "YOLO observed on the
  agent's status line", so the switch back seems to have failed.

- [`unclassified-word-explains-nothing.md`](unclassified-word-explains-nothing.md) — "Unclassified" marks both an old
  session whose permission mode was never recorded and a muted session whose status is not known yet. Neither hover says
  what is unknown, and the first calls a Claude session a "Command".

- [`hover-card-launch-model-looks-current.md`](hover-card-launch-model-looks-current.md) — After the model, effort or
  mode is changed inside an agent, the session's hover card still states the launch choices ("Guarded · Model: …") with
  nothing marking them as launch settings, so the user can pick the wrong session.

- [`ended-session-age-is-last-output.md`](ended-session-age-is-last-output.md) — The time beside an ended session is its
  last activity, not when it ended. An agent that was idle for three days and crashed a minute ago reads "Exited (code
  1)" and "3d", so the user looks for the cause at the wrong time.

- [`opening-offline-session-clears-unread.md`](opening-offline-session-clears-unread.md) — Clicking a session whose host
  is offline shows only a card saying that the host isn't responding, yet its unread mark is cleared. When the host
  returns, output the user never saw is no longer marked as new.

- [`session-warnings-only-on-hidden-row.md`](session-warnings-only-on-hidden-row.md) — Warnings about a session (its
  conversation cannot be resumed, containers may still be running) show only as a bell on its sidebar row. If a
  collapsed group, a filter or scrolling hides the row, nothing else says so, even while that session is open.

- [`action-error-line-cannot-be-dismissed.md`](action-error-line-cannot-be-dismissed.md) — A failed or timed-out action
  leaves a red line on the session's row and across the open session. It has no close button and stays after the problem
  is over, including "the host did not answer" after a slow Restart that then succeeded.

- [`submenu-closes-on-diagonal-move.md`](submenu-closes-on-diagonal-move.md) — Moving the pointer diagonally from Mute
  or Move to group towards a lower entry of the open submenu crosses the next menu item, which closes the submenu at
  once. The user must go back and move straight sideways first.

- [`unnamed-sessions-share-folder-name.md`](unnamed-sessions-share-folder-name.md) — Sessions started without a name in
  the same folder all get the folder's name, so several agents in one project look alike in the list, and a Stop or
  Delete question that names "app" fits all of them.

- [`shell-startup-errors-mention-agent.md`](shell-startup-errors-mention-agent.md) — When a plain Bash or Zsh session
  fails or is stopped while starting, its row says "the agent was never started" or "stopped before the agent finished
  starting", although the user launched a shell and no agent.

- [`agent-stop-says-stopped-by-user.md`](agent-stop-says-stopped-by-user.md) — When an agent stops another session under
  a standing "without asking" permission, the session reads "stopped by user" and nothing in the app says that an agent
  did it. The user thinks they stopped it by mistake.

- [`unreadable-terminal-keeps-old-status.md`](unreadable-terminal-keeps-old-status.md) — When Farhelm can no longer read
  a session's terminal, the list keeps showing its last status, such as Running or Waiting, as if it were current, for
  good if the terminal stays unreadable. If the agent had already ended, Delete is refused every time.

- [`switch-save-hides-reason.md`](switch-save-hides-reason.md) — When a Settings switch, the color theme, the web link
  choice or the auto-suspend picker fails to save, the user reads only "Could not save ... Try again."; the reason
  Farhelm was given is dropped, so a lasting cause such as a full disk looks like a glitch.

- [`unread-switch-offers-no-retry.md`](unread-switch-offers-no-retry.md) — If the first read of an agent trust, hook
  setup or "Keep a checkout ready" switch fails, it stays disabled over "Could not load or save ..." with no Retry; only
  closing and reopening Settings reads it again, and nothing says so.

- [`settings-pages-claim-every-host.md`](settings-pages-claim-every-host.md) — The Appearance, Notifications, Terminal
  and Sessions pages, and the Settings subtitle, say "Every host on this helm" although they change this app's window,
  sounds and click handling, so a user may think a theme or a sound is pushed to their machines.

- [`settings-close-waits-silently.md`](settings-close-waits-silently.md) — Pressing Close or Escape in Settings while a
  save or test is out changes nothing on screen, for up to 20 seconds with a slow service or host; the next click or key
  then silently cancels the close, so Settings stays open.

- [`token-replacement-stalls-settings.md`](token-replacement-stalls-settings.md) — While a token replacement waits on a
  slow host (up to 20 s) or an ntfy Send test on its server (5 s), other Settings changes and most session actions wait
  unexplained; a theme pick does not apply and the next one is refused as "already saving".

- [`settings-hosts-page-misdirects.md`](settings-hosts-page-misdirects.md) — Settings has a page called Hosts with no
  hosts and no word about where they are; the recipe editor beside it says "Delete that host in Hosts first", so a user
  opens that page and finds nothing to delete.

- [`quit-drops-settings-edits.md`](quit-drops-settings-edits.md) — Quitting with Cmd+Q or the window's close button
  while Settings holds an unsaved recipe, post-clone script or alert form drops it without a word, although closing
  Settings itself asks "Save changes before closing?".

- [`trust-hint-answers-later-sessions-only.md`](trust-hint-answers-later-sessions-only.md) — The hint above an agent's
  folder-trust question offers to answer it, but turning the setting on only affects later sessions: the hint vanishes,
  the question still waits, and nothing says the user must answer this one.

- [`settings-fields-ignore-enter.md`](settings-fields-ignore-enter.md) — Pressing Enter after typing a checkout folder,
  pasting a token or key, or filling a custom agent's fields in Settings does nothing and says nothing, although Enter
  saves a host's name in Host settings and submits Add host.

- [`custom-command-refusal-misleads.md`](custom-command-refusal-misleads.md) — Registering a custom agent as "my-agent
  --fast", or by an absolute path with a space in it, is refused with "use a program name on PATH, an absolute path, or
  a path beginning with ~/"; nothing says that arguments and spaces are not allowed.

- [`custom-agent-page-lacks-docs-link.md`](custom-agent-page-lacks-docs-link.md) — The custom agent page asks users to
  implement a resume flag and a reporting command and to "check the custom agents docs for updates", but offers no link,
  so they must find the right page on the website themselves.

- [`custom-agent-edit-skips-old-sessions.md`](custom-agent-edit-skips-old-sessions.md) — After correcting a custom
  agent's command or turning on resumption in Settings, Restart on an existing session still uses the old command and
  options; nothing in the editor says that only Restart with picks up the change.

- [`custom-agent-delete-omits-templates.md`](custom-agent-delete-omits-templates.md) — The question before deleting a
  custom agent mentions only existing sessions; a saved template that uses the agent later answers "Not launched. The
  selected custom agent is no longer registered".

- [`search-result-opens-page-top.md`](search-result-opens-page-top.md) — Choosing "Grace period", "Priority" or "GitHub
  tokens" in Settings search opens its page at the top, with the setting further down and unmarked, while neighboring
  results jump to theirs; with a credential editor open, that editor covers the result.

- [`file-types-error-names-field.md`](file-types-error-names-field.md) — A mistake in "File types to open with
  Cmd-click", such as tar.gz or spaces instead of commas, is answered with "open_extensions entry ... must use letters,
  digits, +, - or _ and no inner dot": an unknown name, and no hint to use commas.

- [`file-types-default-not-restorable.md`](file-types-default-not-restorable.md) — After changing which file types open
  on Cmd-click, the user cannot get the original list back: Settings has no reset and does not show the default, and
  clearing the field turns opening off for every type.

- [`search-lists-undrawn-warnings.md`](search-lists-undrawn-warnings.md) — Searching Settings for "browser" or "scripts"
  offers "An agent-written page may run in your browser"; with the default file types that text is not on the page, so
  opening the result shows the Terminal page without it.

- [`settings-search-denies-other-controls.md`](settings-search-denies-other-controls.md) — Searching Settings for
  "font", "zoom" or "keyboard shortcuts" answers "No matches" and suggests other words, although Farhelm has these
  controls elsewhere, so the user concludes that they do not exist.

- [`added-form-rows-start-unfocused.md`](added-form-rows-start-unfocused.md) — After Add tunnel in Host settings or a
  recipe, or New recipe in Settings, typing goes nowhere because focus is not in the new form's first field, while New
  credential starts in its name.

- [`gone-sandbox-delete-advises-resume.md`](gone-sandbox-delete-advises-resume.md) — After a sandbox or container was
  deleted outside Farhelm, deleting its leftover session warns that files and unpushed changes will be destroyed and
  advises resuming it first, though the machine is already gone.

- [`stop-disabled-blames-billed-sandbox.md`](stop-disabled-blames-billed-sandbox.md) — When Farhelm cannot read its list
  of hosts, Stop is greyed out on every session with "Farhelm can't tell whether this session runs in a billed sandbox",
  even for people without sandboxes. The real cause and a useful next step are missing.

- [`dead-host-sessions-lack-visible-exit.md`](dead-host-sessions-lack-visible-exit.md) — Delete, Replace and Restart
  look usable on a session whose host is gone, ask their question and are then refused every time. Only removing the
  host clears the sessions, and its question says they "keep running".

- [`resume-help-says-already-starting.md`](resume-help-says-already-starting.md) — Pointing at Resume for a stopped
  container or sandbox shows "Starting the container again…", though nothing starts until the user presses it. A user
  can take it for progress and wait.

- [`whole-environment-delete-says-stopping-agent.md`](whole-environment-delete-says-stopping-agent.md) — After the user
  confirms deleting a session with its suspended sandbox or container, the row, the top bar and the terminal area say
  "Stopping agent…". No agent can be stopped there, and the whole machine is what is being destroyed.

- [`suspend-question-hides-why-it-asks.md`](suspend-question-hides-why-it-asks.md) — Suspend asks only when a session in
  the sandbox or container is working or its activity could not be checked, but the question says neither. The user
  cannot tell which session would be frozen mid-task.

- [`stop-refusal-advises-reloading-window.md`](stop-refusal-advises-reloading-window.md) — When a session has a terminal
  tab the window had not shown yet, Stop is refused with "Stop was requested from a display with no tabs… reload this
  window and try again". The app has no reload; pressing Stop again is what works.

- [`ended-session-delete-asks-delete-anyway.md`](ended-session-delete-asks-delete-anyway.md) — The question for deleting
  a session whose agent has ended reads only "Delete anyway:" and the title. It does not say that the session can no
  longer be restarted, or what happens to the user's files.

- [`unanswered-environment-delete-offers-no-step.md`](unanswered-environment-delete-offers-no-step.md) — If a sandbox's
  connection drops during a Delete and the user has clicked elsewhere, or used the marked bar, the session says "Farhelm
  cannot tell whether the session was deleted", speaks of "this environment's own Farhelm", and gives no next step.

- [`whole-environment-delete-hides-known-siblings.md`](whole-environment-delete-hides-known-siblings.md) — When the
  sandbox or container is suspended or unreachable, deleting one session destroys all of them. The question says "all
  sessions" but not how many or which, although the list shows them.

- [`suspend-control-omits-other-sessions.md`](suspend-control-omits-other-sessions.md) — Suspend on one session freezes
  the whole sandbox or container. Its menu line and help do not mention other sessions, and when those look idle there
  is no question, so the user finds another session frozen.

- [`container-stop-help-omits-what-stops.md`](container-stop-help-omits-what-stops.md) — Pointing at Stop on a session
  in its own container shows only that the container keeps running. It does not say that the agent ends and its terminal
  tabs close, which one click does without a question.

- [`environment-delete-names-absent-checkout.md`](environment-delete-names-absent-checkout.md) — For a session that
  works in the sandbox's or container's home folder, Delete asks "Delete this session and its checkout?". It has none.
  The user cannot tell whether the files they work on stay.

- [`refused-resume-looks-like-diagnostics.md`](refused-resume-looks-like-diagnostics.md) — When Resume on a suspended
  session's card is refused, the reason appears in small grey text like the diagnostics around it, without the red ink
  or the "Resume:" that other refusals have. It can look as if the press did nothing.

- [`suspended-card-promises-stopped-agent-continues.md`](suspended-card-promises-stopped-agent-continues.md) — After
  Stop and suspend, the session's card says "Its processes are preserved and continue when you resume it". The agent was
  stopped and does not continue. After Resume the user finds an ended session that needs Restart.

- [`question-hides-which-answer-enter-presses.md`](question-hides-which-answer-enter-presses.md) — After a click opens a
  question, no button is marked, yet Enter presses one. In some questions Enter confirms and in others it cancels, while
  the filled button looks like the default in both. A user can believe that a sandbox was suspended when it was not.

- [`cleanup-failures-speak-in-internals.md`](cleanup-failures-speak-in-internals.md) — When Farhelm cannot confirm that
  a session's processes are gone, Stop, Restart and tab close show text about cgroup scopes and process-tree sweeps. It
  does not say whether the agent ended or that trying again within a minute must fail.

- [`missing-checkout-deleted-without-word.md`](missing-checkout-deleted-without-word.md) — The Delete question promises
  that the checkout's folder moves to the trash. If the folder had been moved or renamed by hand, Delete succeeds
  without a word and the trash does not contain it.

- [`not-archived-notice-avoids-word-trash.md`](not-archived-notice-avoids-word-trash.md) — When a deleted session's
  checkout cannot go to the trash, the notice says it "was not archived", gives internal reasons, and does not say that
  Trash will not list it and that the user has to remove it. In a sandbox no trash was offered at all.

- [`delete-notice-omits-host-or-session.md`](delete-notice-omits-host-or-session.md) — After a Delete, the notice about
  a checkout left behind or a container still running names no host and no session, and the row is gone by then. The
  bell's version names the host but not the session.

- [`removed-checkout-root-said-to-stay.md`](removed-checkout-root-said-to-stay.md) — After the whole checkouts folder
  was removed or its disk unplugged, every Delete warns that the checkout "stays where it is" with the reason "No such
  file or directory".

- [`failed-stop-leaves-tabs-open-silently.md`](failed-stop-leaves-tabs-open-silently.md) — The user confirms "Stop the
  agent and close 2 terminal tabs?". If the agent's cleanup cannot be confirmed, Farhelm does not try the tabs, and the
  error speaks only of the agent.

- [`terminal-process-errors-look-like-host.md`](terminal-process-errors-look-like-host.md) — When a session's terminal
  process is stuck, Delete, a failed create and tab actions answer about a "terminal host" at a socket path, or a tab or
  session by raw id, and advise trying again, which cannot help.

- [`stop-refusal-calls-terminal-unavailable-host.md`](stop-refusal-calls-terminal-unavailable-host.md) — If Farhelm lost
  its hold on a terminal, Stop and Restart fail with "the terminal host is unavailable: ...". The text does not say that
  nothing was stopped, whether waiting helps, or what else would end the agent.

- [`shell-session-refusals-say-agent.md`](shell-session-refusals-say-agent.md) — The app asks "Stop the shell?" for a
  Bash or Zsh session, but refusals of Stop and Delete and Stop's notice answer about "this session's agent", which the
  session does not have.

- [`power-loss-makes-session-undeletable.md`](power-loss-makes-session-undeletable.md) — If the machine loses power
  within seconds of starting a session or opening a tab, a small record may be left empty. From then on Delete refuses
  that session on every try, also after reboots, and only removing a file by hand helps.

- [`stop-discards-full-screen-final-output.md`](stop-discards-full-screen-final-output.md) — The documentation says that
  a stopped agent's terminal keeps its final output to read and copy. An agent that uses the full-screen display and
  leaves it on exit takes that output with it, and nothing warns.

- [`restored-template-loses-its-shortcuts.md`](restored-template-loses-its-shortcuts.md) — Undo after deleting a
  template brings it back without its quick-launch mark and number key, and nothing tells the user the shortcuts are
  gone.

- [`new-template-told-to-click-bolt.md`](new-template-told-to-click-bolt.md) — An unsaved new template tells the user to
  click the bolt in the list to mark it for quick launch, but it has no row in the list until it is saved.

- [`open-template-changed-elsewhere-unsaid.md`](open-template-changed-elsewhere-unsaid.md) — When an agent or the
  command line changes the template open in the editor, nothing says the form is out of date and clicking its row does
  not reload it.

- [`old-template-opens-as-unsaved.md`](old-template-opens-as-unsaved.md) — Opening an older template that still stores
  the removed workspace-trust setting shows "Unsaved changes" at once, with nothing on screen that differs.

- [`added-template-field-not-focused.md`](added-template-field-not-focused.md) — After choosing a field in "+ Add
  field", the new box does not get the keyboard, so what the user types is lost or presses a nearby button.

- [`duplicate-cannot-keep-template-edits.md`](duplicate-cannot-keep-template-edits.md) — A user who edits a template and
  then presses Duplicate cannot keep the edits as a second template: Save overwrites the original and Discard drops the
  edits.

- [`template-saves-relative-folder.md`](template-saves-relative-folder.md) — The template editor saves a relative folder
  such as projects/app without a word, and every session started from the template is then refused.

- [`template-advice-names-missing-agent-tab.md`](template-advice-names-missing-agent-tab.md) — The template editor tells
  the user to choose an agent "on the Agent tab", but the editor has no tabs; the control is called "Switches launcher
  to".

- [`template-keeps-other-agents-model.md`](template-keeps-other-agents-model.md) — Changing a template's agent keeps the
  old agent's model with no warning; Save accepts it and later use of the template is refused.

- [`template-model-suggestions-missing-unexplained.md`](template-model-suggestions-missing-unexplained.md) — The
  template editor's Model field can show no suggestions, because the list failed to load or no agent is chosen, while
  its help says to pick from them.

- [`template-choice-switch-loses-values.md`](template-choice-switch-loses-values.md) — Clicking another "Runs on" or
  Approvals choice in the template editor and then clicking back silently loses the host, recipe or typed permission
  flags.

- [`template-host-list-omits-hosts-silently.md`](template-host-list-omits-hosts-silently.md) — A host that was never
  reached, or whose identity changed, is missing from the template editor's Host list with nothing saying why.

- [`template-refusal-stays-after-fix.md`](template-refusal-stays-after-fix.md) — After a refused save, the template
  editor keeps showing the reason even when the user has corrected it, until the next Save.

- [`open-quote-reported-as-missing-flags.md`](open-quote-reported-as-missing-flags.md) — With an unclosed quote in a
  template's custom permission flags, Save says the flags are missing although the user has typed them.

- [`add-field-menu-opens-empty.md`](add-field-menu-opens-empty.md) — In a template set to Don't switch that already has
  a host, destination and name, "+ Add field" opens an empty box with no explanation.

- [`base-name-help-promises-numbering.md`](base-name-help-promises-numbering.md) — Template help says a base name adds
  -2, -3 and so on when taken, but with an ordinary folder it never does, so sessions share one name.

- [`custom-agent-model-hint-contradicts-refusal.md`](custom-agent-model-hint-contradicts-refusal.md) — For a custom
  agent, the template editor's Model hint says to enter any model ID, then the field refuses ordinary ones such as
  gpt-5.1.

- [`template-saves-model-with-space.md`](template-saves-model-with-space.md) — A template saves a model ID typed with a
  space, such as "Opus 5" or one with a trailing space, and every launch from it is then refused.

- [`blank-resume-command-disables-restart.md`](blank-resume-command-disables-restart.md) — The template editor says to
  leave Resume command blank "to use the default", but there is none: blank turns Resume off, so those sessions cannot
  be restarted.

- [`command-template-shortcut-never-starts.md`](command-template-shortcut-never-starts.md) — A command template without
  Approvals is offered for quick launch and said to start a session, but every press opens New because the YOLO question
  is unanswered.

- [`template-resume-ignored-without-agent.md`](template-resume-ignored-without-agent.md) — A command template can hold a
  resume command without an agent type; it is saved, never used, and nothing says an agent type is needed.

- [`template-approvals-named-three-ways.md`](template-approvals-named-three-ways.md) — Templates call a setting
  "Approvals" that the launcher calls "Permissions" or "Runs in YOLO mode", so its messages do not lead to the right
  template field.

- [`template-delete-drops-unsaved-edits.md`](template-delete-drops-unsaved-edits.md) — Deleting a template with unsaved
  edits asks nothing and promises Undo, but Undo restores the last saved version and the edits are gone.

- [`template-click-beside-field-loses-caret.md`](template-click-beside-field-loses-caret.md) — In the Templates and
  Rename dialogs, clicking empty space takes the caret out of the field, and what the user types next goes nowhere.

- [`template-number-key-menu-cut-off.md`](template-number-key-menu-cut-off.md) — In a short window, the menu that gives
  a template a number shortcut runs off the bottom; it does not scroll, so its last numbers cannot be seen or clicked.

- [`folder-template-switches-to-agent-tab.md`](folder-template-switches-to-agent-tab.md) — Save as template also stores
  which launcher tab was open without listing it, so a folder-only template can hide a command and stop a sequence from
  launching.

- [`template-row-shows-bare-digit-key.md`](template-row-shows-bare-digit-key.md) — In New's side list, a template with
  the shortcut Cmd+1 (Ctrl+Shift+1 on Linux) shows a key cap reading only `1`; pressing 1 there types into the search
  box.

- [`template-model-step-hides-cleared-effort.md`](template-model-step-hides-cleared-effort.md) — Applying a template
  that sets both agent and model to a filled-in form can reset the effort or permission mode without the message that
  picking the same agent by hand shows.

- [`template-list-has-three-names.md`](template-list-has-three-names.md) — Keyboard shortcuts calls the Cmd+J list
  "Templates", which is also the template manager's name; the list is titled "Template launcher" and its Close help says
  "Close the quick switcher".

- [`unassigned-template-key-not-named.md`](unassigned-template-key-not-named.md) — Pressing a number key with no
  template opens Templates with a line that reads like a tip, and a sequence with an unassigned key is refused, neither
  saying which key had no template.

- [`digit-first-template-name-untypable.md`](digit-first-template-name-untypable.md) — Typing a template name such as
  `3d-viewer` in a sequence queues whatever template is on key 3; on French keyboards names starting with é, è, ç or à
  do the same, and the editor accepts such names without a word.

- [`template-editor-hides-launch-placement.md`](template-editor-hides-launch-placement.md) — A quick-launch template
  that sets no host or folder starts in the open session's project, and the editor says only that fields not shown are
  "left as is", so the agent can start in the wrong project.

- [`template-summary-hides-host-and-folder.md`](template-summary-hides-host-and-folder.md) — Template lists describe a
  template's host, folder and command only as "Host", "Destination" and "Command", so per-project templates look alike
  and the user cannot see where one will start.

- [`container-template-summary-shows-host-number.md`](container-template-summary-shows-host-number.md) — A template
  saved for a new container on the host "buildbox" is listed as "New web container on host 3", a number the user has
  never seen, so they cannot tell which machine it uses.

- [`quick-launch-naming-dialog-unexplained.md`](quick-launch-naming-dialog-unexplained.md) — After a quick launch a
  dialog headed only "Rename session" takes the keyboard, so a user who starts typing the first message names the
  session with it and the agent receives nothing.

- [`naming-dialog-swallows-next-template.md`](naming-dialog-swallows-next-template.md) — After a quick launch the naming
  dialog swallows the next template shortcut silently, and a template sequence typed there renames the first session to
  the keys instead of starting a second.

- [`template-refusals-garbled-and-unnamed.md`](template-refusals-garbled-and-unnamed.md) — When a template cannot be
  applied, the message is often broken English with internal words ("its folder a new environment starts in its home
  directory") and names no host, recipe or remedy.

- [`sequence-mistakes-unmarked-and-uncorrectable.md`](sequence-mistakes-unmarked-and-uncorrectable.md) — In a template
  sequence a mistyped name looks like a valid template, Backspace never removes a queued entry, and Enter then throws
  the whole sequence away.

- [`accented-names-untypable-in-sequence.md`](accented-names-untypable-in-sequence.md) — In a template sequence, text
  composed with an accent key or an input method is dropped, or ends the sequence and sends the rest to the agent, so
  names such as `análisis` cannot be typed.

- [`folder-template-refused-beside-sandbox.md`](folder-template-refused-beside-sandbox.md) — With a sandbox or container
  session open, New starts out set to a new one like it, so any template with a folder is refused because of a choice
  the user never made.

- [`incomplete-template-banner-misleads.md`](incomplete-template-banner-misleads.md) — When a template opens New to be
  completed, the banner never says which setting is missing and goes away after six seconds; for a template that sets
  only a model it asks for settings although none is missing.

- [`sequence-key-dead-in-farhelm-prompt.md`](sequence-key-dead-in-farhelm-prompt.md) — In an Antigravity (Farhelm)
  session the template sequence shortcut does nothing from the prompt box, so a template name and Enter typed after it
  are sent to the agent as a message.

- [`docs-promise-merged-choices-on-conflict.md`](docs-promise-merged-choices-on-conflict.md) — The docs say a combined
  launch that hits a conflict opens the launcher with the merged choices filled in; when the templates themselves
  conflict it opens with none of them.

- [`template-list-advertises-ignored-keys.md`](template-list-advertises-ignored-keys.md) — The Cmd+J template list shows
  each template's shortcut and says "quick launch ⌘P" and "number keys ⌘1 … ⌘0", but pressing them while the list is
  open does nothing.

- [`stacked-template-drops-choice-unsaid.md`](stacked-template-drops-choice-unsaid.md) — When a later template in a
  sequence is incompatible with an earlier one's effort, model or permissions, the session starts without them and
  nothing says so; New shows a message for the same change.

- [`cut-without-selection-starts-sequence.md`](cut-without-selection-starts-sequence.md) — On a Mac, Cut (Cmd+X or the
  Edit menu) with nothing selected in a launcher field starts a template sequence, so the prompt text typed next goes
  into an amber bar and is lost.

- [`container-template-drops-project-folder.md`](container-template-drops-project-folder.md) — A project-folder template
  followed by a container template launches in the container's empty home with nothing said about the dropped folder;
  the other order is refused.

- [`scrolled-terminal-hides-new-output.md`](scrolled-terminal-hides-new-output.md) — While a terminal is scrolled back,
  nothing says that it shows old output or that more has arrived, and no key or button jumps to the end, so a working
  agent can look frozen.

- [`lost-output-hole-unmarked.md`](lost-output-hole-unmarked.md) — After Farhelm loses part of a terminal's output, the
  lines around the hole join without a mark. The only notice is above the oldest line, up to 12,000 lines away, and
  reads as if only older output were gone.

- [`cursor-invisible-on-light-background.md`](cursor-invisible-on-light-background.md) — The terminal cursor is always
  white, so in a program that paints a light background a bar, underline or unfocused cursor cannot be seen, and the
  user cannot tell where typing will land.

- [`stall-notice-blames-terminal.md`](stall-notice-blames-terminal.md) — When Farhelm's own view falls too far behind,
  the red line says `Detached: terminal stopped consuming output (stalled)`. It reads as a hung agent and never says
  that the session is still running.

- [`loading-history-joined-without-gap.md`](loading-history-joined-without-gap.md) — After a resize on a slow
  connection, or a first load that was cut off, scrolling up shows output from hours ago joined to the current screen.
  The lines between are missing, and nothing says they are loading.

- [`shell-tab-waits-after-host-recovers.md`](shell-tab-waits-after-host-recovers.md) — If a shell tab is opened while
  Farhelm on the host is still taking its terminal back, it stops with a message that Farhelm keeps trying, but stays
  dead until the user presses Reconnect.

- [`terminal-history-has-no-search.md`](terminal-history-has-no-search.md) — A terminal keeps at least 10,000 lines, but
  there is no way to search them. The usual Find shortcut does nothing, so finding an earlier error means scrolling and
  reading.

- [`signal-exit-line-unexplained.md`](signal-exit-line-unexplained.md) — After Stop, or when the system kills an agent
  for memory, the terminal says only `Process ended by signal 15` or `9`. It never says that the user stopped it or what
  the number means.

- [`ended-terminal-swallows-typing.md`](ended-terminal-swallows-typing.md) — In a terminal whose agent has exited, the
  cursor still looks focused, but keys and pastes vanish without a word, and nothing in the terminal says that Restart
  continues the session.

- [`prompt-icons-cut-off.md`](prompt-icons-cut-off.md) — Folder, home, clock and git icons in shell prompts and file
  listings lose up to two fifths of their width in Farhelm, because its font draws them wider than one cell and the
  terminal clips them.

- [`reconnect-press-shows-no-progress.md`](reconnect-press-shows-no-progress.md) — Pressing Reconnect on a detached
  terminal removes the red notice at once. The old screen then looks connected, but everything typed is dropped until
  the reattach finishes, and nothing says it is still connecting.

- [`reconnecting-screen-cannot-be-read.md`](reconnecting-screen-cannot-be-read.md) — When a host is unreachable, the app
  still holds the session's screen and scrollback, but it darkens them almost to black and blocks scrolling, selecting
  and copying, so the agent's last answer cannot be reread or saved.

- [`thin-bars-vanish-small-text.md`](thin-bars-vanish-small-text.md) — On a non-Retina monitor with terminal text at 12
  points or smaller, one-eighth-wide block characters are not drawn in some columns, so thin borders and meters show
  gaps.

- [`bright-black-text-low-contrast.md`](bright-black-text-low-contrast.md) — Text that programs print in ANSI bright
  black, such as shell suggestions and comments, is gray on dark gray at about 2.4 to 1 in every terminal, and no
  setting changes the colors or raises the contrast.

- [`steady-block-cursor-blinks.md`](steady-block-cursor-blinks.md) — A user whose editor or shell asks for a steady
  block cursor still sees it blink in Farhelm, and no setting stops it apart from reduced motion.

- [`undelivered-input-never-reported.md`](undelivered-input-never-reported.md) — A paste over 8 MiB, or typing and
  pastes cut short when a terminal's process loses its connection, are dropped. Farhelm words the loss, but the window
  shows only a brief reconnect card and then a normal terminal.

- [`combined-emoji-split-in-terminal.md`](combined-emoji-split-in-terminal.md) — In a terminal, a thumbs-up with a skin
  tone, a woman technologist or a flag shows as its separate parts. Joined and skin-tone emoji take four or more
  columns, so programs that count two draw the rest of the row out of line.

- [`linux-terminal-lacks-copy-key.md`](linux-terminal-lacks-copy-key.md) — On Linux, Ctrl+Shift+C over selected terminal
  text does nothing, so text whose automatic copy was since replaced cannot be copied again by key, though the same key
  copies in a directly integrated agent (`actions.rs:1382`).

- [`mac-held-capital-does-not-repeat.md`](mac-held-capital-does-not-repeat.md) — On a Mac, holding j in vim repeats, but
  a held Shift+J or any held Russian letter goes to the macOS accent feature and likely types once
  (`farhelm-input-mapping/src/keys.rs:489`, `gpui/src/platform.rs:2753`).

- [`shift-held-enter-ignored-in-shell.md`](shift-held-enter-ignored-in-shell.md) — In a shell tab, pressing Enter before
  letting go of Shift leaves the command unrun in bash with no message, and likely ends insert mode in vim
  (`grid_input.rs:318`; `R-869QJ`, `R-3X53C`).

- [`image-beside-text-pasted-instead.md`](image-beside-text-pasted-instead.md) — When the clipboard holds both text and
  a picture of it, as copied spreadsheet cells often do, a paste into a terminal uploads the picture and types its path;
  no command pastes the text.

- [`double-click-to-copy-opens-link.md`](double-click-to-copy-opens-link.md) — Double- or triple-clicking a printed
  address or file path to select and copy it also opens it in the browser or saves the file to Downloads, because the
  first click already counts.

- [`drag-notice-lingers-and-misstates.md`](drag-notice-lingers-and-misstates.md) — In vim, tmux and other programs that
  use the mouse, every drag, even one that moves a split, raises a copy notice that covers text for 30 seconds, ignores
  typing, can't be turned off, and may be false.

- [`bracketed-file-paths-never-link.md`](bracketed-file-paths-never-link.md) — Printed paths containing brackets or
  parentheses, such as app/[id]/page.tsx in web projects or report(1).pdf, are split at them, so the file never becomes
  a link and nothing says why.

- [`path-touching-text-never-links.md`](path-touching-text-never-links.md) — A printed path that touches an option name,
  a table border or a diff's a/ or b/ prefix is looked up with that text included, so it silently never becomes a link.

- [`path-with-line-range-never-links.md`](path-with-line-range-never-links.md) — Agents' file references with a line
  range (src/main.rs:12-20) or a GitHub-style suffix (#L12) never become links, although src/main.rs:12 does, and
  nothing says why.

- [`shell-cd-links-wrong-file.md`](shell-cd-links-wrong-file.md) — In a shell tab after cd, relative file names are
  looked up in the session's starting folder, so hovering does nothing or a click downloads a different file with the
  same name.

- [`terminal-link-address-cannot-be-copied.md`](terminal-link-address-cannot-be-copied.md) — When a terminal hyperlink
  shows a word such as docs or #123, its real address appears only in a hover that can't be selected, so the user must
  open the link to copy it.

- [`shift-click-range-select-fails.md`](shift-click-range-select-fails.md) — Clicking at the start of a long stretch and
  Shift-clicking at its end selects nothing in a terminal, and Shift-clicking above a selection replaces it with only
  the added part.

- [`selection-stays-over-redrawn-text.md`](selection-stays-over-redrawn-text.md) — A terminal selection marks screen
  places, so when a full-screen program redraws them the highlight sits on other text, and pressing Cmd+C replaces the
  correct copy with it.

- [`double-click-word-takes-punctuation.md`](double-click-word-takes-punctuation.md) — Double-clicking a name in a
  terminal also copies a full stop, colon, semicolon or table border that follows it, so a pasted branch or file name
  fails.

- [`file-scheme-hyperlinks-are-dead.md`](file-scheme-hyperlinks-are-dead.md) — File names that a tool marks as file://
  hyperlinks, as ls --hyperlink does, can't be hovered or downloaded and nothing says why, although the same name
  printed plainly can.

- [`selection-invisible-on-light-background.md`](selection-invisible-on-light-background.md) — Selecting text on a white
  or reversed background, such as a pager's status line, shows no highlight, so the user can't see what they selected
  and copied.

- [`web-link-open-failure-is-silent.md`](web-link-open-failure-is-silent.md) — If the desktop has no working browser
  association, clicking a web link in a terminal does nothing and says nothing, although it is underlined and shows a
  hand.

- [`terminal-lacks-middle-and-right-click.md`](terminal-lacks-middle-and-right-click.md) — In a terminal, right-click
  offers no Copy or Paste menu, and on Linux middle-click pastes nothing and a selection doesn't fill the buffer other
  apps middle-click from.

- [`wheel-crawls-in-pagers.md`](wheel-crawls-in-pagers.md) — In full-screen programs without mouse support, such as
  less, man and git log, each wheel event moves one line however far it scrolled, so getting through a long page takes
  far too many turns.

- [`new-terminal-wait-unexplained.md`](new-terminal-wait-unexplained.md) — New terminal turns grey while anything on the
  session is pending, its help still says it opens a tab, and a tab that takes up to 20 seconds to open shows no
  progress.

- [`late-new-terminal-result-not-shown.md`](late-new-terminal-result-not-shown.md) — When a terminal tab takes over 20
  seconds to open, the red "still being carried out" line stays after the tab appears unshown, and a late failure goes
  only to a log.

- [`failed-tab-close-names-internal-id.md`](failed-tab-close-names-internal-id.md) — When a terminal tab cannot be
  closed, by its button or by Stop, the message names it by an internal ID instead of Terminal 2, gives no next step,
  and stays with no way to dismiss it.

- [`tab-past-limit-opens-unviewable.md`](tab-past-limit-opens-unviewable.md) — The 33rd shell tab of a session opens but
  cannot be viewed, the notice's advice to close one tab can be untrue, and the tab shortcuts do nothing from there.

- [`failed-new-terminal-message-unclear.md`](failed-new-terminal-message-unclear.md) — A failed New terminal quotes the
  session's internal ID, repeats itself, speaks of an "agent terminal host" and often gives no next step.

- [`slow-failing-shell-tab-vanishes.md`](slow-failing-shell-tab-vanishes.md) — If the user's shell startup files fail
  later than 250 ms after a tab opens, the tab appears and vanishes with no message, on every try.

- [`unreadable-tab-close-advises-session-delete.md`](unreadable-tab-close-advises-session-delete.md) — Closing a shell
  tab that Farhelm has briefly lost contact with says only that deleting the session ends it, though Farhelm is
  reconnecting and closing again soon would work.

- [`shell-tab-band-misdescribes-lost-terminal.md`](shell-tab-band-misdescribes-lost-terminal.md) — The red band on a
  shell tab Farhelm cannot reach calls its helper process a "host", the word for a machine, and names restarting the
  supervisor as the remedy even where that changes nothing.

- [`tunnel-list-cannot-open-or-copy.md`](tunnel-list-cannot-open-or-copy.md) — The list of a session's open tunnels
  offers only Close, so a user who closed the browser tab must find the printed link again or type the address by hand.

- [`tunnel-carries-one-port-unsaid.md`](tunnel-carries-one-port-unsaid.md) — A remote web app opened through a tunnel
  appears, but calls to its API on another localhost port, or to its original address, reach the user's own Mac and fail
  with no explanation.

- [`tunnel-drops-localhost-site-name.md`](tunnel-drops-localhost-site-name.md) — Opening a named localhost link such as
  shop.localhost:3000 through a tunnel uses plain 127.0.0.1, so a server that picks the site by name serves the wrong
  page, unexplained.

- [`tunnel-list-starts-on-close-all.md`](tunnel-list-starts-on-close-all.md) — Clicking the tunnel button just to look
  moves the keyboard from the terminal to Close all, and the next Enter or Space closes all the session's tunnels
  without asking.

- [`repeated-tunnel-click-leaves-false-error.md`](repeated-tunnel-click-leaves-false-error.md) — Cmd-clicking a remote
  localhost link again while the first click is still opening shows a red 'Another tunnel action is already in progress'
  that stays after the page opens.

- [`failed-tunnel-open-names-no-link.md`](failed-tunnel-open-names-no-link.md) — When a remote localhost link cannot be
  opened through a tunnel, the red message gives only a reason such as 'the helm is shutting down' and names neither the
  link nor what failed.

- [`tunnel-retry-seconds-never-count-down.md`](tunnel-retry-seconds-never-count-down.md) — Hosts says 'Tunnels failed
  (retrying in 30s)' and the number stays the same until the next failure, so a user who fixed the cause cannot tell
  when Farhelm tries again.

- [`host-settings-hides-tunnel-failure.md`](host-settings-hides-tunnel-failure.md) — The page where tunnels are edited
  says only to check Hosts for their status, and its header shows a green Connected while the same host is amber with
  failed tunnels everywhere else.

- [`local-links-switch-bypasses-tunnel.md`](local-links-switch-bypasses-tunnel.md) — Once local-network links from a
  remote host open without asking, an agent's localhost link opens the user's own Mac, the tunnel offer that would have
  worked is gone, and nothing says so.

- [`tunnel-save-error-names-no-row.md`](tunnel-save-error-names-no-row.md) — With several tunnels, one empty or mistyped
  port makes Save answer only 'Tunnel ports must be from 1 to 65535', with no row or field named or marked, even when
  the box is just empty.

- [`tunnel-limit-greys-add-button.md`](tunnel-limit-greys-add-button.md) — In a host's settings the Add tunnel button is
  disabled after 32 tunnels, and neither the page nor the button's help says that there is a limit.

- [`tunnel-row-boxes-lose-their-labels.md`](tunnel-row-boxes-lose-their-labels.md) — A tunnel row's three boxes are
  named only by grey hints that vanish once filled, and 'Host' in Host settings means a machine on the user's side, so
  '8080 → localhost : 3000' is easily misread.

- [`low-tunnel-port-never-works.md`](low-tunnel-port-never-works.md) — Farhelm accepts port 80 or 443 as a tunnel's port
  on a host, where an ordinary account normally may not open it, then retries forever with only 'Permission denied' as
  the reason.

- [`one-taken-port-stops-all-tunnels.md`](one-taken-port-stops-all-tunnels.md) — If one of a host's or recipe's tunnel
  ports is already taken there, none of its tunnels work, including ones agents were using, and the message does not say
  that the others are down.

- [`tunnels-blocked-by-own-old-connection.md`](tunnels-blocked-by-own-old-connection.md) — When the user's network
  changes, a host reconnects but its outbound tunnels can stay down for another minute or two, blamed on a port that
  Farhelm's own old connection still holds.
