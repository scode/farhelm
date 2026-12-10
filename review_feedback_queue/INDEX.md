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

- [`trailing-claude-trust-survives-archive-on-older-supervisors.md`](trailing-claude-trust-survives-archive-on-older-supervisors.md)
  — With an updated helm and a not-yet-updated supervisor, Claude trust added on a fresh managed checkout's first launch
  is never recorded for removal, so it outlives archive and a later checkout at the reused `repo-N` path (possibly
  another owner's same-named repository) starts trusted.

- [`trailing-agent-trust-switch-acts-on-unshown-state.md`](trailing-agent-trust-switch-acts-on-unshown-state.md) — After
  the helm refuses an agent trust save, a Space press in the moment before the reverted switch is drawn can turn
  workspace trust on against the state the user saw; be7cfc065c bound only the hook switch to its shown state.

- [`trailing-bulk-replace-before-first-report-drained.md`](trailing-bulk-replace-before-first-report-drained.md) — A
  marked-bar Restart/Replace pressed within about a second (up to two with the report watcher off) of an agent's first
  report and exit, or reaching a queued row hidden from the list, starts over a session that could have resumed; bucket
  uncertain, the sub-second rule (R-5NHH8) may cover part.

- [`trailing-delete-guard-ends-unseen-tab.md`](trailing-delete-guard-ends-unseen-tab.md) — Deleting (or Replacing) a
  session whose row shows a running agent and no shell tabs authorizes ending everything, so a tab opened after the row
  was drawn is ended unasked, with or without the Delete question; R-MSEN9 says such a Delete should be refused.

- [`trailing-upgrade-leaves-claude-oauth-token-on-host.md`](trailing-upgrade-leaves-claude-oauth-token-on-host.md) —
  After the upgrade that removed subscription logins, the Claude OAuth token Farhelm delivered can stay on a host and
  keep reaching new Claude launches: a delivery whose success was never recorded is never rewritten, and a legacy
  settings.json cleanup that keeps failing leaves it too.

- [`trailing-podman-trust-stance-widened-to-all-hosts.md`](trailing-podman-trust-stance-widened-to-all-hosts.md) — The
  migrated R-4H1R8 adds "This stance applies beyond Podman", so the spec now accepts product-wide that a hostile account
  on a wrongly reached host may read what Farhelm sends it, credentials included; the old spec accepted that only for
  Podman's cheap identity checks.

- [`trailing-launch-spec-summary-denies-bearer-token.md`](trailing-launch-spec-summary-denies-bearer-token.md) — The
  supervisor launch spec's summary (R-1N0VC) says the per-launch spec file carries no bearer, but every such file holds
  the session's own token (R-SSCZG), so a reader could treat those files as harmless to print or copy.

- [`trailing-refused-destructive-answer-enter-resends.md`](trailing-refused-destructive-answer-enter-resends.md) — When
  a destructive question's request (Delete sandbox, container deletion, host Remove) is refused after the user tried to
  back out with Escape, Close or a backdrop click, focus stays on the re-armed answer and the next Enter resends the
  request; R-VMEW7's Why says the opposite and no rule accepts the resend.

- [`trailing-mac-uninstall-mount-guard-off-when-mount-fails.md`](trailing-mac-uninstall-mount-guard-off-when-mount-fails.md)
  — On a Mac, if `mount` fails during uninstall the mount guard reports no mounts and the lib directory is removed
  without the nested-mount check; R-KKKEH's summary names only the ambiguous-name gap, and nothing accepts the
  failed-read case, which Linux refuses (R-2JS9V).

- [`trailing-reused-ssh-master-port-forwards-reason-unstated.md`](trailing-reused-ssh-master-port-forwards-reason-unstated.md)
  — Right after an upgrade, a helm reopened within a minute can reuse the old build's shared ssh connection, whose port
  forwards keep working until it closes; R-X13TX accepts this but gives no reason (the reason lives only in ssh.rs
  docs).

- [`trailing-ssh-creds-adopt-races-save.md`](trailing-ssh-creds-adopt-races-save.md) — Adopting a new SSH host identity
  does not take the host write lock, so an overlapping credential save can corrupt the adopted host's snapshot or
  deliver pre-adoption credentials to the new machine (bucket uncertain).

- [`trailing-ssh-creds-save-not-full-sync.md`](trailing-ssh-creds-save-not-full-sync.md) — Revoking or changing
  credentials assigned to an ordinary SSH host commits under WAL/NORMAL instead of FULL sync, so power loss can restore
  and re-deliver a revoked credential (bucket uncertain).

- [`trailing-ssh-creds-reconnect-false-sent.md`](trailing-ssh-creds-reconnect-false-sent.md) — When an SSH host
  disconnects during Save credentials and immediately reconnects with a failed delivery, Host settings can report
  'Credentials saved and sent to this host' even though delivery failed (bucket uncertain).

- [`trailing-ssh-creds-takeover-settle-not-retried.md`](trailing-ssh-creds-takeover-settle-not-retried.md) — A failed or
  timed-out take-over credential settlement clears its pending flag so later reconnects never retry it, and on managed
  hosts leaves stale credentials with no host warning (local-host first-attempt best effort is covered by
  R-QXX9C/R-VFXDK).

- [`trailing-ssh-creds-replaced-lease-reports-sent.md`](trailing-ssh-creds-replaced-lease-reports-sent.md) — When a
  credential save or replacement on an older host lease gets Replaced while a newer lease is live, Farhelm reports no
  failure or warning even though the newer lease has not delivered and may be cancelled before doing so.

- [`trailing-acp-approval-cards-hide-conversation.md`](trailing-acp-approval-cards-hide-conversation.md) — Agent
  approval cards for Antigravity (ACP) named-conversation starts omit the conversation ID, looking identical to a fresh
  session while opening and continuing the existing conversation on Allow (borderline `highest`/`high`).

- [`trailing-acp-approval-cards-hide-restart-command.md`](trailing-acp-approval-cards-hide-restart-command.md) —
  Antigravity (ACP) Launch and Restart approval cards show 'resume command: none', and Restart cards hide the actual
  command, wrapper prefix, and permission flags that will run (borderline `highest`/`high`).

- [`trailing-direct-agent-mode-update-bypasses-guarded.md`](trailing-direct-agent-mode-update-bypasses-guarded.md) — A
  mode update emitted during a Guarded direct-agent session's startup or Restart can let the initial prompt run
  unguarded or falsely latch YOLO (bucket uncertain; real `agy acp` emission timing unverified).

- [`trailing-direct-agent-ask-bar-truncation-and-update-loss.md`](trailing-direct-agent-ask-bar-truncation-and-update-loss.md)
  — Direct-agent permission requests truncate titles past 1,024 bytes and drop updated tool-call diffs, content, or
  paths carried on the permission request (and snapshots can trim referenced tool calls), hiding part of what the user
  approves.

- [`trailing-direct-agent-unbounded-intents-brick-checkpoint.md`](trailing-direct-agent-unbounded-intents-brick-checkpoint.md)
  — A burst of over 4,096 unhandled agent requests can produce a checkpoint that Farhelm later refuses to read on
  reconnect or supervisor restart, stranding the session so it can only be deleted (borderline `highest`/`high`).

- [`trailing-direct-agent-reload-skips-launch-records.md`](trailing-direct-agent-reload-skips-launch-records.md) —
  Supervisor reload never checks agent-host launch records when the stored host address is empty, stranding live
  direct-agent hosts across crashes, keyed retries, or ambiguous restarts until a later Restart kills them (borderline
  `highest`/`high`).

- [`trailing-direct-agent-reload-skips-agents-dir-check.md`](trailing-direct-agent-reload-skips-agents-dir-check.md) —
  Direct-agent reload and startup cleanup connect to sockets under `<state dir>/agents` without checking that the
  directory is private (0700), user-owned, and not a symlink, bypassing R-9Q4QD (bucket uncertain).

- [`trailing-direct-agent-delete-skips-recorded-hosts.md`](trailing-direct-agent-delete-skips-recorded-hosts.md) —
  Delete preflight and consent guards skip agent-host launch records, letting a guarded Delete kill a live leftover
  direct agent unasked and letting a Delete that must refuse on a bad record destroy tabs, uploads, and processes first.

- [`trailing-direct-agent-missing-child-sweep-root.md`](trailing-direct-agent-missing-child-sweep-root.md) — Stop,
  Restart, and Delete pass no child process-tree sweep root for directly integrated agents, letting env-scrubbed,
  SIP-masked, or SIGHUP-ignoring descendants survive on unscoped hosts and race a Restart (borderline `highest`/`high`).

- [`trailing-direct-agent-restart-skips-current-gen-settle.md`](trailing-direct-agent-restart-skips-current-gen-settle.md)
  — When a direct-agent session has no live runtime in memory, Restart skips settling the current generation's launch
  record, leaving its starter unfenced and host running alongside the new agent (borderline `highest`/`high`).

- [`trailing-direct-agent-restart-drops-consent-recheck.md`](trailing-direct-agent-restart-drops-consent-recheck.md) —
  Direct-agent Restart closes the runtime before settling earlier launch records and omits the post-settle working-agent
  consent recheck, so an agent that started working in the window can be killed without consent (borderline
  `highest`/`high`).

- [`trailing-direct-agent-restart-reply-drops-open-tabs.md`](trailing-direct-agent-restart-reply-drops-open-tabs.md) —
  Direct-agent Restart returns stale session info with an empty tab list, hiding live open shell tabs until the next
  full list refresh and letting an immediate Delete close them without open-tab confirmation.

- [`trailing-direct-agent-restart-delete-race-skips-sweep.md`](trailing-direct-agent-restart-delete-race-skips-sweep.md)
  — When direct-agent Restart observes the session deleted at confirmation time, it skips sweeping the new process tree,
  recording pending scope cleanup, ending the old host, and removing the unconsumed launch spec (borderline
  `highest`/`high`).

- [`trailing-direct-agent-attachment-enter-approves-ask.md`](trailing-direct-agent-attachment-enter-approves-ask.md) —
  With a direct-agent permission request open, pressing Enter (or single-key ask shortcuts) when the prompt editor holds
  only attached files answers the permission request instead of sending the attachment (borderline `highest`/`high`).

- [`trailing-direct-agent-held-key-approves-ask.md`](trailing-direct-agent-held-key-approves-ask.md) — Direct-agent
  keyboard handling ignores `event.is_held`, allowing a held auto-repeating shortcut key to approve a pending permission
  request as soon as the 400 ms ask guard elapses (borderline `highest`/`high`).

- [`trailing-direct-agent-ask-bar-stale-rendered-ask.md`](trailing-direct-agent-ask-bar-stale-rendered-ask.md) — The
  direct-agent ask bar neither re-arms its 400 ms safety guard when tool-call details mutate nor reconciles cached
  shortcut bindings when options reorder under the same request ID (and its R-N40W8 tests miss reordered options).

- [`trailing-direct-agent-markdown-link-spoofing.md`](trailing-direct-agent-markdown-link-spoofing.md) — Per-span
  markdown link detection in direct-agent transcripts allows pixel-identical URL spoofing with zero hover disclosure and
  bypasses adjacent-escape link suppression (R-Z6HX9 / R-TVR0D).

- [`trailing-direct-agent-remote-loopback-opens-undisclosed.md`](trailing-direct-agent-remote-loopback-opens-undisclosed.md)
  — On macOS, clicking a remote direct agent's loopback URL before the background tunnels fetch completes (or after it
  fails) opens local `localhost` without the required R-99F5K hover disclosure (borderline `highest`/`high`).

- [`trailing-direct-agent-multiline-tool-title-truncated.md`](trailing-direct-agent-multiline-tool-title-truncated.md) —
  Multi-line tool titles in direct-agent transcripts silently drop lines 2..N even in open drawers, and the permission
  ask bar omits the referenced tool call's title when the permission request does not repeat it.

- [`trailing-direct-agent-trim-evicts-pending-ask-tool.md`](trailing-direct-agent-trim-evicts-pending-ask-tool.md) —
  Direct-agent transcript trimming can evict a tool call still referenced by a pending permission request, stripping its
  diff, command, or path details from the ask bar while leaving it approvable.

- [`trailing-acp-gui-ignores-screen-yolo-latch.md`](trailing-acp-gui-ignores-screen-yolo-latch.md) — The desktop app
  ignores the supervisor's `screen_yolo` latch for Antigravity (ACP), leaving a green Guarded shield on rows and on
  prompt approval cards targeting an escalated session (borderline `highest`/`high`).

- [`trailing-direct-agent-error-row-missing-ended-guard.md`](trailing-direct-agent-error-row-missing-ended-guard.md) —
  Stop, Delete, and Replace on a direct-agent Error row omit the agent-ended guard (R-9BG71), so a newly restarted agent
  can be killed unasked; module rule R-5939G names Stop only and cannot waive the product rule.

## High priority: material UX degradation

- [`trailing-recent-setup-wrapper-prefix-elided.md`](trailing-recent-setup-wrapper-prefix-elided.md) — Two Recent setups
  that differ only in the cut-off part of their wrapper prefix (for example a sandboxing wrapper) look identical to a
  keyboard user, so Enter can launch through an unintended wrapper.

- [`trailing-grok-resume-after-custom-double-dash.md`](trailing-grok-resume-after-custom-double-dash.md) — For a Grok
  session whose Custom permission words end in `-- <words>`, Restart and named starts place `--resume <id>` after the
  tail, so Grok reads it as prompt text and starts a fresh conversation instead of resuming.

- [`trailing-custom-agent-footer-press-across-pages.md`](trailing-custom-agent-footer-press-across-pages.md) — In
  Settings, a press on one custom agent's Save or Discard, released after the keyboard switched to another agent's page,
  saves or discards that other agent's draft.

- [`trailing-owed-hint-try-send-starved.md`](trailing-owed-hint-try-send-starved.md) — Over a slow link kept full by a
  busy terminal, the supervisor's 'sessions changed' hint never wins a queue slot, so the host's session list in the
  helm can lag by up to the 30-second poll.

- [`trailing-activity-hold-marks-watched-unseen.md`](trailing-activity-hold-marks-watched-unseen.md) — Watching a
  working agent finish and switching away before it is recognized idle now leaves its row with the blue new-output dot,
  although the user saw every line.

- [`trailing-close-wait-reason-scrolled-off.md`](trailing-close-wait-reason-scrolled-off.md) — When Settings stays open
  because a close met a refused save or missed hosts, the page it shows can scroll to the top or bottom, leaving the
  reason off-screen, so Close seems to do nothing.

- [`trailing-uninstall-stop-kills-hosts-summary-says-never.md`](trailing-uninstall-stop-kills-hosts-summary-says-never.md)
  — R-VN3V4's summary says restarting or stopping the supervisor never kills terminal hosts and their sessions, but
  uninstall's own stop kills them by design (R-69HF6, R-VFTYR, R-W9YGA); only the detail says so.

- [`trailing-provisioning-run-cap-blocks-other-hosts.md`](trailing-provisioning-run-cap-blocks-other-hosts.md) — The
  helm admits at most four provisioning runs fleet-wide (Setup, Update, Uninstall and new environment session launches),
  so with four hosts updating, another host's Update or a new sandbox or container session waits, against R-AHFM9.

- [`trailing-direct-agent-unbounded-error-breaks-listing.md`](trailing-direct-agent-unbounded-error-breaks-listing.md) —
  Unbounded direct-agent initialize or session-open error messages can push the supervisor's session-list reply past the
  8 MiB frame limit and break listing every session on that host.

- [`trailing-direct-agent-end-turn-starts-queued-on-dead.md`](trailing-direct-agent-end-turn-starts-queued-on-dead.md) —
  When a direct agent exits or is stopped mid-turn with a prompt queued, `AcpDriver::on_end` pops the queued prompt and
  starts a phantom active turn on the dead session.

- [`trailing-direct-agent-turn-end-strands-pending-ask.md`](trailing-direct-agent-turn-end-strands-pending-ask.md) —
  Ending a direct-agent turn does not clear pending permission requests, leaving the session stuck in Waiting with an
  un-dismissible stale ask bar that blocks Escape and agent prompt delivery.

- [`trailing-direct-agent-connects-before-journal-replay.md`](trailing-direct-agent-connects-before-journal-replay.md) —
  After reconnect or supervisor restart, the direct-agent runtime publishes Connected and serves viewers and prompts
  from its stale checkpoint before replaying the host's journal tail.

- [`trailing-direct-agent-gap-before-begin-fails-startup.md`](trailing-direct-agent-gap-before-begin-fails-startup.md) —
  Pre-protocol startup output that overflows the agent host's journal before the runtime catches up permanently fails
  direct-agent startup and causes the line skipper to eat the initialize response.

- [`trailing-direct-agent-restart-carried-exited-locks-composer.md`](trailing-direct-agent-restart-carried-exited-locks-composer.md)
  — Restarting an exited or stopped direct-agent session carries the old ended state into the new transcript, locking
  out the prompt editor and showing the live session as ended.

- [`trailing-direct-agent-unavailable-link-serves-stale-state.md`](trailing-direct-agent-unavailable-link-serves-stale-state.md)
  — Once a direct-agent core is restored, its status and attach handlers ignore `Unavailable` and `Connecting` host
  links, suppressing Unknown status updates and serving stale snapshots to viewers.

- [`trailing-direct-agent-gone-host-leaves-viewers-stuck.md`](trailing-direct-agent-gone-host-leaves-viewers-stuck.md) —
  When a direct-agent host exits as Gone, its runtime task returns without closing attached viewers or clearing cached
  state, leaving open views frozen with endless 'try again shortly' refusals.

- [`trailing-direct-agent-unbounded-live-events-detach-viewers.md`](trailing-direct-agent-unbounded-live-events-detach-viewers.md)
  — Direct-agent event fitting leaves session metadata, plan entries, and tool-call paths unbounded, allowing live
  events past 1 MiB to detach every attached viewer with a stream error.

- [`trailing-direct-agent-delete-cannot-signal-stopped-host.md`](trailing-direct-agent-delete-cannot-signal-stopped-host.md)
  — Unconditional Delete has no verified-signal fallback for a stopped or unresponsive agent host, leaving the
  direct-agent session permanently undeletable and contradicting sweep/CONTRACT.md.

- [`trailing-direct-agent-stop-dead-drops-exit-code.md`](trailing-direct-agent-stop-dead-drops-exit-code.md) — Stop's
  dead-or-absent branch ignores direct-agent runtimes, discarding the observed exit code, sentinel address, and
  launch/wrapper-failure classification when stopping an already-exited direct agent.

- [`trailing-direct-agent-restart-swallows-confirm-db-error.md`](trailing-direct-agent-restart-swallows-confirm-db-error.md)
  — Direct-agent Restart swallows a database error on `ConfirmRunning`, ending the old host and returning success while
  leaving the new agent-host address unpersisted.

- [`trailing-direct-agent-restart-unwind-order-wrong.md`](trailing-direct-agent-restart-unwind-order-wrong.md) —
  Direct-agent Restart's failed-spawn unwind sweeps processes before shutting down a remaining host, rolls back even
  after a failed sweep, and hides cleanup failures from its error message.

- [`trailing-direct-agent-ask-details-not-keyboard-scrollable.md`](trailing-direct-agent-ask-details-not-keyboard-scrollable.md)
  — The direct-agent ask bar's scrollable tool-call details box has no keyboard scroll stop, so keyboard-only users
  cannot read commands or diffs longer than 12 lines before approving.

- [`trailing-direct-agent-hides-tunnel-notices.md`](trailing-direct-agent-hides-tunnel-notices.md) — The direct-agent
  view never renders the tunnel notice line, silently hiding tunnel read and close failures whenever the tunnel popover
  is closed.

- [`trailing-direct-agent-inert-surface-leaks-focus-and-links.md`](trailing-direct-agent-inert-surface-leaks-focus-and-links.md)
  — An inert direct-agent view leaves the new-lines pill focusable beneath the scrim, keeps its key context and capture
  active, and fails to clear floating link disclosures or selection.

- [`trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md`](trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md)
  — When an unconfirmed direct-agent prompt is restored to the editor after a reconnect, the next queued prompt is
  immediately flushed to the agent out of order.

- [`trailing-direct-agent-composer-sync-paste-breaks-files.md`](trailing-direct-agent-composer-sync-paste-breaks-files.md)
  — The direct-agent prompt editor reads the clipboard synchronously on paste, breaking file and screenshot attachments
  on Wayland and pasting text labels instead of images on macOS.

## Other: correctness, diagnostics, cleanup, or convenience

- [`trailing-custom-agents-same-name-recents-indistinguishable.md`](trailing-custom-agents-same-name-recents-indistinguishable.md)
  — If two registered custom agents share a display name, their Recent setups in New show the same agent name, so the
  user cannot tell from the row which program Enter will run.

- [`trailing-withdrawn-start-row-enter-silent.md`](trailing-withdrawn-start-row-enter-silent.md) — An Enter on a
  highlighted recent setup or template in the launcher's side column, pressed as the window narrows and hides the
  column, does nothing and says nothing; the next Enter launches (or in Replace with, replaces and deletes the source
  with) the unfilled draft.

- [`trailing-permanent-yolo-saved-setting-unreported-after-close.md`](trailing-permanent-yolo-saved-setting-unreported-after-close.md)
  — If the user edits a field while "Start, and don't ask again on this host" is still writing the host setting, the
  launcher can close and the saved host-wide YOLO setting is never reported.

- [`trailing-stale-yolo-answer-freezes-template-refusal.md`](trailing-stale-yolo-answer-freezes-template-refusal.md) —
  Answering the YOLO question with "don't ask again" while Save as template is open shows "Finish or cancel saving the
  template", and that note stays after the panel closes until the next Launch press.

- [`trailing-settings-search-selection-reset-on-registration-push.md`](trailing-settings-search-selection-reset-on-registration-push.md)
  — While a Settings search is open, any custom agent registration change (from another window, the CLI or an agent)
  moves the arrowed-to result back to the first one.

- [`trailing-close-question-discard-silent-noop.md`](trailing-close-question-discard-silent-noop.md) — If a draft
  changes while "Save changes before closing?" is open, Discard neither closes Settings nor explains why.

- [`trailing-close-save-closes-over-inline-delete-question.md`](trailing-close-save-closes-over-inline-delete-question.md)
  — When a close-save finishes after the user opened an inline Delete question for a leftover Tensorlake sandbox or
  Podman container, Settings closes and drops the unanswered question.

- [`trailing-agent-docs-trust-scope-installed-hosts.md`](trailing-agent-docs-trust-scope-installed-hosts.md) — The
  Codex, Antigravity, Pi and other agent docs pages still say the trust switches apply "on installed hosts", the wording
  571096872e replaced in Settings and the product spec (now R-DAWVX); they also cover persistent hosts created with Add
  host.

- [`trailing-antigravity-initial-prompt-after-custom-double-dash.md`](trailing-antigravity-initial-prompt-after-custom-double-dash.md)
  — An Antigravity launch whose Custom permission words end in `-- <operands>` and that carries an initial prompt passes
  the prompt after the `--`, so agy treats it as an operand.

- [`trailing-hook-log-parser-drops-identity-pair.md`](trailing-hook-log-parser-drops-identity-pair.md) — Test tooling
  only: the new hook-log reader misreads two kinds of hook line that do name a conversation, and a test now asserts that
  such a line names none.

- [`trailing-screen-fixture-publication-unrecoverable-after-upgrade.md`](trailing-screen-fixture-publication-unrecoverable-after-upgrade.md)
  — Maintainer tooling: if a screen capture is killed mid-publication and the agent is upgraded before the rerun, the
  capture tool never repairs the half-written version directory.

- [`trailing-install-lock-holdable-by-other-accounts.md`](trailing-install-lock-holdable-by-other-accounts.md) — On a
  Mac, another account that can read `~/Applications` can hold the installation lock (the folder flock, or the
  world-openable fallback lock file older releases left behind), so installs, updates and uninstall refuse as busy.

- [`trailing-pinned-uninstall-test-cannot-tell-pins.md`](trailing-pinned-uninstall-test-cannot-tell-pins.md) — Test gap:
  the test meant to prove a confirmed Tailscale Uninstall signs in on the connection it just verified would still pass
  if it used the planning-time connection.

- [`trailing-recipe-launch-combined-budget-checked-after-billing.md`](trailing-recipe-launch-combined-budget-checked-after-billing.md)
  — A new sandbox or container launch whose title, initial prompt and command together exceed 64 KiB passes every helm
  check, so the sandbox is created and billed before the supervisor refuses the launch.

- [`trailing-agent-clone-log-comment-cites-removed-note.md`](trailing-agent-clone-log-comment-cites-removed-note.md) —
  Comment accuracy: the clone dispatch's log comment points to a create note that 443eac14b0 removed, and the two sites
  now log the asking session differently.

- [`trailing-permanent-yolo-answer-suspended-host-silent-close.md`](trailing-permanent-yolo-answer-suspended-host-silent-close.md)
  — When a sandbox or container host suspends while the YOLO confirmation is open, "Start, and don't ask again on this
  host" closes the question without saving the setting or launching, and says the launch changed.

- [`trailing-quick-switcher-hint-strip-screen-reader-fragments.md`](trailing-quick-switcher-hint-strip-screen-reader-fragments.md)
  — Screen reader users opening the quick switcher (Cmd+K) or template list (Cmd+J) hear the empty-field hints as loose
  pieces rather than labelled hints.

- [`trailing-rename-dialog-no-escaped-title-view.md`](trailing-rename-dialog-no-escaped-title-view.md) — Since
  fb80d7dd61 the Rename dialog shows a session title only in the raw editable field, so zero-width or direction-changing
  characters an agent or the CLI put in it are no longer visible there.

- [`trailing-welcome-dialog-advertises-inert-cmd-n.md`](trailing-welcome-dialog-advertises-inert-cmd-n.md) — Help >
  Welcome shows a ⌘N key hint beside Start a session, but ⌘N is inert while the dialog is open.

- [`trailing-stop-and-suspend-promises-closing-absent-tabs.md`](trailing-stop-and-suspend-promises-closing-absent-tabs.md)
  — For a running sandbox or container session with no terminal tabs, the row menu's Stop and suspend item, its hover
  help and its confirmation still say it will close terminal tabs.

- [`trailing-template-editor-controls-edit-live-editor.md`](trailing-template-editor-controls-edit-live-editor.md) — In
  the Templates dialog, a click on the old editor's controls just after another template was opened applies to the newly
  opened template; 446755516c fixed only Save and Duplicate.

- [`trailing-records-tool-git-version-floor.md`](trailing-records-tool-git-version-floor.md) — The records tool needs
  git 2.41 for `records backup` (`fetch --porcelain`) and git 2.31/2.32 for its isolation and token header, and nothing
  checks the version; on older git backup fails every run and path/push lose their isolation.

- [`trailing-records-tool-honors-ssh-askpass.md`](trailing-records-tool-honors-ssh-askpass.md) — Where the environment
  sets SSH_ASKPASS with a display, a rejected records token makes `records path`/`push` open a password dialog and wait,
  and the credential helper's clone test can hang the same way.

- [`trailing-records-backup-false-rewritten-history-alarm.md`](trailing-records-backup-false-rewritten-history-alarm.md)
  — `records backup` treats any `!` line from `git fetch --porcelain` as a refused rewrite, so a held lock, stale
  `.lock` file or full disk raises a false "rewritten history" alarm.

- [`trailing-records-sync-kill-hides-recreated-log.md`](trailing-records-sync-kill-hides-recreated-log.md) — If the
  records tool is killed in a narrow window of a sync, a record file the agent had re-created disappears from the slot's
  working copy and is never restored (it stays under `.git`).

- [`trailing-records-config-parse-error-bypasses-redaction.md`](trailing-records-config-parse-error-bypasses-redaction.md)
  — A small mistake in the records config makes the tool's error quote the offending line, including the repository URL
  or Cloudflare account id it promises never to print into agent logs.

- [`trailing-records-path-follows-symlinked-record-dir.md`](trailing-records-path-follows-symlinked-record-dir.md) — If
  a writer of the shared records repository replaces a record directory with a symlink, every other host that opens that
  record is told to write its log wherever the link points.

- [`trailing-records-pattern-name-test-blind-to-sibling.md`](trailing-records-pattern-name-test-blind-to-sibling.md) —
  Test gap: the test for note names such as `[a]*.md` cannot detect a pattern matching a sibling note, and its `:` case
  is never leading.

- [`trailing-wayland-submit-overtakes-field-paste.md`](trailing-wayland-submit-overtakes-field-paste.md) — On Wayland,
  Enter right after a paste can submit a text field before the pasted text arrives; the SSH sign-in prompt then sends an
  empty or partial password.

- [`trailing-tab-reap-first-sweep-failure-no-backoff.md`](trailing-tab-reap-first-sweep-failure-no-backoff.md) — An
  exited terminal tab whose first cleanup sweep keeps failing is retried every two seconds with no backoff.

- [`trailing-kept-failed-close-tab-listed-live.md`](trailing-kept-failed-close-tab-listed-live.md) — A closed tab whose
  host was ended by signal and whose sweep then failed stays in the tab strip looking live until a retry succeeds.

- [`trailing-pointer-menu-does-not-follow-row.md`](trailing-pointer-menu-does-not-follow-row.md) — A session menu opened
  with a right press stays where the press was when its row moves, unlike the ⋯ menu and R-ZQ9X6.

- [`trailing-marked-menu-close-test-no-stays-open-control.md`](trailing-marked-menu-close-test-no-stays-open-control.md)
  — Test gap: the marked right-press menu's close test would pass if the menu closed on every helm update.

- [`trailing-shift-f10-marked-row-opens-combined-menu.md`](trailing-shift-f10-marked-row-opens-combined-menu.md) —
  Shift+F10 on a marked row opens the combined marked menu, while R-0SXN6 and the code's overview say it opens the row's
  own menu.

- [`trailing-marked-menu-metadata-steals-terminal-focus.md`](trailing-marked-menu-metadata-steals-terminal-focus.md) —
  Pin, Mark read, Mute or Move to group from the right-press marked menu, or on a Mac from the marked bar's ⋯, moves
  keyboard focus off the terminal to the list's sort title.

- [`trailing-copy-download-status-line-overwrite.md`](trailing-copy-download-status-line-overwrite.md) — A file copy's
  and a file save's status lines replace each other, so a copy failure can vanish when an earlier save finishes and a
  running save can lose its Downloading line.

- [`trailing-skip-confirmations-help-omits-open-tabs.md`](trailing-skip-confirmations-help-omits-open-tabs.md) — The
  Skip session confirmations switch's help still promises Delete on the first click, though a session with open shell
  tabs is now always asked about.

- [`trailing-tailscale-approved-path-untested.md`](trailing-tailscale-approved-path-untested.md) — Test gap: no helm
  test covers an agent's approved Tailscale host add being reported back to the agent as Tailscale.

- [`trailing-claude-refused-start-command-restart-untested.md`](trailing-claude-refused-start-command-restart-untested.md)
  — Test gap: nothing pins that a Claude Restart still resumes when the stored start command fails this build's checks.

- [`trailing-blocked-alert-master-switch-untested.md`](trailing-blocked-alert-master-switch-untested.md) — Test gap:
  nothing pins that a blocked-agent ntfy alert needs ntfy alerts switched on, or that it does not depend on the waiting
  switch.

- [`trailing-ntfy-criteria-refusal-test-unchecked.md`](trailing-ntfy-criteria-refusal-test-unchecked.md) — Test gap: the
  test for refusing over-long blocked criteria never checks that the refused save changed nothing.

- [`trailing-restart-extra-instructions-untested.md`](trailing-restart-extra-instructions-untested.md) — Test gap: no
  supervisor test pins that a Restart's blocked-agent instruction reaches the relaunched agent.

- [`trailing-paste-upload-docs-linux-file-copy.md`](trailing-paste-upload-docs-linux-file-copy.md) — The Work in a
  session docs say a Linux file-manager copy pasted with Paste via file upload uploads its path as text; on Wayland it
  now uploads the file itself.

- [`trailing-restart-always-resumes-text-stale.md`](trailing-restart-always-resumes-text-stale.md) — the CLI restart
  rule (R-K9R36) and the agent CLI's --mode refusal still say every Restart resumes, which a Claude fresh start now
  contradicts.

- [`trailing-drift-runner-budget-too-short.md`](trailing-drift-runner-budget-too-short.md) — Maintainer tooling: the
  drift runner's fixed 720 s per case can kill a slow conversation-rotation or Codex base case before the test reports
  which step stalled.

- [`trailing-credential-delete-refusal-close-untested.md`](trailing-credential-delete-refusal-close-untested.md) — Test
  gap: nothing checks that a credential Delete refused while Settings waits to close keeps Settings open with the
  reason.

- [`trailing-notify-reason-limit-messages-disagree.md`](trailing-notify-reason-limit-messages-disagree.md) — farhelm
  agent notify can refuse a reason as over 2000 bytes and then, shortened, as over 500 characters; a reason the helm
  would clean down to size is refused outright.

- [`trailing-notify-accepts-invalid-asking-id.md`](trailing-notify-accepts-invalid-asking-id.md) — A notify from a
  broken or hostile host is recorded for a session id the helm refuses everywhere else (empty, too long, control
  characters), stored bare where a full id is promised.

- [`trailing-custom-agent-delete-close-untested.md`](trailing-custom-agent-delete-close-untested.md) — Test gap: closing
  Settings during a custom agent Delete is tested only when the catalog update beats the reply, and the reworked test
  lost its post-Delete page checks.

- [`trailing-tensorlake-key-clear-close-untested.md`](trailing-tensorlake-key-clear-close-untested.md) — Test gap:
  closing Settings while a Tensorlake key Clear or a failing key Test is out is untested.

- [`trailing-two-tensorlake-keys-close-save-replaces.md`](trailing-two-tensorlake-keys-close-save-replaces.md) — With
  two different Tensorlake keys typed, saving one and closing now offers Save for the other, with no hint that it
  replaces the key just saved.

- [`trailing-spec-impl-codex-clear-test-claim-stale.md`](trailing-spec-impl-codex-clear-test-claim-stale.md) — The old
  implementation spec said a real-agent test pins Codex's transcript availability after /clear; the rotation category
  that replaced that test does not, yet R-X0ZC7 and R-EFH4B still list its `drift_codex` test in `enforced_by`.

- [`trailing-rotation-driver-echo-matches-menu-row.md`](trailing-rotation-driver-echo-matches-menu-row.md) — Test
  tooling: the rotation drift driver accepts the slash-menu row as the typed command's echo, so Enter can fire on a
  partial or different command.

- [`trailing-brick-override-launch-after-quit-fatal.md`](trailing-brick-override-launch-after-quit-fatal.md) —
  Maintainer tooling: in a brick-test override pass, the managed launch right after the harness's own Quit is fatal
  while the old app is still exiting.

- [`trailing-brick-managed-envelope-feedback-guard.md`](trailing-brick-managed-envelope-feedback-guard.md) — Maintainer
  tooling: the brick test's 'do not send feedback yet' guard is only in the plain instructions, not the managed ones
  live runs use, while Welcome now offers Send feedback.

- [`trailing-brick-addendum-checks-after-window-drag.md`](trailing-brick-addendum-checks-after-window-drag.md) —
  Maintainer tooling: a candidate's extra brick-test checks still run after window-drag on the fresh pass, so a VM that
  cannot drag still blocks them.

- [`trailing-cmd-w-double-tap-test-overstates.md`](trailing-cmd-w-double-tap-test-overstates.md) — Test text: the Cmd+W
  double-tap test claims a second press can never reach the session, but it covers only the moment the tab's close is in
  flight (R-X3S14 and R-PAD9D accept the later Delete).

- [`trailing-second-close-inherits-first-refusal.md`](trailing-second-close-inherits-first-refusal.md) — A second Close
  pressed while Settings still waits on earlier work re-shows the first press's refused page when that work lands,
  instead of asking about unsaved changes.

- [`trailing-docs-shots-marks-left-after-failure.md`](trailing-docs-shots-marks-left-after-failure.md) — Maintainer
  tooling: a failed bulk Restart/Replace release-notes shot leaves sessions marked, so later shots can be captured with
  a stray marked bar.

- [`trailing-blocked-mark-click-needs-mouse-reporting.md`](trailing-blocked-mark-click-needs-mouse-reporting.md) —
  R-KAMR0 says clicking in a blocked session's terminal clears the red mark, but a plain click (no mouse reporting, as
  in a shell or most agent TUIs) never does.

- [`trailing-notify-abort-stores-mark-without-wake.md`](trailing-notify-abort-stores-mark-without-wake.md) — If the
  helm's connection to a host is replaced while an agent reports it is blocked, the helm can record the blocked mark
  without waking clients, and a retried report never wakes them either.

- [`trailing-switch-before-row-update-sends-no-attention.md`](trailing-switch-before-row-update-sends-no-attention.md) —
  Switching to a session in the moment after it started waiting or reported blocked, before the app's row shows it,
  tells the helm nothing, so the mark stays and the pending ntfy alert is not withdrawn (R-8XZ82, R-KAMR0).

- [`trailing-waiting-alert-attention-counted-from-listing.md`](trailing-waiting-alert-attention-counted-from-listing.md)
  — R-Q43TG says attention counts from the moment the wait began, but the helm counts it only from when it processed the
  first listing that showed the wait, up to about 30 s later on a busy host, so earlier input does not withdraw the
  alert.

- [`trailing-quiet-hours-search-result-lands-at-top.md`](trailing-quiet-hours-search-result-lands-at-top.md) — Opening a
  Settings search result for the quiet-hours Start or End select shows Notifications scrolled to the top instead of at
  the selects.

- [`trailing-copy-skipped-claims-newer-copy-that-failed.md`](trailing-copy-skipped-claims-newer-copy-that-failed.md) —
  When a second file-contents copy fails, the first one's "Copy skipped: something newer was copied" status claims a
  copy that never reached the clipboard.

- [`trailing-tab-close-reads-live-state.md`](trailing-tab-close-reads-live-state.md) — Tab close (strip, all-tabs list,
  close chord) decides whether to ask from the live Skip session confirmations value, and on a Mac a Cmd+W aimed at a
  shown shell tab can fall back to session Delete when the tab set went inert after the frame.

- [`trailing-grid-decode-error-reconnects-forever.md`](trailing-grid-decode-error-reconnects-forever.md) — When a host's
  terminal or direct-agent stream sends a message the app cannot decode, the view shows Reconnecting and re-probes
  forever (every half second after any good output) instead of stopping on the stream-error band R-13JEK and R-FCWQN
  promise.

- [`trailing-user-visible-text-errors.md`](trailing-user-visible-text-errors.md) — The fresh-install message says ? is
  at the top of the sidebar (it is at the foot of the host rail), and the citation rewrite put rule IDs into
  `farhelm supervisor --help` and `farhelm agent rename --help`.

- [`trailing-drift-codex-server-outlives-killed-case.md`](trailing-drift-codex-server-outlives-killed-case.md) —
  Maintainer tooling: the private Codex server's 720 s scope limit counts from the server's start, so a drift case
  killed by its budget or Ctrl-C can leave it running for minutes, against its comment.

- [`trailing-spec-for-tooling-gaps.md`](trailing-spec-for-tooling-gaps.md) — Maintainer tooling: spec-for rejects a
  directory inside a mixed directory, its old-citation check lets frozen-path citations through, goldens.txt is marked
  bookkeeping against its own rule, and three self-tests do not pin the guarantees they name.

- [`trailing-boat-harness-comment-and-test-overclaims.md`](trailing-boat-harness-comment-and-test-overclaims.md) —
  Maintainer tooling: the boat target-directory test claims to pin a refusal before anything is packed but only
  exercises pure helpers, and reset.sh's header says it never touches /tmp/farhelm-tmp while it removes the checkout
  tree there as root.

- [`trailing-focus-return-change-loose-ends.md`](trailing-focus-return-change-loose-ends.md) — After R-DK175 made
  closing return focus to where it was, several rules (R-RGF7Y, R-HHT6W), unstated exceptions (the Templates leave
  question, the marked bar's bulk question, header-question Escape), comments and one test still assume the old
  return-to-opener behavior.

- [`trailing-stale-open-question-comments.md`](trailing-stale-open-question-comments.md) — Comments in goose.rs,
  session_list.rs, session_pane.rs, armed_tests.rs and trash/cue.rs still call R-Y307A, R-R9CNH, R-CST41 and R-Z7E2H
  open questions, which 542278a54 (#5199) settled.

- [`trailing-citation-rewrite-misattributions.md`](trailing-citation-rewrite-misattributions.md) — The citation rewrite
  b77af4809 left many comments citing a neighbouring rule that does not state the claim, or keeping the old root spec's
  wording in quotation marks under a rule ID that does not contain it; plus a few other wrong or false comments.

- [`trailing-module-manifests-under-declare.md`](trailing-module-manifests-under-declare.md) — Across the GUI, helm,
  supervisor, CLI and proto modules (including modules updated for direct agents), manifests omit modules their code
  calls and product parts their code implements (some guarding credential, consent, direct-agent and session-identity
  promises), so `spec-for` does not route those rules to changes there.

- [`trailing-startup-sweep-approval-list-incomplete.md`](trailing-startup-sweep-approval-list-incomplete.md) — The root
  rule R-7NVTN requires maintainer approval for start-up sweeps and inter-process locks and lists those approved so far,
  but checkouts, trash and supervisor specs require more (reload's ending of superseded hosts among them) with no
  recorded approval.

- [`trailing-subscription-removal-docs-stale.md`](trailing-subscription-removal-docs-stale.md) — The GPUI parity
  checklist and the text input's module docs still describe the removed agent-login editor and Subscription mode, and
  cite deleted tests.

- [`trailing-no-subscription-rule-unreconciled.md`](trailing-no-subscription-rule-unreconciled.md) — R-RCF9H says
  Farhelm does not accept, store or deliver vendor OAuth or subscription logins, but R-DADGY/R-GWV9V keep a custom
  base's logins in snapshots Farhelm builds, and the endpoint-token field accepts any token, including a pasted OAuth
  token.

- [`trailing-additive-protocol-rule-false-for-launch-types.md`](trailing-additive-protocol-rule-false-for-launch-types.md)
  — R-GHG95/R-62WE3 let a new optional field join an already released protocol version because older same-version builds
  ignore it, but the launch types decode strictly, so an older build would refuse it.

- [`trailing-spec-text-product-parts.md`](trailing-spec-text-product-parts.md) — Root and product-part rules that
  contradict the code or each other: summaries narrower or wider than their details, stale known gaps, missing
  exceptions and wrong cross-references (about 21 items).

- [`trailing-spec-text-supervisor-modules.md`](trailing-spec-text-supervisor-modules.md) — Supervisor module rules that
  misstate the code or each other: incomplete lists (state directory, reload causes, undeletable sessions), stale
  numbers, and summaries claiming more than the detail (about 14 items).

- [`trailing-spec-text-helm-modules.md`](trailing-spec-text-helm-modules.md) — Helm module rules that misstate the code:
  R-7D4YH's FULL-sync revocations omit the own-sessions grant, R-FZTH7 ignores the schema 107 migration, and closed
  lists and descriptions in client, store and REST rules miss cases (about 7 items).

- [`trailing-spec-text-gui-modules.md`](trailing-spec-text-gui-modules.md) — GUI module rules that misstate the code:
  R-12H9H's closed list of waiting readers, R-VKBN0's create keys, R-BH250's template reread, R-AH1B8's Delete report,
  R-RY5HT's key kinds and others (about 8 items).

- [`trailing-spec-text-protocol-and-cli.md`](trailing-spec-text-protocol-and-cli.md) — Protocol and CLI rules that
  misstate the code: R-FTXSA says every spawn waits for the user, R-DT3KE omits the release mark's second job, and stale
  counts and pointers (about 6 items).

- [`trailing-sign-in-refusal-overwrites-retarget.md`](trailing-sign-in-refusal-overwrites-retarget.md) — `set_refusal`
  uses `PublishGuard::Always` without checking for a pending nudge, so a restored or live sign-in refusal can overwrite
  a concurrent retarget's `Connecting` state, and on the `OwnedElsewhere` path leaves the old ownership refusal stuck on
  the new destination until a helm restart or another edit.

- [`trailing-tailscale-hold-clears-sign-in-freeze.md`](trailing-tailscale-hold-clears-sign-in-freeze.md) — Toggling
  Tailscale SSH mode on a frozen SSH host wakes `wait_out_sign_in_freeze` via `hold_connection` before the store write
  runs, so a failed save (such as a concurrent Podman place reference) erases the persisted `sign_in_needed` freeze and
  dials the unchanged host.

- [`trailing-boat-pool-and-lease-bugs.md`](trailing-boat-pool-and-lease-bugs.md) — Maintainer tooling: six bugs in
  `scripts/boat/` across lease renewal/release, unlocked `pool down()` reads, exit-0 on missing exec frames, `NaN`
  `--budget` bypass, and unguarded `JSON.parse` orphaning sandboxes.

- [`trailing-drift-and-screen-test-gaps.md`](trailing-drift-and-screen-test-gaps.md) — Test tooling:
  `subagent_rejection` omits liveness/refusal checks while polling, `omp-child.py` stops `SIGKILL` escalation once the
  direct child exits, and `screen_status::Session::idle_after` omits documented trust assertions.

- [`trailing-agent-host-accounting-and-test-gaps.md`](trailing-agent-host-accounting-and-test-gaps.md) — Agent-host
  `INPUT_COST` under-accounts 48-byte segments as 32 bytes, and four agent-host tests miss oversized checkpoints,
  simultaneous rejections, `pre_exec` fd-7 exec-pipe clobbering, and real-pipe `StreamClosed`.

- [`trailing-direct-agent-test-and-helper-gaps.md`](trailing-direct-agent-test-and-helper-gaps.md) — Test/helper gaps:
  stale `SyncCredentialFile` test comment, TUI `hook_snapshot` for ACP, `ZDOTDIR` leak and wrong rule citations in
  `direct_agents.rs`, untested fd handoff wrappers, and `FakeDirectAgent` divergence.

- [`trailing-direct-agent-spec-summary-mismatches.md`](trailing-direct-agent-spec-summary-mismatches.md) — Spec text:
  summary lines of eight direct-agent/ACP rules (`R-M3TA9`, `R-B2T5W`, `R-77XBE`, `R-FKKYZ`, `R-HQJ57`, `R-E956A`,
  `R-Z6HX9`, `R-89Q4W`) omit or contradict obligations in their detail sections.

- [`trailing-ssh-creds-replacement-stale-host-alias.md`](trailing-ssh-creds-replacement-stale-host-alias.md) — When a
  credential replacement fails to deliver to an SSH host whose alias was just edited, the failure notice reports the
  stale host alias.

- [`trailing-ssh-creds-ui-draft-and-save-glitches.md`](trailing-ssh-creds-ui-draft-and-save-glitches.md) — Host
  settings' SSH credentials editor leaves untouched drafts stale after a refused save (would move to `highest` if
  concurrent non-GUI saves/adopts are added), skips Save redraws, allows edits while catalog load fails, and keeps stale
  error alerts.

- [`trailing-ssh-creds-warning-masks-attention-and-update.md`](trailing-ssh-creds-warning-masks-attention-and-update.md)
  — An SSH host's credential warning downgrades red attention states (identity mismatch, ownership conflict, version
  skew) to amber and hides the 'Needs update' row and Update action in the attention list.

- [`trailing-acp-command-template-allows-direct-agent.md`](trailing-acp-command-template-allows-direct-agent.md) —
  Template validation and the GUI editor allow saving Command templates declaring Antigravity (ACP), producing
  unappliable templates.

- [`trailing-acp-tooltip-empty-flags-line.md`](trailing-acp-tooltip-empty-flags-line.md) — Guarded Antigravity (ACP)
  launcher and session-row permission tooltips append an empty 'Flags: ' line.

- [`trailing-direct-agent-acp-protocol-parsing-and-limits.md`](trailing-direct-agent-acp-protocol-parsing-and-limits.md)
  — ACP driver resolves effort before model config updates, mishandles JSON `null` fields in wire parsing, leaves
  `sessionId` unbounded/empty-permitting, and omits overflow/ID checks on checkpoint restore.

- [`trailing-direct-agent-core-edge-cases.md`](trailing-direct-agent-core-edge-cases.md) — Direct-agent core lets closed
  stdout overwrite startup errors, allows duplicate mode IDs to exceed the 1 MiB snapshot bound, and keeps feeding
  post-exit descendant stdout into the driver and activity clock.

- [`trailing-direct-agent-mac-keep-version-inherits-pipes.md`](trailing-direct-agent-mac-keep-version-inherits-pipes.md)
  — On macOS versioned layouts, `session_hold`'s detached keep-version process inherits direct-agent protocol pipes on
  FDs 40 and 41, keeping pipe ends open until the keeper exits.

- [`trailing-direct-agent-startup-reclaim-and-record-handling.md`](trailing-direct-agent-startup-reclaim-and-record-handling.md)
  — Direct-agent orphan reclaim races pending scope cleanups, lacks timeouts, and leaves stale `.host` records behind;
  `settle_earlier_agent_hosts` silently skips unreadable or newer-version records instead of failing closed.

- [`trailing-direct-agent-host-connection-and-shutdown-bugs.md`](trailing-direct-agent-host-connection-and-shutdown-bugs.md)
  — Agent-host client misclassifies all first-Info failures as `Malformed`, orderly stop closes direct runtimes in the
  wrong phase without waiting for `.held`, and `end_unreported_host` uses terminal-host's protocol version.

- [`trailing-direct-agent-supervisor-status-and-exit-bugs.md`](trailing-direct-agent-supervisor-status-and-exit-bugs.md)
  — Supervisor direct-agent reporting marks replayed creates `terminal_missing`, bypasses activity throttling, drops
  wrapper stderr excerpts and `SentinelError` socket addresses, and discards exit codes on Stop.

- [`trailing-direct-agent-supervisor-tab-restart-lock-bugs.md`](trailing-direct-agent-supervisor-tab-restart-lock-bugs.md)
  — Direct-agent `open_tab` accepts `Link::Connecting`, two Restart rollback paths read `hosts_stopping` outside the
  sessions lock, and direct-agent Restart skips stored/reported conversation validation.

- [`trailing-direct-agent-link-detection-and-disclosure-bugs.md`](trailing-direct-agent-link-detection-and-disclosure-bugs.md)
  — Direct-agent transcript links lack line-length bounds, reopen refused loopback disclosures, hide late file-link
  status updates, diverge from terminal refusal/layering rules, and stay pinned over scrolled rows.

- [`trailing-direct-agent-ime-and-escape-focus-bugs.md`](trailing-direct-agent-ime-and-escape-focus-bugs.md) — Stale IME
  marked text after blur/exit locks out session shortcuts, ended direct-agent surfaces mishandle focus/scroll/Mac Copy,
  and idle Escape in an empty prompt editor blocks tooltip and focus-help dismissal.

- [`trailing-direct-agent-composer-attachments-and-refusals.md`](trailing-direct-agent-composer-attachments-and-refusals.md)
  — Direct-agent composer removes chips by index (and prints bogus ask hints >9), shadows refusals behind stale unsent
  notes, drops attachment chips on reconnect restore, and uploads past the 32-file cap or onto ended agents.

- [`trailing-direct-agent-transcript-memory-and-drawer-bugs.md`](trailing-direct-agent-transcript-memory-and-drawer-bugs.md)
  — Direct-agent view leaks paste/timer tasks on retire, grows `seen_asks`/thoughts unbounded, normalizes away
  whitespace/CRLF in diffs, overwrites plan/meta on rebuild, and mis-toggles reused tool-call drawers.
