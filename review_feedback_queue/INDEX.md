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

- [`trailing-config-bundle-unbounded-snapshot-brick.md`](trailing-config-bundle-unbounded-snapshot-brick.md) — Unbounded
  decoded collections (notably launch_templates omitting TEMPLATE_FIELDS_CAP) can exceed the 64 MiB UI channel frame cap
  and permanently brick the desktop UI, plus decode_templates skips manifest/field invariants (borderline
  `highest`/`high`).

- [`trailing-config-bundle-unpack-oom-bomb.md`](trailing-config-bundle-unpack-oom-bomb.md) — Unbounded gzip/tar
  extended-header decompression in config bundle unpack() allows OOM bomb (borderline `highest`/`high`).

- [`trailing-config-export-uncheck-creds-while-save-open.md`](trailing-config-export-uncheck-creds-while-save-open.md) —
  Unchecking "Include credentials (unencrypted)" while the modeless Save panel is open still exports all saved
  credentials in plaintext.

- [`trailing-config-import-recipe-build-toctou.md`](trailing-config-import-recipe-build-toctou.md) — Recipe
  build/rebuild admission TOCTOU across configuration import can build with pre-import recipe and revoked API key
  (borderline `highest`/`high`/`other`).

- [`trailing-import-colliding-ssh-host-keeps-grants-and-creds.md`](trailing-import-colliding-ssh-host-keeps-grants-and-creds.md)
  — Importing an SSH host whose identity matches this machine strips its identity without clearing its permission grants
  or credential choices.

- [`trailing-slash-menu-click-on-unshown-frame.md`](trailing-slash-menu-click-on-unshown-frame.md) — Slash menu click
  handler (`press_slash_menu`/`click_slash_entry`) accepts clicks on a dirty, unshown frame where `/clear` shifted under
  the pointer.

- [`trailing-slash-menu-release-after-tab-inert-park.md`](trailing-slash-menu-release-after-tab-inert-park.md) — Slash
  menu click release still fires after switching tabs, going inert, or parking the session before the next frame.

- [`trailing-slash-pick-wiped-on-mouse-down-switch.md`](trailing-slash-pick-wiped-on-mouse-down-switch.md) — Clicking
  another session or shell tab wipes the kept slash pick before the switch occurs, letting Enter run Farhelm's `/clear`
  on return.

## High priority: material UX degradation

- [`trailing-direct-agent-inert-surface-leaks-focus-and-links.md`](trailing-direct-agent-inert-surface-leaks-focus-and-links.md)
  — An inert direct-agent view leaves the new-lines pill focusable beneath the scrim, keeps its key context and capture
  active, and fails to clear floating link disclosures or selection.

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

- [`trailing-config-import-modeless-open-panel.md`](trailing-config-import-modeless-open-panel.md) — Interacting with
  Settings while the modeless Open file panel is up can open the import question over another section or Close prompt,
  leave the visible page blank, and hide the import outcome/warning.

- [`trailing-deferred-catchup-early-publish.md`](trailing-deferred-catchup-early-publish.md) — Deferred catch-up
  publishes an uncaught-up direct-agent core as Connected without the removed replaying guard, and R-K32D7's exception
  rationale is false.

- [`trailing-direct-agent-scroller-missing-hover-modality.md`](trailing-direct-agent-scroller-missing-hover-modality.md)
  — Direct-agent transcript scroller omits InputModalityIndependent hover mode, so any key press drops hover, breaks
  Escape dismissal, disables wheel/output hover tracking, and lowers raised refusals.

- [`trailing-failed-retired-yolo-write-silently-dropped.md`](trailing-failed-retired-yolo-write-silently-dropped.md) —
  Failed YOLO 'don't ask again' host write after a draft edit is silently dropped in the launcher and leaks raw refusal
  to Hosts panel (borderline `high`/`other`, elevated from `other`).

- [`trailing-launcher-role-label-missing-aria-value.md`](trailing-launcher-role-label-missing-aria-value.md) — Launcher
  Role::Label nodes for Restart with's held agent, retired-agent summary, and model hint omit aria_value /
  with_live_value(), leaving them silent on macOS VoiceOver and Linux AT-SPI (borderline `high`/`other`).

- [`trailing-launcher-start-recents-slot-keyed.md`](trailing-launcher-start-recents-slot-keyed.md) — Empty-field recent
  setups in launcher start pane remain slot-keyed (`launcher-recent-{index}`), allowing mid-press shift clicks and stale
  hover tooltips.

- [`trailing-sweep-roots-misses-host-ended.md`](trailing-sweep-roots-misses-host-ended.md) — Guarded Delete still
  refuses a signal-ended tab whose aborted runtime reads unavailable because SessionHosts::sweep_roots misses
  !tab.host_ended (borderline `high`/`other`).

- [`trailing-bind-run-single-prompt-reached-supervisor.md`](trailing-bind-run-single-prompt-reached-supervisor.md) —
  `DirectAgentView::bind_run` still calls single-prompt `reached_the_supervisor` (`last_prompt()` / new-run `held()`),
  leaking duplicate old-run prompts into the replacement run's editor (`R-A70GF`) and falsely dropping earlier delivered
  prompts (borderline `high`/`other`).

- [`trailing-escape-frame-reuse-across-reconnect-and-overlays.md`](trailing-escape-frame-reuse-across-reconnect-and-overlays.md)
  — `escape_frame` omits `self.connection` and clears on `stream_changed()` / `reconnecting()` / `inert`, letting Escape
  retract an unseen prompt after supervisor-restart ID reuse or cancel an unseen turn behind covering overlays
  (borderline `high`/`other`; `tab_hidden()`/`park` overlap `trailing-parked-direct-agent-keeps-armed-state.md`).

## Other: correctness, diagnostics, cleanup, or convenience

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

- [`trailing-clear-setting-reply-lost.md`](trailing-clear-setting-reply-lost.md) — Losing a setting reply can disable
  clearing until the session restarts.

- [`trailing-clear-stale-capture.md`](trailing-clear-stale-capture.md) — A late status update can temporarily restore an
  obsolete Restart target and cause a refusal.

- [`trailing-checkpoint-inconsistent-turn.md`](trailing-checkpoint-inconsistent-turn.md) — An inconsistent saved session
  can interrupt recovery in debug builds or replace a turn unexpectedly in release builds.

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

- [`trailing-clear-reconnected-warning.md`](trailing-clear-reconnected-warning.md) — After reconnecting, an old refusal
  can say the agent is disconnected beside the Ready cue.

- [`trailing-ready-unread-count.md`](trailing-ready-unread-count.md) — A shorter snapshot on reconnect can reduce the
  unread line count even though you have not read those lines. After Restart it can miss subsequent messages too.

- [`trailing-slash-stale-withdrawal.md`](trailing-slash-stale-withdrawal.md) — A refused model or effort choice can
  leave the warning for a different, withdrawn command beside the menu.

- [`trailing-launch-settings-description.md`](trailing-launch-settings-description.md) — Launch details show requested
  model and effort even if the agent fell back to different settings.

- [`trailing-slash-completion-undo.md`](trailing-slash-completion-undo.md) — Completing a command with Tab can erase
  Undo history even if the text stays the same.

- [`trailing-clear-setting-fallback.md`](trailing-clear-setting-fallback.md) — After a clear, a switched model or effort
  can go unannounced even when the agent reports the change. An ordinary setting change can fail silently too.

- [`trailing-slash-empty-accessibility.md`](trailing-slash-empty-accessibility.md) — Screen readers miss the message
  that no command matches.

- [`trailing-slash-empty-settings.md`](trailing-slash-empty-settings.md) — With no choices available, the menu closes
  and tells you to reopen a list it cannot show.

- [`trailing-clear-discard-covered.md`](trailing-clear-discard-covered.md) — An upload error can cover the last line
  showing how many attachments the host discarded.

- [`trailing-clear-unlisted-effort.md`](trailing-clear-unlisted-effort.md) — A second clear can skip your confirmed
  effort setting and incorrectly blame the new conversation.

- [`trailing-conflicting-guarded-mode.md`](trailing-conflicting-guarded-mode.md) — A conflicting name and ID can make
  Farhelm flag YOLO and release waiting prompts at once. Actual unguarded work is unconfirmed.

- [`trailing-slash-label-handling.md`](trailing-slash-label-handling.md) — The menu delays marking agent labels as
  untrusted until drawing them. No additional unsafe display was found.

- [`trailing-slash-key-hints.md`](trailing-slash-key-hints.md) — The editor says Enter sends and Escape cancels while
  the command menu uses those keys for other actions.

- [`trailing-startup-completed-upload.md`](trailing-startup-completed-upload.md) — A file can finish uploading after
  setup fails without showing where it went.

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

- [`trailing-acp-meta-unbounded-checkpoint-budget.md`](trailing-acp-meta-unbounded-checkpoint-budget.md) —
  AcpState::meta (and restored plan) has no byte budget live or on restore, letting large advertised settings push
  checkpoints past CHECKPOINT_BUDGET (wiping transcript) or MAX_CHECKPOINT (bricking the runtime).

- [`trailing-boat-tests-renew-toctou-usable-members.md`](trailing-boat-tests-renew-toctou-usable-members.md) —
  boat-tests.ts runRenew does not re-check usable members under the second pool lock.

- [`trailing-bounded-cmd-ended-skips-kill-group.md`](trailing-bounded-cmd-ended-skips-kill-group.md) —
  run_until_answered leaves same-group descendants running when the probe exits without answering.

- [`trailing-carried-run-link-gone-window.md`](trailing-carried-run-link-gone-window.md) —
  DirectAgentHandle::carried_run() can still return a gone host's transcript and conversation in the window between
  set_link(Link::Gone) and drop_core_and_viewers().

- [`trailing-checkout-bytes-lower-bound-single-title.md`](trailing-checkout-bytes-lower-bound-single-title.md) —
  checkout_bytes_lower_bound omits mirroring single-sided title/github_checkout.title that create_in_session_sandbox
  copies before computing client_identity.

- [`trailing-checkpoint-launch-plan-unbounded.md`](trailing-checkpoint-launch-plan-unbounded.md) — Checkpoint restore
  bounds StartupStep::Prompt to 64 KiB but leaves LaunchPlan fields (initial_prompt, cwd, system_prompt_append)
  completely unbounded.

- [`trailing-codex-custom-bare-ddash-swallows-args.md`](trailing-codex-custom-bare-ddash-swallows-args.md) — Codex
  Custom flags with a bare -- swallow {farhelm_args} (profile, effort, trust, hooks, endpoint, --no-daemon) and resume.

- [`trailing-codex-home-probe-hangs-on-error.md`](trailing-codex-home-probe-hangs-on-error.md) — Home probe hangs for
  full 30s timeout and misreports TimedOut when app-server answers id 0 without a usable codexHome.

- [`trailing-codex-row-gone-cleanup-strands-profile-record.md`](trailing-codex-row-gone-cleanup-strands-profile-record.md)
  — Row-gone cleanup paths call remove_profile_best_effort, permanently stranding .codex-profile records in
  state_dir/launch on transient unlink errors.

- [`trailing-config-bundle-nonpositive-host-id.md`](trailing-config-bundle-nonpositive-host-id.md) — decode_hosts()
  accepts non-positive hosts.id (including 0), colliding with Place::remap_host_id's unmapped sentinel 0.

- [`trailing-config-bundle-quick-check-skips-unique.md`](trailing-config-bundle-quick-check-skips-unique.md) —
  open_untrusted() uses PRAGMA quick_check, allowing corrupted UNIQUE indexes to pass inspect and fail apply as HTTP 500
  Storage.

- [`trailing-config-bundle-repo-case-normalization.md`](trailing-config-bundle-repo-case-normalization.md) —
  decode_repositories() validates via parse_github_repo() without canonicalizing to lowercase, allowing duplicate
  case-variant repository history rows.

- [`trailing-config-export-wrong-read-error-msg.md`](trailing-config-export-wrong-read-error-msg.md) — Export write
  failures and non-UTF-8 destination refusals report 'the file could not be read'.

- [`trailing-config-import-blocker-dup-id.md`](trailing-config-import-blocker-dup-id.md) — Duplicate ElementId in import
  blocker list panics debug builds and drops a11y nodes in release builds.

- [`trailing-config-replaced-stale-refusals.md`](trailing-config-replaced-stale-refusals.md) —
  SettingsDialog::configuration_replaced leaves stale switch/radio refusals and lacks a generation guard for in-flight
  spare/trust/hook reads.

- [`trailing-config-update-clears-deferred-effort-unknown.md`](trailing-config-update-clears-deferred-effort-unknown.md)
  — config_option_update during startup clears unknown on deferred launch effort before the model change answers,
  letting effort be skipped.

- [`trailing-conversation-fits-allows-none-ready.md`](trailing-conversation-fits-allows-none-ready.md) —
  conversation_fits() returns true for session_id == None in Ready/Configuring, so a restored pre-#5556 session opened
  without a sessionId still sends null.

- [`trailing-custom-agent-discard-while-busy.md`](trailing-custom-agent-discard-while-busy.md) — Custom agent footer
  Discard runs restore() while a save or delete is in flight.

- [`trailing-delete-skips-live-direct-host-without-record.md`](trailing-delete-skips-live-direct-host-without-record.md)
  — Delete skips ending entry.direct's live agent host when no .host launch record matches its socket.

- [`trailing-direct-agent-keep-place-assumes-prefix-trim.md`](trailing-direct-agent-keep-place-assumes-prefix-trim.md) —
  DirectAgentView::keep_place assumes prefix-only trims after trims began keeping startup notices at the top.

- [`trailing-direct-agent-second-click-refused-file-silent.md`](trailing-direct-agent-second-click-refused-file-silent.md)
  — A second stationary click on a covered or clipped file link in a direct-agent transcript clears the refusal and
  stays silent instead of refusing again.

- [`trailing-direct-close-if-drops-retained-core-status.md`](trailing-direct-close-if-drops-retained-core-status.md) —
  close_if() builds ClosingReading without the retained published CoreStatus after drop_core_and_viewers(), bypassing
  run_id agreement in stopped_direct_refusal().

- [`trailing-direct-lines-feed-overlong-whole-json.md`](trailing-direct-lines-feed-overlong-whole-json.md) — Lines::feed
  re-buffers and can accept trailing JSON objects from discarded overlong stdout lines.

- [`trailing-drift-codex-home-login-shell-escape.md`](trailing-drift-codex-home-login-shell-escape.md) — Private-home
  Codex drift cases regress CODEX_HOME isolation when login-shell startup files export CODEX_HOME.

- [`trailing-drop-core-discards-stderr-tail.md`](trailing-drop-core-discards-stderr-tail.md) — drop_core_and_viewers()
  discards stderr_tail so never-started launch errors lose their stderr excerpt if the host goes away or becomes
  unusable before classification.

- [`trailing-e2e-codex-tests-leak-real-codex-home.md`](trailing-e2e-codex-tests-leak-real-codex-home.md) — Ordinary E2E
  Codex tests using harness() leak orphaned profile files into real CODEX_HOME when login-shell startup files export
  CODEX_HOME.

- [`trailing-host-creds-done-stale-reload.md`](trailing-host-creds-done-stale-reload.md) — Host credentials
  Outcome::Done reloads from the reply body without catching up to a newer store push.

- [`trailing-host-creds-error-resurrects.md`](trailing-host-creds-error-resurrects.md) — Host credentials refusal error
  is only hidden by filter and resurrects on edit-back or later store push.

- [`trailing-host-process-test-pre-exec-alloc.md`](trailing-host-process-test-pre-exec-alloc.md) — pre_exec closure in
  host_process test allocates via io::Error::other, violating async-signal-safety.

- [`trailing-initial-tab-attach-ignores-fault.md`](trailing-initial-tab-attach-ignores-fault.md) — Restoring a shell tab
  whose first messages keep failing to decode never settles restoration because initial_tab_attach ignores self.fault.

- [`trailing-launcher-recent-footer-missing-live-value.md`](trailing-launcher-recent-footer-missing-live-value.md) —
  Recent setup footer labels for Custom approval flags and wrapper prefix omit with_live_value(), leaving Role::Label
  silent in AccessKit on macOS and Linux.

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

- [`trailing-open-tab-refuses-connecting-after-claim.md`](trailing-open-tab-refuses-connecting-after-claim.md) —
  open_tab can immediately refuse a connecting direct-agent runtime without waiting when a Restart or reconnect switches
  the runtime after the pre-claim wait.

- [`trailing-prompt-contract-manifest-overdeclare.md`](trailing-prompt-contract-manifest-overdeclare.md) — Manifest
  over-declaration: prompt/CONTRACT.md adds whole-part `terminal-tabs` to `implements` instead of
  `implements_rules = ["R-M0DN7"]`.

- [`trailing-quick-switcher-hints-missing-aria-value.md`](trailing-quick-switcher-hints-missing-aria-value.md) — Quick
  switcher header (and footer) hint labels omit aria_value, leaving Role::Label silent in AccessKit on Linux and macOS.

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

- [`trailing-rename-host-sentence-missing-live-value.md`](trailing-rename-host-sentence-missing-live-value.md) —
  Rename's escaped current-title label omits with_live_value(), leaving Role::Label value empty in AccessKit on Linux
  and macOS.

- [`trailing-reopened-direct-runtime-drops-adopted-process.md`](trailing-reopened-direct-runtime-drops-adopted-process.md)
  — Reopening a direct-agent runtime after a failed Delete or Restart drops adopted_process, disabling signal fallback
  on retries.

- [`trailing-restore-modes-quadratic-before-validate.md`](trailing-restore-modes-quadratic-before-validate.md) —
  AcpDriver::restore deduplicates state.meta.modes with O(N^2) Vec::contains before SessionMeta::validate() bounds the
  list length.

- [`trailing-settings-secret-error-resurrection.md`](trailing-settings-secret-error-resurrection.md) — Credential editor
  (and sibling TensorlakeKey) filter refusal errors at render time by secret string equality instead of edit revision,
  resurrecting dismissed errors and retaining an extra copy of the secret.

- [`trailing-spec-for-check16-bare-basename-false-positive.md`](trailing-spec-for-check16-bare-basename-false-positive.md)
  — spec-for Check 16 bare-basename fallback misattributes runtime/external filenames to unrelated repo files.

- [`trailing-spec-for-strip-cfg-test-parsing.md`](trailing-spec-for-strip-cfg-test-parsing.md) — spec-for Check 17
  strip_cfg_test mishandles struct-pattern match arms, `<` operators, and nested `#![cfg(test)]`.

- [`trailing-stopped-host-auto-start-after-release-await.md`](trailing-stopped-host-auto-start-after-release-await.md) —
  `AttemptOutcome::Stopped` (`manager.rs:5072-5104`) spawns automatic `change_with_manager(..., true)` after
  `release_shared_connections(&row).await` without checking `taken_nudge` or `incarnation` (`likely`, side lead from
  `DR6`).

- [`trailing-supervisor-transcript-push-pins-past-overbudget.md`](trailing-supervisor-transcript-push-pins-past-overbudget.md)
  — Transcript::push pins later small startup notices past an over-budget notice, punching a hole during trim.

- [`trailing-tab-spaced-choice-command-menu-and-draft.md`](trailing-tab-spaced-choice-command-menu-and-draft.md) —
  Tab-completing or editing a spaced /model or /effort agent command leaves Farhelm's choice menu open unhighlighted and
  saves a stale lost pick (uncovered remainder beyond `trailing-slash-tab-setting.md` /
  `direct-agent-slash-menu-origin.md` PR 16).

- [`trailing-templates-close-macos-add-menu-focus.md`](trailing-templates-close-macos-add-menu-focus.md) — Clicking
  Templates Close on macOS while focus is in the inline "+ Add field" menu returns focus to the dialog container on Keep
  editing/Escape.

- [`trailing-transcript-links-left-stale-dismissed-bounds.md`](trailing-transcript-links-left-stale-dismissed-bounds.md)
  — TranscriptLinks::left checks stale drawn bounds of a dismissed disclosure without checking whether its layer is
  open, mistaking another overlay for a self-covering display.

- [`trailing-tunnel-close-failure-blank-host.md`](trailing-tunnel-close-failure-blank-host.md) — Persisted tunnel close
  failure renders a blank host name when returning without HostView and before snapshot loads.

- [`trailing-tunnel-consent-refusal-leaks-to-templates.md`](trailing-tunnel-consent-refusal-leaks-to-templates.md) —
  Refused tunnel consent save is never forgotten from OpKey::preferences(), leaking into an open Templates dialog.

- [`trailing-tunnel-consent-refusal-missing-aria-value.md`](trailing-tunnel-consent-refusal-missing-aria-value.md) —
  Tunnel consent refusal inside warning omits aria_value needed by macOS assistive technology (R-R6TZG).

- [`trailing-tunnel-open-clears-failures-before-consent.md`](trailing-tunnel-open-clears-failures-before-consent.md) —
  Declining the tunnel consent warning clears an earlier undismissed tunnel failure notice.

- [`trailing-tunnel-open-refusal-overwrites-busy.md`](trailing-tunnel-open-refusal-overwrites-busy.md) — Refused tunnel
  open overwrites a busy refusal from a concurrent close or Cmd-click.

- [`trailing-v3-golden-checkpoints-not-adopted.md`](trailing-v3-golden-checkpoints-not-adopted.md) — Format 3 golden
  blobs for /clear and Restart are never adopted by a runtime, leaving R-AE47K unsatisfied for the current format.

- [`trailing-wayland-multicursor-paste-escaped-command.md`](trailing-wayland-multicursor-paste-escaped-command.md) —
  Wayland multi-cursor paste from another app over an escaped command name at a non-active cursor keeps Completed intact
  (retained after `DR3` `DISAGREE`).

- [`trailing-clear-undelivered-arms-expected-dispatch.md`](trailing-clear-undelivered-arms-expected-dispatch.md) —
  `AcpDriver::drop_queued` emits `QueueUpdated` after warnings, leaving `expected_dispatch` armed after
  `clear_undelivered` so retrying the dropped prompt stays stuck in `in_flight` and later returns falsely as `Refused`.

- [`trailing-rehydrate-failed-discards-recovery-warnings.md`](trailing-rehydrate-failed-discards-recovery-warnings.md) —
  `Rehydrate::Failed` in `Core::apply` restores `set_aside` over `transcript` without re-emitting
  `repeat_recovery_warnings`, wiping lost-input warnings added during a mid-`session/load` reconnect (`R-650Q4`).

- [`trailing-restart-fallback-stale-queued-warnings.md`](trailing-restart-fallback-stale-queued-warnings.md) —
  `restart_direct_agent`'s `.unwrap_or(decided)` fallback when `/clear` finishes during settle drops close-time
  `old.carried_run().queued` warnings and reuses stale decision-time warnings (`R-ATSYP`/`R-ACCKR`).

- [`trailing-closed-run-cutoff-retraction-maybe-sent.md`](trailing-closed-run-cutoff-retraction-maybe-sent.md) —
  `DirectAgentView::settle_stale` routes closed-run `maybe_sent` cut-off retractions into open-run `Unsent::Named`
  (asking to attach files again with no editor, and overwritten by `drop_unsendable` when `unknown` is non-empty).

- [`trailing-retracting-missing-before-clear.md`](trailing-retracting-missing-before-clear.md) — `Retracting` lacks
  `before_clear` tracking in `run_slash`, so this viewer's own `/clear` after Escape retraction followed by reconnect
  can put a pre-`/clear` prompt back into the empty editor with `UNSENT_TEXT`.

- [`trailing-r-a70gf-summary-dropped-setting-changes.md`](trailing-r-a70gf-summary-dropped-setting-changes.md) — Spec
  text: `R-A70GF` summary (`gui/farhelm-gui/src/direct_agent/CONTRACT.md:40-42`) dropped the detail obligation that
  `/model` and `/effort` setting changes leave unsent, dropped, and uncertain notes intact.

- [`trailing-multiple-before-clear-in-flight-dropped.md`](trailing-multiple-before-clear-in-flight-dropped.md) —
  Multiple prompts in flight before `/clear` drop `before_clear[1..]` from `UNCERTAIN_ID` and `self.cleared`, and
  `direct_agent/tests.rs:9441` enshrines that omission.

- [`trailing-bind-run-clears-retracting-on-replacement.md`](trailing-bind-run-clears-retracting-on-replacement.md) —
  `DirectAgentView::bind_run` unconditionally clears `self.retracting = None` on replacement runs, silently losing a
  prompt if the host retracted it before Restart (so Restart emits no dropped-prompt warning).

- [`trailing-escape-retracts-during-empty-history-walk.md`](trailing-escape-retracts-during-empty-history-walk.md) —
  `DirectAgentView::escape` omits `self.history.is_none()`, so pressing Escape on an empty attachment-only history entry
  still retracts a queued prompt into prompt history and drops its attachments (`put_back` half fixed in `#5620`).
