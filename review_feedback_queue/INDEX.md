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

- [`trailing-closed-run-discards-later-in-flight-prompts.md`](trailing-closed-run-discards-later-in-flight-prompts.md) —
  When a direct agent ends with prompts unanswered, `DirectAgentView::drop_unsendable` names the first and counts the
  others, but keeps the text of none of them (`direct_agent/view.rs:3092`).

- [`trailing-bind-run-clears-retracting-on-replacement.md`](trailing-bind-run-clears-retracting-on-replacement.md) —
  `DirectAgentView::bind_run` unconditionally clears `self.retracting = None` on replacement runs, silently losing a
  prompt if the host retracted it before Restart (so Restart emits no dropped-prompt warning).

- [`trailing-multiple-before-clear-in-flight-dropped.md`](trailing-multiple-before-clear-in-flight-dropped.md) —
  Multiple prompts in flight before `/clear` drop `before_clear[1..]` from `UNCERTAIN_ID` and `self.cleared`, and
  `direct_agent/tests.rs:9441` enshrines that omission.

- [`restart-unwritten-prompt-unnamed.md`](restart-unwritten-prompt-unnamed.md) — `Core::carried_run`
  (`direct_agent/runtime.rs:2321`) reports only queued prompts, not ones released but not yet written, so Restart shows
  such a prompt as sent although the agent never got it, and gives no warning.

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
  Restart/Replace deletes every marked session that can't resume and starts an empty one in its place. Unless one of
  them has an open terminal tab, nothing asks or says which ones, though a single session's Replace asks first.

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

- [`trailing-reopened-runtime-lost-prompt-unwarned.md`](trailing-reopened-runtime-lost-prompt-unwarned.md) — A runtime
  reopened after a failed Delete or Restart never compares the closed run's queue with the checkpoint it adopts
  (`direct_agent/runtime.rs:4110`), so a prompt the host had not saved vanishes without the warning `R-650Q4` requires.

- [`trailing-cutoff-prompt-note-claims-not-received.md`](trailing-cutoff-prompt-note-claims-not-received.md) — After a
  reconnect whose snapshot omits earlier rows, a prompt the agent may have run returns to the editor as "not received"
  (`direct_agent/view.rs:596`, `:2997`), inviting a second run; `R-A70GF` and `R-6A50T` disagree about it.

- [`trailing-retracting-missing-before-clear.md`](trailing-retracting-missing-before-clear.md) — `Retracting` lacks
  `before_clear` tracking in `run_slash`, so this viewer's own `/clear` after Escape retraction followed by reconnect
  can put a pre-`/clear` prompt back into the empty editor with `UNSENT_TEXT`.

- [`trailing-rehydrate-failed-discards-recovery-warnings.md`](trailing-rehydrate-failed-discards-recovery-warnings.md) —
  `Rehydrate::Failed` in `Core::apply` restores `set_aside` over `transcript` without re-emitting
  `repeat_recovery_warnings`, wiping lost-input warnings added during a mid-`session/load` reconnect (`R-650Q4`).

- [`trailing-restart-fallback-stale-queued-warnings.md`](trailing-restart-fallback-stale-queued-warnings.md) —
  `restart_direct_agent`'s `.unwrap_or(decided)` fallback when `/clear` finishes during settle drops close-time
  `old.carried_run().queued` warnings and reuses stale decision-time warnings (`R-ATSYP`/`R-ACCKR`).

- [`cjk-punctuation-joins-printed-links.md`](cjk-punctuation-joins-printed-links.md) — `URLS` and `SENTENCE_END`
  (`farhelm-grid-model/src/links.rs`, `paths.rs`) don't know typographic quotes or the ellipsis character, so one
  directly after an address or path breaks the link.

- [`one-line-code-fence-hides-reply-text.md`](one-line-code-fence-hides-reply-text.md) — `ReplyBlocks::read`
  (`direct_agent/transcript.rs`) doesn't know code blocks fenced with tildes, so it shows the tilde lines and reads the
  code between them as Markdown (`R-Z6HX9`).

- [`exact-command-name-loses-to-longer-one.md`](exact-command-name-loses-to-longer-one.md) — `default_highlight`
  (`direct_agent/slash.rs:426`) prefers an exact name only for choices, so typing `/review` in full and Enter runs
  `/review-pr` if the agent lists that first.

- [`delete-notice-band-drops-left-behind-paths.md`](delete-notice-band-drops-left-behind-paths.md) — An unread 'checkout
  was not archived' notice is lost when the window's connection to the helm resets, and is kept nowhere else
  (`session_list/delete_notice.rs`; `R-74JV4` allows it today; borderline `high`/`other`).

- [`launch-lost-host-answer-says-not-launched.md`](launch-lost-host-answer-says-not-launched.md) — Restart with says
  'Restart error.' or that the session didn't start (`launcher/launch.rs`) when the host link drops after the restart
  was sent, though the host may have restarted the agent (`R-Q8HQG`, `R-9972H`).

- [`cut-diff-shows-untouched-lines-changed.md`](cut-diff-shows-untouched-lines-changed.md) — `fit_body`
  (`direct_agent/transcript.rs`) drops a tool call's parts past the 64th without saying so, and gives every diff the
  same share, so in a call with many files a long diff is cut although the others leave room.

- [`echoed-prompt-lost-at-supervisor-stop.md`](echoed-prompt-lost-at-supervisor-stop.md) — `DirectAgentHandle::input`
  (`direct_agent/runtime.rs:3218`) shows a prompt as sent or queued before any checkpoint holds it, so one sent just
  before the supervisor stops vanishes unnamed (`R-4TAK1` may accept it).

- [`late-whole-environment-delete-failure-only-logged.md`](late-whole-environment-delete-failure-only-logged.md) — a
  whole sandbox or container Delete that fails after the 20-second bound, before the environment is sealed, goes only to
  `log_late_failure` (`sessions.rs:4059`), though the reply says the hosts list will show the result (accepted today by
  R-AJ1SR, R-3575J, R-19PR4 and R-HH78C; borderline `high`/`other`).

- [`setup-rerun-downgrades-silent-host.md`](setup-rerun-downgrades-silent-host.md) — rerunning a failed setup on a host
  whose supervisor doesn't answer plans an Add (`provisioning/service.rs:1360`) with no version, database or owner
  check, so it can install an older Farhelm or miss another owner (R-QPEP8).

- [`approval-hides-right-to-left-prompt.md`](approval-hides-right-to-left-prompt.md) — On a directly integrated agent's
  surface, a sentence that mixes Hebrew or Arabic with file names shows its parts in the wrong order within a row
  (`host_text.rs`, R-67S0N).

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

- [`agent-stop-card-omits-running-work.md`](agent-stop-card-omits-running-work.md) — An agent's Stop card names the
  session but not whether its agent is working or how many terminal tabs are open. The user can allow it believing the
  session is idle and end a task, a build or a server they didn't know was running.

- [`running-turn-shows-no-stop-control.md`](running-turn-shows-no-stop-control.md) — While an Antigravity (Farhelm)
  agent works there is no button to stop the turn and normally no hint that Escape does it, and the only visible Stop
  ends the whole session.

- [`bare-slash-enter-runs-clear.md`](bare-slash-enter-runs-clear.md) — In a directly integrated agent's prompt, typing
  `/` or `/c` and pressing Enter runs `/clear` on an idle agent: the conversation is replaced, with no question and no
  way back on screen.

- [`clear-leaves-no-way-back.md`](clear-leaves-no-way-back.md) — /clear replaces a chat with an empty pane, without
  saying that a new conversation began or giving the old one's ID, which Restart with… would need to reopen it, so a
  slip or a change of mind looks like lost work.

- [`interrupting-chat-agent-shows-no-response.md`](interrupting-chat-agent-shows-no-response.md) — Escape or Ctrl+C
  pressed while disconnected is dropped without a word, and after a stop that the agent is slow to honor, new prompts
  wait without a reason.

- [`unreachable-host-blocks-reading-chat.md`](unreachable-host-blocks-reading-chat.md) — When the host becomes
  unreachable, a chat already on screen can no longer be scrolled, selected or copied, and the half-written prompt
  disappears from view with no word that it is kept.

- [`failed-restart-advises-abandoning-conversation.md`](failed-restart-advises-abandoning-conversation.md) — When a chat
  agent can't resume its conversation because of a passing failure or a mistyped ID, the error names only Replace, which
  starts over, and never says that pressing Restart again can still continue the old conversation.

- [`resumed-conversation-opens-blank.md`](resumed-conversation-opens-blank.md) — After a host reboot, or when a session
  is started on an existing conversation ID, the agent continues the old conversation but the chat is completely blank
  and says nothing, so it looks lost.

- [`restart-other-conversation-keeps-old-transcript.md`](restart-other-conversation-keeps-old-transcript.md) — Restart
  with another conversation's ID keeps the old conversation on screen and adds 'Restarted: the conversation continues
  below', though the agent is now in the other one, which is not shown.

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

- [`copied-code-loses-tabs.md`](copied-code-loses-tabs.md) — Copying a Makefile rule, tab-separated data or a patch from
  an agent's reply gives spaces where the agent wrote tabs, so the pasted text fails and nothing says it was changed.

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

- [`multi-line-command-cut-without-sign.md`](multi-line-command-cut-without-sign.md) — A command of several lines shows
  only its first line when folded and in the line that records its approval, with no sign that there was more.

- [`replace-after-failed-clone-skips-cloning.md`](replace-after-failed-clone-skips-cloning.md) — When a managed
  checkout's clone fails or is stopped, the app says Replace starts the session over, but Replace starts the agent in
  the empty or partial folder without cloning (`sessions.rs:5190`); Clone, which works, is never named.

- [`absolute-checkout-folder-breaks-other-hosts.md`](absolute-checkout-folder-breaks-other-hosts.md) — A default
  checkout folder such as `/Users/me/src` is used on every host and in every new sandbox, where launches fail late with
  'could not create the checkout folder on this host: Permission denied' (`core.rs:10512`), naming no folder or setting.

- [`confirmed-delete-all-fails-unseen.md`](confirmed-delete-all-fails-unseen.md) — Trash closes as soon as Delete all is
  confirmed, and if a host then refuses or does not answer, only the Trash button's hover help says so
  (`trash/listing.rs:622`), so the user believes the space was freed.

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

- [`old-gh-marks-hosts-undelivered.md`](old-gh-marks-hosts-undelivered.md) — Every sandbox or container from an Ubuntu
  22.04 or Debian 12 recipe with a GitHub token stays marked 'Credentials not delivered', though the token arrived and
  works; nothing clears it.

- [`ssh-key-users-asked-for-password.md`](ssh-key-users-asked-for-password.md) — Managed checkouts always clone over
  HTTPS, so people who use GitHub with SSH keys get a password prompt or a failed clone for private repositories, with
  no reason or remedy named.

- [`right-option-typing-loses-character.md`](right-option-typing-loses-character.md) — On a Mac, characters typed with
  Right Option (@, [ or accented letters on many keyboards) are swallowed in an agent prompt because the default
  dictation key takes the first key of each press.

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

- [`tailscale-switch-breaks-plain-ssh-host.md`](tailscale-switch-breaks-plain-ssh-host.md) — Ticking "Tailscale host"
  for a tailnet machine that runs ordinary SSH always fails with "Tailscale does not advertise SSH host keys for that
  node" and no way out; turning it on for a working host disconnects it.

- [`phone-approved-logins-expire-and-repeat.md`](phone-approved-logins-expire-and-repeat.md) — If a login needs a tap on
  a phone or in a password manager without an SSH question, Farhelm gives up after 20 seconds (15 in setup) and starts a
  new login about every minute, so prompts keep coming even while the user is away.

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

- [`uninstall-check-invisible-outside-hosts.md`](uninstall-check-invisible-outside-hosts.md) — After Uninstall or Re-run
  is chosen from a host's sidebar icon, nothing shows for up to 20 seconds, and any click or key meanwhile silently
  drops the question.

- [`failed-update-points-to-missing-log.md`](failed-update-points-to-missing-log.md) — When the installer refuses or
  fails inside an app update, the hover says only 'the installer exited with exit status: 1 (see the app log for
  details)'. The installer's own reason and remedy are discarded, and the installed app keeps no log.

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

- [`one-failed-update-stops-all-updates.md`](one-failed-update-stops-all-updates.md) — If an automatic update fails
  after it starts, say on a nearly full disk, Farhelm stops updating for good. Later checks and Check for updates refuse
  until the user runs the installer in a terminal, although trying again would repair it.

- [`local-service-fault-hides-remote-hosts.md`](local-service-fault-hides-remote-hosts.md) — If the background service
  on the user's own computer can't connect at startup, Farhelm shows an alert and quits. The user can't reach agents on
  healthy remote hosts either, although the window could show that one machine as unavailable.

- [`shell-startup-failure-locks-user-out.md`](shell-startup-failure-locks-user-out.md) — If the user's shell startup
  files hang, exit early or need a terminal, Farhelm refuses to open. All sessions, remote ones included, are out of
  reach until the files are fixed. There is no way to open it anyway.

- [`environment-launch-blocks-all-launches.md`](environment-launch-blocks-all-launches.md) — Until a new container or
  sandbox is ready, which can take many minutes for a first image build, no other session can be started on any host, no
  host can be added, updated or removed, and the launch cannot be cancelled.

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

- [`restart-with-ignores-edited-start-command.md`](restart-with-ignores-edited-start-command.md) — On a Command session,
  editing Agent command in Restart with is marked Changed and restarts the agent, but only the Resume command runs, so
  the edit has no effect and nothing says so (`launcher/view.rs:2370`).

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

- [`mac-escape-after-marking-reaches-agent.md`](mac-escape-after-marking-reaches-agent.md) — On a Mac, a user who marks
  sessions with Cmd+click or Shift+drag and presses Escape to clear them sends Escape to the open session's terminal.
  The marks stay, and the agent there may stop its current turn.

- [`drag-handle-press-steals-typing.md`](drag-handle-press-steals-typing.md) — Clicking the left edge of a session row,
  or dropping a dragged row nowhere, opens nothing and leaves the keyboard on an invisible drag handle, so what the user
  types next goes nowhere until they click the terminal.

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

- [`trailing-closed-run-cutoff-retraction-maybe-sent.md`](trailing-closed-run-cutoff-retraction-maybe-sent.md) —
  `DirectAgentView::settle_stale` names a take-back it can't settle by ID (earlier rows trimmed, or a prompt saved
  without an ID) in the open-run note even on a closed run, rather than as dropped, and `drop_unsendable` overwrites
  that note when another prompt was cut off. With an earlier note up, the prompt is only counted and its text never
  shown.

- [`trailing-status-line-hints-highlighted-row-when-none.md`](trailing-status-line-hints-highlighted-row-when-none.md) —
  `status_line_element` displays `"Enter runs the highlighted row · Tab completes it · Esc closes the menu"` whenever
  the slash menu is open, even when no row is highlighted (empty menu, withdrawn pick, or `#5641` omitting the sole
  advertised setting).

- [`trailing-enter-sends-fragment-when-default-withdrawn.md`](trailing-enter-sends-fragment-when-default-withdrawn.md) —
  When an agent withdraws the highlighted slash command just before Enter and nothing else matches
  (`direct_agent/view.rs:4871`), the unfinished text and attached files are sent as a prompt (`R-51AQN` is unclear,
  `R-5NHH8` may accept it).

- [`trailing-linux-remote-loopback-link-unwarned.md`](trailing-linux-remote-loopback-link-unwarned.md) — In the Linux
  app, the approval card for a remote agent's localhost link says that the link points to the user's own machine, and
  Allow opens whatever runs there.

- [`uninstall-leaves-grok-and-antigravity-hooks.md`](uninstall-leaves-grok-and-antigravity-hooks.md) — The consent text
  for Farhelm's Grok and Antigravity hooks (`farhelm-gui/src/hook_setup.rs`, `consent()`) says that they quietly do
  nothing outside Farhelm, which stops being true once Farhelm is uninstalled.

- [`two-long-paths-joined-as-one.md`](two-long-paths-joined-as-one.md) — `path_links`
  (`farhelm-grid-model/src/paths.rs`) counts several absolute paths that each take two lines as a chain of cuts, so none
  of them links (`R-1TGWM`).

- [`enter-on-closing-choice-menu-sends-command.md`](enter-on-closing-choice-menu-sends-command.md) — When the agent
  offers a Tab-completed command again, the deferred menu close (`direct_agent/view.rs:9486`) lets Enter over the
  still-shown model choice send that command (`R-51AQN`; `R-XRNS6` may accept it).

- [`enter-follows-unshown-menu-visibility.md`](enter-follows-unshown-menu-visibility.md) — `slash_shown_open`
  (`direct_agent/view.rs:4879`) uses the last drawn frame, so in a window below the minimum size Enter can run `/clear`
  with no menu shown, or send the fragment with the menu shown.

- [`overtaken-prompt-shows-turn-complete.md`](overtaken-prompt-shows-turn-complete.md) — A prompt sent during a turn
  ends that turn as finished (`send_prompt`), so the work done for the first prompt is headed `Worked for 12s` although
  the agent hasn't answered it.

- [`second-launch-press-contradicts-answered-launch.md`](second-launch-press-contradicts-answered-launch.md) — No
  drawing code reads the launch armed for a checkout preview (`launcher/view/checkout.rs`), so after "Start guarded
  session instead" the form looks as if nothing had been pressed for up to 20 seconds.

- [`history-search-says-no-match-while-unread.md`](history-search-says-no-match-while-unread.md) — The recent setups
  beside the form show no Recent group and no reason when the host is offline or its history was not read (recent_rows,
  launcher/view/recents.rs; R-CHJ9S, R-0GZCQ).

- [`hidden-row-yolo-question-disables-header.md`](hidden-row-yolo-question-disables-header.md) — While a session has an
  open question about replacing it, its greyed buttons say to wait for an action, though only an answer frees them, and
  the question can be scrolled out of view (what is left of a finding fixed otherwise).

- [`trash-delete-warning-never-clears.md`](trash-delete-warning-never-clears.md) — A trash delete that got no answer
  says "Rechecking Trash" also when nothing is read (`trash/dialog.rs`, `notice_block`) and names no folder, and the
  notifications panel shows an earlier failure in red under a resolved entry (`rail_notices.rs`, `Actions::of`).

- [`trash-reading-shown-as-failed-check.md`](trash-reading-shown-as-failed-check.md) — Trash opened before a host's
  first answer says "0 checkouts · 0 B measured" in its header (`trash/dialog.rs`, `render`) and not that hosts are
  still being checked, so it reads as empty.

- [`wheel-dead-on-disconnected-terminal.md`](wheel-dead-on-disconnected-terminal.md) — `AttachedTerminal::press`
  (`terminal/attached.rs`) gives a drag to a program that can't hear it when the program had mouse reporting on and the
  terminal is not live, so the kept text can't be selected, and the notice's advice can't work.

- [`pointer-motion-counts-as-typing.md`](pointer-motion-counts-as-typing.md) — Scrolling an agent that takes the wheel,
  or clicking in it, while a dictated prompt uploads goes through `send_user` (`terminal/attached.rs`), so the prompt is
  pasted without Enter.

- [`double-click-opens-link-twice.md`](double-click-opens-link-twice.md) — `pressed` (`direct_agent/links.rs`) takes no
  click count, so a double-click on a web address in a transcript opens it twice, and one on a file can save it twice.

- [`reconnect-card-hides-host-refusal-reason.md`](reconnect-card-hides-host-refusal-reason.md) — The reconnect card's
  words (`farhelm-gui/src/terminal/chrome.rs`) promise an automatic reconnect even when the host's refusal is lasting,
  and name no way out. A detach that ends a live attachment, such as one that warns of lost input, still shows no
  reason.

- [`cut-short-copy-blames-helm.md`](cut-short-copy-blames-helm.md) — When a remote host drops while a file's contents
  are being copied, `read_capped` (`farhelm-helm-client/src/transfers.rs`) reports a lost connection to the helm, which
  is fine, instead of the host (`R-0GZCQ`).

- [`closed-run-carry-test-never-closes.md`](closed-run-carry-test-never-closes.md) — Test gap:
  `a_restart_carries_the_prompts_still_held` (`direct_agent/runtime/tests.rs:3559`) never closes the run, and no test
  covers an event after the close or a clear that changes conversation during a Restart.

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

- [`failed-preparation-skips-cache-cleanup.md`](failed-preparation-skips-cache-cleanup.md) — `clean_up_and_prepare`
  (`service/spare_builder.rs:443`) returns `prepare`'s error before the helper that consolidates the repository cache,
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

- [`host-suspend-dropped-when-session-starts.md`](host-suspend-dropped-when-session-starts.md) — `ask` and `send`
  (`hosts/lifecycle.rs:176`, `:257`) drop a Suspend without a message when a launch takes the host during the activity
  check, so the sandbox keeps billing (R-ETMN8, R-97RYH, R-0GZCQ).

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

- [`model-search-says-no-match-after-failed-list.md`](model-search-says-no-match-after-failed-list.md) — `empty_message`
  (`launcher/search.rs:970`) answers a model search with "No model matches" also when the model list could not be loaded
  (R-PZ31S).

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

- [`unopened-session-yolo-question-unseen.md`](unopened-session-yolo-question-unseen.md) — `replace_yolo::shown`
  (`session_list/replace_yolo.rs:148`) draws the YOLO question of a session that isn't open only on its row, so while
  the row is hidden the question shows nowhere (R-1QBY8; needs a small decision).

- [`launcher-permission-help-cut-before-warning.md`](launcher-permission-help-cut-before-warning.md) — The launcher's
  `?` beside Permissions uses the short help form (`launcher/view/choices.rs:649`), cut at eight lines, so the closing
  warning can be missing (R-5TBDD, R-X68AF).

- [`reset-choices-rule-omits-restart-with.md`](reset-choices-rule-omits-restart-with.md) — R-QGM1Z
  (`CONTRACT/launch-agent-options.md:104`) says that Reset choices returns to remembered values, but in Restart with it
  restores the session's own settings (`launcher/draft.rs:1001`), as its help says.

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

- [`answered-approval-sends-focus-to-terminal.md`](answered-approval-sends-focus-to-terminal.md) — A keyboard user who
  answers one of several waiting requests is moved into the session's terminal and not to the next card, so they lose
  their place, and another Enter goes to the agent there.

- [`build-snapshot-button-loses-focus.md`](build-snapshot-button-loses-focus.md) — When a keyboard user starts Build
  snapshot in Settings, the button disappears and focus jumps to the nearest control, probably another recipe's Build
  button, where a second Enter starts another billed build.

- [`tensorlake-settings-warning-silent.md`](tensorlake-settings-warning-silent.md) — On the Tensorlake page of Settings
  a screen reader gets only "Tensorlake support is experimental", not that the user is responsible for sandboxes that
  keep running and billing, nor the page's help.

- [`notify-says-user-notified-without-alert.md`](notify-says-user-notified-without-alert.md) — An agent that reports
  itself blocked is told "Notified the user." even when no phone alert goes out, which is the default, so it waits for a
  user who is away and was never alerted.

- [`rename-refuses-title-cut-in-table.md`](rename-refuses-title-cut-in-table.md) — The session table cuts titles at 48
  characters, so a rename that copies one is refused, after the user approved it, with "has changed title", and listing
  again shows the same cut title.

- [`lost-reply-says-check-the-session.md`](lost-reply-says-check-the-session.md) — When the answer to a create, clone,
  spawn, template or host change is lost, the advice is to check "the session's current state", but no such session
  exists or is known, so a retry can make a second session.

- [`agent-template-list-hides-recipe-templates.md`](agent-template-list-hides-recipe-templates.md) —
  `farhelm agent templates` leaves out templates that start a sandbox or container without saying so, although agents
  may launch them, so an agent asked to use one tells the user it does not exist.

- [`keyed-retry-reports-old-session-created.md`](keyed-retry-reports-old-session-created.md) — When an agent repeats a
  create with a key it used before, the user approves it and the command prints "created …", but the reply is the old
  session, which may have failed or ended long ago.

- [`agent-model-names-not-listed.md`](agent-model-names-not-listed.md) — No agent command lists model names, and
  `--model sol` or a misspelled model is passed on literally without a remark, although the app turns the short name
  into the right model.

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

- [`set-root-home-path-shell-expanded.md`](set-root-home-path-shell-expanded.md) — Typing
  `checkout-config set-root ~/work` as the help suggests stores this computer's own home path for all hosts, because the
  shell replaces `~`, so checkouts on other hosts fail or land in the wrong folder.

- [`empty-first-message-reported-as-started.md`](empty-first-message-reported-as-started.md) — A create or spawn whose
  prompt file or piped input is empty is accepted without a remark, so the caller reports that work has started in a
  session that never got its instructions.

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

- [`agent-edit-keeps-old-resume-command.md`](agent-edit-keeps-old-resume-command.md) — An agent's edit of a template's
  command leaves its resume command unchanged without a warning, so new sessions run the new command and Restart later
  goes back to the old program or model.

- [`agent-clone-of-suspended-sandbox-refused.md`](agent-clone-of-suspended-sandbox-refused.md) — An agent's clone of a
  suspended sandbox session is refused until the sandbox is resumed, which no agent command does, while Clone in the app
  works on the same session.

- [`agent-stop-leaves-sandbox-billing-unmentioned.md`](agent-stop-leaves-sandbox-billing-unmentioned.md) — An agent's
  stop of a sandbox session ends the program but leaves the sandbox billing, by default for about 30 minutes and without
  limit if the idle timer is off, and neither card nor reply says so.

- [`mistyped-template-advice-refused-in-environment.md`](mistyped-template-advice-refused-in-environment.md) — An agent
  in a sandbox or container that mistypes a template name is told that `farhelm agent templates` lists them, but that
  command is always refused there.

- [`environment-build-blocks-agents-other-changes.md`](environment-build-blocks-agents-other-changes.md) — While a
  sandbox or container an agent asked for is being built, up to 30 minutes, every other change by that agent is refused,
  so "start three sandboxes" runs one by one, each needing its own approval.

- [`four-environment-builds-silence-host-agents.md`](four-environment-builds-silence-host-agents.md) — While four
  sandboxes or containers requested by agents on one host are being built, every other agent there is refused all
  Farhelm commands, even reporting itself blocked, for up to 30 minutes, and told only to retry.

- [`custom-agent-hook-fails-outside-farhelm.md`](custom-agent-hook-fails-outside-farhelm.md) — The guide's sample
  reporting hook for custom agents claims to exit silently outside Farhelm, but where `farhelm` is not on PATH, as on
  every host Farhelm sets up, it fails with "farhelm: not found".

- [`setup-question-takes-search-typing.md`](setup-question-takes-search-typing.md) — After choosing Grok or Antigravity
  from the launcher's search with Enter, the setup question can take the keyboard, so the next word is lost and Enter
  cancels the question unread.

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

- [`claude-disabled-hooks-warning-misleads.md`](claude-disabled-hooks-warning-misleads.md) — For users whose Claude
  settings disable hooks, Farhelm warns in every Claude session and suggests a custom command or feedback, never the
  setting that stops Restart from working.

- [`goose-session-id-forgets-conversation.md`](goose-session-id-forgets-conversation.md) — Entering a session ID in a
  Goose session's Restart with makes Farhelm forget the current conversation, and a mistyped or outside ID leaves
  Restart unavailable without any warning.

- [`unsupported-omp-start-promises-restart.md`](unsupported-omp-start-promises-restart.md) — When OMP is started in a
  way Farhelm cannot follow, such as an npm script, Restart keeps promising to become available and nothing names the
  start command as the reason.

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

- [`changed-login-shell-not-picked-up.md`](changed-login-shell-not-picked-up.md) — After `chsh` on a Linux host with
  systemd 255 or later, new sessions and tabs keep using the old login shell, likely until the host restarts, because
  Farhelm trusts its service's own `SHELL` (`supervisor/src/launch.rs:615`) over the account's setting.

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

- [`window-past-edge-loses-size.md`](window-past-edge-loses-size.md) — If the Mac window hangs even slightly over a
  screen edge when Farhelm quits, the next launch drops its size as well as its place and opens a centered 1100 by 760
  window.

- [`open-dialog-freezes-window-bar.md`](open-dialog-freezes-window-bar.md) — With any dialog open the window cannot be
  dragged by its top, so a user cannot uncover what they need for the dialog; where Farhelm draws its own title bar on
  Linux, Minimize and Close are dead too.

- [`welcome-denies-remote-macs.md`](welcome-denies-remote-macs.md) — Welcome says agents run on your Mac and on any
  Linux box you can SSH to, so a new user with a second Mac concludes it is not supported, although it is.

- [`sidebar-drag-dead-when-rail-expanded.md`](sidebar-drag-dead-when-rail-expanded.md) — With host names showing in a
  window under about 880 pixels, dragging the sidebar's edge moves nothing for a long stretch, yet the width is saved
  and the session list is a different size later.

- [`reconnect-discards-typed-text.md`](reconnect-discards-typed-text.md) — When the app's internal connection breaks and
  recovers, the open dialog closes and a half-typed prompt, template or feedback message is gone; the notice speaks only
  of actions that may not have gone through.

- [`shown-hover-help-goes-stale.md`](shown-hover-help-goes-stale.md) — Hover help keeps the words it opened with: a user
  waiting over Start still reads "Loading recipes…" after the button is ready, and a status dot's help goes on naming
  the old status.

- [`reconnected-banner-reads-as-disconnected.md`](reconnected-banner-reads-as-disconnected.md) — Once the window has
  reconnected by itself, a banner that stays until dismissed says "Lost connection to the helm", so the user thinks it
  is still disconnected.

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

- [`approval-count-always-says-one.md`](approval-count-always-says-one.md) — The approval card's counter always reads '1
  of 3 waiting', even after the user opens the second or third request. It looks like a position that never moves, as if
  the press had not worked.

- [`add-host-shows-blank-alias.md`](add-host-shows-blank-alias.md) — When an agent asks to add a host without an alias,
  the Add host dialog lists 'Alias to add' with nothing under it, which reads as something that failed to load. It
  doesn't say what the host will be called.

- [`restart-card-omits-busy-state.md`](restart-card-omits-busy-state.md) — A Restart card says only 'If busy: Cancel' or
  'If busy: Stop it first'. It doesn't say the session is working now, so Allow may do nothing or cut off work in
  progress, and 'Cancel' can be read as cancelling that work.

- [`template-card-yolo-unwarned.md`](template-card-yolo-unwarned.md) — When an agent sets a launch template's
  permissions to YOLO, the card shows a small grey 'YOLO' like any other value. On a launch card the same choice is
  amber with a shield, so the lasting change gets less warning.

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

- [`launch-prompt-hidden-while-agent-starts.md`](launch-prompt-hidden-while-agent-starts.md) — While an Antigravity
  (Farhelm) session starts, the prompt typed in the launcher is shown nowhere although later prompts are listed as
  queued, so the user may type the task again and both copies are sent.

- [`loaded-conversation-loses-approvals-and-files.md`](loaded-conversation-loses-approvals-and-files.md) — When Restart
  has the agent replay its conversation, the chat loses the user's approvals and refusals, form answers, times and
  attached files without saying so, and a replayed attachment reads 'unhandled user_message_chunk content'.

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

- [`lost-chat-agent-called-missing-terminal.md`](lost-chat-agent-called-missing-terminal.md) — If the process holding a
  chat agent dies, the conversation disappears behind a card about 'this session's terminal', which this session never
  had, and nothing says that the text on screen a moment ago can't come back.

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

- [`queue-refusals-advise-pointless-waiting.md`](queue-refusals-advise-pointless-waiting.md) — When queued prompts hit a
  limit behind a permission request, Farhelm says to try again once the turn finishes, but nothing will finish until the
  user answers the request.

- [`size-refusal-outlives-its-cause.md`](size-refusal-outlives-its-cause.md) — The warning that a prompt is too long, or
  that too many are queued, stays up after the draft is shortened or cleared or the queue empties, so the prompt still
  looks impossible to send.

- [`up-copies-queued-prompt-instead.md`](up-copies-queued-prompt-instead.md) — Up shows a copy of a prompt that is still
  queued; correcting it and pressing Enter leaves the wrong one waiting ahead, so the agent gets both.

- [`ctrl-c-leaves-files-stops-turn.md`](ctrl-c-leaves-files-stops-turn.md) — Ctrl+C clears a draft's text but leaves its
  attached files; pressing it again to clear those stops the agent's running turn instead.

- [`escape-dead-with-file-and-queue.md`](escape-dead-with-file-and-queue.md) — With a file attached and a prompt queued,
  Escape neither takes the prompt back nor stops the turn, and nothing says why.

- [`undo-lost-after-ctrl-c.md`](undo-lost-after-ctrl-c.md) — In the prompt editor, Undo does nothing after Ctrl+C clears
  a draft, and stepping through old prompts with Up and Down erases the draft's undo history.

- [`attachment-limit-message-goes-stale.md`](attachment-limit-message-goes-stale.md) — Adding a file to a full prompt
  says "only 0 of 32 attachment slots left", with no advice, and still says so after the user removes attachments to
  make room.

- [`attached-files-hidden-without-cue.md`](attached-files-hidden-without-cue.md) — The list of attached files shows
  three rows, or one while a permission request waits, and hides the rest with no scrollbar or count, so files look lost
  or go out unnoticed.

- [`removed-recording-leaves-its-instruction.md`](removed-recording-leaves-its-instruction.md) — Taking a voice
  recording off a draft leaves Farhelm's own "listen to the recording" instruction in the text, and Enter sends it to
  the agent with no recording.

- [`capitalized-model-command-sent-as-prompt.md`](capitalized-model-command-sent-as-prompt.md) — The slash menu lists
  `/model` for `/Model`, but adding a value closes the menu and Enter sends the text to the agent as a prompt instead of
  changing the model.

- [`slash-command-gives-no-progress-sign.md`](slash-command-gives-no-progress-sign.md) — After `/clear` or `/model`, the
  command vanishes and the old conversation and model stay on screen until the agent answers; if the connection drops
  first, nothing says the command was lost.

- [`recalled-slash-prompt-shows-emoji-codes.md`](recalled-slash-prompt-shows-emoji-codes.md) — Up on an old prompt that
  starts with a slash shows joined emoji and the joining marks of some scripts as codes such as `<U+200D>`, and Enter
  sends the codes to the agent.

- [`menu-lists-settings-agent-lacks.md`](menu-lists-settings-agent-lacks.md) — The slash menu always lists `/model` and
  `/effort`; for an agent or model without that setting, picking one only then says that it doesn't exist.

- [`closed-slash-menu-never-returns.md`](closed-slash-menu-never-returns.md) — After a click elsewhere or a session
  switch closes the slash menu, Enter on `/model ` does nothing, `/mod` goes out as a prompt, or a message says to
  "Choose again" with no list to choose from.

- [`agent-commands-past-sixty-four-missing.md`](agent-commands-past-sixty-four-missing.md) — If an agent offers more
  than 64 commands, the rest never appear in the slash menu and nothing says so, so a user takes a custom command for
  not installed.

- [`queued-prompts-released-all-at-once.md`](queued-prompts-released-all-at-once.md) — When a permission request is
  answered, all prompts queued behind it go to Antigravity in one step, each marking the one before as finished, instead
  of being worked through in order.

- [`number-answer-refuses-usual-spellings.md`](number-answer-refuses-usual-spellings.md) — In an agent's number
  question, `.5`, `5.`, `+2.5` or `1,000` is refused with only `Enter a number`, so the user is not told what is wrong
  with the number they entered.

- [`form-double-click-skips-question.md`](form-double-click-skips-question.md) — Double-clicking Next or Skip in an
  agent's multi-question form moves on two questions, so the one in between goes by unanswered, and a double-clicked
  Skip also erases an answer it already had.

- [`repeated-approve-key-types-in-prompt.md`](repeated-approve-key-types-in-prompt.md) — A user approving several
  requests in a row with `y` who presses it a moment too early types a `y` into the prompt editor; the answer keys then
  stop working, and Enter sends the stray letter to the agent.

- [`click-on-permission-text-takes-keys.md`](click-on-permission-text-takes-keys.md) — After a click on the text of an
  agent's permission request, the arrows and Enter no longer choose an answer and typing goes nowhere, while the request
  still says `↑↓ then Enter`.

- [`form-answers-lost-when-dropped.md`](form-answers-lost-when-dropped.md) — What a user typed into an agent's question
  form is gone for good when the agent takes the question back or its turn ends, and one click on `Cancel question` or
  `Decline`, two buttons that don't say how they differ, discards it too.

- [`form-dropped-file-joins-prompt.md`](form-dropped-file-joins-prompt.md) — A file dropped on the session while the
  user answers an agent's question uploads as if it belonged to the answer, but is attached out of sight to the next
  prompt, and pasting a screenshot into the answer does nothing.

- [`form-drops-typing-while-reconnecting.md`](form-drops-typing-while-reconnecting.md) — If the connection to a host
  drops while the user types an answer into an agent's question form, the words typed until it returns are lost without
  a word, while the prompt editor would have kept them.

- [`right-option-digit-answers-nothing.md`](right-option-digit-answers-nothing.md) — On a Mac, a permission request
  tells a user with a draft to press Option and a digit, but with the right Option key, the default dictation key, that
  starts and cancels a recording and answers nothing.

- [`form-skip-erases-given-answer.md`](form-skip-erases-given-answer.md) — In an agent's multi-question form, pressing
  Skip on a question that already has an answer erases that answer, typed text included, although the user may mean only
  to move past it.

- [`withdrawn-permission-stays-answerable.md`](withdrawn-permission-stays-answerable.md) — If an agent takes back a
  permission request, Farhelm goes on showing it and holding new prompts behind it, and records the user's Allow as
  given although the agent no longer acts on it.

- [`question-after-turn-cancelled-unseen.md`](question-after-turn-cancelled-unseen.md) — A question from an agent's
  background work that comes after its turn has ended is cancelled without being shown, and the notice says only
  `outside a turn`, although a permission request at the same moment would be shown.

- [`shortened-paths-copy-with-ellipsis.md`](shortened-paths-copy-with-ellipsis.md) — File paths over 38 characters in a
  reply are cut in the middle even in a wide window, and copying the line or table pastes the path with `…` in it, which
  works nowhere.

- [`ctrl-c-ignores-highlighted-transcript.md`](ctrl-c-ignores-highlighted-transcript.md) — On Linux, pressing Ctrl+C
  while lines of an agent's conversation are highlighted clears the draft or, with an empty editor, stops the agent's
  turn, instead of copying the lines.

- [`slipped-click-copies-whole-paragraph.md`](slipped-click-copies-whole-paragraph.md) — A click on an agent's
  conversation that slips more than 4 pixels copies the whole line under it over what was on the clipboard, says
  nothing, and does not open the row that was clicked.

- [`growing-reply-drops-selection-silently.md`](growing-reply-drops-selection-silently.md) — If the user drags down to a
  line the agent is still writing, the highlight vanishes when the line grows and the release copies nothing, so the
  next paste is whatever was copied before.

- [`new-lines-button-undercounts-output.md`](new-lines-button-undercounts-output.md) — A reader who scrolled up in an
  agent's conversation is told `1 new line` when a whole paragraph has arrived, and gets no button at all while a
  paragraph already begun keeps growing.

- [`copy-table-drops-link-addresses.md`](copy-table-drops-link-addresses.md) — Copy table promises to copy every row,
  but a table of named links arrives as names only, with no address and no word that anything was left out.

- [`refused-request-gets-green-check.md`](refused-request-gets-green-check.md) — A permission request the user rejected,
  or that was taken away unanswered, stays in the conversation with the same green check mark as one they allowed.

- [`refused-action-row-hides-refusal.md`](refused-action-row-hides-refusal.md) — After the user refuses an edit or
  command, its row reads `failed`, or, if the agent reports it completed, `+3 -1` like an edit that was made.

- [`repeated-call-start-stays-running.md`](repeated-call-start-stays-running.md) — If the agent announces a running step
  a second time, the opened work shows it twice and the first row says `running` forever, also after the step and the
  turn have ended.

- [`plan-steps-shown-nowhere.md`](plan-steps-shown-nowhere.md) — While an agent works through a plan the user sees only
  a count such as `plan 3/7`; the steps reach the app but are shown nowhere, and an old plan's count can return in later
  turns.

- [`stopped-command-counts-as-failed.md`](stopped-command-counts-as-failed.md) — When the user stops a turn, the command
  that was running is shown as a red `failed` row and an amber `1 failed`, as if the command itself had gone wrong.

- [`recorded-notice-splits-streaming-reply.md`](recorded-notice-splits-streaming-reply.md) — When a system line that
  Farhelm keeps, such as a failed setting change, arrives while the agent is writing, it cuts the reply in two, and
  inside a code block the rest is drawn as prose and the prose as code.

- [`folded-work-drops-exit-unknown.md`](folded-work-drops-exit-unknown.md) — A turn whose commands exited with errors
  can read as a clean `Worked for 48s`, because the caution `exit unknown` is only on the rows inside the folded work.

- [`waiting-counted-as-worked-time.md`](waiting-counted-as-worked-time.md) — A turn that waited hours for the user's
  approval can read `Worked for 8h 00m`, although the agent did almost nothing.

- [`unapproved-action-shows-running.md`](unapproved-action-shows-running.md) — An edit or command that still waits for
  the user's approval can already be listed in the opened work as `running` with its clock counting, and its final time
  then includes the wait.

- [`lost-output-marks-running-command-cancelled.md`](lost-output-marks-running-command-cancelled.md) — After Farhelm
  misses some of the agent's output, a command that is still running is shown as `cancelled`, and following the advice
  beside it, to cancel a stuck turn, would really end the command.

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

- [`refused-checkout-save-erases-typed-text.md`](refused-checkout-save-erases-typed-text.md) — When Farhelm refuses a
  checkout folder or post-clone command, the field goes back to the saved value (`checkout_field.rs:534`), so a small
  typo means typing it all again and a long script is gone, with no undo.

- [`host-post-clone-override-is-invisible.md`](host-post-clone-override-is-invisible.md) — Settings says some hosts may
  keep a post-clone command 'set via the CLI' (`checkout_field.rs:60`), but no screen, listing or doc says which hosts
  do or names the command, so one host silently keeps running an old one.

- [`unreadable-host-blocks-trash-delete-all.md`](unreadable-host-blocks-trash-delete-all.md) — If one connected host's
  trash read fails, Delete all stays grey for every host with its usual help (`trash/dialog.rs:705`), the failed host
  offers no Retry, and nothing says that reopening Trash reads it again.

- [`trash-cannot-restore-a-checkout.md`](trash-cannot-restore-a-checkout.md) — After deleting the wrong session, a user
  finds only Delete in Trash and a sentence about copying files on the host (`trash/dialog.rs:609`); a checkout cannot
  be put back or opened from there.

- [`unchecked-trash-entry-has-no-action.md`](unchecked-trash-entry-has-no-action.md) — An entry Trash cannot verify, for
  example after its folder was moved, has no button (`trash/dialog.rs:909`); only Delete all on that host clears it,
  which also deletes every good checkout there.

- [`trash-lists-sleeping-sandboxes-as-unreachable.md`](trash-lists-sleeping-sandboxes-as-unreachable.md) — Trash shows a
  card for each suspended sandbox or container saying it 'isn't reachable' (`trash/dialog.rs:779`), and says the same of
  hosts that only need a sign-in or update, so the user hunts for trash or faults that are not there.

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

- [`export-omits-machine-specific-setup.md`](export-omits-machine-specific-setup.md) — Export & import never says that
  SSH keys, `~/.ssh/config` and the programs custom agents run stay behind, or that an absolute checkout folder arrives
  unchanged, so imported hosts, agents and checkouts fail on the new machine with no hint why.

- [`import-question-hides-lost-hosts.md`](import-question-hides-lost-hosts.md) — Importing over existing remote hosts
  drops them and their sessions from the list. The question names no host and speaks only of local sessions, so the user
  can't tell whether remote agents will be killed. They keep running.

- [`import-renames-this-computer.md`](import-renames-this-computer.md) — An import gives this computer the exported
  machine's name, icon and color, or erases the name it had, while the page and question say its host identity stays as
  it is.

- [`import-result-says-hosts-removed.md`](import-result-says-hosts-removed.md) — Restoring your own export reports
  'Removed 3 previous remote SSH hosts' even when the same three hosts are back in the list, so a complete restore reads
  like a loss and a host really missing from the file looks no different.

- [`cut-short-export-called-foreign.md`](cut-short-export-called-foreign.md) — An exported file that was cut short while
  copying, or that a browser unpacked to `.tar`, is refused as 'not a Farhelm configuration file', so the user suspects
  the export or the version instead of copying it again.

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

- [`successful-rebuild-shows-cleanup-error.md`](successful-rebuild-shows-cleanup-error.md) — If Farhelm cannot remove
  the old image after a successful container rebuild, the host line shows that cleanup error where it should say the new
  image is ready.

- [`container-build-cannot-be-cancelled.md`](container-build-cannot-be-cancelled.md) — A container image build started
  by a launch or Rebuild has no Cancel and may run for a long time, even after the user notices the recipe is wrong.

- [`recipe-delete-waits-out-build-step.md`](recipe-delete-waits-out-build-step.md) — Deleting a recipe says running
  builds will be cancelled, but a container build finishes its current step first, up to 30 minutes, while a second
  Delete only says it is already being deleted.

- [`kept-old-image-called-unfinished-cleanup.md`](kept-old-image-called-unfinished-cleanup.md) — After a rebuild,
  'Previous image cleanup is unfinished' stays on the recipe for as long as any older container uses the old image,
  though nothing is wrong and nothing can be done.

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

- [`shell-greeting-reported-as-not-linux.md`](shell-greeting-reported-as-not-linux.md) — If a machine's shell startup
  file prints text, the container check says 'containers require a Linux host', though it is a Linux host and Farhelm
  may already be connected to it.

- [`uninstalled-podman-blocks-recipe-delete.md`](uninstalled-podman-blocks-recipe-delete.md) — If the user has
  uninstalled Podman on a machine, deleting a recipe fails with 'could not find Podman on this host', removing the host
  is refused too, and nothing says to reinstall it.

- [`leftover-heading-says-not-this-helm.md`](leftover-heading-says-not-this-helm.md) — The heading 'Containers not on
  this helm' promises other installations' containers, but the list holds only this Farhelm's own, so after moving to a
  new machine it says 'None found' while the old containers keep running.

- [`leftover-cleanup-message-never-clears.md`](leftover-cleanup-message-never-clears.md) — When a leftover container's
  Delete takes longer than 20 seconds and then finishes, Settings, Containers keeps listing the container until the user
  presses Refresh.

- [`leftover-container-delete-speaks-of-host.md`](leftover-container-delete-speaks-of-host.md) — A slow Delete of a
  leftover container in Settings answers 'removing the host did not finish', and a second try says 'host 14 is busy with
  another operation', though the user deleted a container.

- [`endpoint-example-means-remote-host.md`](endpoint-example-means-remote-host.md) — An SSH host's base URL field
  suggests http://127.0.0.1:8080 without saying it is opened from the remote host, so a proxy on the user's own computer
  cannot be reached.

- [`undelivered-credentials-no-way-back.md`](undelivered-credentials-no-way-back.md) — When credentials fail to reach a
  connected host, no message names the way to resend them, Save is unavailable, and the host's Credentials page shows
  nothing wrong.

- [`blank-credential-save-looks-like-retry.md`](blank-credential-save-looks-like-retry.md) — A replaced token that
  missed a host leaves a line that names neither the token nor a next step, and pressing Save again with the field empty
  closes as success and sends nothing.

- [`saved-secret-cannot-be-checked.md`](saved-secret-cannot-be-checked.md) — The credential, Tensorlake key and ntfy
  token fields show only dots with no Show button, so a wrong paste is noticed only when an agent fails; the SSH sign-in
  box has one.

- [`credential-warning-words-mislead.md`](credential-warning-words-mislead.md) — Host warnings such as 'Claude recipe
  credential cleanup is pending', 'managed launch credentials' and 'SSH timeout' name neither the user's choice nor what
  to do.

- [`extra-step-flagged-as-undelivered-credentials.md`](extra-step-flagged-as-undelivered-credentials.md) — A sandbox or
  container is flagged 'Credentials not delivered' when only Claude's first-run setting or gh's Git setup failed, even
  if the recipe selects no credentials.

- [`rotated-token-blames-valid-recipe.md`](rotated-token-blames-valid-recipe.md) — After a recipe moves to a new token
  and the old one is deleted, the next token replacement flags connected sandboxes with 'could not resolve the recipe's
  ... credential' and withholds the other agent's new token.

- [`slow-delivery-reported-as-failed.md`](slow-delivery-reported-as-failed.md) — After replacing a token, a host that
  needs over 20 seconds is listed as 'couldn't deliver', in the same sentence that says delivery goes on, and the line
  stays after it succeeds.

- [`private-checkout-asks-sign-in-twice.md`](private-checkout-asks-sign-in-twice.md) — On a host without a saved Git
  sign-in, one managed checkout asks for the GitHub user name and token twice with no explanation, so the first answer
  looks rejected.

- [`claude-codex-base-urls-differ.md`](claude-codex-base-urls-differ.md) — Both endpoint fields show the same example,
  but Claude Code adds /v1/messages and Codex only /responses, so one address in both usually breaks an agent after a
  successful save.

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

- [`microphone-permission-prompt-ends-dictation.md`](microphone-permission-prompt-ends-dictation.md) — On first use,
  letting go of the key to click Allow leaves the user with nothing, or with "No audio recorded. Wait for Listening
  before speaking.", and nothing says access is now granted.

- [`microphone-button-cannot-start-dictation.md`](microphone-button-cannot-start-dictation.md) — On a Mac the microphone
  button in the session bar only lists input devices; neither it nor its menu names the key that starts dictation, and
  there is no other visible control.

- [`no-second-session-in-session-sandbox.md`](no-second-session-in-session-sandbox.md) — New leaves the sandbox or
  container of a running session out of its Host menu without saying so, so a user cannot start a second agent on the
  same files there; New and Clone build a new, empty environment instead.

- [`enter-after-checkout-name-refused.md`](enter-after-checkout-name-refused.md) — After typing a new checkout's name,
  pressing Enter straight away answers 'Not launched. Wait for the checkout folder path to load before launching', and
  the user must press again, although other launches wait by themselves.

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

- [`old-resume-warning-never-resolves.md`](old-resume-warning-never-resolves.md) — After a user follows a
  missing-conversation warning with Restart with, the session's bell keeps saying that Restart cannot resume the
  conversation, although it now can.

- [`no-reset-for-stuck-mouse-mode.md`](no-reset-for-stuck-mouse-mode.md) — If ssh drops while tmux or vim is using the
  mouse in a shell tab, clicks and scrolling type codes into the local shell and a plain drag no longer selects; Farhelm
  has no Reset terminal action and no advice.

- [`container-quick-launch-ignores-running-check.md`](container-quick-launch-ignores-running-check.md) — After Farhelm
  restarts, a quick launch of a container template opens New with "This host needs a Podman check", although the same
  press started that check and Launch works moments later.

- [`environment-recipe-choice-not-remembered.md`](environment-recipe-choice-not-remembered.md) — New container remembers
  the last container host but always fills in the first recipe, so someone with several recipes can easily launch, and
  for a sandbox pay for, the wrong one.

- [`new-sandbox-hides-outdated-snapshot.md`](new-sandbox-hides-outdated-snapshot.md) — After a recipe edit without a
  rebuild, Settings warns that the snapshot is outdated, but New sandbox offers the recipe without a word and the billed
  sandbox starts without the new packages.

- [`failed-launch-cleanup-names-missing-command.md`](failed-launch-cleanup-names-missing-command.md) — When a failed
  launch leaves its sandbox or container behind, the message says to retry "Delete environment" in Hosts, a command that
  does not exist, and never says a sandbox may still be billing.

- [`environment-launch-cannot-be-cancelled.md`](environment-launch-cannot-be-cancelled.md) — After launching with the
  wrong recipe, or creating the wrong sandbox in Add host, nothing stops the work: the pill has no Cancel and Delete is
  unavailable until setup ends.

- [`failed-launch-step-shown-running.md`](failed-launch-step-shown-running.md) — When a new sandbox or container launch
  fails, the pill goes on counting seconds on the failed step while Farhelm deletes the machine, so the user keeps
  waiting for something already lost.

- [`session-sandbox-rerun-starts-no-session.md`](session-sandbox-rerun-starts-no-session.md) — After a failed launch
  leaves its sandbox in Hosts, Re-run offers to "Run this host's setup again", but it starts no session, and New does
  not list the sandbox. All that is left is to delete it.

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

- [`download-has-no-progress-or-cancel.md`](download-has-no-progress-or-cancel.md) — A download of up to 100 MB shows
  only "Downloading…": no file name, size or progress, and no way to cancel, so a slow link looks the same as a stuck
  one and a wrong click cannot be stopped.

- [`uploaded-path-joins-typed-word.md`](uploaded-path-joins-typed-word.md) — Farhelm types an attached file's path with
  a space after it but none before, so "look at" becomes "look at/home/…", and a slow upload can land in the middle of a
  word.

- [`dropped-folder-says-nothing-uploaded.md`](dropped-folder-says-nothing-uploaded.md) — When a folder is dropped
  together with files, the message says "nothing was uploaded" although the files uploaded, so the user may drop them
  again and make second copies.

- [`mac-drop-needs-saved-file.md`](mac-drop-needs-saved-file.md) — On a Mac, dragging a picture from Photos or a web
  page, a mail attachment, or selected text onto a session is ignored without a word; only files already on disk are
  accepted.

- [`copy-offered-for-uncopyable-files.md`](copy-offered-for-uncopyable-files.md) — The file preview offers "copy
  contents" for PDFs, archives and AVIF images, but that copy always fails, and only after the whole file has been read
  from the host.

- [`linked-file-takes-target-name.md`](linked-file-takes-target-name.md) — Clicking a path that is a symbolic link saves
  the file under the target's name, which can be a long hash with no extension, and copying an image through such a link
  fails as not an image.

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

- [`failed-session-refresh-looks-healthy.md`](failed-session-refresh-looks-healthy.md) — When Farhelm stays connected to
  a host but can no longer save or read its session list, the host stays green and "Connected" and its sessions keep old
  statuses, with the reason only in Hosts details.

- [`adopt-breaks-templates-and-recents.md`](adopt-breaks-templates-and-recents.md) — After Adopt, launch templates that
  name the host are refused with "names an install no host here has", although the same host is listed and connected,
  and its recent folders and setups are gone; no text warned of either.

- [`duplicate-advice-omits-removing-this-entry.md`](duplicate-advice-omits-removing-this-entry.md) — When two entries
  reach one machine, the red duplicate row tells the user to remove the other, working entry or change this address; it
  never says that this extra entry can simply be removed.

- [`menu-take-over-skips-question.md`](menu-take-over-skips-question.md) — Take over in a host's menu acts at once and
  never says that the other Farhelm loses the host and its sessions; the same action in Add host asks, warns and starts
  on Cancel.

- [`menu-actions-hide-sign-in-question.md`](menu-actions-hide-sign-in-question.md) — Choosing Retry on a host that needs
  sign-in starts the same sign-in as the Sign in button but never opens the password box, so the question can expire
  unseen after two minutes; Adopt and Take over behave the same.

- [`host-key-question-looks-like-password.md`](host-key-question-looks-like-password.md) — The first question for a new
  SSH host is SSH's "continue connecting (yes/no/[fingerprint])?" over a field that shows dots, with no Yes or No
  button, so the user must work out that the word yes has to be typed.

- [`stray-click-discards-sign-in-answer.md`](stray-click-discards-sign-in-answer.md) — One click outside the SSH sign-in
  box, or Escape, closes it and throws away a half-typed password, while the host still waits and the two minutes keep
  running unseen.

- [`local-supervisor-needs-app-restart.md`](local-supervisor-needs-app-restart.md) — When Farhelm's background process
  on this computer dies while the app is open, the only remedy offered is to quit and reopen Farhelm, which discards
  unsent text and interrupts work on every other host.

- [`retry-reuses-dead-ssh-connection.md`](retry-reuses-dead-ssh-connection.md) — After a network change, choosing Retry
  ("Reconnect to this host now") reuses the dead SSH connection and times out for up to about a minute, although a fresh
  connection would work at once.

- [`cloned-machine-called-same-machine.md`](cloned-machine-called-same-machine.md) — If a machine that already ran
  Farhelm is cloned, the copy carries the same Farhelm ID; Farhelm says that both addresses are one machine and offers
  only remedies that leave one of the two unusable.

- [`retry-on-suspended-host-promises-reconnect.md`](retry-on-suspended-host-promises-reconnect.md) — On a suspended
  sandbox or container the first item in the host menu is Retry, "Reconnect to this host now"; it only checks again,
  finds the host still suspended and says nothing, while Resume is what the user needs.

- [`connection-attempt-count-off-by-one.md`](connection-attempt-count-off-by-one.md) — While a host reconnects, Hosts
  details count wrong: the first and second tries both read "Attempt 1", and the last of seven reads "Attempt 6".

- [`owner-connected-now-is-stale.md`](owner-connected-now-is-stale.md) — A host owned by another Farhelm shows
  "connected now" from a single earlier check that is never repeated, so it still says so days after the other Farhelm
  was closed and discourages a harmless Take over.

- [`mismatch-advice-omits-retry.md`](mismatch-advice-omits-retry.md) — A host with a changed ID stays stuck after its
  address is corrected in the SSH config or DNS; the advice names only Adopt or a new destination, and Adopt then clears
  the host's settings for the wrong machine.

- [`error-advises-unsupported-state-dir-flag.md`](error-advises-unsupported-state-dir-flag.md) — If the home folder's
  path contains a character SSH cannot take, Tailscale and sandbox connections fail with advice to move Farhelm's state
  directory with --state-dir; the desktop app has no such option and silently ignores it.

- [`deleted-environment-reads-as-retrying.md`](deleted-environment-reads-as-retrying.md) — Farhelm learns at the first
  check that a sandbox or container no longer exists, but its status says for a minute that it is connecting and then
  retries forever; the advice to delete the entry is only in the details.

- [`signed-out-tailscale-called-not-running.md`](signed-out-tailscale-called-not-running.md) — When Tailscale runs but
  is signed out, waits for approval or is still starting, Farhelm says "Tailscale is not running. Start Tailscale and
  retry.", which is false and sends the user to start something already started.

- [`changed-host-key-error-drops-fix.md`](changed-host-key-error-drops-fix.md) — When a reinstalled server has a new SSH
  host key, Farhelm shows only SSH's last two lines and drops the ones that name the known_hosts entry to remove, then
  retries forever; the user learns the fix only by running ssh in a terminal.

- [`refused-logins-retried-without-limit.md`](refused-logins-retried-without-limit.md) — When a server stops accepting
  the user's key or login name, Farhelm tries about seven times in the first minute and then every 45 seconds without
  end; servers that ban repeated failures may block the user's address, terminal included.

- [`last-connected-time-is-connection-start.md`](last-connected-time-is-connection-start.md) — Before Take over, Farhelm
  says when the other Farhelm "was last connected", but the time is when its last connection started, so one that was
  connected for five days until two minutes ago looks five days old.

- [`host-failures-acknowledged-unseen.md`](host-failures-acknowledged-unseen.md) — Failure marks for all hosts disappear
  as soon as the Hosts panel opens, and a setup or update that fails while the panel is open but scrolled elsewhere is
  never marked, so a failed host can go unnoticed.

- [`host-sign-in-blocks-all-launches.md`](host-sign-in-blocks-all-launches.md) — While a host's setup or update waits
  for an SSH password, New, Restart, Replace and Clone are blocked for every host with only 'Wait for the host change to
  finish', although Farhelm is waiting for the user.

- [`ssh-destination-keeps-stray-spaces.md`](ssh-destination-keeps-stray-spaces.md) — A space pasted before or after an
  SSH destination is kept in Add host and Host settings, so SSH fails on a name that looks right, and saving it can
  disconnect a host that worked.

- [`add-host-cancel-may-still-add.md`](add-host-cancel-may-still-add.md) — Cancel in Add host promises 'Close without
  adding a host', but pressed during the check it does not stop it, so a machine that already runs Farhelm is added
  anyway; a confirmed takeover also completes.

- [`add-host-kind-switch-clears-sandbox.md`](add-host-kind-switch-clears-sandbox.md) — In Add host, switching from the
  sandbox form to SSH and back clears the sandbox name and recipe, while the SSH fields survive the same round trip.

- [`add-host-refused-during-any-launch.md`](add-host-refused-during-any-launch.md) — While any session is starting,
  which can take minutes for a sandbox, Add host refuses to check an unrelated machine; the user must guess when to try
  again, and the message stays after the launch has ended.

- [`add-host-promises-missing-setup-item.md`](add-host-promises-missing-setup-item.md) — Adding a listed SSH host again
  answers 'To set it up again, open its menu in Hosts', but that menu has no such item; a machine that lost Farhelm, or
  whose setup was cut off, never gets told that Update is what restores it.

- [`failed-host-run-outlives-recovery.md`](failed-host-run-outlives-recovery.md) — If the last step of a setup or update
  gives up waiting and the host connects a little later, its row stays open with a red 'Failed' block and advice to run
  it again, until another run replaces it or the app restarts.

- [`reinstalled-host-update-gives-two-remedies.md`](reinstalled-host-update-gives-two-remedies.md) — After a machine was
  wiped, Update installs Farhelm there but ends as failed and tells the user both to adopt the new identity and to run
  the update again; running it again is always refused until they adopt.

- [`hosts-update-all-includes-current-hosts.md`](hosts-update-all-includes-current-hosts.md) — Update all in Hosts
  promises to update hosts 'with an available update' but also reinstalls hosts that are already current and tries
  machines that are off, each of which is then marked as failed.

- [`read-update-refusal-still-warns.md`](read-update-refusal-still-warns.md) — After the user reads and closes the
  reason an update was refused, the host still gets a 'Setup or update needs attention' warning, and its Details opens
  Hosts, which shows no reason.

- [`mac-setup-says-startup-unverified.md`](mac-setup-says-startup-unverified.md) — The question for setting up a remote
  Mac says 'Automatic startup at screen login is unverified.', a developer's note, and only small text says that every
  reboot of that Mac needs a manual Update.

- [`declined-update-sign-in-reported-failed.md`](declined-update-sign-in-reported-failed.md) — Cancelling or missing the
  SSH question of an update is shown as a failed update with a warning, and a question that an automatic update opened
  never says that it is for an update.

- [`leaving-new-recipe-closes-add-host.md`](leaving-new-recipe-closes-add-host.md) — Pressing Escape on an unsaved new
  recipe in Add host asks to save or discard and says both 'go back', but either answer closes Add host, so the user
  starts again.

- [`add-host-tabs-dead-while-checking.md`](add-host-tabs-dead-while-checking.md) — While Add host checks an SSH address,
  the choice between SSH and sandbox looks normal but ignores clicks and arrow keys, with no word why.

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

- [`host-download-failure-blames-add-host.md`](host-download-failure-blames-add-host.md) — When Farhelm cannot download
  its program for a host, the error always says 'add host needs farhelm's vX release assets ... this machine could not
  reach it', also for updates, so it names the wrong action and leaves unclear which computer has no connection.

- [`local-disk-full-blamed-on-host.md`](local-disk-full-blamed-on-host.md) — When the user's own computer runs out of
  disk space while preparing a setup or update, the failure appears on the remote host's upload step and does not say
  whose disk is full, so the user cleans up the wrong machine.

- [`section-switch-drops-typed-destination.md`](section-switch-drops-typed-destination.md) — A new SSH destination or
  alias typed in Host settings is thrown away without a word when the user looks at another section, while every other
  section keeps its draft.

- [`launch-refusal-line-outlives-launch.md`](launch-refusal-line-outlives-launch.md) — A line at the top of Hosts that
  says a command can't start while a session is launching stays after that launch has ended (`panel_lines`,
  `hosts/setup.rs`).

- [`launch-refusal-misworded-for-saves.md`](launch-refusal-misworded-for-saves.md) — Saving a destination, tunnels or
  the Tailscale switch while a session launches answers that it "can't start while a session is launching"; it never
  says "not saved", and it stays after the launch.

- [`automatic-update-starts-behind-uninstall-question.md`](automatic-update-starts-behind-uninstall-question.md) — While
  the user reads the Uninstall question, an automatic update of that host can start; pressing Uninstall is then refused,
  and Farhelm is busy updating the host being removed.

- [`waiting-host-edit-shown-as-refused.md`](waiting-host-edit-shown-as-refused.md) — Changing a host's destination or
  alias during its update shows an error that stays after the change has applied, and Cancel closes the field although
  the change is still coming.

- [`attention-heading-counts-working-hosts.md`](attention-heading-counts-working-hosts.md) — The sidebar says "1 host
  needs attention" while the only listed host is being set up, updated or deleted normally, or has an optional update.

- [`host-list-change-closes-session-menu.md`](host-list-change-closes-session-menu.md) — When an unrelated host starts
  or finishes an update or drops off the network, the list above the sessions changes height, moves every session row
  and closes an open session menu.

- [`metered-warning-opens-wrong-host.md`](metered-warning-opens-wrong-host.md) — When one of several billed sandboxes is
  empty or failed to delete, the amber button in the sidebar names none and opens Hosts at the first billed one, which
  may be fine.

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

- [`retry-on-connected-host-drops-connection.md`](retry-on-connected-host-drops-connection.md) — The first item in a
  healthy host's menu is Retry, "Try the connection again"; choosing it disconnects the host and interrupts its open
  terminals.

- [`update-offered-despite-identity-refusal.md`](update-offered-despite-identity-refusal.md) — On a host with a changed,
  duplicate or unverified identity the menu offers Update as usual, but choosing it can only end in a refusal.

- [`removing-host-strands-trashed-checkouts.md`](removing-host-strands-trashed-checkouts.md) — Removing a host, or
  uninstalling Farhelm from it, drops its Trash from the app while the trashed checkouts stay on that machine's disk,
  and neither question says so.

- [`row-says-uninstalling-while-checking.md`](row-says-uninstalling-while-checking.md) — Choosing Uninstall makes the
  host's row in Hosts say "Uninstalling…" while Farhelm is only checking the host and has not asked yet.

- [`failed-restart-to-update-shows-nothing.md`](failed-restart-to-update-shows-nothing.md) — When Restart to update
  can't start its helper, or the update was withdrawn a moment earlier, the menu closes and the app stays open. The
  advice to quit and reopen is only in the version's hover text.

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

- [`uninstall-leaves-stopped-session-processes.md`](uninstall-leaves-stopped-session-processes.md) — A stopped session
  keeps a Farhelm process until it is deleted. Users told to 'stop' their sessions before uninstalling are left with one
  hidden process per stopped session, with no word about it and no program left to end them.

- [`moved-app-uninstall-command-dead.md`](moved-app-uninstall-command-dead.md) — If Farhelm.app was dragged to
  /Applications, the documented ~/.local/bin/farhelm uninstall can't start. Uninstalling from inside the app works but
  leaves the dead link, saying it no longer belongs to this installation.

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

- [`background-update-replaces-own-command.md`](background-update-replaces-own-command.md) — If the user keeps their own
  wrapper or link at ~/.local/bin/farhelm, every automatic update renames it and puts Farhelm's link there. Only the
  app's log says so, so the typed command changes with no explanation.

- [`repaired-install-still-shows-warning.md`](repaired-install-still-shows-warning.md) — After the user runs the command
  the warning gives, and it succeeds, Farhelm keeps saying that the install didn't finish for up to a day, or until a
  check by hand when automatic updates are off. It can stand beside 'update ready'.

- [`installer-version-advice-easily-misapplied.md`](installer-version-advice-easily-misapplied.md) — The installer says
  'set FARHELM_VERSION=vX.Y.Z to pick one'. Typed in front of the documented curl command, the variable never reaches
  the installer, which then installs the latest version without a word about the one asked for.

- [`updates-fail-behind-system-proxy.md`](updates-fail-behind-system-proxy.md) — On a Mac whose network needs the proxy
  from System Settings, every update fails. The check uses that proxy, but the installer it starts doesn't. The hover
  gives only an exit status, day after day.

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

- [`launch-notice-calls-question-a-failure.md`](launch-notice-calls-question-a-failure.md) — After the user moved on,
  one banner, "Session didn't start", covers a launch that only needs a yes or no, a refused Restart with whose agent is
  still running, and a refused Replace with, and it never says which session it means.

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

- [`custom-agent-switch-blames-missing-support.md`](custom-agent-switch-blames-missing-support.md) — Choosing a custom
  agent after picking a model says 'Cleared model because this agent doesn't support it' above a Model field that
  accepts one, and moving between two custom agents empties both fields silently.

- [`permission-undo-discards-later-typing.md`](permission-undo-discards-later-typing.md) — Undo on the launcher's red
  'Permissions changed' banner restores the whole form from before the agent switch, so a prompt, name or folder typed
  since then vanishes and cannot be brought back.

- [`custom-agent-model-names-refused.md`](custom-agent-model-names-refused.md) — The Model field for a user's own agent
  refuses dots, slashes, colons and capitals, so ordinary names such as gpt-5.5 or vendor/model cannot be used, and
  nothing in the app says a wrapper can map a short name.

- [`restart-with-suggests-switching-agent.md`](restart-with-suggests-switching-agent.md) — In Restart with, entering
  another agent's model answers 'Switch to Claude to use it', but the agent is fixed in that dialog, and nothing points
  to Replace with, which can do it.

- [`clone-to-command-loses-tracking.md`](clone-to-command-loses-tracking.md) — Cloning an agent session and moving to
  the Command tab fills in the agent's command but leaves the agent type unset, so the copy has no conversation tracking
  or Restart, and nothing says so.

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

- [`placeholder-before-semicolon-refusal-misleads.md`](placeholder-before-semicolon-refusal-misleads.md) — A valid
  command such as cd {cwd}; make is refused with 'write {cwd} unquoted as its own word', which it already is in Bash;
  nothing says a space is needed before the semicolon.

- [`wrapper-memory-shared-across-hosts.md`](wrapper-memory-shared-across-hosts.md) — The wrapper prefix last used for an
  agent is filled in for every host, so a wrapper that exists only on one machine makes the next launch on another
  machine fail with a command that is not found there.

- [`clear-prompt-button-cannot-be-undone.md`](clear-prompt-button-cannot-be-undone.md) — The launcher shows Clear
  initial prompt under any typed prompt; one mistaken click erases the text and Undo can't restore it, unlike selecting
  it all and deleting (`launcher/view.rs:1796`).

- [`agent-switch-hides-prompt-silently.md`](agent-switch-hides-prompt-silently.md) — After a first message is typed,
  choosing Goose, Pi, a custom agent or a shell hides the box, and Launch starts the session without the message and
  never says so (`launcher/request.rs:608`).

- [`save-as-template-discards-launch.md`](save-as-template-discards-launch.md) — Save as template sits beside Launch,
  but a successful save closes the launcher, drops the form with any unticked values and opens Templates, so the user
  has to build the launch again (`launcher/view/save.rs:117`).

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

- [`restart-with-refuses-updated-agent-settings.md`](restart-with-refuses-updated-agent-settings.md) — After a custom
  agent's command or a folder-trust switch changes in Settings, Restart with is the documented way to apply it, but it
  refuses with 'Change a setting before restarting' (`launcher/request.rs:472`).

- [`launch-refused-while-host-resumes.md`](launch-refused-while-host-resumes.md) — If the user has already pressed
  Resume on a sandbox or container and then opens New, Launch is refused with "Choose a connected host before
  launching", as if the host were unusable, although it will be connected soon.

- [`browse-narrow-advice-does-not-work.md`](browse-narrow-advice-does-not-work.md) — In a folder with more than 200
  subfolders or 1,024 entries, Browse leaves folders out and says "Narrow the path and browse again", but typing part of
  a name is refused as a folder that does not exist.

- [`offline-host-says-resolving-folder.md`](offline-host-says-resolving-folder.md) — With a disconnected or not yet
  verified host, the Folder line of a managed checkout says "Resolving checkout folder…" for as long as the form is
  open, although nothing was asked and only a Launch press reveals why.

- [`git-suffix-repository-clones-wrong-address.md`](git-suffix-repository-clones-wrong-address.md) — `acme/bar.git`, as
  left over from a clone address, is offered as a valid repository with a ready folder, but the session then clones
  `https://github.com/acme/bar.git.git` and fails in its terminal.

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

- [`failed-clone-repository-stays-suggested.md`](failed-clone-repository-stays-suggested.md) — Farhelm remembers a
  repository before it tries to clone it, so a typing mistake such as `acme/wbesite` is suggested in later launches
  beside the right name, and nothing in the app removes it.

- [`clone-host-round-trip-loses-folder.md`](clone-host-round-trip-loses-folder.md) — When cloning a session that is not
  the open one, picking another host and then the original host again fills Folder with the open session's folder, the
  host's latest folder or `~`, so the clone can start in the wrong project.

- [`missing-checkout-folder-name-called-taken.md`](missing-checkout-folder-name-called-taken.md) — If a checkout's
  folder was deleted by hand but its session is still listed, reusing the name is refused with "a directory with that
  checkout name already exists", which is false and does not mention the session to delete.

- [`managed-github-account-repository-refused.md`](managed-github-account-repository-refused.md) — Repositories whose
  owner has an underscore in the name, as company-managed GitHub accounts such as `jdoe_acme` do, are refused, and the
  launcher answers the exact owner/repo with "No repository matches. Type owner/repo directly."

- [`grok-word-cannot-switch-agents.md`](grok-word-cannot-switch-agents.md) — With Codex or Claude chosen, `grok` answers
  'No model matches. Enter a custom model ID...', though `claude` and `codex` typed there switch agents
  (`launcher/search.rs:634`).

- [`pasted-github-address-offered-as-folder.md`](pasted-github-address-offered-as-folder.md) — Pasting
  `https://github.com/acme/widgets` or a `git@` address into the launcher preselects 'Use this path'; the launch is
  refused as 'not absolute', and `gh:` before the address finds nothing (`launcher/search.rs:515`).

- [`command-launches-missing-from-recents.md`](command-launches-missing-from-recents.md) — A user who launches their own
  command from New's Command tab finds it neither in the Recent list nor under `recent:`, with no hint that Clone or a
  template would keep it (`store.rs:218`).

- [`recent-setup-enter-drops-hidden-prompt.md`](recent-setup-enter-drops-hidden-prompt.md) — After Reset choices, a
  typed initial prompt is kept but hidden; Enter on a recent Pi, Goose or shell setup then launches without it and
  closes the launcher unsaid (`launcher/view/search/start.rs:158`).

- [`arrow-keys-ignore-clicked-start-row.md`](arrow-keys-ignore-clicked-start-row.md) — The clicked recent setup or
  template keeps the selection color, but Down highlights the first row, so two rows look selected and Enter may launch
  the wrong one (`launcher/view/search/start.rs:297`).

- [`search-refusal-outlives-its-cause.md`](search-refusal-outlives-its-cause.md) — 'New containers and sandboxes always
  start in their home folder' and similar refusals stay under the command box after the user changes the form, because
  form edits do not clear them (`launcher/view.rs:1116`).

- [`command-tab-switch-raises-yolo-unwarned.md`](command-tab-switch-raises-yolo-unwarned.md) — With Guarded chosen for
  Codex, typing `opencode` while the Command tab is open lands on the Agent tab with YOLO and no red 'Permissions
  changed' banner (`launcher/draft.rs:1093`).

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

- [`phone-alerts-stop-while-asleep.md`](phone-alerts-stop-while-asleep.md) — Phone alerts stop when the computer running
  Farhelm goes to sleep, although agents on other machines keep working and asking; Settings and the docs say only to
  keep the window open.

- [`open-session-silent-when-user-away.md`](open-session-silent-when-user-away.md) — A user who leaves Farhelm in front
  and steps away hears no waiting or approval sound from the open session: an active window counts as watching, even if
  nobody has touched it.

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

- [`closing-bell-resolves-unseen-notices.md`](closing-bell-resolves-unseen-notices.md) — Closing the notifications panel
  marks entries below the visible part read; for a deleted session's leftover files that also resolves them, so Clear
  resolved can remove the only mention of where the files are, unseen.

- [`closing-feedback-discards-typed-message.md`](closing-feedback-discards-typed-message.md) — One Escape, Cancel or ×
  in Send feedback discards a long typed message with no question, and reopening the dialog starts blank, even after a
  failed send that said "Your text is still here".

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

- [`dropped-link-error-hides-unknown-outcome.md`](dropped-link-error-hides-unknown-outcome.md) — If a host's connection
  drops during a Stop, Restart, Rename or Delete, the session says only "the supervisor connection closed after the
  request was sent", not that the action may have happened.

- [`reconnected-host-refuses-guarded-replace-answer.md`](reconnected-host-refuses-guarded-replace-answer.md) — If the
  host reconnects while Replace's question about running without approvals is open, the guarded answer is refused with
  internal host and connection numbers and the advice to "re-read the host".

- [`recloned-checkout-refuses-restart.md`](recloned-checkout-refuses-restart.md) — If the user clones a Farhelm-made
  checkout again at the same path or moves it behind a link, Restart of its session always fails with an internal
  "identity" message that offers no way on, though the folder is there.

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

- [`container-recipe-told-to-rebuild-snapshot.md`](container-recipe-told-to-rebuild-snapshot.md) — After a recipe's base
  is changed to a container image, the Tensorlake snapshot built for the old base stays in the account, and only
  deleting the recipe or another paid build removes it.

- [`leftover-build-cleanup-no-retry.md`](leftover-build-cleanup-no-retry.md) — When deleting an old build sandbox or
  snapshot fails, the recipe row says so in quiet text without mentioning cost, and the only remedies are another billed
  build or deleting the recipe (`settings/recipes.rs:414`).

- [`damaged-tensorlake-ssh-key-no-recheck.md`](damaged-tensorlake-ssh-key-no-recheck.md) — With a damaged Tensorlake SSH
  key, Settings says to remove a folder and create a new key, but shows no Create button and no way to check again until
  Settings is reopened (`settings/tensorlake_ssh_key.rs:274`).

- [`key-test-ignores-unsaved-key.md`](key-test-ignores-unsaved-key.md) — With a replacement Tensorlake key typed but not
  saved, Test checks the old key and answers 'The key works' beside the new one, without saying which key it tested
  (`settings/tensorlake_key.rs:562`).

- [`restart-drops-unfinished-sandbox-cleanup.md`](restart-drops-unfinished-sandbox-cleanup.md) — If a leftover sandbox
  is deleted but its snapshots are not, restarting Farhelm drops the row with Retry cleanup, and the list says 'None
  found' while the snapshots may still bill (`tensorlake/orphans.rs:44`).

- [`failed-sandbox-setup-keeps-rejected-size.md`](failed-sandbox-setup-keeps-rejected-size.md) — After a sandbox setup
  fails over its CPU, memory or disk size, changing the recipe and re-running uses the old size again, though no sandbox
  exists yet, and nothing says to delete the host and add it again (`provisioning/tensorlake_add.rs:907`).

- [`add-host-fails-with-rebuild.md`](add-host-fails-with-rebuild.md) — Adding a Tensorlake host while its recipe is
  being rebuilt waits for the whole rebuild and fails if it fails, although the recipe's previous snapshot is still good
  (`tensorlake/build.rs:573`).

- [`older-debian-base-fails-on-gh.md`](older-debian-base-fails-on-gh.md) — On an older Debian or Ubuntu base that meets
  every listed requirement, the build can fail with 'Unable to locate package gh', a package that Farhelm adds and the
  editor never mentions (`tensorlake/build_script.rs:146`).

- [`quitting-kills-snapshot-build-unwarned.md`](quitting-kills-snapshot-build-unwarned.md) — Closing Farhelm or
  restarting it to update ends a running billed snapshot build without a warning, though sessions survive a quit; the
  row later says the build 'stopped when the helm stopped' (`desktop.rs:85`).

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

- [`quiet-command-sandbox-suspended-unwarned.md`](quiet-command-sandbox-suspended-unwarned.md) — A long command that
  prints nothing in a sandbox session's main terminal reads Idle and is suspended after 30 minutes, while the setting's
  help warns only about extra shell tabs (`environment_ui.rs:1682`).

- [`unreadable-session-blocks-auto-suspend-silently.md`](unreadable-session-blocks-auto-suspend-silently.md) — One
  session whose terminal Farhelm cannot read stops a sandbox from ever auto-suspending while connected, and nothing says
  why it stays awake and bills (`environment/auto_suspend.rs:26`).

- [`batch-yolo-questions-outlive-permanent-answer.md`](batch-yolo-questions-outlive-permanent-answer.md) —
  Restart/Replace on several YOLO sessions puts one large question under each. "Start, and don't ask again on this host"
  starts only that session, and the others go on asking, so some never start.

- [`second-stop-press-claims-not-started.md`](second-stop-press-claims-not-started.md) — A double-click on Stop in the
  marked bar leaves a red "not started, another operation was in progress. Try again." on a session whose Stop is
  running and then succeeds.

- [`failed-environment-deletion-called-running.md`](failed-environment-deletion-called-running.md) — When deleting a
  sandbox has failed, the marked bar's disabled buttons still say it is being deleted. The user waits, though nothing
  will happen until they press Retry in Hosts and the sandbox may go on costing money.

- [`failed-bulk-rows-lose-their-marks.md`](failed-bulk-rows-lose-their-marks.md) — When some sessions of a bulk Stop or
  Delete fail, all marks are cleared and no count of failures appears. The user has to find the red rows, which may be
  out of view, and mark them again to retry.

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

- [`ungroup-dissolves-group-in-one-click.md`](ungroup-dissolves-group-in-one-click.md) — Ungroup sits directly under
  Move down in a group's menu and acts at once, so one slip scatters a hand-built group's sessions with no question and
  no undo, and the user has to find and regroup every member.

- [`global-pins-replaces-remove-from-group.md`](global-pins-replaces-remove-from-group.md) — For a pinned session, Move
  to group offers Global pins where every other session gets Remove from group. The name appears nowhere else in the app
  and looks like one more group, so the way out of the group is hard to recognize.

- [`group-vanishes-with-last-session.md`](group-vanishes-with-last-session.md) — Deleting or moving out a group's last
  session removes the group with its name, position and folded state, and nothing at the Delete says so. A user who
  clears finished sessions has to rebuild the project's group the next day.

- [`new-sessions-start-outside-groups.md`](new-sessions-start-outside-groups.md) — New and Clone offer no group, and
  even a clone of a grouped session appears among the ungrouped ones, as do sessions its agent starts. A user who groups
  by project has to move every new session in by hand.

- [`collapsed-group-hides-member-failures.md`](collapsed-group-hides-member-failures.md) — A folded group's heading
  shows nothing when a session inside it ended in an error, was interrupted, or refused a Stop, Delete or Restart. The
  user finds out only on opening the group, and a running member even shows a green dot.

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

- [`unmuted-running-session-stays-down.md`](unmuted-running-session-stays-down.md) — Unmuting a session whose agent is
  working does not bring it back up to the active sessions, although the order promises them first. It stays among idle
  and finished ones until its next task starts, perhaps hours later.

- [`hidden-character-copy-warning-vanishes.md`](hidden-character-copy-warning-vanishes.md) — Copying a command or folder
  that holds invisible characters or a line break shows a warning that vanishes after 1.5 seconds, before most people
  can read it.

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

- [`card-spinner-turns-while-nothing-runs.md`](card-spinner-turns-while-nothing-runs.md) — The card over an unavailable
  session shows a turning spinner for problems that only the user can fix, such as a needed sign-in or a removed host,
  so it looks as if waiting will help.

- [`ended-session-card-guesses-cause.md`](ended-session-card-guesses-cause.md) — After a host reboots, a session that
  had finished or been stopped says its terminal "may have exited outside Farhelm, never started, or been lost", though
  Farhelm knows how it ended.

- [`ended-session-menu-describes-running-agent.md`](ended-session-menu-describes-running-agent.md) — On a session that
  has already ended, the menu still offers a red Stop that "Ends the agent and its processes" and a Clone that "keeps
  this session running". The user picks Stop to be sure, sees "Stopping…" for a moment, and is told nothing.

- [`slow-rename-locks-whole-window.md`](slow-rename-locks-whole-window.md) — While a rename waits for a slow or silent
  host, the Rename dialog covers the window and Cancel, Close and Escape do nothing for up to 20 seconds, so no other
  session can be reached. The dialog does not say it is waiting for the host.

- [`rename-accepts-blank-title.md`](rename-accepts-blank-title.md) — Clearing the title in Rename, or saving only
  spaces, succeeds without a word. The row then has no name, and the Stop, Replace and Delete questions quote an empty
  pair of quotation marks.

- [`switcher-hides-unreachable-host.md`](switcher-hides-unreachable-host.md) — For a session on an unreachable,
  suspended or signed-out host, the quick switcher's hover states the last known status, such as "Running", as if it
  were current. The reason that the sidebar shows is missing.

- [`timed-mute-end-hides-finished-work.md`](timed-mute-end-hides-finished-work.md) — When a mute "For 1 hour" or "Until
  tomorrow morning" runs out, everything the session did meanwhile is marked as already read, so nothing tells the user
  that the agent finished. The menu does not mention it.

- [`ended-while-away-gets-no-notice.md`](ended-while-away-gets-no-notice.md) — An agent that exits or crashes while the
  user is elsewhere gets no unread mark and no sound, and its row leaves the Running, Waiting and Idle filters and a
  collapsed group's mark. Its end is easier to miss than an ordinary finished turn.

- [`yolo-shield-hover-hides-latch.md`](yolo-shield-hover-hides-latch.md) — After an agent is switched out of its
  no-checks mode, the amber shield stays until a restart by design, but its hover says only "YOLO observed on the
  agent's status line", so the switch back seems to have failed.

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

- [`agent-stop-says-stopped-by-user.md`](agent-stop-says-stopped-by-user.md) — When an agent stops another session under
  a standing "without asking" permission, the session reads "stopped by user" and nothing in the app says that an agent
  did it. The user thinks they stopped it by mistake.

- [`unreadable-terminal-keeps-old-status.md`](unreadable-terminal-keeps-old-status.md) — When Farhelm can no longer read
  a session's terminal, the list keeps showing its last status, such as Running or Waiting, as if it were current, for
  good if the terminal stays unreadable. If the agent had already ended, Delete is refused every time.

- [`settings-pages-claim-every-host.md`](settings-pages-claim-every-host.md) — The Appearance, Notifications, Terminal
  and Sessions pages, and the Settings subtitle, say "Every host on this helm" although they change this app's window,
  sounds and click handling, so a user may think a theme or a sound is pushed to their machines.

- [`token-replacement-stalls-settings.md`](token-replacement-stalls-settings.md) — While a token replacement waits on a
  slow host (up to 20 s) or an ntfy Send test on its server (5 s), other Settings changes and most session actions wait
  unexplained; a theme pick does not apply and the next one is refused as "already saving".

- [`quit-drops-settings-edits.md`](quit-drops-settings-edits.md) — Quitting with Cmd+Q or the window's close button
  while Settings holds an unsaved recipe, post-clone script or alert form drops it without a word, although closing
  Settings itself asks "Save changes before closing?".

- [`trust-hint-answers-later-sessions-only.md`](trust-hint-answers-later-sessions-only.md) — The hint above an agent's
  folder-trust question offers to answer it, but turning the setting on only affects later sessions: the hint vanishes,
  the question still waits, and nothing says the user must answer this one.

- [`custom-agent-edit-skips-old-sessions.md`](custom-agent-edit-skips-old-sessions.md) — After correcting a custom
  agent's command or turning on resumption in Settings, Restart on an existing session still uses the old command and
  options; nothing in the editor says that only Restart with picks up the change.

- [`custom-agent-delete-omits-templates.md`](custom-agent-delete-omits-templates.md) — The question before deleting a
  custom agent mentions only existing sessions; a saved template that uses the agent later answers "Not launched. The
  selected custom agent is no longer registered".

- [`search-lists-undrawn-warnings.md`](search-lists-undrawn-warnings.md) — Searching Settings for "browser" or "scripts"
  offers "An agent-written page may run in your browser"; with the default file types that text is not on the page, so
  opening the result shows the Terminal page without it.

- [`gone-sandbox-delete-advises-resume.md`](gone-sandbox-delete-advises-resume.md) — After a sandbox or container was
  deleted outside Farhelm, deleting its leftover session warns that files and unpushed changes will be destroyed and
  advises resuming it first, though the machine is already gone.

- [`stop-disabled-blames-billed-sandbox.md`](stop-disabled-blames-billed-sandbox.md) — When Farhelm cannot read its list
  of hosts, Stop is greyed out on every session with "Farhelm can't tell whether this session runs in a billed sandbox",
  even for people without sandboxes. The real cause and a useful next step are missing.

- [`dead-host-sessions-lack-visible-exit.md`](dead-host-sessions-lack-visible-exit.md) — Delete, Replace and Restart
  look usable on a session whose host is gone, ask their question and are then refused every time. Only removing the
  host clears the sessions, and its question says they "keep running".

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

- [`suspended-card-promises-stopped-agent-continues.md`](suspended-card-promises-stopped-agent-continues.md) — After
  Stop and suspend, the session's card says "Its processes are preserved and continue when you resume it". The agent was
  stopped and does not continue. After Resume the user finds an ended session that needs Restart.

- [`question-hides-which-answer-enter-presses.md`](question-hides-which-answer-enter-presses.md) — After a click opens a
  question, no button is marked, yet Enter presses one. In some questions Enter confirms and in others it cancels, while
  the filled button looks like the default in both. A user can believe that a sandbox was suspended when it was not.

- [`missing-checkout-deleted-without-word.md`](missing-checkout-deleted-without-word.md) — The Delete question promises
  that the checkout's folder moves to the trash. If the folder had been moved or renamed by hand, Delete succeeds
  without a word and the trash does not contain it.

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

- [`power-loss-makes-session-undeletable.md`](power-loss-makes-session-undeletable.md) — If the machine loses power
  within seconds of starting a session or opening a tab, a small record may be left empty. From then on Delete refuses
  that session on every try, also after reboots, and only removing a file by hand helps.

- [`stop-discards-full-screen-final-output.md`](stop-discards-full-screen-final-output.md) — The documentation says that
  a stopped agent's terminal keeps its final output to read and copy. An agent that uses the full-screen display and
  leaves it on exit takes that output with it, and nothing warns.

- [`restored-template-loses-its-shortcuts.md`](restored-template-loses-its-shortcuts.md) — Undo after deleting a
  template brings it back without its quick-launch mark and number key, and nothing tells the user the shortcuts are
  gone.

- [`open-template-changed-elsewhere-unsaid.md`](open-template-changed-elsewhere-unsaid.md) — When an agent or the
  command line changes the template open in the editor, nothing says the form is out of date and clicking its row does
  not reload it.

- [`old-template-opens-as-unsaved.md`](old-template-opens-as-unsaved.md) — Opening an older template that still stores
  the removed workspace-trust setting shows "Unsaved changes" at once, with nothing on screen that differs.

- [`duplicate-cannot-keep-template-edits.md`](duplicate-cannot-keep-template-edits.md) — A user who edits a template and
  then presses Duplicate cannot keep the edits as a second template: Save overwrites the original and Discard drops the
  edits.

- [`template-saves-relative-folder.md`](template-saves-relative-folder.md) — The template editor saves a relative folder
  such as projects/app without a word, and every session started from the template is then refused.

- [`template-keeps-other-agents-model.md`](template-keeps-other-agents-model.md) — Changing a template's agent keeps the
  old agent's model with no warning; Save accepts it and later use of the template is refused.

- [`template-choice-switch-loses-values.md`](template-choice-switch-loses-values.md) — Clicking another "Runs on" or
  Approvals choice in the template editor and then clicking back silently loses the host, recipe or typed permission
  flags.

- [`template-refusal-stays-after-fix.md`](template-refusal-stays-after-fix.md) — After a refused save, the template
  editor keeps showing the reason even when the user has corrected it, until the next Save.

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

- [`template-delete-drops-unsaved-edits.md`](template-delete-drops-unsaved-edits.md) — Deleting a template with unsaved
  edits asks nothing and promises Undo, but Undo restores the last saved version and the edits are gone.

- [`folder-template-switches-to-agent-tab.md`](folder-template-switches-to-agent-tab.md) — Save as template also stores
  which launcher tab was open without listing it, so a folder-only template can hide a command and stop a sequence from
  launching.

- [`template-model-step-hides-cleared-effort.md`](template-model-step-hides-cleared-effort.md) — Applying a template
  that sets both agent and model to a filled-in form can reset the effort or permission mode without the message that
  picking the same agent by hand shows.

- [`digit-first-template-name-untypable.md`](digit-first-template-name-untypable.md) — Typing a template name such as
  `3d-viewer` in a sequence queues whatever template is on key 3; on French keyboards names starting with é, è, ç or à
  do the same, and the editor accepts such names without a word.

- [`template-editor-hides-launch-placement.md`](template-editor-hides-launch-placement.md) — A quick-launch template
  that sets no host or folder starts in the open session's project, and the editor says only that fields not shown are
  "left as is", so the agent can start in the wrong project.

- [`naming-dialog-swallows-next-template.md`](naming-dialog-swallows-next-template.md) — After a quick launch the naming
  dialog swallows the next template shortcut silently, and a template sequence typed there renames the first session to
  the keys instead of starting a second.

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

- [`lost-output-hole-unmarked.md`](lost-output-hole-unmarked.md) — After Farhelm loses part of a terminal's output, the
  lines around the hole join without a mark. The only notice is above the oldest line, up to 12,000 lines away, and
  reads as if only older output were gone.

- [`shell-tab-waits-after-host-recovers.md`](shell-tab-waits-after-host-recovers.md) — If a shell tab is opened while
  Farhelm on the host is still taking its terminal back, it stops with a message that Farhelm keeps trying, but stays
  dead until the user presses Reconnect.

- [`ended-terminal-swallows-typing.md`](ended-terminal-swallows-typing.md) — In a terminal whose agent has exited, the
  cursor still looks focused, but keys and pastes vanish without a word, and nothing in the terminal says that Restart
  continues the session.

- [`reconnecting-screen-cannot-be-read.md`](reconnecting-screen-cannot-be-read.md) — When a host is unreachable, the app
  still holds the session's screen and scrollback, but it darkens them almost to black and blocks scrolling, selecting
  and copying, so the agent's last answer cannot be reread or saved.

- [`steady-block-cursor-blinks.md`](steady-block-cursor-blinks.md) — A user whose editor or shell asks for a steady
  block cursor still sees it blink in Farhelm, and no setting stops it apart from reduced motion.

- [`undelivered-input-never-reported.md`](undelivered-input-never-reported.md) — A paste over 8 MiB, or typing and
  pastes cut short when a terminal's process loses its connection, are dropped. Farhelm words the loss, but the window
  shows only a brief reconnect card and then a normal terminal.

- [`combined-emoji-split-in-terminal.md`](combined-emoji-split-in-terminal.md) — In a terminal, a thumbs-up with a skin
  tone, a woman technologist or a flag shows as its separate parts. Joined and skin-tone emoji take four or more
  columns, so programs that count two draw the rest of the row out of line.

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

- [`shell-cd-links-wrong-file.md`](shell-cd-links-wrong-file.md) — In a shell tab after cd, relative file names are
  looked up in the session's starting folder, so hovering does nothing or a click downloads a different file with the
  same name.

- [`shift-click-range-select-fails.md`](shift-click-range-select-fails.md) — Clicking at the start of a long stretch and
  Shift-clicking at its end selects nothing in a terminal, and Shift-clicking above a selection replaces it with only
  the added part.

- [`selection-stays-over-redrawn-text.md`](selection-stays-over-redrawn-text.md) — A terminal selection marks screen
  places, so when a full-screen program redraws them the highlight sits on other text, and pressing Cmd+C replaces the
  correct copy with it.

- [`file-scheme-hyperlinks-are-dead.md`](file-scheme-hyperlinks-are-dead.md) — File names that a tool marks as file://
  hyperlinks, as ls --hyperlink does, can't be hovered or downloaded and nothing says why, although the same name
  printed plainly can.

- [`late-new-terminal-result-not-shown.md`](late-new-terminal-result-not-shown.md) — When a terminal tab takes over 20
  seconds to open, the red "still being carried out" line stays after the tab appears unshown, and a late failure goes
  only to a log.

- [`tab-past-limit-opens-unviewable.md`](tab-past-limit-opens-unviewable.md) — The 33rd shell tab of a session opens but
  cannot be viewed, the notice's advice to close one tab can be untrue, and the tab shortcuts do nothing from there.

- [`slow-failing-shell-tab-vanishes.md`](slow-failing-shell-tab-vanishes.md) — If the user's shell startup files fail
  later than 250 ms after a tab opens, the tab appears and vanishes with no message, on every try.

- [`unreadable-tab-close-advises-session-delete.md`](unreadable-tab-close-advises-session-delete.md) — Closing a shell
  tab that Farhelm has briefly lost contact with says only that deleting the session may end it, though Farhelm is
  reconnecting and closing again soon would work.

- [`shell-tab-band-misdescribes-lost-terminal.md`](shell-tab-band-misdescribes-lost-terminal.md) — The red band on a
  shell tab Farhelm cannot reach calls its helper process a "host", the word for a machine, and names restarting the
  supervisor as the remedy even where that changes nothing.

- [`tunnel-drops-localhost-site-name.md`](tunnel-drops-localhost-site-name.md) — Opening a named localhost link such as
  shop.localhost:3000 through a tunnel uses plain 127.0.0.1, so a server that picks the site by name serves the wrong
  page, unexplained.

- [`tunnel-list-starts-on-close-all.md`](tunnel-list-starts-on-close-all.md) — Clicking the tunnel button just to look
  moves the keyboard from the terminal to Close all, and the next Enter or Space closes all the session's tunnels
  without asking.

- [`repeated-tunnel-click-leaves-false-error.md`](repeated-tunnel-click-leaves-false-error.md) — Cmd-clicking a remote
  localhost link again while the first click is still opening shows a red 'Another tunnel action is already in progress'
  that stays after the page opens.

- [`host-settings-hides-tunnel-failure.md`](host-settings-hides-tunnel-failure.md) — The page where tunnels are edited
  says only to check Hosts for their status, and its header shows a green Connected while the same host is amber with
  failed tunnels everywhere else.

- [`local-links-switch-bypasses-tunnel.md`](local-links-switch-bypasses-tunnel.md) — Once local-network links from a
  remote host open without asking, an agent's localhost link opens the user's own Mac, the tunnel offer that would have
  worked is gone, and nothing says so.

- [`low-tunnel-port-never-works.md`](low-tunnel-port-never-works.md) — Farhelm accepts port 80 or 443 as a tunnel's port
  on a host, where an ordinary account normally may not open it, then retries forever with only 'Permission denied' as
  the reason.

- [`one-taken-port-stops-all-tunnels.md`](one-taken-port-stops-all-tunnels.md) — If one of a host's or recipe's tunnel
  ports is already taken there, none of its tunnels work, including ones agents were using, and the message does not say
  that the others are down.

- [`tunnels-blocked-by-own-old-connection.md`](tunnels-blocked-by-own-old-connection.md) — When the user's network
  changes, a host reconnects but its outbound tunnels can stay down for another minute or two, blamed on a port that
  Farhelm's own old connection still holds.

- [`closed-output-crashes-listings-and-desktop-licenses.md`](closed-output-crashes-listings-and-desktop-licenses.md) — A
  long agent listing (`farhelm/src/main.rs:3007`, `:3010`) or `farhelm-desktop --licenses`
  (`farhelm-desktop/src/main.rs:19`) piped into `head` ends with a Rust crash message; nothing is lost.

- [`recalled-agent-clear-runs-farhelm-clear.md`](recalled-agent-clear-runs-farhelm-clear.md) — `HistoryExit::apply`
  (`direct_agent/view.rs:1972`) drops an arrow pick when Ctrl+C saves the draft, so the agent's `/clear` recalled with
  Up runs Farhelm's (`R-F8PMQ` may accept it).
