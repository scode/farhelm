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

- [`trailing-slash-tab-clear.md`](trailing-slash-tab-clear.md) — Tab completion of an agent command ending in whitespace
  can turn it into a clear that discards queued work.

- [`trailing-slash-retry-clear.md`](trailing-slash-retry-clear.md) — Retrying a restored agent command named /clear can
  start over and discard unrelated prompts.

- [`trailing-slash-inert-clear.md`](trailing-slash-inert-clear.md) — A host outage can turn a selected agent command
  into a clear when you press Enter after reconnecting.

- [`trailing-slash-arrow-clear.md`](trailing-slash-arrow-clear.md) — If the agent removes a menu row, Down then Enter
  can clear the queue instead of selecting that row.

- [`trailing-slash-scrolled-clear.md`](trailing-slash-scrolled-clear.md) — Enter can run the default clear after its
  discard warning scrolls out of view.

- [`trailing-slash-hidden-recall.md`](trailing-slash-hidden-recall.md) — Recalling a command can put invisible
  agent-supplied text into the prompt editor.

- [`trailing-slash-literal-escape.md`](trailing-slash-literal-escape.md) — Recalling an escaped command name can send a
  different command with the same visible spelling.

- [`trailing-slash-pasted-command.md`](trailing-slash-pasted-command.md) — An advertised command can turn literal text
  in a pasted prompt into hidden characters when you send it.

- [`trailing-recalled-command-draft.md`](trailing-recalled-command-draft.md) — After recalling a setting and pressing
  Down to return to your draft, switching sessions can lose the unsent text.

- [`trailing-slash-release-undo.md`](trailing-slash-release-undo.md) — Releasing a command row just after Undo restores
  a draft can erase that draft.

- [`trailing-startup-history-upload.md`](trailing-startup-history-upload.md) — A file finishing its upload after setup
  fails can overwrite your unsent draft with an older prompt from history.

- [`trailing-claude-legacy-cleanup-skips-agent-credentials.md`](trailing-claude-legacy-cleanup-skips-agent-credentials.md)
  — Failed legacy settings cleanup on a recipe host skips clearing Farhelm's own `agent-credentials` file after schema
  107/109 (when Codex matches) or after Take over (when both cleanups fail), leaving retired or previous-helm launch
  credentials active (borderline `highest`/`high`).

- [`trailing-settings-consent-switches-unpresented.md`](trailing-settings-consent-switches-unpresented.md) — Four
  Settings switch paths (Tensorlake auto-create, Skip confirmations / host-setup / host-remove / auto-update choices,
  Checkouts spare switch, and Allow tunnels) wire `Checkbox::on_toggle` without an `ActionFrame` guard, so Space before
  presentation can invert the visible switch state.

- [`trailing-refused-fallible-prompt-rearms-unpresented.md`](trailing-refused-fallible-prompt-rearms-unpresented.md) —
  `Prompt::settle` clears `in_flight` on failure without bumping `wording`, so Enter or Space before the next presented
  frame can fire a re-armed consequential answer (such as "Remove, don't ask again" or permanent YOLO) while the prompt
  still looks busy (borderline `highest`/`high`).

- [`trailing-restart-with-skips-presentation-guards.md`](trailing-restart-with-skips-presentation-guards.md) —
  `Launcher::apply_now`, `Launcher::render`, and `Launcher::shown_consent` gate `replace_available` and
  `template_revision` checks on `source.delete.is_some()`, skipping them for `Restart with`
  (`stop_working: true, delete: None`) and letting unseen template changes or availability flips stop a working agent.

- [`trailing-plain-replace-yolo-missing-presentation-wait.md`](trailing-plain-replace-yolo-missing-presentation-wait.md)
  — `yolo_question::question` omits `.wait_until_shown()`, so plain Replace's asynchronous inline YOLO confirmation
  (`ask_yolo_for_replace`, which does not call `refresh_value`) accepts Tab + Enter/Space before its first frame is
  presented.

- [`trailing-bulk-replace-direct-agent-split-lock.md`](trailing-bulk-replace-direct-agent-split-lock.md) —
  `check_bulk_replace` reads `direct.carried_run()`, `direct.status()`, and `entry_info(entry)` across separate locks,
  so host adoption or a live conversation update arriving between reads can let bulk Replace delete a resumable
  direct-agent session.

- [`trailing-readoption-placeholder-drops-adopted-process.md`](trailing-readoption-placeholder-drops-adopted-process.md)
  — `HostTerminal::unavailable_again` and `HostTerminal::gone` unconditionally set `placeholder: true`, causing
  `SessionHosts::end` to discard `adopted_process` and signal or settle whatever now occupies the socket path instead of
  the adopted host (violating `R-FYA95`).

- [`trailing-sentinel-error-misclassifies-retained-failure.md`](trailing-sentinel-error-misclassifies-retained-failure.md)
  — `direct_agents::retained_failure`/`failed_before_host` treats any `AgentHost` `Error` row with an empty
  `terminal_address` as hostless without checking on-disk `AgentLaunchRecord` files, `SentinelError` still omits
  `entry.direct`'s socket, and `entry_evidence` returns `Absent` on unadopted launches, letting reload drop host
  tracking, mint a `failed-before-host` Delete token, and publish `agent_ended: true` (bypassing Uninstall).

- [`trailing-replace-with-silently-rebinds-failed-run.md`](trailing-replace-with-silently-rebinds-failed-run.md) —
  `Launcher::render` recomputes `source_consent` every frame and calls `source_frame.capture` and
  `Inline::refresh_value` on YOLO/hook questions while `replace::launcher_warning` stays byte-for-byte identical,
  silently switching `failed_run` to a newer failed direct-agent run after one frame (borderline with
  `R-2PHC8`/`R-6DWQA`).

- [`trailing-bulk-modal-silently-switches-failed-run.md`](trailing-bulk-modal-silently-switches-failed-run.md) —
  `SessionList::reconcile_bulk_question` handles a changed `failed_run` by calling `Prompt::reword`, which re-arms
  Confirm with the new `failed_run` after one ~16 ms frame even when the modal's pixels are identical (borderline with
  `R-5939G`/`R-45WFZ`).

- [`trailing-terminal-tab-switch-preserves-link-press.md`](trailing-terminal-tab-switch-preserves-link-press.md) —
  `TerminalSet::show_tab` calls `tab_hidden` only on `DirectAgentView`, leaving an `AttachedTerminal`'s `link_press`
  active while hidden so a later release after switching back can open a tunnel or OSC 8 link without a visible preview.

- [`trailing-terminal-ignores-non-left-release-and-outside-press.md`](trailing-terminal-ignores-non-left-release-and-outside-press.md)
  — `AttachedTerminal` lacks the window-level capture `MouseDown` and non-Left `MouseUp` cancellation added to
  `TranscriptLinks::press_follower`, leaving `link_press` stranded while suppressing hover disclosures so a later left
  release can open a tunnel or OSC 8 link without a preview (borderline `highest`/`high`).

- [`trailing-tunnel-hint-presentation-clears-while-covered.md`](trailing-tunnel-hint-presentation-clears-while-covered.md)
  — `disclosure::witnessed` schedules `prompt::when_shown` once on the first paint and clears `awaiting_presentation`
  even when that frame was clipped or covered, allowing a later uncovered dirty draw to accept a click before
  presentation.

- [`trailing-osc8-and-file-disclosure-skip-presentation-wait.md`](trailing-osc8-and-file-disclosure-skip-presentation-wait.md)
  — `disclosure::witnessed` gates `awaiting_presentation` behind `tunnel_hint` (`self.hint.is_some()` in
  `disclosure.rs:419` and `false` in `files.rs:517`), letting unpresented dirty draws admit clicks on spoofed OSC 8
  hyperlinks and file-link disclosures.

- [`trailing-non-strict-loopback-uri-bypasses-mac-refusal.md`](trailing-non-strict-loopback-uri-bypasses-mac-refusal.md)
  — `Tunnels::destination` classifies loopback links only via strict `tunnel_port` (<=4096 bytes, `plain == true`),
  while OSC 8 disclosure/opening uses lenient `web_target(_, false)` and printed links allow >4096-byte URLs that
  normalize shorter, letting remote loopback links bypass Mac locality refusal and open locally even on Cmd-click.

- [`trailing-guarded-clear-gap-releases-prompts.md`](trailing-guarded-clear-gap-releases-prompts.md) — An output gap
  during a Guarded Antigravity (ACP) `/clear` can release held prompts without confirming `session/set_mode` or noticing
  a lost mode switch (borderline `highest`/`high`).

- [`trailing-acp-gap-keeps-stale-tool-actions.md`](trailing-acp-gap-keeps-stale-tool-actions.md) — `AcpDriver::on_gap`
  leaves pre-gap running `CallRef` entries and `CallAction` details intact in `AcpState::calls` and ignores calls
  started inside the gap, letting post-gap permission requests reuse stale actions or empty details before Allow.

- [`trailing-acp-adopted-call-id-collision.md`](trailing-acp-adopted-call-id-collision.md) — A format 1/2 adopted
  running call named `c0000000000000000-N` collides with tag-0 minted `CallRef.id`, causing
  `call_action`/`note_report`/`keep_action` lookup by stream ID to swap kept permission actions and bypass
  `R-AE47K`/`R-2G0T3` cancellation (borderline `highest`/`other`).

- [`trailing-layout-lines-strips-trailing-cr.md`](trailing-layout-lines-strips-trailing-cr.md) — `layout_lines`
  (`farhelm-proto/src/direct_agent.rs:917`) strips a lone trailing `\r` at end of text instead of keeping it to be
  escaped in tool titles and permission ask-bar commands (borderline `highest`/`other`).

- [`trailing-acp-diff-coerces-malformed-text.md`](trailing-acp-diff-coerces-malformed-text.md) — `body_part`
  (`direct_agent/acp.rs:3944`) silently coerces missing or non-string `newText` to `""` and non-string `oldText` to
  `None` instead of marking the diff unshowable, letting permission requests approve malformed edits.

- [`trailing-acp-malformed-tool-call-dropped.md`](trailing-acp-malformed-tool-call-dropped.md) — Malformed `tool_call`
  or `tool_call_update` payloads drop silently via `parse()` (`direct_agent/acp.rs:2846`), letting a follow-up
  `session/request_permission` approve stale or empty tool details instead of cancelling.

- [`trailing-acp-overlong-tool-call-dropped.md`](trailing-acp-overlong-tool-call-dropped.md) — `Core::on_stdout`
  drops >4 MiB (`MAX_PARTIAL`) agent stdout lines without notifying `AcpDriver`, letting a follow-up permission request
  approve with empty or stale details (retained after `DR5` `DISAGREE`; `session/load` sub-part covered by
  `direct-agent-clear-recovery.md` PR 02).

- [`trailing-acp-max-open-tools-eviction-forgets-action.md`](trailing-acp-max-open-tools-eviction-forgets-action.md) —
  Evicting a running call past `MAX_OPEN_TOOLS` (`direct_agent/acp.rs:2981`) forgets its `CallAction`, so a subsequent
  `session/request_permission` treats it as a fresh call with empty details and allows approval.

- [`trailing-acp-permission-ignores-raw-input-meta.md`](trailing-acp-permission-ignores-raw-input-meta.md) — ACP
  permission requests ignore `rawInput` and `_meta` (`direct_agent/acp.rs:3970`), hiding arguments sent only there
  before Allow; retained after `DR3` `DISAGREE` because `R-2G0T3` states what is ignored without stating why.

- [`trailing-ask-bar-guard-arms-while-covered.md`](trailing-ask-bar-guard-arms-while-covered.md) —
  `DirectAgentView::ask_bar` (`direct_agent/view.rs:3261`) arms `RenderedAsk` and spends its 400 ms `ASK_GUARD` while
  covered by `reconnect_card` (not reset by `went_live()`), `inert_scrim` (not reset by `set_inert(false)`), a
  modal/popover layer, an inactive window, or another tab/parked session.

- [`trailing-parked-direct-agent-keeps-armed-state.md`](trailing-parked-direct-agent-keeps-armed-state.md) —
  `SessionPane::park` and `tab_hidden` never clear `escape_frame` or `rendered_ask` and `park` omits
  `view.tab_hidden(cx)`, letting Escape cancel/pop unpresented state and preserving drag/link hover/press state across
  session switches (borderline `highest`/`high`).

- [`trailing-refused-direct-agent-closed-flips-ended.md`](trailing-refused-direct-agent-closed-flips-ended.md) —
  `DirectStatus::agent_running()` (`direct_agent/runtime.rs:1931`) matches
  `core.exit.is_some() && stopped_for_good().is_none()` ahead of `Link::Closed => None`, flipping a permanently refused
  runtime to `agent_ended: true` during teardown or shutdown (borderline `highest`/`high`/`other`; retained after `DR6`
  `DISAGREE`).

- [`trailing-exited-unusable-direct-agent-delete-deadlock.md`](trailing-exited-unusable-direct-agent-delete-deadlock.md)
  — An `Exited` direct-agent session whose host becomes `Stopped::NewerCheckpoint`/`Unusable` keeps listing `Exited`,
  deadlocking GUI Delete at `core.rs:14724` with a false retry message, stranding single Replace, and letting Uninstall
  proceed (borderline `highest`/`high`).

- [`trailing-r-pqbq7-dropped-launch-card-requirements.md`](trailing-r-pqbq7-dropped-launch-card-requirements.md) — Spec
  text: tightening `R-PQBQ7` (`CONTRACT/agent-cli-approvals.md:107`) dropped launch-card requirements to show the full
  command, resume command, agent choices, and prompt/wrapper approval scope without moving them to detail (borderline
  `highest`/`other`).

## High priority: material UX degradation

- [`trailing-recent-setup-wrapper-prefix-elided.md`](trailing-recent-setup-wrapper-prefix-elided.md) — Two Recent setups
  that differ only in the cut-off part of their wrapper prefix (for example a sandboxing wrapper) look identical to a
  keyboard user, so Enter can launch through an unintended wrapper.

- [`trailing-custom-agent-footer-press-across-pages.md`](trailing-custom-agent-footer-press-across-pages.md) — In
  Settings, a press on one custom agent's Save or Discard, released after the keyboard switched to another agent's page,
  saves or discards that other agent's draft.

- [`trailing-close-wait-reason-scrolled-off.md`](trailing-close-wait-reason-scrolled-off.md) — When Settings stays open
  because a close met a refused save or missed hosts, the page it shows can scroll to the top or bottom, leaving the
  reason off-screen, so Close seems to do nothing.

- [`trailing-provisioning-run-cap-blocks-other-hosts.md`](trailing-provisioning-run-cap-blocks-other-hosts.md) — The
  helm admits at most four provisioning runs fleet-wide (Setup, Update, Uninstall and new environment session launches),
  so with four hosts updating, another host's Update or a new sandbox or container session waits, against R-AHFM9.

- [`trailing-direct-agent-unbounded-error-breaks-listing.md`](trailing-direct-agent-unbounded-error-breaks-listing.md) —
  Unbounded direct-agent initialize or session-open error messages can push the supervisor's session-list reply past the
  8 MiB frame limit and break listing every session on that host.

- [`trailing-direct-agent-turn-end-strands-pending-ask.md`](trailing-direct-agent-turn-end-strands-pending-ask.md) —
  Ending a direct-agent turn does not clear pending permission requests, leaving the session stuck in Waiting with an
  un-dismissible stale ask bar that blocks Escape and agent prompt delivery. Fast interruption can leave a late
  permission question waiting. A waiting prompt can reach the agent while its permission question is still open if the
  asking turn ends first.

- [`trailing-direct-agent-connects-before-journal-replay.md`](trailing-direct-agent-connects-before-journal-replay.md) —
  After reconnect or supervisor restart, the direct-agent runtime publishes Connected and serves viewers and prompts
  from its stale checkpoint before replaying the host's journal tail. A clear admitted before catch-up can cancel a
  permission question already waiting in the journal.

- [`trailing-direct-agent-gap-before-begin-fails-startup.md`](trailing-direct-agent-gap-before-begin-fails-startup.md) —
  Pre-protocol startup output that overflows the agent host's journal before the runtime catches up permanently fails
  direct-agent startup and causes the line skipper to eat the initialize response.

- [`trailing-direct-agent-restart-carries-earlier-run-state.md`](trailing-direct-agent-restart-carries-earlier-run-state.md)
  — A Restart's carried transcript keeps the earlier run's exit, plan and metadata updates, and tool calls it left open,
  which still draw as running.

- [`trailing-direct-agent-unavailable-link-serves-stale-state.md`](trailing-direct-agent-unavailable-link-serves-stale-state.md)
  — Once a direct-agent core is restored, its status and attach handlers ignore `Unavailable` and `Connecting` host
  links, suppressing Unknown status updates and serving stale snapshots to viewers.

- [`trailing-direct-agent-gone-host-leaves-viewers-stuck.md`](trailing-direct-agent-gone-host-leaves-viewers-stuck.md) —
  When a direct-agent host exits as Gone, its runtime task returns without closing attached viewers or clearing cached
  state, leaving open views frozen with endless 'try again shortly' refusals.

- [`trailing-direct-agent-unbounded-live-events-detach-viewers.md`](trailing-direct-agent-unbounded-live-events-detach-viewers.md)
  — Direct-agent event fitting leaves session metadata, plan entries, and tool-call paths unbounded, allowing live
  events past 1 MiB to detach every attached viewer with a stream error. A large settings list can hide the discard
  count and the warning that discarded prompts might still run. Restoring settings can disconnect the viewer again.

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

- [`trailing-direct-agent-inert-surface-leaks-focus-and-links.md`](trailing-direct-agent-inert-surface-leaks-focus-and-links.md)
  — An inert direct-agent view leaves the new-lines pill focusable beneath the scrim, keeps its key context and capture
  active, and fails to clear floating link disclosures or selection.

- [`trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md`](trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md)
  — When an unconfirmed direct-agent prompt is restored to the editor after a reconnect, the next queued prompt is
  immediately flushed to the agent out of order.

- [`trailing-direct-agent-composer-sync-paste-breaks-files.md`](trailing-direct-agent-composer-sync-paste-breaks-files.md)
  — The direct-agent prompt editor reads the clipboard synchronously on paste, breaking file and screenshot attachments
  on Wayland and pasting text labels instead of images on macOS.

- [`trailing-clear-unwritten-gap.md`](trailing-clear-unwritten-gap.md) — Recovery can abandon a clear the host has yet
  to write and send held prompts into the old conversation.

- [`trailing-clear-oversize-reply.md`](trailing-clear-oversize-reply.md) — An oversized reply to a clear can leave an
  apparently idle session unable to send prompts.

- [`trailing-clear-stale-click.md`](trailing-clear-stale-click.md) — If a click reaches the previous menu after
  reconnect, it can clear the replacement conversation.

- [`trailing-slash-default-live.md`](trailing-slash-default-live.md) — Enter can run a different default command when
  the agent updates the list before redraw.

- [`trailing-slash-reappearing-pick.md`](trailing-slash-reappearing-pick.md) — Enter can send a command and files while
  the menu still asks you to choose again.

- [`trailing-slash-hover-target.md`](trailing-slash-hover-target.md) — Enter can act on a different command from the one
  under the pointer.

- [`trailing-clear-identical-agent-row.md`](trailing-clear-identical-agent-row.md) — Two identical clear warnings can do
  opposite things. One discards queued work and the other sends the draft’s files.

- [`trailing-startup-write-discarded.md`](trailing-startup-write-discarded.md) — When an agent stops reading during
  setup, prompts can wait indefinitely for a startup that cannot finish.

- [`trailing-startup-screen-reader.md`](trailing-startup-screen-reader.md) — Screen readers miss the startup status and
  why the prompt editor disappeared.

- [`trailing-grok-enrichment-overwrites-resumable.md`](trailing-grok-enrichment-overwrites-resumable.md) —
  `evidence::at_admission` collapses `ConcurrentChange` and transient `io::Error` into `resumable = false` with
  `Ok(Accepted)`, durably withdrawing verified Grok Build 2.x Resume readiness and deleting waiting `enrichment.json`
  reports instead of returning `ErrorKind::Internal` for retry.

- [`trailing-retired-grok-launcher-search-hides-grok-build.md`](trailing-retired-grok-launcher-search-hides-grok-build.md)
  — `launcher/search.rs:608` keeps a retired `inputs.harness` active for search scoping on the Agent tab, so typing
  `grok` while replacing or cloning an old Grok session enters `Scope::Model`, hides Grok Build 2.x, and shows "No model
  matches" (borderline `high`/`other`).

- [`trailing-readoption-retry-locks-out-notabs-delete.md`](trailing-readoption-retry-locks-out-notabs-delete.md) — When
  background re-adoption fails after 1 second, `install_readopted` replaces the adopted main terminal with
  `unavailable_again` (`placeholder: true`), causing `DeleteGuard::NoTabs` (the only guard the desktop app sends for a
  0-tab session) to refuse indefinitely.

- [`trailing-direct-agent-top-link-overlay-collision.md`](trailing-direct-agent-top-link-overlay-collision.md) — In
  `DirectAgentView::render`, `body` has no `.overflow_hidden()` and paints `link_message`/`tunnel_notice` before `pill`
  and `strip` while `ask_bar` has no opaque background, causing downward overflow behind permission text and
  pointer/visual collision over Dismiss at 44 px height (borderline `high`/`other`).

- [`trailing-parked-direct-agent-stops-pruning.md`](trailing-parked-direct-agent-stops-pruning.md) — `card::Follow`
  (`session_pane/card.rs:361`) watches only `local_state::selected(cx)`, so after any normal store push on the active
  session, parked direct-agent sets are no longer pruned when deleted, retired, or entering recovery (borderline
  `high`/`other`).

- [`trailing-replacement-run-drops-attachment-only-prompt.md`](trailing-replacement-run-drops-attachment-only-prompt.md)
  — On a replacement run (`bind_run` at `direct_agent/view.rs:1449`), attachment-only prompts silently vanish if a prior
  attachment-only prompt matches `reached_the_supervisor("")` or show a blank dangling `Unsent::Replaced` warning
  (borderline `high`/`other`; `Sending`/other `Unsent` variants partially covered by
  `direct-agent-surface-and-composer.md` PR 06/08).

- [`trailing-adopted-unconfirmed-direct-agent-loses-host.md`](trailing-adopted-unconfirmed-direct-agent-loses-host.md) —
  When `ConfirmRunning` fails for an adopted unconfirmed direct agent (`service/status.rs:297`), the session stays
  `Unknown` after exit and loses its host address on Stop or launch errors.

- [`trailing-agent-host-shutdown-ignores-displaced-close.md`](trailing-agent-host-shutdown-ignores-displaced-close.md) —
  `shut_down_agent_host` (`service/core/direct_agents.rs:2606-2615`) discards `AgentConnection::shutdown()`'s `bool` via
  `.map(drop)`, treating a displaced close without `Goodbye` as confirmed shutdown across Delete, Restart, and rollback
  (borderline `high`/`other`).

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

- [`trailing-hook-log-parser-drops-identity-pair.md`](trailing-hook-log-parser-drops-identity-pair.md) — Test tooling
  only: the new hook-log reader misreads two kinds of hook line that do name a conversation, and a test now asserts that
  such a line names none.

- [`trailing-screen-fixture-publication-unrecoverable-after-upgrade.md`](trailing-screen-fixture-publication-unrecoverable-after-upgrade.md)
  — Maintainer tooling: if a screen capture is killed mid-publication and the agent is upgraded before the rerun, the
  capture tool never repairs the half-written version directory.

- [`trailing-pinned-uninstall-test-cannot-tell-pins.md`](trailing-pinned-uninstall-test-cannot-tell-pins.md) — Test gap:
  the test meant to prove a confirmed Tailscale Uninstall signs in on the connection it just verified would still pass
  if it used the planning-time connection.

- [`trailing-recipe-launch-combined-budget-checked-after-billing.md`](trailing-recipe-launch-combined-budget-checked-after-billing.md)
  — A new sandbox or container launch whose title, initial prompt and command together exceed 64 KiB passes every helm
  check, so the sandbox is created and billed before the supervisor refuses the launch.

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

- [`trailing-wayland-submit-overtakes-field-paste.md`](trailing-wayland-submit-overtakes-field-paste.md) — On Wayland,
  Enter right after a paste can submit a text field before the pasted text arrives; the SSH sign-in prompt then sends an
  empty or partial password.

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

- [`trailing-drift-runner-budget-too-short.md`](trailing-drift-runner-budget-too-short.md) — Maintainer tooling: the
  drift runner's fixed 720 s per case can kill a slow conversation-rotation or Codex base case before the test reports
  which step stalled.

- [`trailing-credential-delete-refusal-close-untested.md`](trailing-credential-delete-refusal-close-untested.md) — Test
  gap: nothing checks that a credential Delete refused while Settings waits to close keeps Settings open with the
  reason.

- [`trailing-custom-agent-delete-close-untested.md`](trailing-custom-agent-delete-close-untested.md) — Test gap: closing
  Settings during a custom agent Delete is tested only when the catalog update beats the reply, and the reworked test
  lost its post-Delete page checks.

- [`trailing-tensorlake-key-clear-close-untested.md`](trailing-tensorlake-key-clear-close-untested.md) — Test gap:
  closing Settings while a Tensorlake key Clear or a failing key Test is out is untested.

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

- [`trailing-docs-shots-marks-left-after-failure.md`](trailing-docs-shots-marks-left-after-failure.md) — Maintainer
  tooling: a failed bulk Restart/Replace release-notes shot leaves sessions marked, so later shots can be captured with
  a stray marked bar.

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

- [`trailing-drift-codex-server-outlives-killed-case.md`](trailing-drift-codex-server-outlives-killed-case.md) —
  Maintainer tooling: the private Codex server's 720 s scope limit counts from the server's start, so a drift case
  killed by its budget or Ctrl-C can leave it running for minutes, against its comment.

- [`trailing-boat-harness-comment-and-test-overclaims.md`](trailing-boat-harness-comment-and-test-overclaims.md) —
  Maintainer tooling: the boat target-directory test claims to pin a refusal before anything is packed but only
  exercises pure helpers, and reset.sh's header says it never touches /tmp/farhelm-tmp while it removes the checkout
  tree there as root.

- [`trailing-focus-return-change-loose-ends.md`](trailing-focus-return-change-loose-ends.md) — After R-DK175 made
  closing return focus to where it was, several rules (R-RGF7Y, R-HHT6W), unstated exceptions (the Templates leave
  question, the marked bar's bulk question, header-question Escape), comments and one test still assume the old
  return-to-opener behavior.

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
  — ACP driver resolves effort before model config updates, mishandles JSON `null` fields in wire parsing, leaves an
  empty or missing opening `sessionId`, and omits overflow checks on restored counters.

- [`trailing-direct-agent-core-edge-cases.md`](trailing-direct-agent-core-edge-cases.md) — Direct-agent core lets closed
  stdout overwrite startup errors, allows duplicate mode IDs to exceed the 1 MiB snapshot bound, and keeps feeding
  post-exit descendant stdout into the driver and activity clock. A clear forces reattachment and duplicate current
  modes can prevent that attachment. Output after exit can push the exit out of the transcript and make a reopened
  session look ready.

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
  status updates, diverge from terminal refusal/layering rules, and stay pinned over scrolled rows. A second click can
  open a previously refused tunnel. The larger tunnel preview can cover its own link and a card can hide the reason a
  click was refused.

- [`trailing-direct-agent-ime-and-escape-focus-bugs.md`](trailing-direct-agent-ime-and-escape-focus-bugs.md) — Stale IME
  marked text after blur/exit locks out session shortcuts, ended direct-agent surfaces mishandle focus/scroll/Mac Copy,
  and idle Escape in an empty prompt editor blocks tooltip and focus-help dismissal. After setup fails, a selection left
  in the hidden editor can block copying the visible transcript on a Mac.

- [`trailing-direct-agent-composer-attachments-and-refusals.md`](trailing-direct-agent-composer-attachments-and-refusals.md)
  — The direct-agent composer drops attachment chips when restoring a prompt on reconnect, and the ask bar shows
  unusable shortcuts past option 9.

- [`trailing-direct-agent-transcript-memory-and-drawer-bugs.md`](trailing-direct-agent-transcript-memory-and-drawer-bugs.md)
  — Direct-agent view leaks paste/timer tasks on retire, grows `seen_asks`/thoughts unbounded, normalizes away
  whitespace/CRLF in diffs, overwrites plan/meta on rebuild, and mis-toggles reused tool-call drawers.

- [`trailing-experimental-label-rule.md`](trailing-experimental-label-rule.md) — The experimental warning summary tells
  maintainers to mark labels the detailed rule exempts. The rationale assumes the warning stays beside Launch even after
  scrolling.

- [`trailing-experimental-selected-color.md`](trailing-experimental-selected-color.md) — A selected experimental agent
  loses its warning color.

- [`trailing-experimental-results-clipped.md`](trailing-experimental-results-clipped.md) — Long experimental template
  names and model IDs can look identical in narrow search results, even on hover.

- [`trailing-experimental-recents-direction.md`](trailing-experimental-recents-direction.md) — Recent setups and saved
  Cursor summaries can mix the experimental warning with right-to-left text from saved settings (also check retired Grok
  (old) during triage).

- [`trailing-codex-reviewer-drift-control.md`](trailing-codex-reviewer-drift-control.md) — The Codex isolation check
  rejects Guarded launches before it can test isolation.

- [`trailing-cursor-command-resume-rule.md`](trailing-cursor-command-resume-rule.md) — The retirement rule overlooks
  user-written Resume commands saved with Cursor (also check retired Grok (old) during triage).

- [`trailing-cursor-recovery-rule.md`](trailing-cursor-recovery-rule.md) — The recovery rule misses the Replace
  exception for resumable sessions that used Cursor (also check retired Grok (old) during triage).

- [`trailing-cursor-test-real-program.md`](trailing-cursor-test-real-program.md) — A replacement test can start the
  installed Cursor program if shell startup changes the search path (also check retired Grok (old) during triage).

- [`trailing-clear-setting-reply-lost.md`](trailing-clear-setting-reply-lost.md) — Losing a setting reply can disable
  clearing until the session restarts.

- [`trailing-clear-stale-capture.md`](trailing-clear-stale-capture.md) — A late status update can temporarily restore an
  obsolete Restart target and cause a refusal.

- [`trailing-clear-checkpoint-tests.md`](trailing-clear-checkpoint-tests.md) — Checkpoint tests can skip the intended
  compatibility checks and miss a failure to restore model and effort. They can also pass before setup finishes.

- [`trailing-clear-fake-resume.md`](trailing-clear-fake-resume.md) — The fake agent can reuse the resumed conversation
  ID after a clear, masking a failure to change conversations.

- [`trailing-clear-warning-count.md`](trailing-clear-warning-count.md) — The host omits a count when it discards
  nothing.

- [`trailing-checkpoint-inconsistent-turn.md`](trailing-checkpoint-inconsistent-turn.md) — An inconsistent saved session
  can interrupt recovery in debug builds or replace a turn unexpectedly in release builds.

- [`trailing-cancelled-command-fixture.md`](trailing-cancelled-command-fixture.md) — The test agent calls cancelled
  background work complete, masking the distinction in tests.

- [`trailing-prompt-echo-acknowledgment.md`](trailing-prompt-echo-acknowledgment.md) — Unexpected agent text can look
  like a sent prompt and let an idle viewer send an interrupt.

- [`trailing-launch-prompt-same-text.md`](trailing-launch-prompt-same-text.md) — A launch prompt can hide a different
  waiting prompt with the same text.

- [`trailing-blank-send-notes.md`](trailing-blank-send-notes.md) — A send with only files or a blank first line can
  leave an empty delivery warning after startup failure or a clear.

- [`trailing-clear-stale-restored-note.md`](trailing-clear-stale-restored-note.md) — After a clear, a notice can claim
  the empty editor still contains a recovered prompt.

- [`trailing-slash-editor-focus.md`](trailing-slash-editor-focus.md) — Choosing a command from the transcript can leave
  keyboard focus outside the editor.

- [`trailing-slash-long-options.md`](trailing-slash-long-options.md) — Long model or effort names can hide their
  distinguishing text and current selection.

- [`trailing-slash-layout-test.md`](trailing-slash-layout-test.md) — Simulated glyph widths leave actual status line fit
  untested.

- [`trailing-tunnel-failure-unmounted.md`](trailing-tunnel-failure-unmounted.md) — Switching sessions can hide a failed
  tunnel open.

- [`trailing-tunnel-approval-failure.md`](trailing-tunnel-approval-failure.md) — The promise to report browser failures
  misses opens from approval cards.

- [`trailing-tunnel-gesture-summary.md`](trailing-tunnel-gesture-summary.md) — The rules for opening web links and
  offering tunnels omit the setting that passes clicks only to the terminal program.

- [`trailing-tunnel-overlay.md`](trailing-tunnel-overlay.md) — A floating indicator can cover part of the warning about
  where a tunnel opens.

- [`trailing-clear-mode-test.md`](trailing-clear-mode-test.md) — The clear test can mistake a leftover mode request for
  proof that the new model was sent.

- [`trailing-clear-discarded-wait.md`](trailing-clear-discarded-wait.md) — When the agent stops reading during a clear,
  a dropped prompt can still appear to be waiting and hold up later sends.

- [`trailing-clear-reconnected-warning.md`](trailing-clear-reconnected-warning.md) — After reconnecting, an old refusal
  can say the agent is disconnected beside the Ready cue.

- [`trailing-template-switch-custom-flags.md`](trailing-template-switch-custom-flags.md) — A saved template can carry
  one agent’s Custom permission flags into another agent’s command.

- [`trailing-cursor-custom-edit-rule.md`](trailing-cursor-custom-edit-rule.md) — Clone and Replace with show a retired
  agent’s Custom flags read-only despite the promise that you can edit them (also check retired Grok (old) during
  triage).

- [`trailing-experimental-show-all-index.md`](trailing-experimental-show-all-index.md) — When the model list arrives,
  pressing Enter on Show all can select a model and close the list.

- [`trailing-ready-unread-count.md`](trailing-ready-unread-count.md) — A shorter snapshot on reconnect can reduce the
  unread line count even though you have not read those lines. After Restart it can miss subsequent messages too.

- [`trailing-slash-stale-withdrawal.md`](trailing-slash-stale-withdrawal.md) — A refused model or effort choice can
  leave the warning for a different, withdrawn command beside the menu.

- [`trailing-mac-tunnel-click-test.md`](trailing-mac-tunnel-click-test.md) — The Cmd+Control test skips the Mac’s
  conversion of Control-click to a secondary click.

- [`trailing-experimental-model-accessibility.md`](trailing-experimental-model-accessibility.md) — Screen readers can
  miss which model the arrow keys highlighted.

- [`trailing-launch-settings-description.md`](trailing-launch-settings-description.md) — Launch details show requested
  model and effort even if the agent fell back to different settings.

- [`trailing-slash-completion-undo.md`](trailing-slash-completion-undo.md) — Completing a command with Tab can erase
  Undo history even if the text stays the same.

- [`trailing-replay-startup-notices.md`](trailing-replay-startup-notices.md) — Long history can push the current startup
  notices out of the snapshot even when setup fails.

- [`trailing-experimental-slot-tooltip.md`](trailing-experimental-slot-tooltip.md) — A replacement search result can
  keep the preceding template’s experimental tooltip while the pointer stays still. A click can also select the
  replacement.

- [`trailing-clear-setting-fallback.md`](trailing-clear-setting-fallback.md) — After a clear, a switched model or effort
  can go unannounced even when the agent reports the change. An ordinary setting change can fail silently too.

- [`trailing-slash-empty-accessibility.md`](trailing-slash-empty-accessibility.md) — Screen readers miss the message
  that no command matches.

- [`trailing-checkout-hook-output.md`](trailing-checkout-hook-output.md) — Long checkout hooks can hide their own
  failure message from the startup transcript.

- [`trailing-ready-scroll-position.md`](trailing-ready-scroll-position.md) — The transcript can jump as startup finishes
  while you read earlier messages.

- [`trailing-cursor-clone-replacement.md`](trailing-cursor-clone-replacement.md) — The guidance for copying a Cursor
  session recommends an action that deletes the original (also check retired Grok (old) during triage).

- [`trailing-cursor-repair-permissions.md`](trailing-cursor-repair-permissions.md) — Repairing a template can carry
  Cursor’s default YOLO into Codex as an explicit choice. The launch still asks for confirmation where required (also
  check retired Grok (old) during triage).

- [`trailing-slash-empty-settings.md`](trailing-slash-empty-settings.md) — With no choices available, the menu closes
  and tells you to reopen a list it cannot show.

- [`trailing-cursor-standalone-repair.md`](trailing-cursor-standalone-repair.md) — Following the advice for repairing a
  saved Cursor command can still leave it unable to launch alone (also check retired Grok (old) during triage).

- [`trailing-close-busy.md`](trailing-close-busy.md) — A tunnel finishing its close can erase the explanation of a later
  failed Cmd-click.

- [`trailing-approval-replay-caption.md`](trailing-approval-replay-caption.md) — A shortened transcript after Restart
  can pair an old answer with a new permission question that is still waiting.

- [`trailing-clear-discard-covered.md`](trailing-clear-discard-covered.md) — An upload error can cover the last line
  showing how many attachments the host discarded.

- [`trailing-tunnel-stale-alias.md`](trailing-tunnel-stale-alias.md) — After a rename, a tunnel preview can still use
  the old host name even if another host has taken it.

- [`trailing-clear-gap-test.md`](trailing-clear-gap-test.md) — The recovery test can pass even if part of a cut-off
  message reaches the agent protocol reader.

- [`trailing-clear-unlisted-effort.md`](trailing-clear-unlisted-effort.md) — A second clear can skip your confirmed
  effort setting and incorrectly blame the new conversation.

- [`trailing-conflicting-guarded-mode.md`](trailing-conflicting-guarded-mode.md) — A conflicting name and ID can make
  Farhelm flag YOLO and release waiting prompts at once. Actual unguarded work is unconfirmed.

- [`trailing-slash-label-handling.md`](trailing-slash-label-handling.md) — The menu delays marking agent labels as
  untrusted until drawing them. No additional unsafe display was found.

- [`trailing-repeated-hover.md`](trailing-repeated-hover.md) — Moving directly between identical links can retain a
  dismissed or misplaced preview until the next hover. No change of destination.

- [`trailing-slash-key-hints.md`](trailing-slash-key-hints.md) — The editor says Enter sends and Escape cancels while
  the command menu uses those keys for other actions.

- [`trailing-startup-completed-upload.md`](trailing-startup-completed-upload.md) — A file can finish uploading after
  setup fails without showing where it went.

- [`trailing-cursor-bulk-refusal.md`](trailing-cursor-bulk-refusal.md) — Bulk Restart/Replace advises resuming and
  retrying a Cursor session that it can never start (also check retired Grok (old) during triage).

- [`trailing-thought-after-restart.md`](trailing-thought-after-restart.md) — Reconnecting after Restart can open a
  different thought and collapse the one you were reading.

- [`trailing-ready-after-closure.md`](trailing-ready-after-closure.md) — The editor can announce Ready and release
  queued work after the agent has already stopped accepting prompts.

- [`trailing-cursor-hidden-template-prompt.md`](trailing-cursor-hidden-template-prompt.md) — When cloning a Cursor
  session, Enter on a replacement agent can send a template’s first message without showing it (also check retired Grok
  (old) during triage).

- [`trailing-tunnel-consent-save.md`](trailing-tunnel-consent-save.md) — The tunnel question closes before Allow is
  saved, so a failed save leaves no way to retry in the dialog. The tunnel and prompt rules disagree about when to
  close.

- [`trailing-startup-empty-history.md`](trailing-startup-empty-history.md) — After setup fails and empties history, Down
  can stop restoring your draft. Reopening the view can still recover it.

- [`trailing-slash-empty-name.md`](trailing-slash-empty-name.md) — If the agent supplies a blank label, the status line
  can hide the active model or effort.

- [`trailing-hidden-slash-dismissal.md`](trailing-hidden-slash-dismissal.md) — Clicking elsewhere while the command menu
  has too little space leaves it open with the old selection when the pane grows.

- [`trailing-slash-tab-setting.md`](trailing-slash-tab-setting.md) — If an agent command includes a model or effort
  choice in its name, Tab then Enter can change the setting instead of sending the command.

- [`trailing-slash-old-setting-note.md`](trailing-slash-old-setting-note.md) — After the agent adds a setting, the
  editor can still say it is unavailable alongside its current value.

- [`trailing-r-pryfd-summary-omits-warning-fields.md`](trailing-r-pryfd-summary-omits-warning-fields.md) — Spec text:
  `CONTRACT/attachments.md` `R-PRYFD` summary omits the required refused-count and free-slot warning fields from its
  detail and narrows outstanding uploads (queued/checking/uploading) to "in-flight".

- [`trailing-direct-agent-clear-notes-scales-over-status.md`](trailing-direct-agent-clear-notes-scales-over-status.md) —
  `DirectAgentView::clear_notes()` omits fixed `TEXT_MD` typography (scaling up to 28 pt against `R-7V91N`) and is
  unbudgeted in `fit_composer`, pushing the composer across `status_line` and off-pane at narrow width with a pending
  ask bar.

- [`trailing-direct-agent-multiline-strip-overflows-body.md`](trailing-direct-agent-multiline-strip-overflows-body.md) —
  Bottom-pinned multi-line `attachments::strip` grows upward past `body`'s 44 px floor over `turn_header` when a
  permission prompt is open (and fixing `link-tunnel/f8` with `overflow_hidden` alone would clip upload failure lines,
  violating `R-EDBS2`).

- [`trailing-mac-loopback-spec-summary-and-r-99f5k-drift.md`](trailing-mac-loopback-spec-summary-and-r-99f5k-drift.md) —
  Spec text: `R-47Y29` and `R-SZ05K` summaries omit detail obligations (unchanged-at-release refusal and required remote
  host-and-port display), and `direct_agent/CONTRACT.md` `R-99F5K` still contradicts `R-47Y29`, `R-SZ05K`, and
  `R-NFHM0`.

- [`trailing-grok-drift-wrapper-bypasses-version-gate.md`](trailing-grok-drift-wrapper-bypasses-version-gate.md) — Test
  gap: `drift/mod.rs:1634` wraps every Grok Build 2.x drift case in `selection.wrapper_prefix = [env, GROK_HOME=...]`,
  making `requires_grok_build` false so neither `shim_grok_version_ok` nor `grok_restart_version_ok` ever runs against
  the real `grok` binary.

- [`trailing-grok-drift-omits-delimited-custom.md`](trailing-grok-drift-omits-delimited-custom.md) — Test gap:
  `drift/permission_modes.rs:195` puts `GrokBuild` in the `None` arm of `delimited_custom` without exercising or
  documenting `--` handling added by `R-EC7RJ`/`R-72T7N` (`likely`; live `grok` bare trailing `--` acceptance
  unverified).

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

- [`trailing-templates-bolt-missing-action-frame.md`](trailing-templates-bolt-missing-action-frame.md) —
  `TemplatesDialog::row` (`templates/dialog.rs:885`) captures `marked` directly in `IconButton::on_click` without an
  `ActionFrame` guard, so Space or Enter before presentation can invert a concurrent agent/CLI `quick_launch_template`
  update against `R-EJJ1R`.

- [`trailing-bulk-queued-and-hidden-row-env-checks.md`](trailing-bulk-queued-and-hidden-row-env-checks.md) —
  `Queued::changed_since_press` and `advance` in `session_list/bulk.rs` omit `start_refusal` / `environment.frozen()`
  checks for queued targets, and `bulk_start` resolves environments via `environment::of_key` instead of `target.host`,
  missing hidden rows.

- [`trailing-entry-info-launch-error-drops-failed-run.md`](trailing-entry-info-launch-error-drops-failed-run.md) —
  `entry_info` (`service/status.rs:609-617`) computes `failed_run` for uncommitted `entry.run.launch_error` only from
  `direct.status().run_id()`, omitting the `ended_direct_attempt(entry)` fallback used by `session_status` when
  `Link::Gone` has `core: None`.

- [`trailing-manifests-omit-grok-and-delete-consent.md`](trailing-manifests-omit-grok-and-delete-consent.md) — Spec
  routing: `session_list/CONTRACT.md` omits `harness-grok`, `sessions-restart`, and `crates/farhelm-proto/src/launch`
  after adding `R-BW23J`, and `hosts/CONTRACT.md` (plus `hosts/terminal/CONTRACT.md`) and `host_handover/CONTRACT.md`
  omit `destructive-consent` and `sessions-delete` after adding no-tabs Delete rules.

- [`trailing-overlong-id-refuses-prompt-during-clear.md`](trailing-overlong-id-refuses-prompt-during-clear.md) —
  `AcpDriver` refuses `SendPrompt` during an in-flight `/clear` on a restored overlong-ID run
  (`direct_agent/acp.rs:3294`), contradicting `R-BWGME` and `send_queued`.

- [`trailing-settle-closed-output-fires-while-deferred.md`](trailing-settle-closed-output-fires-while-deferred.md) —
  `Core::settle_closed_output` (`direct_agent/runtime.rs:989`) fires while `self.deferred == true`, marking a cleanly
  exited agent as `Error` and wiping unwritten intents.

- [`trailing-parked-direct-agent-keeps-text-size-active.md`](trailing-parked-direct-agent-keeps-text-size-active.md) — A
  parked direct-agent `TerminalSet` keeps `text_size::any_terminal_open` (`terminal/text_size.rs:140`) returning `true`
  on sessions that have no open terminal or direct-agent view shown.

- [`trailing-clear-repeats-false-lost-input-warnings.md`](trailing-clear-repeats-false-lost-input-warnings.md) —
  `Core::repeat_recovery_warnings` (`direct_agent/runtime.rs:1108-1185`) repeats false lost-prompt and
  lost-permission-answer warnings into a fresh `/clear` transcript for already-checkpointed or driver-synthesized
  intents.

- [`trailing-stop-restart-docs-omit-clear-hold-refusal.md`](trailing-stop-restart-docs-omit-clear-hold-refusal.md) —
  Docs: `website/src/content/docs/docs/using/stop-restart-resume.mdx:129-140` omits the new Restart refusal while
  `/clear` is still holding waiting prompts.

- [`trailing-failed-run-delete-hides-undeletable-host.md`](trailing-failed-run-delete-hides-undeletable-host.md) —
  `undeletable_direct_host` is unreachable after `check_failed_run` in `DeleteGuard::FailedRun`
  (`service/core.rs:14611-14616`), hiding the `NewerTag`/`Foreign` cause and remedy.

- [`trailing-failed-direct-restart-drops-pinned-child.md`](trailing-failed-direct-restart-drops-pinned-child.md) —
  `end_agent_host_rooted` (`service/core/direct_agents.rs:2467`) drops its already-pinned child root and skips
  `agent_host_confirmed_gone` when `shut_down_agent_host` returns an error on failed Restart unwind.

- [`trailing-host-launch-manifest-omits-destructive-consent.md`](trailing-host-launch-manifest-omits-destructive-consent.md)
  — Spec manifest: `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:4` omits `destructive-consent`
  from `implements` despite owning `R-BB0YW`.

- [`trailing-acp-body-update-clears-locations-unshowable.md`](trailing-acp-body-update-clears-locations-unshowable.md) —
  `note_report` (`direct_agent/acp.rs:3119`) clears `CallRef::unshowable` on body-only updates even when `locations`
  caused it, yielding a misleading cancellation warning (request still cancels).

- [`trailing-acp-restore-skips-filtered-option-bounds.md`](trailing-acp-restore-skips-filtered-option-bounds.md) —
  `AcpDriver::restore` (`direct_agent/acp.rs:1117`) skips option count, label, ID, and byte-budget checks for
  filtered-out approving options when `details` is `None`, and re-checkpointing carries them into format 3.

- [`trailing-restart-separator-retains-asks-collision.md`](trailing-restart-separator-retains-asks-collision.md) —
  `Transcript::add` on `RESTART_SEPARATOR` and `Transcript::rebuild` (`direct_agent/transcript.rs:289-312,470`) retain
  unresolved earlier-run `asks`/`seen_asks`, so `9ed65118`'s duplicate-ID guard drops Run 2's `p0` and labels Run 2's
  resolution with Run 1's title/option (`direct-agent-startup-and-replay.md` PR 07 clears only `seen_asks`, not `asks`).

- [`trailing-fit-event-omits-json-envelope-headroom.md`](trailing-fit-event-omits-json-envelope-headroom.md) —
  `fit_event` (`direct_agent/transcript.rs:241`) chunks text at `MAX_EVENT_BYTES / 6` without subtracting JSON envelope
  headroom, so control-character-heavy text/thought/notice/prompt events exceed `MAX_EVENT_BYTES` and drop on checkpoint
  restore.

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

- [`trailing-xtask-records-sync-file-to-dir-replacement.md`](trailing-xtask-records-sync-file-to-dir-replacement.md) —
  Maintainer tooling: `xtask/src/records/clone.rs:772` fails during `records sync` when a locally deleted or edited file
  was replaced by a directory on the remote.

- [`trailing-spec-for-since-drops-added-then-removed-obligations.md`](trailing-spec-for-since-drops-added-then-removed-obligations.md)
  — Maintainer tooling: `scripts/spec-for:3265` (`--diff --since`) silently drops removed manifest obligations that were
  added in `base..prev` and removed in `prev..head`.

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

- [`trailing-r-d550q-misstates-schema-107-and-109.md`](trailing-r-d550q-misstates-schema-107-and-109.md) — Spec text:
  `R-D550Q` (`farhelm-helm/src/store/INTERNALS.md:55`) states schema 109 clears only Tensorlake hosts (it clears all
  environment hosts including Podman) and omits `"codex_login"` from schema 107's credentials delete.

- [`trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs.md`](trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs.md)
  — Spec text: `R-JC44E` (`farhelm-helm/CONTRACT.md:104`) tightened its `Only ...` list of 202 Accepted handoffs in a
  way that omits confirmed host uninstall and interactive SSH sign-in handoffs.

- [`trailing-r-a70gf-stale-clear-held-restart-gap.md`](trailing-r-a70gf-stale-clear-held-restart-gap.md) — Spec text:
  `R-A70GF` (`gui/farhelm-gui/src/direct_agent/CONTRACT.md:128`) still carries an accepted gap saying Restart drops
  clear-held prompts without warning, contradicting `R-BPTZ2`/`R-BWGME`/`R-BQ832` after `b46c213c`.

- [`trailing-service-core-manifest-omits-agent-credentials.md`](trailing-service-core-manifest-omits-agent-credentials.md)
  — Spec manifest: `crates/farhelm-supervisor/src/service/core/CONTRACT.md:4` still omits `environments-credentials` and
  `crates/SHARED/agent-credentials.md` participation after `#5366`.

- [`trailing-agent-credentials-shared-omits-provisioning.md`](trailing-agent-credentials-shared-omits-provisioning.md) —
  Spec manifest: `crates/SHARED/agent-credentials.md:2` omits `crates/farhelm-helm/src/provisioning` from its
  `participants` list.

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
  — Spec manifests: splitting `settings/` (`#5461`) dropped `security`, `feedback-announcements-help`, and `tensorlake`
  routing from `settings`, `settings/ntfy`, `settings/credentials`, and `settings/recipes`.

- [`trailing-r-p529b-and-r-kfy26-dropped-obligations.md`](trailing-r-p529b-and-r-kfy26-dropped-obligations.md) — Spec
  text: tightening `R-P529B` (`session_list/CONTRACT.md:149`) and `R-KFY26` (`CONTRACT/sessions-restart.md`) in `#5463`
  dropped 504 carry-on and Restart-with obligations without moving them to detail.

- [`trailing-r-qhc43-dropped-slash-menu-and-status-obligations.md`](trailing-r-qhc43-dropped-slash-menu-and-status-obligations.md)
  — Spec text: tightening `R-QHC43` (`CONTRACT/direct-agents.md:44`) in `#5463` dropped slash-menu navigation, Esc
  behavior, status-line model/effort display, and unconfirmed `/clear` discard obligations without moving them to
  detail.

- [`trailing-gui-split-children-omit-store-depends.md`](trailing-gui-split-children-omit-store-depends.md) — Spec
  manifests: all eight split `launcher/*` and `settings/*` child modules that use `operations`, `session`, `drafts`, or
  `HelmStore` omit `crates/gui/farhelm-gui/src/store` from `depends` (and `launcher/search` omits `launcher/launch`).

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
