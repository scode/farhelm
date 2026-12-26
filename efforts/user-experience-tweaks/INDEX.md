# User experience tweaks

[Effort brief](../user-experience-tweaks.md)

- [Agent commands](#agent-commands) (20)
- [Agent setup and restart](#agent-setup-and-restart) (16)
- [Checkouts and trash](#checkouts-and-trash) (14)
- [Containers and sandboxes](#containers-and-sandboxes) (36)
- [Conversations and agent activity](#conversations-and-agent-activity) (43)
- [Credentials and sign-in](#credentials-and-sign-in) (14)
- [Dictation](#dictation) (8)
- [Files and attachments](#files-and-attachments) (12)
- [Host setup and connections](#host-setup-and-connections) (55)
- [Installation and updates](#installation-and-updates) (25)
- [Keyboard and accessibility](#keyboard-and-accessibility) (27)
- [Launch templates](#launch-templates) (22)
- [Launcher](#launcher) (51)
- [Notifications and feedback](#notifications-and-feedback) (14)
- [Prompts and forms](#prompts-and-forms) (30)
- [Requests and approvals](#requests-and-approvals) (7)
- [Sessions and window controls](#sessions-and-window-controls) (75)
- [Settings and configuration transfer](#settings-and-configuration-transfer) (17)
- [Terminal and shell tabs](#terminal-and-shell-tabs) (25)
- [Tunnels](#tunnels) (7)

## Agent commands

- [`agent-help-prints-developer-notes.md`](agent-help-prints-developer-notes.md) — `farhelm agent --help` and
  `farhelm agent create --help` print source-code notes (a Rust attribute, "a plain `String`, not a `PathBuf`"), and the
  one fact a user needs about `--cwd` is buried in them.

- [`agent-command-outside-session-unexplained.md`](agent-command-outside-session-unexplained.md) — Typing
  `farhelm agent sessions` or `farhelm spawn` in an ordinary terminal answers "FARHELM_SUPERVISOR_SOCK is required; …
  will not guess which supervisor to dial" and never says the command works only inside a session.

- [`agent-command-supervisor-down-no-remedy.md`](agent-command-supervisor-down-no-remedy.md) — When Farhelm's service on
  a host is not running, every in-session `farhelm` command prints only a socket path and "Connection refused", without
  saying that sessions are fine or that opening the app brings it back.

- [`recipe-create-silent-while-building.md`](recipe-create-silent-while-building.md) — After the user allows
  `farhelm agent create --recipe`, nothing is printed while the sandbox or container is built, and the only line on
  screen says Farhelm waits up to 9 minutes, so a normal build looks stuck.

- [`agent-create-relative-folder-refused-late.md`](agent-create-relative-folder-refused-late.md) —
  `farhelm agent create --cwd ./api` asks the user for approval and then fails with "a relative path would resolve
  against the supervisor process, not the client", without saying to give the full path.

- [`crlf-prompt-file-refused-misleadingly.md`](crlf-prompt-file-refused-misleadingly.md) — A prompt file saved with
  Windows line endings is refused because it contains "control characters other than newline and tab", which does not
  tell the user that the line endings are the problem.

- [`intent-key-wording-in-create-refusals.md`](intent-key-wording-in-create-refusals.md) — Refusals of a repeated
  create, clone or spawn speak of an "intent key" and "a client bug rather than a merge", words no command, help or
  manual uses for `--idempotency-key`.

- [`agent-restart-refusal-omits-stop-option.md`](agent-restart-refusal-omits-stop-option.md) — `farhelm agent restart`
  on a working session is refused, after the user approved it, with "confirm stopping it and send the restart again with
  that consent", without naming `--stop-if-running`.

- [`agent-host-states-use-internal-words.md`](agent-host-states-use-internal-words.md) — `farhelm agent hosts` prints
  "version-skew" or "unreachable-reprobing" where the app says "Needs update", "Too new" or "Unreachable, retrying", so
  an agent cannot say what to do and the user cannot match its answer.

- [`agent-session-list-has-no-times.md`](agent-session-list-has-no-times.md) — Agents asked to clean up sessions unused
  for a week cannot do it: `farhelm agent sessions`, even with `--json`, gives no creation or last-activity time,
  although the app shows an age on every row.

- [`agent-manual-never-spells-spawn-command.md`](agent-manual-never-spells-spawn-command.md) — The agent manual lists
  only `farhelm agent …` commands and then talks about "spawn", never writing `farhelm spawn`, so an agent types
  `farhelm agent spawn` and gets a usage error.

- [`second-supervisor-refusal-cites-spec-file.md`](second-supervisor-refusal-cites-spec-file.md) — Running
  `farhelm supervisor run` where Farhelm's service already runs warns about "starting read-only" and fails by citing a
  specification file that users do not have, instead of saying that nothing needs doing.

- [`command-refusals-use-launcher-words.md`](command-refusals-use-launcher-words.md) — `--agent claude --yolo` is
  refused with "the launcher is on the agent launch kind", and `--command … --agent bash` with "Choose one on the Agent
  tab", without naming the option that would work.

- [`template-host-refusal-omits-host-option.md`](template-host-refusal-omits-host-option.md) — After a host is set up
  afresh, an agent using a template pinned to it gets "its host names an install no host here has", without learning
  that `--host` makes the template work or how to re-pin it.

- [`deleted-session-refusal-says-host-entry.md`](deleted-session-refusal-says-host-entry.md) — Acting on a session that
  was deleted, or whose host was removed, answers only "no such session on this host entry", which names an unknown term
  and says neither what happened nor where to find current sessions.

- [`agent-checkout-refusal-mentions-preview.md`](agent-checkout-refusal-mentions-preview.md) — When a checkout's folder
  is taken while the approval card waits, the agent is told after Allow to "obtain a new preview", which no command
  does; running the same command again would work.

- [`agent-template-name-taken-refusal-unclear.md`](agent-template-name-taken-refusal-unclear.md) — An agent saving an
  ordinary template under a name that a sandbox or container template already uses is told to "Manage recipe templates
  in Farhelm's GUI", never that the name is taken.

- [`environment-scope-refusal-hides-real-reason.md`](environment-scope-refusal-hides-real-reason.md) — In a sandbox or
  container, cloning a neighbouring session or using a template that sets a host is refused with "can only act within
  their own sandbox or container", which hides the reason and what would work.

- [`create-size-refusal-omits-first-message.md`](create-size-refusal-omits-first-message.md) — When a long first message
  puts a create just over the size limit, the refusal names the folder, command, resume command and title, and not the
  message, the only large part.

- [`listing-timeout-warns-against-harmless-retry.md`](listing-timeout-warns-against-harmless-retry.md) — A read-only
  agent command that times out, for example because the laptop running Farhelm is asleep, warns that "a retry may or may
  not repeat the request" and gives no next step.

## Agent setup and restart

- [`missing-agent-shows-raw-exec-error.md`](missing-agent-shows-raw-exec-error.md) — Starting an agent that is not
  installed on the host shows `exec_failed argv0=claude errno=2: No such file or directory (os error 2)`
  (`supervisor/src/launch.rs:1685`), which never says the agent is missing and reads like a problem with the project
  folder.

- [`missing-codex-blamed-on-config-folder.md`](missing-codex-blamed-on-config-folder.md) — Starting Codex on a host
  without it says Farhelm could not ask Codex where its configuration folder is and to check
  `app-server --listen stdio://` pass-through (`supervisor/src/launch.rs:2035`), never that Codex was not found.

- [`trailing-hook-band-copy-misstates-opt-in-and-suppression.md`](trailing-hook-band-copy-misstates-opt-in-and-suppression.md)
  — The conversation-tracking hint and its switch don't say that setup helps only sessions started afterwards, and the
  hint's × says it hides the hint "for this session", though it returns once Farhelm is reopened (what is left of a
  finding fixed otherwise).

- [`old-grok-restart-lacks-next-step.md`](old-grok-restart-lacks-next-step.md) — `farhelm agent restart` of an old Grok
  session explains only that Restart is unavailable, while the app and the same refusal for Cursor both say what to do
  instead.

- [`restart-setup-question-hides-benefit.md`](restart-setup-question-hides-benefit.md) — The Restart setup question for
  Grok and Antigravity explains the lasting configuration change but never what declining costs, and Settings calls the
  same thing by other names.

- [`launch-dead-during-setup-check.md`](launch-dead-during-setup-check.md) — After picking Grok or Antigravity, a
  pressed Launch can wait for up to about twenty seconds with nothing shown when another host is slow.

- [`replace-with-setup-answers-say-launch.md`](replace-with-setup-answers-say-launch.md) — In Replace with, the Restart
  setup question offers Set up and launch and Launch without, although both start the new session and delete the old
  one.

- [`uncaptured-restart-hides-restart-with.md`](uncaptured-restart-hides-restart-with.md) — When Farhelm did not capture
  a terminal agent's conversation, every message offers only Replace, although Restart with can reopen the conversation
  by its ID.

- [`reporter-setup-failure-gives-no-cause.md`](reporter-setup-failure-gives-no-cause.md) — When Farhelm cannot set up
  tracking for a Pi or OMP session, the notification says Restart won't work but gives neither the cause, which Farhelm
  knows, nor a fix.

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

- [`grok-restart-reason-too-technical.md`](grok-restart-reason-too-technical.md) — Hovering over the greyed Restart of a
  new Grok Build session shows several sentences about verified records and IDs instead of saying to wait for the first
  reply.

- [`grok-launch-refusal-hides-missing-program.md`](grok-launch-refusal-hides-missing-program.md) — Launching Grok where
  it is not installed, or where its first start takes over 5 seconds, says to check `grok --version` and upgrade from
  1.x (`supervisor/src/launch.rs:2222`), never that it was not found or ran out of time.

- [`shell-aliases-ignored-without-saying.md`](shell-aliases-ignored-without-saying.md) — An agent started through a
  shell alias, or a post-clone command using a function such as `nvm` (`supervisor/src/launch.rs:3138`), works in the
  user's terminal but is not found by Farhelm, and no message, setting or docs page mentions aliases or functions.

## Checkouts and trash

- [`trash-recheck-disables-buttons-and-moves-focus.md`](trash-recheck-disables-buttons-and-moves-focus.md) — After a
  trashed checkout's removal, focus goes to the closest control and not the next entry's button, and a host's total
  still turns to "Measuring…" at every recheck, which measures sizes it doesn't need (`trash/dialog.rs`, `host_section`;
  `trash.rs`, `read`).

- [`failed-checkout-error-hides-cause.md`](failed-checkout-error-hides-cause.md) — A clone that fails for a wrong name,
  missing access or no network shows 'repository cache <path>: cache fetch exited with status 128' (`launch.rs:3264`),
  naming neither the repository nor the cause, nor saying Git's reason is in the terminal.

- [`stuck-trash-names-no-real-location.md`](stuck-trash-names-no-real-location.md) — A failed trash removal says to
  check permissions (`trash_remover.rs:243`) but not of which file, and the folder was renamed to a hidden `.rm:` name
  that Trash and the bell do not show, so the user cannot fix it.

- [`global-post-clone-clear-says-this-host.md`](global-post-clone-clear-says-this-host.md) —
  `farhelm helm checkout-config` names its settings differently from the app and does not say that checkouts are refused
  while no folder is set.

- [`hidden-repository-cache-never-disclosed.md`](hidden-repository-cache-never-disclosed.md) — Beside the ready
  checkout, each host keeps a Git cache of every repository (`repo_cache.rs:24`) that the settings and docs do not
  count; turning ready checkouts off frees nothing by itself, and 30-day cleanup runs only when the supervisor starts.

- [`checkout-errors-use-unknown-names.md`](checkout-errors-use-unknown-names.md) — A refused Default checkout folder is
  called a 'checkout root' (`checkout_config.rs:1681`) and a failed ready-checkout switch 'the cached checkout setting'
  (`settings/checkouts.rs:98`), names that appear nowhere on the page.

- [`trash-retry-now-shows-no-progress.md`](trash-retry-now-shows-no-progress.md) — After Retry now in the notifications
  panel the button only greys, its help says it 'can't retry right now' (`rail_notices.rs:963`), and the old failure
  stays, so the user cannot tell that a retry is running.

- [`left-behind-folder-path-not-copyable.md`](left-behind-folder-path-not-copyable.md) — After a Delete that could not
  archive its checkout, the bell names the folder left on the host, but the path cannot be selected or copied
  (`rail_notices.rs:660`), so the user retypes it for SSH.

- [`trash-rows-hide-session-and-path.md`](trash-rows-hide-session-and-path.md) — Trash tells users to copy files out on
  the host, but a row shows only a timestamped folder name, never the session or full path (`trash/dialog.rs:918`), and
  nothing can be copied, so they guess and retype.

- [`trash-hides-unmeasured-checkout-sizes.md`](trash-hides-unmeasured-checkout-sizes.md) — A host measures all its trash
  in 2 seconds and 100,000 files together (`checkout_trash.rs:31`), so large checkouts have no size, the row does not
  say so, and a total can read '0 B measured'.

- [`trash-size-never-mentioned-outside-dialog.md`](trash-size-never-mentioned-outside-dialog.md) — Every deleted
  session's checkout stays in Trash for good, but the Trash button shows only a count (`trash/listing.rs:591`), so a
  user whose disk fills up gets no pointer to the gigabytes there.

- [`trash-refusal-omits-blocking-session.md`](trash-refusal-omits-blocking-session.md) — Trash answers 'a session uses
  this archive or a folder inside it' (`checkout_trash.rs:833`) without naming the session or saying that a stopped one
  counts, so the user has to search all their sessions.

- [`trash-delete-press-shows-nothing.md`](trash-delete-press-shows-nothing.md) — After a row's Delete in Trash the row
  looks unchanged for up to 20 seconds, while every Delete on every host goes dim without a reason
  (`trash/dialog.rs:1026`), so the user cannot tell whether the press counted.

- [`direct-agent-clone-shows-only-starting.md`](direct-agent-clone-shows-only-starting.md) — When Antigravity (Farhelm)
  starts in a new checkout, the pane likely shows a fixed 'Starting' for the whole download
  (`direct_agent/view.rs:541`), with no progress or time, so a slow clone looks hung.

## Containers and sandboxes

- [`mistyped-container-user-gives-no-reason.md`](mistyped-container-user-gives-no-reason.md) — If a container recipe
  names a login user that its image lacks, the build fails with 'container setup failed (exit status 2): no error
  output', which does not mention the user.

- [`leftover-container-delete-names-no-host.md`](leftover-container-delete-names-no-host.md) — Settings, Containers
  lists leftover containers by generated name only, so the user confirms a permanent Delete without knowing which host
  the container is on, what it was for, its age or its state.

- [`podman-warning-ids-cannot-be-copied.md`](podman-warning-ids-cannot-be-copied.md) — The warning that Podman may have
  left containers running tells the user to remove them by ID, but its 64-character IDs cannot be selected or copied
  from the notification list.

- [`recipe-delete-names-host-by-number.md`](recipe-delete-names-host-by-number.md) — When a recipe cannot be deleted,
  the error names a container host by an internal number and says to delete 'their containers' without saying which
  ones.

- [`unsuitable-base-image-fails-unclearly.md`](unsuitable-base-image-fails-unclearly.md) — A recipe on an ordinary
  container image, which usually has no systemd, fails with a raw Podman start error, and other missing requirements are
  described as 'the sandbox's'.

- [`container-build-failure-omits-step.md`](container-build-failure-omits-step.md) — While a container image builds, the
  app names each step, but a failure says only 'container setup failed', so a download error does not show whether
  Claude Code, Codex or a package caused it.

- [`private-or-short-image-names-unguided.md`](private-or-short-image-names-unguided.md) — The container image field
  does not say that the container host itself downloads the image, that a private image needs a Podman login there, or
  that a registry name is needed.

- [`old-agent-versions-hidden-in-images.md`](old-agent-versions-hidden-in-images.md) — A container recipe's line shows
  only when the image was last prepared, not when its agents were installed, so it can say 'Prepared' today while Claude
  Code and Codex in it are months old.

- [`container-host-check-omits-fix.md`](container-host-check-omits-fix.md) — Reasons such as 'Podman is not rootless'
  and 'Podman requires cgroup v2' state a fact and give no next step, and 'could not find Podman' appears even when
  Podman works in the user's own shell.

- [`container-host-sign-in-not-mentioned.md`](container-host-sign-in-not-mentioned.md) — When a container host is
  waiting for the user to sign in, Settings, Containers and the launcher show a connection error from the Podman check
  and do not mention the sign-in.

- [`recipe-save-hides-disk-full.md`](recipe-save-hides-disk-full.md) — If saving a recipe fails, for example because the
  disk is full, the user reads only 'could not save the Tensorlake recipe', even for a container recipe.

- [`leftover-delete-shows-no-progress.md`](leftover-delete-shows-no-progress.md) — After the user confirms Delete on a
  leftover container, the question closes and the row stays unchanged for up to 20 seconds with every button greyed out
  and no word that a deletion is running.

- [`leftover-refresh-gives-no-sign.md`](leftover-refresh-gives-no-sign.md) — Pressing Refresh in Settings, Containers
  leaves the old leftover list, 'None found' or an old error unchanged while it is read again, and the button stands
  beside a different heading.

- [`new-container-missing-without-reason.md`](new-container-missing-without-reason.md) — When no host passes its Podman
  check, or none has answered since Farhelm started, the Host menu leaves out New container and nothing says why, though
  the reason is known.

- [`container-host-advice-names-missing-refresh.md`](container-host-advice-names-missing-refresh.md) — Several reasons a
  container host cannot be used end in "press Refresh". In the launcher there is no such button, and nothing says that
  it is in Settings under Containers.

- [`failed-container-build-hides-recipe-route.md`](failed-container-build-hides-recipe-route.md) — A wrong package name
  in a container recipe fails the launch with build output, but the launcher only offers Launch again and never mentions
  that recipes are edited in Settings.

- [`container-host-reason-cut-off.md`](container-host-reason-cut-off.md) — In New container's host list, an unusable
  host's reason is clipped to one line and hovering shows only a general sentence about Podman, so the user cannot read
  why the host is unavailable.

- [`missing-recipe-shown-without-name.md`](missing-recipe-shown-without-name.md) — When a template uses a deleted
  recipe, the Recipe control says only "Unavailable recipe", so the user cannot tell which recipe to recreate or
  replace.

- [`environment-launch-timeout-hides-cause.md`](environment-launch-timeout-hides-cause.md) — When a new sandbox or
  container does not connect within 30 seconds, the launch says only "timed out" and the machine is deleted, along with
  the host entry that held the real connection error.

- [`queued-environment-launch-looks-stuck.md`](queued-environment-launch-looks-stuck.md) — When four other setups or
  updates are running, a new sandbox or container launch just counts seconds and names no step, so a queued launch looks
  stuck.

- [`sandbox-continue-disabled-without-reason.md`](sandbox-continue-disabled-without-reason.md) — In Add host's sandbox
  form Continue is greyed out with no reason, and a recipe the user just wrote that Tensorlake cannot run comes back
  unselected without a word.

- [`recipe-cannot-be-duplicated.md`](recipe-cannot-be-duplicated.md) — Recipe names are permanent and there is no
  Duplicate, so fixing a mistyped name or making a variant means retyping every package, tunnel, endpoint and credential
  choice (`settings/recipes/editor.rs:327`).

- [`recipe-delete-shows-no-progress.md`](recipe-delete-shows-no-progress.md) — After the user confirms Delete on a
  recipe, the editor only greys out for up to 20 seconds; the button still reads 'Delete' and no line says that a
  deletion is running (`settings/recipes/editor.rs:745`).

- [`tensorlake-setup-omits-tl-instructions.md`](tensorlake-setup-omits-tl-instructions.md) — Setting up Tensorlake
  requires a command from its separate `tl` tool, but neither Settings nor the docs link to it or say how to install it
  and sign in (`settings/tensorlake_ssh_key.rs:75`).

- [`old-preparation-failure-shows-no-time.md`](old-preparation-failure-shows-no-time.md) — A recipe's red 'Preparation
  failed' line gives no time and stays until the next new host or session, so an old failure looks like a current one
  (`settings/recipes/prepared.rs:104`).

- [`leftover-sandbox-delete-shows-no-progress.md`](leftover-sandbox-delete-shows-no-progress.md) — After the user
  confirms Delete on a leftover sandbox, the row still reads as before and buttons only turn unavailable, for up to 20
  seconds (`settings/tensorlake_sandboxes.rs:413`).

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

- [`setup-rerun-shows-internal-snapshot-note.md`](setup-rerun-shows-internal-snapshot-note.md) — Re-running a sandbox's
  setup after its sandbox was requested shows the step note 'recover the host's recorded prepared-snapshot create',
  which means nothing to a user (`provisioning/tensorlake_add.rs:1608`).

- [`snapshot-build-end-not-announced.md`](snapshot-build-end-not-announced.md) — When a snapshot build that takes many
  minutes finishes or fails, nothing outside the recipe screens says so, so an early failure can go unnoticed until the
  sandbox is wanted (`tensorlake/build.rs:655`).

- [`refused-ssh-key-unexplained-on-reconnect.md`](refused-ssh-key-unexplained-on-reconnect.md) — When Tensorlake no
  longer accepts Farhelm's SSH key, every existing sandbox becomes unreachable with raw 'Permission denied (publickey)'
  text; only new sandboxes get the advice to register the key again (`tensorlake/ssh.rs:182`).

- [`resume-help-says-already-starting.md`](resume-help-says-already-starting.md) — Pointing at Resume for a stopped
  container or sandbox shows "Starting the container again…", though nothing starts until the user presses it. A user
  can take it for progress and wait.

- [`refused-resume-looks-like-diagnostics.md`](refused-resume-looks-like-diagnostics.md) — When Resume on a suspended
  session's card is refused, the reason appears in small grey text like the diagnostics around it, without the red ink
  or the "Resume:" that other refusals have. It can look as if the press did nothing.

## Conversations and agent activity

- [`chat-sign-in-failure-lacks-remedy.md`](chat-sign-in-failure-lacks-remedy.md) — Starting Antigravity (Farhelm) on a
  host where the agent is not signed in or not installed ends in a failed session with the agent's raw error; nothing
  says to sign in or install it there, or that Replace is then the way on.

- [`agent-error-details-dropped.md`](agent-error-details-dropped.md) — When a chat agent answers with a general error
  such as 'Internal error' and puts the cause in the error's details, Farhelm shows only the general part, so a failed
  turn, start or Restart leaves nothing to act on.

- [`transcript-selects-whole-lines-only.md`](transcript-selects-whole-lines-only.md) — In a directly integrated agent's
  conversation a drag always selects and copies whole lines, so one command, address, path or table cell inside a
  paragraph cannot be copied by itself.

- [`copied-reply-carries-its-age.md`](copied-reply-carries-its-age.md) — Copying the first line of an agent's reply adds
  the reply's age, so a one-line command pastes into a shell as `npm install foo 3m`, with an extra argument the user
  did not select.

- [`transcript-drag-does-not-scroll.md`](transcript-drag-does-not-scroll.md) — Dragging a selection past the edge of an
  agent's conversation does not scroll it, and there is no copy control for a reply, so a long answer copies only the
  part that was on screen.

- [`transcript-has-no-scrollbar.md`](transcript-has-no-scrollbar.md) — An agent's conversation in the Farhelm interface
  has no scrollbar, so in a long one the user can't see where they are, drag to an earlier part, or get back to the end
  with a click when nothing new arrived.

- [`reply-markdown-cannot-be-copied.md`](reply-markdown-cannot-be-copied.md) — Copying an agent's reply gives the drawn
  text without its Markdown, so a pull request description or README pasted elsewhere has lost its headings, code
  fences, tables and links, and nothing offers the original.

- [`edits-shown-without-line-numbers.md`](edits-shown-without-line-numbers.md) — An edit is shown, and put up for
  approval, as bare changed lines with no line number or surrounding line, so the user can't see which part of the file
  it changes.

- [`folded-work-hides-file-edits.md`](folded-work-hides-file-edits.md) — The one line that stands for an agent's
  finished work says only `Worked for 48s`, and counts edits and deletions as `tool calls` before that, so the user
  can't see that files were changed.

- [`session-switch-loses-reading-place.md`](session-switch-loses-reading-place.md) — Switching to another session and
  back puts an agent's conversation at its newest line again, with every work row and output the user had opened closed
  and nothing marking what arrived meanwhile.

- [`enter-promises-reconnect-that-needs-button.md`](enter-promises-reconnect-that-needs-button.md) — When a chat
  session's connection has stopped for good and waits for the Reconnect button, pressing Enter still says 'Try again
  once it reconnects', so the user waits for something that will not happen by itself.

- [`hung-agent-start-shows-only-starting.md`](hung-agent-start-shows-only-starting.md) — While an Antigravity (Farhelm)
  agent starts, the pane shows a motionless 'Starting…' with no elapsed time, and nothing ever says that the start is
  taking too long or that Stop is the way out, while prompts go on being queued.

- [`closed-chat-line-lacks-next-step.md`](closed-chat-line-lacks-next-step.md) — When a chat agent failed to start or
  its session was lost, the line in the editor's place names no next step, and 'Lost connection to the agent' reads like
  a network drop that will mend itself although it is final.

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

- [`startup-output-stops-at-forty-lines.md`](startup-output-stops-at-forty-lines.md) — While a new checkout for a chat
  agent is prepared, the pane stops showing output after 40 lines without saying so, so a long dependency install looks
  stuck behind a still 'Starting…'.

- [`ran-command-has-no-clean-copy.md`](ran-command-has-no-clean-copy.md) — Copying the row of a command the agent ran
  gives `run cargo test 84 lines · failed 0:12`, and opening the row never shows the bare command, so rerunning it means
  editing the paste.

- [`own-answer-row-names-question-other.md`](own-answer-row-names-question-other.md) — When the user answers an
  Antigravity question in their own words, the line kept in the conversation names the question `Other`, so later nobody
  can tell what was asked without opening it.

- [`copy-table-gives-no-confirmation.md`](copy-table-gives-no-confirmation.md) — Clicking Copy table under a table in an
  agent's reply changes nothing on screen, so the user cannot tell whether it was copied without pasting it somewhere.

- [`sideways-swipe-scrolls-transcript.md`](sideways-swipe-scrolls-transcript.md) — A purely sideways scroll over prose
  or a table that fits moves an agent's conversation up or down, which loses the reader's place and can stop it
  following new output.

- [`revealed-link-address-not-clickable.md`](revealed-link-address-not-clickable.md) — A named link to a `file://`
  address, or to a path with a line and column, looks like any link, but clicking it only reveals text that cannot be
  clicked either, with no reason given.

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

- [`earlier-history-gone-without-reason.md`](earlier-history-gone-without-reason.md) — In a long session the start of
  the conversation is removed for good behind a dim line, `Earlier transcript not shown`, which gives no reason and
  reads as if the text could still be opened.

- [`thought-preview-blank-or-raw.md`](thought-preview-blank-or-raw.md) — A folded thought that begins with a blank line
  shows as an empty `thinking: `, and one that begins with a Markdown title shows its raw asterisks.

- [`protocol-jargon-notices-in-conversation.md`](protocol-jargon-notices-in-conversation.md) — Messages Farhelm can't
  read appear in an agent's conversation in protocol terms, such as `unhandled agent_message_chunk content`, once per
  run, so the user can't tell whether part of the answer is missing.

- [`empty-tool-drawer-says-nothing.md`](empty-tool-drawer-says-nothing.md) — Opening a tool call that has no output, or
  whose output is an image, only flips its arrow, so the user can't tell an empty result from a broken click or from
  output Farhelm left out.

- [`exit-unknown-label-unexplained.md`](exit-unknown-label-unexplained.md) — Every command Antigravity completes is
  marked `exit unknown`, which reads as if something went wrong, and nothing in the app says that the agent never
  reports an exit status.

- [`reads-group-repeats-its-heading.md`](reads-group-repeats-its-heading.md) — When the agent only read or searched,
  opening the work row `2 reads` shows a second closed row with the same words, so the first click seems to do nothing.

- [`failed-command-preview-shows-start.md`](failed-command-preview-shows-start.md) — A failed or running command shows
  the first 12 lines of its output, so for a long build or test run the user sees the preamble and must open and scroll
  through everything to find the error.

- [`single-step-work-row-unnamed.md`](single-step-work-row-unnamed.md) — When a stretch of work is one step, the folded
  row says only `1 command` or `1 read`, so the user must click to learn what the same single line could have said.

- [`work-cannot-stay-open.md`](work-cannot-stay-open.md) — Opening an agent's work lasts only until its next message or
  approval; the next steps start closed again, and no setting or command keeps them open.

- [`transcript-has-no-right-click-menu.md`](transcript-has-no-right-click-menu.md) — Right-clicking a link, a path,
  highlighted text or the prompt box of a directly integrated agent does nothing, so a mouse user finds no Copy or Paste
  and can't copy just a link's address.

- [`colour-codes-litter-output.md`](colour-codes-litter-output.md) — Colored startup messages, start errors and command
  output appear in a directly integrated agent's session with their control codes spelled out, such as
  `<U+001B>[31merror`, and progress bars as one long line.

- [`long-command-cut-in-its-row.md`](long-command-cut-in-its-row.md) — A command over about 1 KB, such as an inline
  script, is cut in its row, so when no approval was asked the user can never read all of what the agent ran.

## Credentials and sign-in

- [`replaced-token-needs-restart-unsaid.md`](replaced-token-needs-restart-unsaid.md) — After replacing an expired token,
  running agents and open tabs keep failing with the old one; the app reports success and never says to restart.

- [`missing-token-forces-abandoning-host-form.md`](missing-token-forces-abandoning-host-form.md) — Host settings and Add
  host's recipe form list only saved tokens and offer no way to add one from there, so the first token means closing the
  dialog and starting its form over.

- [`offline-credential-save-reads-as-fault.md`](offline-credential-save-reads-as-fault.md) — Saving credentials for an
  offline SSH host says only that delivery 'couldn't be confirmed', never that the host is offline or that Farhelm sends
  them when it reconnects.

- [`subscription-sign-in-option-unexplained.md`](subscription-sign-in-option-unexplained.md) — The recipe editor offers
  only None or API endpoint for agent sign-in and never says that a Claude or ChatGPT subscriber picks None and signs in
  inside each new sandbox.

- [`token-with-space-called-too-long.md`](token-with-space-called-too-long.md) — A GitHub or endpoint token pasted with
  a space or line break inside is refused with 'a token can contain at most 4096 visible ASCII characters', which reads
  as a length limit.

- [`saved-token-next-step-missing.md`](saved-token-next-step-missing.md) — After saving a token, Settings says only that
  no recipes or SSH hosts use it; it never says the token does nothing until chosen in a host's settings or a recipe, or
  where.

- [`private-repo-recipe-without-token-unflagged.md`](private-repo-recipe-without-token-unflagged.md) — Launching a
  private repository in a new sandbox or container whose recipe has no GitHub token stops at a bare Git username prompt;
  nothing before or after names the token setting.

- [`environment-credential-failure-reason-hidden.md`](environment-credential-failure-reason-hidden.md) — When a token
  cannot be written to a sandbox or container, Farhelm says only 'could not install the GitHub token', hiding whether
  the disk was full, the link dropped or a command failed.

- [`ssh-agent-forwarding-off-unsaid.md`](ssh-agent-forwarding-off-unsaid.md) — Users whose SSH config forwards their key
  agent find git over SSH refused in every Farhelm session on that host; neither the app nor the docs says that
  forwarding is off or what to do.

- [`endpoint-address-refusal-names-wrong-fault.md`](endpoint-address-refusal-names-wrong-fault.md) — An endpoint URL
  with an underscore in its host name or a mistyped port is refused with 'use an http or https base URL without
  credentials, query or fragment', which it already satisfies.

- [`host-settings-lacks-sign-in-button.md`](host-settings-lacks-sign-in-button.md) — After a new SSH destination is
  saved in Host settings, the host may ask for a password; the dialog only changes to "Waiting for sign-in", covers the
  Answer button, and the question expires after two minutes.

- [`refused-password-never-named.md`](refused-password-never-named.md) — When SSH refuses a mistyped password, code or
  key passphrase, the box just closes, or comes back empty; the host reads "Sign-in needed", the same as after a cancel
  or an expired question, and the reason is only in detail text.

- [`security-key-notice-lacks-touch-instruction.md`](security-key-notice-lacks-touch-instruction.md) — When SSH waits
  for a tap on a hardware security key, the box shows only "Confirm user presence for key ..." with a fingerprint and a
  Cancel button, and nothing says to touch the key.

- [`second-sign-in-question-unexplained.md`](second-sign-in-question-unexplained.md) — A host that needs a password or
  code asks once "For setup and updates" and soon again "For sessions"; the app does not say that these are two
  connections, so the first answer looks rejected.

## Dictation

- [`dictation-needs-listening-model-unsaid.md`](dictation-needs-listening-model-unsaid.md) — Dictation sends a sound
  file, not text; the app offers it for every agent and never says that a model without audio input cannot use it, so
  the spoken prompt is wasted.

- [`dictation-limit-gives-no-warning.md`](dictation-limit-gives-no-warning.md) — A long dictation is cut off
  mid-sentence at ten minutes and submitted, and neither the recording pill nor Settings mentions the limit before it is
  hit.

- [`dictation-key-silent-in-question-form.md`](dictation-key-silent-in-question-form.md) — With an Antigravity question
  open, the dictation key neither records nor explains why, so a user may speak a whole answer to nothing.

- [`withheld-dictation-send-unexplained.md`](withheld-dictation-send-unexplained.md) — Dictated prompts normally send
  themselves; when Farhelm leaves one in the input instead, nothing says so, and the user waits for an agent that never
  started.

- [`level-bar-empty-under-reduce-motion.md`](level-bar-empty-under-reduce-motion.md) — Users with macOS Reduce Motion
  see an empty level bar however loudly they speak, so a working microphone looks dead.

- [`default-microphone-never-named.md`](default-microphone-never-named.md) — With the default choice, neither the pill,
  the microphone menu nor Settings names the device in use, so a user on the wrong microphone cannot see it.

- [`microphone-menu-closes-while-choosing.md`](microphone-menu-closes-while-choosing.md) — When the chosen microphone is
  missing, the message and the open list of replacements both vanish eight seconds after the message appeared.

- [`missing-microphone-not-named.md`](missing-microphone-not-named.md) — If a saved microphone is unplugged, the pill
  says "Unavailable" and Settings says to reconnect "it", with no name to go by.

## Files and attachments

- [`unchecked-file-path-stays-silent.md`](unchecked-file-path-stays-silent.md) — When the host is slow or a file path's
  check fails, pointing at or clicking the path does nothing and says nothing, so the user cannot tell a connection
  problem from a missing file.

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

- [`dragged-file-shows-no-target.md`](dragged-file-shows-no-target.md) — Nothing marks the terminal while a file is
  dragged over it, and a file dropped elsewhere in the window, such as on a session's row, is ignored without a word.

- [`finished-upload-moves-the-view.md`](finished-upload-moves-the-view.md) — When an upload finishes while the user is
  reading history or selecting text, the terminal jumps to the bottom and the selection is lost, although the user did
  nothing.

- [`unlisted-file-type-hides-setting.md`](unlisted-file-type-hides-setting.md) — Cmd-clicking a file such as a PDF says
  "this file type can't be opened automatically", although the user can add the type in Settings; the message never
  mentions that.

- [`refused-large-upload-hides-reason.md`](refused-large-upload-hides-reason.md) — When a host refuses a large upload
  partway, for example because its disk is full, Farhelm may say that "the connection to the helm" was lost instead of
  giving the reason.

- [`local-save-error-omits-computer.md`](local-save-error-omits-computer.md) — When a download fails because the user's
  own disk is full or Downloads is not writable, the message is a bare system error that reads as a problem on the
  remote host.

- [`text-encoding-called-not-text.md`](text-encoding-called-not-text.md) — Copying the contents of a text file that is
  not UTF-8, such as a spreadsheet export or a Windows log, fails with "the file is not text", which is untrue and does
  not suggest downloading it.

- [`mac-open-failure-shows-status.md`](mac-open-failure-shows-status.md) — On a Mac, Cmd-clicking a file whose type has
  no app says "not opened: the default-app opener exited with exit status: 1", which does not tell the user to choose an
  app.

## Host setup and connections

- [`host-errors-show-line-break-codes.md`](host-errors-show-line-break-codes.md) — When a recipe build or a
  leftover-container request fails with several lines of output, Settings joins them into one block with the literal
  text '<U+000A>' between the lines.

- [`stopped-host-advice-omits-update.md`](stopped-host-advice-omits-update.md) — After every reboot of a remote Mac, or
  when Farhelm is stopped or missing on a host, the app says it is retrying and suggests a command to run by hand,
  although choosing Update in the host's menu is the fix.

- [`unreachable-host-reads-connecting-for-minutes.md`](unreachable-host-reads-connecting-for-minutes.md) — After Farhelm
  starts or a host drops, a machine that does not answer keeps the neutral "Connecting" for about three minutes and 20
  seconds, although each try has already failed; only then does it appear in the attention list.

- [`login-instructions-hidden-while-waiting.md`](login-instructions-hidden-while-waiting.md) — Some servers print a web
  address or a code to finish the login and then wait or ask "Press Enter when done"; Farhelm shows only the question,
  or nothing, so the user cannot complete the login from the app.

- [`jump-host-errors-discarded.md`](jump-host-errors-discarded.md) — For a host reached through a jump host or a proxy
  command, any failure on the way reads only as a closed connection to "UNKNOWN port 65535"; the real reason, such as an
  expired cloud login, is discarded, though ssh in a terminal can show it.

- [`failed-setup-text-doubled-and-coded.md`](failed-setup-text-doubled-and-coded.md) — When a host's setup or update
  fails, the user reads the same long message twice, with an internal step code and 'rerun provisioning to continue',
  which matches no control; a failed first check is blamed on step 1, which never ran.

- [`add-known-machine-refused-by-number.md`](add-known-machine-refused-by-number.md) — Adding a machine that is already
  in the list under another address answers 'host 3 already holds discovered identity "..."', which neither says that it
  is the same machine nor names the host the user knows.

- [`attention-details-opens-folded-row.md`](attention-details-opens-folded-row.md) — Pressing Details for a changed
  identity, a duplicate, undelivered credentials or failed tunnels opens Hosts on a folded row with neither the reason
  nor the remedy.

- [`hosts-rows-never-name-their-sessions.md`](hosts-rows-never-name-their-sessions.md) — With several sandboxes from one
  recipe, the rows in Hosts differ only by four random characters, and neither the row nor the Delete question names the
  sessions inside.

- [`environment-sessions-show-internal-resource-name.md`](environment-sessions-show-internal-resource-name.md) — The
  unavailable-host card (`session_pane/unavailable.rs`, `Notice::of`), a waiting approval (`approvals/region.rs`) and
  the hover card (`session_list/summary.rs`) show an environment's internal resource name or alias instead of '\<recipe>
  sandbox' (`R-9V9W1`, `R-G5AX6`).

- [`avatar-sign-in-words-hide-connected-phase.md`](avatar-sign-in-words-hide-connected-phase.md) — While a connected
  host waits for a sign-in to update, its row in Hosts and the attention list say only 'Waiting for sign-in', which
  reads as a lost connection, and nothing names the update (what is left of a finding fixed on the host rail;
  `R-9ZQ3Y`).

- [`host-setup-probe-hides-hello-error.md`](host-setup-probe-hides-hello-error.md) — When a shell startup file on a host
  prints text, the host can't be added or updated, and the error neither names that likely cause nor says what to do; it
  can even call the operating system unsupported (`provisioning/backend.rs`).

- [`helm-refusal-names-destination-of-environments.md`](helm-refusal-names-destination-of-environments.md) —
  `refusal_text` (`farhelm-helm/src/sessions.rs:884`) tells every kind of host to fix or change its destination, which
  sandboxes and containers don't have (R-0GZCQ, R-NEN0F).

- [`trash-names-local-host-differently.md`](trash-names-local-host-differently.md) — The Trash takes the registry's raw
  host name (`trash.rs:437`), so its headings, delete buttons and questions say "this machine" instead of "Local (this
  machine)" (R-TNNA4, R-Y12FT).

- [`local-supervisor-error-leads-with-internals.md`](local-supervisor-error-leads-with-internals.md) — If Farhelm's
  background process on this computer is not running, its row in Hosts opens with a quoted internal error naming a
  supervisor, a socket path and an error number, and the one helpful sentence comes last.

- [`hosts-details-repeat-the-same-error.md`](hosts-details-repeat-the-same-error.md) — With Details on, an unreachable
  SSH host shows its long connection error under "Last connection error" and then the same text again a few lines below,
  which fills the narrow sidebar.

- [`removed-duplicate-named-by-number.md`](removed-duplicate-named-by-number.md) — After the user removes one of two
  entries for the same machine, the other stays "Duplicate" and says it is the same machine as "host 3", a number shown
  nowhere, instead of saying that Retry will now connect it.

- [`owner-shown-as-unknown-code.md`](owner-shown-as-unknown-code.md) — Before Take over, the user sees only that a host
  is managed by "helm ab12"; no window shows any Farhelm its own code, so the user cannot tell which of their computers
  has the host.

- [`host-refusals-use-internal-numbers.md`](host-refusals-use-internal-numbers.md) — When Farhelm refuses Adopt, Retry
  or Take over, the dialog says things like "host 7 already holds identity ...; host 2 cannot adopt it", with numbers
  shown nowhere in the app, so the user cannot tell which host to fix.

- [`startup-file-output-gives-protocol-error.md`](startup-file-output-gives-protocol-error.md) — If a line in .bashrc on
  a host starts printing text, the host becomes unreachable with "frame length ... exceeds maximum" and words that blame
  Farhelm; nothing says that startup output is the cause.

- [`last-connection-error-buries-reason.md`](last-connection-error-buries-reason.md) — The "Last connection error" for
  an SSH host opens with "SSH started: yes" and a long ssh command the user never typed; the reason, such as "Connection
  refused", is at the end of one unbroken grey paragraph.

- [`ssh-errors-shown-as-escaped-strings.md`](ssh-errors-shown-as-escaped-strings.md) — Nearly every SSH connection
  failure is shown wrapped in quotation marks, with backslashes before SSH's own quoted words and the cause repeated, so
  the one useful phrase is hard to find and is copied with the noise.

- [`dropped-connection-reason-only-logged.md`](dropped-connection-reason-only-logged.md) — If Farhelm drops a connected
  host, for example because the host took over 30 seconds to list its sessions, the reason is never shown; a host that
  keeps dropping just alternates between Connected and Connecting.

- [`unreachable-host-shows-no-since-time.md`](unreachable-host-shows-no-since-time.md) — "Unreachable, retrying" looks
  the same after one minute and after a week, so the user cannot tell a short drop from a long outage or judge how old
  the shown session states are.

- [`container-error-hides-offline-host-machine.md`](container-error-hides-offline-host-machine.md) — If the computer
  that runs a container is off or unreachable, the container's sessions say only "the connection attempt did not
  complete within 20s: checking host status"; nothing says which machine did not answer.

- [`long-account-name-message-misleads.md`](long-account-name-message-misleads.md) — On a Mac whose account name has 18
  or more characters, every failed connection to a host starts with "The SSH socket needs 104 bytes ... and the limit is
  103", which hides the real cause and offers no way out.

- [`offline-tailscale-machine-not-named.md`](offline-tailscale-machine-not-named.md) — When a Tailscale host is asleep,
  Farhelm looks it up in Tailscale, waits 20 seconds and reports a failed SSH sign-in, although Tailscale's own answer
  can say that the machine is offline.

- [`broken-ssh-setup-reported-as-internals.md`](broken-ssh-setup-reported-as-internals.md) — A typo in ~/.ssh/config
  makes hosts unreachable with "could not read the shared SSH socket path", and a missing ssh program gives only "No
  such file or directory (os error 2)"; neither names the SSH config or ssh.

- [`reboot-guide-omits-remote-macs.md`](reboot-guide-omits-remote-macs.md) — The website's "After a reboot" section
  covers remote Linux hosts and the user's own Mac but not remote Macs, the one kind that stays down until the user
  chooses Update in the host's menu.

- [`host-failure-warning-names-neither-action.md`](host-failure-warning-names-neither-action.md) — After a failed setup
  or update the session list says 'Setup or update needs attention', which names neither the action nor the failure,
  although Farhelm knows both.

- [`ssh-destination-form-omits-ports.md`](ssh-destination-form-omits-ports.md) — A user whose SSH server uses another
  port is never told how to enter it: 'host:2222' fails like an unknown machine, and '-p 2222 host' or an empty field
  gets only '... is not a usable ssh destination'.

- [`folded-host-steps-cannot-reopen.md`](folded-host-steps-cannot-reopen.md) — Collapse on a running host setup has no
  way back except the switch that opens every host's details, and a failed run's block can be neither folded nor
  dismissed.

- [`queued-host-updates-look-stuck.md`](queued-host-updates-look-stuck.md) — Update all works on four hosts at a time;
  the others show 0 steps done and a running clock with no word that they are waiting their turn, so they look broken.

- [`host-upload-shows-no-amount.md`](host-upload-shows-no-amount.md) — While Farhelm is copied to a slow host the row
  shows only the step and a clock; the helm knows how many bytes have arrived but does not show it, so slow and stuck
  look alike.

- [`host-refusals-use-internal-words.md`](host-refusals-use-internal-words.md) — When something changes between a click
  and the work, messages say 'probe again', 'ADD used it as-is' or 'changed since UPDATE planning', naming steps the app
  has no control for.

- [`host-refusals-number-hosts.md`](host-refusals-number-hosts.md) — Several host refusals say 'host 3' or show raw
  values such as Some("..."), but the app lists hosts by name, so the user cannot tell which host is meant.

- [`host-refusal-text-cannot-be-copied.md`](host-refusal-text-cannot-be-copied.md) — A refused update's dialog or a
  failed setup step can hold paths and remote errors that the user needs in a terminal or a search, but the text cannot
  be selected and has no Copy button.

- [`host-update-omits-sessions-survive.md`](host-update-omits-sessions-survive.md) — Update starts on one click, and
  neither its help nor the automatic update setting says that sessions on the host keep running, so a user with agents
  working there puts it off or stops them for nothing.

- [`ssh-setup-question-has-no-back.md`](ssh-setup-question-has-no-back.md) — In the question after Add host, a user who
  spots a mistake in the SSH destination or a missing alias can only cancel, which discards everything they typed; the
  sandbox version of the question has Back.

- [`old-host-cleanup-names-no-command.md`](old-host-cleanup-names-no-command.md) — For a host too old to update, Farhelm
  tells the user to stop 'its Farhelm supervisor service' and delete files by hand, but gives neither the service's name
  nor a command, in one dense paragraph.

- [`docs-old-host-steps-circular.md`](docs-old-host-steps-circular.md) — The website tells users with a remote host
  older than 0.39.0 to remove it from Hosts and add it again, but its old Farhelm keeps running, is found again, and
  Update refuses it as before.

- [`mac-missing-command-lacks-guidance.md`](mac-missing-command-lacks-guidance.md) — Setting up or updating a Mac that
  lacks a command Farhelm needs says only 'remote Mac provisioning requires the command sha256sum', with no hint that
  macOS may be too old or how to provide it.

- [`mac-app-refusal-omits-opening-it.md`](mac-app-refusal-omits-opening-it.md) — Adding a Mac that has the Farhelm app
  installed but not running says setup is not supported and to update Farhelm there, when opening the app on that Mac is
  what would help.

- [`host-step-errors-shown-escaped.md`](host-step-errors-shown-escaped.md) — When a setup, update or uninstall step
  fails on the host, the host's error is shown as one string with literal \n and backslashed quotes, so advice of
  several lines and commands in it are hard to read and wrong when copied.

- [`restart-supervisor-advice-has-no-way.md`](restart-supervisor-advice-has-no-way.md) — The website, and one error in
  the app, say to restart the supervisor on a host, but no control, command or page says how, and quitting the app does
  not do it.

- [`host-settings-close-dead-during-save.md`](host-settings-close-dead-during-save.md) — While Host settings is saving,
  which can take 20 seconds, Close, the x and Escape do nothing and nothing says why; for a destination or alias the
  dialog does not even say that it is saving.

- [`confirmed-question-freezes-without-progress.md`](confirmed-question-freezes-without-progress.md) — After confirming
  a slow action such as Delete sandbox, the question only greys its buttons for up to 20 seconds, with no progress
  words, and Escape and Cancel do nothing.

- [`unreachable-host-row-cannot-be-dismissed.md`](unreachable-host-row-cannot-be-dismissed.md) — A host that the user
  has switched off on purpose keeps a "1 host needs attention: Unreachable, retrying" panel above the sessions for as
  long as it is off.

- [`offline-machine-lists-every-container.md`](offline-machine-lists-every-container.md) — When a machine that runs
  containers goes offline, the sidebar lists it and every container on it, suspended ones too, as separate hosts that
  are "Unreachable, retrying".

- [`same-short-name-hosts-indistinguishable.md`](same-short-name-hosts-indistinguishable.md) — Hosts such as
  devbox.east.example and devbox.west.example both appear as "devbox" in the attention list, the filter chip and the
  empty message, beside buttons that act at once.

- [`rail-captions-cut-to-same-text.md`](rail-captions-cut-to-same-text.md) — In the narrow sidebar, gpu-box-1 and
  gpu-box-2, or two LAN addresses, show the same cloud icon and a caption cut off before the part that differs.

- [`busy-host-menu-greys-without-reason.md`](busy-host-menu-greys-without-reason.md) — While a host is being set up or
  updated, its menu greys Retry, Settings, Uninstall, Remove and Delete, but each still describes what it does and none
  says why or for how long.

- [`failed-deletion-line-garbles-its-reason.md`](failed-deletion-line-garbles-its-reason.md) — When deleting a sandbox
  or container fails, Hosts says "Click Retry to try again: <reason>", as if the retry had failed, and the row has no
  Retry button.

- [`settings-menu-item-misnames-sections.md`](settings-menu-item-misnames-sections.md) — A host's menu describes
  Settings with a "Name" that the dialog calls Alias, and for an SSH host it never mentions the Credentials and Tunnels
  sections.

- [`busy-host-refusals-use-internal-number.md`](busy-host-refusals-use-internal-number.md) — When a host is busy,
  Remove, the Tailscale switch and Uninstall are refused with "host 3 is busy" or "host 3 already has a provisioning
  operation in flight", an internal number.

## Installation and updates

- [`reinstall-command-only-in-hover.md`](reinstall-command-only-in-hover.md) — When the app can no longer update itself,
  the steps and the terminal command are shown only while hovering the version. They can't be selected or copied, and
  one variant says to quit Farhelm first, which removes them.

- [`startup-alert-names-no-way-out.md`](startup-alert-names-no-way-out.md) — A failed start shows 'farhelm-desktop
  cannot start' with text such as 'embedded helm did not become ready within 30 seconds' and no next step. Such a
  version can't update itself either, and the alert never mentions the installer.

- [`too-old-refusal-omits-stepping-release.md`](too-old-refusal-omits-stepping-release.md) — An installation from before
  0.39.0 is told to end its sessions, uninstall and accept that data may not carry over. The documented way that updates
  in place, installing 0.39.0 first, isn't mentioned in the installer or the app.

- [`failed-uninstall-reported-only-in-hosts.md`](failed-uninstall-reported-only-in-hosts.md) — an uninstall run that
  fails with Hosts closed raises no warning mark, attention row or notice (`hosts/status.rs:258`,
  `hosts/uninstall.rs:483`) (R-0GZCQ, R-C8FF5; R-6V03Q leaves uninstall out; borderline `high`/`other`).

- [`uninstall-refusals-hide-the-way-out.md`](uninstall-refusals-hide-the-way-out.md) — Uninstall on a host that is
  reachable but not connected says only to try again once it is connected, not that Update starts its stopped service,
  or that Remove drops the host.

- [`uninstall-plan-says-agent-hosts.md`](uninstall-plan-says-agent-hosts.md) — The uninstall question says that it will
  "Stop the supervisor and its terminal and agent hosts", where "hosts" means background processes, although everywhere
  else a host is a machine.

- [`uninstall-refusal-doubles-title-quotes.md`](uninstall-refusal-doubles-title-quotes.md) — When Uninstall is refused
  because sessions are running, each session's title appears as ""fix login"", and quotes inside a title are escaped
  with backslashes.

- [`settings-update-check-shows-no-result.md`](settings-update-check-shows-no-result.md) — Settings, App, Check for
  updates goes back to its old label whatever happened. Up to date, Check failed and an installed update show only
  beside the version behind the dimmed dialog, and the failure's reason can't be read until Settings closes.

- [`update-reminder-cannot-be-snoozed.md`](update-reminder-cannot-be-snoozed.md) — Once an update waits, the version
  pill flashes and an arrow bounces every 15 minutes of active use until the user restarts. Opening the menu doesn't
  count as having seen it, and there is no Later or setting.

- [`uninstall-hides-spare-repository-copies.md`](uninstall-hides-spare-repository-copies.md) — Farhelm keeps a ready
  clone of each repository in a hidden folder inside the checkout folder. Both uninstalls name only the data folder as
  kept, so these copies, possibly gigabytes, stay unnoticed with nothing left to clean them up.

- [`uninstall-silent-while-stopping-supervisor.md`](uninstall-silent-while-stopping-supervisor.md) — After answering y,
  nothing is printed until everything is over. Waiting for the background supervisor to stop can take up to 15 seconds,
  so the terminal looks hung in the middle of a deletion.

- [`uninstall-dry-run-reads-like-removal.md`](uninstall-dry-run-reads-like-removal.md) — 'farhelm uninstall --dry-run'
  prints 'remove the app ...' and 'stop the desktop app's supervisor ...' and exits without a heading or a closing line,
  so its output reads like a log of what was done.

- [`open-app-uninstall-refusal-unclear.md`](open-app-uninstall-refusal-unclear.md) — Running uninstall with Farhelm
  open, the likeliest mistake, fails after the confirmation with a sentence about a held lock file. It doesn't say that
  nothing was removed or that sessions should be stopped before quitting.

- [`same-version-reinstall-called-update.md`](same-version-reinstall-called-update.md) — A user who runs the installer
  to make sure they have the latest version is told that Farhelm is ready and to quit and reopen it to finish updating,
  even when that version was already installed and running.

- [`failed-install-leaves-user-guessing.md`](failed-install-leaves-user-guessing.md) — When an update fails partway, for
  example on a full disk, the installer names an internal step such as 'flushing MacOS' and says only to run it again.
  It doesn't say that Farhelm still opens or what to fix first.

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

- [`installer-linux-refusal-omits-host-setup.md`](installer-linux-refusal-omits-host-setup.md) — Someone who pastes the
  install command on the Linux machine where agents should run reads that Linux is supported for 'session hosts'. It
  doesn't say to add the machine from the Mac app and that nothing needs installing there by hand.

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

## Keyboard and accessibility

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

- [`slash-menu-silent-to-screen-readers.md`](slash-menu-silent-to-screen-readers.md) — A screen reader user who types /
  in an agent's prompt is not told that a menu opened or which command is highlighted, though Enter runs that command,
  by default /clear.

- [`notices-window-not-keyboard-scrollable.md`](notices-window-not-keyboard-scrollable.md) — On a Mac, Escape and Cmd+W
  do nothing in the Open-Source Notices window, and Cmd+Q quits all of Farhelm (`R-W8J6F`).

- [`template-editor-status-lines-silent.md`](template-editor-status-lines-silent.md) — The template editor's "Unsaved
  changes" and quick-launch lines (`templates/editor.rs:1194`, 1226) are plain text without a role or name, so a screen
  reader finds neither (`R-R6TZG`).

- [`results-and-refusals-never-announced.md`](results-and-refusals-never-announced.md) — Settings results
  (`settings/choices.rs:669`), feedback, template saves, the Started pill and other lines have a role but no live
  setting, so no screen reader announces them (needs a small decision).

- [`settings-help-text-silent.md`](settings-help-text-silent.md) — The plain help helpers of Settings
  (`settings/choices.rs:706`), Host settings (`hosts/settings.rs:2235`) and Add host give their text no role, so a
  screen reader can't find it (R-R6TZG for lines that state a consequence).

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

- [`link-card-text-unreachable-by-keyboard.md`](link-card-text-unreachable-by-keyboard.md) — When an agent asks to open
  a very long link, the end of the address can be hidden below the visible part of the card. No key scrolls it, so a
  keyboard user can press Allow but can't read the rest.

- [`launcher-list-highlight-silent.md`](launcher-list-highlight-silent.md) — A screen reader user moving through recent
  setups, templates and results in the launcher's command box is not told which row is highlighted, though Enter acts on
  it and can start a session.

- [`linux-toolbar-click-takes-terminal-keyboard.md`](linux-toolbar-click-takes-terminal-keyboard.md) — On Linux,
  clicking a text size button or a copy field moves the keyboard there: further typing never reaches the agent, and each
  space or Enter presses the button again.

## Launch templates

- [`save-as-template-refusal-below-fold.md`](save-as-template-refusal-below-fold.md) — In the default window, Enter on a
  taken or spaced name in Save as template shows its refusal under the whole checklist, below the visible part, so the
  save seems to do nothing (`templates/save_panel.rs:457`).

- [`refused-template-save-reason-hidden.md`](refused-template-save-reason-hidden.md) — When the Templates dialog is tall
  enough to scroll, the reason a save was refused appears below the visible area, so Save looks as if it did nothing.

- [`templates-show-custom-agent-id.md`](templates-show-custom-agent-id.md) — Save as template and every template list
  name a custom agent by its fixed ID, not the display name on the launcher's button, so after a rename they show the
  old name (`templates/save.rs:203`, `templates/summary.rs:80`).

- [`save-as-template-gives-editor-advice.md`](save-as-template-gives-editor-advice.md) — Save as template can refuse
  with 'Enter a resume command, or remove this field', but the panel has only tick boxes and nothing to fill in or
  remove (`templates/fields.rs:553`).

- [`new-template-told-to-click-bolt.md`](new-template-told-to-click-bolt.md) — An unsaved new template tells the user to
  click the bolt in the list to mark it for quick launch, but it has no row in the list until it is saved.

- [`added-template-field-not-focused.md`](added-template-field-not-focused.md) — After choosing a field in "+ Add
  field", the new box does not get the keyboard, so what the user types is lost or presses a nearby button.

- [`template-advice-names-missing-agent-tab.md`](template-advice-names-missing-agent-tab.md) — The template editor tells
  the user to choose an agent "on the Agent tab", but the editor has no tabs; the control is called "Switches launcher
  to".

- [`template-model-suggestions-missing-unexplained.md`](template-model-suggestions-missing-unexplained.md) — The
  template editor's Model field can show no suggestions, because the list failed to load or no agent is chosen, while
  its help says to pick from them.

- [`template-host-list-omits-hosts-silently.md`](template-host-list-omits-hosts-silently.md) — A host that was never
  reached, or whose identity changed, is missing from the template editor's Host list with nothing saying why.

- [`open-quote-reported-as-missing-flags.md`](open-quote-reported-as-missing-flags.md) — With an unclosed quote in a
  template's custom permission flags, Save says the flags are missing although the user has typed them.

- [`add-field-menu-opens-empty.md`](add-field-menu-opens-empty.md) — In a template set to Don't switch that already has
  a host, destination and name, "+ Add field" opens an empty box with no explanation.

- [`template-approvals-named-three-ways.md`](template-approvals-named-three-ways.md) — Templates call a setting
  "Approvals" that the launcher calls "Permissions" or "Runs in YOLO mode", so its messages do not lead to the right
  template field.

- [`template-click-beside-field-loses-caret.md`](template-click-beside-field-loses-caret.md) — In the Templates and
  Rename dialogs, clicking empty space takes the caret out of the field, and what the user types next goes nowhere.

- [`template-number-key-menu-cut-off.md`](template-number-key-menu-cut-off.md) — In a short window, the menu that gives
  a template a number shortcut runs off the bottom; it does not scroll, so its last numbers cannot be seen or clicked.

- [`template-row-shows-bare-digit-key.md`](template-row-shows-bare-digit-key.md) — In New's side list, a template with
  the shortcut Cmd+1 (Ctrl+Shift+1 on Linux) shows a key cap reading only `1`; pressing 1 there types into the search
  box.

- [`template-list-has-three-names.md`](template-list-has-three-names.md) — Keyboard shortcuts calls the Cmd+J list
  "Templates", which is also the template manager's name; the list is titled "Template launcher" and its Close help says
  "Close the quick switcher".

- [`unassigned-template-key-not-named.md`](unassigned-template-key-not-named.md) — Pressing a number key with no
  template opens Templates with a line that reads like a tip, and a sequence with an unassigned key is refused, neither
  saying which key had no template.

- [`template-summary-hides-host-and-folder.md`](template-summary-hides-host-and-folder.md) — Template lists describe a
  template's host, folder and command only as "Host", "Destination" and "Command", so per-project templates look alike
  and the user cannot see where one will start.

- [`container-template-summary-shows-host-number.md`](container-template-summary-shows-host-number.md) — A template
  saved for a new container on the host "buildbox" is listed as "New web container on host 3", a number the user has
  never seen, so they cannot tell which machine it uses.

- [`quick-launch-naming-dialog-unexplained.md`](quick-launch-naming-dialog-unexplained.md) — After a quick launch a
  dialog headed only "Rename session" takes the keyboard, so a user who starts typing the first message names the
  session with it and the agent receives nothing.

- [`template-refusals-garbled-and-unnamed.md`](template-refusals-garbled-and-unnamed.md) — When a template cannot be
  applied, the message is often broken English with internal words ("its YOLO answer custom agents always run in YOLO
  mode") and names no host, recipe or remedy.

- [`sequence-mistakes-unmarked-and-uncorrectable.md`](sequence-mistakes-unmarked-and-uncorrectable.md) — In a template
  sequence a mistyped name looks like a valid template, Backspace never removes a queued entry, and Enter then throws
  the whole sequence away.

## Launcher

- [`no-recipes-launcher-dead-end.md`](no-recipes-launcher-dead-end.md) — A first-time user picks New container or New
  sandbox, the Recipe list does not open, Launch says "Choose a recipe before launching", and nothing says that recipes
  are made in Settings.

- [`new-button-grey-without-reason.md`](new-button-grey-without-reason.md) — While a launch or a host change runs, for
  minutes with a new sandbox or container, New and Welcome's Start a session are grey with their ordinary hover text and
  Cmd+N does nothing, although Clone and Replace with say what to wait for.

- [`launch-pill-covers-agent-prompt.md`](launch-pill-covers-agent-prompt.md) — While a new container or sandbox is
  prepared, its progress box lies over the bottom middle of the window, where agents draw their input line, for the
  whole wait, and it cannot be closed, moved or shrunk.

- [`checkout-wait-leaves-terminal-blank.md`](checkout-wait-leaves-terminal-blank.md) — When another checkout of the same
  repository is being prepared on a host, a new session waits for it with an empty terminal and soon reads Idle, with
  nothing saying that it waits, for minutes or without limit if the other one is at a password prompt.

- [`browse-result-hidden-below-form.md`](browse-result-hidden-below-form.md) — Pressing Browse beside Folder shows
  nothing while the host is asked, and the folder list or error then appears at the very end of the form, below all
  agent options and without scrolling, so the button looks broken.

- [`browse-closes-at-every-folder.md`](browse-closes-at-every-folder.md) — Every row in the Browse list, including
  Parent, picks that folder and closes the list, so reaching a folder four levels down means pressing Browse, scrolling
  and choosing again at each level.

- [`typed-repository-not-selected.md`](typed-repository-not-selected.md) — A user who types `acme/bar` in Repository and
  presses Tab sees the field filled in, yet Launch answers "Select a GitHub repository before launching" until they go
  back and press Enter or click the same text in the list.

- [`app-switch-closes-launcher-search.md`](app-switch-closes-launcher-search.md) — The launcher's `search_blur`
  (`launcher/view.rs:882`) treats the window losing activation as leaving the field, so switching apps closes the search
  results and forgets the row picked with the arrows (R-W091R; R-9TKH5 names only Escape and outside clicks).

- [`app-switch-resets-launcher-lists.md`](app-switch-resets-launcher-lists.md) — Switching apps drops the highlighted
  row in the launcher's folder, host and repository lists, closes the host list and reopens the other two even after
  Escape (`launcher/view.rs:891`, `:930`, `launcher/view/checkout.rs:223`; R-NE0C2 may accept part of it).

- [`switcher-field-says-name-starts-session.md`](switcher-field-says-name-starts-session.md) — The hover help of the
  quick switcher's New row calls the session's name a "title" (`NEW_ROW_HELP`), unlike the row itself and the session
  launcher.

- [`ordinary-help-covers-open-menu.md`](ordinary-help-covers-open-menu.md) — `vertical_panels` (`layers.rs:2786`) is
  empty for ordinary hover help, so the help of a control next to an open menu or select list can cover its choices
  (R-3Q60E).

- [`permission-help-names-wrong-docs-section.md`](permission-help-names-wrong-docs-section.md) — `permission_help`
  (`permission/words.rs:118`) points to "About permission modes" in the docs, where the section is called "Permission
  modes".

- [`restart-with-form-names-no-session.md`](restart-with-form-names-no-session.md) — The Restart with form is titled
  only 'Restart session' and shows agent, host and folder. Opened later from a notice, it looks the same for two
  sessions of one agent in one folder.

- [`wake-pill-shows-no-elapsed-time.md`](wake-pill-shows-no-elapsed-time.md) — A launch that first resumes a suspended
  sandbox or container shows one fixed line for a wait that can pass two minutes, with no elapsed time, no session name
  and no cancel, so a slow resume looks the same as a stuck one.

- [`checkout-quick-launch-shows-nothing.md`](checkout-quick-launch-shows-nothing.md) — A quick-launch key for a template
  with a new GitHub checkout shows no sign of life while a slow host answers about the folder, for up to 20 seconds, and
  New is meanwhile refused because a launch is pending.

- [`compact-row-cuts-launch-error.md`](compact-row-cuts-launch-error.md) — In compact rows a failed launch's reason
  shows only as hover help cut at eight short lines, and the part lost is the end, where Farhelm puts the terminal's
  last output. The bar above it cuts the same text.

- [`model-id-space-refused-at-launch.md`](model-id-space-refused-at-launch.md) — A model ID pasted with a trailing space
  looks accepted in the launcher; Launch then fails with 'model id must be one literal non-option argument without
  whitespace or control characters'.

- [`custom-model-id-not-editable.md`](custom-model-id-not-editable.md) — Clicking into the launcher's Model field to fix
  one character of a long custom model ID empties the field, so the ID can be neither edited nor copied and has to be
  typed again.

- [`custom-command-yolo-lock-unexplained.md`](custom-command-yolo-lock-unexplained.md) — In a command launch, setting
  Agent type to a custom agent changes the user's 'Runs in YOLO mode: No' to Yes and makes No do nothing, with no reason
  shown; the YOLO question then says 'You marked this command' as YOLO.

- [`command-agent-without-resume-unwarned.md`](command-agent-without-resume-unwarned.md) — The Command tab says
  declaring the agent type lets Farhelm 'track and resume it', but without also ticking Resume and writing a resume
  command the session can never be restarted, and nothing says so before Launch.

- [`restart-with-id-request-lacks-guidance.md`](restart-with-id-request-lacks-guidance.md) — When Farhelm has no saved
  conversation, Restart with asks for 'its ID or session file' but does not say where to find it, which of the two the
  agent takes, or that Replace with works without one.

- [`deleted-custom-agent-refusal-lacks-remedy.md`](deleted-custom-agent-refusal-lacks-remedy.md) — With a deleted custom
  agent selected, Launch answers 'The selected custom agent is no longer registered' and gives no next step, although
  the Command tab and the agent's own help do.

- [`opencode-provider-refused-without-remedy.md`](opencode-provider-refused-without-remedy.md) — Entering a model such
  as anthropic/claude-x for OpenCode is accepted by the form and refused at Launch with 'only the opencode provider is
  supported', without saying that a blank Model uses the user's own OpenCode setup.

- [`codex-profile-refused-without-alternative.md`](codex-profile-refused-without-alternative.md) — Farhelm refuses -p or
  --profile in Codex's Custom flags and says to remove it, but does not say how to use the profile's settings, and a
  declared custom command with a profile fails in Codex instead.

- [`conversation-id-folder-requirement-unsaid.md`](conversation-id-folder-requirement-unsaid.md) — Pasting a Claude
  conversation ID while another folder is selected starts a session that ends with 'no conversation found', and neither
  the field nor the docs say the folder has to match.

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

- [`restart-with-hides-command-mistake.md`](restart-with-hides-command-mistake.md) — Restart with answers a mistake in a
  command or resume command with only 'Correct the command before restarting'; New names the field and the exact problem
  (`launcher/request.rs:478`).

- [`saved-choice-refusal-names-neither.md`](saved-choice-refusal-names-neither.md) — Cloning a session whose effort its
  model no longer offers says 'The saved model or effort is no longer supported' and marks neither, while the form shows
  the old effort as an ordinary button (`launcher/request.rs:446`).

- [`yolo-stop-asking-hides-the-undo.md`](yolo-stop-asking-hides-the-undo.md) — 'Start, and don't ask again on this host'
  turns the YOLO question off for a host for good and doesn't say that this can be undone or where, unlike the app's
  other such answers (`launcher/view/yolo_question.rs:646`).

- [`browse-lists-hidden-folders-first.md`](browse-lists-hidden-folders-first.md) — Browse usually starts in the home
  folder, where it lists `.cache`, `.config`, `.ssh` and every other hidden folder first, each as a full path, so the
  user has to scroll past them to find a project.

- [`folder-field-never-completes-paths.md`](folder-field-never-completes-paths.md) — The Folder field opens a list that
  filters as the user types, but it knows only folders used before, so a new folder's whole path has to be typed from
  memory even though the product contract promises completion.

- [`stale-checkout-preview-refusal-confusing.md`](stale-checkout-preview-refusal-confusing.md) — If another launch takes
  the shown checkout folder first, Launch answers "the checkout preview is no longer current; obtain a new preview
  before resubmitting" and then a second instruction, although the launcher has already fetched the new folder.

- [`checkout-refusals-omit-path-and-setting.md`](checkout-refusals-omit-path-and-setting.md) — When a new checkout's
  folder is refused, the launcher says things like "choose another title", "the checkout root is not a directory" or
  only "Permission denied (os error 13)", without naming the folder, the Name field or the Checkout folder setting.

- [`relative-folder-refused-in-internal-words.md`](relative-folder-refused-in-internal-words.md) — Typing `projects/app`
  in Folder gives no warning, and Launch then answers "a relative path would resolve against the supervisor process, not
  the client" without saying to start with `/` or `~/` or marking the field.

- [`checkout-guide-misdescribes-repository-suggestions.md`](checkout-guide-misdescribes-repository-suggestions.md) — The
  guide says that suggestions include clones under the host's checkout folder, but Farhelm suggests only repositories
  launched from it before, so a user who points it at a folder full of clones sees none of them.

- [`setting-word-becomes-session-name.md`](setting-word-becomes-session-name.md) — Typing `approve`, `chat`, `custom` or
  an effort the agent lacks says 'Choose a harness first'; once an agent is chosen, the same word only offers to name
  the session (`launcher/search.rs:869`).

- [`agent-chosen-hides-other-agents-models.md`](agent-chosen-hides-other-agents-models.md) — With Codex chosen, typing
  `opus` in the launcher preselects 'Set session name: opus'; `claude opus` and `opus high` do the same with or without
  an agent (`launcher/search.rs:867`).

- [`search-empty-message-names-missing-control.md`](search-empty-message-names-missing-control.md) — `model:` with Grok
  or a shell, `effort:` with Cursor, OpenCode or Grok and `perms:yolo` on the Command tab say 'No ... matches', although
  the agent or tab has no such setting (`launcher/search.rs:968`).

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

- [`agent-search-misses-common-names.md`](agent-search-misses-common-names.md) — The launcher's search knows agents only
  by their short label, so `claude code`, `shell` and `terminal` preselect 'Set session name' and no agent is chosen
  (`launcher/search.rs:510`).

- [`unusable-recent-setups-look-usable.md`](unusable-recent-setups-look-usable.md) — The Recent list offers setups whose
  recipe or container host is gone, unmarked and named 'on host 7'; only taking one shows that it cannot launch
  (`launcher/recents.rs:178`).

- [`command-box-omits-name-label.md`](command-box-omits-name-label.md) — Typing `website` to name a session offers only
  a saved folder or recent setups if one contains the word; 'Set session name' is missing and the launcher never
  mentions `name:` (`launcher/search.rs:868`).

- [`recent-setup-details-cut-without-cue.md`](recent-setup-details-cut-without-cue.md) — Below a highlighted recent
  setup, long permission flags push the wrapper prefix out of a 140-pixel area; nothing shows that more is hidden or
  mentions Page Down (`launcher/view/search.rs:1298`).

- [`retired-container-setup-refusal-misleads.md`](retired-container-setup-refusal-misleads.md) — A recent setup from the
  retired container support looks usable, but choosing it answers 'Containerized sessions are retired and support Delete
  only', which is about sessions, not setups (`launcher/view/search.rs:487`).

- [`command-box-invites-fixed-fields.md`](command-box-invites-fixed-fields.md) — Restart with's box says 'type an agent,
  host, folder, model or name…' though all but the model are refused, and its hint says Enter 'launches' where it
  restarts (`launcher/view.rs:866`, `launcher/view/search.rs:773`).

## Notifications and feedback

- [`mute-does-not-mention-waiting-alerts.md`](mute-does-not-mention-waiting-alerts.md) — A session muted 'Until tomorrow
  morning' still plays its waiting sound and sends a phone alert when its agent asks something, and the menu does not
  say so.

- [`ntfy-setup-refusals-miss-the-slip.md`](ntfy-setup-refusals-miss-the-slip.md) — Small ntfy setup slips get unhelpful
  answers: a topic pasted with a trailing space is refused as if it had bad letters, and a server typed without https://
  gets "enter a valid server URL" with no mention of what is missing.

- [`blocked-alert-switch-asks-no-agent.md`](blocked-alert-switch-asks-no-agent.md) — Turning on the "Agent is blocked"
  phone alert usually sends nothing, because agents are told to report being blocked only by a second switch that is off
  by default; the form shows no warning about it.

- [`blocked-criteria-lose-line-breaks.md`](blocked-criteria-lose-line-breaks.md) — The box for "What counts as blocked"
  invites a list, but Save turns every line break into a space and shows the rules run together; neither that nor the
  1000-character limit is mentioned.

- [`no-attention-sign-outside-window.md`](no-attention-sign-outside-window.md) — With the computer muted and Farhelm
  behind another window, nothing shows that an agent is waiting: no Dock badge, attention request or title change, only
  a sound played once.

- [`refused-test-alert-shows-raw-reply.md`](refused-test-alert-shows-raw-reply.md) — When Send test is refused, the user
  reads up to 512 characters of the server's raw JSON or HTML, with line breaks shown as "<U+003C>U+000A>", and no hint
  to check the token or address.

- [`phone-alert-says-this-machine.md`](phone-alert-says-this-machine.md) — Phone alerts for sessions on the user's own
  computer read "<title> on this machine is waiting for you"; read on a phone that names no computer, and two computers
  sharing a topic cannot be told apart.

- [`ntfy-setup-omits-subscribing.md`](ntfy-setup-omits-subscribing.md) — A first-time ntfy user fills in the form, sees
  "Test alert sent" and gets nothing on the phone: that the ntfy app must be installed and subscribed to the topic is
  said only in a hover tooltip.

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

## Prompts and forms

- [`restored-prompt-caret-at-start.md`](restored-prompt-caret-at-start.md) — After a switch back to a half-written
  prompt, an Up recall or a take-back, the caret sits before the first letter, so what you type next lands in front of
  the text.

- [`up-in-wrapped-prompt-swaps-draft.md`](up-in-wrapped-prompt-swaps-draft.md) — In a prompt that wraps over several
  rows without line breaks, Up swaps the whole draft for an earlier prompt when the user only meant to move the caret up
  a row.

- [`unconfirmed-prompt-note-omits-up.md`](unconfirmed-prompt-note-omits-up.md) — After a dropped connection or a
  restart, the note beside a draft reads "Connection dropped before confirmation" and a quote, without saying the prompt
  may have run or that Up recalls it.

- [`too-long-refusal-names-no-limit.md`](too-long-refusal-names-no-limit.md) — Pasting a long log into an Antigravity
  (Farhelm) prompt gives "This prompt is too long to send. Shorten it and try again.", without the limit, the size, or
  the hint that it can go as a file.

- [`queued-prompt-shows-first-line-only.md`](queued-prompt-shows-first-line-only.md) — A multi-line prompt waiting for a
  directly integrated agent shrinks to its first line, with no mark that there is more and no way to open it.

- [`queued-prompt-take-back-undiscoverable.md`](queued-prompt-take-back-undiscoverable.md) — A queued prompt has no
  button, menu or hint for removing it; Escape does so, but only for the newest and only into an empty editor, and
  nothing on screen says it.

- [`returned-prompt-note-not-dismissible.md`](returned-prompt-note-not-dismissible.md) — An amber note such as "Rejected
  by the host (Up recalls it)" stays above the prompt editor until the next prompt is sent; the user can't close it
  after reading it.

- [`failed-attachment-talks-of-paths.md`](failed-attachment-talks-of-paths.md) — In an Antigravity (Farhelm) prompt, a
  failed upload ends with "not uploaded, and no path was inserted", though files there are attached and never inserted
  as paths.

- [`closed-session-file-refusal-unnamed.md`](closed-session-file-refusal-unnamed.md) — Dropping a file on a session
  whose agent has ended repeats the sentence already on screen and never says that the file was not attached.

- [`attachment-chip-click-removes-it.md`](attachment-chip-click-removes-it.md) — The whole label of an attached file is
  its remove button, with no undo, no preview and no way to read a long name, so users can't check which screenshot they
  attached.

- [`agent-command-descriptions-unreadable.md`](agent-command-descriptions-unreadable.md) — The slash menu cuts an agent
  command's name and description to about 40 characters, and hovering shows only "Send this command to the agent as a
  prompt", so users can't read what the command does.

- [`agent-command-argument-hint-dropped.md`](agent-command-argument-hint-dropped.md) — Farhelm drops an agent command's
  argument hint, so the menu shows it like any other and Enter sends the bare command at once, spending a turn on an
  incomplete request.

- [`prompt-strip-explains-nothing-on-hover.md`](prompt-strip-explains-nothing-on-hover.md) — On an Antigravity (Farhelm)
  session's prompt strip, nothing explains "exp", shows a cut model name in full or says that `/model` and `/effort`
  change the settings; hovering and clicking do nothing.

- [`refused-setting-reported-out-of-sight.md`](refused-setting-reported-out-of-sight.md) — Choosing a model or effort
  empties the editor as if it worked; if the host or agent refuses, the reason appears only at the end of the
  conversation, unseen by anyone who has scrolled up.

- [`effort-refusal-blames-agent-not-model.md`](effort-refusal-blames-agent-not-model.md) — When only the current model
  takes no effort, `/effort` answers "This agent doesn't have an effort setting.", which hides that another model would
  offer one.

- [`slash-menu-key-hint-never-shown.md`](slash-menu-key-hint-never-shown.md) — The line "Enter runs · Tab completes ·
  Esc closes" appears only while the agent reports no settings and nothing is queued, so the menu doesn't say that Enter
  runs a command at once.

- [`refused-setting-warning-shows-raw-ids.md`](refused-setting-warning-shows-raw-ids.md) — When an agent refuses a
  `/effort` or `/model` change, the warning names the setting and the choice by internal IDs such as `thought_level`,
  not by the words the menu used.

- [`permission-mode-shown-not-changeable.md`](permission-mode-shown-not-changeable.md) — An Antigravity (Farhelm)
  session shows Permissions beside Model and Effort, but unlike those it has no command to change it, and nothing says
  that Restart with is the way.

- [`undelivered-prompt-quote-escapes-apostrophes.md`](undelivered-prompt-quote-escapes-apostrophes.md) — The warning
  that names an undelivered prompt shows `don\'t` for "don't" and codes for some accents and joined emoji, so the only
  surviving piece of the prompt looks corrupted.

- [`form-hides-answer-limits.md`](form-hides-answer-limits.md) — An agent's question form knows the limits of an answer
  (date notation, number range, number of choices) but tells the user only after refusing one, and says
  `Select all that apply` when only two may be chosen.

- [`form-text-cannot-be-copied.md`](form-text-cannot-be-copied.md) — While an agent's question waits, none of its text
  can be selected or copied, so an address, path or command it asks about has to be retyped before the user can look it
  up.

- [`form-key-line-misstates-keys.md`](form-key-line-misstates-keys.md) — A question form's key line never says that Tab
  reaches the `Other` box or that Shift+Enter breaks a line, and with focus on a button it still offers Space as
  `Select`, although Space then presses that button.

- [`form-and-menu-overflow-unmarked.md`](form-and-menu-overflow-unmarked.md) — An agent's question form or command menu
  that is taller than its space is cut off with nothing to show that more follows, so options go unnoticed, and Enter
  can send a suggested option that was never in view.

- [`permission-request-text-cannot-be-copied.md`](permission-request-text-cannot-be-copied.md) — The text of a waiting
  permission request from an agent in the Farhelm interface can't be selected or copied, so a user who wants to check a
  command before allowing it has to retype it or allow it unchecked.

- [`cancelled-permission-notice-names-nothing.md`](cancelled-permission-notice-names-nothing.md) — When Farhelm cancels
  an agent's permission request by itself, for example for a very large change, the warning names neither the file or
  command nor a way to get the work done, and asking again ends the same way.

- [`form-text-reopens-with-caret-first.md`](form-text-reopens-with-caret-first.md) — Returning to a half-written answer
  in an agent's question form (Edit, Back, or Answer after Minimize) puts the caret at its start, so what the user types
  next lands in front of it.

- [`pasted-address-refused-for-space.md`](pasted-address-refused-for-space.md) — An agent's question refuses a correct
  email address, date or web address pasted with a space before or after it, saying only `Enter an email address`, and
  the space can't be seen.

- [`batch-form-steps-named-other.md`](batch-form-steps-named-other.md) — When Antigravity asks three questions at once,
  the step buttons and the final review list three entries named only `Other`, without saying which question each
  belongs to, or that a picked and a typed answer will both be sent.

- [`required-multi-choice-needs-pick.md`](required-multi-choice-needs-pick.md) — When an agent requires an answer to a
  pick-several question and none of the choices applies, the form says `This answer is required`, and the only way out
  is to pick something untrue or decline the whole form.

- [`unanswered-question-choices-unreadable.md`](unanswered-question-choices-unreadable.md) — Once an agent's question is
  declined, cancelled or taken back, its individual questions and choices can't be read anywhere, so a user who wants to
  answer in a prompt has to remember them.

## Requests and approvals

- [`approval-card-cannot-be-folded.md`](approval-card-cannot-be-folded.md) — An agent's approval card covers up to three
  quarters of the open session, or the dialog the user is typing in, and can't be folded or moved. To read why the agent
  asks, or to finish their own work, the user must answer first.

- [`reply-to-permission-waits-unexplained.md`](reply-to-permission-waits-unexplained.md) — A user who answers an agent's
  permission request in words sees the message marked only `queued` while the agent goes on waiting, and nothing says
  that it won't be read until an answer is chosen.

- [`approval-cards-name-local-host-differently.md`](approval-cards-name-local-host-differently.md) — Approval cards draw
  the helm's raw host name (`approvals/model.rs:180`, `approvals/region.rs:549`), so the local host reads "this machine"
  instead of "Local (this machine)" (R-TNNA4, R-Y12FT).

- [`approval-cards-use-internal-agent-names.md`](approval-cards-use-internal-agent-names.md) — Approval cards call
  agents 'antigravity-acp', 'grok' or 'custom' plus a registration ID, where the app says 'Antigravity (Farhelm)', 'Grok
  (old)' or the user's own name. The user can't be sure which agent they are allowing.

- [`take-over-advice-names-open-dialog.md`](take-over-advice-names-open-dialog.md) — If another Farhelm manages the host
  an agent asked to add, the dialog titled Add host says 'Add it yourself with Add host to take it over'. Pressing Add
  again only repeats that; nothing says to close it and start again.

- [`waiting-request-headers-look-identical.md`](waiting-request-headers-look-identical.md) — The list of other waiting
  requests shows only the kind of action and the host. Three requests from one machine read word for word the same, and
  the user must open each to learn which session asks and about what.

- [`approval-card-cannot-open-asker.md`](approval-card-cannot-open-asker.md) — An approval card names the asking session
  as plain text that can't be clicked, the session list doesn't mark it, and its copied ID finds nothing in the quick
  switcher. To see why an agent asks, the user must hunt for it by title.

## Sessions and window controls

- [`mac-window-forgets-second-display.md`](mac-window-forgets-second-display.md) — A Mac user who keeps Farhelm on a
  second monitor finds it on the primary display after every relaunch or update restart, often also shrunk to the
  default size.

- [`offline-host-refusal-names-number.md`](offline-host-refusal-names-number.md) — Restart, Replace, Rename or Delete of
  a session on an offline host fails with "host 3 is unreachable-reprobing, so this operation is refused and nothing was
  queued", an internal number and state the app shows nowhere else.

- [`queued-restarts-look-ignored.md`](queued-restarts-look-ignored.md) — After Restart/Replace on many sessions of one
  host, only the one being restarted shows progress. The others look untouched, their actions are greyed out, and a
  second press does nothing.

- [`logout-ended-sessions-give-no-cause.md`](logout-ended-sessions-give-no-cause.md) — On a Linux host that ends
  programs at logout, agents killed when the last login ended come back as "Exited" with a vague guess, so the user
  restarts them and loses them again.

- [`pushed-rename-moves-caret-in-rename-field.md`](pushed-rename-moves-caret-in-rename-field.md) — A rename pushed into
  an untouched Rename field moves the caret to its start (`session_list/rename.rs:439`, `drafts.rs:291`), so the next
  letters land there (R-W077Z, R-RBT5F; needs a small decision).

- [`unavailable-card-lowercases-farhelm.md`](unavailable-card-lowercases-farhelm.md) — `Notice::heading`
  (`session_pane/unavailable.rs:205`) lowers the whole cause, so the card says "host managed by another farhelm".

- [`waiting-limits-named-only-under-ntfy.md`](waiting-limits-named-only-under-ntfy.md) — The Session waiting sound
  promises a bell when a session waits, and the Waiting filter says 'No waiting sessions', but for Grok, OMP, Goose, Pi
  and custom agents Farhelm cannot tell; only the ntfy form says so.

- [`text-size-buttons-hide-limit.md`](text-size-buttons-hide-limit.md) — At the smallest (9) and largest (28) terminal
  text size the minus or plus button looks and explains itself as usual, but pressing it does nothing, so it seems
  stuck.

- [`mac-menu-lacks-settings.md`](mac-menu-lacks-settings.md) — A Mac user who presses Cmd+, or opens the app menu to
  find Settings finds nothing there; Check for Updates and Help are missing from the menu bar too, and Settings has no
  shortcut at all.

- [`full-screen-lost-at-relaunch.md`](full-screen-lost-at-relaunch.md) — A user who keeps Farhelm in full screen gets an
  ordinary window after every relaunch, including Restart to update, and has to enter full screen again.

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

- [`rail-notices-lack-date-and-session.md`](rail-notices-lack-date-and-session.md) — Most entries in the rail's
  notifications show no date, and a Delete's cleanup notice names only the host, so after some time away the user cannot
  tell which deleted session it is about.

- [`wide-sidebar-hides-terminal.md`](wide-sidebar-hides-terminal.md) — After the sidebar is widened on a big screen, a
  half-screen window leaves most of the terminal past its right edge, with no scrollbar or other sign that it can be
  scrolled sideways.

- [`text-fields-lack-right-click-menu.md`](text-fields-lack-right-click-menu.md) — Right-clicking any text field shows
  no Cut, Copy, Paste or Select All, so a mouse user who wants to paste a token or an address gets no response and may
  think pasting is blocked.

- [`click-hides-disabled-button-reason.md`](click-hides-disabled-button-reason.md) — Many greyed buttons explain
  themselves only in hover help, and a click removes that help until the pointer leaves and returns, so a user who tries
  the button gets no answer.

- [`interface-text-cannot-be-enlarged.md`](interface-text-cannot-be-enlarged.md) — Only terminal text can be enlarged;
  the session list, menus, dialogs and Settings stay at 11 to 14 pixels, so a user with weak eyesight must rescale the
  whole display.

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

- [`missing-checkout-restart-error-unnamed.md`](missing-checkout-restart-error-unnamed.md) — When a checkout's folder
  was renamed, deleted or is on an unplugged disk, Restart says only "No such file or directory (os error 2)" or
  "identity no longer matches (Missing)", without naming the folder.

- [`skipped-sessions-get-red-lines.md`](skipped-sessions-get-red-lines.md) — Pressing Resume or Suspend on a mixed
  selection leaves a red "skipped" line on every marked session that doesn't run in a sandbox or container, and the line
  can't be dismissed.

- [`running-mark-hides-restart-replace.md`](running-mark-hides-restart-replace.md) — After a reboot, one still-running
  session among the marked ones makes Restart/Replace disappear from the marked bar and menu, and nothing says why or
  which session is the cause.

- [`disabled-restart-replace-help-misleads.md`](disabled-restart-replace-help-misleads.md) — When marked sessions only
  need their container resumed, the disabled Restart/Replace says something is running or the host "isn't ready". In
  mixed selections it sends "retired" sessions to a command they don't have.

- [`bulk-delete-rows-end-mid-sentence.md`](bulk-delete-rows-end-mid-sentence.md) — In the question for deleting several
  sessions, each row ends in a colon with nothing after it. An ended session's row says only "Delete anyway:", so the
  text looks cut off and doesn't say what happens.

- [`suspend-skip-reason-hides-already-suspended.md`](suspend-skip-reason-hides-already-suspended.md) — When a marked
  sandbox is already suspended, bulk Suspend lists it as skipped because the action "is unavailable in the host's
  current state", without saying that the sandbox is already suspended.

- [`marked-menu-mixes-marked-and-selected.md`](marked-menu-mixes-marked-and-selected.md) — In the menu for marked
  sessions, one item says "selected sessions" where all others say "marked", so it may seem to mean the open session.
  The heading, "Session metadata", is an internal term.

- [`replace-refusal-uses-unexplained-terms.md`](replace-refusal-uses-unexplained-terms.md) — When Restart/Replace on
  marked sessions can't tell whether one can resume, the error speaks of "conversation reports" and a "Resume link",
  terms the app never explains, and doesn't say what to do.

- [`pin-to-top-stays-inside-group.md`](pin-to-top-stays-inside-group.md) — Pin to top says it keeps the session above
  unpinned ones, but a session in a group moves only to the top of that group, below other groups' unpinned sessions and
  out of sight when the group is collapsed.

- [`menu-group-changes-look-ignored.md`](menu-group-changes-look-ignored.md) — When Move to group or Ungroup is chosen
  with the pointer over the list, the rows stay in their old place for 5 seconds or until the pointer leaves, with no
  message, so the command looks failed. An ungrouped heading stays but ignores clicks.

- [`drag-handle-without-any-destination.md`](drag-handle-without-any-destination.md) — With no groups, every session
  still has a handle that says it moves the session into or out of a group. The row lifts, no destination appears and
  the drop does nothing, with no word on how to make a group.

- [`marked-drag-offers-pointless-destination.md`](marked-drag-offers-pointless-destination.md) — With two pins marked,
  dragging one no longer reorders: a whole area lights up, and letting go does nothing. Marked ungrouped sessions are
  even offered a strip to remove them from a group they are not in.

- [`launch-under-filter-hides-new-session.md`](launch-under-filter-hides-new-session.md) — With the list filtered to
  Waiting or to one host, a newly launched or cloned session is missing from the sidebar and nothing says the filter
  hides it. If it did not open, only a four-second pill mentions it.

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

- [`details-bar-omits-unknown-exit-code.md`](details-bar-omits-unknown-exit-code.md) — When an agent was killed, the
  open session's bottom bar says only "Exited", without the "(code unknown)" its row shows, beside an age that looks
  like the time it ended.

- [`narrow-window-clips-session-toolbar.md`](narrow-window-clips-session-toolbar.md) — At the smallest window size
  Farhelm allows, the right end of an open session's toolbar, Delete first, is cut off, and with a tunnel open the
  terminal tabs disappear at 900 pixels.

- [`session-card-names-absent-controls.md`](session-card-names-absent-controls.md) — For a duplicate, changed,
  disconnected or otherwise-managed host, the session's card tells the user to choose a control that is not on the card
  and gives no way to reach it.

- [`unreachable-card-offers-no-retry.md`](unreachable-card-offers-no-retry.md) — A user who has just fixed the network
  can only wait at the session's card, for up to 45 seconds plus the connection time; the card has no Retry and doesn't
  say when the next try is.

- [`menu-items-greyed-without-reason.md`](menu-items-greyed-without-reason.md) — While a session is held (a request in
  flight, an unanswered question, a sandbox changing state or one that failed to delete), Rename, Mark read, Pin, Mute
  and Move to group are greyed with their ordinary help. A muted session's bell still says Unmute and ignores the click.

- [`command-menu-names-env-variable.md`](command-menu-names-env-variable.md) — A session launched from a command such as
  `PORT=3000 npm run dev` is described as "PORT=3000" in its menu header, the quick switcher's help, Rename and the
  hover card. A quoted path with a space shows only a fragment.

- [`cancelled-rename-leaves-unlabelled-error.md`](cancelled-rename-leaves-unlabelled-error.md) — When a rename is
  refused and the user closes the dialog, the refusal stays in red on the session's row and across the top of the open
  session, without saying it was about a rename, until another action on that session starts.

- [`rename-shortcut-silently-refused.md`](rename-shortcut-silently-refused.md) — Pressing the Rename shortcut does
  nothing and says nothing while the open session has a slow request pending, an unanswered question, or a sandbox that
  is suspending or failed to delete.

- [`rename-paste-hides-line-break.md`](rename-paste-hides-line-break.md) — Pasting a title copied with its line ending
  leaves the Rename field looking empty, and saving is refused with "title must not contain control characters", which
  does not tell the user that an invisible line break is the cause.

- [`unreachable-host-rows-name-supervisor.md`](unreachable-host-rows-name-supervisor.md) — When a host is off or the
  network is down, its sessions say "Waiting for supervisor", an internal term that names the wrong culprit, while Hosts
  says "Unreachable, retrying" for the same host. A normal first connection reads the same.

- [`killed-agent-says-code-unknown.md`](killed-agent-says-code-unknown.md) — An agent killed for memory, crashed or
  ended by Stop's own signal is listed as "Exited (code unknown)", as if Farhelm had lost track, while its terminal says
  "Process ended by signal 9". Neither place explains the signal in words.

- [`mark-unread-invisible-on-running-session.md`](mark-unread-invisible-on-running-session.md) — Choosing Mark unread on
  a running or waiting session, or clicking its dot, changes nothing on screen, so it looks broken. Mark read likewise
  offers to clear an unread indicator that is not shown.

- [`hover-card-omits-failure-reason.md`](hover-card-omits-failure-reason.md) — The session hover card says only "Error"
  for a failed session and "Running" for one whose host is unreachable or suspended. In compact view the reason is only
  in the hover of a tiny icon, which the keyboard cannot reach.

- [`unclassified-word-explains-nothing.md`](unclassified-word-explains-nothing.md) — "Unclassified" marks both an old
  session whose permission mode was never recorded and a muted session whose status is not known yet. Neither hover says
  what is unknown, and the first calls a Claude session a "Command".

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

- [`cleanup-failures-speak-in-internals.md`](cleanup-failures-speak-in-internals.md) — When Farhelm cannot confirm that
  a session's processes are gone, Stop, Restart and tab close show text about cgroup scopes and process-tree sweeps. It
  does not say whether the agent ended or that trying again within a minute must fail.

- [`not-archived-notice-avoids-word-trash.md`](not-archived-notice-avoids-word-trash.md) — When a deleted session's
  checkout cannot go to the trash, the notice says it "was not archived", gives internal reasons, and does not say that
  Trash will not list it and that the user has to remove it. In a sandbox no trash was offered at all.

- [`delete-notice-omits-host-or-session.md`](delete-notice-omits-host-or-session.md) — After a Delete, the notice about
  a checkout left behind or a container still running names no host and no session, and the row is gone by then. The
  bell's version names the host but not the session.

- [`shell-session-refusals-say-agent.md`](shell-session-refusals-say-agent.md) — The app asks "Stop the shell?" for a
  Bash or Zsh session, but refusals of Stop and Delete and Stop's notice answer about "this session's agent", which the
  session does not have.

## Settings and configuration transfer

- [`refused-settings-save-shows-no-reason.md`](refused-settings-save-shows-no-reason.md) — Turning on ntfy alerts
  without a topic and pressing Save looks like nothing happened: the refusal is drawn at the bottom of the long
  Notifications page and the page does not scroll to it. Other Settings pages do the same.

- [`export-result-below-fold.md`](export-result-below-fold.md) — After Export configuration, progress, success and
  failure are drawn at the very bottom of the page under the separate Import card and are never scrolled to, so a failed
  export can look as if nothing happened.

- [`import-blockers-hard-to-act-on.md`](import-blockers-hard-to-act-on.md) — When sandboxes, containers or recipes block
  an import, the question doesn't say where to delete them, uses names the Hosts panel doesn't show, and must be
  cancelled first, after which the list is gone.

- [`transfer-storage-failure-hides-cause.md`](transfer-storage-failure-hides-cause.md) — If Farhelm's own folder can't
  take the working copy, as on a full disk, export gives no cause, choosing a file to import blames the file, and a
  confirmed import says settings may have been replaced when nothing was touched.

- [`welcome-omits-configuration-import.md`](welcome-omits-configuration-import.md) — On a new computer neither Welcome
  nor the install pages mention Import configuration, and the docs passage about moving to a new Mac says to add each
  host again, so users re-enter everything by hand.

- [`switch-save-hides-reason.md`](switch-save-hides-reason.md) — When a Settings switch, the color theme, the web link
  choice or the auto-suspend picker fails to save, the user reads only "Could not save ... Try again."; the reason
  Farhelm was given is dropped, so a lasting cause such as a full disk looks like a glitch.

- [`unread-switch-offers-no-retry.md`](unread-switch-offers-no-retry.md) — If the first read of an agent trust, hook
  setup or "Keep a checkout ready" switch fails, it stays disabled over "Could not load or save ..." with no Retry; only
  closing and reopening Settings reads it again, and nothing says so.

- [`settings-close-waits-silently.md`](settings-close-waits-silently.md) — Pressing Close or Escape in Settings while a
  save or test is out changes nothing on screen, for up to 20 seconds with a slow service or host; the next click or key
  then silently cancels the close, so Settings stays open.

- [`settings-hosts-page-misdirects.md`](settings-hosts-page-misdirects.md) — Settings has a page called Hosts with no
  hosts and no word about where they are; the recipe editor beside it says "Delete that host in Hosts first", so a user
  opens that page and finds nothing to delete.

- [`settings-fields-ignore-enter.md`](settings-fields-ignore-enter.md) — Pressing Enter after typing a checkout folder,
  pasting a token or key, or filling a custom agent's fields in Settings does nothing and says nothing, although Enter
  saves a host's name in Host settings and submits Add host.

- [`custom-command-refusal-misleads.md`](custom-command-refusal-misleads.md) — Registering a custom agent as "my-agent
  --fast", or by an absolute path with a space in it, is refused with "use a program name on PATH, an absolute path, or
  a path beginning with ~/"; nothing says that arguments and spaces are not allowed.

- [`custom-agent-page-lacks-docs-link.md`](custom-agent-page-lacks-docs-link.md) — The custom agent page asks users to
  implement a resume flag and a reporting command and to "check the custom agents docs for updates", but offers no link,
  so they must find the right page on the website themselves.

- [`search-result-opens-page-top.md`](search-result-opens-page-top.md) — Choosing "Grace period", "Priority" or "GitHub
  tokens" in Settings search opens its page at the top, with the setting further down and unmarked, while neighboring
  results jump to theirs; with a credential editor open, that editor covers the result.

- [`file-types-error-names-field.md`](file-types-error-names-field.md) — A mistake in "File types to open with
  Cmd-click", such as tar.gz or spaces instead of commas, is answered with "open_extensions entry ... must use letters,
  digits, +, - or _ and no inner dot": an unknown name, and no hint to use commas.

- [`file-types-default-not-restorable.md`](file-types-default-not-restorable.md) — After changing which file types open
  on Cmd-click, the user cannot get the original list back: Settings has no reset and does not show the default, and
  clearing the field turns opening off for every type.

- [`settings-search-denies-other-controls.md`](settings-search-denies-other-controls.md) — Searching Settings for
  "font", "zoom" or "keyboard shortcuts" answers "No matches" and suggests other words, although Farhelm has these
  controls elsewhere, so the user concludes that they do not exist.

- [`added-form-rows-start-unfocused.md`](added-form-rows-start-unfocused.md) — After Add tunnel in Host settings or a
  recipe, or New recipe in Settings, typing goes nowhere because focus is not in the new form's first field, while New
  credential starts in its name.

## Terminal and shell tabs

- [`terminal-forgets-reading-place.md`](terminal-forgets-reading-place.md) — Someone scrolled far back in a terminal is
  thrown to the newest output, and loses the selection, when they enlarge the text, resize the window, reconnect, or
  click to another session and back.

- [`trackpad-crawls-in-mouse-programs.md`](trackpad-crawls-in-mouse-programs.md) — In a program that takes the mouse, a
  trackpad sends one scroll step for about three rows of finger travel and never more than one per event, so Claude
  Code's conversation probably crawls.

- [`scrolled-terminal-hides-new-output.md`](scrolled-terminal-hides-new-output.md) — While a terminal is scrolled back,
  nothing says that it shows old output or that more has arrived, and no key or button jumps to the end, so a working
  agent can look frozen.

- [`cursor-invisible-on-light-background.md`](cursor-invisible-on-light-background.md) — The terminal cursor is always
  white, so in a program that paints a light background a bar, underline or unfocused cursor cannot be seen, and the
  user cannot tell where typing will land.

- [`stall-notice-blames-terminal.md`](stall-notice-blames-terminal.md) — When Farhelm's own view falls too far behind,
  the red line says `Detached: terminal stopped consuming output (stalled)`. It reads as a hung agent and never says
  that the session is still running.

- [`loading-history-joined-without-gap.md`](loading-history-joined-without-gap.md) — After a resize on a slow
  connection, or a first load that was cut off, scrolling up shows output from hours ago joined to the current screen.
  The lines between are missing, and nothing says they are loading.

- [`terminal-history-has-no-search.md`](terminal-history-has-no-search.md) — A terminal keeps at least 10,000 lines, but
  there is no way to search them. The usual Find shortcut does nothing, so finding an earlier error means scrolling and
  reading.

- [`signal-exit-line-unexplained.md`](signal-exit-line-unexplained.md) — After Stop, or when the system kills an agent
  for memory, the terminal says only `Process ended by signal 15` or `9`. It never says that the user stopped it or what
  the number means.

- [`prompt-icons-cut-off.md`](prompt-icons-cut-off.md) — Folder, home, clock and git icons in shell prompts and file
  listings lose up to two fifths of their width in Farhelm, because its font draws them wider than one cell and the
  terminal clips them.

- [`reconnect-press-shows-no-progress.md`](reconnect-press-shows-no-progress.md) — Pressing Reconnect on a detached
  terminal removes the red notice at once. The old screen then looks connected, but everything typed is dropped until
  the reattach finishes, and nothing says it is still connecting.

- [`thin-bars-vanish-small-text.md`](thin-bars-vanish-small-text.md) — On a non-Retina monitor with terminal text at 12
  points or smaller, one-eighth-wide block characters are not drawn in some columns, so thin borders and meters show
  gaps.

- [`bright-black-text-low-contrast.md`](bright-black-text-low-contrast.md) — Text that programs print in ANSI bright
  black, such as shell suggestions and comments, is gray on dark gray at about 2.4 to 1 in every terminal, and no
  setting changes the colors or raises the contrast.

- [`linux-terminal-lacks-copy-key.md`](linux-terminal-lacks-copy-key.md) — On Linux, Ctrl+Shift+C over selected terminal
  text does nothing, so text whose automatic copy was since replaced cannot be copied again by key, though the same key
  copies in a directly integrated agent (`actions.rs:1382`).

- [`bracketed-file-paths-never-link.md`](bracketed-file-paths-never-link.md) — Printed paths containing brackets or
  parentheses, such as app/[id]/page.tsx in web projects or report(1).pdf, are split at them, so the file never becomes
  a link and nothing says why.

- [`path-touching-text-never-links.md`](path-touching-text-never-links.md) — A printed path that touches an option name,
  a table border or a diff's a/ or b/ prefix is looked up with that text included, so it silently never becomes a link.

- [`path-with-line-range-never-links.md`](path-with-line-range-never-links.md) — Agents' file references with a line
  range (src/main.rs:12-20) or a GitHub-style suffix (#L12) never become links, although src/main.rs:12 does, and
  nothing says why.

- [`terminal-link-address-cannot-be-copied.md`](terminal-link-address-cannot-be-copied.md) — When a terminal hyperlink
  shows a word such as docs or #123, its real address appears only in a hover that can't be selected, so the user must
  open the link to copy it.

- [`double-click-word-takes-punctuation.md`](double-click-word-takes-punctuation.md) — Double-clicking a name in a
  terminal also copies a full stop, colon, semicolon or table border that follows it, so a pasted branch or file name
  fails.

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

- [`failed-tab-close-names-internal-id.md`](failed-tab-close-names-internal-id.md) — When a terminal tab cannot be
  closed, by its button or by Stop, the message names it by an internal ID instead of Terminal 2, gives no next step,
  and stays with no way to dismiss it.

- [`failed-new-terminal-message-unclear.md`](failed-new-terminal-message-unclear.md) — A failed New terminal quotes the
  session's internal ID, repeats itself, speaks of an "agent terminal host" and often gives no next step.

## Tunnels

- [`tunnel-list-cannot-open-or-copy.md`](tunnel-list-cannot-open-or-copy.md) — The list of a session's open tunnels
  offers only Close, so a user who closed the browser tab must find the printed link again or type the address by hand.

- [`tunnel-carries-one-port-unsaid.md`](tunnel-carries-one-port-unsaid.md) — A remote web app opened through a tunnel
  appears, but calls to its API on another localhost port, or to its original address, reach the user's own Mac and fail
  with no explanation.

- [`failed-tunnel-open-names-no-link.md`](failed-tunnel-open-names-no-link.md) — When a remote localhost link cannot be
  opened through a tunnel, the red message gives only a reason such as 'the helm is shutting down' and names neither the
  link nor what failed.

- [`tunnel-retry-seconds-never-count-down.md`](tunnel-retry-seconds-never-count-down.md) — Hosts says 'Tunnels failed
  (retrying in 30s)' and the number stays the same until the next failure, so a user who fixed the cause cannot tell
  when Farhelm tries again.

- [`tunnel-save-error-names-no-row.md`](tunnel-save-error-names-no-row.md) — With several tunnels, one empty or mistyped
  port makes Save answer only 'Tunnel ports must be from 1 to 65535', with no row or field named or marked, even when
  the box is just empty.

- [`tunnel-limit-greys-add-button.md`](tunnel-limit-greys-add-button.md) — In a host's settings the Add tunnel button is
  disabled after 32 tunnels, and neither the page nor the button's help says that there is a limit.

- [`tunnel-row-boxes-lose-their-labels.md`](tunnel-row-boxes-lose-their-labels.md) — A tunnel row's three boxes are
  named only by grey hints that vanish once filled, and 'Host' in Host settings means a machine on the user's side, so
  '8080 → localhost : 3000' is easily misread.
