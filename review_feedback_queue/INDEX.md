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

- [`trailing-skip-single-replace-send-screen.md`](trailing-skip-single-replace-send-screen.md) — With confirmations
  skipped, a queue acknowledgment during a held Replace can remove the only warning and let the press end the working
  session.

- [`template-reused-after-save.md`](template-reused-after-save.md) — A queued successful save reply can mask a later
  template deletion and reattach the draft to a replacement

- [`stale-lock-retry-advice.md`](stale-lock-retry-advice.md) — Linux uninstall can suggest removing a stale lock without
  checking who owns it

- [`replace-with-new-recovery.md`](replace-with-new-recovery.md) — Replace with can delete a newly refused message
  during hook setup when the original warning covered a draft. The same loss is possible while pressing Launch before
  enabling Claude.

- [`pin-unlocks-replace-draft.md`](pin-unlocks-replace-draft.md) — Pinning a session after a Replace timeout unlocks the
  draft before late deletion

- [`replace-late-refused-copy.md`](replace-late-refused-copy.md) — Replace snapshots recovery IDs too late, so a warning
  for a draft can cover a newly refused queued message.

- [`bulk-replace-late-launch-copy.md`](bulk-replace-late-launch-copy.md) — Queued bulk Replace can absorb a late launch
  recovery copy after confirmation.

- [`trailing-credential-editor-save-reads-live.md`](trailing-credential-editor-save-reads-live.md) — Saving a credential
  can submit a name or value that hasn't appeared on screen yet. On Mac, a held Save can overwrite the stored token with
  a later edit.

- [`trailing-child-wait-hides-work.md`](trailing-child-wait-hides-work.md) — Stop or Restart can interrupt an active
  main turn without asking while a child waits for permission. The rules temporarily allow this but leave the reason for
  ignoring known work unclear.

## High priority: material UX degradation

- [`cjk-punctuation-joins-printed-links.md`](cjk-punctuation-joins-printed-links.md) — `URLS` and `SENTENCE_END`
  (`farhelm-grid-model/src/links.rs`, `paths.rs`) don't know typographic quotes or the ellipsis character, so one
  directly after an address or path breaks the link.

- [`approval-hides-right-to-left-prompt.md`](approval-hides-right-to-left-prompt.md) — On a directly integrated agent's
  surface, a sentence that mixes Hebrew or Arabic with file names shows its parts in the wrong order within a row
  (`host_text.rs`, R-67S0N).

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
  same title, and neither card nor manual warns about it.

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

- [`running-turn-shows-no-stop-control.md`](running-turn-shows-no-stop-control.md) — While an Antigravity (Farhelm)
  agent works there is no button to stop the turn and normally no hint that Escape does it, and the only visible Stop
  ends the whole session.

- [`bare-slash-enter-runs-clear.md`](bare-slash-enter-runs-clear.md) — In a directly integrated agent's prompt, typing
  `/c` and pressing Enter runs `/clear` on an idle agent: the conversation is replaced, with no question and no way back
  on screen.

- [`clear-leaves-no-way-back.md`](clear-leaves-no-way-back.md) — /clear replaces a chat with an empty pane, without
  saying that a new conversation began or giving the old one's ID, which Restart with… would need to reopen it, so a
  slip or a change of mind looks like lost work.

- [`unreachable-host-blocks-reading-chat.md`](unreachable-host-blocks-reading-chat.md) — When the host becomes
  unreachable, the user can no longer scroll, select or copy answers already on screen.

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
  during a container image build or launch, Farhelm can refuse to launch, rebuild or delete the recipe for up to 15
  minutes without explaining the wait.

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

- [`retry-on-unreachable-host-shows-nothing.md`](retry-on-unreachable-host-shows-nothing.md) — Take over gives no sign
  of the connection attempts when the host has just become unreachable.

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

- [`one-failed-update-stops-all-updates.md`](one-failed-update-stops-all-updates.md) — If an automatic update fails
  after it starts, say on a nearly full disk, Farhelm stops updating for good. Later checks and Check for updates refuse
  until the user runs the installer in a terminal, although trying again would repair it.

- [`local-service-fault-hides-remote-hosts.md`](local-service-fault-hides-remote-hosts.md) — An incompatible version,
  identity problem or other startup failure of this computer's background service still keeps healthy remote hosts out
  of reach. Duplicate entries and compatible ownership refusals now let the window open.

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
  name, or `acme/widgets`, and pressing Enter replaces the chosen folder with that text before flagging it as invalid.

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

- [`late-suspend-resume-failure-shown-nowhere.md`](late-suspend-resume-failure-shown-nowhere.md) — If suspending a
  sandbox takes over 20 seconds and then fails, "Suspending…" turns back into a running session with no message in the
  list, Hosts or the bell. The sandbox keeps running and billing while the user believes it is suspended. Resume is just
  as silent.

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

- [`dead-dev-server-tunnel-fails-silently.md`](dead-dev-server-tunnel-fails-silently.md) — Opening a remote localhost
  link whose server has stopped shows a bare browser error on an unfamiliar port, while Farhelm knows nothing is
  listening there and says nothing.

- [`tunnels-up-while-target-unreachable.md`](tunnels-up-while-target-unreachable.md) — When an outbound tunnel's target
  is mistyped or not running, every connection is dropped, yet Hosts says 'Tunnels up' and the known reason goes only to
  a debug log.

- [`trailing-upload-skips-answer-pause.md`](trailing-upload-skips-answer-pause.md) — Likely, based on source inspection.
  If an upload finishes immediately after sending a message, a click or Alt-digit can answer a waiting permission
  request during the promised pause.

- [`trailing-late-adoption-false-clean.md`](trailing-late-adoption-false-clean.md) — A failed create can disappear from
  the list while its agent keeps running, so a retry can start another beside it.

- [`trailing-direct-shutdown-forgets-child.md`](trailing-direct-shutdown-forgets-child.md) — If the host later exits,
  deleting the kept session can leave its agent running.

- [`trailing-terminal-retry-drops-agent-pin.md`](trailing-terminal-retry-drops-agent-pin.md) — Retrying the same create
  can start another agent while the supervisor still knows about the first one and has been unable to end it. Delete
  then loses the first agent's process identity.

- [`trailing-mac-shutdown-leaves-agent-running.md`](trailing-mac-shutdown-leaves-agent-running.md) — A failed start can
  leave an agent running without its session on a Mac if the launcher dies just after the terminal is ready and the
  agent ignores hangup and lacks a readable marker.

- [`trailing-terminal-replay-loses-adopted-agent.md`](trailing-terminal-replay-loses-adopted-agent.md) — A failed create
  or Restart on macOS can leave an invisible running agent beside a retry if the new terminal host dies after
  identifying the running agent.

- [`trailing-host-repick-releases-folder.md`](trailing-host-repick-releases-folder.md) — Likely, based on source
  inspection. Returning to the same host through its menu can let a folder chosen on the old machine launch on a
  replacement without warning.

- [`trailing-new-form-reuses-replaced-folder.md`](trailing-new-form-reuses-replaced-folder.md) — Likely, based on source
  inspection. An untouched path from another installation can become the default on a sleeping sandbox and start work
  there if that path exists. The path is visible at Launch.

- [`trailing-ssh-secret-paste-strips-tabs.md`](trailing-ssh-secret-paste-strips-tabs.md) — Users with a tab in their
  password or key passphrase can no longer paste the correct answer into SSH sign-in. The masked field conceals the
  change.

- [`trailing-pasted-command-joins-words.md`](trailing-pasted-command-joins-words.md) — A command copied with tabs
  between arguments can run with different arguments or fail because adjacent words are joined.

- [`trailing-refused-restart-loses-creation-pin.md`](trailing-refused-restart-loses-creation-pin.md) — After Restart
  says to try again, Delete can remove the session and leave its agent running.

- [`trailing-unreported-start-skips-child-read.md`](trailing-unreported-start-skips-child-read.md) — Likely, based on
  source inspection. A failed direct start can leave an agent running without a session to stop it on an unscoped host.

- [`trailing-reconnect-shutdown-skips-child-pin.md`](trailing-reconnect-shutdown-skips-child-pin.md) — Likely, based on
  source inspection. A delayed host that recovers during cleanup can leave a failed session whose Delete cannot reach
  the agent.

- [`trailing-inherited-headless-desktop.md`](trailing-inherited-headless-desktop.md) — With GPUI_HEADLESS present, even
  empty or set to 0, a launch in a Wayland session can appear to do nothing while the desktop app stays running.

- [`trailing-terminal-retry-missing-launch-records.md`](trailing-terminal-retry-missing-launch-records.md) — After a
  launch directory read failure, a placeholder can make every retry report success for a terminal session that never
  started.

- [`trailing-sandbox-install-after-owner-change.md`](trailing-sandbox-install-after-owner-change.md) — Setup can
  overwrite an installation even after Hosts has learned that another helm manages it.

- [`trailing-option-release-sends-older-take.md`](trailing-option-release-sends-older-take.md) — A stop gesture intended
  for one recording can submit another recording the user only chose to continue.

- [`trailing-disconnected-paste-retires-recording.md`](trailing-disconnected-paste-retires-recording.md) — The host can
  have the audio while the agent gets no prompt and the user loses the bar for retrying delivery.

- [`trailing-partial-save-duration-mismatch.md`](trailing-partial-save-duration-mismatch.md) — A recording marked
  incomplete after restart can still send minutes of speech when the displayed length is only seconds. Continue uses the
  shorter local copy.

- [`trailing-gap-recovery-strands-clear.md`](trailing-gap-recovery-strands-clear.md) — After reconnecting across missing
  output, the very next clear can hang with all subsequent prompts waiting if its reply is damaged.

- [`trailing-evicted-tool-repeat-loses-edit.md`](trailing-evicted-tool-repeat-loses-edit.md) — When more than 256 steps
  overlap, a repeated start can make a permission request appear complete even though the original edit is missing.

- [`trailing-restart-answers-mismatched-request.md`](trailing-restart-answers-mismatched-request.md) — A request
  explicitly naming another conversation can be answered while Restart waits for confirmation. The subsequent error says
  nothing went to that conversation.

- [`trailing-oversized-choice-stale-details.md`](trailing-oversized-choice-stale-details.md) — A later permission prompt
  can show an earlier edit instead of the latest one the agent described if Farhelm cancelled the intervening request
  because its answers were too long or numerous.

- [`trailing-interleaved-stderr-aborts-clear.md`](trailing-interleaved-stderr-aborts-clear.md) — After reconnecting,
  Farhelm can abandon a clear because of output damaged before the agent received the request. Prompts held by the agent
  can then go to the old conversation.

- [`trailing-adoption-damaged-reply-blocks-clear.md`](trailing-adoption-damaged-reply-blocks-clear.md) — When the
  supervisor reconnects while the host has accepted a clear but has not yet written it, a damaged reply can leave the
  session waiting forever despite the new recovery.

- [`trailing-unusable-manager-passes-setup.md`](trailing-unusable-manager-passes-setup.md) — Likely, based on source
  inspection. Setup or Update can finish successfully even though the account cannot start a session.

- [`trailing-update-misses-mac-desktop.md`](trailing-update-misses-mac-desktop.md) — Farhelm can remotely install and
  restart a service on a Mac that now has the desktop app, despite the rule against doing so.

- [`trailing-uninstall-retry-allows-reinstall.md`](trailing-uninstall-retry-allows-reinstall.md) — Correcting an address
  while a retry confirmation is outstanding can let automatic updates resume after the retry is rejected, even though
  the user still wants Farhelm removed.

- [`trailing-update-owner-during-version-check.md`](trailing-update-owner-during-version-check.md) — A host that changes
  hands during a version check or automatic download can have its software replaced despite evidence that another
  Farhelm manages it.

- [`trailing-update-registers-different-supervisor.md`](trailing-update-registers-different-supervisor.md) — A host can
  end up using one Farhelm for its service and another for future connections and updates. The next update can overwrite
  an unrelated copy on PATH.

- [`trailing-update-all-expands-after-draw.md`](trailing-update-all-expands-after-draw.md) — Update all can include
  hosts that still look busy, including after a failed uninstall, or a newly listed host the user hasn't seen.

- [`trailing-failed-depth-allocation-stalls-redraw.md`](trailing-failed-depth-allocation-stalls-redraw.md) — A temporary
  shortage of video memory can leave the window unable to repaint even after memory becomes available, until a resize or
  renderer restart.

- [`quick-launch-unseen-mark.md`](quick-launch-unseen-mark.md) — Enter on Quick launch can start a different template,
  or start a session while the row still offers to mark a template.

- [`same-runtime-stale-paste-modes.md`](same-runtime-stale-paste-modes.md) — A session opened while the supervisor is
  reconnecting to its local terminal host can still show the old screen and submit a multiline paste as separate lines.

- [`failed-manager-write-next-dial.md`](failed-manager-write-next-dial.md) — A temporary database write failure can undo
  the warning that another Farhelm manages the host and make it eligible for automatic updates again.

- [`linux-skew-reboot-loop.md`](linux-skew-reboot-loop.md) — A Linux computer set up by another Farhelm can refuse to
  open again after the advised reboot, even though rebooting ends local session programs.

- [`manual-update-skips-withdrawals.md`](manual-update-skips-withdrawals.md) — A check requested just after switching
  updates off can install a release without reading an available withdrawal notice.

- [`forgotten-builder-cross-project.md`](forgotten-builder-cross-project.md) — Reusing a recipe name across projects can
  silently leave the new builder running and billing after Delete.

- [`key-warning-misses-new-build.md`](key-warning-misses-new-build.md) — A user can leave a key warning open, build
  another recipe with the old key, then save the replacement without hearing that the new snapshot too may keep costing
  money and be beyond Farhelm's reach.

- [`trailing-held-launch-press-send-changed.md`](trailing-held-launch-press-send-changed.md) — Editing a command while
  holding down Launch without can start the edited command on release without a fresh press.

- [`trailing-held-cancel-browsing-press-discard.md`](trailing-held-cancel-browsing-press-discard.md) — Releasing Cancel
  browsing can discard an unsent prompt and the rest of the setup.

- [`trailing-silent-early-ssh-exit-falsely.md`](trailing-silent-early-ssh-exit-falsely.md) — Delete can forget an older
  container while leaving it and its processes on the host if the login shell exits silently with status 1 before
  running the check.

- [`trailing-releasing-original-hold-ten-minutes.md`](trailing-releasing-original-hold-ten-minutes.md) — A recording
  that has already filled its ten minutes can still go to the agent when the user lets go, instead of waiting for a new
  Send.

- [`trailing-delayed-microphone-preference-reply-start.md`](trailing-delayed-microphone-preference-reply-start.md) —
  Choose a microphone on an interrupted recording, then Continue and cancel before that choice finishes saving. Farhelm
  can turn the microphone back on hands-free after cancellation.

- [`trailing-queue-include-file-finished-uploading.md`](trailing-queue-include-file-finished-uploading.md) — Pressing
  Queue while an upload is pending can send a different message when the mouse comes up, including files or dictated
  text added after the press.

- [`trailing-ctrl-silently-misses-running-turn.md`](trailing-ctrl-silently-misses-running-turn.md) — During a running
  Codex turn, pressing Ctrl+C just after sending a message can leave work running while the app acts as though it asked
  the turn to stop.

- [`trailing-retained-named-create-open-conversation.md`](trailing-retained-named-create-open-conversation.md) — After a
  failed launch leaves a Codex host behind, another session can resume the same chat. Recovering the first launch can
  then put two agents on that conversation.

- [`trailing-replay-let-older-command-progress.md`](trailing-replay-let-older-command-progress.md) — After reconnecting,
  a background command can make Farhelm think the agent read a new message. If the agent then exits, the user misses the
  delivery warning and the separate recoverable copy.

- [`trailing-quit-directs-users-deleted-source.md`](trailing-quit-directs-users-deleted-source.md) — After dismissing a
  failed launch notice and deleting the original session, users can keep getting an exit warning whose recovery
  instructions cannot retrieve their writing.

- [`trailing-pasting-prompt-panic-added-caret.md`](trailing-pasting-prompt-panic-added-caret.md) — The desktop can quit
  during an ordinary paste in a launcher or template prompt with multiple cursors.

- [`trailing-deferred-replay-abandons-clear-hide.md`](trailing-deferred-replay-abandons-clear-hide.md) — A later host
  loss might suppress the last chat ID after an interrupted clear.

- [`trailing-earlier-host-displace-newer-unsaved.md`](trailing-earlier-host-displace-newer-unsaved.md) — After
  overlapping recovery failures a plain restart might resume an older chat without offering a choice.

- [`trailing-failed-named-restart-let-plain.md`](trailing-failed-named-restart-let-plain.md) — If a chat reports its new
  conversation while a named restart is starting, and that restart fails to open a conversation, plain Restart can
  silently resume the older saved one.

- [`save-as-template-ignores-later-edits.md`](save-as-template-ignores-later-edits.md) — With Save as template open the
  launcher can still be edited, but the panel keeps the old values: choosing the recipe it asks for changes nothing, and
  Save stores the earlier choices (`templates/save.rs:36`).

- [`failed-session-refresh-looks-healthy.md`](failed-session-refresh-looks-healthy.md) — A connected host can show
  outdated sessions without warning in the sidebar when the list fails to refresh.

- [`codex-permission-echo.md`](codex-permission-echo.md) — Ignoring a Codex echo can lose Restart eligibility, prompt
  receipt and a simultaneous model confirmation

- [`trailing-claude-escape-wrong-work.md`](trailing-claude-escape-wrong-work.md) — Claude can start work on a background
  notification while a prompt waits for pickup. The pane attributes that work to the prompt and Escape can stop the
  wrong turn.

- [`trailing-claude-reset-stale-input.md`](trailing-claude-reset-stale-input.md) — After Claude switches conversations,
  Farhelm can still forward a prompt or Clear meant for the old chat. Whether the SDK acts on it in the new chat is
  unknown.

- [`trailing-claude-interrupt-next-turn.md`](trailing-claude-interrupt-next-turn.md) — Escape can arrive after the
  displayed turn has ended and stop Claude's next independent reply.

- [`trailing-clear-overdue-adoption.md`](trailing-clear-overdue-adoption.md) — If the supervisor stops before forwarding
  Clear and returns over a minute later, Claude never receives the command. The session waits forever for its answer and
  loses its Restart target.

- [`trailing-compact-stop-second-pass.md`](trailing-compact-stop-second-pass.md) — A user can press Stop while Codex is
  still compacting and get no interruption, potentially waiting until the half-hour timeout.

- [`trailing-compact-adoption-rpc-id.md`](trailing-compact-adoption-rpc-id.md) — If another turn starts before an
  inherited Compact write settles, a second supervisor takeover may fail to reopen the chat.

- [`trailing-compact-gap-stop-target.md`](trailing-compact-gap-stop-target.md) — After losing the start of a turn during
  Compact, Farhelm can recover that Codex is working but give the user no way to interrupt that work from the editor.

## Other: correctness, diagnostics, cleanup, or convenience

- [`two-long-paths-joined-as-one.md`](two-long-paths-joined-as-one.md) — `path_links`
  (`farhelm-grid-model/src/paths.rs`) counts several absolute paths that each take two lines as a chain of cuts, so none
  of them links (`R-1TGWM`).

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
  first answer says "0 checkouts · Size unknown" in its header (`trash/dialog.rs`, `render`) and not that hosts are
  still being checked, so it reads as empty.

- [`wheel-dead-on-disconnected-terminal.md`](wheel-dead-on-disconnected-terminal.md) — `AttachedTerminal::press`
  (`terminal/attached.rs`) gives a drag to a program that can't hear it when the program had mouse reporting on and the
  terminal is not live, so the kept text can't be selected, and the notice's advice can't work.

- [`pointer-motion-counts-as-typing.md`](pointer-motion-counts-as-typing.md) — Scrolling an agent that takes the wheel,
  or clicking in it, while a dictated prompt uploads goes through `send_user` (`terminal/attached.rs`), so the prompt is
  pasted without Enter.

- [`double-click-opens-link-twice.md`](double-click-opens-link-twice.md) — `pressed` (`direct_agent/links.rs`) takes no
  click count, so a double-click on a web address in a transcript opens it twice, and one on a file can save it twice.

- [`automatic-update-logs-host-error-text.md`](automatic-update-logs-host-error-text.md) — `refused`
  (`provisioning/automatic.rs:412`) logs a failed update plan with the SSH or host error text in it, which R-H3RQE may
  forbid; no route for a sign-in answer was found (R-9AFPY).

- [`goose-conversations-call-uninstalled-farhelm.md`](goose-conversations-call-uninstalled-farhelm.md) — Goose saves
  Farhelm's reporter command with the conversation (`agent_kind/goose.rs:161`), so a manual resume after an uninstall
  still tries to run `farhelm`, and uninstall doesn't say so (`R-4XC14`; what Goose shows is unverified).

- [`update-check-unanswered-as-run-stops.md`](update-check-unanswered-as-run-stops.md) — An update check that joins a
  background check or download as it stops after automatic updates were turned off can get no answer and start no new
  check.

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

- [`tensorlake-page-claims-live-updates.md`](tensorlake-page-claims-live-updates.md) — `has_live_choices`
  (`settings/frame.rs:156`) makes the Tensorlake heading promise live changes from the command line or an agent; the
  page reads its values once, and no such command was found (R-A39SS covers preferences only).

- [`model-search-says-no-match-after-failed-list.md`](model-search-says-no-match-after-failed-list.md) — `empty_message`
  (`launcher/search.rs:970`) answers a model search with "No model matches" also when the model list could not be loaded
  (R-PZ31S).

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

- [`reset-choices-rule-omits-restart-with.md`](reset-choices-rule-omits-restart-with.md) — R-QGM1Z
  (`CONTRACT/launch-agent-options.md:104`) says that Reset choices returns to remembered values, but in Restart with it
  restores the session's own settings (`launcher/draft.rs:1001`), as its help says.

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

- [`quick-second-question-not-announced.md`](quick-second-question-not-announced.md) — If the user answers an agent's
  question and leaves, and the agent asks again within about two seconds, Farhelm sees one long wait: no bell rings and
  no phone alert is sent for the second question.

- [`failed-turn-looks-finished.md`](failed-turn-looks-finished.md) — When an Antigravity (Farhelm) turn fails, for
  example on a quota limit, its row goes to Idle and rings the finished sound like a completed one; only the transcript
  says that it failed.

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

- [`menu-lists-settings-agent-lacks.md`](menu-lists-settings-agent-lacks.md) — The slash menu always lists `/model` and
  `/effort`; for an agent or model without that setting, picking one only then says that it doesn't exist.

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

- [`slipped-click-copies-whole-paragraph.md`](slipped-click-copies-whole-paragraph.md) — A slipped click on a tool call
  can still replace the clipboard with selected characters or a whole work summary and leave the row closed.

- [`new-lines-button-undercounts-output.md`](new-lines-button-undercounts-output.md) — A reader who scrolled up in an
  agent's conversation is told `1 new line` when a whole paragraph has arrived.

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
  drops them and their sessions from the list. The question says remote sessions stay on their hosts but doesn't name
  the hosts that will leave or explain that their agents keep running.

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
  'Cleanup from an earlier build is unfinished' stays on the recipe for as long as any older container uses the old
  image, though nothing is wrong and nothing can be done.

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

- [`uninstalled-podman-blocks-recipe-delete.md`](uninstalled-podman-blocks-recipe-delete.md) — If the user has
  uninstalled Podman on a machine, deleting a recipe fails with 'could not find Podman on this host', removing the host
  is refused too, and nothing says to reinstall it.

- [`leftover-heading-says-not-this-helm.md`](leftover-heading-says-not-this-helm.md) — The heading 'Containers not on
  this helm' promises other installations' containers, but the list holds only this Farhelm's own, so after moving to a
  new machine it says 'None found' while the old containers keep running.

- [`leftover-cleanup-message-never-clears.md`](leftover-cleanup-message-never-clears.md) — When a leftover container's
  Delete takes longer than 20 seconds and then finishes, Settings, Containers keeps listing the container until the user
  presses Refresh.

- [`leftover-container-delete-speaks-of-host.md`](leftover-container-delete-speaks-of-host.md) — A second Delete of a
  leftover container in Settings while the first is running says 'This host is busy with another operation', though the
  user deleted a container.

- [`endpoint-example-means-remote-host.md`](endpoint-example-means-remote-host.md) — An SSH host's base URL field
  suggests http://127.0.0.1:8080 without saying it is opened from the remote host, so a proxy on the user's own computer
  cannot be reached.

- [`saved-secret-cannot-be-checked.md`](saved-secret-cannot-be-checked.md) — The credential, Tensorlake key and ntfy
  token fields show only dots with no Show button, so a wrong paste is noticed only when an agent fails; the SSH sign-in
  box has one.

- [`credential-warning-words-mislead.md`](credential-warning-words-mislead.md) — Host warnings such as 'Claude recipe
  credential cleanup is pending', 'managed launch credentials' and 'SSH timeout' name neither the user's choice nor what
  to do.

- [`extra-step-flagged-as-undelivered-credentials.md`](extra-step-flagged-as-undelivered-credentials.md) — A sandbox or
  container is flagged 'Credentials not delivered' when only Claude's first-run setting, Git helper setup or cleanup of
  old temporary copies failed. The first can happen even with no credentials selected.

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

- [`download-has-no-progress-or-cancel.md`](download-has-no-progress-or-cancel.md) — "Copying…" names no file, and a
  file read for a copy or download can wait indefinitely on a stalled network mount.

- [`uploaded-path-joins-typed-word.md`](uploaded-path-joins-typed-word.md) — Farhelm types an attached file's path with
  a space after it but none before, so "look at" becomes "look at/home/…", and a slow upload can land in the middle of a
  word.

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

- [`adopt-breaks-templates-and-recents.md`](adopt-breaks-templates-and-recents.md) — After Adopt, templates for sessions
  directly on the host are refused with "names an install no host here has", although the same host is listed and
  connected. Its recent folders and setups are gone too. Neither effect was disclosed.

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

- [`cloned-machine-called-same-machine.md`](cloned-machine-called-same-machine.md) — People who cloned a disk need a way
  to keep both machines usable when they share a Farhelm ID.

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

- [`declined-update-sign-in-reported-failed.md`](declined-update-sign-in-reported-failed.md) — An automatic update's SSH
  question doesn't say what started it. Cancelling it or letting it expire produces an update failure warning.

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

- [`launch-refusal-line-outlives-launch.md`](launch-refusal-line-outlives-launch.md) — Hosts can still say a session is
  launching after it has finished if the launch prevented Retry, Adopt or Uninstall.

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

- [`suspend-question-hides-what-it-found.md`](suspend-question-hides-what-it-found.md) — Suspend lists known sessions
  without saying which are working or whether the check failed.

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

- [`slow-launch-warning-outlives-success.md`](slow-launch-warning-outlives-success.md) — When a session starts after the
  app's 20-second wait, the launcher or its banner goes on saying that the start timed out, the session is not opened,
  and Launch stays ready, which invites a second agent in the same folder.

- [`checkout-refusal-blames-folder-path.md`](checkout-refusal-blames-folder-path.md) — With a new GitHub checkout, a
  launch refused for a removed custom agent opens with "managed checkout was not accepted" and ends with advice to
  review the folder path, which is fine, so pressing Launch again fails the same way.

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

- [`save-as-template-misreports-broken-flags.md`](save-as-template-misreports-broken-flags.md) — With an unclosed quote
  in the custom permission flags, Save as template lists just 'Custom' and then refuses with 'Custom permissions need
  permission flags', although flags were typed (`templates/apply.rs:123`).

- [`save-as-template-omits-unpicked-repository.md`](save-as-template-omits-unpicked-repository.md) — If a repository is
  typed but not picked from the list, Save as template shows no Destination row and doesn't say why, so the saved
  template lacks the repository (`templates/save.rs:98`).

- [`restart-with-refuses-updated-agent-settings.md`](restart-with-refuses-updated-agent-settings.md) — After a custom
  agent's command or a folder-trust switch changes in Settings, Restart with is the documented way to apply it, but it
  refuses with 'Change a setting before restarting' (`launcher/request.rs:472`).

- [`launch-refused-while-host-resumes.md`](launch-refused-while-host-resumes.md) — If the user has already pressed
  Resume on a sandbox or container and then opens New, Launch is refused with "Choose a connected host before
  launching", as if the host were unusable, although it will be connected soon.

- [`browse-narrow-advice-does-not-work.md`](browse-narrow-advice-does-not-work.md) — In a folder with more than 200
  subfolders or 1,024 entries, Browse leaves folders out. It says only part of the folder was checked or shown, but the
  only way to reach a missing folder is to type its full path.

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
  `https://github.com/acme/widgets` or a `git@` address into the launcher preselects 'Use this path'. The address
  replaces the folder and triggers a warning. Adding `gh:` before the address finds nothing.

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
  drops during a Stop, Rename or Delete, the session omits that the action may have happened. A request that never went
  out, including Restart, still needs an explanation.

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
  ended session's terminal can no longer be read, the app's single and marked replacements start a new session before
  discovering that the old one cannot be removed, so both remain and every further press adds another.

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

- [`late-recipe-delete-failure-never-shown.md`](late-recipe-delete-failure-never-shown.md) — After a slow recipe
  deletion fails, the screen still says cleanup is running. Repeated slow checks can hide the reason or the offer to
  forget resources on every retry.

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
  created a new session but couldn't remove the old one. Even a delayed exclusion can erase the earlier failure.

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

- [`first-connection-says-not-responding.md`](first-connection-says-not-responding.md) — Farhelm can say a healthy host
  isn't responding during the first connection, or while reconnecting after the host has already answered.

- [`outdated-host-card-advises-manual-update.md`](outdated-host-card-advises-manual-update.md) — The card for a session
  on a host with an older Farhelm still suggests Update while an automatic update is running.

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

- [`stop-refusal-advises-reloading-window.md`](stop-refusal-advises-reloading-window.md) — When an agent starts again,
  Stop refers to “a display with an ended agent” instead of explaining what changed since the user chose Stop.

- [`ended-session-delete-asks-delete-anyway.md`](ended-session-delete-asks-delete-anyway.md) — The question for deleting
  a session whose agent has ended warns about background jobs, but does not say that the session can no longer be
  restarted, or what happens to the user's files.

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

- [`failed-stop-leaves-tabs-open-silently.md`](failed-stop-leaves-tabs-open-silently.md) — The user confirms "Stop the
  agent and close 2 terminal tabs?". If the agent's cleanup cannot be confirmed, Farhelm does not try the tabs, and the
  error speaks only of the agent.

- [`terminal-process-errors-look-like-host.md`](terminal-process-errors-look-like-host.md) — When a session's terminal
  process is stuck, Delete, a failed create and tab actions answer about a "terminal host" at a socket path, or a tab or
  session by raw id, and advise trying again, which cannot help.

- [`stop-refusal-calls-terminal-unavailable-host.md`](stop-refusal-calls-terminal-unavailable-host.md) — If Farhelm lost
  its hold on a terminal, Stop and Restart fail with "the terminal host is unavailable: ...". The text does not say that
  nothing was stopped, whether waiting helps, or what else would end the agent.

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

- [`template-choice-switch-loses-values.md`](template-choice-switch-loses-values.md) — Clicking another "Runs on" or
  Approvals choice in the template editor and then clicking back silently loses the host, recipe or typed permission
  flags.

- [`template-refusal-stays-after-fix.md`](template-refusal-stays-after-fix.md) — After a refused save, the template
  editor keeps showing the reason even when the user has corrected it, until the next Save.

- [`base-name-help-promises-numbering.md`](base-name-help-promises-numbering.md) — Template help says a base name adds
  -2, -3 and so on when taken, but with an ordinary folder it never does, so sessions share one name.

- [`custom-agent-model-hint-contradicts-refusal.md`](custom-agent-model-hint-contradicts-refusal.md) — For a custom
  agent, the template editor's Model hint mentions only spaces, then the field refuses ordinary ones such as gpt-5.1.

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
  composed with an input method, or typed with Option on a Mac, is dropped without a word, and a Mac accent key adds a
  bare accent, so some template names cannot be typed.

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

- [`undelivered-input-never-reported.md`](undelivered-input-never-reported.md) — A supervisor that stops before it can
  report a terminal input failure leaves the window without delivery evidence.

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

- [`tab-past-limit-opens-unviewable.md`](tab-past-limit-opens-unviewable.md) — The 33rd shell tab of a session opens but
  cannot be viewed, the notice's advice to close one tab can be untrue, and the tab shortcuts do nothing from there.

- [`slow-failing-shell-tab-vanishes.md`](slow-failing-shell-tab-vanishes.md) — If the user's shell startup files fail
  later than 250 ms after a tab opens, the tab appears and vanishes with no message, on every try.

- [`shell-tab-band-misdescribes-lost-terminal.md`](shell-tab-band-misdescribes-lost-terminal.md) — Launch, Restart and
  opening a new tab can expose internal terminal errors.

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

- [`trailing-approval-pause-test-clock.md`](trailing-approval-pause-test-clock.md) — A regression that extends the
  answer delay every time someone types could pass the test intended to catch it.

- [`trailing-adoption-cancellation-history-test.md`](trailing-adoption-cancellation-history-test.md) — A lost or
  duplicated tool cancellation on the next supervisor restart could go unnoticed by the regression test.

- [`trailing-moving-answer-key-before-pause.md`](trailing-moving-answer-key-before-pause.md) — When the layout changes
  with an answer focused, Enter or Space can still answer immediately despite the promised pause.

- [`trailing-claude-restart-clipped-conditions.md`](trailing-claude-restart-clipped-conditions.md) — Likely, based on
  source inspection. In a narrow pane, the explanation of when a restart runs the start command can end mid-sentence and
  the count of unseen lines can disappear.

- [`trailing-refusal-lost-after-card-resize.md`](trailing-refusal-lost-after-card-resize.md) — When a request gets a
  refusal while another card is open, returning to it can leave the reason below the visible area without the user
  scrolling away.

- [`trailing-approval-wrap-synthetic-font.md`](trailing-approval-wrap-synthetic-font.md) — The test for a narrow window
  moving the answers depends on simulated font widths. It cannot establish that this launch heading actually wraps with
  real fonts.

- [`trailing-approval-reveal-height-contract.md`](trailing-approval-reveal-height-contract.md) — The summary promises to
  show why an answer failed even where the detailed rule prevents scrolling to the reason. Whether the supported window
  sizes expose this is unclear.

- [`trailing-retina-answer-movement.md`](trailing-retina-answer-movement.md) — A small resize can move the buttons
  without restarting the promised 700 ms wait.

- [`trailing-guest-setup-umask.md`](trailing-guest-setup-umask.md) — A developer using a shared-group umask gets a false
  failure testing the guest setup.

- [`trailing-native-checkpoint-after-inference-loss.md`](trailing-native-checkpoint-after-inference-loss.md) — The
  native tester can start more work on a pair already known to have lost its inference connection.

- [`trailing-lease-test-single-tunnel.md`](trailing-lease-test-single-tunnel.md) — A regression that keeps a pair ready
  after only its Linux connection dies would pass the advertised test.

- [`trailing-catalog-redirect-retries.md`](trailing-catalog-redirect-retries.md) — An incorrectly routed catalog request
  is retried and reported as a generic catalog failure. A subsequent success can hide the first redirect.

- [`trailing-question-idle-after-history-arrow.md`](trailing-question-idle-after-history-arrow.md) — A new question can
  take the next arrow key immediately after you finish browsing prompt history or try to recall a file-only entry.

- [`trailing-history-dictation-hidden-draft.md`](trailing-history-dictation-hidden-draft.md) — While the user composes
  text with an input method on a recalled message, a finishing recording can add unexpected words to their original
  draft and omit the promised explanation.

- [`trailing-retracted-history-skips-entry.md`](trailing-retracted-history-skips-entry.md) — Walking backwards through
  messages can skip one that is still available.

- [`trailing-file-only-recovery-note.md`](trailing-file-only-recovery-note.md) — After an agent closes, the only warning
  for two file-only messages can say “2 prompts came back with no text, only 2 files.” Neither file came back.

- [`trailing-steady-caret-test-alpha.md`](trailing-steady-caret-test-alpha.md) — The test would miss a prompt caret that
  flickers over text because its left edge is partially transparent.

- [`trailing-synthetic-link-wrap-tests.md`](trailing-synthetic-link-wrap-tests.md) — The tests verify the hover behavior
  over a long address laid out with fake character widths. They do not establish the same overlap with the desktop font.

- [`trailing-rtl-draft-block-caret.md`](trailing-rtl-draft-block-caret.md) — While typing a right-to-left prompt the
  green block obscures the letter just entered.

- [`trailing-drawer-link-same-pixel.md`](trailing-drawer-link-same-pixel.md) — Moving away and returning to the same
  spot can leave a newly revealed address ignoring clicks until another movement inside the row.

- [`trailing-unreported-model-shown-active.md`](trailing-unreported-model-shown-active.md) — Users can see a model or
  effort the agent offered but never said it was using.

- [`trailing-clear-refused-model-display.md`](trailing-clear-refused-model-display.md) — A user can read a warning that
  the agent refused a model change yet see that very model beside the new draft.

- [`trailing-resize-link-test-noop.md`](trailing-resize-link-test-noop.md) — The test can miss a link that stops opening
  after the pane narrows or widens again.

- [`trailing-caret-test-extra-draw.md`](trailing-caret-test-extra-draw.md) — A regression that briefly shows the block
  at the previous typing position could pass the same-frame tests.

- [`trailing-setting-width-synthetic-font.md`](trailing-setting-width-synthetic-font.md) — The check for keeping shorter
  settings readable beside a long model name cannot catch clipping specific to the app’s real fonts.

- [`trailing-elapsed-layout-test-no-clock.md`](trailing-elapsed-layout-test-no-clock.md) — A layout jump when a slow
  tool first gets its own clock could pass the new test.

- [`trailing-between-turn-ready-test.md`](trailing-between-turn-ready-test.md) — A regression that leaves a waiting
  question looking idle or unnamed could pass the new test.

- [`trailing-escape-stop-nonempty-draft.md`](trailing-escape-stop-nonempty-draft.md) — When the command menu is open but
  hidden, the hint can say Escape cancels the current turn even though the first press closes the menu and leaves the
  agent running.

- [`trailing-blank-setting-id.md`](trailing-blank-setting-id.md) — A reported setting can appear as just Model, with no
  readable value beside it or in its accessible name.

- [`trailing-open-form-stale-menu-hint.md`](trailing-open-form-stale-menu-hint.md) — Opening a waiting question by
  keyboard can draw the command shortcuts under it even though the editor has given up the keys.

- [`trailing-tall-question-hides-transcript.md`](trailing-tall-question-hides-transcript.md) — Likely, based on source
  inspection. With large text and a long form the conversation the user needs to answer can disappear entirely.

- [`trailing-dropped-export-write-comment.md`](trailing-dropped-export-write-comment.md) — A reset after the file writer
  starts can still leave a complete export. The comment says it writes nothing.

- [`trailing-export-task-ownership.md`](trailing-export-task-ownership.md) — The rules give conflicting instructions for
  how long a running export or inspection should remain attached to Settings.

- [`trailing-spoken-dismiss-test.md`](trailing-spoken-dismiss-test.md) — The screen reader test would still pass if only
  one of three notices offered Dismiss.

- [`trailing-two-panel-transfer-test.md`](trailing-two-panel-transfer-test.md) — Tests for reopening Settings would miss
  an export going to the old destination if the transfer starts at the right time.

- [`trailing-import-close-switch-refusal.md`](trailing-import-close-switch-refusal.md) — If a user changes a Tensorlake
  switch while the file picker is open, closes Settings, chooses a file and closes again, Settings can disappear without
  showing that the change failed.

- [`trailing-mac-close-confirmation-help.md`](trailing-mac-close-confirmation-help.md) — On a Mac, closing a shell tab
  can leave you expecting the next Command-W to ask before deleting the session. Another click or key press can already
  have ended that protection.

- [`trailing-credential-edits-during-delete.md`](trailing-credential-edits-during-delete.md) — The token field still
  invites a replacement paste after confirming Delete. Text entered during the wait disappears when deletion succeeds.

- [`trailing-marked-restart-keyboard-focus.md`](trailing-marked-restart-keyboard-focus.md) — Pressing Enter on
  Restart/Replace from the marked menu can put the keyboard back in the session instead of on the marked count.

- [`trailing-bulk-restart-bidi-title.md`](trailing-bulk-restart-bidi-title.md) — A Hebrew title distinguishing two
  filenames can show the filenames in the opposite order when the user checks which session is being replaced.

- [`trailing-queued-restart-suspended-host.md`](trailing-queued-restart-suspended-host.md) — A later marked session can
  get a doomed request even after Farhelm knows its host is suspended. It loses the explanation to resume the host
  first.

- [`trailing-credential-delete-early-dismiss.md`](trailing-credential-delete-early-dismiss.md) — A refused deletion
  returns to the editor. Retrying requires opening the question again.

- [`trailing-claude-mixed-resume-promise.md`](trailing-claude-mixed-resume-promise.md) — A user confirming a batch can
  be told their conversation will resume when Farhelm may instead clear its saved ID and start over.

- [`trailing-leftover-list-first-failure.md`](trailing-leftover-list-first-failure.md) — Settings can name the wrong
  host to fix first, or wait 20 seconds and show only a timeout even though another host already returned an error.

- [`trailing-container-delete-refresh-focus.md`](trailing-container-delete-refresh-focus.md) — A keyboard user who
  confirms while the list changes can lose their place in Settings instead of returning to Refresh.

- [`trailing-stale-ready-after-refresh.md`](trailing-stale-ready-after-refresh.md) — After saving a package edit, the
  launcher can show the old Ready line with no indication that this launch still uses the previous software. Reverting
  an edit can likewise leave unnecessary Rebuild advice.

- [`trailing-running-without-supervisor-retry.md`](trailing-running-without-supervisor-retry.md) — A container can start
  successfully, run while its supervisor is unavailable, and stop again. Farhelm skips the next automatic start and can
  still show a failure from the earlier stop.

- [`trailing-uninstall-refusal-contract.md`](trailing-uninstall-refusal-contract.md) — The two contracts give different
  expectations for what Uninstall checks and tells the user when an incompatible host still holds containers.

- [`trailing-leftover-summary-coverage.md`](trailing-leftover-summary-coverage.md) — A reader following the summary
  could show None found alongside the name of a skipped host, or name the wrong failure when two hosts fail.

- [`trailing-stale-skipped-host-alias.md`](trailing-stale-skipped-host-alias.md) — The host row can show a newly
  approved alias while the leftover warning still names its old destination. The user cannot match the warning to the
  current list until Refresh.

- [`trailing-rebuild-test-clears-failure.md`](trailing-rebuild-test-clears-failure.md) — The test can pass if users
  cannot retry a failed first image build after the container host recovers.

- [`trailing-package-order-protocol-summary.md`](trailing-package-order-protocol-summary.md) — Following just the
  protocol summary could make the app recommend rebuilding an unchanged image after the user rearranges two package
  names. The current code handles this correctly.

- [`trailing-image-cleanup-error-test.md`](trailing-image-cleanup-error-test.md) — The test can pass even if cleanup
  hides why the second image was left on the host.

- [`trailing-paused-container-auto-unpause.md`](trailing-paused-container-auto-unpause.md) — A container started and
  then paused elsewhere while Farhelm is processing an older stopped result can resume without the user requesting it.

- [`trailing-podman-start-error-delayed.md`](trailing-podman-start-error-delayed.md) — After an automatic start fails
  and subsequent checks get no answer, the user sees only a connection error. The actual start failure and Resume option
  may never appear.

- [`trailing-removed-host-resume-guidance.md`](trailing-removed-host-resume-guidance.md) — If Podman starts the
  container but its first process exits immediately, the failed launch can recommend Resume after Farhelm has deleted
  the container.

- [`trailing-bridge-feature-guidance.md`](trailing-bridge-feature-guidance.md) — Following the developer build error can
  still leave the automation bridge unable to compile.

- [`trailing-random-subtree-list-caches.md`](trailing-random-subtree-list-caches.md) — A long-running GPUI test or
  benchmark that replaces nodes can keep growing memory even with a fixed number of live nodes.

- [`trailing-single-line-paste-summary.md`](trailing-single-line-paste-summary.md) — The clipboard rule now describes
  the extra space on a paste from another Wayland app, but leaves readers to infer why Farhelm keeps that exception.

- [`trailing-random-click-handler-count.md`](trailing-random-click-handler-count.md) — The random tree reports handlers
  it never installs. This affects vendor test metrics and snapshot counts, with no impact established for desktop users.

- [`trailing-cached-children-id-churn.md`](trailing-cached-children-id-churn.md) — The test can pass without changing
  IDs in entire cached subtrees, missing the invalidations it aims to exercise.

- [`trailing-uniform-list-snapshot-offset.md`](trailing-uniform-list-snapshot-offset.md) — A short list that grows can
  appear at different positions in the two vendor test windows even when layout caching is correct.

- [`trailing-layout-cache-hit-area.md`](trailing-layout-cache-hit-area.md) — The vendor test can pass with different
  pointer targets in the two windows.

- [`trailing-inherited-text-noop.md`](trailing-inherited-text-noop.md) — A vendor test or benchmark asking for one
  inherited text change can exercise no style invalidation at all or several changes together.

- [`trailing-spawn-test-wait-notice.md`](trailing-spawn-test-wait-notice.md) — On a slow test machine the CLI can behave
  exactly as promised yet fail the new test for ignoring --parent.

- [`trailing-spawn-parent-lone-dash.md`](trailing-spawn-parent-lone-dash.md) — The written compatibility rule would
  reject an old spelling that the CLI still accepts and ignores.

- [`trailing-rollback-test-live-host.md`](trailing-rollback-test-live-host.md) — The test can miss an abandoned host
  even if all its checks pass.

- [`trailing-lost-delete-scope-test.md`](trailing-lost-delete-scope-test.md) — A regression could remove the only
  identifier for manual cleanup without failing the test.

- [`trailing-shutdown-test-encoder-race.md`](trailing-shutdown-test-encoder-race.md) — Likely, based on source
  inspection. The test may fail because shutdown won the race, or pass on a slow machine without blocking an encode.

- [`trailing-spawn-retry-replay-summary.md`](trailing-spawn-retry-replay-summary.md) — A reader could treat a failed
  spawn as successful just because a session exists.

- [`trailing-unconfirmed-sweep-contract.md`](trailing-unconfirmed-sweep-contract.md) — Following this rule could make a
  retry return a permanent failure when it should reconcile a potentially live session.

- [`trailing-direct-error-run-id.md`](trailing-direct-error-run-id.md) — A consumer expecting an ID on every failed
  direct session would reject valid rows.

- [`trailing-rollback-skips-sweep-after-read-failure.md`](trailing-rollback-skips-sweep-after-read-failure.md) — A
  failed launch can leave avoidable survivors even when the scope manager is available.

- [`trailing-failed-create-shell-hangup.md`](trailing-failed-create-shell-hangup.md) — A failed Bash or Zsh start can
  escalate to a forced kill without first giving the shell its usual hangup.

- [`trailing-rollback-adoption-wait-summary.md`](trailing-rollback-adoption-wait-summary.md) — Someone following the
  short rule can abandon a still-starting agent that the full rule requires waiting for.

- [`trailing-late-adoption-test-skips-wait.md`](trailing-late-adoption-test-skips-wait.md) — The regression test can
  miss a change that leaves an agent running after creation fails.

- [`trailing-scope-test-daemon-hangup.md`](trailing-scope-test-daemon-hangup.md) — Likely, based on source inspection.
  The cleanup test can fail before reaching the Delete it is supposed to check.

- [`trailing-status-manifest-surviving-agent.md`](trailing-status-manifest-surviving-agent.md) — Future changes to how
  leftover agents are shown can miss the code that decides when the app treats them as ended.

- [`trailing-staged-copy-test-case-alias.md`](trailing-staged-copy-test-case-alias.md) — On a case-insensitive volume,
  this test can pass without checking that one sweep deletes multiple matching copies.

- [`trailing-github-setup-retry-count.md`](trailing-github-setup-retry-count.md) — A retry that runs GitHub setup twice
  on the host could pass the test intended to catch it.

- [`trailing-migration-launch-stamp-only.md`](trailing-migration-launch-stamp-only.md) — The upgrade check could miss a
  regression that skips refreshing a host after an interrupted GitHub delivery.

- [`trailing-checkout-login-fetch-assertion.md`](trailing-checkout-login-fetch-assertion.md) — The checkout test can
  miss a wrong GitHub login on the first fetch, which a private repository would need to succeed.

- [`trailing-tensorlake-upload-test.md`](trailing-tensorlake-upload-test.md) — Tests could report GitHub delivery before
  attachment even if the file upload were skipped or sent to the wrong machine.

- [`trailing-newer-lease-summary.md`](trailing-newer-lease-summary.md) — The summary can still suggest that cleanup
  continues if a newer lease is live. The exception concerns only whether to report failure.

- [`trailing-terminal-git-login-save.md`](trailing-terminal-git-login-save.md) — Someone choosing a GitHub login for an
  open terminal can see a successful delivery, retry Git there and still get the old behavior. The page gives no
  indication to open a new tab or restart the session.

- [`trailing-migration-null-key-conflict.md`](trailing-migration-null-key-conflict.md) — Implementing the written
  upgrade rule literally would fail the new migration test. There is no demonstrated change to users’ selections.

- [`trailing-staged-copy-whole-name-check.md`](trailing-staged-copy-whole-name-check.md) — The cleanup rule can classify
  more filenames as Farhelm copies than the product allows. No ordinary case of unrelated file loss was established.

- [`trailing-staged-file-module-boundary.md`](trailing-staged-file-module-boundary.md) — Likely, based on source
  inspection. No observed runtime impact. The shared crate gained a standalone cleanup operation used only by the
  supervisor.

- [`trailing-supervisor-takeover-comment.md`](trailing-supervisor-takeover-comment.md) — No runtime impact. A supervisor
  comment duplicates a guarantee maintained by the helm.

- [`trailing-takeover-test-stale-owner.md`](trailing-takeover-test-stale-owner.md) — The test can pass even if the first
  connection takes over before recording cleanup. This weakens regression coverage without establishing a runtime
  defect.

- [`trailing-replacement-read-failure-skips-cleanup.md`](trailing-replacement-read-failure-skips-cleanup.md) — A failed
  replacement can leave jobs behind even though Farhelm could still ask the manager to stop them.

- [`trailing-archive-retry-destination.md`](trailing-archive-retry-destination.md) — If the trash name already exists
  and the next name cannot be recorded, Delete can point the user at the other checkout as a possible location of their
  own. Copy path can also point at a name never tried.

- [`trailing-stop-loses-earlier-containers.md`](trailing-stop-loses-earlier-containers.md) — When the agent and a tab
  both have containers that may still run, the warning after Stop can omit the agent’s container entirely.

- [`trailing-tab-open-drops-child.md`](trailing-tab-open-drops-child.md) — On a Mac a failed tab open can leave the
  shell’s foreground program running with no tab to stop it, even though Farhelm identified it.

- [`trailing-reordered-late-failures.md`](trailing-reordered-late-failures.md) — Unverified after investigation. If two
  attempts finish late, the bell may keep the earlier reason and lose the later one.

- [`trailing-delete-timeout-before-enqueue.md`](trailing-delete-timeout-before-enqueue.md) — Likely, based on source
  inspection. On a severely backed-up connection Notifications can tell the user a session may have been deleted even
  though the request never left the helm.

- [`trailing-relay-delete-registration-wait.md`](trailing-relay-delete-registration-wait.md) — After Allow, deleting the
  asking session can still wait for registration and the agent can hear a registration refusal instead of an unknown
  outcome.

- [`trailing-narrow-rail-delete-notice.md`](trailing-narrow-rail-delete-notice.md) — Likely, based on source inspection.
  When a sandbox stays after Delete, its count can leave too little space to read the folder paths, even by scrolling.

- [`trailing-attention-delete-crowds-session-list.md`](trailing-attention-delete-crowds-session-list.md) — Likely, based
  on source inspection. With many hosts needing attention and several saved Delete results, a filtered session list can
  disappear until the user changes the layout or dismisses notices.

- [`trailing-late-delete-same-title.md`](trailing-late-delete-same-title.md) — A notice can still show only a session
  title. If several sessions share that title, you may be unable to tell which deletion failed or lost its reply.

- [`trailing-gui-bridge-manifest.md`](trailing-gui-bridge-manifest.md) — A change to the vendored bridge contract can
  skip review of the desktop startup code that uses it. No runtime failure established.

- [`trailing-notices-generator-routing.md`](trailing-notices-generator-routing.md) — A review of which credits ship with
  Farhelm can miss the requirement that the desktop window include all bundled code notices. No missing credit
  established in this update.

- [`trailing-mixed-color-font-short-mask.md`](trailing-mixed-color-font-short-mask.md) — On Linux, a symbol supplied by
  a color font can disappear even when that font has a valid ordinary outline for it.

- [`trailing-download-summary-earlier-failures.md`](trailing-download-summary-earlier-failures.md) — Following only the
  short rule could leave users with one explanation when several downloads failed together.

- [`trailing-download-switch-test-link-lifetime.md`](trailing-download-switch-test-link-lifetime.md) — A regression that
  silently stops a download when the session and its file links disappear could pass the new tests.

- [`trailing-quit-test-reservation-lock.md`](trailing-quit-test-reservation-lock.md) — The test could pass if quitting
  left an empty download behind after a failed rename.

- [`trailing-download-title-capture-summary.md`](trailing-download-title-capture-summary.md) — A download notice could
  name a session by its later title even though users are promised the name it had when they clicked.

- [`trailing-non-utf8-downloads-fallback.md`](trailing-non-utf8-downloads-fallback.md) — On Linux a download to an
  unsupported folder can succeed with an inaccurate path in the app instead of explaining why the folder is unsupported.

- [`trailing-mac-quit-test-wrong-failure.md`](trailing-mac-quit-test-wrong-failure.md) — The test for closing the app
  during a download will fail on macOS even when no unfinished file survives.

- [`trailing-reset-publication-contract.md`](trailing-reset-publication-contract.md) — A window reset can leave a saved
  download behind. Two rules still say that resetting ends the save without mentioning this exception.

- [`trailing-lost-reply-download-failure.md`](trailing-lost-reply-download-failure.md) — After switching sessions, the
  app can say a download failed even when the file is already saved and may have opened. Retrying creates another copy.

- [`trailing-mac-quit-staging-owner.md`](trailing-mac-quit-staging-owner.md) — If marking a download or checking its
  mark fails just as Farhelm quits, the staging folder may remain.

- [`trailing-exact-corner-test-separate-trees.md`](trailing-exact-corner-test-separate-trees.md) — The test meant to
  catch incorrect drawing order at narrow overlaps can pass even if the combined rectangle loses the edge in question.

- [`trailing-slug-shader-notice.md`](trailing-slug-shader-notice.md) — Users looking up the desktop app’s third-party
  notices cannot find the credit or license notice for the new path shader’s Slug adaptation.

- [`trailing-huge-path-offscreen-test.md`](trailing-huge-path-offscreen-test.md) — A regression that sends offscreen
  drawing work to the GPU would pass the test intended to catch it.

- [`trailing-svg-presentation-test.md`](trailing-svg-presentation-test.md) — The animation tests would stay green if the
  window stopped presenting an otherwise idle animated icon.

- [`trailing-signed-zero-cache-test.md`](trailing-signed-zero-cache-test.md) — A regression that makes the app lay out
  identical text twice could pass this test.

- [`trailing-recent-setup-routing.md`](trailing-recent-setup-routing.md) — A future review of changes to recent setups
  can miss the requirement to keep them on the original machine.

- [`trailing-sandbox-snapshot-removal-help.md`](trailing-sandbox-snapshot-removal-help.md) — The Delete button’s help
  and the progress message can contradict the dialog about whether snapshots will be deleted.

- [`trailing-clone-folder-summary.md`](trailing-clone-folder-summary.md) — Following the Clone summary would discard the
  folder a user typed or picked when switching hosts.

- [`trailing-placement-template-folder-filter.md`](trailing-placement-template-folder-filter.md) — Type a path, apply a
  template that only switches to a new environment, then return to the host. The typed path returns but unrelated
  folders fill the dropdown. Making the same switch by hand keeps filtering.

- [`trailing-removed-sandbox-checkout-advice.md`](trailing-removed-sandbox-checkout-advice.md) — After a new sandbox
  fails to launch because the default checkout folder is reserved, the first suggested fix is to edit a host that no
  longer exists. Only the global setting can fix the next attempt.

- [`trailing-recent-repository-host-change.md`](trailing-recent-repository-host-change.md) — After picking a recent
  setup for a managed checkout, the user can launch it on the replacement machine without choosing that machine again.

- [`trailing-permission-undo-folder-filter.md`](trailing-permission-undo-folder-filter.md) — Undo can leave the recent
  folders list narrowed even though it put back a picked folder that showed all recents.

- [`trailing-startup-close-test-timing.md`](trailing-startup-close-test-timing.md) — The test cannot detect the gap it
  says it covers between the main window appearing and closing it being wired to quit.

- [`trailing-single-line-second-clipboard.md`](trailing-single-line-second-clipboard.md) — If another application
  changes the Mac clipboard during a paste, the field can insert the later text with an unwanted trailing space,
  including in a masked password.

- [`trailing-blank-ntfy-token-unsaved.md`](trailing-blank-ntfy-token-unsaved.md) — Entering only spaces for a token on
  the same server prompts a needless save without marking any field as changed.

- [`trailing-refusal-stream-summary.md`](trailing-refusal-stream-summary.md) — Following the product summary alone could
  split a code block or renumber thoughts when the user sends input the agent refuses.

- [`trailing-restart-history-summary.md`](trailing-restart-history-summary.md) — Following the summary could restore
  only the beginning of a long chat if Restart interrupts a reload.

- [`trailing-unreadable-child-test-wait.md`](trailing-unreadable-child-test-wait.md) — Two test children can remain
  zombies until the test binary exits.

- [`trailing-restart-loses-podman-warning.md`](trailing-restart-loses-podman-warning.md) — Likely, based on source
  inspection. When a replacement agent starts but its launch fails, Restart can leave a container running without
  telling the user which one to check.

- [`trailing-quiet-turn-refusal-summary.md`](trailing-quiet-turn-refusal-summary.md) — Someone following only the
  summary could keep a misleading completion after a refused input, making live history differ from history after
  reconnecting.

- [`trailing-late-tool-prompt-overcount.md`](trailing-late-tool-prompt-overcount.md) — While reading earlier messages, a
  user can get a new-line alert for a quiet completion and see an extra line still counted after the next prompt
  replaces it.

- [`trailing-host-signin-draft-summary.md`](trailing-host-signin-draft-summary.md) — Someone following only the spec
  summaries could discard a typed address after a rejected sign-in or save it while the user is still deciding whether
  to discard it.

- [`trailing-unchecked-address-confirmation.md`](trailing-unchecked-address-confirmation.md) — If the local database
  stalls, the user can be told the new address reached the right machine before Farhelm even tried it.

- [`trailing-tailscale-rejection-scratch.md`](trailing-tailscale-rejection-scratch.md) — Trying different reachable
  Tailscale addresses that fail the machine check leaves files behind for each name, even after removing the original
  host.

- [`trailing-rebuild-uses-old-address.md`](trailing-rebuild-uses-old-address.md) — A container image rebuild that was
  downloading Farhelm when its host moved can fail on the obsolete address. The user must repeat the build.

- [`trailing-destination-save-live-edit.md`](trailing-destination-save-live-edit.md) — A Save press can start checking a
  different spelling from the address visible when the user pressed it.

- [`trailing-tailscale-suffix-repair-advice.md`](trailing-tailscale-suffix-repair-advice.md) — If a saved Tailscale
  address has the wrong network suffix and Farhelm has no machine identity on file, renaming the machine as suggested
  can still leave its containers unreachable.

- [`trailing-renamed-host-old-ssh-question.md`](trailing-renamed-host-old-ssh-question.md) — After repairing an address,
  users can be asked to answer the old connection's question under the new name, even with a new connection already
  asking.

- [`trailing-address-repair-online-container.md`](trailing-address-repair-online-container.md) — While saving a new
  address, a container can reconnect on its own and immediately lose that connection again.

- [`trailing-stalled-ssh-test-teardown.md`](trailing-stalled-ssh-test-teardown.md) — A broken SSH test fixture can stall
  the test process instead of returning its assertion failure.

- [`trailing-address-dialog-blocks-answer.md`](trailing-address-dialog-blocks-answer.md) — Users who switch sections
  while waiting for SSH see Answer behind the dialog but cannot use it. Closing the dialog and discarding also cancels
  that question. They must return to Connection.

- [`trailing-tailscale-rename-test-remedy.md`](trailing-tailscale-rename-test-remedy.md) — Users whose host was renamed
  could lose the recovery guidance without the test detecting it.

- [`trailing-forget-offer-keypress.md`](trailing-forget-offer-keypress.md) — A user who tabs within the removal dialog
  during a slow check must start over and wait without interacting to ever reach the offer.

- [`trailing-forget-confirmation-summary.md`](trailing-forget-confirmation-summary.md) — The summary points to the
  details without naming when Farhelm must ask again or ignore the preference to remove hosts without asking.

- [`trailing-forget-dialog-test-advice.md`](trailing-forget-dialog-test-advice.md) — The tests could pass if the
  question left out a recipe that would still be forgotten, or stopped telling users how to recover.

- [`trailing-forget-list-position-identity.md`](trailing-forget-list-position-identity.md) — The same accessibility
  element ID can stand for different containers or recipes in successive questions.

- [`trailing-forget-lock-summary.md`](trailing-forget-lock-summary.md) — A change following the summary could forget a
  host while recipe cleanup is in progress.

- [`trailing-forget-recheck-credential-contract.md`](trailing-forget-recheck-credential-contract.md) — The specification
  could mislead an implementer into skipping the final machine check.

- [`trailing-forget-address-test-width.md`](trailing-forget-address-test-width.md) — The confirmation test can pass
  while the user cannot see the full address they are agreeing to forget.

- [`trailing-forget-during-recipe-delete.md`](trailing-forget-during-recipe-delete.md) — Likely, based on source
  inspection. Overlapping requests can leave a recipe cleanup reporting that its host vanished after it started, despite
  the promised busy refusal.

- [`trailing-slow-login-forget-offer.md`](trailing-slow-login-forget-offer.md) — A startup file that floods stderr
  before the check starts still makes Farhelm say an answering container host did not answer, then offer to forget it.

- [`trailing-remove-stuck-checking.md`](trailing-remove-stuck-checking.md) — Users cannot tell a failed check from a
  machine that answered successfully. Both leave instructions to repeat Remove.

- [`trailing-host-menu-smoke-live-state.md`](trailing-host-menu-smoke-live-state.md) — A legitimate ignored click can
  fail the smoke run without getting a retry.

- [`trailing-held-enter-launch-test.md`](trailing-held-enter-launch-test.md) — A regression where holding Enter stops
  the new session opening could pass the test meant to catch it.

- [`trailing-tab-close-preference-during-press.md`](trailing-tab-close-preference-during-press.md) — Unverified after
  investigation. If the user deliberately enables Skip with the keyboard while holding a tab's close button, releasing
  it can use the new setting. I found no shipped way for another window to silently change that choice or a demonstrated
  two-shell loss from this change.

- [`trailing-session-list-tab-test-hang.md`](trailing-session-list-tab-test-hang.md) — If Tab stops moving between
  answers, the scroll tests can run forever instead of reporting where focus got stuck.

- [`trailing-wayland-theme-startup-race.md`](trailing-wayland-theme-startup-race.md) — With System appearance, a desktop
  theme change during launch can leave Farhelm using the previous theme until the next change or restart.

- [`trailing-wayland-drop-test-position.md`](trailing-wayland-drop-test-position.md) — A regression that sends a file to
  the first area crossed instead of where it was released could now pass the dedicated check.

- [`trailing-reset-test-second-replacement.md`](trailing-reset-test-second-replacement.md) — A stale second form could
  survive reconnect without failing the regression test.

- [`trailing-rename-moves-pin.md`](trailing-rename-moves-pin.md) — Likely, based on source inspection. A click intended
  to mark a session read can pin it instead while its menu closes.

- [`trailing-launch-failure-retained.md`](trailing-launch-failure-retained.md) — Repeated refusals and permission
  questions steadily add memory even after closing the form.

- [`trailing-identical-template-loses-yolo.md`](trailing-identical-template-loses-yolo.md) — Reapplying the same
  template can make the permission question disappear. The user must launch again to get it back.

- [`trailing-settings-close-refresh-fanout.md`](trailing-settings-close-refresh-fanout.md) — Leaving several failed
  launches unopened makes every Settings close repeat identical work ahead of the next user command.

- [`trailing-replace-test-explicit-false.md`](trailing-replace-test-explicit-false.md) — The test intended to protect
  the user's own Replace with choices could pass if the helm stopped remembering them for requests the desktop actually
  sends.

- [`trailing-bridge-blank-screenshot.md`](trailing-bridge-blank-screenshot.md) — A developer can receive a successful
  screenshot result even though the GPU never drew the window into the saved image.

- [`trailing-vendor-physical-key-routing.md`](trailing-vendor-physical-key-routing.md) — Reviews of keyboard support can
  still miss template and terminal-tab shortcuts on non-US layouts. No runtime failure was established.

- [`trailing-paste-undo-control-only.md`](trailing-paste-undo-control-only.md) — The new test could pass even if users
  could not undo a paste that removed a trailing newline.

- [`trailing-attach-forms-summary.md`](trailing-attach-forms-summary.md) — A maintainer following the attach summary
  could replay a live question event and make a reconnecting viewer reject its snapshot.

- [`trailing-question-uri-authority.md`](trailing-question-uri-authority.md) — The app lets a user submit an invalid
  address and marks the question answered even though the agent can reject the value.

- [`trailing-question-number-rounding.md`](trailing-question-number-rounding.md) — A user entering a large whole number
  in a Number field can send a different number to the agent without a validation error.

- [`trailing-question-aggregate-checkpoint-test.md`](trailing-question-aggregate-checkpoint-test.md) — A regression
  specific to restoring several individually valid forms over their combined limit could pass the checkpoint test.

- [`trailing-replay-reassigns-form-id.md`](trailing-replay-reassigns-form-id.md) — After reconnection the app can forget
  an answer being edited or associate it with a different question that looks the same.

- [`trailing-impossible-required-questions.md`](trailing-impossible-required-questions.md) — A user can be asked for an
  answer the app will never accept, leaving only dismissal or stopping the turn.

- [`trailing-question-leap-second-date.md`](trailing-question-leap-second-date.md) — A date-time the agent cannot
  interpret can pass validation and leave the form marked answered.

- [`trailing-largest-answer-test.md`](trailing-largest-answer-test.md) — A smaller delivery limit could pass the test
  while no longer allowing a valid answer.

- [`trailing-unknown-null-question-rule.md`](trailing-unknown-null-question-rule.md) — Farhelm shows a form with an
  unknown null-valued rule instead of declining it.

- [`trailing-malformed-question-decline.md`](trailing-malformed-question-decline.md) — The agent can receive a decline
  for a malformed question instead of an invalid-parameters error.

- [`trailing-protocol-error-delivery-message.md`](trailing-protocol-error-delivery-message.md) — An answer reported lost
  can still reach the agent. Retrying could repeat the action.

- [`trailing-numeric-request-id-rounding.md`](trailing-numeric-request-id-rounding.md) — An agent numbering questions
  with very large integers can receive an answer under a different number, or see its session fail for reusing a number
  it never reused.

- [`trailing-checkpoint-form-slot-shift.md`](trailing-checkpoint-form-slot-shift.md) — A connection loss can attach a
  later question's identity to another question even with short forms and a complete output history.

- [`trailing-form-waiting-order-test.md`](trailing-form-waiting-order-test.md) — The integration test can pass if later
  forms no longer mark the session Waiting or if the integration alphabetizes the agent's fields.

- [`trailing-frozen-form-adoption-fixtures.md`](trailing-frozen-form-adoption-fixtures.md) — Upgrade checks no longer
  cover the original examples of running format 8 sessions that were never offered forms.

- [`trailing-disconnected-waiting-summary.md`](trailing-disconnected-waiting-summary.md) — Following the product summary
  literally could show a disconnected session as waiting for an answer that the user cannot deliver.

- [`trailing-fake-agent-nested-form-response.md`](trailing-fake-agent-nested-form-response.md) — A client can answer the
  fake agent correctly yet the test hangs waiting for the outer turn to finish.

- [`trailing-takeover-test-displaced-answer.md`](trailing-takeover-test-displaced-answer.md) — A regression that lets
  the previous viewer answer after takeover can escape this test if the new viewer's answer reaches the supervisor
  first.

- [`trailing-submit-changed-under-press.md`](trailing-submit-changed-under-press.md) — On a one-screen form, changing
  the selection while holding Submit can send the new choice on release, even though the press was on the earlier
  answer.

- [`trailing-choice-empty-text-default.md`](trailing-choice-empty-text-default.md) — Users cannot send just their choice
  when the agent suggests an empty optional note. Even typing and erasing the note sends a second answer.

- [`trailing-formatted-choice-layout-contract.md`](trailing-formatted-choice-layout-contract.md) — A choice with an
  optional date takes separate steps and review even though the product promises one Submit on one screen.

- [`trailing-form-response-bound-test.md`](trailing-form-response-bound-test.md) — The test could miss a write budget
  regression when answering a large form releases a full queue.

- [`trailing-decline-cancel-extra-content.md`](trailing-decline-cancel-extra-content.md) — The integration test can pass
  if the agent gets unwanted answers with a decline or cancellation.

- [`trailing-question-wrap-synthetic-font.md`](trailing-question-wrap-synthetic-font.md) — The sizing tests can miss a
  button moving or clipping with the actual fonts.

- [`trailing-required-empty-only-answer.md`](trailing-required-empty-only-answer.md) — Likely, based on source
  inspection. The only valid answer may be empty, yet the form treats it as missing and blocks submission.

- [`trailing-history-test-missing-description.md`](trailing-history-test-missing-description.md) — History could
  silently lose the form description without failing its coverage test.

- [`trailing-batch-keyboard-test-clicks.md`](trailing-batch-keyboard-test-clicks.md) — Keyboard access to Skip or Edit
  could break while the batch test still passes.

- [`trailing-form-answer-final-newline.md`](trailing-form-answer-final-newline.md) — A final newline in a written answer
  is sent to the agent but disappears from Review answers and opened history.

- [`trailing-reconnect-earlier-question-draft.md`](trailing-reconnect-earlier-question-draft.md) — Reconnecting can
  erase a draft for a question still waiting unchanged when an earlier question comes back ahead of it.

- [`trailing-over-limit-drop-captures-digits.md`](trailing-over-limit-drop-captures-digits.md) — Dropping too many files
  onto an automatically opened question leaves the form taking prompt keys after the refusal.

- [`trailing-waiting-form-revives-thinking.md`](trailing-waiting-form-revives-thinking.md) — Reconnecting while the
  agent waits for an answer can relabel an earlier thought as active thinking.

- [`trailing-withdrawn-drawer-timestamp.md`](trailing-withdrawn-drawer-timestamp.md) — A withdrawn question the user
  opened to read can close by itself when the connection recovers.

- [`trailing-ambiguous-selection-review.md`](trailing-ambiguous-selection-review.md) — Users cannot always tell whether
  they are submitting one option or several.

- [`trailing-invalid-optional-hides-review.md`](trailing-invalid-optional-hides-review.md) — After answering every
  required question, a user can lose Review now without seeing why or which optional answer needs correction.

- [`trailing-multiple-choice-default-order.md`](trailing-multiple-choice-default-order.md) — Accepting an unchanged
  suggested list can send the options in a different order from the agent’s default.

- [`trailing-wayland-paste-after-submit.md`](trailing-wayland-paste-after-submit.md) — Likely, based on source
  inspection. A delayed paste can change a text answer shown as sending after the app has already submitted a different
  value.

- [`trailing-folded-answers-bidi-order.md`](trailing-folded-answers-bidi-order.md) — Two right-to-left answers can
  appear in reverse field order on the folded history line.

- [`trailing-focused-space-sends-answer.md`](trailing-focused-space-sends-answer.md) — The footer can tell someone Space
  selects an option when it will actually send Decline, Cancel or Submit.

- [`trailing-empty-answer-literal-marker.md`](trailing-empty-answer-literal-marker.md) — Even after opening the history
  entry, the user cannot tell a blank answer from the seven characters “(empty)”.

- [`trailing-automatic-form-dictation-test.md`](trailing-automatic-form-dictation-test.md) — The dictation test could
  pass if voice input became available under a question that opened automatically.

- [`trailing-waiting-form-enter-tooltip.md`](trailing-waiting-form-enter-tooltip.md) — Hovering over a draft while a
  question waits tells the user Enter sends it, but Enter refuses it.

- [`trailing-folded-history-work-test.md`](trailing-folded-history-work-test.md) — The history test can pass if a form
  between two stretches of work stops separating them.

- [`trailing-form-history-copy-test.md`](trailing-form-history-copy-test.md) — The test cited for copying form history
  would still pass if copied answers lost their age or Copy ignored selected answer text.

- [`trailing-impossible-omission-replay-fixture.md`](trailing-impossible-omission-replay-fixture.md) — The test could
  pass even if reconnecting brought duplicate question rows back.

- [`trailing-omitted-question-splits-work.md`](trailing-omitted-question-splits-work.md) — A user can see two
  consecutive work headings and a split-turn time where the agent’s question was supposed to leave only its answer row.

- [`trailing-form-defaults-transcript-limit.md`](trailing-form-defaults-transcript-limit.md) — A long session can keep
  much more form text in memory than the desktop promises.

- [`trailing-parking-tests-cancelled-forms.md`](trailing-parking-tests-cancelled-forms.md) — Tests of returning to a
  waiting question never exercise the ready, running session that users actually return to.

- [`trailing-parking-test-focus.md`](trailing-parking-test-focus.md) — The tests would miss a user returning to an open
  question and typing with focus elsewhere.

- [`trailing-reselect-question-changes-enter.md`](trailing-reselect-question-changes-enter.md) — Clicking the already
  selected question while correcting an answer makes Enter walk through later questions again.

- [`trailing-skip-next-field.md`](trailing-skip-next-field.md) — A click begun on one optional question can discard an
  answer the user had already entered on a different question.

- [`trailing-widened-pane-release-test.md`](trailing-widened-pane-release-test.md) — A blank frame while resizing a long
  reply could pass the test written to catch it in an optimized build.

- [`trailing-reply-age-benchmark-samples.md`](trailing-reply-age-benchmark-samples.md) — The reported median misses the
  cost of remeasuring many replies at once.

- [`trailing-row-height-test-group.md`](trailing-row-height-test-group.md) — A change that mismeasures an individual
  expanded call could pass the test that promises to check it.

- [`trailing-screen-reader-test-tab-hide.md`](trailing-screen-reader-test-tab-hide.md) — Missing conversation content
  after switching back from a shell tab could go undetected if it depends on how the app hides the conversation.

- [`trailing-double-backtick-link-label.md`](trailing-double-backtick-link-label.md) — A file name styled as code in a
  link can copy with extra backticks and require disclosure even when the name spells the exact destination.

- [`trailing-offscreen-height-scan-benchmark.md`](trailing-offscreen-height-scan-benchmark.md) — The frame counts can
  suggest that a spinner redraw touches only nearby rows even though the app reads every skipped row's height.

- [`trailing-replacement-prefix-classification.md`](trailing-replacement-prefix-classification.md) — A long edit can
  hide the entire removed side in Tool details even when the line counts are correct.

- [`trailing-shortened-line-diff-order.md`](trailing-shortened-line-diff-order.md) — The current desktop compares exact
  lines. The other comparison allowed by the stream contract can show an insertion in the wrong order.

- [`trailing-shared-line-summary.md`](trailing-shared-line-summary.md) — The spec gives conflicting instructions for
  showing a short insertion next to a huge line. Following the summary could add a false warning that part of the edit
  is missing.

- [`trailing-failed-restart-model-rollback.md`](trailing-failed-restart-model-rollback.md) — After a failed plain
  Restart, the next retry can silently run with an older model or effort even though Farhelm had saved the user's later
  choice.

- [`trailing-restart-undo-retry.md`](trailing-restart-undo-retry.md) — After two different Restart failures in the same
  supervisor the user may still have to restart successfully to open the chat, although the global rule promises it can
  be opened immediately.

- [`trailing-model-recovery-test-tick.md`](trailing-model-recovery-test-tick.md) — A regression that saves an old model
  only before the previous chat reopens could pass this test.

- [`trailing-restart-newer-scope-work.md`](trailing-restart-newer-scope-work.md) — After restoring an old backup,
  Restart can leave a background server running even with a healthy Linux user manager.

- [`trailing-claude-restart-evicts-notification.md`](trailing-claude-restart-evicts-notification.md) — With ten warnings
  already present, a failed Restart can erase the oldest one, including an earlier conversation ID, even when it puts
  the session back.

- [`trailing-codex-header-reader-bound.md`](trailing-codex-header-reader-bound.md) — A future reduction to 128 KiB could
  break Restart for a 256 KiB Codex header without breaking the advertised boundary test or the summary. The current
  reader uses the correct limit.

- [`trailing-deleted-session-read-retries.md`](trailing-deleted-session-read-retries.md) — Long-running supervisors
  retain a small amount of memory for every session deleted with a failed read still waiting. The one-minute timeout
  never cleans up those entries.

- [`trailing-grok-slow-start-test.md`](trailing-grok-slow-start-test.md) — The regression test can miss a return of
  refusals after a slow login.

- [`trailing-legacy-id-transcript-rule.md`](trailing-legacy-id-transcript-rule.md) — The spec gives conflicting guidance
  about whether Restart checks for a saved file on older sessions.

- [`trailing-returning-claude-locator.md`](trailing-returning-claude-locator.md) — Likely, based on source inspection.
  If Claude switches away and back while Restart waits, Farhelm can try to resume by ID when the final saved state calls
  for a fresh start and a notice. Claude may resume or report an error.

- [`trailing-unfinished-container-retry-test.md`](trailing-unfinished-container-retry-test.md) — The regression test can
  miss an unintended automatic container start once its host connects.

- [`trailing-reopened-settings-delete-guard.md`](trailing-reopened-settings-delete-guard.md) — Close Settings during
  slow leftover deletion and reopen it. Import can open the file chooser instead of explaining why you must wait.

- [`trailing-container-host-status-identity.md`](trailing-container-host-status-identity.md) — When a container host
  disappears, a different host can inherit its accessible readiness status identity.

- [`trailing-cleanup-result-still-running.md`](trailing-cleanup-result-still-running.md) — Refresh can show that sandbox
  cleanup failed alongside an earlier message saying cleanup is still running.

- [`trailing-cleanup-timeout-no-result.md`](trailing-cleanup-timeout-no-result.md) — Settings can direct the user to
  Refresh to see how cleanup ended even when a later refusal will never appear there.

- [`trailing-removed-sandbox-rerun-advice.md`](trailing-removed-sandbox-rerun-advice.md) — A failed session launch can
  direct users to run setup again even though cleanup has removed the host. They need to launch again.

- [`trailing-pending-record-hides-refusal.md`](trailing-pending-record-hides-refusal.md) — If Tensorlake refuses the
  sandbox and the helm cannot save that fact, the user sees only the database problem and misses the reason creation
  failed.

- [`trailing-containers-steal-refresh-focus.md`](trailing-containers-steal-refresh-focus.md) — Dismissing a dialog after
  a sandbox disappears can put keyboard focus on a different control, possibly another Delete, instead of Refresh.

- [`trailing-key-save-delete-account.md`](trailing-key-save-delete-account.md) — Confirming deletion while saving
  another account’s key can leave the original sandbox running with no visible report of failure. Whether sandbox
  identifiers can repeat across accounts is unknown.

- [`trailing-deleted-sandbox-retry-loop.md`](trailing-deleted-sandbox-retry-loop.md) — After a deleted sandbox's setup
  fails, Hosts tells you to try setup again even though that sandbox can never be recreated by setup.

- [`trailing-setup-line-focus-test.md`](trailing-setup-line-focus-test.md) — The regression test claims keyboard focus
  stays on the dialog when no key control is needed, but would also pass if focus disappeared.

- [`trailing-settings-links-drained-commands.md`](trailing-settings-links-drained-commands.md) — Tests meant to protect
  users from unintended billing can overlook a create or build sent when opening Settings.

- [`trailing-cleared-key-launch-link.md`](trailing-cleared-key-launch-link.md) — Clear a saved API key in Settings over
  New sandbox, close Settings and press Launch before the account refresh returns. The missing-key message can lack its
  promised button and stay even after the key is restored.

- [`trailing-restart-test-unintended-writes.md`](trailing-restart-test-unintended-writes.md) — The tests could pass if
  opening the link or toggling the checkbox saved a change without pressing Save.

- [`trailing-host-remedy-button-summary.md`](trailing-host-remedy-button-summary.md) — The short host-row spec permits
  placing the new action away from its explanation.

- [`trailing-host-remedy-test-target.md`](trailing-host-remedy-test-target.md) — A regression sending the user to
  another host's settings would pass the test meant to check which host opens.

- [`trailing-deleted-audio-return-message.md`](trailing-deleted-audio-return-message.md) — Farhelm can say deleted
  speech will return at startup even though the audio is already gone.

- [`trailing-recorder-crash-safety-promise.md`](trailing-recorder-crash-safety-promise.md) — The recorder interface
  tells implementers that every delivered buffer survives a crash, including buffers still in memory.

- [`trailing-chat-send-attachment-test.md`](trailing-chat-send-attachment-test.md) — The chat test can pass when the
  recording disappears without reaching the prompt.

- [`trailing-recording-memory-fallback-summary.md`](trailing-recording-memory-fallback-summary.md) — The summary
  promises a recording will survive quitting even when the app has no place to save it.

- [`trailing-dictation-isolation-test.md`](trailing-dictation-isolation-test.md) — The test says separate dictations
  cannot mix, but even a second recording containing both prompts would pass.

- [`trailing-continuation-duplicate-upload.md`](trailing-continuation-duplicate-upload.md) — After a crash just as the
  user adds speech, Send can make a second copy of the original recording without warning.

- [`trailing-mac-recording-failure-clipping.md`](trailing-mac-recording-failure-clipping.md) — With other notices and
  attachment messages open, the reason for a stopped recording can be above the visible terminal, with no way to scroll
  that message in place.

- [`trailing-ended-agent-redirect-enabled.md`](trailing-ended-agent-redirect-enabled.md) — A saved recording offers to
  send to an unavailable agent. Clicking can switch the user away from their shell before refusing.

- [`trailing-no-session-send-test.md`](trailing-no-session-send-test.md) — The regression check would miss the loss of
  the instruction to open a running session.

- [`trailing-redirected-prompt-test.md`](trailing-redirected-prompt-test.md) — A missing or duplicate terminal prompt
  could pass the test that promises exactly one delivery to the chosen agent.

- [`trailing-saved-speech-suspension-test.md`](trailing-saved-speech-suspension-test.md) — A disconnect followed by host
  suspension can regress to the wrong explanation for saved speech without failing the test that describes this
  sequence.

- [`trailing-dismissed-recording-summary.md`](trailing-dismissed-recording-summary.md) — The summary still suggests
  showing a window notice for a recording while it uploads, contrary to the detailed instructions.

- [`trailing-missing-session-upload-uncertainty.md`](trailing-missing-session-upload-uncertainty.md) — When the old
  session disappears, the only remaining recording notice can offer to send the recording elsewhere without telling the
  user a copy may still exist on the original host.

- [`trailing-parked-chat-duplicate-recording.md`](trailing-parked-chat-duplicate-recording.md) — Open session can show
  an interrupted recording in both the banner and the chat. Send and Continue appear available but do nothing until the
  session list catches up.

- [`trailing-listening-after-agent-exit.md`](trailing-listening-after-agent-exit.md) — With hands-free dictation
  running, Farhelm can add speech to the saved take after it knows the agent has ended.

- [`trailing-full-chat-redirect-refusal.md`](trailing-full-chat-redirect-refusal.md) — While recording in a chat, the
  user can click Send on an older recording's notice and get no explanation that they must free an attachment slot.

- [`trailing-live-recording-session-tracking.md`](trailing-live-recording-session-tracking.md) — A recording can name an
  old title after its session is deleted. When deletion happens during upload, the option to send elsewhere may be
  missing.

- [`trailing-dictation-banner-resizes-terminal.md`](trailing-dictation-banner-resizes-terminal.md) — The terminal
  shrinks when dictation starts and grows again on cancellation if a kept recording was visible.

- [`trailing-filtered-deletion-recording-loop.md`](trailing-filtered-deletion-recording-loop.md) — When a recording’s
  session is deleted while a filter is on, Open session can lead straight back to another session. Nothing tells the
  user to clear filters to recover the recording.

- [`trailing-quit-upload-manifest.md`](trailing-quit-upload-manifest.md) — Future reviews of quitting the desktop app
  can miss the promise to interrupt outstanding transfers.

- [`trailing-recording-handover-notices-test.md`](trailing-recording-handover-notices-test.md) — The test for leaving a
  terminal while uploading a recording would pass even if Farhelm wrongly reported the recording as interrupted.

- [`trailing-voice-finalization-summary.md`](trailing-voice-finalization-summary.md) — Someone following the short rules
  could leave a sent recording waiting locally or put its words into a chat the user has since reopened.

- [`trailing-recording-retry-chip-name.md`](trailing-recording-retry-chip-name.md) — Chat can offer to remove
  voice-2.wav when the recording actually going to the agent is voice-1.wav.

- [`trailing-switched-send-mic-failure.md`](trailing-switched-send-mic-failure.md) — Switching sessions after the last
  microphone samples arrive but before the error arrives can upload a failed recording without another Send.

- [`trailing-chat-second-voice-autosubmit.md`](trailing-chat-second-voice-autosubmit.md) — After switching away and
  returning, a later dictation can go straight to the agent ahead of a recording still uploading instead of waiting in
  the draft.

- [`trailing-host-cap-recording-misdirected.md`](trailing-host-cap-recording-misdirected.md) — If a chat slips out of
  the session list while you record, pressing Send can report that you switched away and leave the recording out of the
  draft.

- [`trailing-quit-upload-never-started.md`](trailing-quit-upload-never-started.md) — After restarting, Farhelm can say
  it closed before the upload started and omit the warning that Send may make a duplicate.

- [`trailing-full-chat-hides-cutoff.md`](trailing-full-chat-hides-cutoff.md) — If the draft is full when you press Send
  just as the final buffer fills, you may hear only that the draft is full and miss the ten-minute cutoff.

- [`trailing-filtered-upload-stale-session.md`](trailing-filtered-upload-stale-session.md) — Farhelm can offer to reopen
  a deleted session instead of letting the user send the recording elsewhere until another complete listing arrives.

- [`trailing-session-end-tool-summary.md`](trailing-session-end-tool-summary.md) — A reader implementing the stream from
  the summary alone can leave a step looking busy after its agent exits. The current implementation handles that case.

- [`trailing-legacy-mode-warning-summary.md`](trailing-legacy-mode-warning-summary.md) — Following the summary would
  tell users the mode is uncertain even when a restored agent request succeeded under the older protocol.

- [`trailing-repeated-permission-summary.md`](trailing-repeated-permission-summary.md) — Someone implementing the
  summary can forget a running step’s edit on a second start and show an incomplete permission request.

- [`trailing-restart-identity-summary.md`](trailing-restart-identity-summary.md) — A reader implementing Restart from
  the product summary could save a different conversation when a resume names one.

- [`trailing-evicted-step-still-running.md`](trailing-evicted-step-still-running.md) — A long replay can show a step
  still running from a previous agent even after the new agent exits.

- [`trailing-resume-rollback-loses-cancellation.md`](trailing-resume-rollback-loses-cancellation.md) — If Restart loads
  the wrong conversation and rolls back, the final history can omit the outcome of a permission request the user saw
  disappear.

- [`trailing-handshake-inherits-tool-details.md`](trailing-handshake-inherits-tool-details.md) — A fresh session's first
  step can display an earlier edit that arrived before any conversation was requested. A subsequent permission request
  can show that unrelated edit too.

- [`trailing-unreadable-repeat-old-edit.md`](trailing-unreadable-repeat-old-edit.md) — The transcript can attribute an
  earlier edit or path to a new report, even marking it completed, when the replacement details could not be read.

- [`trailing-first-effort-after-model-change.md`](trailing-first-effort-after-model-change.md) — A launch, Restart or
  clear can skip sending the chosen effort and show it as active when the agent only listed it first.

- [`trailing-upgraded-allow-cancels.md`](trailing-upgraded-allow-cancels.md) — After an update, a pending permission
  request with only allowing choices can look like an ordinary approval even though clicking one cancels it. The
  explanation can be gone before the user first sees it.

- [`trailing-manager-cache-summary.md`](trailing-manager-cache-summary.md) — A reader following the summary could stop a
  running agent after its systemd manager has died.

- [`trailing-cached-manager-refusal-comments.md`](trailing-cached-manager-refusal-comments.md) — Callers could assume a
  failed session launch is always safe to retry when the manager is down, even though the session may already exist.

- [`trailing-overlapping-manager-probes.md`](trailing-overlapping-manager-probes.md) — A Delete or Restart waiting for
  another action’s systemd check can get stuck behind repeated checks instead of receiving the first answer.

- [`trailing-delete-probes-missing-unit.md`](trailing-delete-probes-missing-unit.md) — Deleting a session whose ID
  cannot name a scope can still wait for a silent manager despite the intended bypass.

- [`trailing-failed-manager-cache-contract.md`](trailing-failed-manager-cache-contract.md) — Right after Farhelm refuses
  a tab because the manager is down, a new session can still be created and show a launch error instead of being
  refused. The spec gives both predictions.

- [`trailing-recovered-add-logout-warning.md`](trailing-recovered-add-logout-warning.md) — If setup starts the
  supervisor but cannot connect to it, discovering it on retry can make the completed setup say nothing about a known
  lingering refusal or how to fix it.

- [`trailing-lingering-read-blocks-update.md`](trailing-lingering-read-blocks-update.md) — Even if the host promptly
  refuses to enable lingering, a slow check of the existing setting can now fail the update, leaving the old supervisor
  running with new files installed.

- [`trailing-terminal-retry-manager-test.md`](trailing-terminal-retry-manager-test.md) — A regression that rejects an
  already running terminal session on retry when the manager is down could pass this test.

- [`trailing-container-requirements-summary.md`](trailing-container-requirements-summary.md) — A reader relying on the
  container check summaries could miss the command an administrator needs when the host refuses a change.

- [`trailing-shared-reply-deadline-overlap.md`](trailing-shared-reply-deadline-overlap.md) — The shared reply deadline
  documentation duplicates the container-specific late outcome contract.

- [`trailing-launcher-warning-host-switch-test.md`](trailing-launcher-warning-host-switch-test.md) — The launcher
  warning test never changes hosts despite claiming to check that the warning follows the selection.

- [`trailing-refusal-recheck-test.md`](trailing-refusal-recheck-test.md) — The refusal test can pass even if a definite
  refusal schedules another check.

- [`trailing-stuck-read-timeout-test.md`](trailing-stuck-read-timeout-test.md) — The stuck-read test would accept a
  timeout as long as the entire launch budget.

- [`trailing-existing-container-logout-warning.md`](trailing-existing-container-logout-warning.md) — The launcher omits
  the logout warning in Replace with and Restart with for an existing container.

- [`trailing-refusal-hides-other-host-warnings.md`](trailing-refusal-hides-other-host-warnings.md) — A refused check
  request for one host hides even newly received logout warnings for other hosts in Settings.

- [`trailing-lingering-button-accessible-host.md`](trailing-lingering-button-accessible-host.md) — Screen reader users
  cannot tell which host a Keep sessions running button changes in Settings.

- [`trailing-lingering-button-progress.md`](trailing-lingering-button-progress.md) — Keep sessions running can sound
  unavailable without telling a screen reader user that a request is already in progress.

- [`trailing-optional-lookup-launch-timeout.md`](trailing-optional-lookup-launch-timeout.md) — The optional lookup can
  turn a slow but successful container launch check into a timeout.

- [`trailing-lingering-refusal-old-account.md`](trailing-lingering-refusal-old-account.md) — A refusal can reappear
  beside a new warning for another account on the same host entry.

- [`trailing-lingering-success-repeat.md`](trailing-lingering-success-repeat.md) — After a successful press the warning
  and active Keep sessions running button can still invite a second request.

- [`trailing-account-label-measurement.md`](trailing-account-label-measurement.md) — Settings repeatedly measures the
  account scope label during layout on fleets with many warnings.

- [`trailing-launcher-focus-test-discards-create.md`](trailing-launcher-focus-test-discards-create.md) — The launcher
  focus test discards create requests sent by the Enter press it is testing.

- [`trailing-tailscale-lingering-ssh-delay.md`](trailing-tailscale-lingering-ssh-delay.md) — On Tailscale the optional
  account check can spend ten seconds preparing SSH before its five-second command limit applies.

- [`trailing-table-grab-before-motion.md`](trailing-table-grab-before-motion.md) — While the user holds a table’s
  scrollbar thumb still, incoming rows can resize it and change what the next movement does.

- [`trailing-expanded-link-sizing-test.md`](trailing-expanded-link-sizing-test.md) — The test can pass even if expanding
  a link incorrectly makes its full address count towards column width after a font change.

- [`trailing-huge-cell-weight-test.md`](trailing-huge-cell-weight-test.md) — The test cannot detect a missing final
  comparison on tables exceeding the byte limit.

- [`trailing-sparse-column-test.md`](trailing-sparse-column-test.md) — The test could miss a change in the width of the
  column missing from short rows.

- [`trailing-table-pan-deadline.md`](trailing-table-pan-deadline.md) — Columns can move at the precise instant a
  continued gesture is still routed to the previous table.

- [`trailing-wrap-reference-emphasis.md`](trailing-wrap-reference-emphasis.md) — The test can miss line breaks caused by
  the font runs used to draw a styled table cell.

- [`trailing-table-sizing-summary.md`](trailing-table-sizing-summary.md) — A maintainer following only the summaries
  could increase live work or make tables jump on every arriving row while still satisfying those summaries.

- [`trailing-preview-recovery-summary.md`](trailing-preview-recovery-summary.md) — A change following the short rule
  could leave users without instructions for getting the preview back.

- [`trailing-shorter-link-resize-advice.md`](trailing-shorter-link-resize-advice.md) — When a terminal program changes
  the label under a stationary pointer, the app can still advise enlarging a window that now fits the preview.

- [`trailing-live-table-rescan-budget.md`](trailing-live-table-rescan-budget.md) — A small update to a streaming table
  can make the window process a backlog of earlier rows in one frame.

- [`trailing-adaptive-table-late-row-test.md`](trailing-adaptive-table-late-row-test.md) — A regression losing
  accessible names on later rows during live column changes could pass this test.

- [`trailing-preview-geometry-synthetic-font.md`](trailing-preview-geometry-synthetic-font.md) — The tests validate
  resize advice with artificial wrapping and can miss failures with the app’s fonts.

- [`trailing-screen-reader-table-open-test.md`](trailing-screen-reader-table-open-test.md) — The accessibility
  comparison can pass with an ignored click on both sides, leaving the promised post-open state untested.

- [`trailing-indented-table-stream-end.md`](trailing-indented-table-stream-end.md) — Copy table can remain unavailable
  and final column sizing can wait throughout the next paragraph, even after the agent has clearly left an indented
  table.

- [`trailing-indented-surplus-link-limit.md`](trailing-indented-surplus-link-limit.md) — On a table line with extra
  values, a web address or file path can become clickable even though the line is too long to offer links.

- [`trailing-optimized-blank-viewport-test.md`](trailing-optimized-blank-viewport-test.md) — The tests for immediately
  drawing the destination of a jump or resize can pass when the first frame shows a blank space in place of text.

- [`trailing-table-pan-synthetic-font.md`](trailing-table-pan-synthetic-font.md) — The checks for indentation, the last
  column fitting after panning and a link moving under the pointer miss layout errors specific to the shipped fonts.

- [`trailing-launcher-recipe-place-copy.md`](trailing-launcher-recipe-place-copy.md) — Large recipe catalogs can slow
  the app during unrelated session updates, even while a sandbox launch form waits behind a notice.

- [`trailing-unknown-catalog-setup-summary.md`](trailing-unknown-catalog-setup-summary.md) — Following the short rule
  could make someone who already built a sandbox see a misleading registration reminder each time the launcher opens.

- [`trailing-setup-navigation-drained-requests.md`](trailing-setup-navigation-drained-requests.md) — The test intended
  to ensure a visit to Settings cannot start billed work would miss an extra snapshot build during that visit.

- [`trailing-sandbox-account-error-hidden.md`](trailing-sandbox-account-error-hidden.md) — A user who returns from
  Tensorlake settings can see the registration reminder or no setup message at all even though Farhelm could not check
  their updated setup.

- [`trailing-recipe-selection-test.md`](trailing-recipe-selection-test.md) — A regression letting users choose a recipe
  that cannot launch before setup could pass the new test claiming to guard this.

- [`trailing-worker-checkout-name-spaces.md`](trailing-worker-checkout-name-spaces.md) — A checkout name containing
  spaces misclassifies worker contention.

- [`trailing-council-seat-answer-attribution.md`](trailing-council-seat-answer-attribution.md) — The council can credit
  earlier answers to a replacement model after a seat change.

- [`trailing-monitor-pause-resume-test.md`](trailing-monitor-pause-resume-test.md) — The pause test can pass when the
  monitor resumes without seeing the maintainer’s change.

- [`trailing-stop-during-cache-reclamation.md`](trailing-stop-during-cache-reclamation.md) — Stopping a build during
  early cleanup can still erase idle checkouts’ build caches.

- [`trailing-council-debate-identity.md`](trailing-council-debate-identity.md) — Council members can see which model
  gave each debate answer in the supplied reading.

- [`trailing-review-page-crossed-answers-test.md`](trailing-review-page-crossed-answers-test.md) — The review-page test
  cannot detect a plan and effort showing each other’s council answers.

- [`trailing-interrupted-council-answer.md`](trailing-interrupted-council-answer.md) — An interrupted answer save can
  prevent the council from resuming a round.

- [`trailing-worker-reserved-checkout-name.md`](trailing-worker-reserved-checkout-name.md) — A checkout named run.lock
  or run.holder can prevent all SSH worker runs.

- [`trailing-hidden-checkout-disk-reclamation.md`](trailing-hidden-checkout-disk-reclamation.md) — Hidden checkouts
  escape disk reclamation and can force unnecessary cold builds or refusals.

- [`trailing-worker-status-lock-contention.md`](trailing-worker-status-lock-contention.md) — Checking an idle checkout’s
  status can briefly make its cache look busy. A different checkout can then discard all its own compiled dependencies
  and still refuse to run.

- [`trailing-council-history-change-check.md`](trailing-council-history-change-check.md) — Other members can read an
  accidentally edited maintainer ruling, and the chair still gets a successful round.

- [`trailing-council-decision-filename.md`](trailing-council-decision-filename.md) — If someone drops the year prefix
  when renaming a decision, the checker can report success while the maintainer never sees it on the review list.

- [`trailing-executor-name-invalid-toml.md`](trailing-executor-name-invalid-toml.md) — A typo in a quoted executor name
  can leave the shared file readable until the maintainer changes another setting. That change can break settings reads
  for every agent.

- [`trailing-council-incomplete-votes.md`](trailing-council-incomplete-votes.md) — The council counts incomplete votes
  even when the decision or reasoning is blank.

- [`trailing-empty-council-answer-panel.md`](trailing-empty-council-answer-panel.md) — A review page can offer council
  feedback with an empty full-answer panel.

- [`trailing-settings-readback-rollback.md`](trailing-settings-readback-rollback.md) — The settings writer can miss a
  records branch rollback before readback.

- [`trailing-pause-wait-unbounded.md`](trailing-pause-wait-unbounded.md) — A bounded pause wait can hang indefinitely
  and hold up other agents on the host.

- [`trailing-hand-edited-worker-limit.md`](trailing-hand-edited-worker-limit.md) — Hand-edited settings can authorize
  more than 32 paid workers per agent.

- [`trailing-settings-readback-pause-assurance.md`](trailing-settings-readback-pause-assurance.md) — A failed settings
  readback can incorrectly assure the maintainer that agents are paused.

- [`trailing-mac-session-limit-routing.md`](trailing-mac-session-limit-routing.md) — The rule about the file limit Mac
  sessions inherit reaches startup reviews only indirectly.

- [`trailing-refusal-tests-before-poll.md`](trailing-refusal-tests-before-poll.md) — A regression that drops the host
  under a full send queue could pass the new test.

- [`trailing-localhost-cap-close-summary.md`](trailing-localhost-cap-close-summary.md) — Following the short rule alone
  could let canceled tunnel connections pile up while the host is slow to receive their closes.

- [`trailing-queued-refusal-slot-reuse.md`](trailing-queued-refusal-slot-reuse.md) — In a narrow scheduling race during
  heavy tunnel churn the host connection, including terminal views, can still drop.

- [`trailing-mac-limit-raise-summary.md`](trailing-mac-limit-raise-summary.md) — A future implementation following the
  startup summaries could leave Mac users short of files for their tunnels or omit the warning that explains why.

- [`trailing-download-progress-summary.md`](trailing-download-progress-summary.md) — A future change following the short
  rule could remove the only indication that Farhelm is downloading and still meet that summary.

- [`trailing-stopped-host-downgrade-summary.md`](trailing-stopped-host-downgrade-summary.md) — Following the summary
  alone could allow a user to confirm an update with an outdated version check or leave them waiting until confirmation
  to learn that it will be refused.

- [`trailing-upload-diagnostic-command-test.md`](trailing-upload-diagnostic-command-test.md) — The upload test can miss
  misleading advice when the transfer itself fails, whether or not the host prints an error.

- [`trailing-uninstall-yield-summary.md`](trailing-uninstall-yield-summary.md) — The short rule allows resuming
  automatic updates as soon as the manual run finishes, even when that could put back a partially removed installation.

- [`trailing-replacement-path-test-oracle.md`](trailing-replacement-path-test-oracle.md) — The test can pass if Update
  checks a different file from the one it will replace.

- [`trailing-update-identity-spaces.md`](trailing-update-identity-spaces.md) — The refusal compares two host IDs but can
  leave their spacing differences hard to see. Setup and duplicate ID messages can disagree with Hosts too.

- [`trailing-old-build-test-early-failure.md`](trailing-old-build-test-early-failure.md) — The regression test can stay
  green if automatic updates stop reaching the check it means to exercise.

- [`trailing-premature-adopt-guidance.md`](trailing-premature-adopt-guidance.md) — If Update detects a different machine
  and the follow-up connection cannot confirm it, the message can still suggest Adopt when the menu lacks that action.

- [`trailing-container-update-old-address.md`](trailing-container-update-old-address.md) — Even after an address
  correction succeeds during download, the pending Update can still contact the obsolete address and fail while the
  container is reachable at its new address.

- [`trailing-update-old-supervisor-disconnect.md`](trailing-update-old-supervisor-disconnect.md) — An update can say it
  worked even though the supervisor that answered was still the old version.

- [`trailing-cached-download-progress.md`](trailing-cached-download-progress.md) — A user setting up another host
  offline can see a download reported even when Farhelm uses only local files.

- [`trailing-host-output-stderr-label.md`](trailing-host-output-stderr-label.md) — When unexpected output breaks setup,
  the error sends users looking at the wrong output stream.

- [`trailing-strip-double-click-control-test.md`](trailing-strip-double-click-control-test.md) — The test can pass if
  double-click selection stops working beside the messages.

- [`trailing-strip-wheel-summary.md`](trailing-strip-wheel-summary.md) — A terminal following the short rule could send
  a scroll intended to read messages to the program underneath.

- [`trailing-abort-test-commit-observation.md`](trailing-abort-test-commit-observation.md) — The test can miss an
  unnecessary commit after the supervisor already cancelled an upload.

- [`trailing-upload-test-route-hang.md`](trailing-upload-test-route-hang.md) — A regression that refuses an upload
  before contacting the supervisor can hang the new test.

- [`trailing-single-character-message-drag.md`](trailing-single-character-message-drag.md) — Dragging across one
  character underneath the messages can leave the clipboard unchanged.

- [`trailing-delete-strands-upload-waiter.md`](trailing-delete-strands-upload-waiter.md) — Likely, based on source
  inspection. A failed upload can hang on a connection that resumes normal traffic, or leave an outstanding request
  behind after reporting failure.

- [`trailing-older-supervisor-upload-message.md`](trailing-older-supervisor-upload-message.md) — Two builds using
  protocol 117 can disagree about whether a failed upload stored a file. Current protocol 125 excludes that pairing.

- [`trailing-publication-abort-summary.md`](trailing-publication-abort-summary.md) — Following the supervisor summary
  alone can restore the misleading failure message this change fixed.

- [`trailing-non-utf8-upload-api.md`](trailing-non-utf8-upload-api.md) — The desktop checks dropped files, but a caller
  of the client library can still attach a file from an unsupported folder without a refusal.

- [`trailing-voice-upload-strip-focus.md`](trailing-voice-upload-strip-focus.md) — While reading attachment errors with
  the keyboard, the next scroll key can go to the terminal when a recording finishes, even though the messages are still
  there.

- [`trailing-disconnected-paste-deferred.md`](trailing-disconnected-paste-deferred.md) — A paste requested while a
  terminal or direct agent is disconnected can upload a file and insert its path after reconnecting without a new
  request.

- [`trailing-invalid-path-label-work.md`](trailing-invalid-path-label-work.md) — Pasting many files from unsupported
  folders twice can stall the window while it checks for duplicate messages.

- [`trailing-dropped-stream-upload-path.md`](trailing-dropped-stream-upload-path.md) — If the terminal disconnects as a
  file finishes uploading, the file can be on the host without its path appearing anywhere.

- [`trailing-upload-message-click-through.md`](trailing-upload-message-click-through.md) — As an upload finishes,
  clicking its message can click the program behind it.

- [`trailing-attachment-drag-new-program.md`](trailing-attachment-drag-new-program.md) — Holding the mouse on a message
  across reconnection can start a drag in a different screen or program.

- [`trailing-form-submit-warning-summary.md`](trailing-form-submit-warning-summary.md) — The short specification permits
  a form where the escaped answer scrolls away and nothing by Submit tells the user to check it.

- [`trailing-mixed-width-hidden-count.md`](trailing-mixed-width-hidden-count.md) — A long folder with both wide and
  narrow characters can have more or fewer characters left to read than the card and screen reader say.

- [`trailing-suggested-answer-painted-test.md`](trailing-suggested-answer-painted-test.md) — A form could stop visibly
  spelling out a hidden character in a suggested answer while its screen-reader label remains correct, and the test
  would pass.

- [`trailing-overflow-test-one-pixel.md`](trailing-overflow-test-one-pixel.md) — A correct approval card can fail the
  layout test if its content ends one pixel below the visible area.

- [`trailing-sandbox-shared-checkout-summary.md`](trailing-sandbox-shared-checkout-summary.md) — A reader implementing
  the short rule would tell users that deleting one of two sessions sharing a checkout permanently deletes that
  checkout.

- [`trailing-resume-edit-yolo-test.md`](trailing-resume-edit-yolo-test.md) — A regression that silently resets a
  template’s answer when the resume command is cleared would pass the new test.

- [`trailing-approval-blank-lines-test.md`](trailing-approval-blank-lines-test.md) — The test says it checks the space
  left by an empty line, but would miss a change that removes that space.

- [`trailing-uninstall-note-role-test.md`](trailing-uninstall-note-role-test.md) — The warning could lose its note role
  or be drawn twice while the test still passes.

- [`trailing-claude-restart-command-fixture.md`](trailing-claude-restart-command-fixture.md) — The card test would miss
  a regression that removed the required integration argument from a user-written start or resume command.

- [`trailing-blank-resume-command-manual.md`](trailing-blank-resume-command-manual.md) — The detailed compatibility rule
  can still be read as requiring an explicit safety choice when an agent clears a saved resume command.

- [`trailing-approval-line-position-ids.md`](trailing-approval-line-position-ids.md) — New screen-reader labels are
  identified by their positions. No current state mix-up demonstrated because a pending approval's text is fixed.

- [`trailing-stale-gpu-timestamps.md`](trailing-stale-gpu-timestamps.md) — A benchmark that continues after a GPU
  readback error can silently report counts from the wrong frames.

- [`trailing-gpu-timing-test-no-queries.md`](trailing-gpu-timing-test-no-queries.md) — A broken GPU timer can pass the
  benchmark regression test even if it stops measuring every frame.

- [`trailing-linux-renderer-overrides.md`](trailing-linux-renderer-overrides.md) — Users who selected a GPU or adjusted
  text contrast through the previous renderer’s environment variables silently get defaults after upgrading.

- [`trailing-snapshot-visibility-source-test.md`](trailing-snapshot-visibility-source-test.md) — A regression hiding a
  stale window visibility value from maintainers would pass the new test.

- [`trailing-work-group-product-summary.md`](trailing-work-group-product-summary.md) — Someone implementing only the
  product summary could leave loaded work spread over many rows or hide a failed command behind a duration.

- [`trailing-restored-tool-reading-position.md`](trailing-restored-tool-reading-position.md) — When details arrive late
  for an answered question, work the user is reading can fold closed as earlier history drops away.

- [`trailing-late-details-new-line-indicator.md`](trailing-late-details-new-line-indicator.md) — A reader who scrolls up
  can miss the new-lines indicator for the next message when the agent clears the last detail of a completed question.

- [`trailing-repeated-start-open-group.md`](trailing-repeated-start-open-group.md) — A reader can return to find the
  work they opened closed and later work they never opened expanded instead.

- [`trailing-late-read-fold-scroll.md`](trailing-late-read-fold-scroll.md) — While reading an open stretch of work, a
  reader can be moved into older output when adjacent reads finish and fold together.

- [`trailing-hidden-work-stuck-reading.md`](trailing-hidden-work-stuck-reading.md) — Opening the work row for a question
  can stop automatic scrolling even after the row disappears. There is then no row to close to resume following.

- [`trailing-generated-work-duration-test.md`](trailing-generated-work-duration-test.md) — A regression showing the same
  elapsed time on two stretches of one turn can pass the test intended to catch it.

- [`trailing-thought-drawer-replay-test.md`](trailing-thought-drawer-replay-test.md) — The replay test can pass if
  thoughts open unexpectedly on reattachment.

- [`trailing-unfinished-count-paint-test.md`](trailing-unfinished-count-paint-test.md) — The test would miss a heading
  that hides unfinished work even with room for the whole message.

- [`trailing-repeated-start-count-summary.md`](trailing-repeated-start-count-summary.md) — Following the GUI summary
  alone could make a repeated tool report look like a second command or place its failure on the wrong work row.

- [`trailing-work-folding-synthetic-font.md`](trailing-work-folding-synthetic-font.md) — The checks that folding work
  leaves a link inactive under a stationary pointer and keeps a panned table in place miss layout errors specific to the
  actual font.

- [`trailing-narrow-drawer-exit-unknown.md`](trailing-narrow-drawer-exit-unknown.md) — In a narrow pane a completed
  command with no output can show a shortened exit warning where one with output keeps the whole warning.

- [`trailing-clamped-unread-count.md`](trailing-clamped-unread-count.md) — When closing a large inner drawer lets the
  entire conversation fit again, the new-lines button can still cover the output it points to.

- [`trailing-disconnected-thinking-heading.md`](trailing-disconnected-thinking-heading.md) — If the session disconnects
  during a thought, the last work row can indefinitely tell the reader the agent is still thinking.

- [`trailing-form-activity-turn-contract.md`](trailing-form-activity-turn-contract.md) — The interface specification and
  test disagree about an idle agent’s question. No current user-visible omission is established.

- [`trailing-clipped-plan-waiting-count.md`](trailing-clipped-plan-waiting-count.md) — At narrow widths a user answering
  questions can lose the plan or how many questions remain.

- [`trailing-approval-frame-focus-test.md`](trailing-approval-frame-focus-test.md) — The test promises that the user can
  keep typing throughout a turn but could miss their draft disappearing when the agent finishes.

- [`trailing-forgotten-tool-clock.md`](trailing-forgotten-tool-clock.md) — When many tools overlap, a finished command
  can keep counting seconds on the activity line, even during later turns.

- [`trailing-stale-waiting-count.md`](trailing-stale-waiting-count.md) — A stopped connection can still claim several
  requests are waiting.

- [`trailing-narrow-activity-line-test.md`](trailing-narrow-activity-line-test.md) — The check credited with protecting
  the narrow activity line can miss losing its key information.

- [`trailing-reconnect-tool-start-test.md`](trailing-reconnect-tool-start-test.md) — Reconnect timing check misses a
  tool clock restored from the wrong start.

- [`trailing-isolated-clock-scroll-test.md`](trailing-isolated-clock-scroll-test.md) — The isolated tool-clock test
  never scrolls away from the newest output.

- [`sleep-before-compound-stop.md`](sleep-before-compound-stop.md) — If the sandbox goes to sleep while Farhelm checks
  activity and you move on, the session can still be running on resume without any notice that Stop was skipped.

- [`hidden-row-suspend-retry.md`](hidden-row-suspend-retry.md) — A session can say to choose Suspend again even when its
  sandbox already suspended or is being deleted.

- [`marked-suspend-summary-routing.md`](marked-suspend-summary-routing.md) — Following the short rules could replace the
  reason on each marked session with a single notice when Farhelm cannot read the session list.

- [`vanished-delete-sender.md`](vanished-delete-sender.md) — If the session used to request a whole sandbox Delete
  disappears just before the helm handles it, the sandbox can remain billable and its other marked sessions lose their
  marks without explanation.

- [`hosts-erases-compound-stop.md`](hosts-erases-compound-stop.md) — Someone who follows a marked Suspend with Stop and
  suspend, then opens Hosts, can return to a suspended container with no indication that Stop never went ahead.

- [`partial-list-delete-recheck.md`](partial-list-delete-recheck.md) — When a sandbox starts deleting while a second
  question is open, confirming can send another Delete instead of explaining why it cannot start.

- [`close-errors-crowd-terminal.md`](close-errors-crowd-terminal.md) — After several failed closes, the errors can push
  the terminal or recovery controls out of sight. There is no way to scroll through or dismiss the lines.

- [`retry-erases-close-warning.md`](retry-erases-close-warning.md) — If the user retries and switches sessions before
  the retry finishes, a recent failure can disappear permanently even if the retry never returns.

- [`first-wheel-sweep-preview.md`](first-wheel-sweep-preview.md) — Start a Shift drag within one row and scroll the list
  beneath it. The selected sessions can change for the first time as the mouse button is released.

- [`hosts-suspend-terminal-race.md`](hosts-suspend-terminal-race.md) — New terminal can still send during Suspend from
  Hosts or when a marked suspension includes a sibling session.

- [`damaged-tab-reload-summary.md`](damaged-tab-reload-summary.md) — The short tab recovery rule still leaves out which
  damaged record blocks Delete and what the user can do instead.

- [`late-roster-restores-shell.md`](late-roster-restores-shell.md) — A returning host can switch the recovery pane to a
  remembered shell after the user has already interacted

- [`returning-host-blank-main.md`](returning-host-blank-main.md) — After a host outage the shell can still be selected,
  but switching back to the agent can show an empty pane instead of the recovery explanation.

- [`recording-first-send-after-recovery.md`](recording-first-send-after-recovery.md) — After an agent returns behind a
  shell tab, sending a kept recording can falsely report disconnection on the first try.

- [`checkout-template-guide-routing.md`](checkout-template-guide-routing.md) — A checkout numbering change can miss the
  page that explains how templates choose a folder.

- [`checkout-base-stale-conflict.md`](checkout-base-stale-conflict.md) — When numbering runs out, applying a template
  using that last displayed name as a new base can leave the launcher reporting the old conflict even with the next
  folder free.

- [`timeout-unlocks-tab-removal.md`](timeout-unlocks-tab-removal.md) — On a slow start, cleanup of old tabs can overlap
  launches despite the promised exclusion. No actual loss demonstrated.

- [`delete-retry-forgets-foreign-root.md`](delete-retry-forgets-foreign-root.md) — Unverified after investigation. After
  Delete warns that a program survived, retrying might remove the session while the program still runs. Whether that
  program can survive the terminal hangup remains unverified.

- [`survivor-order-test.md`](survivor-order-test.md) — The order check passes even if the list of surviving programs
  starts coming out in arbitrary discovery order.

- [`visible-foreign-stat-failure.md`](visible-foreign-stat-failure.md) — Delete can say cleanup succeeded while a
  program it just found running as another user still runs if a process check fails temporarily.

- [`restart-removes-claude-proof.md`](restart-removes-claude-proof.md) — A Restart of an unconfirmed launch can start
  fresh despite a finished-turn report waiting on disk when the transcript is not visible to Farhelm.

- [`empty-exported-marker-test.md`](empty-exported-marker-test.md) — The new test can pass even if the shell inherits an
  empty agent label.

- [`helper-lookup-error-passes.md`](helper-lookup-error-passes.md) — A failed inspection can hide a helper left running
  by a failed Codex launch in the regression suite.

- [`delayed-probe-misses-closed-output.md`](delayed-probe-misses-closed-output.md) — If the shell starts too late, the
  timeout test can pass without exercising the wait after output closes.

- [`decoy-unreadable-state-test.md`](decoy-unreadable-state-test.md) — The test can pass without proving Stop ended the
  doubly labelled process if the test runner cannot read its state.

- [`restart-card-never-returns.md`](restart-card-never-returns.md) — If the new terminal host disappears immediately
  after Restart with, the open session can stay without its recovery card even after the host reports the missing
  terminal.

- [`checkout-replay-detachment-test.md`](checkout-replay-detachment-test.md) — A retry could leave a failed session
  disconnected from its checkout and the revised test would pass.

- [`capture-warning-after-exit.md`](capture-warning-after-exit.md) — A session can still get a missing conversation
  warning after its agent has exited.

- [`marked-replace-recovery-advice.md`](marked-replace-recovery-advice.md) — A session shown as stopped can repeatedly
  refuse Replace with no actionable explanation when the agent socket folder needs repair.

- [`first-list-before-host-chime.md`](first-list-before-host-chime.md) — Adding a host whose session was already waiting
  can still play a waiting sound for old news.

- [`deleted-host-sound-state.md`](deleted-host-sound-state.md) — Repeatedly creating and deleting disposable
  environments gradually grows the desktop app's memory use even when the host list returns to its original size.

- [`never-seen-restored-summary.md`](never-seen-restored-summary.md) — Following the summary alone would mark a restored
  session read after its first automatic read failed, despite the full rule saying it stays unread.

- [`scan-cap-blocks-spare-cleanup.md`](scan-cap-blocks-spare-cleanup.md) — At the very high folder limit, ordinary
  leftover copies stop being cleaned up for every repository under the same owner. New failed builds keep adding more,
  even across restarts.

- [`unsigned-fast-forward-summary.md`](unsigned-fast-forward-summary.md) — The short rule omits the exception that lets
  a checkout start when Git normally refuses unsigned merges. The shipped code handles it.

- [`overwrite-fsmonitor-summary.md`](overwrite-fsmonitor-summary.md) — A future implementation could follow the short
  rule and unexpectedly run the user’s monitor in the hidden checkout during inspection. The current code suppresses it.

- [`undo-agent-loses-model.md`](undo-agent-loses-model.md) — Undoing an agent switch loses the model text that was
  waiting for an agent

- [`sequence-revives-model.md`](sequence-revives-model.md) — A template sequence can bring back a typed model that an
  intermediate agent should clear

- [`current-tab-drops-template.md`](current-tab-drops-template.md) — Clicking the current tab can discard a waiting
  template when a checkout name advances before redraw

- [`model-press-launches-without-template.md`](model-press-launches-without-template.md) — A Launch press that applies a
  highlighted model can drop a waiting template and still launch on release

- [`escape-model-label-insertion.md`](escape-model-label-insertion.md) — With focus still in the model field, moving to
  the end before typing can append the new model to “Harness default” and apply the combined text as a custom model.

- [`unknown-launch-cleanup-denial.md`](unknown-launch-cleanup-denial.md) — A sandbox or container may still be running
  the requested session when Farhelm says “Not launched.” Retrying can start a second copy.

- [`guarded-answer-visible-folder.md`](guarded-answer-visible-folder.md) — A reconnect can change the folder displayed
  while the question is open. If the first folder becomes available again, Start guarded can launch there instead of the
  folder the user just saw.

- [`preview-erases-template-refusal.md`](preview-erases-template-refusal.md) — If a shortcut fails while a guarded
  launch waits for its folder, the folder error can erase the explanation for why the shortcut did nothing.

- [`cleared-command-carriage-return.md`](cleared-command-carriage-return.md) — Pasting a previously cleared post-clone
  command on Wayland can restore hidden carriage returns

- [`paste-consumes-adjacent-newline.md`](paste-consumes-adjacent-newline.md) — A Wayland paste ending in a lone carriage
  return can consume an existing line break

- [`wayland-form-paste-undo.md`](wayland-form-paste-undo.md) — Pasting Windows text from another app on Wayland can
  erase the entire form field’s Undo history

- [`hidden-prompt-reapply-unlock.md`](hidden-prompt-reapply-unlock.md) — A freshly loaded prompt can look like ordinary
  editable text even when it contains hidden characters.

- [`paste-warning-second-read.md`](paste-warning-second-read.md) — A separate clipboard read can suppress a real
  late-paste warning or report a failed paste as late

- [`unavailable-keeps-pending-uploads.md`](unavailable-keeps-pending-uploads.md) — Keeping a late-paste warning alive
  can also keep unrelated queued uploads alive across an unavailable session

- [`agent-replacement-pending-paste.md`](agent-replacement-pending-paste.md) — A paste still waiting when the old agent
  ends can land in the replacement agent’s draft without warning if reconnect skips the exit event.

- [`hidden-code-caret-jump.md`](hidden-code-caret-jump.md) — Completing a hidden-character code in the middle of a
  prompt can move the caret several characters into the following text

- [`same-model-pick-remains-edited.md`](same-model-pick-remains-edited.md) — A picked model containing hidden characters
  can stay editable instead of showing the read-only hint.

- [`wayland-paste-exceptions-summary.md`](wayland-paste-exceptions-summary.md) — The short paste rule still calls for a
  warning even when a paste failed or was already discarded.

- [`covered-transcript-link-hover.md`](covered-transcript-link-hover.md) — A link under a card can regain its underline
  or destination display even though the pointer is over the card.

- [`proxyjump-shell-path.md`](proxyjump-shell-path.md) — A jump host can still fail to sign in if the shell changes
  which SSH client is available.

- [`replacement-link-deadline-summary.md`](replacement-link-deadline-summary.md) — Following the summary alone could
  leave a sign-in waiting indefinitely when the host keeps changing links.

- [`short-login-link-long-line.md`](short-login-link-long-line.md) — A host waiting for browser confirmation can time
  out with no notice if SSH prints the link alongside a long message.

- [`stale-owner-refusal-peer-proof.md`](stale-owner-refusal-peer-proof.md) — Setup that finds Farhelm already running
  can report success even when the fresh sessions connection failed.

- [`local-host-duplicate-summary.md`](local-host-duplicate-summary.md) — Following the Add summary could let a name
  collision reach SSH before telling the user it cannot be registered.

- [`cancelled-browser-login-completes.md`](cancelled-browser-login-completes.md) — Pressing Cancel while the browser
  check finishes can still connect the host without an explicit retry.

- [`setup-finishes-during-browser-question.md`](setup-finishes-during-browser-question.md) — A Tailscale setup that
  finds Farhelm running can finish after 30 seconds while the user still has time to confirm the browser check.

- [`repeated-browser-link-test.md`](repeated-browser-link-test.md) — A regression that needlessly replaces the user's
  open notice when the same link repeats could escape the test.

- [`setup-validates-old-connection.md`](setup-validates-old-connection.md) — Setup can report success on the original
  machine without checking the sessions connection that replaces it.

- [`signin-spelling-gate-test.md`](signin-spelling-gate-test.md) — A regression allowing two names for the same machine
  to prompt simultaneously would pass the test.

- [`ssh-banner-summary.md`](ssh-banner-summary.md) — A client following only the sign-in summary could leave users
  waiting for a browser check that never appears.

- [`two-browser-links-one-line.md`](two-browser-links-one-line.md) — The user can be left with the old browser check
  even though SSH printed a newer one.

- [`retry-uses-old-alias.md`](retry-uses-old-alias.md) — Rename an unavailable host while it is reconnecting and a later
  connection can tell you to update a host under the old name, even one now used for another entry.

- [`repeated-link-after-question.md`](repeated-link-after-question.md) — If SSH repeats a browser address after the user
  answers a different question, the user no longer has a link to open and sign-in can time out.

- [`linked-parent-removes-kept-hook.md`](linked-parent-removes-kept-hook.md) — A hook listed as staying on the host can
  disappear with the program.

- [`hook-newline-blocks-uninstall.md`](hook-newline-blocks-uninstall.md) — Farhelm can refuse to uninstall a host
  because of a hook file it only needs to list.

- [`removed-program-listed-as-data.md`](removed-program-listed-as-data.md) — A file where Farhelm expects a data folder
  is reported as retained data even if uninstall just deleted it.

- [`retained-hook-removal-summary.md`](retained-hook-removal-summary.md) — The remote uninstall summary still omits how
  to remove the hooks Farhelm leaves behind.

- [`two-supervisors-one-restart.md`](two-supervisors-one-restart.md) — If uninstall stops supervisors for two data
  folders and then fails, the message tells the user to reopen the app once. Sessions in the other folder remain without
  their supervisor.

- [`invalid-generation-unrecorded-removal.md`](invalid-generation-unrecorded-removal.md) — A damaged Mac receipt can let
  uninstall remove files without leaving the marker that tells the app an uninstall was interrupted.

- [`indented-error-cut-marker.md`](indented-error-cut-marker.md) — When a long startup diagnostic is padded, the error
  can replace a useful earlier line with whitespace and a cut marker.

- [`grid-ready-contract-routing.md`](grid-ready-contract-routing.md) — A future review of the typing delay can miss the
  rules for determining when the terminal is ready.

- [`cut-list-skips-remount-retry.md`](cut-list-skips-remount-retry.md) — Open a background session while its host is
  offline. If the host’s first list omits it and the next includes it, the session can keep waiting up to 30 seconds to
  reconnect even once shown again.

- [`restart-misreported-as-deletion.md`](restart-misreported-as-deletion.md) — During Restart or an upload, reconnecting
  can wrongly say the session was deleted or is being stopped.

- [`stderr-multibyte-boundary-test.md`](stderr-multibyte-boundary-test.md) — The test can pass if the code that prevents
  a crash on a split character is removed. The current implementation handles this case.

- [`inflight-return-skips-backoff.md`](inflight-return-skips-backoff.md) — Opening a background session while it is
  already trying to reconnect can trigger an extra immediate attempt after the host refuses that try.

- [`restarted-agent-receives-recording.md`](restarted-agent-receives-recording.md) — If an agent restarts during a voice
  upload, the recording can move into the new draft without being sent.

- [`single-row-gap-redraw.md`](single-row-gap-redraw.md) — A one-row terminal can recover correctly but the
  specification would require shrinking it below the smallest supported size.

- [`adoption-restores-old-manager.md`](adoption-restores-old-manager.md) — Adopting a replacement host can leave it
  labelled as managed by the old host’s Farhelm and keep it out of automatic updates.

- [`update-owner-warning-summary.md`](update-owner-warning-summary.md) — Someone implementing the short Update rules can
  leave out the warning that updating a shared host may disconnect another Farhelm.

- [`skew-owner-identity-summary.md`](skew-owner-identity-summary.md) — The connection spec promises to identify another
  Farhelm in a case where Hosts deliberately gets no owner information.

- [`manager-persistence-fixtures.md`](manager-persistence-fixtures.md) — A regression that forgets which hosts this
  Farhelm managed on restart could stop automatic updates without breaking the test that promises to cover it.

- [`legacy-auto-update-summary.md`](legacy-auto-update-summary.md) — Following the short rule would stop some existing
  hosts from receiving automatic updates after upgrading Farhelm, despite the explicit decision to keep updating them.

- [`manager-export-fixture.md`](manager-export-fixture.md) — Tests can miss an export carrying this installation’s host
  management history into a settings bundle.

- [`batch-owner-exception-test.md`](batch-owner-exception-test.md) — Update all could start skipping older hosts known
  to belong to another Farhelm while every test cited for that exception passes.

- [`offline-uninstall-other-owner.md`](offline-uninstall-other-owner.md) — After a restart, Farhelm can offer and finish
  removing a host’s software even though it remembers another Farhelm manages it and the user never took over.

- [`environment-session-permission-help.md`](environment-session-permission-help.md) — Turning on Run farhelm commands
  in a session-owned environment shows a misleading description of which sessions its agents can manage.

- [`handshake-misreported-as-connected.md`](handshake-misreported-as-connected.md) — If the connection drops just after
  the first handshake, both settings pages say the host connected even though it never became usable.

- [`update-retargets-immutable-host-advice.md`](update-retargets-immutable-host-advice.md) — Update can tell users to
  fix a destination their host has no setting for.

- [`session-retargets-immutable-host-advice.md`](session-retargets-immutable-host-advice.md) — A session action or
  creation on a host with a changed or missing identity can suggest remedies absent from Hosts.

- [`credentials-discard-unseen-press.md`](credentials-discard-unseen-press.md) — A press begun on empty space as a
  refused save brings Discard back can still discard the unsaved choices.

- [`version-probe-wrong-command.md`](version-probe-wrong-command.md) — Hosts can pair a failed version check with the
  wrong SSH command and exit status

- [`version-probe-command-test.md`](version-probe-command-test.md) — The fallback test can pass with the wrong command
  in Hosts

- [`agent-dead-link-routing.md`](agent-dead-link-routing.md) — A future change to which SSH connections accept agent
  requests could skip review of how long agents wait for a vanished helm.

- [`version-probe-success-summary.md`](version-probe-success-summary.md) — Someone following the summary alone could
  show a successful version check as the command that failed.

- [`version-retry-takeover-loop.md`](version-retry-takeover-loop.md) — A version-only retry can send the user back to
  Take Over indefinitely while hiding the failed SSH command

- [`relay-pending-stop-test.md`](relay-pending-stop-test.md) — The relay test can pass if admitting a new connection
  prematurely fails the old pending stop

- [`early-wake-failure-test.md`](early-wake-failure-test.md) — The early wake failure test can pass even if the launcher
  forgets a failure before Resume replies

- [`unseen-resume-press.md`](unseen-resume-press.md) — A click begun on empty space can resume a suspended host without
  an intentional press on Resume.

- [`first-wake-reports-host-change.md`](first-wake-reports-host-change.md) — If setup recorded where Farhelm is
  installed but the sandbox suspended before its first successful handshake, launching can resume the same machine and
  then wrongly tell the user it changed.

- [`long-startup-log-hides-reason.md`](long-startup-log-hides-reason.md) — A long error or backtrace leaves the user
  with only a log path when the supervisor exits.

- [`installer-starts-after-optout.md`](installer-starts-after-optout.md) — Turning off automatic updates just before
  installation can still leave the next version installed for the next launch.

- [`release-probe-after-optout.md`](release-probe-after-optout.md) — A background check can still contact the release
  site after the setting is saved off.

- [`marks-license-owner-routing.md`](marks-license-owner-routing.md) — A future change to the license file can miss the
  app code that embeds it in review routing.

- [`marker-removal-teardown-routing.md`](marker-removal-teardown-routing.md) — Review routing can miss the desktop
  supervisor exception when changing how children inherit the session.

- [`manual-check-skips-newer-release.md`](manual-check-skips-newer-release.md) — If an earlier version waits for
  restart, a manual check can say Update ready without installing the newer release it just found.

- [`mac-skew-takeover-summary.md`](mac-skew-takeover-summary.md) — The spec promises a Mac user can open the app and
  take over even when the supervisor speaks another protocol and startup refuses.

- [`startup-wait-summary.md`](startup-wait-summary.md) — A startup implementation following the short rule could wait
  out a dead supervisor or discard the only explanation for a timeout.

- [`helm-exit-recovery-summary.md`](helm-exit-recovery-summary.md) — The short rule allows an alert saying only that
  Farhelm stopped, leaving users unsure whether their sessions survived or what to do.

- [`empty-mac-locale-summary.md`](empty-mac-locale-summary.md) — A future implementation could leave Mac sessions with
  no UTF-8 default when the launcher supplies empty language variables.

- [`rotated-log-open-failure.md`](rotated-log-open-failure.md) — If Farhelm moves the supervisor log and cannot open a
  new one, it can direct you to the wrong log.

- [`restart-natural-exit-label-test.md`](restart-natural-exit-label-test.md) — A regression showing a restarted agent as
  stopped by the user until the next background pass would now pass this test.

- [`widened-pin-primary-reason.md`](widened-pin-primary-reason.md) — Reviewers scanning file lines can miss that a
  follow-up requires reading additional rules. Only an alternate reason and the top note show the change.

- [`mac-socket-path-spaces.md`](mac-socket-path-spaces.md) — A developer using a temporary folder with two consecutive
  spaces in its path gets a failing cleanup test even when the host is present.

- [`optional-sample-skips-desktop-check.md`](optional-sample-skips-desktop-check.md) — The host can accept the main
  upgrade checks despite a contradictory app identity in the optional session check.

- [`blocked-feedback-progress.md`](blocked-feedback-progress.md) — The maintainer sees two checks as still ahead even
  when the release test can no longer run them.

- [`reopen-before-quit-identity.md`](reopen-before-quit-identity.md) — A historical upgrade can pass reopening even when
  the app changed between the last desktop check and the actual before-Quit measurement.

- [`native-zoom-failure-classification.md`](native-zoom-failure-classification.md) — The same measured failure that
  Skydive reports as broken can be recorded as inconclusive in the native runner.

- [`finder-after-missed-zoom.md`](finder-after-missed-zoom.md) — The release test can blame the app for one lost
  double-click before the operator can check whether the gesture reached the test Mac.

- [`unissued-stage-blocks-advance.md`](unissued-stage-blocks-advance.md) — After a failed handoff that nobody received,
  the coordinator cannot use the usual transition to the next independent pair and asks for a stopped reply that cannot
  exist.

- [`relay-assertion-before-delivery.md`](relay-assertion-before-delivery.md) — The new assertion can miss a request
  forwarded before a local refusal, especially for the last verb.

- [`tab-command-silent-agent-observer.md`](tab-command-silent-agent-observer.md) — The test can miss a copy of a shell
  command sent to the agent.

- [`displaced-client-refusal-test.md`](displaced-client-refusal-test.md) — A test described as showing that the
  displaced window stops sending can pass even when it still sends. The supervisor independently drops the text.

- [`resize-detach-order-test.md`](resize-detach-order-test.md) — The two tests show that the new window keeps its size.
  Their revised explanations attribute that result to a particular order of events that the tests cannot establish.

- [`snapshot-late-status-success.md`](snapshot-late-status-success.md) — A billed snapshot job can continue beyond its
  stated wait and proceed on a late answer.

- [`snapshot-status-retry-summary.md`](snapshot-status-retry-summary.md) — Following the summary alone would let a
  single temporary failure end a billed build.

- [`reconcile-storage-cause.md`](reconcile-storage-cause.md) — A failed recipe job can report only that it could not
  record the old sandbox, leaving no underlying reason in its diagnostic.

- [`timeout-detaches-reached-key-write.md`](timeout-detaches-reached-key-write.md) — Unverified after investigation.
  After a timeout, retrying recipe deletion might show an outdated key warning if the retry overtakes a pending write.

- [`snapshot-early-timeout-test.md`](snapshot-early-timeout-test.md) — Tests would miss a change that gives up on a
  temporary outage too soon. The outage recovery tests have the same gap.

- [`missing-only-stale-rebuild-error.md`](missing-only-stale-rebuild-error.md) — A host can still fail setup with a
  previous rebuild’s error despite a usable snapshot. A waiter can also join a retry and report its failed step.

- [`unrequested-sandbox-refusal-list.md`](unrequested-sandbox-refusal-list.md) — The documented list would allow a
  future change to contact Tensorlake for a host that has never asked for a sandbox.

- [`copied-state-retry-advice.md`](copied-state-retry-advice.md) — Changing the recipe image and rerunning setup as
  instructed can buy another preparation of the same unusable snapshot.

- [`orphan-preparation-restored.md`](orphan-preparation-restored.md) — A recipe deletion that stops for consent can
  leave a stale preparation listed and billable after its source was replaced.

- [`legacy-key-write-deadline.md`](legacy-key-write-deadline.md) — Checking a replacement key can keep Settings waiting
  beyond the promised bound when one lookup stalls.

- [`lifecycle-id-key-not-recorded.md`](lifecycle-id-key-not-recorded.md) — Farhelm can ask to forget a sandbox after the
  same key successfully suspended it and the sandbox subsequently disappeared.

- [`builder-sender-rule-summary.md`](builder-sender-rule-summary.md) — Following the summary alone can lead a maintainer
  to clean up the wrong project's builder and lose track of a billed machine.

- [`skipped-key-check-summary.md`](skipped-key-check-summary.md) — A caller can read an empty result as confirmation
  that the saved key still sees all resources, even after that key has stopped working.

- [`forget-offer-exclusions-summary.md`](forget-offer-exclusions-summary.md) — The short product and module rules omit
  the wait before users can forget a sandbox that may still be starting.

- [`recent-create-full-consent-test.md`](recent-create-full-consent-test.md) — The test can miss a regression that
  forgets a still-starting machine when consent covers its record.

- [`session-delete-forget-header-test.md`](session-delete-forget-header-test.md) — A regression offering to forget a
  sandbox from session Delete could pass the new test.

- [`cancel-detaches-create-conversion.md`](cancel-detaches-create-conversion.md) — Cancelling a build can leave a record
  update pending and may lead to a redundant question during deletion.

- [`settle-boundary-billed-work.md`](settle-boundary-billed-work.md) — A setup rerun can start billed work for a host
  whose earlier creation the saved key cannot settle.

- [`pending-create-key-atomicity-summary.md`](pending-create-key-atomicity-summary.md) — A restart between two writes
  could leave a new pending sandbox impossible to settle as absent even with its original key.

- [`post-termination-key-refusal.md`](post-termination-key-refusal.md) — If Tensorlake rejects the key partway through
  Delete sandbox, Hosts can tell the user to retry without offering to forget the entry.

- [`prepared-source-legacy-key.md`](prepared-source-legacy-key.md) — Farhelm can forget which key worked for an old
  snapshot even after using it to build a preparation or create a host.

- [`shared-store-forget-policy.md`](shared-store-forget-policy.md) — No current incorrect deletion shown. The rule for
  which machines can be forgotten is split from the host kind's other decisions.

- [`dual-provider-cleanup-question.md`](dual-provider-cleanup-question.md) — Deleting a recipe can ask about Tensorlake
  alone even though a container image also needs a decision. The user learns that only on retry.

- [`rerun-key-fingerprint-test.md`](rerun-key-fingerprint-test.md) — The new regression test can pass if a failed rerun
  changes which API key may settle a missing sandbox.

- [`session-forget-surface-summary.md`](session-forget-surface-summary.md) — Following the summary could put a forget
  question on session Delete or Retry, where the user should be directed to Hosts.

- [`key-warning-unnamed-resources.md`](key-warning-unnamed-resources.md) — A generic warning could leave the user unable
  to tell which billed resources a replacement key might not reach.

- [`oversize-snapshot-consent.md`](oversize-snapshot-consent.md) — A recipe with many inaccessible old snapshots can ask
  the user to forget them and then reject the answer every time, even with the API key cleared.

- [`rerun-loses-first-key-lookup.md`](rerun-loses-first-key-lookup.md) — On an upgraded host, a sandbox disappearing
  between setup checks can prompt a needless key change.

- [`retry-window-stale-key.md`](retry-window-stale-key.md) — If an upgraded sandbox disappears during retries, Hosts can
  temporarily recommend changing a working key.

- [`sandbox-timeout-loses-key-advice.md`](sandbox-timeout-loses-key-advice.md) — When the saved key cannot see a sandbox
  and connecting hangs, Hosts can show only a timeout, leaving out the advice to restore a working key or delete the
  host.

- [`rebuild-skips-preparation-cleanup.md`](rebuild-skips-preparation-cleanup.md) — Settings can lead a user to pay for
  another snapshot build expecting it to clean up an old temporary sandbox. Even after restoring the original key, that
  build can leave the request untouched.

- [`moved-on-host-prompt-rule.md`](moved-on-host-prompt-rule.md) — Following the general confirmation rule alone would
  open a second question while the user is doing something else.

- [`opener-watchdog-test.md`](opener-watchdog-test.md) — The test would miss a browser wait long enough to disconnect
  the window.

- [`late-open-restores-reaped-tab.md`](late-open-restores-reaped-tab.md) — A short-lived shell can leave a dead tab in
  the strip until the next poll even after the host has reported its exit.

- [`reversed-filter-callbacks.md`](reversed-filter-callbacks.md) — After two quick changes, status sounds can go quiet
  and the window can show the wrong filter name for an empty list and no longer recognize when the open session
  disappears.

- [`removal-deadline-result-promise.md`](removal-deadline-result-promise.md) — Users waiting for a removal that
  subsequently fails can be told to expect a result that will never appear in Hosts.

- [`late-stop-clears-restarted-tabs.md`](late-stop-clears-restarted-tabs.md) — When another caller restarts a session,
  an earlier Stop can make the new run look finished and hide tabs until another host refresh.

- [`oversize-route-registration-contract.md`](oversize-route-registration-contract.md) — The new contract overstates
  what a local size refusal guarantees. Moving all registration after sending to follow that reading could lose early
  stream data.

- [`disconnect-during-tab-recording.md`](disconnect-during-tab-recording.md) — If the window disconnects as the helm
  records a tab change, the next window can briefly see an older tab list overwrite the change.

- [`filter-backlog-starves-host-work.md`](filter-backlog-starves-host-work.md) — Changing filters repeatedly while the
  window catches up can stall unrelated actions, including one whose host has already answered.

- [`running-filter-hides-stop-warning.md`](running-filter-hides-stop-warning.md) — Stop a different running session
  while viewing Running and the row disappears even when a tab could not be closed. There is no visible warning that
  part of the work is still running.

- [`automatic-admission-before-confirmation.md`](automatic-admission-before-confirmation.md) — Unverified after
  investigation. The user could see a busy refusal for a host being updated automatically by the same click.

- [`reopened-container-stale-delete.md`](reopened-container-stale-delete.md) — Closing and reopening Settings during
  container deletion can leave a deleted container listed until Refresh.

- [`failed-discovery-late-cleanup.md`](failed-discovery-late-cleanup.md) — After a slow deletion and a listing outage, a
  sandbox can still offer Delete even though Farhelm received evidence of cleanup.

- [`watchdog-rule-citation.md`](watchdog-rule-citation.md) — The review trail points readers to the wrong contract for
  when a stalled command resets the window.

- [`reopened-sandbox-cleaning-status.md`](reopened-sandbox-cleaning-status.md) — Close Settings during a sandbox
  deletion and reopen it before the deletion finishes. Even a timely success can leave the new page showing cleanup in
  progress.

- [`queued-update-key-summary.md`](queued-update-key-summary.md) — Following the shorter rule could let a second Update
  start on a fifth host while it waits for the first four checks.

- [`absent-container-delete-test-comment.md`](absent-container-delete-test-comment.md) — The test describes the wrong
  result for someone retrying cleanup of a container that is already gone.

- [`terminal-first-message-bound-test.md`](terminal-first-message-bound-test.md) — The regression tests can miss the old
  five-second cutoff returning on a slow upload. The current implementation uses the correct delay.

- [`upload-queue-isolation-summary.md`](upload-queue-isolation-summary.md) — A future change could disconnect unrelated
  terminals on a single failed upload while still following the short spec. The present implementation isolates the
  failure.

- [`replay-wait-viewer-test.md`](replay-wait-viewer-test.md) — A longer delay on the host before showing a recovering
  terminal can now pass the test even if it exceeds the host’s promised wait.

- [`duplicated-viewer-deadline.md`](duplicated-viewer-deadline.md) — The viewer’s timeout is copied into host code. A
  future client adjustment can leave the host’s explanation of when terminals retry wrong.

- [`upload-prefix-ack-test.md`](upload-prefix-ack-test.md) — The upload test can miss a failure to handle excess bytes
  after a successful write. Current production code checks the cumulative size.

- [`trailing-cancellation-test-miss-late-data.md`](trailing-cancellation-test-miss-late-data.md) — A broken cancellation
  can pass the new test if the second download runs first.

- [`trailing-held-ssh-re-run-skip.md`](trailing-held-ssh-re-run-skip.md) — A Re-run press begun while setup still asks
  can install without a question if the previous setup’s preference save lands during that press.

- [`trailing-restart-replace-wake-billed-sandbox.md`](trailing-restart-replace-wake-billed-sandbox.md) — A sandbox can
  suspend while the user edits lower fields. Restart or Replace can then restart billing without showing the change
  beside the button.

- [`trailing-held-ssh-remove-click-inherit.md`](trailing-held-ssh-remove-click-inherit.md) — A press begun while removal
  still asks could forget an SSH host without a question if an earlier permanent choice takes effect before release.

- [`trailing-trash-hides-last-deleting-hosts.md`](trailing-trash-hides-last-deleting-hosts.md) — Delete all can still
  leave some machines out of the help a sighted user sees, especially when a previous failure also needs attention.

- [`trailing-snapshot-contract-promises-typed-error.md`](trailing-snapshot-contract-promises-typed-error.md) — The rules
  give conflicting answers about whether an unusual saved screen should reopen or show as unavailable.

- [`trailing-update-rules-miss-supervisor-starts.md`](trailing-update-rules-miss-supervisor-starts.md) — A host silent
  when Update is chosen can still have its update stopped before installation if its supervisor starts answering. The
  new text says only the end of the run can catch the mismatch.

- [`trailing-agent-approval-rules-promise-detect.md`](trailing-agent-approval-rules-promise-detect.md) — If someone
  changes a host address and then puts it back while an agent waits for approval, the approved removal can still
  proceed. The revised rules say a retarget during that wait will cause a refusal.

- [`trailing-sandbox-progress-test-misses-repeated.md`](trailing-sandbox-progress-test-misses-repeated.md) — A screen
  reader could repeat the current step on each progress update without the test noticing.

- [`trailing-sign-replaces-host-busy-explanation.md`](trailing-sign-replaces-host-busy-explanation.md) — During a
  pending retry, starting a session elsewhere can make Sign in say to wait for that launch even though the host itself
  is still busy.

- [`trailing-disconnect-erase-proof-deletion-tunnel.md`](trailing-disconnect-erase-proof-deletion-tunnel.md) — After a
  lost deletion reply, the host can confirm the session is gone and then disconnect, leaving its local port listening
  until another complete list or shutdown.

- [`trailing-shutdown-skip-awaiting-listeners-already.md`](trailing-shutdown-skip-awaiting-listeners-already.md) — If
  Farhelm quits during automatic cleanup, host connections can shut down before local tunnel tasks finish.

- [`trailing-review-host-refusal-persists-add.md`](trailing-review-host-refusal-persists-add.md) — After Review host
  asks the user to close an unrelated dialog, its message can stay over a new dialog without a new press.

- [`trailing-lost-delete-test-check-port.md`](trailing-lost-delete-test-check-port.md) — The new test can report a
  failure even if the tunnel shuts down correctly.

- [`trailing-stale-answer-press-start-ssh.md`](trailing-stale-answer-press-start-ssh.md) — Someone trying to open a
  waiting sign-in question can instead start a new connection attempt.

- [`trailing-shared-cargo-targets-make-provisioning.md`](trailing-shared-cargo-targets-make-provisioning.md) —
  Concurrent builds sharing Cargo output can replace a provisioning or Claude host test binary between build and use.

- [`trailing-moved-update-tests-pass-restarting.md`](trailing-moved-update-tests-pass-restarting.md) — A broken update
  that leaves the old supervisor running could pass the checks intended to prove that a session survives a restart.

- [`trailing-direct-local-test-stops-checking.md`](trailing-direct-local-test-stops-checking.md) — On a runner with
  working SSH to localhost, an accidental SSH call during a local update can go unnoticed.

- [`trailing-late-setup-update-refusal-dismiss.md`](trailing-late-setup-update-refusal-dismiss.md) — Hosts can briefly
  offer a remedy, then reconnect on its own and make that choice unavailable or refuse a press.

- [`trailing-remove-omits-loss-pending-blocked.md`](trailing-remove-omits-loss-pending-blocked.md) — Removing and
  re-adding a host brings back its sessions without the indication that an agent was waiting for help. Neither removal
  question mentions that loss.

- [`trailing-unmarked-binary-ssh-overflow-follows.md`](trailing-unmarked-binary-ssh-overflow-follows.md) — A login that
  runs a fixed command and sends more than 64 KiB of binary output can send the user looking for text in shell startup
  files.

- [`trailing-repeated-lingering-warning-appears-twice.md`](trailing-repeated-lingering-warning-appears-twice.md) — If an
  Update encounters the same logout problem as an earlier successful setup and then fails to connect, Hosts shows the
  same advice and administrator command twice.

- [`trailing-attention-test-passes-warning-never.md`](trailing-attention-test-passes-warning-never.md) — A regression
  that silently drops the flash when setup finishes with a warning can pass the test named for that cue.

- [`trailing-import-pass-live-check-conflict.md`](trailing-import-pass-live-check-conflict.md) — Unverified after
  investigation. If a host reports an identity conflict while an import is already in progress, the configuration can
  still be replaced. The rules leave unclear which operation wins.

- [`trailing-first-contact-duplicate-leaves-no.md`](trailing-first-contact-duplicate-leaves-no.md) — If the local host
  was first seen under an SSH entry, removing that entry and unsuccessfully retrying the local connection can let an
  import through before the host reconnects.

- [`trailing-dismiss-erase-newly-arrived-upload.md`](trailing-dismiss-erase-newly-arrived-upload.md) — When a second
  upload finishes just as the user dismisses an older message, the only displayed location of the second file can
  disappear before it reaches the screen.

- [`trailing-confirmed-shell-close-leave-copy.md`](trailing-confirmed-shell-close-leave-copy.md) — After a successful
  shell close with a missing or stale session listing, a pending file copy can still replace the clipboard without a
  cancellation notice.

- [`trailing-switching-sessions-let-departing-terminal.md`](trailing-switching-sessions-let-departing-terminal.md) —
  Switch away from a normal terminal just as its file copy completes and the clipboard can still change after the
  switch, without a cancellation notice.

- [`trailing-end-clear-tall-download-result.md`](trailing-end-clear-tall-download-result.md) — Jumping to the end of
  Downloads and closing can discard a result when only the tail of its message was ever visible.

- [`trailing-import-warns-about-recent-remote.md`](trailing-import-warns-about-recent-remote.md) — Even importing the
  same machine's own export removes reusable remote launch choices. The new warning only mentions recent folders and
  session organization.

- [`trailing-clear-cache-show-two-identical.md`](trailing-clear-cache-show-two-identical.md) — A remote host can have
  the same visible name as the local computer. Settings gives no way to tell their Clear cache buttons or results apart,
  so someone can clear the wrong host and slow its next checkout.

- [`trailing-confirmed-shell-closure-leave-background.md`](trailing-confirmed-shell-closure-leave-background.md) — Files
  can keep uploading after their shell tab has closed, including files still queued. The interruption report may never
  appear.

- [`trailing-hidden-main-terminal-retains-animation.md`](trailing-hidden-main-terminal-retains-animation.md) — Switching
  to a shell while the main terminal is reconnecting can leave Farhelm running an animation timer for an invisible
  spinner even after the host says the session needs repair.

- [`trailing-successful-session-delete-replace-leave.md`](trailing-successful-session-delete-replace-leave.md) — If
  Farhelm deletes a session but cannot update its cached list, remaining files can still be sent and reported as
  ordinary failures instead of being stopped and identified as unsent.

- [`trailing-explicitly-chosen-unattached-tab-defers.md`](trailing-explicitly-chosen-unattached-tab-defers.md) — If the
  user selects a shell beyond the 32 attached tabs and another shell with an upload closes, Farhelm gives no
  interruption report until the user changes tabs or sessions.

- [`trailing-direct-agent-startup-refusals-blame.md`](trailing-direct-agent-startup-refusals-blame.md) — A direct agent
  that fails to start can still send the user looking for a terminal problem.

- [`trailing-linux-desktop-startup-lost-applicable.md`](trailing-linux-desktop-startup-lost-applicable.md) — A Linux
  user starting a standalone desktop build without its companion binary gets only a Mac reinstall command as a remedy.

- [`trailing-listed-host-take-over-promises.md`](trailing-listed-host-take-over-promises.md) — The confirmation says any
  credential set to None is removed, although a failed delivery can leave the previous copy in place.

- [`trailing-setup-failure-remove-inline-ssh.md`](trailing-setup-failure-remove-inline-ssh.md) — In Add host or an
  address change, a timed-out question can disappear while the user is still typing instead of waiting for dismissal.

- [`trailing-reconnect-now-invite-retry-disabled.md`](trailing-reconnect-now-invite-retry-disabled.md) — Keeping the
  pointer or keyboard focus on Reconnect now across a state change can leave the user reading the opposite advice from
  what the button actually does.

- [`trailing-deadline-window-treat-answer-accepted.md`](trailing-deadline-window-treat-answer-accepted.md) — An answer
  submitted just in time can close the question normally even though the host times out and requires signing in again.

- [`trailing-reconnection-delete-button-say-destroy.md`](trailing-reconnection-delete-button-say-destroy.md) — A user
  reviewing a deletion can see the new session-only confirmation alongside help that still says the whole environment
  will be deleted.

- [`trailing-holding-dismiss-across-removal-failure.md`](trailing-holding-dismiss-across-removal-failure.md) — Pressing
  Dismiss on progress and releasing after the host reports failure can remove the new alert without a separate press.

- [`trailing-disconnect-test-checks-container-actor.md`](trailing-disconnect-test-checks-container-actor.md) — The test
  can pass even if disconnecting during Forget leaves the container connection running.

- [`trailing-shell-tab-awaiting-cleanup-unconfirmed.md`](trailing-shell-tab-awaiting-cleanup-unconfirmed.md) — After
  Farhelm fails to confirm a shell tab closed, reopening it can suggest trying Reconnect shortly even though Farhelm
  will only keep trying to close it.

- [`trailing-shell-tabs-discard-lasting-refusal.md`](trailing-shell-tabs-discard-lasting-refusal.md) — A shell tab
  needing repair looks like any other stopped connection. Its reason and manual Reconnect remain available, but the
  promised Session unavailable heading never appears.

- [`trailing-main-terminal-keep-telling-user.md`](trailing-main-terminal-keep-telling-user.md) — After the folder is
  fixed, reconnecting can keep showing the old folder problem and repair instructions if the terminal is still running
  without its original socket.

- [`trailing-shared-uninstall-cancellation-test-miss.md`](trailing-shared-uninstall-cancellation-test-miss.md) — The new
  test can pass even when the next automatic update has already started another sign-in after the user cancelled.

- [`trailing-host-close-regain-focus-during.md`](trailing-host-close-regain-focus-during.md) — After an approval card,
  Enter can close Host settings and erase a draft endpoint without asking.

- [`trailing-host-tunnel-remove-treats-edited.md`](trailing-host-tunnel-remove-treats-edited.md) — Returning from an
  approval can put focus on Remove and let Enter erase a tunnel the user just edited.

- [`trailing-saving-credential-card-return-erase.md`](trailing-saving-credential-card-return-erase.md) — Enter after
  leaving an approval can save a changed credential choice and erase the endpoint address kept behind None.

- [`trailing-mac-loopback-approval-omits-promised.md`](trailing-mac-loopback-approval-omits-promised.md) — On a Mac, a
  user who already allowed public links gets no explanation of why Farhelm asks again for a remote localhost link.

- [`trailing-restart-enable-restart-untouched-wrapper.md`](trailing-restart-enable-restart-untouched-wrapper.md) —
  Restart with can offer to stop and restart an agent before the user changes anything.

- [`trailing-protocol-cites-crash-exception-not.md`](trailing-protocol-cites-crash-exception-not.md) — The spec says a
  chat can be treated as replaceable if it opened and ended unseen while the supervisor was away, but attributes this to
  a narrower failure policy.

- [`trailing-remote-update-test-cannot-tell.md`](trailing-remote-update-test-cannot-tell.md) — A remote Update that
  reports installation but keeps running the old build could pass the test.

- [`trailing-shared-whole-environment-delete-timeout.md`](trailing-shared-whole-environment-delete-timeout.md) — After a
  slow bulk sandbox deletion fails, automatic selection can open one of the marked sessions but skips another solely
  because of their order.

- [`trailing-take-over-disconnect-previous-helm.md`](trailing-take-over-disconnect-previous-helm.md) — While one host
  entry connects for Take over, adopting the same machine on another entry can leave the old helm disconnected and the
  approved entry frozen as a duplicate.

- [`trailing-parked-session-escape-test-accepts.md`](trailing-parked-session-escape-test-accepts.md) — A regression that
  sends Escape to the wrong message after switching away and back could pass the test intended to check that behavior.

- [`trailing-pending-change-ordering-test-passes.md`](trailing-pending-change-ordering-test-passes.md) — The regression
  test can miss a missing turn end that would leave the app showing work as still running.

- [`trailing-antigravity-drift-check-never-reads.md`](trailing-antigravity-drift-check-never-reads.md) — The real-agent
  check can report a failure before even requesting cancellation of the carried command.

- [`trailing-partial-settings-stop-test-cannot.md`](trailing-partial-settings-stop-test-cannot.md) — A test could miss a
  stop that warns but leaves an older settings change blocking a fresh conversation.

- [`trailing-ten-second-stop-test-sends.md`](trailing-ten-second-stop-test-sends.md) — The test could miss a regression
  where a rejected stop makes recovery advice disappear.

- [`trailing-stuck-turn-advice-names-plain.md`](trailing-stuck-turn-advice-names-plain.md) — A user trying to end a
  stuck turn can be directed to a missing action. On a session-owned sandbox the available action also freezes sibling
  sessions.

- [`trailing-restart-reports-invalid-custom-agent.md`](trailing-restart-reports-invalid-custom-agent.md) — A client that
  submits a malformed custom agent ID is told “the custom agent is no longer registered” even though no registration
  could ever have that ID.

- [`trailing-holding-dismiss-across-delete-reply.md`](trailing-holding-dismiss-across-delete-reply.md) — Start
  dismissing a cleanup warning, and a second warning arriving during the same click can lose both its inline copy and
  its unread status without a fresh press.

- [`trailing-layer-test-passes-even-opening.md`](trailing-layer-test-passes-even-opening.md) — The regression test could
  miss Enter being blocked after a dialog opens and disappears without another key or click.

- [`trailing-replaying-open-automatic-codex-turn.md`](trailing-replaying-open-automatic-codex-turn.md) — Reconnecting to
  Codex can make an old ongoing turn look newly active when no new output has arrived.

- [`trailing-key-queued-startup-screen-was.md`](trailing-key-queued-startup-screen-was.md) — Typing during Restart can
  make old startup output look like fresh work even when the key produces no output.

- [`trailing-restart-baseline-exposes-conflicting-rules.md`](trailing-restart-baseline-exposes-conflicting-rules.md) —
  The row can still show an old activity time after Farhelm recognizes new work on consecutive samples.

- [`trailing-stop-approval-exited-session-omits.md`](trailing-stop-approval-exited-session-omits.md) — Approving an
  agent's request to stop an already exited session can end background jobs without the card saying so.

- [`trailing-resumed-codex-session-fails-becoming.md`](trailing-resumed-codex-session-fails-becoming.md) — After a later
  connection failure in a working resumed chat, old warnings can appear as warnings from the next restart.

- [`trailing-retry-answered-erases-recent-local.md`](trailing-retry-answered-erases-recent-local.md) — With
  confirmations skipped, closing tabs in succession can still ask if the first close times out and a retry finds the tab
  already gone.

- [`trailing-interrupted-session-delete-warning-absent.md`](trailing-interrupted-session-delete-warning-absent.md) —
  When approving another agent's request to delete an interrupted session, the user gets no warning about losing the
  chance to resume it in Farhelm.

- [`trailing-acp-clear-racing-restart-leave.md`](trailing-acp-clear-racing-restart-leave.md) — A restart during a
  conversation switch can restore a message under Up without showing the warning that the agent never received it.

- [`trailing-restart-failed-sweep-omits-total.md`](trailing-restart-failed-sweep-omits-total.md) — Two messages lost
  together can get separate warnings without the promised combined count of messages and files.

- [`trailing-delete-question-shell-exit-already.md`](trailing-delete-question-shell-exit-already.md) — If a shell exits
  after opening a tab, then its helper stops answering before cleanup finishes, Delete can say it doesn't know whether
  that shell exited.

- [`trailing-neither-cited-test-checks-failed.md`](trailing-neither-cited-test-checks-failed.md) — The new rule promises
  that the asking agent gets container recovery instructions on failure without a duplicate in the notices bell. Its
  cited checks can pass if the helm drops that warning or saves an extra notice.

- [`trailing-stop-cards-show-definite-zero.md`](trailing-stop-cards-show-definite-zero.md) — After a supervisor restart,
  a Stop request can show zero open tabs while earlier shells are still running and Farhelm cannot count them. Approval
  can then immediately fail.

- [`trailing-former-symlink-hides-recent-setups.md`](trailing-former-symlink-hides-recent-setups.md) — After a symlink
  is replaced by a directory and the user launches there, New can still offer the old folder's setups while hiding the
  new one.

- [`trailing-agent-change-reversal-within-sequence.md`](trailing-agent-change-reversal-within-sequence.md) — A stale
  taken-name reply can skip a free checkout name.

- [`trailing-launch-close-setup-question-ever.md`](trailing-launch-close-setup-question-ever.md) — If a checkout preview
  finishes just after Launch without, the question can disappear without starting a session or saying to press Launch
  again.

- [`trailing-name-help-says-free-number.md`](trailing-name-help-says-free-number.md) — The launcher says the numbered
  folder is available while showing that the same folder is taken.

- [`trailing-session-named-open-template-query.md`](trailing-session-named-open-template-query.md) — Finishing a
  template search during a click can open New with the search syntax as its name. Debug builds can instead hit an
  assertion.

- [`trailing-checkbox-release-change-save-template.md`](trailing-checkbox-release-change-save-template.md) — During a
  save the disabled Approvals checkbox can show a choice different from the template being saved.

- [`trailing-typing-clearing-model-let-pending.md`](trailing-typing-clearing-model-let-pending.md) — With Restart setup
  still loading, typing in Model and clearing the text can leave the earlier Launch active. Leaving text there gives a
  refusal instead of the edit cancellation.

- [`trailing-launch-during-restart-setup-use.md`](trailing-launch-during-restart-setup-use.md) — New or Clone can launch
  a managed checkout without first showing its exact folder if the preview arrives just before Launch while Restart
  setup is being checked.

- [`trailing-stale-label-test-passes-even.md`](trailing-stale-label-test-passes-even.md) — The test verifies the Undo
  notice but would pass if Undo sent a template the helm cannot save.

- [`trailing-permanent-delete-refusal-assertion-pass.md`](trailing-permanent-delete-refusal-assertion-pass.md) — A
  regression that hides the helm's reason in the confirmation can pass the new retry test.

- [`trailing-refused-shortcut-edit-test-never.md`](trailing-refused-shortcut-edit-test-never.md) — The test could pass
  if Farhelm reassigned a shortcut while telling the agent the edit failed.

- [`trailing-failure-go-unreported-asking-connection.md`](trailing-failure-go-unreported-asking-connection.md) — An
  agent can lose its connection before its launch fails and leave the user with neither an answer nor a bell notice
  explaining the failure.

- [`trailing-panic-test-cited-abandoned-agent.md`](trailing-panic-test-cited-abandoned-agent.md) — The test cited for a
  crashed agent launch leaving no notice can pass even if a crash posts one for an agent whose wait ended.

- [`trailing-enter-already-selected-launch-tab.md`](trailing-enter-already-selected-launch-tab.md) — A user returning to
  a launch while another starts can lose the confirmation by pressing Enter on the already selected agent. They must
  request it again.

- [`trailing-undo-pinned-footer-restore-different.md`](trailing-undo-pinned-footer-restore-different.md) — If a second
  deletion completes before the screen updates, Undo can bring back the second template while the first is still named.

- [`trailing-entering-fullscreen-first-save-loses.md`](trailing-entering-fullscreen-first-save-loses.md) — If Farhelm
  opens maximized on first use and enters fullscreen immediately, it can reopen unmaximized next time.

- [`trailing-model-retry-applying-template-hide.md`](trailing-model-retry-applying-template-hide.md) — Changing agents
  with a template can silently drop custom permissions if the model previously typed also forces a change of effort.
  Only the effort message survives.

- [`trailing-unreadable-launch-directory-recovers-startup.md`](trailing-unreadable-launch-directory-recovers-startup.md)
  — If the supervisor regains access to launch records after startup, a damaged tab record from a previous boot can
  leave an unclosable tab until another supervisor restart.

- [`trailing-recovered-boot-id-clears-previous.md`](trailing-recovered-boot-id-clears-previous.md) — After reboot, if
  the first check for a boot ID fails and the next succeeds, a damaged old tab can stay listed until another supervisor
  restart. Close reports that the record is missing.

- [`trailing-late-tab-loss-prompt-checking.md`](trailing-late-tab-loss-prompt-checking.md) — If a terminal tab loses
  contact late in Delete, the app can ask for broader consent even though the supervisor cannot check the main agent
  process. Confirming then fails again.

- [`trailing-moving-directory-aside-instructed-leaves.md`](trailing-moving-directory-aside-instructed-leaves.md) — After
  startup with a folder in place of an unconfirmed launch record, following Delete’s advice to move the folder aside and
  retry leaves the session stuck. Even restoring the file does not clear the refusal until reload.

- [`trailing-damaged-record-recovery-wrongly-rules.md`](trailing-damaged-record-recovery-wrongly-rules.md) — The refusal
  can leave someone thinking they must delete the whole container when an outer machine reboot could clear the damaged
  record.

- [`trailing-saved-folder-search-test-cannot.md`](trailing-saved-folder-search-test-cannot.md) — The test would pass
  even if choosing the folder erased the command the user had entered.

- [`trailing-failed-removal-replacement-record-blocks.md`](trailing-failed-removal-replacement-record-blocks.md) — After
  restoring an older database and a failed Restart, the promised surviving terminal can stay inaccessible across
  supervisor restarts if cleanup failed to remove the new launch record.

- [`trailing-directory-recovery-settle-pending-create.md`](trailing-directory-recovery-settle-pending-create.md) — The
  new recovery rule promises that no pending create will be marked accepted during repair, but repair can do exactly
  that to preserve proof of a failed launch. Following the rule literally risks losing that proof.

- [`trailing-keyed-create-replay-expose-backup.md`](trailing-keyed-create-replay-expose-backup.md) — During recovery a
  retry can blame an old launch for missing tracking even though a later launch was found.

- [`trailing-hint-test-models-missing-ownership.md`](trailing-hint-test-models-missing-ownership.md) — The test can pass
  without exercising the unverified conversation it claims to cover.

- [`trailing-template-effort-removal-preset-choices.md`](trailing-template-effort-removal-preset-choices.md) — After
  switching a template from a custom agent to a built-in agent, returning from an approval can leave Enter on a control
  that silently erases the effort text the user typed.

- [`trailing-search-browse-path-press-read.md`](trailing-search-browse-path-press-read.md) — A search Browse this path
  press can read from a replacement connection unseen by the user

- [`trailing-reconnect-test-pass-browse-blocks.md`](trailing-reconnect-test-pass-browse-blocks.md) — The test promises
  that a reconnect immediately frees the launcher, but it only checks that the old list disappears.

- [`trailing-selected-host-absent-browse-path.md`](trailing-selected-host-absent-browse-path.md) — When the selected
  host is missing, search still offers to browse. Taking the offer silently acts like Use this path, even replacing a
  managed checkout choice.

- [`trailing-saving-restart-preference-clears-text.md`](trailing-saving-restart-preference-clears-text.md) — After
  choosing Don't ask again, the launcher stays open but Undo no longer restores earlier edits to the initial prompt or
  other text. Even a refusal before the setting is sent erases that history.

- [`trailing-template-hold-test-misses-setup.md`](trailing-template-hold-test-misses-setup.md) — The test would still
  pass if a Restart setup answer became actionable before the launcher showed that saving was available again.

- [`trailing-permission-banner-hovered-during-setup.md`](trailing-permission-banner-hovered-during-setup.md) — The
  permission warning and its whole-draft Undo can remain available long after the eight seconds expire, even while
  editing away from the banner.

- [`trailing-fresh-escape-close-dismiss-settings.md`](trailing-fresh-escape-close-dismiss-settings.md) — After a failed
  checkout save leaves no edit, pressing Close and then Escape quickly can close Settings without ever showing why the
  save failed.

- [`trailing-suspended-update-test-checks-path.md`](trailing-suspended-update-test-checks-path.md) — The test can miss
  Update writing its planned installation paths before it refuses a suspended sandbox.

- [`trailing-settings-admit-paid-build-newly.md`](trailing-settings-admit-paid-build-newly.md) — A click aimed at other
  content can start a paid snapshot build after the rows shift. Multiline preparation errors might also move the button
  before a click.

- [`trailing-terminal-tests-accept-focusable-busy.md`](trailing-terminal-tests-accept-focusable-busy.md) — The new test
  can miss a keyboard stop on New terminal while it should be disabled.

- [`trailing-grok-setup-error-test-rejects.md`](trailing-grok-setup-error-test-rejects.md) — The Grok test can fail
  solely because of the name of the folder used for test files.

- [`trailing-short-command-sampled-intermediate-drag.md`](trailing-short-command-sampled-intermediate-drag.md) — Typing
  immediately after resizing can still leave a shell marked idle and in its old list position.

- [`trailing-cancelled-drag-hides-activity-even.md`](trailing-cancelled-drag-hides-activity-even.md) — A shell can print
  background job results yet stay idle with its old activity time after a window drag that never changed the terminal.

- [`trailing-opening-extensionless-download-sends-users.md`](trailing-opening-extensionless-download-sends-users.md) — A
  modifier-click on a file like ./README saves it but directs the user to an extension list that cannot open it.

- [`trailing-input-arriving-redraw-was-sampled.md`](trailing-input-arriving-redraw-was-sampled.md) — A resized idle
  shell can move up the list and show Running on a key that produced no output.

- [`trailing-screenshot-test-cannot-distinguish-tree.md`](trailing-screenshot-test-cannot-distinguish-tree.md) —
  Screenshot annotations can silently move to a different recent setup without the regression test noticing.

- [`trailing-checkout-already-cloning-during-clear.md`](trailing-checkout-already-cloning-during-clear.md) — Clearing a
  host or switching off ready checkouts while a new checkout starts can still leave an extra copy on disk.

- [`trailing-settings-recipe-footer-save-lacks.md`](trailing-settings-recipe-footer-save-lacks.md) — Save in Settings
  can write recipe values that have not yet appeared on screen. On Mac, edits during a held Save can also change the
  recipe after the press.

- [`trailing-following-save-failed-see-recipes.md`](trailing-following-save-failed-see-recipes.md) — If you search
  during a closing save and then follow the failure notice back to Recipes, you still have to hunt for the bad tunnel.

- [`trailing-held-host-settings-save-discard.md`](trailing-held-host-settings-save-discard.md) — Holding Save while
  editing a tunnel by keyboard can save the later values and reconnect the host on release. Discard can similarly throw
  away the later edits.

- [`trailing-saving-below-filled-invalid-tunnel.md`](trailing-saving-below-filled-invalid-tunnel.md) — If an earlier
  filled tunnel has an invalid value and you save from farther down the list, Farhelm shows its inputs but cuts off the
  field labels and tunnel number. The next row's number is the first one visible.

- [`trailing-local-tunnel-error-appear-beside.md`](trailing-local-tunnel-error-appear-beside.md) — If Save was blocked
  by a build, a later Save with an invalid tunnel can still blame another save and say to try again. That advice
  persists even after correcting the port.

- [`trailing-failed-tunnel-save-bring-back.md`](trailing-failed-tunnel-save-bring-back.md) — On Wayland, leaving an
  empty tunnel port and saving can put delayed clipboard text into that port and clear the error without a new edit by
  the user.

- [`trailing-hosts-bulk-suspend-promise-processes.md`](trailing-hosts-bulk-suspend-promise-processes.md) — A user
  pausing containers from Hosts or the marked sessions list can still be told the processes will continue on Resume
  without seeing that rebooting the machine ends them.

- [`trailing-successful-credential-refresh-leave-stale.md`](trailing-successful-credential-refresh-leave-stale.md) —
  Returning to Recipes while an earlier read is pending can leave an error beside a freshly loaded list.

- [`trailing-clearing-settings-search-returns-recipes.md`](trailing-clearing-settings-search-returns-recipes.md) —
  Credentials changed elsewhere while search covers a recipe can stay missing or still look available when the editor
  comes back.

- [`trailing-spec-ambiguity-over-whether-secondary.md`](trailing-spec-ambiguity-over-whether-secondary.md) — A check can
  reach two accounts and deliberately retain an earlier logout warning, despite wording that appears to promise it will
  disappear.

- [`trailing-helm-reports-changed-machine-account.md`](trailing-helm-reports-changed-machine-account.md) — Retrying a
  saved logout-warning request after the helm restarts can falsely report that the host now reaches another machine or
  account. The request is correctly refused.

- [`trailing-quick-switcher-test-checks-computed.md`](trailing-quick-switcher-test-checks-computed.md) — Removing the
  highlighting from the sandbox host label would leave the test that claims to check the drawn marks passing.

- [`trailing-rename-test-accepts-missing-directory.md`](trailing-rename-test-accepts-missing-directory.md) — Rename
  could drop the directory for every named host, making similar sessions harder to distinguish, without failing the new
  context test.

- [`trailing-setup-reruns-already-recorded-sandbox.md`](trailing-setup-reruns-already-recorded-sandbox.md) — A user
  cannot finish setup of an existing sandbox if the recipe’s build record cannot be decoded, even though setup skips the
  build.

- [`trailing-retry-leave-discarded-checkout-showing.md`](trailing-retry-leave-discarded-checkout-showing.md) — If Retry
  cannot read the session folders, Trash still shows the last attempt’s time and possibly an outdated reason.

- [`trailing-leftover-delete-times-out-import.md`](trailing-leftover-delete-times-out-import.md) — Settings can accept a
  configuration that depends on a snapshot while Farhelm is deleting that snapshot. The imported recipe can then be
  unusable.

- [`trailing-failed-checkout-discards-connected-sandbox.md`](trailing-failed-checkout-discards-connected-sandbox.md) —
  When another session keeps the sandbox alive, deleting a session can leave its checkout stuck without updating the
  Trash count or offering Retry in the bell. Opening Trash or reconnecting reveals it.

- [`trailing-delayed-seal-reported-during-podman.md`](trailing-delayed-seal-reported-during-podman.md) — A pending
  Suspend can freeze a container after Farhelm has learned it must delete it, delaying deletion until the operation
  finishes.

- [`trailing-first-launch-interrupted-during-cleanup.md`](trailing-first-launch-interrupted-during-cleanup.md) — If
  Farhelm stops after preparing a new image on first launch, Settings and New session can claim a rebuild was
  interrupted and new sessions use the previous image. There was no previous image.

- [`trailing-refusing-replace-draft-appears-clears.md`](trailing-refusing-replace-draft-appears-clears.md) — If new
  draft or recovery text prevents a confirmed Replace, the session stops warning that a previous Delete may still remove
  it.

- [`trailing-empty-podman-lookup-made-inside.md`](trailing-empty-podman-lookup-made-inside.md) — Delete can remove a
  pending container from Hosts even if it appeared within the promised 15 minutes. The user may have to find and remove
  it as a leftover.

- [`trailing-launcher-host-searches-spanning-name.md`](trailing-launcher-host-searches-spanning-name.md) — Searching for
  part of a host name together with its connection status still finds the host but no longer underlines the matching
  text.

- [`trailing-bulk-delete-tells-skipped-siblings.md`](trailing-bulk-delete-tells-skipped-siblings.md) — When a bulk
  Delete takes too long and the provider confirms the sandbox or container is gone, Farhelm clears the first session’s
  progress but can still tell the user that deletion is running and to wait before retrying on the other sessions.

- [`trailing-window-banner-announces-previous-failure.md`](trailing-window-banner-announces-previous-failure.md) —
  Starting to dictate again can announce an older microphone failure alongside the new readiness message.

- [`trailing-failed-cancellation-restore-discarded-speech.md`](trailing-failed-cancellation-restore-discarded-speech.md)
  — If removing a continuation from disk fails, restarting can bring back the part the user cancelled, with no warning
  that it survived.

- [`trailing-late-recovery-test-forces-repaint.md`](trailing-late-recovery-test-forces-repaint.md) — The tests can miss
  a regression where recovered speech or a save warning stays invisible until something else redraws the window.

- [`trailing-german-dvorak-ctrl-sends-ctrl.md`](trailing-german-dvorak-ctrl-sends-ctrl.md) — On German Dvorak, Ctrl+?
  can now undo input in a shell or editor that uses Ctrl+/ for Undo.

- [`trailing-selection-made-between-scrollback-reset.md`](trailing-selection-made-between-scrollback-reset.md) —
  Clearing scrollback can still move a new selection to different text if the connection pauses between two updates. No
  further scrolling is required.

- [`trailing-all-tabs-delete-contract-contradicts.md`](trailing-all-tabs-delete-contract-contradicts.md) — The product
  spec promises refusal if another terminal answers at a tab’s socket. A confirmed Delete can instead finish by ending
  just the original tab and leaving the other terminal alone.

- [`trailing-frozen-tab-stays-listed-host.md`](trailing-frozen-tab-stays-listed-host.md) — Farhelm can keep showing an
  already ended tab and count it in session warnings while checking for leftover jobs.

- [`trailing-unconfirmed-shutdown-pinned-host-process.md`](trailing-unconfirmed-shutdown-pinned-host-process.md) — A
  rare failed Close can leave an unusable tab that Farhelm promises to keep closing but cannot clear even after the
  terminal exits. Stop hits the same failure.

- [`trailing-replacement-stop-test-loses-coverage.md`](trailing-replacement-stop-test-loses-coverage.md) — The tests
  could miss a regression where one tab that cannot close leaves other tabs running after Stop.

- [`trailing-delete-start-last-process-check.md`](trailing-delete-start-last-process-check.md) — When a process survives
  terminal shutdown, Delete can keep waiting for process checks beyond the five seconds allowed for confirming cleanup.

- [`trailing-clearing-empty-scrollback-fails-dismiss.md`](trailing-clearing-empty-scrollback-fails-dismiss.md) — An
  explicit scrollback clear can leave a recovery warning above fresh output.

- [`trailing-rtl-test-lacks-glyphs-scripts.md`](trailing-rtl-test-lacks-glyphs-scripts.md) — The table test can catch
  changes to line breaks, but cannot check wrapping with actual Hebrew or Arabic letters.

- [`trailing-backward-clock-step-give-newer.md`](trailing-backward-clock-step-give-newer.md) — After a supervisor
  restart with a temporarily unavailable shell and a backward clock adjustment, a newly opened tab can keep the original
  tab’s name when the older shell returns.

- [`trailing-malformed-tag-test-claims-versions.md`](trailing-malformed-tag-test-claims-versions.md) — A future change
  that accepts invalid fields only in the newer numbered-tab format could pass the test that claims to catch it.

- [`trailing-stop-attribute-cleanup-failures-two.md`](trailing-stop-attribute-cleanup-failures-two.md) — When two tabs
  shared a stored number but showed different names, Stop can blame the older tab for the newer tab's failed cleanup
  after both disappear.

- [`trailing-stream-ending-mid-paste-drops.md`](trailing-stream-ending-mid-paste-drops.md) — When the terminal fails
  during a large paste, none of the paste may arrive and the reconnect can hide that fact.

- [`trailing-switching-sessions-discard-terminal-input.md`](trailing-switching-sessions-discard-terminal-input.md) —
  Switching away while terminal output is catching up can leave no warning when the user returns, even though Farhelm
  already received a report that input may be missing.

- [`trailing-warning-direct-user-check-different.md`](trailing-warning-direct-user-check-different.md) — After an
  earlier shell closes, the warning can name another open shell instead of the one where input may be missing.

- [`trailing-receipt-settlement-tests-would-pass.md`](trailing-receipt-settlement-tests-would-pass.md) — Tests meant to
  protect against unnecessary warnings would pass even if Farhelm stopped waiting for confirmation.

- [`trailing-repeated-notice-test-passes-gui.md`](trailing-repeated-notice-test-passes-gui.md) — The test can miss a
  regression that leaves a screen reader silent when the same failure happens again.

- [`trailing-group-submit-fewer-sessions-omission.md`](trailing-group-submit-fewer-sessions-omission.md) — Pressing
  Enter as another session disappears can create a smaller group and clear the marks before the user sees that the
  selection changed.

- [`trailing-late-replace-test-pass-notification.md`](trailing-late-replace-test-pass-notification.md) — A regression
  posting a false failure after a successful late Replace could pass this test on a busy machine.

- [`trailing-replacement-created-mute-expired-sort.md`](trailing-replacement-created-mute-expired-sort.md) — When the
  original disappears during a slow Replace, a new running session can stay among idle sessions even though its mute
  ended before it started.

- [`trailing-successful-automatic-read-turn-quick.md`](trailing-successful-automatic-read-turn-quick.md) — While the
  switcher stays open, its status can change from read to new output when saving the read mark succeeds, even though
  nothing new arrived.

- [`trailing-separate-click-first-sweep-redraw.md`](trailing-separate-click-first-sweep-redraw.md) — A fast follow-up
  Delete can run on only the sessions common to the old and new selections before the released selection has appeared.
  The bar promises to ignore that click.

- [`trailing-focused-bar-test-cannot-detect.md`](trailing-focused-bar-test-cannot-detect.md) — The test can pass even if
  pressing a focused button runs the previous selection’s handler during dragging.

- [`trailing-late-stop-restart-rename-terminal.md`](trailing-late-stop-restart-rename-terminal.md) — A slow Stop can
  leave a completion attached to a removed host or make a session on a replacement installation appear to have finished
  an earlier action.

- [`trailing-late-lost-reply-keyed-checkout.md`](trailing-late-lost-reply-keyed-checkout.md) — When a managed checkout
  retry can resume a launch and its answer is lost, Notifications says the result is uncertain but omits the instruction
  to check the session list before launching again.

- [`trailing-late-failure-test-check-false.md`](trailing-late-failure-test-check-false.md) — The test can miss a
  regression where a lost answer also signals success and clears the waiting message.

- [`trailing-retry-now-discards-displayed-connection.md`](trailing-retry-now-discards-displayed-connection.md) — A
  refresh between displaying and pressing Retry now can silently close the panel without a question, or ask about a new
  connection instead.

- [`trailing-named-archives-one-host-get.md`](trailing-named-archives-one-host-get.md) — Two checkouts from different
  folders can have the same archive name on one host. The confirmation gives no way to distinguish them, especially
  after Retry now closes the notice.

- [`trailing-retry-now-disappearance-test-stops.md`](trailing-retry-now-disappearance-test-stops.md) — The test could
  pass if receiving the empty list caused the question to send a delete as it closed.

- [`trailing-local-refusal-closes-row-retry.md`](trailing-local-refusal-closes-row-retry.md) — If the checkout becomes
  unavailable while the user reads the question, confirming in Trash discards the question and moves focus back. Retry
  now keeps the question open with a reason.

- [`trailing-bell-retry-leave-loss-warning.md`](trailing-bell-retry-leave-loss-warning.md) — Unverified after
  investigation. With a long host name and a short window, a keyboard user can reach Delete permanently but cannot
  scroll to read the warning about losing work.

- [`trailing-removing-staging-alias-row-question.md`](trailing-removing-staging-alias-row-question.md) — In a screenshot
  run, a confirmed Delete can send a request for a fictional checkout to the helm if the host loses its staging alias
  before confirmation.

- [`trailing-failed-read-during-row-confirmation.md`](trailing-failed-read-during-row-confirmation.md) — Trash can stop
  checking a host that accepted deletion and miss a subsequent failure until reopened. The row question now permits
  confirming while the host is being read. Retry can lose tracking when its own refresh fails.

- [`trailing-failed-delete-leave-restart-offered.md`](trailing-failed-delete-leave-restart-offered.md) — If Delete stops
  the agent host but fails to finish, the session can keep offering Restart even though no saved conversation remains.
  Restart then refuses.

- [`trailing-plain-restart-skip-saved-endpoint.md`](trailing-plain-restart-skip-saved-endpoint.md) — On a full host, an
  unrelated new session can push an older one out of the helm's listing mid-Restart. If a Codex endpoint was saved after
  the goal check but has not reached the host, Farhelm can restart Codex using the host's own account despite the new
  setting.

- [`trailing-keyed-retry-promise-omits-refusal.md`](trailing-keyed-retry-promise-omits-refusal.md) — If the original
  reply is lost and a host gains a Codex API endpoint, retrying an ordinary Codex (Farhelm) create with the same key
  reports an endpoint refusal even though the original session exists.

- [`trailing-checkpoint-wait-let-expired-codex.md`](trailing-checkpoint-wait-let-expired-codex.md) — After the machine
  sleeps during a save, Farhelm can send a message and immediately fail the session for taking too long, even though it
  still had the message when the wait expired. A checkpoint can also delay Claude setup past its deadline.

- [`trailing-stopping-codex-strands-held-steers.md`](trailing-stopping-codex-strands-held-steers.md) — A follow-up
  waiting to join the current turn stays queued after Stop even though it can never be sent. If stopping fails the user
  may wait indefinitely or need to take it back manually.

- [`trailing-resumed-goal-steers-use-thread.md`](trailing-resumed-goal-steers-use-thread.md) — A recording or image sent
  into work already running at resume can be sent as native media to a model whose support Farhelm has never confirmed.

- [`trailing-goal-already-running-resume-gets.md`](trailing-goal-already-running-resume-gets.md) — Elapsed work on a
  goal can appear shorter than it was, including after the supervisor reconnects.

- [`trailing-pending-queue-makes-composer-count.md`](trailing-pending-queue-makes-composer-count.md) — On a slow
  connection the editor can refuse another message as too large or too many even though the host has room.

- [`trailing-older-saved-choice-make-clear.md`](trailing-older-saved-choice-make-clear.md) — Clearing a conversation can
  unexpectedly switch models when the current model is outside the picker and the session has a previous saved
  selection.

- [`trailing-wav-published-generated-collision-name.md`](trailing-wav-published-generated-collision-name.md) — When the
  host runs out of numbered filenames for a recording, a voice prompt can send the transcription instructions without
  the audio, even on an audio-capable model.

- [`trailing-queued-prompts-lose-row-codex.md`](trailing-queued-prompts-lose-row-codex.md) — A pending message can
  disappear during dispatch or reconnect. The desktop can then clear a draft and send it into a full queue.

- [`trailing-conflicting-turn-test-never-holds.md`](trailing-conflicting-turn-test-never-holds.md) — A regression
  sending a waiting message to the wrong turn could pass the test intended to prevent it.

- [`trailing-runtime-test-claiming-orders-completion.md`](trailing-runtime-test-claiming-orders-completion.md) — The
  test cannot detect a queued message getting stuck when the steer answer comes before the turn finishes.

- [`trailing-refused-steer-erases-reconnect-warning.md`](trailing-refused-steer-erases-reconnect-warning.md) — After
  asking Codex to stop, a user whose steering message is returned can reconnect to the same still-running turn without
  any warning that stopping is unresolved.

- [`trailing-one-turn-reroute-suppress-reconnect.md`](trailing-one-turn-reroute-suppress-reconnect.md) — If Codex
  temporarily switches from model A to B and the user chooses B for future work, a dropped command can go unreported.
  The next prompt still starts on A.

- [`trailing-promised-saved-refusal-absent-very.md`](trailing-promised-saved-refusal-absent-very.md) — A rejected queued
  message can be reported as possibly delivered after reconnect, even though Codex conclusively refused it. Its text
  remains available under Up.

- [`trailing-codex-commands-classified-reads-searches.md`](trailing-codex-commands-classified-reads-searches.md) — Codex
  commands classified as reads or searches omit reported exit codes and lack the unknown-exit label

- [`trailing-codex-silently-omits-streamed-reasoning.md`](trailing-codex-silently-omits-streamed-reasoning.md) — Codex
  silently omits streamed reasoning summaries beyond 64 if the item never completes

- [`trailing-lost-output-codex-join-unrelated.md`](trailing-lost-output-codex-join-unrelated.md) — After lost output,
  Codex can join unrelated reply fragments into one paragraph or table

- [`trailing-long-reply-backpressure-test-cannot.md`](trailing-long-reply-backpressure-test-cannot.md) — The long-reply
  backpressure test cannot detect reordered deltas

- [`trailing-adoption-test-misses-reuse-id.md`](trailing-adoption-test-misses-reuse-id.md) — The adoption test misses
  reuse of the same ID range for both saved histories

- [`trailing-interleaved-reply-test-accepts-correction.md`](trailing-interleaved-reply-test-accepts-correction.md) — The
  interleaved-reply test accepts a correction that creates a third reply after adoption

- [`trailing-plan-test-claims-reattachment-coverage.md`](trailing-plan-test-claims-reattachment-coverage.md) — The plan
  test claims reattachment coverage but never checks what a returning viewer receives

- [`trailing-interleaved-codex-reply-appends-reset.md`](trailing-interleaved-codex-reply-appends-reset.md) — A wide
  table jumps back to the first column while someone is reading later columns if the answer continues after another item
  arrives.

- [`trailing-evicted-optional-form-reopen-over.md`](trailing-evicted-optional-form-reopen-over.md) — An older optional
  form can take over the editor without another press on Answer when a blocking question goes away.

- [`trailing-child-elapsed-time-test-forces.md`](trailing-child-elapsed-time-test-forces.md) — The test can stay green
  if a child’s elapsed time stops updating on its own once the main turn ends.

- [`trailing-codex-accepts-whitespace-alone-required.md`](trailing-codex-accepts-whitespace-alone-required.md) — A user
  can submit a required Codex text question with only spaces. Farhelm treats the question as answered.

- [`trailing-spec-conflict-lets-sandbox-suspension.md`](trailing-spec-conflict-lets-sandbox-suspension.md) — When Codex
  loses its protocol connection while still running, the sandbox can freeze without warning even though Farhelm lost
  track of background jobs.

- [`trailing-finishing-background-work-codex-turn.md`](trailing-finishing-background-work-codex-turn.md) — If a command
  continues after the main turn and the user leaves the session, its later completion can change Running to Idle with no
  new activity time or unread indication.

- [`trailing-unrelated-unkeyable-item-withdraws-every.md`](trailing-unrelated-unkeyable-item-withdraws-every.md) —
  Questions and approvals can disappear while Codex still waits, leaving the user unable to answer even after
  reconnecting.

- [`trailing-restart-test-cannot-catch-stale.md`](trailing-restart-test-cannot-catch-stale.md) — The test would still
  pass if the final Restart check used a stale background flag.

- [`trailing-declining-codex-edit-leaves-drawer.md`](trailing-declining-codex-edit-leaves-drawer.md) — An edit the user
  rejected can stay folded or count as a failure.

- [`trailing-child-limit-test-cannot-detect.md`](trailing-child-limit-test-cannot-detect.md) — A regression dropping a
  known worker under a flood of early notifications could pass the test meant to catch it.

- [`trailing-positional-array-presented-labelled-codex.md`](trailing-positional-array-presented-labelled-codex.md) — A
  malformed question can ask the user to choose between labels that Farhelm inferred from the order of strings.

- [`trailing-clearing-conversation-discards-outstanding-checks.md`](trailing-clearing-conversation-discards-outstanding-checks.md)
  — An environment can begin counting down to automatic suspension after /clear even though Farhelm never established
  whether an earlier worker is still running.

- [`trailing-choosing-cancel-turn-codex-edit.md`](trailing-choosing-cancel-turn-codex-edit.md) — Farhelm can send a held
  message to the turn the user just cancelled, or keep asking for decisions on that turn.

- [`trailing-deferred-child-lookup-stays-unsent.md`](trailing-deferred-child-lookup-stays-unsent.md) — After rapid
  conversation clears, a worker can remain absent from the list and automatic suspension can stay blocked even once the
  agent is idle.

- [`trailing-unsaved-escape-refusal-child-permission.md`](trailing-unsaved-escape-refusal-child-permission.md) — After
  the user refuses a subagent request with Escape, the request can reappear on reconnect without the transcript warning
  that the refusal might not have reached Codex.

- [`trailing-keyed-named-codex-retries-lose.md`](trailing-keyed-named-codex-retries-lose.md) — An agent retrying a
  successful create after losing the reply can get a missing conversation error instead of the original session ID.

- [`trailing-goal-inspection-expiry-returns-relay.md`](trailing-goal-inspection-expiry-returns-relay.md) — When only the
  preliminary goal check times out, the relay classifies it as a possibly completed change. The CLI names the goal check
  and omits the classification.

- [`trailing-history-completed-goal-turns-consume.md`](trailing-history-completed-goal-turns-consume.md) — A later small
  gap can end an otherwise recoverable chat because Farhelm fetches turns it already repaired.

- [`trailing-clear-named-resume-block-restart.md`](trailing-clear-named-resume-block-restart.md) — An idle session can
  be told to stop a different session that has already left its conversation.

- [`trailing-bq832-acp-summary-conflicts-pre.md`](trailing-bq832-acp-summary-conflicts-pre.md) — A Restart already in
  progress can keep the old conversation if the clear has not committed. The supervisor summary implies otherwise.

- [`trailing-recovery-adoption-test-accepts-malformed.md`](trailing-recovery-adoption-test-accepts-malformed.md) — A
  regression allowing history recovery to run past its time limit could escape the adoption test.

- [`trailing-delta-start-lost-gap-prevents.md`](trailing-delta-start-lost-gap-prevents.md) — A reply already available
  from Codex can stay blank during recovery and while the agent keeps streaming. It can remain absent if no final
  snapshot arrives.

- [`trailing-later-queued-prompts-displace-launch.md`](trailing-later-queued-prompts-displace-launch.md) — A follow-up
  can run without the original instructions. Farhelm marks those instructions undelivered even though it accepted them
  first.

- [`trailing-goal-held-behind-unanswered-prompt.md`](trailing-goal-held-behind-unanswered-prompt.md) — A running goal
  can show a misleading elapsed time and a dated finish even though Farhelm lost output during that turn.

- [`trailing-oversized-codex-output-loses-continuity.md`](trailing-oversized-codex-output-loses-continuity.md) — After a
  message is too large to read, a returning viewer sees warnings but lacks the signal identifying where activity became
  unreliable.

- [`trailing-recovery-drops-independent-running-goal.md`](trailing-recovery-drops-independent-running-goal.md) — A
  refused first message can leave a resumed session unusable even when Codex identifies the goal still running and
  confirms its settings.

- [`trailing-unanswered-cleanup-calls-prevent-stopping.md`](trailing-unanswered-cleanup-calls-prevent-stopping.md) —
  After many rapid conversation clears, Farhelm can refuse to stop current work until an unrelated request finishes.

- [`trailing-temporary-launch-directory-read-failure.md`](trailing-temporary-launch-directory-read-failure.md) — An
  exited session with unread shell tab records can block resuming its conversation elsewhere and prompt the user to stop
  an agent already gone.

- [`trailing-restart-contract-promises-untouched-agent.md`](trailing-restart-contract-promises-untouched-agent.md) — A
  user can be left with a stopped agent and no replacement after a goal changes, despite the general promise that a late
  consent refusal leaves it running.

- [`trailing-codex-drift-pass-reply-was.md`](trailing-codex-drift-pass-reply-was.md) — The live check can report
  successful steering and recall when the final answer no longer contains the label. Claude recall checks also count
  withdrawn replies.

- [`trailing-blocked-agent-help-test-no.md`](trailing-blocked-agent-help-test-no.md) — The Settings test can pass if
  only the experimental Codex is named.

- [`trailing-notifications-says-codex-gets-blocked.md`](trailing-notifications-says-codex-gets-blocked.md) — Users
  relying on a notification can leave a session unattended without knowing the agent was never asked to report a wait.

- [`trailing-bare-older-codex-model-id.md`](trailing-bare-older-codex-model-id.md) — Typing a known older model into New
  and pressing Enter can select Codex (Farhelm) instead of terminal Codex based on a past launch.

- [`trailing-unsolicited-settings-update-prompt-handoff.md`](trailing-unsolicited-settings-update-prompt-handoff.md) —
  Farhelm can warn that a switch failed and keep the wrong model for Restart even when Codex applied it.

- [`trailing-ended-format-session-restore-unsent.md`](trailing-ended-format-session-restore-unsent.md) — After an
  upgrade a closed Codex chat can show a model selection that never took effect and cannot be sent.

- [`trailing-snapshot-size-test-omits-pending.md`](trailing-snapshot-size-test-omits-pending.md) — The snapshot test can
  pass without testing the space needed for a newer model and effort alongside an unconfirmed attempt. No runtime
  failure established.

- [`trailing-codex-drops-next-active-goal.md`](trailing-codex-drops-next-active-goal.md) — The meter can keep showing
  the previous turn’s percentage after Codex has reported a newer one and gone idle.

- [`trailing-deferred-codex-replay-expose-checkpoint.md`](trailing-deferred-codex-replay-expose-checkpoint.md) — After a
  supervisor update under heavy backlog, reconnecting can show an old percentage even when Codex has already sent a
  newer reading or changed models.

- [`trailing-upgrading-during-pending-first-start.md`](trailing-upgrading-during-pending-first-start.md) — After a
  supervisor upgrade the first turn in a resumed chat can show no context meter even after Codex confirms the user's
  prompt and supplies fresh counts.

- [`trailing-goal-starting-codex-confirms-idle.md`](trailing-goal-starting-codex-confirms-idle.md) — When Codex starts
  new work while Farhelm is finishing reconnect checks, even fresh counts after those checks can leave the context meter
  blank for that turn.

- [`trailing-codex-ignores-usage-explicitly-rerouted.md`](trailing-codex-ignores-usage-explicitly-rerouted.md) — A turn
  can show its actual model but no context reading if Codex reports usage before answering a separate settings check. If
  that is its last report the meter stays blank.

- [`trailing-shift-tab-row-menu-hides.md`](trailing-shift-tab-row-menu-hides.md) — In a small window with two adjacent
  Replace questions, tabbing through one can show only its neighbor, hiding the control the keyboard will operate.

- [`trailing-add-host-dialog-accepts-later.md`](trailing-add-host-dialog-accepts-later.md) — The second click of a
  double-click can still answer a waiting agent request through Add host. The card and the dialog use different click
  rules.

- [`trailing-replace-answer-scrolled-out-list.md`](trailing-replace-answer-scrolled-out-list.md) — Unverified after
  investigation. When another client collapses a group, Enter meant to bring a hidden Replace answer back into view can
  instead confirm the replacement immediately.

- [`trailing-frame-capability-click-edit-custom.md`](trailing-frame-capability-click-edit-custom.md) — Clicking a
  reporting or resumption checkbox just after Save can change what the form shows without changing what gets saved.
  Adding an agent clears that edit on success. Editing an existing agent leaves an unexpected unsaved change.

- [`trailing-replace-busy-session-test-claims.md`](trailing-replace-busy-session-test-claims.md) — The test checks what
  the app says when another operation blocks Replace, but gives a false account of how a user can reach that state.

- [`trailing-update-refusal-test-stopped-checking.md`](trailing-update-refusal-test-stopped-checking.md) — The test
  could pass if a failed host update still named its destination to a screen reader but stopped showing it to sighted
  users.

- [`trailing-escape-during-shift-drag-cancels.md`](trailing-escape-during-shift-drag-cancels.md) — While dragging across
  sessions with Shift held, use the approval shortcut, release the modifiers while keeping the mouse down, then press
  Escape. The old marks return but the keyboard stays on the card until another Escape.

- [`trailing-approval-shortcut-inside-waiting-session.md`](trailing-approval-shortcut-inside-waiting-session.md) — An
  alert can still arrive after the user presses the approval shortcut in the active terminal while it shows as waiting,
  even if there is no approval to focus.

- [`trailing-delayed-records-push-publish-edits.md`](trailing-delayed-records-push-publish-edits.md) — A retry can
  include newer unfinished edits in the earlier push, even if that push already arrived.

- [`trailing-retry-diversity-test-assumes-six.md`](trailing-retry-diversity-test-assumes-six.md) — The records tests can
  fail on a coarse clock even if the command samples the clock afresh every time.

- [`trailing-repeating-settings-change-lost-answer.md`](trailing-repeating-settings-change-lost-answer.md) — The new
  advice says repeating a settings command will find out whether it succeeded. It can instead undo another operator's
  more recent change.

- [`trailing-lock-release-test-wait-out.md`](trailing-lock-release-test-wait-out.md) — A regression that blocks other
  records commands for several minutes could just make the test slow and still show green.

- [`trailing-one-records-push-pay-two.md`](trailing-one-records-push-pay-two.md) — A delayed push can lose the machine
  name it already found, leaving status tooling without the location of that executor. A hung lookup also costs up to
  six seconds instead of three.

- [`trailing-releasing-permission-button-moving-focus.md`](trailing-releasing-permission-button-moving-focus.md) — If
  you move to Sessions with the keyboard while holding a permission button down, releasing it can send your next
  keystrokes back into the form.

- [`trailing-records-diagnostic-test-passes-even.md`](trailing-records-diagnostic-test-passes-even.md) — A regression
  dropping the IDs needed to investigate earlier attempts would pass the test meant to protect them.

- [`trailing-fetch-lock-test-fail-uncontended.md`](trailing-fetch-lock-test-fail-uncontended.md) — A busy worker can
  report a locking regression even when the first attempt acquired a free lock.

- [`trailing-backup-retry-ending-refused-ref.md`](trailing-backup-retry-ending-refused-ref.md) — When a backup recovers
  from a server error but cannot update a local branch, the failure report hides the earlier service failure.

- [`trailing-backup-treats-rejected-branch-transfer.md`](trailing-backup-treats-rejected-branch-transfer.md) — If the
  backup cannot create a branch after fetching it, the maintainer loses the update line showing which commit failed to
  install.

- [`trailing-recovery-card-test-never-checks.md`](trailing-recovery-card-test-never-checks.md) — The test could pass
  even if dismissing the warning dropped the file from the unsent prompt.

- [`trailing-scrolling-sidebar-control-fully-out.md`](trailing-scrolling-sidebar-control-fully-out.md) — Unverified
  after investigation. Help may briefly obscure an open menu as a sidebar row scrolls away.

- [`trailing-group-move-commands-no-longer.md`](trailing-group-move-commands-no-longer.md) — On a session group, a
  screen reader repeats the direction of the move and loses the explanation of where the group will land.

- [`trailing-clicking-copy-session-notification-moves.md`](trailing-clicking-copy-session-notification-moves.md) —
  Clicking a conversation or container ID copy button can move the keyboard user's place in the bell list. The next Tab
  starts from the entries instead of the previous control.

- [`trailing-managed-mac-window-check-accepts.md`](trailing-managed-mac-window-check-accepts.md) — A release test can
  report success without checking whether dragging a tab or Delete moves the window, or whether the window stays put
  when Settings closes.

- [`trailing-closing-covering-question-queued-switch.md`](trailing-closing-covering-question-queued-switch.md) — When
  Keep sessions running disappears under a dialog, closing it during a template update can leave the next Enter on an
  unintended launcher control.

- [`trailing-staging-cleanup-test-passes-sweep.md`](trailing-staging-cleanup-test-passes-sweep.md) — The regression test
  can stay green if cache cleanup starts removing links to older files.

- [`trailing-staging-test-cannot-catch-losing.md`](trailing-staging-test-cannot-catch-losing.md) — A cleanup change that
  starts deleting unrelated temporary files could pass the revised regression test.

- [`trailing-artifact-id-test-never-checks.md`](trailing-artifact-id-test-never-checks.md) — The release test can pass
  even if assembly starts downloading archives before noticing a later builder supplied no ID.

- [`trailing-citation-self-test-passes-prose.md`](trailing-citation-self-test-passes-prose.md) — The checker’s test does
  not catch a change that would bring back spurious warnings for an unambiguous section label.

- [`trailing-release-gate-tests-debug-cli.md`](trailing-release-gate-tests-debug-cli.md) — Passing the CentOS check does
  not show that the program users receive can provision and run on CentOS. A failure specific to the optimized release
  can escape that check.

- [`trailing-annotated-tag-test-passes-even.md`](trailing-annotated-tag-test-passes-even.md) — A regression blocking
  valid annotated release tags would still pass the test meant to check their target.

- [`trailing-writer-gate-test-accepts-optional.md`](trailing-writer-gate-test-accepts-optional.md) — The release test
  can stay green if the publication job stops requiring approval.

- [`trailing-writer-test-checks-final-four.md`](trailing-writer-test-checks-final-four.md) — A release could include an
  extra file and still pass the offline test for uploading exactly four files.

- [`trailing-stale-builder-retry-test-stale.md`](trailing-stale-builder-retry-test-stale.md) — The retry test can pass
  when the release gate no longer checks that rebuilt files match the builder’s result.

- [`trailing-configured-dictation-test-passes-sequence.md`](trailing-configured-dictation-test-passes-sequence.md) — The
  test can miss a regression where the dictation shortcut dismisses template entry but never triggers dictation.

- [`trailing-quick-switcher-template-picks-default.md`](trailing-quick-switcher-template-picks-default.md) — Picking a
  template without placement for editing beside a disposable session shows this machine and potentially a local recent
  folder instead of a fresh environment with the same recipe and place.

- [`trailing-changed-host-settings-escape-test.md`](trailing-changed-host-settings-escape-test.md) — The test no longer
  catches a save that takes focus back after the user moved on.

- [`trailing-pointer-movement-over-help-clear.md`](trailing-pointer-movement-over-help-clear.md) — A click with slight
  movement on a switch explanation can cancel the selected text in a still-focused field. Typing then inserts at the
  caret instead of replacing the selection.

- [`trailing-closing-scrolled-credentials-page-leave.md`](trailing-closing-scrolled-credentials-page-leave.md) — With
  different Tensorlake keys entered on two pages, Save on closing can leave Settings open with no visible explanation
  and nothing saved.

- [`trailing-mac-settings-close-beneath-own.md`](trailing-mac-settings-close-beneath-own.md) — A successful closing save
  can remove Settings from under the tunnel warning opened there. Cancel then leaves no Settings dialog to return to.

- [`trailing-cancelling-quit-export-completes-clip.md`](trailing-cancelling-quit-export-completes-clip.md) — If export
  finishes behind the unfinished-messages warning, cancelling Quit can scroll the end of the destination out of view.

- [`trailing-old-panel-notice-test-lost.md`](trailing-old-panel-notice-test-lost.md) — A stale notice could say nothing
  was exported or imported throughout the new transfer without this test catching it.

- [`trailing-import-test-checks-covered-text.md`](trailing-import-test-checks-covered-text.md) — Users see the
  confirmation buttons dim while replacement runs. The test could still pass if the question stopped showing that
  change.

- [`trailing-resumed-reviews-missing-final-usage.md`](trailing-resumed-reviews-missing-final-usage.md) — A resumed
  reviewer can count as fully measured even when the final assignment’s token count is missing.

- [`trailing-edited-ordinary-plan-bypass-expedited.md`](trailing-edited-ordinary-plan-bypass-expedited.md) — An executor
  can start work that now conflicts with the maintainer’s expedited plan, delaying that plan.

- [`trailing-replaying-pre-diagnostics-pass-prints.md`](trailing-replaying-pre-diagnostics-pass-prints.md) — When a
  maintainer resumes an older round, the recorder can report that it measured rereading for a pass whose saved summary
  still says it did not.

- [`trailing-golden-publish-advice-test-bypasses.md`](trailing-golden-publish-advice-test-bypasses.md) — The tests can
  pass even if a failed, partial, or differently rendered run starts recommending publication.

- [`trailing-summary-skips-execution-reviews-given.md`](trailing-summary-skips-execution-reviews-given.md) — A combined
  plan and round cost report can silently exclude all the execution reviewers and still report zero missing
  measurements.

- [`trailing-golden-publication-instructions-fail-output.md`](trailing-golden-publication-instructions-fail-output.md) —
  A successful boat update can print a publication command that fails when copied as directed.

- [`trailing-evicting-hidden-chat-loses-refused.md`](trailing-evicting-hidden-chat-loses-refused.md) — If the host
  refuses a new conversation while the user is away, visiting five other chats can erase both the command and the reason
  it failed.

- [`trailing-parking-test-pass-escape-never.md`](trailing-parking-test-pass-escape-never.md) — The changed regression
  test can miss a failure to exercise switching chats after a clear. No user-visible failure follows from the test
  itself.

- [`trailing-format-split-adoption-checks-consistency.md`](trailing-format-split-adoption-checks-consistency.md) — A
  regression that forgets an older session's undelivered message could pass the upgrade tests.

- [`trailing-busy-clear-end-end-test.md`](trailing-busy-clear-end-end-test.md) — The test would miss a viewer receiving
  two refusals for one clear command.

- [`trailing-valid-first-form-racing-escape.md`](trailing-valid-first-form-racing-escape.md) — If a user stops a turn
  just as the agent asks its first question and the agent then exits without answering the prompt request, Farhelm can
  warn that a message might not have reached the agent even though the question supplied delivery evidence.

- [`trailing-longest-context-hover-lose-digits.md`](trailing-longest-context-hover-lose-digits.md) — The test checks the
  counts requested for the tooltip but would miss digits cut off inside the card.

- [`trailing-escape-immediately-ctrl-take-back.md`](trailing-escape-immediately-ctrl-take-back.md) — Pressing Ctrl+C and
  then Escape before the next message is acknowledged can remove that message from the queue when the user meant to stop
  the visible turn.

- [`trailing-prompt-strip-promise-cancel-running.md`](trailing-prompt-strip-promise-cancel-running.md) — Following the
  on-screen Escape hint while a message is sending can bring the message back and leave the visible turn running.

- [`trailing-upgrade-trims-prompt-during-restore.md`](trailing-upgrade-trims-prompt-during-restore.md) — After an
  upgrade, a delivery warning can omit files the user needs to reattach and undercount the total.

- [`trailing-exit-racing-prompt-write-leaves.md`](trailing-exit-racing-prompt-write-leaves.md) — A user can be told a
  message might have reached the agent and hesitate to resend even when Farhelm learns it never arrived.

- [`trailing-upgraded-queue-reuse-older-echo.md`](trailing-upgraded-queue-reuse-older-echo.md) — After an upgrade, a
  waiting message that never gets sent can be missing from recall because a different earlier message appears in the
  chat under the same ID.

- [`trailing-up-show-message-twice-migration.md`](trailing-up-show-message-twice-migration.md) — After an upgrade with
  more than 64 messages still awaiting writes, the first message can appear again as the newest recall choice if the
  agent exits without answering.

- [`trailing-escape-cancel-newly-released-prompt.md`](trailing-escape-cancel-newly-released-prompt.md) — If a message
  starts between joining the queue and the host receiving Escape, the agent can continue working without the promised
  stop warning.

- [`trailing-per-send-window-test-passes.md`](trailing-per-send-window-test-passes.md) — A regression could tell a user
  that an older message definitely never arrived when it may have arrived. The test named for each send’s individual
  window would miss it.

- [`trailing-message-refused-user-fills-form.md`](trailing-message-refused-user-fills-form.md) — While answering an
  agent question, the user can miss that a message came back, especially with the transcript scrolled away.

- [`trailing-two-escapes-erase-stop-warning.md`](trailing-two-escapes-erase-stop-warning.md) — A turn can keep running
  after Stop without showing the reminder that Restart or Stop can end it.

- [`trailing-voice-test-fresh-conversation-reconnects.md`](trailing-voice-test-fresh-conversation-reconnects.md) — The
  recording test could pass if sending kept audio broke only after a successful conversation change.

- [`trailing-reconnect-discovers-two-discarded-messages.md`](trailing-reconnect-discovers-two-discarded-messages.md) —
  After a lost connection, several messages discarded together can get individual warnings without the promised total
  number of messages and files to check.

- [`trailing-acp-exit-test-fixes-warning.md`](trailing-acp-exit-test-fixes-warning.md) — The check that users see why
  messages disappeared before the queue empties cannot catch a reversal of those events.

- [`trailing-second-disconnect-recovery-saves-put.md`](trailing-second-disconnect-recovery-saves-put.md) — When the
  agent connection drops twice, a message sent between reconnects can appear older than messages already reported lost.
  This reverses recall order and can make the newest message age out first.

- [`trailing-second-adoption-during-clear-erase.md`](trailing-second-adoption-during-clear-erase.md) — A message sent by
  another agent during /clear can disappear without the promised warning even after Farhelm saved the loss. The new
  conversation leaves no reminder to check it.

- [`trailing-filtered-bulk-stop-becomes-visible.md`](trailing-filtered-bulk-stop-becomes-visible.md) — If the user
  clears a filter during a bulk Stop, a completed Stop can still say it is waiting until another operation or window
  reset.

- [`trailing-late-rename-test-cannot-detect.md`](trailing-late-rename-test-cannot-detect.md) — The test would miss a
  regression that closes Rename on a disconnected host’s cached title.

- [`trailing-recovering-notifications-hide-pending-stop.md`](trailing-recovering-notifications-hide-pending-stop.md) —
  If Notifications cannot load when the window opens, an old failure can make a new Stop look finished while the host is
  still working.

- [`trailing-late-rename-success-close-editor.md`](trailing-late-rename-success-close-editor.md) — After a slow Save,
  starting another title with an input method can lose the text being composed when the previous Save succeeds.

- [`trailing-promptless-environment-launches-open-offer.md`](trailing-promptless-environment-launches-open-offer.md) — A
  launch without a first message can open a different session or report the wrong session as started.

- [`trailing-launcher-contract-says-failed-first.md`](trailing-launcher-contract-says-failed-first.md) — The launcher's
  retention promise contradicts the recovery that lets users retrieve a failed direct-agent first message after
  reopening Farhelm.

- [`trailing-take-back-regression-test-misses.md`](trailing-take-back-regression-test-misses.md) — The test would pass
  even if quitting stopped warning about a message being taken back from a saved queue.

- [`trailing-delayed-file-paste-commit-different.md`](trailing-delayed-file-paste-commit-different.md) — Paste a file
  into a draft and press Up while Farhelm reads the clipboard. The file can land on the older message and Down no longer
  restores the draft.

- [`trailing-history-restoration-audio-append-move.md`](trailing-history-restoration-audio-append-move.md) — After
  clicking the end of the first wrapped row, browsing back to the draft or receiving audio can move the cursor to the
  next row. Up then moves within the draft instead of recalling history.

- [`trailing-replacement-agent-assertion-redraws-checking.md`](trailing-replacement-agent-assertion-redraws-checking.md)
  — The test could miss a brief display of the previous agent immediately after replacement. No product failure
  observed.

- [`trailing-reopening-recalled-fragment-lets-model.md`](trailing-reopening-recalled-fragment-lets-model.md) — A model
  command filled from a recalled partial name shows choices during a history walk. Down changes the highlighted model
  instead of returning to the user's draft.

- [`trailing-exit-warning-tells-users-wait.md`](trailing-exit-warning-tells-users-wait.md) — After switching to Command
  and launching, Cancel and wait can leave the user without any way to get the hidden Agent message back.

- [`trailing-save-template-close-launcher-quit.md`](trailing-save-template-close-launcher-quit.md) — If a template
  finishes saving while the exit warning is open, Cancel may return to a page with no launcher even though the warning
  directs the user there.

- [`trailing-replaced-no-room-draw-make.md`](trailing-replaced-no-room-draw-make.md) — An open model menu can stay
  visible while Enter uses the agent’s replacement setting instead of refusing the withdrawn one.

- [`trailing-tab-closes-model-effort-menu.md`](trailing-tab-closes-model-effort-menu.md) — If settings arrive while
  typing, Tab completes the command but closes the list, so the next arrow goes to prompt history instead of the
  available choices.

- [`trailing-unseen-command-arrow-test-never.md`](trailing-unseen-command-arrow-test-never.md) — The test for skipping
  new commands before they appear would still pass if Down picked an unseen command.

- [`trailing-undo-pasting-over-numbered-checkout.md`](trailing-undo-pasting-over-numbered-checkout.md) — A template name
  already numbered because it was taken looks restored after Undo, but Save as template can now save the numbered text
  instead of the original base.

- [`trailing-editor-undo-bring-back-discarded.md`](trailing-editor-undo-bring-back-discarded.md) — After undoing an
  agent switch, Undo inside the restored prompt can replace it with the other agent’s template text.

- [`trailing-identical-value-launcher-tests-infer.md`](trailing-identical-value-launcher-tests-infer.md) — Tests can
  pass with a prompt or wrapper that looks unlocked but still rejects typing, or the reverse.

- [`trailing-undoing-first-prefix-edit-silently.md`](trailing-undoing-first-prefix-edit-silently.md) — After pasting in
  the wrapper and undoing, saving a template with the default checklist can pin a remembered prefix or explicitly clear
  one on later use.

- [`trailing-recovery-card-test-cannot-detect.md`](trailing-recovery-card-test-cannot-detect.md) — The test could pass
  if recovering text unnecessarily opened a chat connection.

- [`trailing-whole-environment-delete-leaves-sibling.md`](trailing-whole-environment-delete-leaves-sibling.md) —
  Deleting a sandbox or container through one session can leave other chats from that environment held by the app in the
  background after they are gone.

- [`trailing-retrying-keyed-create-erase-last.md`](trailing-retrying-keyed-create-erase-last.md) — Retrying the original
  creation request can temporarily remove the only conversation ID shown for manual recovery, even though the same
  supervisor still knows it.

- [`trailing-supervisor-advises-entering-unsaved-codex.md`](trailing-supervisor-advises-entering-unsaved-codex.md) —
  After losing the host of a newly confirmed Codex conversation before it is recorded, a restart refusal tells the user
  to enter that ID manually. The suggested recovery fails if no session saved that root.

- [`trailing-restoring-current-checkpoints-turns-literal.md`](trailing-restoring-current-checkpoints-turns-literal.md) —
  After a supervisor restart, a tool's actual final line can disappear and the chat can claim the output was partial.

- [`trailing-refitting-paired-edit-excerpts-replace.md`](trailing-refitting-paired-edit-excerpts-replace.md) — Chat can
  label a difference thousands of bytes into a line as only tens of bytes from the start.

- [`trailing-long-second-line-strand-half.md`](trailing-long-second-line-strand-half.md) — Chat can omit thousands of
  lines that would fit in an edit preview when another file has a long line.

- [`trailing-raw-cut-codex-patch-leaves.md`](trailing-raw-cut-codex-patch-leaves.md) — Opening a shortened edit can
  offer a link to a different page or file because the end of the name was omitted.

- [`trailing-visible-control-beside-tilde-fence.md`](trailing-visible-control-beside-tilde-fence.md) — A line of code
  containing tildes and a control character can disappear from the reply and its copy. Later code can be formatted as
  prose instead.

- [`trailing-pending-effort-change-erase-warning.md`](trailing-pending-effort-change-erase-warning.md) — After
  reconnecting during a turn, the user may lose the warning that their model switch never arrived just because a
  different setting is still waiting for a reply.

- [`trailing-long-chat-burst-probe-cannot.md`](trailing-long-chat-burst-probe-cannot.md) — The long-chat benchmark can
  pass when the app processes a permission question after text that was supposed to follow it.

- [`trailing-restart-recommend-unavailable-restart-form.md`](trailing-restart-recommend-unavailable-restart-form.md) —
  While retrying a conversation check, Farhelm can tell users to enter an ID now in a form they cannot open.

- [`trailing-helm-offline-recovery-reuse-older.md`](trailing-helm-offline-recovery-reuse-older.md) — The session list
  can still show a running chat as ended if Farhelm missed the brief period when its new status was available.

- [`trailing-appending-interleaved-reply-dismisses-menu.md`](trailing-appending-interleaved-reply-dismisses-menu.md) —
  When the agent continues an earlier reply after another one, a menu on a completed line of that reply disappears and
  the user's choice is lost.

- [`trailing-early-enter-test-cannot-detect.md`](trailing-early-enter-test-cannot-detect.md) — A regression opening the
  same browser tab twice on held Enter could pass the test for a single open.

- [`trailing-copy-table-include-newly-revealed.md`](trailing-copy-table-include-newly-revealed.md) — A quick Copy table
  after an early label click can copy a URL still hidden in the visible table.

- [`trailing-identical-replacement-inherit-previous-chat.md`](trailing-identical-replacement-inherit-previous-chat.md) —
  After an early click reveals an address, a corrected reply that puts the same label back in the same spot can ignore
  hover and clicks until the pointer moves.

- [`trailing-appending-earlier-reply-hides-already.md`](trailing-appending-earlier-reply-hides-already.md) — An address
  revealed in chat can disappear when the agent adds more text to that reply after other output. Copying the unchanged
  line then omits the address.

- [`trailing-known-local-mac-loopback-labels.md`](trailing-known-local-mac-loopback-labels.md) — Once the Mac knows a
  session is local, an early click can show the loopback address without the explanation promised for Mac loopback
  links.

- [`trailing-printed-url-directly-beside-live.md`](trailing-printed-url-directly-beside-live.md) — When a Markdown link
  includes its trailing space inside the label and a printed web address follows immediately, the reader sees two
  separate destinations but only the label responds.

- [`trailing-refusal-matrix-would-accept-update.md`](trailing-refusal-matrix-would-accept-update.md) — A test meant to
  catch misleading update recommendations would pass if the runtime classified an unknown older format as newer.

- [`host-proof-evidence-root.md`](host-proof-evidence-root.md) — Scripted proof drops the configured evidence root and
  records under /tmp instead

- [`host-proof-ssh-preflight.md`](host-proof-ssh-preflight.md) — The self-SSH preflight can hang indefinitely before the
  recorder starts

- [`host-proof-import-order.md`](host-proof-import-order.md) — The startup test can pass after the helper imports the
  SDK before checking trust

- [`host-proof-cancel-cleanup.md`](host-proof-cancel-cleanup.md) — Cancelling a local scripted proof leaves the detached
  agent host running across reruns

- [`host-proof-cancel-test.md`](host-proof-cancel-test.md) — The cancellation test passes even if the runner waits
  before forwarding cancellation

- [`closing-mute-submenu.md`](closing-mute-submenu.md) — A closing marked-session menu still accepts a mute duration
  through its submenu

- [`wayland-event-time-test.md`](wayland-event-time-test.md) — Wayland’s late-press regression test bypasses the event
  time handoff it is meant to protect

- [`stop-warning-unpresented.md`](stop-warning-unpresented.md) — A key event can consume the changed Stop warning before
  it reaches the screen during keyboard recovery

- [`launcher-notice-previous-form.md`](launcher-notice-previous-form.md) — Open launcher can reopen the prior form when
  the click starts just after the new notice appears

- [`delete-late-unread-poll.md`](delete-late-unread-poll.md) — A failed Delete can copy the old chat's unread flag
  before its final poll updates it

- [`auto-dismiss-enter-test.md`](auto-dismiss-enter-test.md) — The prompt menu test misses a fresh Enter reaching chat
  after automatic dismissal

- [`effort-pick-changed-model.md`](effort-pick-changed-model.md) — An Effort choice shown for one Codex model can apply
  to a different model

- [`model-menu-effort-mark.md`](model-menu-effort-mark.md) — The Model menu loses the next-turn or checking mark on an
  effort-only switch

- [`staged-permission-width.md`](staged-permission-width.md) — A narrow pane can hide Next turn for staged Codex
  permissions despite conflicting layout rules

- [`disabled-permission-focus.md`](disabled-permission-focus.md) — The keyboard menu puts focus on disabled permission
  choices instead of the named explanation

- [`empty-menu-explanation-test.md`](empty-menu-explanation-test.md) — The empty-menu test passes without proving that
  keyboard users can reach or read the explanation

- [`model-effort-focus-help.md`](model-effort-focus-help.md) — Model and Effort menu items have no hover or keyboard
  focus help

- [`oversized-permission-choice.md`](oversized-permission-choice.md) — Enter silently keeps scrolling a permission
  choice that cannot fit in either menu

- [`slash-late-permission-row.md`](slash-late-permission-row.md) — A late /permission command moves the highlight off
  /clear in the open slash menu

- [`permission-dismisses-model-warning.md`](permission-dismisses-model-warning.md) — Changing Permissions removes an
  unrelated reconnect warning about a lost model change

- [`permission-cancel-description.md`](permission-cancel-description.md) — Both menus describe cancelling a staged Codex
  permission as an expiring next-turn change

- [`permission-filter-evidence-test.md`](permission-filter-evidence-test.md) — The empty permission filter test can pass
  after losing the evidence it promises to retain

- [`observed-access-hides-unknown.md`](observed-access-hides-unknown.md) — A prior unrestricted report hides unknown
  current access in session hover and accessible text

- [`permission-receipt-after-exit.md`](permission-receipt-after-exit.md) — An agent exit before the matching permission
  receipt leaves an acknowledged command in the draft

- [`permission-revision-size.md`](permission-revision-size.md) — An exact-fit permission menu can disconnect the viewer
  when its revision gains a digit

- [`original-format-fourteen-fixtures.md`](original-format-fourteen-fixtures.md) — Later commit replaced eleven frozen
  format 14 checkpoint blobs and lost the original adoption checks

- [`permission-refresh-tab-test.md`](permission-refresh-tab-test.md) — Tab update masks missing permission-specific
  refresh invalidation in the late-reply test

- [`permission-timeout-wording.md`](permission-timeout-wording.md) — Permission timeout omits that the helm is still
  waiting and the change may yet apply

- [`clear-mode-promise.md`](clear-mode-promise.md) — /clear promises a specific Antigravity mode even though the new
  conversation chooses its own

- [`mode-switch-stale-wait.md`](mode-switch-stale-wait.md) — The editor keeps telling users to wait after Antigravity
  finishes changing modes

- [`grouped-mode-switch.md`](grouped-mode-switch.md) — Grouped Antigravity modes work at setup but disable live
  switching

- [`clear-receipt-stale-command.md`](clear-receipt-stale-command.md) — An acknowledged /clear can leave the picked
  command in the editor when metadata wins the race

- [`clear-receipt-refusal-test.md`](clear-receipt-refusal-test.md) — The late /clear receipt test injects a refusal the
  typed route cannot emit

- [`clear-restoration-hold.md`](clear-restoration-hold.md) — Prompts are refused instead of held while a restoring
  /clear awaits its HTTP receipt

- [`clear-mode-after-menu-loss.md`](clear-mode-after-menu-loss.md) — A mode change first reported after menu loss skips
  the /clear disclosure

- [`filtered-clear-stale-row.md`](filtered-clear-stale-row.md) — Filtering out /clear during a mode update can bring
  back a stale row that keeps refusing Enter

- [`plan-only-clear-restoration.md`](plan-only-clear-restoration.md) — A valid Plan-only update hides the Guarded
  restoration on /clear

- [`clear-stale-return-note.md`](clear-stale-return-note.md) — Restoring /clear can leave an old returned-message note
  beside a new draft

- [`antigravity-pending-strip.md`](antigravity-pending-strip.md) — The Antigravity strip replaces the reported mode with
  an unanswered choice

- [`codex-switch-status-contract.md`](codex-switch-status-contract.md) — The status contract still says an unrestricted
  Codex report fails a Guarded run even during an allowed switch

- [`codex-opening-warning-evidence.md`](codex-opening-warning-evidence.md) — A refused Codex opening downgrades observed
  unrestricted access to a possible bypass in the session list

- [`staged-clear-delivery-contract.md`](staged-clear-delivery-contract.md) — The dormant supervisor delivery contract
  promises queueing during Codex Clear but a staged pick causes a refusal

- [`lost-codex-current-shield.md`](lost-codex-current-shield.md) — A lost Codex session can retain a green shield after
  an unidentified permissions update

- [`evicted-permission-refusal.md`](evicted-permission-refusal.md) — Evicting a reconnected chat loses a late permission
  refusal while keeping its uncertainty note

- [`permission-refusal-reason-test.md`](permission-refusal-reason-test.md) — The late permission refusal test accepts
  any refusal text in place of the host’s reason

- [`replace-clears-undo.md`](replace-clears-undo.md) — A failed or cancelled Replace clears Undo in the surviving chat
  draft

- [`hidden-replace-return-placement.md`](hidden-replace-return-placement.md) — Hidden chat returns can land in the
  editor after Replace unlocks instead of staying in history

- [`offline-launch-copy-twice.md`](offline-launch-copy-twice.md) — Offline Copy lists a queued launch message twice if
  the first catch-up breaks before the ledger

- [`takeover-mismatch-clear.md`](takeover-mismatch-clear.md) — A takeover reported with a protocol mismatch leaves
  messages waiting for /clear instead of returning them

- [`quit-filtered-draft-label.md`](quit-filtered-draft-label.md) — Quit shows only the ID when a draft starts after the
  session row is filtered out

- [`failed-stop-disabled-answer.md`](failed-stop-disabled-answer.md) — A failed Stop can leave a live chat unable to
  answer its permission request until reconnect

- [`reopened-launch-keeps-hosts-open.md`](reopened-launch-keeps-hosts-open.md) — Succeeding a New or Clone launch
  reopened from a notice banner while on Hosts opens the session without closing the Hosts panel (`R-9DXX9`,
  `session_list/filters.rs`).

- [`new-container-empty-recipe-focus-race.md`](new-container-empty-recipe-focus-race.md) — Same-frame compatible recipe
  arrival and destination-preserving template apply in New container moves focus from the empty-recipe Recipes button to
  search instead of Cancel (`R-9BKQW`, `launcher/view/recipe_build.rs`).

- [`unterminated-stderr-dropped-on-open-pipe-exit.md`](unterminated-stderr-dropped-on-open-pipe-exit.md) — Direct-agent
  `Core::on_exited` omits an unterminated pre-exit stderr line from the unexpected-exit notice when a descendant keeps
  stderr open past exit (`direct_agent/runtime.rs`).

- [`agent-host-add-accepts-bare-port.md`](agent-host-add-accepts-bare-port.md) — Non-Tailscale
  `farhelm agent host add user@host:2222` raises an approval card and returns `HostAddAccepted` before Add host's probe
  rejects bare `host:port` (`R-X2H20`, `agent_requests.rs`).

- [`ssh-security-key-pin-prompt-unrecognized.md`](ssh-security-key-pin-prompt-unrecognized.md) — SSH
  `authentication_prompt` does not match security-key PIN prompts (`Enter PIN for ...`), losing the refused sign-in
  outcome and retry notice (`ssh_sign_in.rs`).

- [`podman-delete-cancel-step-prefix.md`](podman-delete-cancel-step-prefix.md) — Podman image build cancellation via
  `lock_podman_use` during recipe deletion is still prefixed with the last build step instead of reporting bare
  cancellation (`R-6ECXQ`, `environment/podman/build.rs`).

- [`records-trim-log-reread-and-rollback.md`](records-trim-log-reread-and-rollback.md) — `xtask` records `trim_log`
  re-reads `log.md` from disk instead of `head:path` and restores the pre-trim file on failed trim push without checking
  whether `MAIN` moved (`xtask/src/records/clone.rs`).

- [`trailing-adapter-signal-exit.md`](trailing-adapter-signal-exit.md) — Tests can obscure an early Claude adapter exit
  with a pipe error, timeout or JSON parse failure.

- [`trailing-adapter-partial-envelope.md`](trailing-adapter-partial-envelope.md) — The test for withholding private
  reasoning would still pass if the adapter moved thinking or signatures onto the outer frame.

- [`trailing-claude-gap-waiting-test.md`](trailing-claude-gap-waiting-test.md) — The test can pass even if a waiting
  prompt is unavailable for recovery after a gap.

- [`trailing-claude-startup-sequence-test.md`](trailing-claude-startup-sequence-test.md) — A regression replacing the
  actionable startup error with a lost-output warning would pass the test named for this distinction.

- [`trailing-claude-adoption-turn-id.md`](trailing-claude-adoption-turn-id.md) — If saved prompt identities disagree
  after Claude starts replying, a replacement supervisor can wait indefinitely for the wrong result and hold later
  prompts.

- [`trailing-claude-first-text-excerpt.md`](trailing-claude-first-text-excerpt.md) — A long answer received all at once
  can be shortened for both the live reader and anyone reopening the chat, even with ample history space.

- [`trailing-claude-text-completion-order.md`](trailing-claude-text-completion-order.md) — A change that swaps which
  preview gets corrected could pass the test meant to catch it.

- [`trailing-claude-restart-interrupted-reply.md`](trailing-claude-restart-interrupted-reply.md) — Restarting a captured
  Claude session during a later answer can leave the unfinished text in the conversation without any indication that it
  was cut short.

- [`trailing-claude-retraction-target.md`](trailing-claude-retraction-target.md) — After a long conversation the test
  could miss Claude withdrawing the wrong answer or leaving the newest one on screen.

- [`trailing-claude-overflow-exit-evidence.md`](trailing-claude-overflow-exit-evidence.md) — A failed test setup can
  look like a slow host, leaving maintainers without the reason the wait failed.

- [`trailing-claude-overlapping-receipts.md`](trailing-claude-overlapping-receipts.md) — A regression crediting the
  wrong answer could pass the test intended to catch it.

- [`trailing-claude-disabled-instructions-test.md`](trailing-claude-disabled-instructions-test.md) — The resume test
  passes even when the adapter supplies a field it claims to leave out.

- [`trailing-claude-profile-stdin.md`](trailing-claude-profile-stdin.md) — A working Claude installation can be rejected
  on every launch and Restart with misleading advice about Node.js.

- [`trailing-readiness-inherited-stdout.md`](trailing-readiness-inherited-stdout.md) — The test can miss a regression
  that makes a working Claude installation time out when a login job keeps output open.

- [`trailing-claude-node-version-drift.md`](trailing-claude-node-version-drift.md) — When two login shells choose
  different Node installations, readiness can pass and the actual Claude session can run on an unsupported build or fail
  after Restart has stopped the previous session.

- [`trailing-claude-private-launch-file.md`](trailing-claude-private-launch-file.md) — The product contract incorrectly
  says that only Codex writes launch instructions to disk. Terminal Claude also gets a temporary private launch file
  containing the blocked-agent text.

- [`trailing-claude-open-delivery-count.md`](trailing-claude-open-delivery-count.md) — The launch test could miss
  repeated delivery of the same instructions to Claude.

- [`trailing-claude-undecodable-home.md`](trailing-claude-undecodable-home.md) — A host whose home folder resolves to a
  name outside UTF-8 can pass Claude startup without the required path diagnostic if the launch uses a different home.

- [`trailing-claude-resume-after-eviction.md`](trailing-claude-resume-after-eviction.md) — A background tool can display
  the outcome and time of a later run.

- [`trailing-claude-foreground-child-clock.md`](trailing-claude-foreground-child-clock.md) — The time beside a subagent
  can jump back to zero, or appear for work whose start time was unknown.

- [`trailing-claude-wait-clock-test.md`](trailing-claude-wait-clock-test.md) — The regression test would pass if the
  displayed timer restarted when approval was requested.

- [`trailing-claude-overflow-child-test.md`](trailing-claude-overflow-child-test.md) — The test can miss losing track of
  a running child when the task list fills up.

- [`trailing-claude-parentless-retry-test.md`](trailing-claude-parentless-retry-test.md) — The test could miss a
  regression that cuts off the main answer when Claude reports a child retry on the root tool.

- [`trailing-child-wait-contract.md`](trailing-child-wait-contract.md) — The new rules say Restart skips confirmation
  when a child waits and no sibling or earlier command is running. Claude can still have a pending background command
  from this turn, and Farhelm correctly asks before stopping it.

- [`trailing-claude-adoption-first-denial.md`](trailing-claude-adoption-first-denial.md) — If the supervisor reconnects
  while a prompt is still going to Claude, a quick request for a decision can be refused without giving the user a
  choice.

- [`trailing-malformed-tool-id.md`](trailing-malformed-tool-id.md) — Claude can lose the whole exchange and unrelated
  pending decisions when Farhelm should decline just one malformed request.

- [`trailing-claude-denial-envelope.md`](trailing-claude-denial-envelope.md) — The test could pass even if Claude’s
  adapter copied denied tool input or call IDs into the surrounding message.

- [`trailing-claude-collision-callback-test.md`](trailing-claude-collision-callback-test.md) — The test catches a wrong
  callback answer but can miss an answer that never arrives.

- [`trailing-claude-repeated-form-headers.md`](trailing-claude-repeated-form-headers.md) — When Claude gives two
  questions the same short heading, the final review shows the heading twice without either question. Users must go back
  into each step to check which answer belongs where.

- [`trailing-claude-form-gap-count.md`](trailing-claude-form-gap-count.md) — Long questions can say there are more lines
  left to read than the form actually contains.

- [`trailing-claude-copy-reused-request.md`](trailing-claude-copy-reused-request.md) — Same-ID replacement checks focus
  only. A held click regression could pass.

- [`trailing-claude-checkout-result-replay.md`](trailing-claude-checkout-result-replay.md) — A client retrying after a
  lost reply can be told to enable Claude even when its session already exists and nothing needs starting.

- [`trailing-clear-refusal-restart.md`](trailing-clear-refusal-restart.md) — Claude can decline to clear the chat, yet
  Farhelm still leaves the saved conversation unavailable for Restart if the exchange failed before the refusal arrived.

- [`trailing-claude-ambiguous-environment-test.md`](trailing-claude-ambiguous-environment-test.md) — The checks could
  pass if Claude’s SDK was imported before rejecting an ambiguous folder or tool path.

- [`trailing-claude-version-label-digits.md`](trailing-claude-version-label-digits.md) — A label containing a digit,
  such as an architecture designation, makes Farhelm reject an otherwise unambiguous supported Claude version and
  recommend installing or updating it.

- [`trailing-claude-restart-pending-answers.md`](trailing-claude-restart-pending-answers.md) — If Restart ends the chat
  while Claude has yet to confirm an approval or form submission, Farhelm can show the decision in history without
  telling the user its delivery was uncertain.

- [`trailing-clear-guarded-check.md`](trailing-clear-guarded-check.md) — When the host reports that the mode check after
  Clear never reached Claude, the pane can keep waiting and collecting messages for a minute before reporting failure.

- [`trailing-quick-launch-claude-advice.md`](trailing-quick-launch-claude-advice.md) — With Claude disabled, a quick
  launch combining Claude (Farhelm) and a sandbox recipe tells the user to choose Launch to review terms. That button
  cannot open the terms for this draft. It reports the unsupported destination instead.

- [`trailing-claude-drift-version-read.md`](trailing-claude-drift-version-read.md) — A category-wide drift run can skip
  checking Claude and suggest installing software already present.

- [`trailing-claude-drift-output-bound.md`](trailing-claude-drift-output-bound.md) — A noisy or malfunctioning
  installation can exhaust the test runner’s memory while it checks versions and login.

- [`trailing-claude-refresh-summary.md`](trailing-claude-refresh-summary.md) — Someone implementing the summary alone
  could keep showing Guarded after the host stops supplying current permission evidence.

- [`trailing-trust-shared-hint-summary.md`](trailing-trust-shared-hint-summary.md) — A reader could show the terminal
  folder-trust reminder in a Claude (Farhelm) session even though the detailed rule excludes it.

- [`trailing-claude-drift-cli-identity.md`](trailing-claude-drift-cli-identity.md) — With two Claude installations, a
  maintainer can upgrade one version and receive a passing verdict for it while both launches used the other.

- [`trailing-claude-drift-old-version.md`](trailing-claude-drift-old-version.md) — The drift suite can report a
  regression for an installation that only needs an upgrade.

- [`trailing-clear-malformed-trigger-summary.md`](trailing-clear-malformed-trigger-summary.md) — The specification
  summary can lead an implementer to release messages into a conversation the user did not request. Current code handles
  this case.

- [`trailing-prompt-source-compatibility-test.md`](trailing-prompt-source-compatibility-test.md) — A reader that rejects
  agent-supplied initial prompts from format 15 could pass the test intended to protect the first supported version.

- [`trailing-claude-replace-initial-warning-test.md`](trailing-claude-replace-initial-warning-test.md) — The regression
  test can stay green if it stops exercising the extra message arriving when a warning is already showing.

- [`trailing-acp-failure-invalid-parameters.md`](trailing-acp-failure-invalid-parameters.md) — A failed session can
  still tell an agent its form was malformed. The revised rules could lead a maintainer to cancel that form instead.

- [`trailing-compact-dispatch-after-expiry.md`](trailing-compact-dispatch-after-expiry.md) — After a supervisor outage a
  long-expired request can start summarizing the conversation and spend tokens even as Farhelm gives up on the session.

- [`trailing-compact-settings-lock-test.md`](trailing-compact-settings-lock-test.md) — A test meant to keep settings
  fixed during compaction would miss a regression that lets a viewer change them.

- [`trailing-codex-startup-adoption.md`](trailing-codex-startup-adoption.md) — A failure to start an existing Codex
  session after an upgrade can escape both sets of adoption tests.

- [`trailing-compact-target-summary.md`](trailing-compact-target-summary.md) — The supervisor’s viewer-input summary
  would let an implementation compact the wrong run or accept a model change during compaction.

- [`trailing-compact-queue-shortcut-test.md`](trailing-compact-queue-shortcut-test.md) — The test can miss a missing
  explanation when the user tries to queue while compacting.

- [`trailing-compact-warning-eviction.md`](trailing-compact-warning-eviction.md) — Switching between sessions can leave
  a user looking at the original command without ever seeing that it might already have run.

- [`trailing-compact-recalled-command.md`](trailing-compact-recalled-command.md) — A draft set aside during startup can
  change meaning in history. Pressing Enter twice after recall can spend tokens compacting the conversation without any
  edit to the first word.

- [`trailing-compact-upload-guard-test.md`](trailing-compact-upload-guard-test.md) — The test would stay green if users
  could compact while an ordinary file was still uploading.

- [`trailing-compact-timeout-summary.md`](trailing-compact-timeout-summary.md) — A reader implementing the summary could
  let the user send again while Codex may still be compacting.

- [`trailing-compact-duplicate-request-test.md`](trailing-compact-duplicate-request-test.md) — The test can pass even if
  another viewer can start a new compaction while one is already running.

- [`trailing-compact-deferred-stop-test.md`](trailing-compact-deferred-stop-test.md) — A regression allowing a stale
  Stop to interrupt a later compaction would pass this test.

- [`trailing-claude-compact-stop-summary.md`](trailing-claude-compact-stop-summary.md) — A reader following the rule
  summary could interrupt a new Claude reply after the compaction had already finished.

- [`trailing-claude-ambiguous-builtin-test.md`](trailing-claude-ambiguous-builtin-test.md) — A regression that offers
  Compact on startup when a different command has the same name could pass the test intended to catch it.

- [`trailing-claude-compact-boundary-test.md`](trailing-claude-compact-boundary-test.md) — The test would miss a
  regression that reports success after two separate manual history changes.

- [`trailing-claude-compact-summary-contract.md`](trailing-claude-compact-summary-contract.md) — With messages queued,
  Claude can keep showing the count from before the completed turn until another turn finishes.

- [`trailing-claude-expired-context-read.md`](trailing-claude-expired-context-read.md) — After an update, Farhelm can
  ask Claude for a count it already discarded. If that call stalls, later compactions can lose their readings too.

- [`trailing-restart-interruption-test.md`](trailing-restart-interruption-test.md) — The regression test could miss a
  duplicate submission when history finishes loading on the final Restart.

- [`trailing-restart-history-log-eviction.md`](trailing-restart-history-log-eviction.md) — Farhelm can say Antigravity
  returned no earlier messages after showing them during startup

- [`trailing-resume-permission-notice.md`](trailing-resume-permission-notice.md) — Cancelling a permission from a failed
  resume can hide the notice that Antigravity returned no history

- [`trailing-latest-covers-scrollbar.md`](trailing-latest-covers-scrollbar.md) — A reader panning to the right in a
  short chat can find that grabbing the thumb to drag back jumps to the latest message instead.

- [`trailing-chat-scrollbar-paint-test.md`](trailing-chat-scrollbar-paint-test.md) — The regression test can pass with
  an invisible scrollbar that still takes clicks.

- [`trailing-table-scrollbar-copy.md`](trailing-table-scrollbar-copy.md) — A selection released over the bar below a
  wide table can unexpectedly include part of the next line, even offscreen.

- [`trailing-table-sideways-scroll-test.md`](trailing-table-sideways-scroll-test.md) — A test for scrolling over wide
  tables can miss a regression where the app swallows horizontal input.

- [`trailing-table-paging-test.md`](trailing-table-paging-test.md) — The paging test can miss a broken keyboard handoff
  from the transcript into a wide table.

- [`trailing-chat-drag-new-output.md`](trailing-chat-drag-new-output.md) — When a reply grows while the reader drags the
  chat scrollbar, the thumb can slip above the pointer. Dragging all the way down the track then leaves newer lines out
  of view and following off.

- [`trailing-multiclick-selection-summary.md`](trailing-multiclick-selection-summary.md) — Following the summary alone
  can make a double-click copy a different word after new output shifts a short conversation.

- [`trailing-table-resume-split-crlf.md`](trailing-table-resume-split-crlf.md) — A reply table can wrap differently live
  and after replay because a row was skipped when choosing column widths.

- [`trailing-copy-table-before-paint.md`](trailing-copy-table-before-paint.md) — The table pasted can contain more rows
  or different cell text than the completed table shown at click time.

- [`trailing-heading-completion-selection.md`](trailing-heading-completion-selection.md) — A selected hash sign can lose
  its highlight and stop copying when the agent finishes writing a heading beginning with the same sign.

- [`trailing-wrapped-row-margin-drag.md`](trailing-wrapped-row-margin-drag.md) — Extending a line selection into the
  margin beside the first wrap of another paragraph selects only part of that paragraph.

- [`trailing-empty-row-newline.md`](trailing-empty-row-newline.md) — Copying the same highlighted span again after more
  output can silently drop the final empty spreadsheet row.

- [`trailing-heading-drag-origin.md`](trailing-heading-drag-origin.md) — Dragging away and back on a work heading
  replaces the clipboard even though the pointer returned to its starting point.

- [`trailing-panned-table-hidden-columns.md`](trailing-panned-table-hidden-columns.md) — A sideways drag past the
  visible edge of a wide table can keep adding columns to the clipboard while the visible highlight stays still.

- [`trailing-dismissal-double-click-test.md`](trailing-dismissal-double-click-test.md) — A regression that swallows the
  second press of a fresh double-click after dismissing an upload error could go unnoticed.

- [`trailing-panned-double-click-target.md`](trailing-panned-double-click-target.md) — Two clicks separated by
  horizontal motion of a table can copy a word even when a different part of a long visible escape is under the pointer.

- [`trailing-wrapped-escape-drag.md`](trailing-wrapped-escape-drag.md) — Dragging forward over a wrapped escape can add
  the whole escape, lose it at the start of the next line, then add it again. Releasing there can leave it out of the
  copy.

- [`trailing-thought-append-selection.md`](trailing-thought-append-selection.md) — While reading an expanded thought, a
  new line below the selection can cancel a drag or clear the highlight and disable another Copy of unchanged words.

- [`trailing-address-reveal-drag.md`](trailing-address-reveal-drag.md) — Starting a drag on words after a link just as
  its address appears can copy part of the address instead of starting at the word pressed.

- [`trailing-model-pick-refusal.md`](trailing-model-pick-refusal.md) — Choosing the displayed model again sends a real
  request. If the host refuses it while the user reads earlier messages, the editor clears the command without showing
  the refusal.

- [`trailing-short-chat-work-pointer.md`](trailing-short-chat-work-pointer.md) — A reader who has never scrolled can get
  a second, uncertain message pointing to the bottom even while the agent's definite answer is visible.

- [`trailing-thought-blank-preview.md`](trailing-thought-blank-preview.md) — A thought that opens with a line of spaces
  in inline code can show only the thinking label and line count even with readable text on the next line.

- [`trailing-codex-fallback-name.md`](trailing-codex-fallback-name.md) — A child named like its automatic number can
  revert to a random nickname, making the pinned task harder to identify.

- [`trailing-subagent-tooltip-request-frame.md`](trailing-subagent-tooltip-request-frame.md) — When a question appears,
  the previous hover card can briefly obscure it.

- [`trailing-oversize-upload-advice.md`](trailing-oversize-upload-advice.md) — A user with 32 attachments who follows
  the prompt warning cuts their text only to have the recommended paste refused.

- [`trailing-tooltip-request-fixture.md`](trailing-tooltip-request-fixture.md) — The test can pass if tooltip
  suppression works only for permission requests from the main agent. It still detects a stale card on the generic row
  removal path.

- [`trailing-subagent-tooltip-session-removal.md`](trailing-subagent-tooltip-session-removal.md) — If the open session
  disappears while a subagent’s hover card is visible, the card can briefly appear over the replacement pane.

- [`trailing-recalled-prompt-composition.md`](trailing-recalled-prompt-composition.md) — After cancelling input at the
  end of a recalled multiline message, Up moves within the message instead of recalling the next older one.

- [`trailing-tall-slash-command.md`](trailing-tall-slash-command.md) — In a short window, the menu can show only the
  start of the expanded command description. Reading the rest requires a pointer or a larger window.

- [`trailing-dictation-dismiss-click-test.md`](trailing-dictation-dismiss-click-test.md) — The test claims to catch a
  click selecting text after a microphone error disappears, but a leaked selection still passes.

- [`trailing-dictation-default-device.md`](trailing-dictation-default-device.md) — If the Mac switches from one
  connected input to another, explicitly choosing the new default by name in the live menu leaves the original input
  recording.

- [`trailing-dictation-full-queue.md`](trailing-dictation-full-queue.md) — With a busy agent and a full queue, Farhelm
  can leave the recording in the prompt box without announcing that it was not sent.

- [`trailing-dictation-stale-advice.md`](trailing-dictation-stale-advice.md) — While browsing old prompts, the user
  hears how to return to the draft but the notice never mentions a new blocking question or permission request.

- [`trailing-dictation-microphone-error.md`](trailing-dictation-microphone-error.md) — If the mic fails before recording
  any audio while an earlier input choice is saving, the failure can disappear immediately, taking away its instructions
  and picker.

- [`trailing-dictation-gone-session-notice.md`](trailing-dictation-gone-session-notice.md) — Trying to attach existing
  audio to a full chat removes the microphone recovery instructions for a separate failed recording.

- [`trailing-approval-matching-titles.md`](trailing-approval-matching-titles.md) — Screen-reader users cannot
  distinguish two requests from different identically titled sessions on one host without opening them.

- [`trailing-restart-approval-legacy-agent.md`](trailing-restart-approval-legacy-agent.md) — When an agent asks to
  restart an older session, the approval can show the resume command without identifying the known agent that will run.

- [`trailing-shell-tab-switch-position-test.md`](trailing-shell-tab-switch-position-test.md) — A regression that returns
  a shell to live output too early could pass the test for typing after a session switch.

- [`trailing-final-screen-sideways-jump.md`](trailing-final-screen-sideways-jump.md) — After reopening a stopped
  full-screen program in a narrower pane, scrolling sideways to inspect its last frame can still leave the reader pulled
  back to older output.

- [`trailing-stalled-replay-position.md`](trailing-stalled-replay-position.md) — If a replay stalls after delivering the
  passage you were reading, the stopped viewer opens at the screen instead of that passage.

- [`trailing-shell-parking-position-test.md`](trailing-shell-parking-position-test.md) — A bug that revives an obsolete
  shell position when a background replay finishes could pass the new test.

- [`trailing-replay-original-width-test.md`](trailing-replay-original-width-test.md) — A resize that saves the wrong
  cell can pass the test meant to protect the reader’s position.

- [`trailing-live-erasure-shift-test.md`](trailing-live-erasure-shift-test.md) — The test can miss a live reset that
  restores a different passage after history was cleared.

- [`trailing-shorter-resend-position-test.md`](trailing-shorter-resend-position-test.md) — A reader could stay on an
  obsolete screen until the next frame and still pass the test for restoring history immediately.

- [`trailing-smoke-shell-replay.md`](trailing-smoke-shell-replay.md) — The host-add smoke test can time out because it
  types its first command while the terminal is still connecting.

- [`trailing-smoke-input-method-focus.md`](trailing-smoke-input-method-focus.md) — On Linux the smoke test can type into
  an earlier session and count its reply as success even if the new session never took focus.

- [`trailing-terminal-exit-wrong-stop.md`](trailing-terminal-exit-wrong-stop.md) — After Restart, a retained screen can
  lose its Stop explanation or have a later Stop hide the actual signal that ended the earlier program.

- [`trailing-new-terminal-os-error.md`](trailing-new-terminal-os-error.md) — A user whose new tab fails during setup can
  lose the reason for the failure and get no guidance on where to look.

- [`trailing-terminal-conflict-summary.md`](trailing-terminal-conflict-summary.md) — An implementation following only
  the summary could tell clients the session is missing when the session still exists and only its terminal is gone.

- [`trailing-agent-card-replace-test.md`](trailing-agent-card-replace-test.md) — An interrupted Antigravity (Farhelm)
  session tells the user to replace it before explaining how to reopen the conversation by ID. The updated test would
  reject a correction.

- [`trailing-custom-agent-reporting-test.md`](trailing-custom-agent-reporting-test.md) — A regression that hides
  recovery guidance for custom agents launched with reporting off could pass the new desktop test.

- [`trailing-replace-smoke-premise.md`](trailing-replace-smoke-premise.md) — The test can time out waiting for the
  plain-command heading without distinguishing a changed fixture or wrong open session from a menu regression.

- [`trailing-settings-search-blocked-bell.md`](trailing-settings-search-blocked-bell.md) — People looking for the bell
  that rings for blocked agents cannot find it by those words.

- [`trailing-delete-progress-summary.md`](trailing-delete-progress-summary.md) — A client following the summary alone
  could say “Deleting…” throughout, leaving users unaware that their command is being stopped.

- [`trailing-waiting-sound-search-test.md`](trailing-waiting-sound-search-test.md) — The test cannot detect a regression
  that makes the waiting sound impossible to find by its help text.

- [`trailing-restart-plain-command-help.md`](trailing-restart-plain-command-help.md) — Someone who ran a known agent as
  a command sees that Restart is unavailable but no longer learns which launch choice caused it.

- [`trailing-replace-notice-ambiguous-title.md`](trailing-replace-notice-ambiguous-title.md) — When several sessions
  share a title and host, the bell can tell the user to delete the older one without identifying which older session
  they replaced.

- [`trailing-replace-partial-session-id.md`](trailing-replace-partial-session-id.md) — A failed replacement can show a
  session ID in a file name even though the new rule says the message shows none.

- [`trailing-replace-partial-missing-row.md`](trailing-replace-partial-missing-row.md) — When the host removes the
  original but its answer is lost, the replacement can start without the user seeing what happened.

- [`trailing-sleeping-host-notice-test.md`](trailing-sleeping-host-notice-test.md) — The regression test checks that a
  sleeping host is labeled but misses the case where scrolling hides the warning before Restart or Replace.

- [`trailing-restart-footer-glyphs.md`](trailing-restart-footer-glyphs.md) — The new check can miss clipping of the
  sleeping-host warning in Farhelm's actual font.

- [`trailing-trash-retry-permission-advice.md`](trailing-trash-retry-permission-advice.md) — A failed Retry can replace
  the original ownership and permissions advice with a raw OS error.

- [`trailing-trash-rename-reply-test.md`](trailing-trash-rename-reply-test.md) — A regression returning the pre-move
  folder to the user would leave the new post-move assertion green.

- [`trailing-trash-hidden-name-collision.md`](trailing-trash-hidden-name-collision.md) — When an interrupted move leaves
  the checkout at its original location and a different folder occupies the intended destination, Trash can direct the
  user to the wrong folder.

- [`trailing-trash-visible-directory-test.md`](trailing-trash-visible-directory-test.md) — The test does not
  independently establish both choices are present when Trash decides which path to show.

- [`trailing-trash-notice-listing-test.md`](trailing-trash-notice-listing-test.md) — The test could claim the bell
  correctly withholds a path even if it never received any paths to choose from.

- [`trailing-session-limit-focus-test.md`](trailing-session-limit-focus-test.md) — A feedback dialog that opens without
  focusing the expected field could pass the new test.

- [`trailing-trash-reason-summary.md`](trailing-trash-reason-summary.md) — An implementation following the summary could
  name only the last folder and leave users unable to distinguish multiple nested mounts with that name.

- [`trailing-trash-shared-title.md`](trailing-trash-shared-title.md) — Two sessions on one host can share a name. When
  only one blocks cleanup, Trash can tell the user to delete that session without identifying which one.

- [`trailing-trash-orphan-membership.md`](trailing-trash-orphan-membership.md) — For a leftover checkout membership
  without a session, the new refusal directs the user to delete a session that cannot be selected.

- [`trailing-trash-mount-refusal-warning.md`](trailing-trash-mount-refusal-warning.md) — The failure tells users that
  the mount was untouched but omits that other files may already be gone.

- [`trailing-trash-retry-absolute-path.md`](trailing-trash-retry-absolute-path.md) — A saved cleanup failure can keep
  displaying an obsolete folder location after the host disconnects or cleanup resolves.

- [`trailing-replace-cleanup-busy-test.md`](trailing-replace-cleanup-busy-test.md) — The test could miss a regression
  that hides the cleanup notice while the replacement itself is stopping.

- [`trailing-hide-notice-recording-warning.md`](trailing-hide-notice-recording-warning.md) — With several notices, Enter
  can hide a new warning about an unsaved recording while that warning is offscreen.

- [`trailing-sandbox-activity-discarded.md`](trailing-sandbox-activity-discarded.md) — A sandbox can suspend shortly
  after work ends instead of getting the full idle interval.

- [`trailing-replace-dispute-reuse.md`](trailing-replace-dispute-reuse.md) — A user can still confirm an old Replace
  question after Farhelm reports conflicting settings and checks them again.

- [`trailing-restart-refresh-rollback.md`](trailing-restart-refresh-rollback.md) — While a terminal session restarts,
  the permission mark can revert to the older launch even after Farhelm has received the newer settings.

- [`trailing-disputed-yolo-observation.md`](trailing-disputed-yolo-observation.md) — When launch records conflict, the
  card says checks may be off even if Farhelm separately saw the agent running without checks.

- [`trailing-bulk-resume-stale-status.md`](trailing-bulk-resume-stale-status.md) — While confirming suspension of
  another host, a marked sandbox can finish resuming yet still tell the user it is resuming and to check Hosts.

- [`trailing-switcher-reselection-filters.md`](trailing-switcher-reselection-filters.md) — Picking the current session
  to find it again in a long list does not reveal it, even when the pick resets the filters.

- [`trailing-switcher-row-clipped.md`](trailing-switcher-row-clipped.md) — A session near the bottom can stay partly
  hidden after switching to it if a row above grows just as the switcher closes.

- [`trailing-marked-restart-busy.md`](trailing-marked-restart-busy.md) — On an ended session with Delete pending,
  Restart/Replace can still appear ready. Pressing it can clear the selection without starting anything.

- [`trailing-marked-click-summary.md`](trailing-marked-click-summary.md) — Following the summary alone would let a
  harmless repaint swallow a user's click.

- [`trailing-launcher-list-summary.md`](trailing-launcher-list-summary.md) — An implementation following the summaries
  could ignore Enter after Escape or move the caret and still appear compliant.

- [`trailing-launcher-search-summary.md`](trailing-launcher-search-summary.md) — A search implementation following the
  summary could miss a saved setup when the query combines a permission and a folder.

- [`trailing-template-model-agent-switch.md`](trailing-template-model-agent-switch.md) — Switching agents by shortcut
  can leave a custom model impossible to copy or edit in place until the user reopens the field. In reverse, typing can
  append to a catalog ID instead of replacing it.

- [`trailing-permission-clipping-glyphs.md`](trailing-permission-clipping-glyphs.md) — The test can pass even when real
  fonts clip the permission warning.

- [`trailing-host-wrapping-font-test.md`](trailing-host-wrapping-font-test.md) — The tests can miss a clipped host state
  in the fonts users actually see.

- [`trailing-host-warning-overlap-test.md`](trailing-host-warning-overlap-test.md) — A folder suggestion could hide the
  advice for correcting a path and the test would still pass.

- [`trailing-recent-custom-agent-search.md`](trailing-recent-custom-agent-search.md) — Narrowing a recent search can
  make the identifying words disappear from the results even when there is room to show them.

- [`trailing-custom-command-disabled-test.md`](trailing-custom-command-disabled-test.md) — A regression that lets an
  unavailable choice overwrite the user's earlier answer could pass this test.

- [`trailing-withdrawn-template-highlight-test.md`](trailing-withdrawn-template-highlight-test.md) — The test can blame
  a missing warning on how Farhelm handles a removed template when the keyboard never picked it explicitly.

- [`trailing-template-empty-recipes.md`](trailing-template-empty-recipes.md) — With a saved recipe and no listed
  recipes, the menu opens on the saved name as a usable choice. The reason the list is empty is a separate unavailable
  row.

- [`trailing-effort-retry-highlight.md`](trailing-effort-retry-highlight.md) — If the model catalog arrives while
  someone is choosing effort, the same keyboard highlight can silently switch to another effort. Enter then edits the
  template with that different choice.

- [`trailing-template-naming-premise-test.md`](trailing-template-naming-premise-test.md) — The tests could miss a
  regression that replaces a new session’s title with its internal identifier before the session appears in the list.

- [`trailing-launcher-chord-availability.md`](trailing-launcher-chord-availability.md) — If a template gets a number
  shortcut while a sequence is open in New, the launcher can show the new shortcut and tell the user that same chord has
  no assignment.

- [`trailing-template-number-shortcut.md`](trailing-template-number-shortcut.md) — A shortcut can point to a missing
  template. Templates now says nothing is assigned, but the key menu names the assignment that choosing the key will
  move.

- [`trailing-template-enter-while-busy.md`](trailing-template-enter-while-busy.md) — With an unrelated preference change
  still pending, Save can be disabled while Enter in a field submits the very same draft.

- [`trailing-template-save-summary.md`](trailing-template-save-summary.md) — Following the short rule alone would allow
  saving a half-written template on blur or swallowing Enter in a multiline prompt. The full rule forbids both.

- [`trailing-template-save-held-press.md`](trailing-template-save-held-press.md) — While a click on Save is held down,
  typing still edits the field. Releasing the mouse can overwrite a stored template with the later draft or save a
  different title than the one the user pressed Save on.

- [`trailing-launcher-model-validation-summary.md`](trailing-launcher-model-validation-summary.md) — The summary lets a
  future launcher change defer invalid model feedback until Launch or show it away from the model field.

- [`trailing-cached-repositories-scroll.md`](trailing-cached-repositories-scroll.md) — On the first visit, Settings can
  scroll to Cached repositories and then leave the user looking at the controls above it when a long saved command
  loads.

- [`trailing-settings-search-hosts.md`](trailing-settings-search-hosts.md) — Searching for “navigation rail” or “take
  over” does not find the new directions on the Hosts settings page.

- [`trailing-ntfy-encoded-url-limit.md`](trailing-ntfy-encoded-url-limit.md) — Settings can reject a server address and
  tell users to remove parts it does not contain, leaving them guessing what to shorten.

- [`trailing-settings-search-ntfy-install.md`](trailing-settings-search-ntfy-install.md) — Searching for “install ntfy”
  misses the new help about installing the phone app.

- [`trailing-endpoint-port-digit-limit.md`](trailing-endpoint-port-digit-limit.md) — A user can enter a port within the
  requested range and still get an instruction to use that same range.

- [`trailing-typeahead-multibyte-miss.md`](trailing-typeahead-multibyte-miss.md) — After a typo, typing more can
  unexpectedly move the highlight to an option that does not start with the typed text.

- [`trailing-microphone-menu-keyboard-search.md`](trailing-microphone-menu-keyboard-search.md) — Typing a device name
  finds it in Voice settings but does nothing in the session bar or recording picker.

- [`trailing-retained-choice-prefix.md`](trailing-retained-choice-prefix.md) — When a saved option disappears, typing
  can jump to the unavailable placeholder instead of the first usable matching choice. Home can land there too.

- [`trailing-host-typeahead-summary.md`](trailing-host-typeahead-summary.md) — A reader following the summary could skip
  disconnected hosts when searching by name, making them harder to select.

- [`trailing-host-cycle-unreachable-test.md`](trailing-host-cycle-unreachable-test.md) — The test could keep passing
  after the shared host fixture stops exercising the promise that typing can find an unreachable host.

- [`trailing-hidden-host-launch-test.md`](trailing-hidden-host-launch-test.md) — The test promises that Enter on an
  offscreen match won't press Launch, but a mistaken press could go unnoticed.

- [`trailing-update-reinstall-advice.md`](trailing-update-reinstall-advice.md) — After a manual repair, Settings can
  tell users both to reinstall before restarting and to restart now.

- [`trailing-update-readiness-child.md`](trailing-update-readiness-child.md) — A test regression can leave an extra
  process and keep test output open for up to a minute.

- [`trailing-pinned-downgrade-advice.md`](trailing-pinned-downgrade-advice.md) — Users repeating an install while a
  newer app is still open are told to reopen only if the app shows an older version.

- [`trailing-installer-connection-retry.md`](trailing-installer-connection-retry.md) — When a release lookup stalls, the
  installer can stall again just to explain the failure. If the connection recovers it discards the original cause.

- [`trailing-installer-legacy-ownership.md`](trailing-installer-legacy-ownership.md) — The installer spec tells
  maintainers that quitting Farhelm allows an old installation to be migrated. It actually requires removal first.

- [`trailing-add-host-identity-advice.md`](trailing-add-host-identity-advice.md) — Adding a clone can direct the user to
  work on the original computer or redirect its existing host entry to the clone.

- [`trailing-update-frozen-adopt-advice.md`](trailing-update-frozen-adopt-advice.md) — Update can recommend adopting an
  ID that Farhelm already knows belongs to another entry. Following the advice gets a refusal.

- [`trailing-frozen-update-probe-test.md`](trailing-frozen-update-probe-test.md) — A regression contacting a host before
  rejecting Update could pass the test that promises to catch it.

- [`trailing-identity-timeout-evidence.md`](trailing-identity-timeout-evidence.md) — A timeout leaves maintainers unable
  to distinguish a lost fixture premise from stalled provisioning.

- [`trailing-duplicate-local-removal-advice.md`](trailing-duplicate-local-removal-advice.md) — A container sharing an ID
  with a remote entry can appear to require removing the built-in local host, which has no Remove command.

- [`trailing-containers-adopt-advice.md`](trailing-containers-adopt-advice.md) — After a reinstalled host is added
  again, the container check can direct users to an action that Farhelm will refuse.

- [`trailing-session-refusal-host-names.md`](trailing-session-refusal-host-names.md) — A remote alias matching the
  expanded local label makes a conflict look like a host conflicts with itself. The agent can also see the name of a
  different registered host in place of the local one.

- [`trailing-environment-delete-duplicate.md`](trailing-environment-delete-duplicate.md) — If the environment becomes a
  duplicate while a session deletion is pending, the user gets no conflicting ID or direction to Hosts and may instead
  see the separate whole-environment deletion question.

- [`trailing-container-probe-id-test.md`](trailing-container-probe-id-test.md) — The test can pass even if the check
  loses the ID the user needs to compare in Hosts when no holder is confirmed.

- [`trailing-uninstall-duplicate-timeout-test.md`](trailing-uninstall-duplicate-timeout-test.md) — A timeout in the new
  confirmation test gives maintainers no way to tell whether the host still reported a conflict or removal had already
  started.

- [`trailing-tab-close-banner-contract.md`](trailing-tab-close-banner-contract.md) — A future change to the banner shown
  after a tab disappears can lose the exact ID without the reviewer being directed to that requirement.

- [`trailing-duplicate-id-refusal-summary.md`](trailing-duplicate-id-refusal-summary.md) — A reviewer following the
  short rule could accept a refusal that shows the ID and sends the user to Hosts without saying what it matched.

- [`trailing-clear-cache-target-test.md`](trailing-clear-cache-target-test.md) — The test cannot tell whether the error
  itself identifies the host whose cache the user tried to clear. The current row supplies the same name independently.

- [`trailing-local-host-filter-collision.md`](trailing-local-host-filter-collision.md) — A third host can make the
  current computer and a remote host read identically, even if their labels were distinct before.

- [`trailing-upload-progress-timeout-test.md`](trailing-upload-progress-timeout-test.md) — A failed progress test does
  not tell the maintainer whether the upload is still running or setup stopped before the expected notification.

- [`trailing-host-hover-card-summary.md`](trailing-host-hover-card-summary.md) — Following just the card rule's summary
  can leave users without the progress message while the card correctly lists every step and status.

- [`trailing-mac-recovery-stop-wait.md`](trailing-mac-recovery-stop-wait.md) — The Mac command can return while the old
  supervisor is still shutting down. Users following the next steps immediately can start removing files and setting up
  again before the service is gone.

- [`trailing-upload-final-size.md`](trailing-upload-final-size.md) — Hosts and the hover card may show a partial amount
  or no amount while the entire file is already on the host and Farhelm is checking it.

- [`trailing-try-now-recovered-connection.md`](trailing-try-now-recovered-connection.md) — Pressing Try now just as a
  host comes back can disconnect it again and interrupt its other sessions’ connections.

- [`trailing-try-now-repeat-failure.md`](trailing-try-now-repeat-failure.md) — Clicking Try now again can leave exactly
  the previous failure on screen without indicating whether the host was checked again.

- [`trailing-loss-retention-timeout-test.md`](trailing-loss-retention-timeout-test.md) — If the reconnect test stalls,
  the failure gives no way to distinguish a missing list from a fixture that lost the expected connection.

- [`trailing-retry-connecting-schedule.md`](trailing-retry-connecting-schedule.md) — Pressing Retry near the end of the
  quick attempts buys another full minute of quick attempts. The updated rules leave this out of their exhaustive list.

- [`trailing-connected-retry-peer-test.md`](trailing-connected-retry-peer-test.md) — The revised test can miss an old
  connection staying open if a replacement attempt closes before another succeeds.

- [`trailing-mac-desktop-open-detection.md`](trailing-mac-desktop-open-detection.md) — If the supervisor goes down while
  Farhelm is open on a Mac, adding that host tells the user the app isn't running. Opening an already open app doesn't
  give the advised recovery.

- [`trailing-uninstall-unmatched-service.md`](trailing-uninstall-unmatched-service.md) — When the loaded service comes
  from an unexpected location, Farhelm advises removing it directly. It may be a different service with sessions Farhelm
  never checked.

- [`trailing-uninstall-setup-advice.md`](trailing-uninstall-setup-advice.md) — Users trying to uninstall from an
  unsupported host can still be told to run the supervisor manually, without the alternative of removing the host from
  their list.

- [`trailing-sign-in-timeout-evidence.md`](trailing-sign-in-timeout-evidence.md) — When the expected startup error never
  appears, the test cannot tell maintainers whether the shell ran its startup file or launched the requested program.

- [`trailing-uninstall-adopt-advice.md`](trailing-uninstall-adopt-advice.md) — If the host changes identity while
  Uninstall waits for sign-in and another entry then connects to that installation, following the new Adopt advice
  fails.

- [`trailing-checkout-delete-cause.md`](trailing-checkout-delete-cause.md) — When the parent folder is replaced and the
  checkout disappears from view, Delete suggests a disconnected disk without explaining that Farhelm detected a
  different parent. A failed final check also loses the specific reason.

- [`trailing-checkout-discard-move-notice.md`](trailing-checkout-discard-move-notice.md) — When deleting a session but
  keeping its sandbox or container, Farhelm can tell the user that it could not move the checkout aside even though it
  already did.

- [`trailing-wrapper-exit-startup-check.md`](trailing-wrapper-exit-startup-check.md) — A Codex startup check can wait
  the full 30 seconds or exceed its output limit yet report only an exit code and installation advice. The user loses
  the explanation for the wait or refusal.

- [`trailing-copy-status-filename-summary.md`](trailing-copy-status-filename-summary.md) — An implementation following
  the summary could put the filename on a clipped line, defeating the change for long errors.

- [`trailing-browser-open-tunnel-error.md`](trailing-browser-open-tunnel-error.md) — A failed browser launch can leave a
  working tunnel while the notice says the port failed to open.

- [`trailing-copy-visible-label-test.md`](trailing-copy-visible-label-test.md) — The new tests could pass even if a long
  failure hid the file name from sighted users.

- [`trailing-upload-interruption-surface-test.md`](trailing-upload-interruption-surface-test.md) — A shell upload
  interrupted and reported in chat could be described as a missing draft attachment without failing the tests.

- [`trailing-recipe-delete-hidden-blockers.md`](trailing-recipe-delete-hidden-blockers.md) — When two images on one
  machine have different cleanup problems, Delete can omit the containers the user needs to remove before retrying.

- [`trailing-recipe-cleanup-output.md`](trailing-recipe-cleanup-output.md) — When deleting a recipe fails on two
  container hosts, the second host's explanation can appear under the first host's name with no indication that a second
  machine failed.

- [`trailing-container-list-capture-limit.md`](trailing-container-list-capture-limit.md) — For an image shared by many
  containers, Delete can report only an output-limit error and give no names to help clear the blockage.

- [`trailing-recipe-failure-time.md`](trailing-recipe-failure-time.md) — Settings can say preparation failed just now
  when the step failed two minutes ago. Snapshot builds can show the wrong local minute in Settings and New sandbox.

- [`trailing-container-focus-distance-test.md`](trailing-container-focus-distance-test.md) — A layout change could let
  the keyboard focus test pass even if Settings loses its explicit safeguard against landing on another Delete button.

- [`trailing-preparation-timestamp-summary.md`](trailing-preparation-timestamp-summary.md) — Someone following the
  summary alone could leave users without a date for a failed preparation when their clock cannot measure its age.

- [`trailing-settings-search-refresh-containers.md`](trailing-settings-search-refresh-containers.md) — Users searching
  for the new Refresh button by its label or its help cannot find the container leftovers group that contains it.

- [`trailing-rerun-install-warning.md`](trailing-rerun-install-warning.md) — After Linux setup warns about lingering and
  then fails to connect, trying again can show a completed run with the connection step skipped and no explanation of
  how it succeeded.

- [`trailing-container-deadline-wait-test.md`](trailing-container-deadline-wait-test.md) — A regression in the retry
  ladder can strand the test instead of reporting which host failed to progress.

- [`trailing-sandbox-timeout-fixture.md`](trailing-sandbox-timeout-fixture.md) — The sandbox test can pass even if a
  timed-out launch directs the user to a host menu that no longer exists.

- [`trailing-setup-preflight-summary.md`](trailing-setup-preflight-summary.md) — Someone implementing the summary alone
  can show that an installation step failed when setup stopped before it began.

- [`trailing-preflight-copy-escaping-test.md`](trailing-preflight-copy-escaping-test.md) — The test claims to check
  escaped controls but would pass if Copy put the original unescaped preflight message on the clipboard.

- [`trailing-attach-timeout-evidence.md`](trailing-attach-timeout-evidence.md) — A stalled setup gives the maintainer
  the same generic failure whether setup stopped before the connection check or stalled publishing the result.

- [`trailing-snapshot-outage-after-create.md`](trailing-snapshot-outage-after-create.md) — When Tensorlake stops
  answering, Farhelm can say a sandbox never started even if it is running. This misdirects users diagnosing a stalled
  setup or snapshot job.

- [`trailing-failed-builder-busy-note.md`](trailing-failed-builder-busy-note.md) — After Tensorlake has already reported
  that a snapshot sandbox terminated, Farhelm can spend another two minutes telling users it is waiting for the sandbox
  to start because Tensorlake may be busy.

- [`trailing-launch-capacity-summary.md`](trailing-launch-capacity-summary.md) — Someone implementing launch progress
  from the product summary could show users a raw provider code instead of explaining the delay.

- [`trailing-snapshot-wait-note-test.md`](trailing-snapshot-wait-note-test.md) — The checks can miss a message that
  comes too late to explain a long wait, and would reject a correct follow-up message about cleanup.

- [`trailing-cli-dash-stdin.md`](trailing-cli-dash-stdin.md) — A mistaken directory argument can make the CLI wait for
  input, consume piped text as a prompt, or proceed with empty text at EOF instead of reporting the file error.

- [`trailing-queued-link-timeout-summary.md`](trailing-queued-link-timeout-summary.md) — Protocol readers get
  conflicting guidance about which failure to expect when an alert or link request goes unanswered. No runtime behavior
  changed.

- [`trailing-landing-closed-branch-write.md`](trailing-landing-closed-branch-write.md) — Closing a PR during a landing
  can still leave the rejected branch rewritten on the server.

- [`trailing-landing-consumed-warning.md`](trailing-landing-consumed-warning.md) — In a round with several plans, the
  monitor can land a later plan's amended work before anyone checks it.

- [`trailing-draft-blocked-heading.md`](trailing-draft-blocked-heading.md) — A valid plan that explains Markdown syntax
  can still make unrelated checks fail while its question mentions a draft rule.

- [`trailing-landing-push-order-test.md`](trailing-landing-push-order-test.md) — The monitor could change PRs before
  saving its record or push again after completion without breaking the tests meant to prevent that.

- [`trailing-malformed-queue-claim.md`](trailing-malformed-queue-claim.md) — A monitor can abandon its work as released
  when the first plan's line has only been indented by mistake.

- [`trailing-landing-final-pr-check.md`](trailing-landing-final-pr-check.md) — Closing a PR or replacing its work in the
  last moments of landing may leave the previous version on main.

- [`trailing-landing-head-change-test.md`](trailing-landing-head-change-test.md) — The test can pass even if an amended
  PR lands at its old version while earlier PRs merge.

- [`trailing-landing-pr-metadata-race.md`](trailing-landing-pr-metadata-race.md) — A corrected release title or
  explanation can be replaced in the permanent history by an older version.

- [`trailing-draft-question-whitespace.md`](trailing-draft-question-whitespace.md) — A report that mentions a queued
  question’s draft rule can fail checks even though the question itself passes.

- [`trailing-landing-missing-monitor-log.md`](trailing-landing-missing-monitor-log.md) — After restoring a missing log
  and retrying, the monitor can land an amendment without having reported it for review.

- [`trailing-effort-leave-option-test.md`](trailing-effort-leave-option-test.md) — A future change could let a review
  page instruct the reviewer to choose an option that the page never offers, without failing the new checks.

- [`trailing-landing-fast-forward-fake.md`](trailing-landing-fast-forward-fake.md) — The race tests can stay green if
  the monitor stops protecting intervening commits on main.

- [`trailing-landing-heads-readiness-test.md`](trailing-landing-heads-readiness-test.md) — The test cannot tell whether
  a stack starts landing while a later PR still shows its old revision.

- [`trailing-claim-lookup-advice.md`](trailing-claim-lookup-advice.md) — When the monitor cannot tell whether the
  maintainer released its claim, it stops but reports that it still owns the plan.

- [`trailing-trim-note-test.md`](trailing-trim-note-test.md) — The old request to carry obsolete instructions forward
  could return without breaking the updated test.

- [`trailing-unsubmitted-plan-prerequisite.md`](trailing-unsubmitted-plan-prerequisite.md) — A plan can lose a
  prerequisite before review and testing if a local bookmark makes that prerequisite look like another plan’s PR.

- [`trailing-hook-result-fixture.md`](trailing-hook-result-fixture.md) — The adapter’s blocked-result test emits frames
  the supervisor rejects before reaching hook handling.

- [`trailing-hook-block-summaries.md`](trailing-hook-block-summaries.md) — Module summaries omit the new blocked-turn
  exception and the conditions for classifying it.

- [`trailing-home-sdk-fixture.md`](trailing-home-sdk-fixture.md) — Home-folder tests cannot distinguish rejecting a
  local SDK from failing to find it.

- [`trailing-adopted-claude-version-test.md`](trailing-adopted-claude-version-test.md) — The adoption test accepts an
  outgoing summary command for the wrong adapter version.

- [`trailing-hook-reason-last-word.md`](trailing-hook-reason-last-word.md) — A complete last word can disappear from a
  blocked prompt’s reason at the 300-character boundary.

- [`trailing-steer-receipt-summaries.md`](trailing-steer-receipt-summaries.md) — Steering and recovery summaries omit
  when to show a message and hold a completed turn.

- [`trailing-steer-before-reply.md`](trailing-steer-before-reply.md) — An early Codex item releases a second steer
  before the first RPC answers.

- [`trailing-recovered-answer-order.md`](trailing-recovered-answer-order.md) — A live steer receipt can close a turn
  before its recovered answer appears.

- [`trailing-steer-loss-warning-test.md`](trailing-steer-loss-warning-test.md) — An unrelated or aggregate warning can
  satisfy the two-steer loss test.

- [`trailing-replace-ended-consent.md`](trailing-replace-ended-consent.md) — R-QT4W7 overstates consent when an agent
  replaces an ended session with --stop-if-running.

- [`trailing-replace-repeated-id.md`](trailing-replace-repeated-id.md) — An unkeyed Replace that gets the original ID
  back advises retry and skips the uncertainty notice.

- [`trailing-obscured-delivery-warning.md`](trailing-obscured-delivery-warning.md) — Settings counts a delivery warning
  obscured by an approval card as seen.

- [`trailing-restart-unavailable-choice.md`](trailing-restart-unavailable-choice.md) — New listing contract and manual
  promise Restart keeps choices even when the agent no longer offers them.

- [`trailing-dictation-pickup-id.md`](trailing-dictation-pickup-id.md) — The dictation test echoes a different prompt
  instead of the accepted steer it claims was picked up.

- [`trailing-replace-preflight-routing.md`](trailing-replace-preflight-routing.md) — Sweep owns the agent-specific
  preflight but misses the Replace approval rule in spec routing.

- [`trailing-replace-symlinked-temp.md`](trailing-replace-symlinked-temp.md) — Two Replace success tests send unresolved
  /tmp paths on macOS and hit the folder refusal.

- [`trailing-replace-list-proof.md`](trailing-replace-list-proof.md) — Lost-reply advice can mistake an unrelated or
  failed session for completed replacement.

- [`trailing-replace-prompt-copy.md`](trailing-replace-prompt-copy.md) — Product rules disagree on whether a first
  message alone rebuilds the replacement launch.

- [`trailing-replace-title-summary.md`](trailing-replace-title-summary.md) — Lifecycle summary promises the old title
  even when an agent sets a new one.

- [`trailing-replace-cli-id.md`](trailing-replace-cli-id.md) — CLI accepts a replacement success with an unusable
  session ID despite the independent ingress rule.

- [`trailing-replace-folder-alias.md`](trailing-replace-folder-alias.md) — Replace manual promises the same folder even
  when an older session’s alias has moved.

- [`trailing-interrupted-replace-grant.md`](trailing-interrupted-replace-grant.md) — Interrupted-session rule still
  promises individual confirmation when a standing grant can waive it.

- [`trailing-restart-detach-order-test.md`](trailing-restart-detach-order-test.md) — The failed-sweep test would pass if
  Restart detached the viewer only after trying to kill the agent.

- [`trailing-compact-estimate-proof.md`](trailing-compact-estimate-proof.md) — Claude integration proof checks for a
  positive estimate but cannot establish its freshness or effective window.

- [`trailing-wait-placement-reply.md`](trailing-wait-placement-reply.md) — The placement test accepts an absent reply
  below the wait line.

- [`trailing-wait-survivor-id.md`](trailing-wait-survivor-id.md) — The wait removal test reassigns the accepted prompt’s
  ID to the survivor.

- [`trailing-waiting-scroll-position.md`](trailing-waiting-scroll-position.md) — Wait labels above the viewport move the
  reader inside a long queue.

- [`trailing-held-steer-label.md`](trailing-held-steer-label.md) — The GUI rule prescribes a turn-end label for queued
  steers that must join the open turn.

- [`trailing-unusable-supervisor-home.md`](trailing-unusable-supervisor-home.md) — A non-directory supervisor home still
  qualifies its parents for home-folder tool selection.

- [`trailing-clear-proof-user-history.md`](trailing-clear-proof-user-history.md) — The Clear proof overlooks the literal
  fourth user prompt in post-Clear model history.
