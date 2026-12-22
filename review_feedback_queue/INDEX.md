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
  `DirectAgentView::ask_bar` (`direct_agent/view.rs:3261,5433`) arms `RenderedAsk`, spends its 400 ms `ASK_GUARD`, and
  satisfies `#5849`'s per-option `visible` `ActionFrame<bool>` gate (`R-K1HWE`) while covered by `reconnect_card` (not
  reset by `went_live()`), `inert_scrim` (not reset by `set_inert(false)`), a modal/popover layer, an inactive window,
  or another tab/parked session.

- [`trailing-parked-direct-agent-keeps-armed-state.md`](trailing-parked-direct-agent-keeps-armed-state.md) —
  `SessionPane::park` and `tab_hidden` never clear `escape_frame` or `rendered_ask`, letting Escape cancel/pop
  unpresented state across session switches (borderline `highest`/`high`).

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
  — Importing an SSH host whose identity matches this machine strips its identity without clearing its permission
  grants, credential choices, or outbound tunnels (`tunnels_json`).

- [`trailing-slash-menu-click-on-unshown-frame.md`](trailing-slash-menu-click-on-unshown-frame.md) — Slash menu click
  handler (`press_slash_menu`/`click_slash_entry`) accepts clicks on a dirty, unshown frame where `/clear` shifted under
  the pointer.

- [`trailing-slash-menu-release-after-tab-inert-park.md`](trailing-slash-menu-release-after-tab-inert-park.md) — Slash
  menu click release still fires after switching tabs, going inert, or parking the session before the next frame.

- [`trailing-slash-pick-wiped-on-mouse-down-switch.md`](trailing-slash-pick-wiped-on-mouse-down-switch.md) — Clicking
  another session or shell tab wipes the kept slash pick before the switch occurs, letting Enter run Farhelm's `/clear`
  on return.

- [`trailing-tab-completes-unseen-moved-slash-default.md`](trailing-tab-completes-unseen-moved-slash-default.md) —
  `DirectAgentView::complete_slash` skips `in_view` and `moved_default` when `highlighted` is `None`, letting Tab+Enter
  bypass the default guard and run an unseen swapped command or scrolled-out-of-view `/clear` (borderline
  `highest`/`high`).

- [`trailing-moved-default-refusal-retires-on-pre-refusal-frame.md`](trailing-moved-default-refusal-retires-on-pre-refusal-frame.md)
  — `Slash::moved_default_held` and `in_view` ignore `Frame::refusals`, retiring `"Choose again"` and letting Enter send
  on a pre-refusal shown frame when the agent restores the seen default before the refusal frame is admitted (borderline
  `highest`/`high`).

- [`trailing-put-back-leading-space-lookalike-unescaped.md`](trailing-put-back-leading-space-lookalike-unescaped.md) —
  `slash::put_back` returns early on leading whitespace when `!hidden(possible)` before running `advertised_name`,
  displaying a leading-space literal-escape command identically to a hidden-character look-alike on `Sent::Unknown`
  recall (borderline `highest`/`high`/`other`).

- [`trailing-slash-click-reconnect-guard-unpresented.md`](trailing-slash-click-reconnect-guard-unpresented.md) —
  `#5618`'s reconnect click guard (`DrawnIn::connection`) checks the drawn frame rather than a presented frame, so a
  key-triggered dirty draw after a reconnect snapshot admits a `/clear` click before the new transcript is presented
  (retained after `DR1` `DISAGREE`; related to `trailing-slash-menu-click-on-unshown-frame.md`).

- [`trailing-trash-delete-all-cancel-delayed-focus-jump.md`](trailing-trash-delete-all-cancel-delayed-focus-jump.md) —
  On macOS, cancelling or dismissing Trash Delete all when prior focus was on an entry's Delete/Retry button (or an
  unavailable non-asking host's Delete all on) hits `InLayer::Wait`, leaves focus elsewhere during the 400 ms settle
  pause, and jumps focus onto the unconfirmed permanent Delete button with no presentation guard (`trash/dialog.rs:274`;
  borderline `highest`/`high`).

- [`trailing-skip-confirmations-help-drops-single.md`](trailing-skip-confirmations-help-drops-single.md) —
  `environment_ui::skip_session_confirmations_help()` (`environment_ui.rs:1013`) dropped "single", falsely stating that
  deleting any session with open terminal tabs still confirms (violating `R-0CP42`; bulk Delete skips confirmations per
  `R-PAD9D`; borderline `highest`/`high`).

- [`trailing-agent-trust-scope-disclosure-inaccurate.md`](trailing-agent-trust-scope-disclosure-inaccurate.md) —
  `TRUST_LAUNCHES` in `settings/agent_trust.rs:60-62` misstates `Restart with` as keeping original trust (`R-ZTZX0` vs
  `R-JRBR8`), misstates persistent Tensorlake sandbox hosts as trusting by default (`R-DAWVX` vs `R-WCNA4`), and drops
  the auto-approved agent folder warning and Command-launch exclusion (borderline `highest`/`high`/`other`).

- [`trailing-async-stop-suspend-prompt-unpresented-confirm.md`](trailing-async-stop-suspend-prompt-unpresented-confirm.md)
  — Async-opened single-session Stop and suspend / Suspend prompt (`session_list/environment.rs:647-670`) omits
  `.starts_on_cancel()` and `.wait_until_shown()`, letting an unpresented Enter/Space immediately stop agents and close
  terminal tabs (`R-DJG9G`, `R-XRNS6`, `R-MSEN9`).

- [`trailing-async-bulk-env-prompt-unpresented-confirm.md`](trailing-async-bulk-env-prompt-unpresented-confirm.md) —
  Async-opened bulk Suspend / Stop and suspend prompt (`session_list/bulk_environment.rs:726-739`) omits
  `.starts_on_cancel()` and `.wait_until_shown()`, letting an unpresented Enter/Space immediately stop agents and close
  terminal tabs across listed hosts (`R-DJG9G`, `R-XRNS6`, `R-MSEN9`).

- [`trailing-terminal-voice-guard-after-drain.md`](trailing-terminal-voice-guard-after-drain.md) —
  `AttachedTerminal::voice_attach` (`terminal/attached.rs:1743-1801`) snapshots `VoiceGuard` only after async CoreAudio
  `Intent::Send` drains, so terminal typing, pastes, or dialogs during the drain window still receive auto-Enter (`\r`)
  on upload completion (`R-D30DP`; borderline `highest`/`high`).

- [`trailing-settings-recipes-summary-unescaped.md`](trailing-settings-recipes-summary-unescaped.md) — Settings →
  Recipes renders `summary(view)` raw via `.child(summary(view))` (`settings/recipes.rs:766`) without `HostText`
  escaping, letting Unicode BiDi overrides or control characters in an imported `ContainerImage` recipe's reference or
  login user display unescaped (`R-07RYQ`; borderline `highest`/`other`).

- [`trailing-agent-launch-env-card-omits-size-and-prepare.md`](trailing-agent-launch-env-card-omits-size-and-prepare.md)
  — `ApprovalAction::LaunchEnvironment` (`agent_requests.rs:4844-4905`, `approvals/model.rs:502-543`) omits the bound
  sandbox CPU/memory/disk size and conditional billed snapshot preparation that `Allow` authorizes (`R-623VR`,
  `R-VC2HW`; `possible_cover`: `R-GHTWC`; borderline `highest`/`high`).

- [`trailing-launcher-creation-question-reads-live-state.md`](trailing-launcher-creation-question-reads-live-state.md) —
  `Launcher::hold_for_creation_question` (`launcher/view/sandbox_question.rs:84-150`, and
  `hook_question::continue_launch`) reads live `Collection::Recipes` and `Collection::RecipePlaces` at press time
  instead of a shown-frame snapshot (`R-DT3YT`, `R-TS3VJ`), letting a skipped Launch silently create a larger billed
  sandbox than the pressed frame displayed (borderline `highest`/`high`).

- [`trailing-add-host-skip-ignores-displayed-size.md`](trailing-add-host-skip-ignores-displayed-size.md) —
  `TensorlakeForm::planned` (`hosts/add/tensorlake.rs:430-460`) auto-submits `SetupConsent::Skipped` without checking
  that `plan.creation.resources` matches the recipe summary size displayed when Continue was pressed (`R-DT3YT`,
  `R-TS3VJ`; borderline `highest`/`high`).

## High priority: material UX degradation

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

- [`trailing-dropped-line-info-end-off-by-one.md`](trailing-dropped-line-info-end-off-by-one.md) — Off-by-one in
  `Core::dropped_line` passes inclusive `line_start` to `unsent_through` (`<= Info::end`), misclassifying an overlong
  (>4 MiB) reply starting at `Info::end` as predating an adopted unwritten `/clear` and leaving `/clear` wedged.

- [`trailing-post-gap-overlong-stdout-silently-dropped.md`](trailing-post-gap-overlong-stdout-silently-dropped.md) — An
  overlong (>4 MiB) stdout reply arriving as the first line after a journal gap (`stdout.skipping == true`) bypasses
  `Lines::overflows` and `Lines::feed` dropping, dropping silently with no warning or recovery and wedging startup or
  `/clear`.

- [`trailing-reopened-choice-menu-unhighlighted.md`](trailing-reopened-choice-menu-unhighlighted.md) — When the choice
  menu reopens over a withdrawn Tab-completed choice-named agent command (`#5649`), `composer_changed` assigns the agent
  row ID to `highlighted`, leaving no choice highlighted and breaking Tab and non-exact-filter Enter (borderline
  `high`/`other`).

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

- [`trailing-drop-core-discards-config-overrides.md`](trailing-drop-core-discards-config-overrides.md) —
  `drop_core_and_viewers` (`direct_agent/runtime.rs:3476-3489`) clears `state.core` without preserving settled
  `DirectConfigOverrides`, so an agent-host death before the next ticker commit drops uncommitted `/model` and `/effort`
  choices before ticker or plain Restart can save them (borderline `high`/`other`, elevated from reviewer's `other`).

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

- [`trailing-bulk-stop-suspend-skips-require-complete-stops.md`](trailing-bulk-stop-suspend-skips-require-complete-stops.md)
  — Bulk Stop and suspend (`session_list/bulk_environment.rs:437-439`) skips `require_complete_stops` on press and quiet
  `after_activity` dispatch, silently turning a filtered-out marked target into an unstopped frozen bystander
  (`R-KS7NC`; borderline `high`/`other`).

- [`trailing-delete-checkout-trash-missing-idle-guard.md`](trailing-delete-checkout-trash-missing-idle-guard.md) —
  `delete_checkout_trash` (`farhelm-helm/src/sessions.rs:508-548`) omits `activity().mutation(req.host)`, letting idle
  auto-suspend interrupt Trash deletion on standalone Tensorlake sandboxes with a lost-reply warning and freeze cleanup
  until Resume (borderline `high`/`other`, elevated from reviewer's `other`).

- [`trailing-settings-idle-notes-missing-aria-value.md`](trailing-settings-idle-notes-missing-aria-value.md) —
  `settings-idle-help` (`settings/choices.rs:144`) and `tensorlake-usage-note` (`settings/tensorlake.rs:280`) set
  `Role::Label` and `aria_label` without `aria_value`, leaving both billing/idle-timeout disclosures silent on macOS
  VoiceOver and Linux AT-SPI (`R-R6TZG`; borderline `high`/`other`).

- [`trailing-macos-modifier-dedup-drops-post-focus-press.md`](trailing-macos-modifier-dedup-drops-post-focus-press.md) —
  `MacWindowState::previous_modifier_flags` (`vendor/gpui-pre-macos/src/window.rs:3010`) is never cleared on
  `windowDidResignKey:`/`windowDidBecomeKey:`, dropping the first lone-modifier press after losing and regaining focus
  while that modifier was held (borderline `high`/`other`).

- [`trailing-lone-modifier-chord-leaves-voice-error-pill.md`](trailing-lone-modifier-chord-leaves-voice-error-pill.md) —
  `actions::voice_modifiers` (`actions.rs:846`) filters `keys.lone` on `controller::active(cx)`, clearing
  `LonePress::Started` on synchronous refusals so lone-modifier chords or Option-drags in shell tabs or refused surfaces
  leave an 8-second voice error pill on screen (`R-6VHWT`; borderline `high`/`other`).

- [`trailing-voice-overlay-readiness-missing-aria-live.md`](trailing-voice-overlay-readiness-missing-aria-live.md) —
  `voice-readiness` (`Role::Status`, `voice/overlay.rs:163`) omits `.aria_value` and `Live::Polite` (leaving readiness
  transitions silent on macOS VoiceOver, `R-EF4P7`), and `voice-elapsed` (`Role::Label`, `voice/overlay.rs:234`) omits
  `.aria_value` (borderline `high`/`other`, elevated from reviewer's `other`).

- [`trailing-voice-notice-banner-static-label.md`](trailing-voice-notice-banner-static-label.md) —
  `Notice::VoiceInputFailed` (`main_view.rs:598`) renders via `gpui::Text::new` (`Role::Label`, static text) inside
  `Role::Region` instead of a live `Role::Status`/`Role::Alert`, leaving async voice discards and mic-shutdown warnings
  unannounced by screen readers on arrival (borderline `high`/`other`, elevated from reviewer's `other`).

- [`trailing-direct-agent-composer-dark-caret-light-mode.md`](trailing-direct-agent-composer-dark-caret-light-mode.md) —
  Direct-agent prompt editor caret (`Field::Composer`, `direct_agent/view.rs:6206`, `text_input.rs:1495-1515`,
  `theme.rs:785`) stays dark (`#1b2130` from `LIGHT.fg_0`) on the dark `#282c34` terminal background in Light appearance
  (~1.15:1 contrast).

- [`trailing-cancelled-sandbox-inline-ghost-tab-stop.md`](trailing-cancelled-sandbox-inline-ghost-tab-stop.md) —
  `Launcher::sandbox_inline` (`launcher/view/sandbox_question.rs:188-192`) omits `.filter(|inline| inline.is_open(cx))`,
  so cancelling the launcher's inline sandbox creation prompt leaves a ghost `"Creation confirmation"` tab stop in Tab
  order and swallows subsequent `apply_batch` refusal alerts (`R-0GZCQ`; borderline `high`/`other`).

- [`trailing-scrollable-question-drawn-bounds-clipping.md`](trailing-scrollable-question-drawn-bounds-clipping.md) —
  `scrollable_question` / `focus::fully_clipped` (`launcher/view/sandbox_question.rs:198-213`, `focus.rs:1264-1287`)
  checks drawn bounds rather than shown frames and checks only full clipping, letting a fast double Enter/Space (or
  End/PageDown + Enter) or a 1 px partially visible button confirm a billed sandbox before it is shown (`R-TS3VJ`,
  `R-G9KB0`; borderline `high`/`other`, elevated from reviewer's `other`).

- [`trailing-direct-agent-role-label-missing-aria-value.md`](trailing-direct-agent-role-label-missing-aria-value.md) —
  Direct-agent `stat_label`, `ACTIVITY_LINE_ID`, `direct-agent-turn-time`, `waiting_prompt`, and `Timing::label`
  `Role::Label` nodes (`direct_agent/view.rs:5371-5411,6230-6259,7072-7075`) omit `.aria_value(...)` (leaving them
  silent/empty on macOS VoiceOver and Linux AT-SPI), and `CONNECTING_ID` (`Role::Status`, `view.rs:7581-7588`) omits
  `Live::Polite` and `aria_value` (`R-R6TZG`; borderline `high`/`other`).

- [`trailing-snapshot-build-buttons-missing-action-frame.md`](trailing-snapshot-build-buttons-missing-action-frame.md) —
  `SnapshotBuild::button` in Settings → Recipes (`settings/recipes/places.rs:285-292`, `build.rs:253-339`) and Launcher
  → New sandbox (`launcher/view/recipe_build.rs:124-160,297-305`) omits `prompt::ActionFrame` presentation gating
  against unpresented dirty redraws, letting Enter/Space turn Build into a billed Rebuild or flip busy Building to
  Retry, or a click after a key-triggered dirty draw hit a shifted recipe (`R-G9KB0`, `R-YT23K`, `R-B0KFE`;
  `possible_cover`: `R-5NHH8`, `R-XRNS6`; retained after `DR4` `DISAGREE`; borderline `high`/`other`, elevated from
  reviewer's `other`).

## Other: correctness, diagnostics, cleanup, or convenience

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
  `SettingsDialog::configuration_replaced` leaves stale switch/radio and `idle_auto_suspend` (`#5840`) refusals and
  lacks a generation guard for in-flight spare/trust/hook reads.

- [`trailing-config-update-clears-deferred-effort-unknown.md`](trailing-config-update-clears-deferred-effort-unknown.md)
  — `reported_config_options` during startup (both async `config_option_update` and `#5860`'s mandatory Guarded
  `session/set_config_option` reply, plus Guarded `/clear` omitting `configOptions`) clears `unknown` on deferred effort
  before the model change answers, letting effort be skipped (`R-A6JEC`).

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

- [`trailing-multiple-before-clear-in-flight-dropped.md`](trailing-multiple-before-clear-in-flight-dropped.md) —
  Multiple prompts in flight before `/clear` drop `before_clear[1..]` from `UNCERTAIN_ID` and `self.cleared`, and
  `direct_agent/tests.rs:9441` enshrines that omission.

- [`trailing-bind-run-clears-retracting-on-replacement.md`](trailing-bind-run-clears-retracting-on-replacement.md) —
  `DirectAgentView::bind_run` unconditionally clears `self.retracting = None` on replacement runs, silently losing a
  prompt if the host retracted it before Restart (so Restart emits no dropped-prompt warning).

- [`trailing-escape-retracts-during-empty-history-walk.md`](trailing-escape-retracts-during-empty-history-walk.md) —
  `DirectAgentView::escape` omits `self.history.is_none()`, so pressing Escape on an empty attachment-only history entry
  still retracts a queued prompt into prompt history and drops its attachments (`put_back` half fixed in `#5620`;
  `R-DBDAA` still omits active history walks).

- [`trailing-resent-typed-prompt-upgraded-to-command.md`](trailing-resent-typed-prompt-upgraded-to-command.md) —
  `Completed::sent_name` does not distinguish `first_word`/`fallback` prompt guards from actual command completions,
  upgrading resent recalled typed prompts matching an advertised literal `<U+` command to `Sent::Command` and escaping
  `<U+` on next recall.

- [`trailing-is-notification-head-null-method-and-result.md`](trailing-is-notification-head-null-method-and-result.md) —
  `is_notification_head` marks `"result"`/`"error"` as notification payload and accepts `"method": null`, misclassifying
  an overlong JSON-RPC response with explicit null `method` ahead of `result`/`error`/`params` and trailing `id` as a
  notification and skipping lost-output recovery.

- [`trailing-status-line-hints-highlighted-row-when-none.md`](trailing-status-line-hints-highlighted-row-when-none.md) —
  `status_line_element` displays `"Enter runs the highlighted row · Tab completes it · Esc closes the menu"` whenever
  the slash menu is open, even when no row is highlighted (empty menu, withdrawn pick, or `#5641` omitting the sole
  advertised setting).

- [`trailing-slash-menu-hide-missing-redraw.md`](trailing-slash-menu-hide-missing-redraw.md) — Hiding an open slash menu
  below `MENU_MIN_ROOM` during `PlacedPopover::prepaint` schedules no follow-up `DirectAgentView` redraw, leaving
  status-line key hints (`R-P8XKC`) and `#5614`'s moved-default `"Choose again"` note (`R-51AQN`) stuck on screen
  indefinitely in an idle session.

- [`trailing-direct-agent-pre-veil-inert-clicks.md`](trailing-direct-agent-pre-veil-inert-clicks.md) — Pre-veil click
  handlers in `DirectAgentView` (drawer fold toggle, `remove_chip` including `#5660`'s `closed_chips()`, new-lines pill,
  and reconnect banner/card clicks) omit `view.inert`, letting clicks on the last pre-scrim frame mutate draft state,
  drawer folds, scroll jump, or trigger reconnect while inert.

- [`trailing-direct-agent-async-text-paste-closed.md`](trailing-direct-agent-async-text-paste-closed.md) —
  `DirectAgentView::composer_pasted` calls `target.paste_via_kit` without checking `self.closed().is_some()` (or
  `self.inert`/`self.retired`), letting an async text paste arriving after closure and before the next redraw mutate and
  persist the hidden closed draft against `R-5W6NH`.

- [`trailing-cutoff-retraction-text-only-collision.md`](trailing-cutoff-retraction-text-only-collision.md) —
  `DirectAgentView::settle_stale` still checks cut-off retractions against `self.transcript.prompts()` (text only)
  instead of `sent_prompts()`, so an earlier attachment-only prompt causes a retracted attachment-only prompt to route
  to `maybe_sent` and drop its chips into prompt history (`R-A70GF`/`R-DBDAA` also still say "of its text").

- [`trailing-screenshot-scenes-stale-5669-waits.md`](trailing-screenshot-scenes-stale-5669-waits.md) — Maintainer
  tooling: 15 scenes in `docs/gpui/screenshot-scenes.json` still wait (`--text`/`--gone`) on pre-`#5669` strings across
  launcher/templates, Containers settings, session list/sort menus, Add host, host menu, host settings, and host
  remove/uninstall.

- [`trailing-hardcoded-provider-wording-outside-env-ui.md`](trailing-hardcoded-provider-wording-outside-env-ui.md) —
  Shared UI modules (launcher, Settings, notices, session list/pane, and `hosts/identity/phase.rs`) hardcode "sandbox or
  container", "Tensorlake, Podman, or both", and "Container is stopped" outside `environment_ui.rs`
  (`R-C2J4H`/`R-48XTJ`).

- [`trailing-experimental-direct-agent-hardcodes-antigravity.md`](trailing-experimental-direct-agent-hardcodes-antigravity.md)
  — `terminal/set.rs:751` (`main_tab_words`) and `direct_agent/view.rs:363` (`EXPERIMENTAL_NOTICE`) hardcode
  "Antigravity (ACP)" in shared experimental direct-agent code (`R-MVNCQ`/`R-48XTJ`/`R-X7A0R`).

- [`trailing-r-ejqpf-pick-vs-choose.md`](trailing-r-ejqpf-pick-vs-choose.md) — Spec text:
  `CONTRACT/launcher-flow.md:243` (`R-EJQPF`) quotes "Pick the host or folder again" while `launcher/draft.rs:467`
  (`FOLDER_INSTALLATION_MOVED`) renders "Choose the host or folder again".

- [`trailing-custom-agent-supports-resumption-label.md`](trailing-custom-agent-supports-resumption-label.md) —
  `launcher/custom_registration.rs:71` tells users to turn on "Supports resumption" in Settings, whereas the checkbox in
  `settings/custom_agents.rs:712` is labeled "Supports session resumption".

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

- [`trailing-focus-rs-cites-r-sd38r-without-pin.md`](trailing-focus-rs-cites-r-sd38r-without-pin.md) — Spec manifest:
  `focus.rs:372` cites `R-SD38R` without `focus/CONTRACT.md` pinning it in `implements_rules`, producing a new
  `spec-for check --warnings` warning.

- [`trailing-host-credentials-save-frame-omits-discard-offer.md`](trailing-host-credentials-save-frame-omits-discard-offer.md)
  — `HostCredentialsSection::save_frame` (`hosts/settings/credentials.rs:212`) omits `!self.saving` (Discard presence)
  from its `ActionFrame` `Offer`, letting an unpresented Discard fire after identity arrival/change + save refusal
  (`R-G9KB0`/`R-2JC9M`/`R-VJ0D4`).

- [`trailing-split-body-page-pane-collapses-short-window.md`](trailing-split-body-page-pane-collapses-short-window.md) —
  `settings/frame.rs:242` (`page_pane`) puts a fixed 58 px heading band inside `DialogFrame::split_body`'s 36 px
  `BODY_MIN_HEIGHT` floor, collapsing the scrollable body to 0 px below `MIN_WINDOW_SIZE` (`R-FDMZZ`/`R-GN61V`).

- [`trailing-host-settings-connection-sidebar-omits-unsaved-dot.md`](trailing-host-settings-connection-sidebar-omits-unsaved-dot.md)
  — `HostSettingsDialog::page_edited` (`hosts/settings.rs:1609-1620`) unconditionally returns `false` for
  `Page::Connection` despite `#5705` keeping off-screen saving/refused Destination/Alias drafts in the close guard
  (`R-VJ0D4`).

- [`trailing-overview-pillar-svg-advertises-retired-cursor.md`](trailing-overview-pillar-svg-advertises-retired-cursor.md)
  — `website/scripts/render-svgs.mjs:238-240` (rewritten in `#5672`) and its rendered `pillars-{dark,light}.svg` still
  advertise built-in integration for retired Cursor (`R-WQSFF`).

- [`trailing-agent-host-out-of-descriptors-macos-rlim-infinity.md`](trailing-agent-host-out-of-descriptors-macos-rlim-infinity.md)
  — Test portability (`likely`, unverified on macOS): `OutOfDescriptors::drop`
  (`crates/agent-host/src/host.rs:3654-3670`) unconditionally restores `self.old` via `setrlimit(RLIMIT_NOFILE)`, which
  macOS `setrlimit(2)` documents rejecting with `EINVAL` when `rlim_cur == RLIM_INFINITY`.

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

- [`trailing-browse-after-escape-keeps-dismissed-pick.md`](trailing-browse-after-escape-keeps-dismissed-pick.md) —
  `DirectAgentView::browse` (`direct_agent/view.rs:3634-3655`) calls `slash.close()` before `render()` reconciles
  `Closed::ByUser` when pressing Up after Escape without an intervening view redraw, leaving the dismissed slash pick in
  `PromptDrafts` across remounts.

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

- [`trailing-podman-manager-probe-drops-inline-context.md`](trailing-podman-manager-probe-drops-inline-context.md) —
  `manager_read_failure` (`environment/podman_probe.rs:1917-1955`) leaves `CommandFailure.inline` untouched on timeout
  or spawn failure, dropping `"could not read the systemd user manager environment"` from the GUI inline reason.

- [`trailing-cleanup-temporary-failure-drops-safe-refusal.md`](trailing-cleanup-temporary-failure-drops-safe-refusal.md)
  — `cleanup_temporary_failure` (`provisioning/backend.rs:1756-1769`) constructs `BackendFailure::new` with
  `safe_refusal: None`, dropping `SessionLimitRefusal` when temp cleanup also fails on a full SSH master.

- [`trailing-closed-direct-agent-named-unsent-up-hint.md`](trailing-closed-direct-agent-named-unsent-up-hint.md) —
  `DirectAgentView::prompt_warnings` (`direct_agent/view.rs:5791-5805`) still renders `(Up)` recall hints in
  `Unsent::Named` notes after the editor closes.

- [`trailing-hosts-panel-failure-target-stays-armed.md`](trailing-hosts-panel-failure-target-stays-armed.md) —
  `HostsPanel::follow_runs` (`hosts.rs:316-330`) keeps `failure_target` armed after a host settles into non-Connected
  states on the same incarnation, auto-expanding an unrelated later failure with Details off.

- [`trailing-close-guard-missing-observer.md`](trailing-close-guard-missing-observer.md) — `CloseGuard`'s `Entity<bool>`
  (`terminal/set.rs:307-313,1594`) has no observer, so `CloseGuard::release`'s `cx.notify()` schedules no tab-strip
  redraw.

- [`trailing-overbudget-osc8-edit-keeps-link-equal.md`](trailing-overbudget-osc8-edit-keeps-link-equal.md) — Over-budget
  OSC 8 link text edits between press and release keep `TerminalLink` equal (`link_disclosure.rs:314-346`,
  `attached.rs:2629`; retained after `DR2` `DISAGREE`; possible cover `R-7ED6A`/`R-WESKB`/`R-ZS6G6`/`R-BTRYC`).

- [`trailing-tailscale-status-failure-drops-timeout-cause.md`](trailing-tailscale-status-failure-drops-timeout-cause.md)
  — `tailscale::status_failure` (`ssh/tailscale.rs:479-509`) skips `with_cause(&reason)` when a wrapper exits with
  non-empty output while a descendant holds a pipe open until `STATUS_TIMEOUT`.

- [`trailing-tensorlake-unanswered-reason-dropped-prespawn.md`](trailing-tensorlake-unanswered-reason-dropped-prespawn.md)
  — `HostActor::attempt` (`manager.rs:5768-5782`) appends an unanswered Tensorlake status reason only to `error`,
  omitting it from `ConnectionFailure::detail` when fallback dial fails pre-spawn with `CommandFailure`.

- [`trailing-recovery-card-omits-suspend-button.md`](trailing-recovery-card-omits-suspend-button.md) — Recovery card
  (`session_pane/card.rs:444`) renders `outcome::pane_line` without `outcome::recovery`, omitting the post-Stop Suspend
  recovery button when `header_lines` defers to the recovery card (`R-CCZG5`, `R-VFSWX`).

- [`trailing-retry-observed-suspending-flips-connecting.md`](trailing-retry-observed-suspending-flips-connecting.md) —
  Retry on an observed-`Suspending` host (`farhelm-helm/src/manager.rs:5489-5505,5300-5323`) transiently publishes
  `HostState::Connecting` (re-enabling competing actions against `R-Y79SG`) and resets `observed_at`.

- [`trailing-owned-elsewhere-suspending-spurious-resume.md`](trailing-owned-elsewhere-suspending-spurious-resume.md) —
  `HostStateView::OwnedElsewhere { suspending_observed_at: Some(_) }` (`hosts/offers.rs:435-439`) maps to a spurious
  disabled inline Resume button in Hosts and flips back to enabled Suspend once Suspended.

- [`trailing-host-collision-omits-unaliased-environments.md`](trailing-host-collision-omits-unaliased-environments.md) —
  `alias_collision` and `new_entry_conflict` (`farhelm-helm/src/store.rs:2754-2860`; `R-4V6T5`) omit unaliased
  environment display names (`tensorlake_sandbox`), allowing duplicate registry display names (`R-SD8RV`).

- [`trailing-menu-header-clamp-splits-escape.md`](trailing-menu-header-clamp-splits-escape.md) —
  `MenuHeader::clamp_sentence` (`components/menu_header.rs:108-119`) checks `kept.rfind("<U+")` on `&name[..cut]`,
  splitting `<U+XXXX>` escapes starting at offset 62 or 63 of the 64-char budget.

- [`trailing-bulk-env-reword-moves-gone-target-to-others.md`](trailing-bulk-env-reword-moves-gone-target-to-others.md) —
  Rewording an open bulk environment question (`session_list/bulk_environment.rs:635-657`) moves an authoritatively
  deleted or host-changed target into "Other sessions that freeze until Resume" and triggers false active-work warnings.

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

- [`trailing-direct-agent-refolded-read-splits-group.md`](trailing-direct-agent-refolded-read-splits-group.md) — Opening
  and re-folding a member of an expanded direct-agent read/search group (`direct_agent/transcript.rs:1185-1225`) leaves
  a stale `self.groups` choice that permanently splits the re-folded item out as a lone row beside the collapsed group
  (`R-F20D9`).

- [`trailing-macos-voice-devices-unfiltered-uids.md`](trailing-macos-voice-devices-unfiltered-uids.md) —
  `mac::devices()` (`crates/farhelm-desktop/src/voice.rs:415`) does not filter empty, invalid (`VoiceInputDeviceUid`),
  or duplicate CoreAudio UIDs before returning them to microphone pickers, colliding with Settings' `""` System Default
  sentinel and menu `ElementId`/`FocusHandle`s.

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

- [`trailing-settings-voice-unavailable-placeholder-saves.md`](trailing-settings-voice-unavailable-placeholder-saves.md)
  — Clicking the `"Saved microphone unavailable"` retained placeholder in Settings -> Voice (`settings/voice.rs:296`)
  fires `Select::on_pick`, saving the missing UID and retrying the disconnected device during paused recording.

- [`trailing-settings-voice-stacks-stale-refusal.md`](trailing-settings-voice-stacks-stale-refusal.md) — Settings ->
  Voice shortcut and preamble (`settings/voice.rs:248,477`) stack an older helm `Draft::refusal()` beneath a newer local
  validation error.

- [`trailing-settings-voice-rebind-arms-without-focus.md`](trailing-settings-voice-rebind-arms-without-focus.md) —
  `SettingsDialog::rebind` (`settings/voice.rs:146`) arms global key capture without verifying `focus_in_layer` moved
  focus, breaking lone-modifier rebind and blur-cancel on macOS when an approval card over Settings holds focus.

- [`trailing-acp-contentless-permission-omits-tool-start-time.md`](trailing-acp-contentless-permission-omits-tool-start-time.md)
  — `AcpDriver::on_request` (`direct_agent/acp.rs:3625-3630`) pre-inserts a running `CallRef` on content-less permission
  requests, making the first `start_tool` look repeated (`started_at_ms: None`) and emitting `finished_at_ms` when first
  reported complete (`R-3WY57`, `R-MG4R6`).

- [`trailing-acp-catchup-superseded-turn-omits-finish-time.md`](trailing-acp-catchup-superseded-turn-omits-finish-time.md)
  — `AcpDriver::end_turn` (`direct_agent/acp.rs:3063-3069`) reads `out.event_time` instead of `now_ms` on
  `TurnEnd::Superseded`, omitting `finished_at_ms` when a live turn started during `session/load` completion or journal
  catch-up is immediately superseded (`R-6A50T`).

- [`trailing-acp-bare-mode-reply-omits-warning.md`](trailing-acp-bare-mode-reply-omits-warning.md) — `None if is_mode`
  in `Call::SetConfig` (`direct_agent/acp.rs:3421`) emits no warning when a user mode switch gets a bare `{}` reply
  omitting `configOptions` (`R-A6JEC`, `R-0GZCQ`).

- [`trailing-acp-confirmed-withdrawn-bypass-skips-yolo.md`](trailing-acp-confirmed-withdrawn-bypass-skips-yolo.md) —
  `AcpDriver::reported_config_options` (`direct_agent/acp.rs:2380`) discards send-time `requested_mode.unrestricted`
  when `currentValue` is present, failing to latch YOLO on a confirmed switch to a withdrawn bypass-labeled mode while
  an unconfirmed reply latches it.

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

- [`trailing-voice-modified-escape-focus-layer.md`](trailing-voice-modified-escape-focus-layer.md) —
  `voice_cancellation` (`actions.rs:789-792`) checks `key == "escape"` without `!modifiers.modified()` when
  `focus_layer_open` is true, cancelling the hold without consuming modified Escape (`alt-escape`, etc.) or its repeats
  and without closing the layer (`R-6VHWT`).

- [`trailing-recipe-delete-local-timestamps-api-key.md`](trailing-recipe-delete-local-timestamps-api-key.md) —
  `RecipeBuilds::clean_tensorlake` (`tensorlake/build.rs:1317-1324`) demands a Tensorlake API key whenever
  `tensorlake_needs_cleanup()` is true, including when only local interrupted `build_started_at`/`prepare_started_at`
  timestamps remain with zero remote Tensorlake resources and zero API calls needed (`R-ST7V9`, `R-GR406`).

- [`trailing-tensorlake-cleanup-rebuild-drops-storage-error.md`](trailing-tensorlake-cleanup-rebuild-drops-storage-error.md)
  — `Tensorlake::clean_recipe` and `Tensorlake::rebuild_recipe` (`tensorlake/hosts.rs:167-189`) drop
  `CleanupRefusal::Storage(_error)` and `StartRefusal::Storage(_)` without logging via `tracing::warn!`.

- [`trailing-stale-unavailable-place-promises-renewal.md`](trailing-stale-unavailable-place-promises-renewal.md) —
  `RecipeBuilds::place_view` (`environment/build.rs:580-599`) formats stale-preparation `"runs at next launch"` promises
  whenever `supported` is true without checking `unavailable_reason.is_none()`, displaying launch-renewal promises on
  unavailable or removed container host rows in Settings → Recipes.

- [`trailing-shared-prepare-poisons-larger-disk-waiters.md`](trailing-shared-prepare-poisons-larger-disk-waiters.md) —
  `RecipeBuilds::create_preparer` (`tensorlake/build.rs:1882-1892`) persists per-caller disk-limit refusals
  (`source.disk_gb > ctx.size.disk_gb`) into shared `state.last_prepare_failure` and fails concurrent larger-disk
  launches that joined `registry.preparing`.

- [`trailing-proto-direct-agent-manifest-omits-r-mc1dx.md`](trailing-proto-direct-agent-manifest-omits-r-mc1dx.md) —
  Spec manifest: `crates/farhelm-proto/src/direct_agent/CONTRACT.md` omits `implements_rules = ["R-MC1DX"]` despite
  enforcing the 10-minute (`600_000` ms) voice recording cap (`DIRECT_AGENT_MAX_RECORDING_MS`).

- [`trailing-slash-command-folds-prefix-into-recording.md`](trailing-slash-command-folds-prefix-into-recording.md) —
  Choosing an advertised slash command (`send_prompt`), Tab-completing (`complete_slash`), or running `Run::Fill`
  (`direct_agent/view.rs:3268-3275,4343-4353,4534-4556`) while a slash-prefixed voice preamble is in the draft keeps its
  prefix `instruction` range via `follow_instructions`, folding part of the command into the voice recording drawer
  (`R-MQKCY`, `R-04EA0`).

- [`trailing-folded-title-ignores-named-by-parent.md`](trailing-folded-title-ignores-named-by-parent.md) —
  `HostSentence::folded_title` (`host_text.rs:777-782`) ignores `self.named_by_parent` on truncation, emitting duplicate
  nested `Role::Label` nodes on narrow folded or waiting voice recording rows.

- [`trailing-prompt-parts-misses-crlf-after-instruction.md`](trailing-prompt-parts-misses-crlf-after-instruction.md) —
  `prompt_parts` (`direct_agent/transcript.rs:2051-2055`) strips `'\n'` but not `"\r\n"` after a folded voice
  instruction, adding a spurious blank leading prompt row on CRLF text.

- [`trailing-waiting-prompt-constant-recording-element-id.md`](trailing-waiting-prompt-constant-recording-element-id.md)
  — `DirectAgentView::waiting_prompt` (`direct_agent/view.rs:6909`) constructs `HostSentence::new("recording")` with a
  constant `ElementId`, colliding across simultaneous queued or sending voice-only prompts (`R-SAMRN`).

- [`trailing-transcript-links-folded-at-not-cleared.md`](trailing-transcript-links-folded-at-not-cleared.md) —
  `TranscriptLinks::folded_at` (`direct_agent/links.rs:835-925`) is not cleared in `moved()`, `left()`, `went_inert()`,
  or empty `drawn()`, keeping revealed links unclickable and tooltips hidden after leaving a toggled row (`R-Z6HX9`,
  `R-NFHM0`).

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

- [`trailing-folded-zero-output-command-stat-width.md`](trailing-folded-zero-output-command-stat-width.md) —
  `DirectAgentView::folded_title` (`direct_agent/view.rs:5683-5699,7075`) gates the 60% status-width floor on
  `rsplit_once(" · ")`, capping status-only folded stats (zero-output `"exit unknown"`, output-less `"cancelled"` /
  `"running"` / `"failed"` tools, and `waiting_prompt` `"sending…"`) at 45%, truncating them early and dropping
  `TextProbe` title links (`R-F20D9`).

- [`trailing-window-geometry-zoom-regression-downgraded.md`](trailing-window-geometry-zoom-regression-downgraded.md) —
  Maintainer tooling: `require_frame_changes()` (`releasing/mac-vm-test/window_geometry.py:200-207`) breaks as
  `NoGestureEffect` on `same(zoomed, restored, rectangle)` before checking whether `zoomed` enlarged over `before`,
  downgrading a non-enlarging zoom regression when restore stays put, and its `break` leaves `states[4..6]` unchecked
  for shrinking or bogus resizing.

- [`trailing-brick-transition-progress-undeleted-failed.md`](trailing-brick-transition-progress-undeleted-failed.md) —
  Maintainer tooling: `brick_transition.progress` (`releasing/mac-vm-test/brick_transition.py:143-155`) short-circuits
  on `entry['phase'] != 'deleted'`, reporting unreachable checks on failed or stopped undeleted pairs as `Not yet run`
  instead of `Could not run` with the stopping cause.

- [`trailing-launcher-finished-builds-ignores-account-refusal.md`](trailing-launcher-finished-builds-ignores-account-refusal.md)
  — `Launcher::finished_builds` (`launcher/view/recipe_build.rs:265-282`) filters with `provider.recipe_pickable`
  instead of `provider.recipe_refusal(recipe, account)`, displaying `"Snapshot built for <name>. Choose it in Recipe."`
  even when missing/unreadable account prerequisites disable the recipe (`R-X40DV`).

- [`trailing-snapshot-build-button-disables-in-flight.md`](trailing-snapshot-build-button-disables-in-flight.md) —
  `SnapshotBuild::button` (`settings/recipes/build.rs:286-287`) sets `.disabled(!self.enabled && !running)` without
  `&& !in_flight`, disabling the button and dropping keyboard focus / Tab stop if availability drops while a build POST
  is in flight (`R-7P3DR`).

- [`trailing-gui-hand-writes-build-snapshot-json.md`](trailing-gui-hand-writes-build-snapshot-json.md) — `build_command`
  (`settings/recipes/build.rs:48`) hand-writes `serde_json::json!({ "only_missing": true })` instead of serializing
  shared `farhelm_proto::recipes::BuildSnapshot` (`R-5MTN3`, `R-MV2BV`).

- [`trailing-progress-pill-line-clamp-missing-ellipsis.md`](trailing-progress-pill-line-clamp-missing-ellipsis.md) —
  `ProgressPill` (`launcher/pill.rs:70-71,256`) draws step messages with `host_text::element(now).line_clamp(2)` without
  `.text_ellipsis()`, hard-clipping messages longer than two lines with no ellipsis.

- [`trailing-launcher-unreadable-places-fabricates-no-snapshot.md`](trailing-launcher-unreadable-places-fabricates-no-snapshot.md)
  — `Launcher::recipe_builds` (`launcher/view/recipe_build.rs:144-162`) omits Settings' `!stale || account.is_some()`
  guard on `RecipePlaces::Unreadable`, fabricating `"Tensorlake · No snapshot yet"` and
  `"The Tensorlake account is unavailable."` when the initial places read fails with no retained rows (`R-KJ5VF`,
  `R-BVTTT`).

- [`trailing-refused-read-search-folds-and-groups.md`](trailing-refused-read-search-folds-and-groups.md) —
  `Transcript::member` and non-`Execute` `default_open` (`direct_agent/transcript.rs:1242-1250,1790-1799`) ignore
  `self.refused`, folding refused `Read`/`Search` calls reported as `Completed` and collapsing them into exploration
  groups (`R-P2FZ3`).

- [`trailing-output-gap-does-not-end-sending.md`](trailing-output-gap-does-not-end-sending.md) —
  `DirectAgentView::output` (`direct_agent/view.rs:2398-2410`, `direct_agent/CONTRACT.md:514-515`) omits
  `DirectAgentOutput::OutputGap` from the `in_flight.warned` arm while `acp.rs` emits `NoticeKind::OutputLost` only when
  a turn is open, keeping `Sending` spinning across idle output gaps (`R-P2FZ3`, `R-F20D9`).
