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
  terminal stream sends a message the app cannot decode, the terminal shows Reconnecting and re-probes forever (every
  half second after any good output) instead of stopping on the stream-error band R-13JEK promises.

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
  supervisor and proto modules, manifests omit modules their code calls and product parts their code implements (some
  guarding credential, consent and session-identity promises), so `spec-for` does not route those rules to changes
  there.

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
  misstate the code: R-FTXSA says every spawn waits for the user, R-7GRHV promises a refusal with no mechanism, R-DT3KE
  omits the release mark's second job, and stale counts and pointers (about 7 items).

- [`trailing-sign-in-refusal-overwrites-retarget.md`](trailing-sign-in-refusal-overwrites-retarget.md) — `set_refusal`
  uses `PublishGuard::Always` without checking for a pending nudge, so a restored or live sign-in refusal can overwrite
  a concurrent retarget's `Connecting` state, and on the `OwnedElsewhere` path leaves the old ownership refusal stuck on
  the new destination until a helm restart or another edit.

- [`trailing-tailscale-hold-clears-sign-in-freeze.md`](trailing-tailscale-hold-clears-sign-in-freeze.md) — Toggling
  Tailscale SSH mode on a frozen SSH host wakes `wait_out_sign_in_freeze` via `hold_connection` before the store write
  runs, so a failed save (such as a concurrent Podman place reference) erases the persisted `sign_in_needed` freeze and
  dials the unchanged host.
