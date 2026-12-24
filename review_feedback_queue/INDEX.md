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

- [`trailing-session-switch-keeps-shell-tab-link-press.md`](trailing-session-switch-keeps-shell-tab-link-press.md) —
  `SessionPane::park` calls `tab_hidden` only on the direct agent's view, so a link press held in a shell tab survives a
  session switch and a later release can open an OSC 8 or tunnel link without a preview, the session-switch counterpart
  of #5954 (borderline `highest`/`other`, elevated from reviewer's `other`).

- [`trailing-permission-switch-held-press-flips.md`](trailing-permission-switch-held-press-flips.md) —
  `presented_switch` (`settings/configured.rs:158`) reads the value to send at mouse release, so a press begun on "on"
  and released after the switch goes "off" grants the permission again; #5991 closed only the keyboard half (`R-NX2GG`
  may accept it).

- [`trailing-reworded-question-held-press-confirms.md`](trailing-reworded-question-held-press-confirms.md) —
  `Prompt::answer` (`prompt.rs:839`) compares the wording at mouse release, so a press begun on a bulk Stop, Delete or
  Stop and suspend question confirms the reworded one, for example one that now also ends shell tabs; only code comments
  accept this.

- [`trailing-permission-option-off-window-counts-shown.md`](trailing-permission-option-off-window-counts-shown.md) —
  `RenderedAsk::whole` (`direct_agent/view.rs:1410`) compares an option only with its list, so with a wide sidebar in a
  small window a key can approve a request whose answers are outside the window (older than the range; elevated from
  reviewer's `other`).

- [`trailing-bulk-replace-loses-unpublished-conversation.md`](trailing-bulk-replace-loses-unpublished-conversation.md) —
  After a supervisor restart, if a direct agent's host dies while its output is replayed
  (`direct_agent/runtime.rs:3940`), bulk Replace sees no conversation and deletes a resumable session (or, after a
  failed Delete that ended the host, `KnownRun` forgets it, `:2800`; two faults; `R-XJFA6` may accept it; borderline,
  elevated from reviewer's `other`).

- [`trailing-enter-clear-acts-on-unseen-reconnect.md`](trailing-enter-clear-acts-on-unseen-reconnect.md) —
  `Slash::in_view` (`direct_agent/slash.rs:1592`) never checks the connection, so Enter on `/clear` right after a
  reconnect clears a conversation not shown yet and discards its queued prompts; #5999 refuses the same by click
  (`R-5NHH8` may accept it).

- [`trailing-clear-click-admitted-under-reconnect-card.md`](trailing-clear-click-admitted-under-reconnect-card.md) —
  `Slash::shown_over` (`direct_agent/slash.rs:1733`) accepts a frame drawn while the reconnect card still covered the
  new conversation, so a click as the card lifts can run `/clear` on it (the letter of `R-51AQN` is met; borderline).

- [`trailing-ambiguous-restart-loses-transcript.md`](trailing-ambiguous-restart-loses-transcript.md) — After a failed
  Restart that can't be confirmed cleaned up (`service/core/direct_agents.rs:4056`), the session loses sight of its
  transcript and queued prompts, and the next Restart ends the host that still holds them, without a word.

- [`trailing-closed-run-discards-later-in-flight-prompts.md`](trailing-closed-run-discards-later-in-flight-prompts.md) —
  `DirectAgentView::drop_unsendable` names only the first unanswered prompt when a direct agent ends; the others are
  neither counted nor kept in the prompt history (`direct_agent/view.rs:3092`).

- [`trailing-reattach-snapshot-before-old-link-removed.md`](trailing-reattach-snapshot-before-old-link-removed.md) —
  After a helm restart or a redialed host link, input on the old connection is accepted after the new snapshot is taken
  (`service/handlers.rs:1891`): a prompt runs after being handed back as not received, and a take-back loses its text.

- [`trailing-old-checkpoint-output-gap-ignored.md`](trailing-old-checkpoint-output-gap-ignored.md) — When a session from
  an older build is adopted, `on_restored` (`direct_agent/acp.rs:5236`) ignores the `OutputGap` its saved transcript can
  hold, so Allow can be offered on outdated details; `R-AE47K` accepts this on the untrue ground that no loss was
  recorded.

- [`trailing-bulk-replace-skipped-confirm-closes-tabs.md`](trailing-bulk-replace-skipped-confirm-closes-tabs.md) — With
  Skip session confirmations on, the marked bar's Restart/Replace ends open terminal tabs on one click
  (`session_list/bulk.rs:488`), while Delete now always asks; `R-HEN3Y` and `R-CR7XB` describe this without a reason.

- [`trailing-bind-run-clears-retracting-on-replacement.md`](trailing-bind-run-clears-retracting-on-replacement.md) —
  `DirectAgentView::bind_run` unconditionally clears `self.retracting = None` on replacement runs, silently losing a
  prompt if the host retracted it before Restart (so Restart emits no dropped-prompt warning).

- [`trailing-multiple-before-clear-in-flight-dropped.md`](trailing-multiple-before-clear-in-flight-dropped.md) —
  Multiple prompts in flight before `/clear` drop `before_clear[1..]` from `UNCERTAIN_ID` and `self.cleared`, and
  `direct_agent/tests.rs:9441` enshrines that omission.

- [`trash-delete-destroys-nested-archives.md`](trash-delete-destroys-nested-archives.md) — A checkout folder set inside
  `.farhelm-trash` is accepted (`service/core.rs:2807`), and permanently deleting the outer trash entry also destroys
  the trashed checkouts nested in it, which the user did not select.

- [`spare-cleanup-destroys-nested-checkouts.md`](spare-cleanup-destroys-nested-checkouts.md) — A checkout folder set
  inside `.farhelm-spares` is accepted, and every spare cleanup (`spare_checkouts.rs:518`) deletes the ready checkout
  whole, with the live checkouts and uncommitted work inside it.

- [`retried-credential-removal-skips-directory-sync.md`](retried-credential-removal-skips-directory-sync.md) — A retried
  credential removal (`service/credential_files.rs:283`) returns success on `NotFound` without syncing the directory, so
  after a crash a withdrawn token can return and stay (`R-XJFA6`/`R-DCCV6` may accept part).

- [`lost-microphone-discards-dictation.md`](lost-microphone-discards-dictation.md) — If a microphone disconnects or
  stalls mid-dictation, `voice.rs:205` drops up to ten minutes of recorded speech that is still intact in memory; no
  rule lists this as a discard (borderline `highest`/`other`, raised from `other`).

- [`double-click-delete-session-deletes-sandbox.md`](double-click-delete-session-deletes-sandbox.md) — If a sandbox
  disconnects while its session's Delete question is open, a double-click can also accept the whole-sandbox question
  that reopens in the same place (`session_list/environment_delete.rs:315`; timing unverified).

- [`approval-card-hides-initial-prompt.md`](approval-card-hides-initial-prompt.md) — In an ordinary window an approval
  card can hide the whole first message an agent wants to send, with no sign that there is one, while Allow stays in
  view (`approvals/card.rs:145`; heights estimated).

- [`approval-buttons-shift-without-pause.md`](approval-buttons-shift-without-pause.md) — The approval card's 700 ms
  pause ignores moves (`approvals/answers.rs:73`), so when a band above the terminal goes away in a narrow pane, a click
  aimed at Allow can land on Always allow (positions not measured).

- [`linux-card-answer-moves-focus-to-delete.md`](linux-card-answer-moves-focus-to-delete.md) — On Linux, clicking Deny
  on an approval card over a Delete sandbox question can move focus from Cancel to Delete with no ring, so the next
  Enter deletes the machine (`focus.rs:2071`; layout computed, not measured).

- [`approval-text-box-hides-lines-unmarked.md`](approval-text-box-hides-lines-unmarked.md) — An approval card shows at
  most six lines of an agent's command or prompt, draws nothing to say more are hidden, and allows it anyway
  (`components/scroll_box.rs:145`, `approvals/card.rs:661`; font metrics estimated).

- [`ctrl-c-interrupts-next-queued-turn.md`](ctrl-c-interrupts-next-queued-turn.md) — `DirectAgentView::interrupt`
  (`direct_agent/view.rs:4084`) cancels whichever turn is live, so Ctrl+C aimed at a turn that just ended stops the
  queued prompt that replaced it (`R-HCKBW` describes this without accepting it).

- [`set-aside-draft-lost-on-session-switch.md`](set-aside-draft-lost-on-session-switch.md) — `HistoryExit::apply`
  (`direct_agent/view.rs:1955`) keeps a set-aside draft only in the view's `cleared`, and `parks_on_switch` (`:2555`)
  ignores that, so opening another session and coming back loses it.

- [`recalled-agent-clear-runs-farhelm-clear.md`](recalled-agent-clear-runs-farhelm-clear.md) — `HistoryExit::apply`
  (`direct_agent/view.rs:1972`) drops an arrow pick when Ctrl+C saves the draft, so the agent's `/clear` recalled with
  Up runs Farhelm's and discards queued prompts (`R-F8PMQ` may accept it).

- [`history-walk-blocks-permission-arrows.md`](history-walk-blocks-permission-arrows.md) — `vertical`
  (`direct_agent/view.rs:4523`) skips the answer pick during a history walk but `submit` does not, so with an
  attachments-only prompt recalled, Down then Enter can approve instead of reject.

- [`second-enter-after-send-approves-request.md`](second-enter-after-send-approves-request.md) — `submit`
  (`direct_agent/view.rs:3764`) answers a waiting permission request as soon as the editor is empty, so a double Enter
  that sends a prompt also approves the request (`R-5NHH8` may accept part of it).

- [`replace-with-opens-other-sessions-launch.md`](replace-with-opens-other-sessions-launch.md) — open_replace_with and
  open_restart_with (launcher/entry.rs:271, 304) bring back any waiting launch before looking at the chosen session, so
  Replace with on B can open A's dialog, unnamed, and delete A (R-VXX1F; R-G2CDR covers only New and Clone).

- [`screen-reader-press-hits-control-on-top.md`](screen-reader-press-hits-control-on-top.md) — A screen reader's press
  is replayed as a click at the control's center, so for a covered or scrolled-away control it can allow an agent's
  request or delete a trashed folder (`vendor/gpui/src/window.rs:8329`; overlaps calculated).

- [`held-enter-on-session-row-types-into-agent.md`](held-enter-on-session-row-types-into-agent.md) — Holding Enter on a
  sidebar session or a terminal tab opens it and then sends repeated Enters to its agent, which can submit a draft or
  accept a prompt (`focus.rs:648`; `R-TJPYT`).

- [`held-enter-on-vanishing-control-types-into-agent.md`](held-enter-on-vanishing-control-types-into-agent.md) — Holding
  Enter on Allow, Clear or Dismiss sends the key's repeats to the open session's agent once the control goes and focus
  returns home (`focus.rs:2071`; `R-TJPYT` forbids it, `R-S0XCJ` may accept it).

- [`bulk-action-hits-session-just-unmarked.md`](bulk-action-hits-session-just-unmarked.md) — `bulk_lifecycle` and
  `bulk_start` (`session_list/bulk.rs:1047`, `:1384`) skip the still-marked check that Confirm makes, so an unasked
  Delete can remove a session unmarked just before (`R-5NHH8` may accept it; borderline).

- [`row-menu-shift-puts-delete-under-stop-click.md`](row-menu-shift-puts-delete-under-stop-click.md) — When a session
  ends while its row menu is open, the seen item vanishes (`session_list/menu.rs:1063`) and Delete slides under a click
  meant for Stop; an ended tabless session is then deleted unasked (overlap computed, not rendered).

- [`group-menu-shift-puts-ungroup-under-move-down.md`](group-menu-shift-puts-ungroup-under-move-down.md) — When a
  group's lower neighbor goes while its menu is open, Ungroup (`session_list/menu.rs:1339`) takes Move down's exact
  place and keyboard focus, so a click or Enter dissolves the group unasked (borderline; reviewer said `other`).

- [`approval-hides-right-to-left-prompt.md`](approval-hides-right-to-left-prompt.md) — On Linux, a long line that starts
  in Hebrew or Arabic is drawn almost entirely outside its box (`host_text.rs:262`), so an approval card asks the user
  to allow a prompt or command it does not show (`R-2Q33Z`).

- [`sent-dictation-lost-on-quick-switch.md`](sent-dictation-lost-on-quick-switch.md) — Switching session or tab right
  after Send, before the recorder hands over its last audio, silently discards the whole dictated prompt
  (`voice/controller.rs:521`; `R-MC1DX` and `R-D30DP` against `R-2P4J5`).

- [`dictation-lost-when-agent-exits.md`](dictation-lost-when-agent-exits.md) — If the agent exits, or the open session
  is deleted elsewhere, during dictation, up to ten minutes of unsent speech is discarded with no message
  (`voice/controller.rs:521`; `R-2P4J5` discards it on losing the target).

- [`long-title-hides-sandbox-delete-warning.md`](long-title-hides-sandbox-delete-warning.md) — A long session title
  squeezes the sandbox or container Delete warning to a line or two, hiding that the whole environment and its files go
  (`prompt.rs:1136`; `R-66F7N`; heights estimated).

- [`double-click-launch-answers-its-warning.md`](double-click-launch-answers-its-warning.md) — Double-clicking Launch
  can also press the confirming button of the YOLO or new-sandbox question that opens in its place
  (`launcher/view.rs:3351`; `R-4PAGG`, `R-1FQYB`; layout and timing unverified).

- [`enter-confirms-trash-delete-out-of-view.md`](enter-confirms-trash-delete-out-of-view.md) — In Trash's Delete all
  question, Home scrolls the focused 'Delete permanently' out of sight and Enter still deletes; other inline questions
  share it (`trash/dialog.rs:733`; `R-G9KB0`; overflow estimated).

- [`just-opened-tab-closed-uncounted.md`](just-opened-tab-closed-uncounted.md) — `DeleteGuard::for_session`
  (`farhelm-proto/src/lib.rs:3519`) and `stop::guard` protect open tabs only when the row listed none, so a second tab
  not listed yet is closed uncounted (`R-7KJS4` accepts nearly this).

- [`card-replace-ends-hidden-shell-tabs.md`](card-replace-ends-hidden-shell-tabs.md) — With Skip session confirmations
  on, Replace on the recovery card or in the header (`session_pane/card.rs:622`) ends running shell tabs that the card
  itself hides, against `R-MSEN9`; `R-CR7XB` may cover it.

- [`credential-delete-asks-nothing.md`](credential-delete-asks-nothing.md) — Credential Delete
  (`settings/credentials/editor.rs:255`) destroys a write-only saved token on one click, next to Cancel and Save, while
  recipe and custom agent Delete ask first (may be intended).

- [`held-sequence-end-key-reaches-agent.md`](held-sequence-end-key-reaches-agent.md) — `armed::on_key`
  (`templates/armed.rs:329`) ends a sequence without arming the held-key guard, so repeats of the closing Enter or
  Escape reach the focused agent and can answer its prompt or interrupt it (borderline `highest`/`high`).

- [`container-template-follows-host-to-new-machine.md`](container-template-follows-host-to-new-machine.md) —
  `Place::PodmanHost` holds only the host row's id (`templates/apply.rs:297`), so after adoption of a new identity a
  container template launches on the new machine unasked, recipe credentials included; recent setups follow too
  (`R-505C2`).

- [`failed-voice-upload-loses-recording.md`](failed-voice-upload-loses-recording.md) — `finished()` and `hand_over()`
  (`terminal/attachments.rs:1019`, `:1073`) keep no copy of a recording's bytes, so a failed upload or a session switch
  loses up to ten minutes of speech (borderline `highest`/`high`).

- [`second-close-click-ends-next-tab.md`](second-close-click-ends-next-tab.md) — With confirmations skipped, closing a
  tab slides the next tab's close button under a still pointer (`terminal/set.rs:1968`), so a second click ends that
  shell unasked (`R-MSEN9` or `R-5NHH8` may accept it; timing unmeasured).

- [`close-shortcut-ends-unseen-session-tab.md`](close-shortcut-ends-unseen-session-tab.md) — `SessionPane::park` never
  clears the parked set's `shown_choice` (`terminal/set.rs:2773`), so on return the close-tab shortcut can end a shell
  tab not yet on screen, unasked with confirmations skipped (`R-M0DN7`).

- [`cmd-w-after-tab-exit-deletes-session.md`](cmd-w-after-tab-exit-deletes-session.md) — Once the main terminal has
  shown for one frame, a Cmd+W aimed at a shell tab that just went deletes the session unasked with confirmations
  skipped (`terminal/set.rs:2782`; `R-X3S14` and `R-M0DN7` may accept it).

- [`tailscale-short-name-matches-self-reported-name.md`](tailscale-short-name-matches-self-reported-name.md) —
  `Status::resolve` (`ssh/tailscale.rs:681`) matches a short name against each node's self-reported HostName as well as
  its DNS name, so another tailnet node can block the host or receive its sign-in answers.

- [`withdrawn-github-token-stays-without-gh.md`](withdrawn-github-token-stays-without-gh.md) — On a recipe host without
  `gh`, `apply_github_token` (`credential_delivery.rs:2163`) installs the token but keeps the old Absent stamp, so
  choosing None again removes nothing and agents keep getting the token.

- [`lost-delivery-reply-keeps-withdrawn-credential.md`](lost-delivery-reply-keeps-withdrawn-credential.md) — On recipe
  hosts, `forgets_before_send` (`credential_delivery.rs:194`) keeps the old stamp while sending, so if an install lands
  but its reply is lost, switching back to None sends nothing and the credential stays in use.

- [`take-over-credential-cleanup-lost-on-restart.md`](take-over-credential-cleanup-lost-on-restart.md) — The credential
  cleanup owed after a Take over lives only in memory (`credential_delivery.rs:1000`), so a helm exit before it finishes
  leaves the other helm's API key or GitHub token in use with no warning.

- [`interrupted-delivery-leaves-token-copy.md`](interrupted-delivery-leaves-token-copy.md) — A credential delivery cut
  off partway leaves a temporary copy of the token on the host, and withdrawal deletes only the final file
  (`credential_delivery.rs:1983`, `credential_files.rs:277`).

- [`refused-linger-setup-hides-session-loss.md`](refused-linger-setup-hides-session-loss.md) — When a Linux host refuses
  lingering, setup says only 'starts at login, not at boot' (`provisioning/backend.rs:4115`), not that sessions there
  can end when the last login does, against `R-X1JQC`.

- [`proxy-password-special-character-unmasked.md`](proxy-password-special-character-unmasked.md) —
  `mask_proxy_credentials` (`environment/podman.rs:1922`) cuts the proxy URL at the first `/`, `?` or `#` before looking
  for `@`, so such a password appears unmasked in the shown and stored container setup failure.

- [`container-host-without-lingering-loses-sessions.md`](container-host-without-lingering-loses-sessions.md) — The
  container host check (`podman_probe.rs:1777`) ignores lingering, so on an account without it the containers and their
  agents are expected to stop when Farhelm's last SSH login ends; no warning is given.

- [`mac-uninstall-deletes-oddly-named-mount.md`](mac-uninstall-deletes-oddly-named-mount.md) — On a remote Mac,
  Uninstall's mount check (`provisioning/macos.rs:407`) silently skips a volume whose mount line has a second `on` or
  ` (`, so `rm -rf` deletes the files on it when it sits in Farhelm's folder (`R-KKKEH`).

- [`offline-uninstall-ends-surviving-sessions.md`](offline-uninstall-ends-surviving-sessions.md) — With the supervisor
  stopped and its unit file gone, Uninstall (`provisioning/service.rs:2522`) skips the session check and ends terminals
  and agents that outlived it, without a warning (`R-SJSYW`; `R-C8FF5` leaves it open).

- [`guarded-replace-remembers-host-chosen-wrapper.md`](guarded-replace-remembers-host-chosen-wrapper.md) — Replace as
  guarded instead sends the listed row's settings as the user's own (`replace_yolo.rs:275`, `sessions.rs:5174`), so a
  wrapper command a remote host or an agent chose becomes the helm-wide default (`R-0S4WZ`).

- [`import-question-omits-trust-and-commands.md`](import-question-omits-trust-and-commands.md) — The import question
  (`settings/transfer.rs:937`) doesn't say that the file turns on folder trust, 'without asking' host permissions, agent
  hook setup or post-clone commands (`R-D49ES` may accept it; borderline).

- [`folder-trust-off-lost-on-power-loss.md`](folder-trust-off-lost-on-power-loss.md) — `set_agent_trust`
  (`checkout_config.rs:1361`) saves at NORMAL sync, unlike the other trust revocations, so a power loss can turn folder
  trust back on after it was turned off (`R-7D4YH`; `R-ZVRRD` may accept it).

- [`sandbox-delete-removes-recipe-base-snapshot.md`](sandbox-delete-removes-recipe-base-snapshot.md) — Deleting a
  sandbox deletes every snapshot taken from it (`tensorlake/hosts.rs:683`, `orphans.rs:293`), including one the user
  made and a recipe uses as its base; the question names snapshots but not the recipe.

- [`agent-stop-approval-ends-newer-run.md`](agent-stop-approval-ends-newer-run.md) — An approved agent Stop
  (`agent_requests.rs:654`) carries no run or status guard, so Allow ends an agent restarted while the card waited
  (`R-2ABHP` and `R-1K60C` may specify it; borderline `highest`/`other`).

- [`invisible-characters-unescaped-in-approvals.md`](invisible-characters-unescaped-in-approvals.md) —
  `is_presentation_unsafe` (`farhelm-proto/src/text.rs:86`) leaves out variation selectors and other characters that
  draw as nothing, so an approval card can hide a difference in a command or folder, against `R-07RYQ`.

- [`claude-custom-settings-flag-overridden.md`](claude-custom-settings-flag-overridden.md) — Farhelm appends its own
  `--settings` after a user's in Claude Custom flags (`agent_kind/mod.rs:846`), and by R-KRQ5X Claude honors only the
  last, so the user's deny rules and guard hooks silently stop applying.

- [`startup-sweep-deletes-attachments-after-db-restore.md`](startup-sweep-deletes-attachments-after-db-restore.md) —
  After `supervisor.db` is restored from an older copy or goes missing, the next start deletes the attachments of every
  session it lacks (`attachments.rs:472`), even while their agents run; the app's own message advises such a restore.

- [`refused-restart-undo-wedges-session.md`](refused-restart-undo-wedges-session.md) — When `abort_relaunch` fails after
  a failed direct Restart (`service/core/direct_agents.rs:3923`), the session keeps a closed runtime: attach, Stop and
  Restart refuse until the supervisor restarts, and the transcript is then lost.

- [`restart-stops-hidden-working-agent-unasked.md`](restart-stops-hidden-working-agent-unasked.md) — After an older
  `supervisor.db` is restored, Restart on a session shown as ended stops its still-working agent without asking
  (`service/core.rs:13644`), although `R-9BG71` requires consent for a working agent.

- [`stale-allow-approves-reused-request-id.md`](stale-allow-approves-reused-request-id.md) — `DirectAgentHandle::input`
  (`direct_agent/runtime.rs:3218`) takes input from a view attached before a re-adoption, and permission IDs can repeat
  after an output gap (`direct_agent/acp.rs:4003`), so a late Allow can approve an unseen action.

- [`restart-unwritten-prompt-unnamed.md`](restart-unwritten-prompt-unnamed.md) — `Core::carried_run`
  (`direct_agent/runtime.rs:2321`) reports only queued prompts, not ones released but not yet written, so Restart shows
  such a prompt as sent although the agent never got it, and gives no warning.

- [`environment-delete-discards-checkout.md`](environment-delete-discards-checkout.md) — A Delete of one session in an
  environment that stays (`service/handlers.rs:1592`) discards the session's checkout instead of trashing it, as R-NZZMZ
  specifies and the confirmation says.

- [`waiting-delete-runs-after-takeover.md`](waiting-delete-runs-after-takeover.md) — A Delete waiting on a session's
  request fence (`service/handlers.rs:1371`) never checks the owner again, so it runs after another Farhelm takes the
  host over, and the take-over itself can release the fence.

- [`paste-keeps-hidden-interrupt-character.md`](paste-keeps-hidden-interrupt-character.md) — `PasteText`
  (`grid_input.rs:576`) removes only ESC, so a Ctrl+C hidden in pasted text reaches the terminal and can make bash or
  zsh run the lines after it without Enter (shown publicly for other terminals, CVE-2026-26982).

- [`refused-retry-marks-running-session-failed.md`](refused-retry-marks-running-session-failed.md) —
  `settle_create_refusal_retaining_session` (`supervisor/src/store.rs:4627`) ignores the generation, so a refused create
  retry can record 'no host left' on a restarted session (several faults; `R-XJFA6` may accept it).

## High priority: material UX degradation

- [`trailing-grok-enrichment-overwrites-resumable.md`](trailing-grok-enrichment-overwrites-resumable.md) —
  `evidence::at_admission` collapses `ConcurrentChange` and transient `io::Error` into `resumable = false` with
  `Ok(Accepted)`, durably withdrawing verified Grok Build 2.x Resume readiness and deleting waiting `enrichment.json`
  reports instead of returning `ErrorKind::Internal` for retry.

- [`trailing-retired-grok-launcher-search-hides-grok-build.md`](trailing-retired-grok-launcher-search-hides-grok-build.md)
  — `launcher/search.rs:608` keeps a retired `inputs.harness` active for search scoping on the Agent tab, so typing
  `grok` while replacing or cloning an old Grok session enters `Scope::Model`, hides Grok Build 2.x, and shows "No model
  matches" (borderline `high`/`other`).

- [`trailing-direct-agent-top-link-overlay-collision.md`](trailing-direct-agent-top-link-overlay-collision.md) — In
  `DirectAgentView::render`, `body` has no `.overflow_hidden()` and paints `link_message`/`tunnel_notice` before `pill`
  and `strip` while `ask_bar` has no opaque background, causing downward overflow behind permission text and
  pointer/visual collision over Dismiss at 44 px height (borderline `high`/`other`).

- [`trailing-parked-direct-agent-stops-pruning.md`](trailing-parked-direct-agent-stops-pruning.md) — `card::Follow`
  (`session_pane/card.rs:361`) watches only `local_state::selected(cx)`, so after any normal store push on the active
  session, parked direct-agent sets are no longer pruned when deleted, retired, or entering recovery (borderline
  `high`/`other`).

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

- [`trailing-direct-agent-role-label-missing-aria-value.md`](trailing-direct-agent-role-label-missing-aria-value.md) —
  The direct-agent pane's connecting placeholder (`CONNECTING_ID`, `Role::Status`) has no value and no live setting, so
  nothing announces it (`R-R6TZG`; borderline `high`/`other`).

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

- [`question-consequences-silent-to-screen-readers.md`](question-consequences-silent-to-screen-readers.md) — Questions
  such as Delete, Stop and Replace draw their consequence lines as bare text, so a screen reader gets the title and
  buttons but not the warning (`prompt.rs:1135`, `components/dialog.rs:453`; `R-R6TZG`; could be `highest`).

- [`one-line-code-fence-hides-reply-text.md`](one-line-code-fence-hides-reply-text.md) — `ReplyBlocks::read`
  (`direct_agent/transcript.rs:2676`) takes any line starting with three backticks as a fence, so a one-line fenced
  command vanishes from the reply and later text is drawn as code (`R-Z6HX9`).

- [`refused-permission-answer-locks-ask-bar.md`](refused-permission-answer-locks-ask-bar.md) — `DirectAgentView::answer`
  (`direct_agent/view.rs:4156`) stays set after the host refuses a permission answer, so the ask bar is dead until the
  view reattaches while the agent keeps waiting.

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
  notice's Dismiss (main_view.rs:634) withdraws only the banner; the launcher stays held, so quick-launch chords and
  Cmd+J do nothing without a word until New or a similar action brings the old launch back.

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

- [`update-ignores-xdg-state-folder.md`](update-ignores-xdg-state-folder.md) — Discovery never learns a supervisor's
  real data folder (`provisioning/backend.rs:2966`), so Update of a host using `XDG_STATE_HOME` sets up its service on
  `~/.local/state/farhelm` and the host stops answering or stays old (`R-PHV9M`).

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

- [`pi-omp-restart-lost-on-read-failure.md`](pi-omp-restart-lost-on-read-failure.md) — A read error on a Pi or OMP
  session file at Restart permanently withdraws Resume (`service/core.rs:8282`), where `R-816JY` says to refuse, ask for
  a retry and keep it, as Codex and Grok do; the Pi and OMP rules disagree with it.

- [`claude-remapped-home-restart-starts-fresh.md`](claude-remapped-home-restart-starts-fresh.md) — If a wrapper gives
  Claude a different view of its home, Restart can't see the saved transcript, silently starts a new conversation and
  clears the saved link (`service/core.rs`, `R-JVJKA` calls it a known gap without a reason).

- [`prompt-released-as-restart-closes-shown-sent.md`](prompt-released-as-restart-closes-shown-sent.md) — `on_event`
  (`direct_agent/runtime.rs:4334`) still feeds a closed runtime, so a turn ending as Restart closes the run releases a
  queued prompt that is carried as sent, never sent and not named (`R-ACCKR`).

- [`restored-db-hides-newer-run-and-fails-restart.md`](restored-db-hides-newer-run-and-fails-restart.md) — After an
  older `supervisor.db` is restored, a session restarted since is listed as ended while its agent runs, and Restart
  stops that agent, then fails on the old run's launch record (`service/core/host_launch.rs:616`).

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
  Spec text: the `R-47Y29` summary omits a detail obligation (the unchanged-at-release refusal), and
  `direct_agent/CONTRACT.md` `R-99F5K` still contradicts `R-47Y29`, `R-SZ05K`, and `R-NFHM0`.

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
  after adding `R-BW23J`, `hosts/CONTRACT.md` omits `destructive-consent`, and it, `hosts/terminal/CONTRACT.md` and
  `host_handover/CONTRACT.md` omit `sessions-delete`, after adding no-tabs Delete rules.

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
  — Spec manifests: splitting `settings/` (`#5461`) dropped `security` and `tensorlake` routing from `settings`,
  `settings/ntfy`, `settings/credentials`, and `settings/recipes`.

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

- [`trailing-checkout-bytes-lower-bound-single-title.md`](trailing-checkout-bytes-lower-bound-single-title.md) —
  checkout_bytes_lower_bound omits mirroring single-sided title/github_checkout.title that create_in_session_sandbox
  copies before computing client_identity.

- [`trailing-checkpoint-launch-plan-unbounded.md`](trailing-checkpoint-launch-plan-unbounded.md) — Checkpoint restore
  bounds StartupStep::Prompt to 64 KiB but leaves LaunchPlan fields (initial_prompt, cwd, system_prompt_append)
  completely unbounded.

- [`trailing-codex-home-probe-hangs-on-error.md`](trailing-codex-home-probe-hangs-on-error.md) — Home probe hangs for
  full 30s timeout and misreports TimedOut when app-server answers id 0 without a usable codexHome.

- [`trailing-codex-row-gone-cleanup-strands-profile-record.md`](trailing-codex-row-gone-cleanup-strands-profile-record.md)
  — Row-gone cleanup paths call remove_profile_best_effort, permanently stranding .codex-profile records in
  state_dir/launch on transient unlink errors.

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

- [`trailing-direct-lines-feed-overlong-whole-json.md`](trailing-direct-lines-feed-overlong-whole-json.md) — Lines::feed
  re-buffers and can accept trailing JSON objects from discarded overlong stdout lines.

- [`trailing-drift-codex-home-login-shell-escape.md`](trailing-drift-codex-home-login-shell-escape.md) — Private-home
  Codex drift cases regress CODEX_HOME isolation when login-shell startup files export CODEX_HOME.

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

- [`trailing-launcher-recent-footer-missing-live-value.md`](trailing-launcher-recent-footer-missing-live-value.md) — The
  headings "Custom approval flags" and "Wrapper prefix" in the recent setup footer have no role, so a screen reader gets
  the values without them.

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

- [`trailing-tunnel-consent-refusal-missing-aria-value.md`](trailing-tunnel-consent-refusal-missing-aria-value.md) — The
  reason a tunnel consent save was refused is readable but no longer an alert, so nothing announces it (R-R6TZG).

- [`trailing-tunnel-open-clears-failures-before-consent.md`](trailing-tunnel-open-clears-failures-before-consent.md) —
  Declining the tunnel consent warning clears an earlier undismissed tunnel failure notice.

- [`trailing-tunnel-open-refusal-overwrites-busy.md`](trailing-tunnel-open-refusal-overwrites-busy.md) — Refused tunnel
  open overwrites a busy refusal from a concurrent close or Cmd-click.

- [`trailing-v3-golden-checkpoints-not-adopted.md`](trailing-v3-golden-checkpoints-not-adopted.md) — Format 3 golden
  blobs for /clear and Restart are never adopted by a runtime, leaving R-AE47K unsatisfied for the current format.

- [`trailing-closed-run-cutoff-retraction-maybe-sent.md`](trailing-closed-run-cutoff-retraction-maybe-sent.md) —
  `DirectAgentView::settle_stale` names a take-back it can't settle by ID (earlier rows trimmed, or a prompt saved
  without an ID) in the open-run note even on a closed run, asking to attach files again with no editor, and
  `drop_unsendable` overwrites that note when another prompt was cut off. With an earlier note up, the prompt is only
  counted and its text never shown.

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

- [`trailing-screenshot-scenes-stale-5669-waits.md`](trailing-screenshot-scenes-stale-5669-waits.md) — Maintainer
  tooling: 15 scenes in `docs/gpui/screenshot-scenes.json` still wait (`--text`/`--gone`) on pre-`#5669` strings across
  launcher/templates, Containers settings, session list/sort menus, Add host, host menu, host settings, and host
  remove/uninstall.

- [`trailing-hardcoded-provider-wording-outside-env-ui.md`](trailing-hardcoded-provider-wording-outside-env-ui.md) —
  Shared UI modules (launcher, Settings, notices, session list/pane, and `hosts/identity/phase.rs`) hardcode "sandbox or
  container", "Tensorlake, Podman, or both", and "Container is stopped" outside `environment_ui.rs`
  (`R-C2J4H`/`R-48XTJ`).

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
  `named_text` in `direct_agent/view.rs` still says `Up` in `Unsent::Named` notes about refused and taken-back prompts
  after the editor closes.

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

- [`trailing-output-gap-does-not-end-sending.md`](trailing-output-gap-does-not-end-sending.md) —
  `DirectAgentView::output` ends `Sending` only on `NoticeKind::OutputLost`, not on `DirectAgentOutput::OutputGap`,
  while `acp.rs` emits the notice only when a turn is open, keeping `Sending` spinning across idle output gaps
  (`R-P2FZ3`, `R-F20D9`).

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

- [`trailing-guarded-clear-trusts-mode-before-gap.md`](trailing-guarded-clear-trusts-mode-before-gap.md) —
  `clear_cut_short` (`direct_agent/acp.rs:4800`) lets a Guarded `/clear` go on when output is lost before its model or
  effort step is sent, so a held prompt can go out on a permission mode reported before the loss.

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

- [`trailing-pinned-heading-threshold-jump.md`](trailing-pinned-heading-threshold-jump.md) — Whether table titles are
  pinned is decided twice from differently rounded heights (`direct_agent/view.rs:8691`), so on a fractional scale a
  heading of exactly a quarter of the view can make the transcript jump on each redraw.

- [`trailing-sideways-swipe-test-cannot-scroll.md`](trailing-sideways-swipe-test-cannot-scroll.md) — Test gap:
  `a_sideways_swipe_pans_one_table` (`direct_agent/tests/tables.rs:168`) asserts that the transcript stays put, but its
  content seems to fit on screen, so the check cannot fail (sizes estimated, not measured).

- [`trailing-status-lines-read-twice.md`](trailing-status-lines-read-twice.md) — Since #6000, about 20 status, alert and
  note lines (such as `launcher/view/placement.rs:289`) expose the same sentence twice to screen readers; the plan chose
  this for status regions on purpose, and nobody has listened to it.

- [`trailing-records-retries-outlast-a-minute.md`](trailing-records-retries-outlast-a-minute.md) — Maintainer tooling:
  the records retries (`xtask/src/records/backup.rs:216`, `retry.rs`) bound only the waits, so a server that hangs keeps
  a command, and its slot's lock, busy for 8 minutes or more instead of about one.

- [`trailing-add-sandbox-answer-survives-import.md`](trailing-add-sandbox-answer-survives-import.md) —
  `start_tensorlake_add` (`tensorlake_add.rs:1057`) does not check for an import, so if the app loses its connection
  during one, an Add sandbox answer can record the old recipe's snapshot on the imported recipe of the same name.

- [`trailing-raw-input-approval-spec-conflict.md`](trailing-raw-input-approval-spec-conflict.md) — `R-2G0T3` accepts
  approvals that don't show parameters found only in `rawInput` or `_meta`, but the governing product rule `R-N40W8`
  still promises the exact action, and the ask bar doesn't say anything was left out.

- [`trailing-refused-host-unknown-product-spec-conflict.md`](trailing-refused-host-unknown-product-spec-conflict.md) — A
  session whose agent host is refused for good now lists as Unknown even after a recorded exit, but `R-CZ0W6` and
  `R-4MQ7F` still promise the known status is kept.

- [`trailing-bulk-replace-refused-host-generic-error.md`](trailing-bulk-replace-refused-host-generic-error.md) —
  `check_bulk_replace` answers a permanently refused agent host with "couldn't verify … try again"
  (`service/core.rs:14654`), which never helps, while Stop, Restart and Delete name the cause and the way out.

- [`trailing-retired-run-single-change-test-gap.md`](trailing-retired-run-single-change-test-gap.md) —
  `retiring_a_run_publishes_its_final_status_with_the_link` (`direct_agent/runtime/tests.rs:2760`) would also pass if
  the gone link and the final status arrived in two changes.

- [`trailing-lost-refusals-count-toward-queue-limit.md`](trailing-lost-refusals-count-toward-queue-limit.md) — Large
  prompts whose refusals were dropped stay in flight and count in `queue_would_refuse` (`direct_agent/view.rs:3387`), so
  the app refuses a prompt an idle agent would take, contradicting `R-A70GF`.

- [`trailing-mapped-loopback-link-opens-mac-server.md`](trailing-mapped-loopback-link-opens-mac-server.md) —
  `loopback_port` (`farhelm-grid-model/src/links.rs:120`) does not count `[::ffff:127.0.0.1]` as loopback, so a remote
  session's link in that form opens on the Mac with no wrong-machine warning.

- [`trailing-linux-remote-loopback-link-unwarned.md`](trailing-linux-remote-loopback-link-unwarned.md) —
  `Tunnels::destination` opens every loopback link directly off a Mac (`terminal/tunnels.rs:569`), also for remote
  sessions, and the new test's stated reason for that is untrue on Linux.

- [`trailing-skipped-delete-of-refused-host-shows-no-status.md`](trailing-skipped-delete-of-refused-host-shows-no-status.md)
  — A session whose agent host is refused for good shows a blank status (`session_list/status.rs:324`), so with Skip
  session confirmations on, one click deletes it and ends an agent nothing said might still run.

- [`trailing-launcher-search-farhelm-picks-antigravity.md`](trailing-launcher-search-farhelm-picks-antigravity.md) —
  Since the rename to "Antigravity (Farhelm)", launcher searches such as `helm` or `farhelm` preselect that agent ahead
  of matching folders and hide the session-name row (`launcher/search.rs:510`).

- [`trailing-antigravity-prompt-after-bare-delimiter.md`](trailing-antigravity-prompt-after-bare-delimiter.md) —
  `prepare_launch` appends `--prompt-interactive=` after the user's own `--` (`service/core.rs:16113`), so an
  Antigravity session with a bare `--` in Custom flags likely doesn't get its first message (vendor handling
  unverified).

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

- [`mac-older-mtime-disowns-checkout.md`](mac-older-mtime-disowns-checkout.md) — `same_directory`
  (`working_copies.rs:593`) requires an unchanged creation time, which macOS may move back when an older modification
  time is set, so Restart and archiving are refused for good (APFS behavior unverified).

- [`environment-delete-false-trash-failure.md`](environment-delete-false-trash-failure.md) — An environment Delete that
  discards its checkout (`service/teardown.rs:947`) never marks its journal-to-queue window, so a trash listing at that
  moment records a false cleanup failure and a bell notice.

- [`unmounted-root-forgets-spare-location.md`](unmounted-root-forgets-spare-location.md) — `open_namespace`
  (`spare_checkouts.rs:505`) takes an unmounted checkout root's empty mount point as proof that the spare is gone, so
  the record is dropped and a full clone stays on the disk for good.

- [`undeletable-spare-blocks-preparation.md`](undeletable-spare-blocks-preparation.md) — One spare that cannot be
  removed (over 32 folders deep, or with a mount inside) makes `sweep_namespace` (`spare_checkouts.rs:557`) fail every
  time, which ends spare preparation and cache cleanup for that repository.

- [`bulk-trash-failure-test-uses-own-helper.md`](bulk-trash-failure-test-uses-own-helper.md) — Test gap:
  `bookkeeping_failure_is_reported_without_losing_batch_results` (`checkout_trash.rs:1973`) counts an issue that its
  `#[cfg(test)]` helper pushes, so the shipped reporting R-VE242 describes is unchecked.

- [`supervisor-stop-discards-ready-spare.md`](supervisor-stop-discards-ready-spare.md) — A supervisor stop during a
  cache-only background attempt makes `keep_ready` false (`service/spare_builder.rs:407`), so a finished, wanted ready
  checkout is deleted and the next launch does a full clone.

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

- [`long-final-message-drops-stop-hook-report.md`](long-final-message-drops-stop-hook-report.md) — `hook.rs:175` refuses
  hook payloads over 64 KiB, so a turn that ends with a very long message loses its Stop report; after a Codex `/clear`
  that likely leaves Restart unavailable until a shorter turn ends.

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

- [`trace-metadata-size-test-is-tautology.md`](trace-metadata-size-test-is-tautology.md) — Test gap:
  `persistent_metadata_validation_covers_the_longest_final_variants` (`farhelm-testtrace/src/persistence.rs:1137`)
  asserts something true by construction, so a variant missing from the size check goes unnoticed.

- [`full-trace-storage-fails-log-checking-tests.md`](full-trace-storage-fails-log-checking-tests.md) — Maintainer
  tooling: `LossCounters::is_complete` (`farhelm-testtrace/src/lib.rs:523`) counts disk-only losses, so full trace slots
  or rotated trace files fail log-checking tests whose in-memory log is complete.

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

- [`host-add-approval-contact-test-gap.md`](host-add-approval-contact-test-gap.md) — Test gap:
  `agent_listing_real_stack.rs:393` only checks that an unreachable address stays unlisted, so a helm that began
  contacting the host on approval alone would pass.

- [`upload-slot-test-never-fills-connection.md`](upload-slot-test-never-fills-connection.md) — Test gap:
  `a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends` (`attachment_uploads.rs:1911`) opens one
  transfer and never tries a ninth, so freeing the slot at commit would pass.

- [`empty-chunk-flood-test-paced.md`](empty-chunk-flood-test-paced.md) — Test gap:
  `an_empty_chunk_flood_does_not_defeat_the_stall_timeout` (`attachment_uploads.rs:2027`) waits 50 ms between chunks, so
  reordering the select that protects the deadline would pass.

- [`upload-abort-log-untested.md`](upload-abort-log-untested.md) — Test gap:
  `the_transfer_trail_carries_identifiers_and_byte_counts` (`attachment_uploads.rs:2371`) triggers a failed commit, not
  an abort, and looks for leaked content only in events it picked by message.

- [`impersonation-test-ignores-forwarding.md`](impersonation-test-ignores-forwarding.md) — Test gap:
  `a_peer_may_not_ask_as_another_session` (`agent_relay.rs:679`) checks only the error, so relaying another session's
  request to the helm before refusing it would pass.

- [`codex-nested-pending-clear-test-gap.md`](codex-nested-pending-clear-test-gap.md) — Test gap: while a cleared Codex
  conversation is pending, `codex_identity.rs:1181` sends a nested report that is invalid anyway and never compares the
  binding, so a takeover would pass.

- [`oversize-upload-test-ignores-writes.md`](oversize-upload-test-ignores-writes.md) — Test gap:
  `an_upload_past_its_declared_size_is_aborted_before_the_bytes_land` (`attachment_uploads.rs:506`) checks neither
  writes nor acks, so writing first and aborting after would pass.

- [`delete-upload-wait-untested.md`](delete-upload-wait-untested.md) — Test gap:
  `a_delete_cancels_and_waits_for_every_upload_of_its_session` (`attachment_uploads.rs:2138`) would pass if Delete
  signalled the uploads and did not wait for them.

- [`codex-compact-assertion-runs-early.md`](codex-compact-assertion-runs-early.md) — Test: the compact step at
  `codex_identity.rs:1469` does not wait for the refusal it is about; an earlier step of the same test (1337-1391)
  already proves the property, so the assertion is redundant.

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

- [`codex-drift-single-enter-lost.md`](codex-drift-single-enter-lost.md) — Maintainer tooling: `send_prompt`
  (`drift/mod.rs:1065`) sends one Enter, while `screen_status.rs` records that Codex 0.175.0 drops an Enter in its first
  seconds, so a check can fail with no drift.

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

- [`killed-test-leaves-supervisor.md`](killed-test-leaves-supervisor.md) — Maintainer tooling:
  `spawn_supervisor_process` (`e2e/harness.rs:696`) relies on `kill_on_drop`, so a test killed with SIGKILL leaks its
  `supervisor run`, and the dead-run sweep never ends it.

- [`ordered-wait-test-in-order-only.md`](ordered-wait-test-in-order-only.md) — Test gap:
  `wait_for_after_matches_across_chunk_boundaries` (`e2e/harness.rs:3454`) feeds only the right order, so a helper that
  ignored order would pass and callers could type before the prompt is up.

- [`mouse-mode-forwarding-untested.md`](mouse-mode-forwarding-untested.md) — Test gap: the mapping in `terminal_state`
  (`grid_output.rs:541`) could swap mouse modes or always send Off unnoticed; the `mouse-modes` fixture written for it
  is unused.

- [`agent-relay-fixture-unused.md`](agent-relay-fixture-unused.md) — Spec text and fixture: no test runs the fake
  agent's `agent-relay` script (`fake_agent.rs:539`), which `R-1W173` calls the relay tests' only stand-in.

- [`restart-seed-wait-untested.md`](restart-seed-wait-untested.md) — Test gap: `R-E956A` cites two tests
  (`host_relaunches.rs:1786` and a direct `history_seed` call), but neither depends on the wait in `restart_seed`, nor
  on its five-second bound.

- [`restart-stop-tab-fence-untested.md`](restart-stop-tab-fence-untested.md) — Test gap: both tests `R-Z1G1R` cites
  (`host_relaunches.rs:401`) finish the stop before releasing the Restart, so removing `fence_republished_tabs` would
  pass.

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

- [`argv-witness-drops-empty-arguments.md`](argv-witness-drops-empty-arguments.md) — Test gap: `decode_generation_argv`
  (`structured_launches.rs:838`) filters out empty words, so an empty argument added to an agent's launch passes every
  exact comparison; unit tests cover the steps.

- [`reboot-retry-identity-unchecked.md`](reboot-retry-identity-unchecked.md) — Test gap: `create_idempotency.rs:868`
  checks only that one live session exists, so a retry that replaced the listed session, and lost a name the user gave
  it, would pass.

- [`scoped-tests-skip-process-sweep.md`](scoped-tests-skip-process-sweep.md) — Test gap: Stop, Delete, Restart and
  tab-close tests (`wrapper_launch.rs:831`, `terminal_tabs.rs:618`, `marker_model.rs:33`, `restart_with_resume.rs:1023`)
  leave scopes on, so the marker sweep they name goes untested.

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

- [`extra-slash-hides-link-login-details.md`](extra-slash-hides-link-login-details.md) — `Scanner::scheme`
  (`link_claims/scan.rs:388`) reads an empty site when `https:` is followed by three slashes, so a label such as
  `https:///paypal.com@evil.test/x` gets none of the warnings `R-S42ZX` always promises.

- [`backslash-path-matches-any-page.md`](backslash-path-matches-any-page.md) — `accept()` (`link_claims/scan.rs:735`)
  does not count `\` as the start of a path, so link text such as `github.com\good-org` is taken as a bare site name and
  matches any page there without a warning (`R-38NZE`).

- [`site-name-joined-to-next-row-words.md`](site-name-joined-to-next-row-words.md) — `separates()`
  (`link_disclosure.rs:633`) joins a row holding only `paypal.com` to `Login here` below it, so the link text names no
  site and a link elsewhere gets no warning (`R-4880G` and `R-6P3VV` conflict).

- [`joined-rows-silence-mismatch-warning.md`](joined-rows-silence-mismatch-warning.md) — `judge_complete`
  (`link_disclosure.rs:598`) drops a mismatch when the joined rows mention no address at all, so `Sign in/` above
  `paypal.com` silences the warning for a link that goes elsewhere (`R-6P3VV`).

- [`hyphen-after-site-name-hides-it.md`](hyphen-after-site-name-hides-it.md) — `NAME` (`link_claims/scan.rs:42`) takes a
  trailing hyphen into the host, so `paypal.com-` or `paypal.com--Sign` names no site and gets no warning, while a
  leading hyphen (`-github.com`) warns falsely (`R-4880G`).

- [`cjk-text-touching-site-name-misjudged.md`](cjk-text-touching-site-name-misjudged.md) — `NAME`
  (`link_claims/scan.rs:42`) takes Japanese or Chinese letters into a bare host, so `paypal.com` followed by such text
  gets no warning, and honest text before `github.com` warns falsely (`R-4880G`).

- [`all-lookalike-site-name-not-in-accepted-misses.md`](all-lookalike-site-name-not-in-accepted-misses.md) —
  `lookalike_ending` (`link_claims/scan.rs:285`) needs one ASCII letter, so a site name spelled entirely in look-alike
  Cyrillic or Greek gets no warning; the code calls this accepted, but `R-6KVKF` doesn't list it.

- [`control-character-hides-site-name.md`](control-character-hides-site-name.md) — The link check keeps control
  characters (`link_claims/fold.rs:100`) that the screen drops, so a compromised supervisor can show `paypal.com` in
  link text without a warning; ordinary programs can't do this.

- [`hangul-filler-hides-site-name.md`](hangul-filler-hides-site-name.md) — `separates()` (`link_claims.rs:212`) treats
  the invisible Hangul filler U+1160 as a space, so a link that shows `paypal.com` on screen reads as two harmless words
  and gets no warning (`R-S42ZX`).

- [`email-with-question-mark-warns-as-login.md`](email-with-question-mark-warns-as-login.md) — `suppressed()`
  (`link_claims/scan.rs:267`) takes any `?` after an email address as proof of login details, so honest link text such
  as `Ask alice@example.com?` gets the login-details warning (`R-FGVP1`).

- [`colon-after-site-name-warns.md`](colon-after-site-name-warns.md) — `accept()` (`link_claims/scan.rs:735`) stops
  treating `github.com:` or `github.com?` as a bare site name, so honest link text such as `Repos on github.com:` warns
  about a page on that site (`R-38NZE`).

- [`apostrophe-after-site-name-warns.md`](apostrophe-after-site-name-warns.md) — A bare address runs on through `'`,
  `(`, `[`, `&` and dashes (`link_claims/scan.rs:786`), so honest link text such as `GitHub.com's issue tracker` or
  `GitHub.com(docs)` warns about its own site (`R-4880G`).

- [`code-names-count-as-sites.md`](code-names-count-as-sites.md) — `EXCLUDED` (`link_claims/endings.rs:40`) leaves out
  endings such as `id`, `is`, `it`, `to` and `br`, so links labelled `user.id`, `expect.to` or `app.js.br` warn that
  they name another address (`R-FGVP1`).

- [`cleared-scrollback-moves-selection.md`](cleared-scrollback-moves-selection.md) — After `CSI 3 J`, or an attach with
  no scrollback, the client numbers the screen from 0 (`farhelm-grid-model/src/lib.rs:485`), so the first scroll moves
  or drops a selection and copying takes the wrong text.

- [`dot-lookalikes-missing-from-table.md`](dot-lookalikes-missing-from-table.md) — `lookalike()`
  (`link_claims/fold.rs:55`) knows four characters that look like a full stop but not others such as U+A4F8, so a site
  name written with one of them names no address and gets no warning (`R-S42ZX`).

- [`thai-vowel-host-warns-as-disguised.md`](thai-vowel-host-warns-as-disguised.md) — `Folded::new`
  (`link_claims/fold.rs:119`) counts the Thai vowel U+0E33 and Lao U+0EB3 as disguises, so a link whose text is exactly
  its own Thai or Lao address always warns about look-alike characters (`R-S42ZX`).

- [`cjk-text-after-url-warns.md`](cjk-text-after-url-warns.md) — The link check ends an address only at a space
  (`link_claims/scan.rs:782`), so a URL followed by a Chinese comma and more words warns on an honest link, and for a
  bare site even claims look-alike characters.

- [`zero-width-letter-hides-site-name.md`](zero-width-letter-hides-site-name.md) — The link check keeps zero-width
  letters such as U+1161 (`link_claims/fold.rs:94`) that the terminal clips away, so text that shows `paypal.com` has an
  unknown ending and gets no warning (`R-S42ZX`).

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

- [`selection-off-by-rows-during-scroll.md`](selection-off-by-rows-during-scroll.md) — New history advances row numbers
  before its frame moves the rows (`farhelm-grid-model/src/lib.rs:376`), so a selection that starts or ends in that gap
  silently copies lines a few rows off.

- [`bold-markdown-address-keeps-asterisk.md`](bold-markdown-address-keeps-asterisk.md) — The last character class of
  `URLS` (`farhelm-grid-model/src/links.rs:23`) allows `*`, so clicking `**https://example.test/a**` opens `.../a*`, and
  a bold `http://localhost:5173` is not a link.

- [`program-broken-address-opens-first-row.md`](program-broken-address-opens-first-row.md) — `url_window`
  (`farhelm-grid-model/src/links.rs:525`) joins only rows the terminal wrapped, so an address a program breaks across
  rows itself is offered, and opens, as just its first row.

- [`selection-slides-during-scrollback-resend.md`](selection-slides-during-scrollback-resend.md) — While scrollback is
  resent after a resize, each piece renumbers the screen (`farhelm-grid-model/src/lib.rs:485`), so a selection made on
  the screen slides onto old lines and copying takes those.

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

- [`approval-refused-as-host-drops-shows-nothing.md`](approval-refused-as-host-drops-shows-nothing.md) — Always allow or
  Tunnel and open pressed as the asking host disconnects is refused with a 409, but the card vanishes as if it had
  worked (`approvals/answers.rs:199`; `R-0GZCQ`).

- [`approval-card-draws-every-prompt-line.md`](approval-card-draws-every-prompt-line.md) — An agent's prompt of up to
  about 65,000 line breaks makes its approval card lay out one element per line on every frame (`approvals/card.rs:668`;
  slowdown not measured).

- [`agent-host-remove-card-words-differ.md`](agent-host-remove-card-words-differ.md) — An agent's host remove card words
  the consequence differently from the app's Remove question, although `R-H5QRN` says it repeats that question's words
  (`approvals/model.rs:1209`).

- [`stale-tunnel-busy-line-hides-refusal.md`](stale-tunnel-busy-line-hides-refusal.md) — After a second Tunnel and open
  press, the card keeps saying that another tunnel action is in progress, and that line hides the reason if the card's
  own answer is then refused (`approvals/region.rs:310`; `R-0GZCQ`).

- [`approval-cards-cover-tabs-of-unlisted-session.md`](approval-cards-cover-tabs-of-unlisted-session.md) — On a host
  with over 500 sessions, an open session that falls off the listing gets approval cards over its header and tabs
  instead of below them (`approvals/region.rs:623`; `R-PMH0P`).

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

- [`some-menus-ignore-home-and-end.md`](some-menus-ignore-home-and-end.md) — Home and End work in session menus but not
  in the host, Help, update and template number-key menus, which don't add the shared handler
  (`components/menu_keys.rs:55`; `R-TB8SP`).

- [`menu-help-never-reaches-screen-readers.md`](menu-help-never-reaches-screen-readers.md) — Menu items don't expose
  their hover help, so a screen reader isn't told why a host's Suspend or Resume is off, or that Adopt clears its
  credentials and tunnels (`components/menu_item.rs:441`; `R-R6TZG`).

- [`launcher-tab-strip-rule-stale.md`](launcher-tab-strip-rule-stale.md) — Spec text: `R-XBXJ6` says the launcher draws
  its own Agent/Command tab strip, but the code uses the shared `TabStrip`, and the rule's cited test covers a stand-in
  tab (`components/CONTRACT.md:422`).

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

- [`permission-click-lost-as-warning-expires.md`](permission-click-lost-as-warning-expires.md) — When the launcher's red
  permission warning times out between press and release, the permission choice's click is dropped and the form jumps up
  (`launcher/view/escalation.rs:291`).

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

- [`fold-double-click-opens-moved-link.md`](fold-double-click-opens-moved-link.md) — The fold click handler
  (`direct_agent/view.rs:6955`) holds back moved links only for tool calls and groups, so double-clicking a thought, a
  recording or `… N more lines` can open a web address (`R-NFHM0`).

- [`prompt-mid-code-block-breaks-rendering.md`](prompt-mid-code-block-breaks-rendering.md) — Text the agent finishes
  after a mid-turn prompt starts a new reply (`direct_agent/transcript.rs:1032`) that has forgotten the open code block,
  so code reads as prose and the next answer as code (`likely`).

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

- [`returned-prompt-count-clipped.md`](returned-prompt-count-clipped.md) — The returned-prompt notes
  (`direct_agent/view.rs:8801`) put the count of other prompts after a quote and clip to two lines, so a long first line
  hides the count (also in `TODO.md`, "Plan follow-ups").

- [`key-press-helper-self-test-cannot-fail.md`](key-press-helper-self-test-cannot-fail.md) — Test gap:
  `self_tests::keys_checks` (`test_support.rs:1722`) panics in the check that `show_next_frame` makes before any key is
  sent, so `keys` could lose its own check unnoticed.

- [`experimental-badge-highlight-not-pictured.md`](experimental-badge-highlight-not-pictured.md) — Test gap: the
  experimental-agent launcher scenes (`goldens/launcher.rs:879`) claim to pin the inverse badge on a marked or
  highlighted row, but never highlight one.

- [`flags-block-and-divider-ring-not-pictured.md`](flags-block-and-divider-ring-not-pictured.md) — Test gap:
  `CustomFlags` (`components/custom_flags.rs:26`) and the divider's focus ring (`components/divider.rs:229`) have no
  golden, although `R-ZXHK1` says every component has one.

- [`old-save-error-returns-on-new-hook-hint.md`](old-save-error-returns-on-new-hook-hint.md) — `HookBand::follow`
  (`session_pane/hook_band.rs:79`) keeps a failed Don't show again error after the hint it belonged to ended, so a later
  hint for that session shows it, announced as an alert.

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

- [`held-enter-on-edit-submits-field.md`](held-enter-on-edit-submits-field.md) — Holding Enter on Edit in Host settings
  also submits the field it opens (`hosts/settings.rs:881`): the editor closes, and an unchanged destination is sent to
  the helm, which refuses it on a host that owns containers.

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

- [`family-word-ignored-after-failed-catalog.md`](family-word-ignored-after-failed-catalog.md) — model_enter
  (launcher/view/model_field.rs:189) waits for the catalog on a family word without checking that the read failed, so
  Enter on 'opus' does nothing and says nothing until Retry (R-0GZCQ).

- [`first-connection-after-wake-called-different-machine.md`](first-connection-after-wake-called-different-machine.md) —
  A launch wake compares the host's recorded identity before and after (launcher/launch/wake.rs:324), so a sandbox
  connecting for the first time (None to Some) is refused as a different machine.

- [`busy-wake-minute-limit-untested.md`](busy-wake-minute-limit-untested.md) — Test gap:
  a_busy_wake_retries_then_fails_on_a_new_suspension (launcher/wake_tests.rs:801) sends one busy reply, so neither the
  one-minute limit nor a Resume finishing elsewhere is tested (R-6J06Y, R-4EK5D).

- [`new-environment-launch-ends-silently.md`](new-environment-launch-ends-silently.md) — When the single session read
  after a new container or sandbox launch fails (launcher/launch.rs:1161), the pill vanishes with nothing opened and no
  Started pill, against R-KYPFG.

- [`launch-without-setup-does-nothing-silently.md`](launch-without-setup-does-nothing-silently.md) — continue_launch
  (launcher/view/hook_question.rs:373) clears the Restart setup question and sets no message when the draft can't
  launch, so 'Launch without' does nothing silently (R-Q8HQG).

- [`woken-host-needing-user-told-to-wait.md`](woken-host-needing-user-told-to-wait.md) — A launch wake words every
  blocking host state alike (launcher/launch/wake_state.rs:237), so a host needing Take over, an identity decision or an
  update says only to wait for it to reconnect (R-0GZCQ, R-7H7DZ).

- [`enter-on-hook-agent-chip-never-launches.md`](enter-on-hook-agent-chip-never-launches.md) — Enter on the Grok or
  Antigravity chip (launcher/view/choices.rs:132) starts a setup read that swallows the launch press and is repeated on
  each Enter, so it never launches from there (R-YPHS5).

- [`refused-restart-setup-save-goes-unsaid.md`](refused-restart-setup-save-goes-unsaid.md) — An edit during a Restart
  setup save drops the question (launcher/view/hook_question.rs:236), so a refused save is never shown and the launcher
  can close before it settles (R-JGR7C, R-0GZCQ).

- [`replace-with-checkout-hint-test-cannot-fail.md`](replace-with-checkout-hint-test-cannot-fail.md) — Test gap:
  replace_with_of_an_unmanaged_source_has_no_checkout_hint (launcher/replace_with_tests.rs:221) uses a fixture whose
  canonical folder differs, so the hint is absent for a managed source too.

- [`permission-undo-leaves-folder-list-filtered.md`](permission-undo-leaves-folder-list-filtered.md) — undo_escalation
  (launcher/view/escalation.rs:171) restores the folder but not the dropdown's filtering flag, so the recent folders
  stay filtered by the untouched prefill (R-ZW3TV); a template's folder has the same effect.

- [`template-pick-swallowed-during-yolo-save.md`](template-pick-swallowed-during-yolo-save.md) — take_search_row clears
  the query (launcher/view/search.rs:459) before apply_batch silently refuses during the YOLO host write, so a template
  pick looks applied but isn't (R-0GZCQ; R-MC5FK covers only the hold).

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

- [`tunnel-pill-fresh-press-test-cannot-fail.md`](tunnel-pill-fresh-press-test-cannot-fail.md) — Test gap:
  `an_ordinary_close_from_the_pill_keeps_a_fresh_press` presses x, but only a fresh Escape is ever swallowed, so it
  passes without the guard it names (`layers_tests.rs:2898`).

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

- [`replace-failure-lost-after-source-left.md`](replace-failure-lost-after-source-left.md) — A Replace refusal is filed
  only on the source's row, so once the source left the list its 'removal unknown, check it' message is never shown;
  `lifecycle_tests.rs:1001` pins the silence no rule accepts.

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

- [`covered-problem-replays-arrival-cue.md`](covered-problem-replays-arrival-cue.md) — `Memory::new_cues`
  (`session_list/attention.rs:409`) seeds its baseline only from drawn rows, so a host problem covered by a sign-in
  question at connect replays the arrival cue later (`R-H9CKS`).

- [`cut-session-list-wording-differs-from-spec.md`](cut-session-list-wording-differs-from-spec.md) — Spec text:
  `R-39S32` (`CONTRACT/session-list.md:1222`) and `R-CTQCG` promise 'could not read to the end' for a cut list, but
  since #5669 the app says 'list truncated' (`session_list.rs:1497`).

- [`compact-row-hides-failed-environment-delete.md`](compact-row-hides-failed-environment-delete.md) — The compact row
  (`session_list/row.rs:505`) draws only the generic 'Host being deleted' cause, so a failed sandbox or container
  deletion never shows as failed or says to retry in Hosts.

- [`narrow-row-test-cannot-see-age-pushed-out.md`](narrow-row-test-cannot-see-age-pushed-out.md) — Test gap:
  `a_long_title_directory_and_error_stay_inside_the_row_at_the_narrowest_sidebar` (`session_list/row_tests.rs:690`)
  compares clipped bounds, so it passes even when a long title pushes the age out.

- [`narrow-sidebar-retired-row-hides-title.md`](narrow-sidebar-retired-row-hides-title.md) — `title_element`
  (`session_list/row.rs:663`) lets its fixed prefix overflow, so near the minimum sidebar width a retired row hides its
  title and covers the agent mark, and 'Suspending…' pushes the age aside (computed, not rendered).

- [`manual-unread-erased-by-app-restart.md`](manual-unread-erased-by-app-restart.md) — The memory that keeps a manual
  Mark unread (`session_list.rs:428`) starts empty after an app restart or window reset, so the reopened session is
  marked read again (`R-S6QD9`, `R-91S3P`); two tests pin the reset half.

- [`host-state-cause-test-skips-sign-in-states.md`](host-state-cause-test-skips-sign-in-states.md) — Test gap:
  `each_host_state_names_its_cause` (`session_list/row_tests.rs:409`) omits both sign-in states, `OwnedElsewhere` and
  the open-question override in `status::stale_cause`.

- [`filtered-list-keeps-deleted-agent-view-parked.md`](filtered-list-keeps-deleted-agent-view-parked.md) —
  `SessionPane::park` and `prune_parked` (`session_pane.rs:685`) accept only a complete, unfiltered listing as proof, so
  under a filter a deleted session's parked agent view stays and retries about every 30 s (`R-CZFGC`).

- [`held-escape-after-drag-clears-marks.md`](held-escape-after-drag-clears-marks.md) — `catch_escape`
  (`session_list/pin_drag.rs:994`) cancels a grip drag without arming the held-key guard, so a held Escape's repeats go
  on to clear every mark.

- [`unpin-under-hold-disables-lower-pins.md`](unpin-under-hold-disables-lower-pins.md) — `neighbors`
  (`session_list/pins.rs:128`) stops at the first row that left the pinned band, so unpinning one session under the
  order hold takes the grip and Move items from every pin below it.

- [`drag-outline-stale-when-list-shifts.md`](drag-outline-stale-when-list-shifts.md) — `pin_drag_frame`
  (`session_list/pin_drag.rs:1059`) does not re-sample a lifted grip drag after the list scrolls or shifts, so on Linux
  the outline shows one destination and the drop lands on another.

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

- [`resolved-notice-grey-untested.md`](resolved-notice-grey-untested.md) — Test gap: nothing checks that resolved
  notices are grey in the sidebar's notifications panel (`rail_notices/tests.rs:237`), and no test draws a late Delete's
  notice, where grey is the only sign.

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

- [`trash-help-blames-deletes-for-notice-save.md`](trash-help-blames-deletes-for-notice-save.md) — `has_refusals`
  (`trash/listing.rs:582`) also counts a failed save of notifications, so the Trash button says 'Some checkouts could
  not be deleted' although nobody deleted anything (`R-WC0GZ`).

- [`trash-help-cuts-off-failure-sentence.md`](trash-help-cuts-off-failure-sentence.md) — With several hosts freeing
  space, the Trash button's help is cut at 8 lines before its last sentence, that some checkouts could not be deleted
  (`trash/listing.rs:623`; widths estimated).

- [`voice-send-waits-forever-for-microphone.md`](voice-send-waits-forever-for-microphone.md) — After Send, nothing
  bounds the wait for the recorder to close the microphone (`voice/controller.rs:677`); if macOS blocks there, the
  prompt never arrives and nothing says so (the hang itself is unverified).

- [`import-refusal-reason-below-fold.md`](import-refusal-reason-below-fold.md) — In a small window a refused
  configuration import adds its reason below the dialog's fold, so nothing visible changes, yet the answers work again
  (`prompt.rs:1180`; `R-45WFZ`; heights estimated).

- [`double-click-recipe-delete-skips-second-warning.md`](double-click-recipe-delete-skips-second-warning.md) —
  Double-clicking Delete in a recipe's delete question can also press 'Delete anyway' on the warning that replaces it in
  the same spot (`settings/recipes/editor/leaving.rs:310`; `R-KZRQX`; timing unverified).

- [`restart-mark-hides-new-missing-terminal.md`](restart-mark-hides-new-missing-terminal.md) — `restart_finished`
  (`session_pane/card.rs:206`) marks only the session, not the reason it answers, so a terminal lost before the next
  listing stays hidden behind a reconnecting card instead of the recovery card.

- [`restart-with-keeps-recovery-card.md`](restart-with-keeps-recovery-card.md) — The launcher's Restart with…
  (`launcher/launch.rs:830`) never calls `restart_finished`, so the recovery card stays up after a successful restart
  until the host's next listing; a plain Restart clears it at once.

- [`unavailable-card-claims-session-running.md`](unavailable-card-claims-session-running.md) — The unreachable-host card
  (`session_pane/unavailable.rs:296`) says "The session is still running there" for ended or interrupted sessions,
  deleted or missing sandboxes and standalone hosts being deleted.

- [`trust-hint-gone-after-failed-read.md`](trust-hint-gone-after-failed-read.md) — One failed trust read removes the
  folder-trust hint while the question stays up: `trust_band.rs:267` drops the answer, and the 30-second re-read runs
  only while the hint is drawn.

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

- [`discard-during-recipe-close-save.md`](discard-during-recipe-close-save.md) — Discard in the recipe's leave question
  (`recipes/editor/leaving.rs:196`) doesn't check for a closing Save already storing the recipe, so it is stored anyway
  and a refusal is shown nowhere.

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

- [`close-save-drops-undelivered-credential-report.md`](close-save-drops-undelivered-credential-report.md) — When a
  closing Save delivers a credential to only some hosts and the next save is refused, `edit_finished`
  (`settings/editing.rs:910`) forgets the delivery report, and the next close never shows it (`R-MBG7X`).

- [`credential-delete-says-saving.md`](credential-delete-says-saving.md) — The credential editor's footer
  (`settings/credentials/editor.rs:411`) says "Saving…" while a Delete is running.

- [`container-question-outlives-container.md`](container-question-outlives-container.md) — `Containers::read_leftovers`
  (`settings/containers.rs:265`) replaces the list without closing a Delete question about a container that is gone; the
  question keeps holding a close and blocking an import (`R-2805S`).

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

- [`reopen-erases-recipe-deletion-message.md`](reopen-erases-recipe-deletion-message.md) — `settle_refusals`
  (`settings/recipes/build.rs:412`) treats builds already running as new when Settings reopens, so a recipe's "deletion
  carries on" message is erased while its build winds down (`R-KF51V`).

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

- [`held-key-types-after-reconnect.md`](held-key-types-after-reconnect.md) — A key held while the helm connection drops
  and returns repeats into the agent's terminal (`actions.rs:1044`), a dictation chord included, because the reset
  forgets it (`R-TJPYT`; `R-S0XCJ` may accept it).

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

- [`held-enter-closes-naming-dialog.md`](held-enter-closes-naming-dialog.md) — `RenameEditor`
  (`session_list/rename.rs:413`) acts on held Enter repeats, so an Enter held through a quick launch accepts the default
  name and closes the naming dialog unseen (`R-9K1CK`).

- [`held-cut-key-starts-template-sequence.md`](held-cut-key-starts-template-sequence.md) — The launcher fields' prefix
  handlers (`components/text_input.rs:1334`, `:1344`) ignore whether the key is held, so a held Cmd+X cuts and then arms
  a sequence, and a held cancelling prefix re-arms one (`R-NJ651`).

- [`second-base-name-inherits-number.md`](second-base-name-inherits-number.md) — `replay` (`templates/apply.rs:691`)
  changes the base name but keeps the checkout's number (`launcher/draft.rs:192`), so a free `fix` launches as `fix-2`
  with a false "(fix is taken)" (`R-YT3JS`, `R-DAS1X`).

- [`refused-template-undo-hidden-by-old-message.md`](refused-template-undo-hidden-by-old-message.md) — `TemplatesDialog`
  draws the editor's status over its own (`templates/dialog.rs:1477`), so a refused Undo of a deletion stays hidden
  behind an earlier refused save (`R-0GZCQ`).

- [`refused-shortcut-tests-check-wrong-field.md`](refused-shortcut-tests-check-wrong-field.md) — Test gap: three
  refused-shortcut tests (`templates/dispatch_tests.rs:570`, `:1365`, `:2406`) check only the folder, which the refused
  template never sets, so a partly applied template would pass (`R-2CBD0`).

- [`shortcut-filled-form-hides-its-template.md`](shortcut-filled-form-hides-its-template.md) — `on_the_page`
  (`templates/dispatch.rs:423`) drops `applied.template`, so New opened by a template shortcut never shows "From a
  template" or marks the row, unlike every other fill (`R-7Y3X4`).

- [`second-shortcut-press-test-cannot-fail.md`](second-shortcut-press-test-cannot-fail.md) — Test gap:
  `presses_during_a_preparation_wait_…` (`templates/dispatch_tests.rs:1125`) checks only that nothing is open yet, which
  holds whether or not a second preparation started.

- [`launch-sends-template-applied-after-frame.md`](launch-sends-template-applied-after-frame.md) — `apply_now` raises
  `template_revision` only in Restart with and Replace with (`launcher/view.rs:1208`), so in New and Clone a Launch
  press can send a waiting template that applied after the drawn frame (`R-DT3YT`).

- [`rename-of-deleted-template-reports-failure.md`](rename-of-deleted-template-reports-failure.md) — `rename_from`
  (`templates/editor.rs:980`) always deletes the old name last, so renaming a template already deleted elsewhere stores
  the new one, reports "no template has that name" and refuses a second Save as taken.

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

- [`omitted-host-explanation-untested.md`](omitted-host-explanation-untested.md) — Test gap: neither test cited by
  `R-0ZDVS` checks that Save as template explains an omitted host (`templates/save_panel.rs:438`); the line's id appears
  in no test.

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
  (`templates/save_panel.rs:104`) saves on held Enter repeats, so holding Enter on Save as template opens the panel with
  a missing-name error, and a refused save is re-sent while the key is held (likely).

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

- [`button-release-lost-while-inert.md`](button-release-lost-while-inert.md) — `report_released`
  (`terminal/attached.rs:3983`) clears the held-button bit before `mouse_report` drops the report of an inert or
  not-live terminal, so the recovery never sends it and the program stays mid-drag.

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

- [`close-all-stops-while-tunnel-opens.md`](close-all-stops-while-tunnel-opens.md) — `close_next`
  (`terminal/tunnels.rs:742`) drops the rest of the queue when an open holds the operation key, so Close all closes
  nothing and names only the first tunnel, against `R-SGXW9`.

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

- [`failed-tab-close-leaves-dead-pane.md`](failed-tab-close-leaves-dead-pane.md) — `chrome::status_line`
  (`terminal/chrome.rs:169`) stays silent for a closed tab that `R-W9PAV` keeps listed after a failed close, so its pane
  looks live but ignores typing and offers no Reconnect (`R-A84PB`).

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

- [`stacked-host-template-keeps-environment-home.md`](stacked-host-template-keeps-environment-home.md) —
  `apply_template` (`farhelm-proto/src/launcher.rs:1301`, `:1337`) keeps a sandbox template's implied `~` when a later
  host template replaces it, so an agent's create starts in the home folder instead of being refused.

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

- [`large-paste-delays-ping-drops-connection.md`](large-paste-delays-ping-drops-connection.md) — The helm reads a ping
  only after it has forwarded the paste bytes ahead of it (`farhelm-helm/src/terminal.rs`), so a multi-megabyte paste
  over a slow link trips the client's 30 s watchdog and is usually lost silently.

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

- [`import-version-warning-ignores-schema.md`](import-version-warning-ignores-schema.md) — The other-version check
  compares only the version string (`store/config_bundle.rs:867`), so an older-schema file from another
  `0.0.0-unreleased` build is migrated and imported without the warning.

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

- [`container-build-blames-tensorlake-key.md`](container-build-blames-tensorlake-key.md) — A container recipe build
  whose own SSH login is refused partway reports `AUTH_REFUSED_MESSAGE` (`tensorlake_backend.rs:68`), telling the user
  to register Farhelm's key with Tensorlake, which is not involved.

- [`recipe-accepts-farhelm-software-image-base.md`](recipe-accepts-farhelm-software-image-base.md) — `pull_base`
  (`podman/build.rs:1128`) refuses only `prepared` images as a recipe base, so another recipe's `software` image is
  accepted and later deleted as superseded, breaking the next rebuild.

- [`user-container-listed-as-farhelm-leftover.md`](user-container-listed-as-farhelm-leftover.md) — `list_owned`
  (`environment/podman.rs:1792`) trusts labels that a container inherits from a Farhelm-built image, so the user's own
  container appears under 'Containers not on this helm' with Delete.

- [`container-recipe-ready-after-edit.md`](container-recipe-ready-after-edit.md) — After a recipe's base or packages
  change, `place_view` (`environment/build.rs:552`) still says Ready for container hosts and new sessions run the old
  image; only Tensorlake snapshots get a rebuild warning.

- [`unreachable-host-hides-all-leftover-containers.md`](unreachable-host-hides-all-leftover-containers.md) — One
  unreachable container host with a container entry makes `leftovers` (`environment/podman.rs:1074`) fail as a whole,
  without naming the host, so leftovers on healthy hosts cannot be listed or deleted.

- [`leftover-container-listed-twice.md`](leftover-container-listed-twice.md) — `leftovers`
  (`environment/podman.rs:1087`) does not merge results by container, so a leftover on a machine that two host entries
  reach shows as two identical rows in Settings -> Containers.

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

- [`host-list-contract-test-omits-phases.md`](host-list-contract-test-omits-phases.md) — Test gap: `host_list_body`
  (`http_contract_tests.rs:131`) claims one host per connection phase but omits `SignInNeeded`, `OwnedElsewhere`,
  `EnvironmentChanging`, `Stopped`, `Deleting` and every `connection_failure`.

- [`ssh-sign-in-collections-round-trip-untested.md`](ssh-sign-in-collections-round-trip-untested.md) — Test gap:
  `every_pushed_collection_round_trips_through_its_proto_type` (`ui_channel_tests.rs:3698`) omits `SshQuestions` and
  `SshSignInCompletions`, and no channel test pushes a sign-in completion.

- [`retry-rules-misstate-respawn-and-writes.md`](retry-rules-misstate-respawn-and-writes.md) — Spec text: `R-2K0SM` says
  only Retry respawns a retired actor, but `sync_registry` (`manager.rs:2246`) does too, and `R-VW8VG` says Retry writes
  nothing, but it clears the saved sign-in freeze (`:3874`).

- [`status-pair-test-single-threaded.md`](status-pair-test-single-threaded.md) — Test gap:
  `the_status_pair_is_coherent_across_a_transition` (`manager.rs:16720`) runs on a paused single-threaded clock, so the
  split read or publish it names (`R-VDBMV`) can never be sampled.

- [`actor-crash-while-connected-untested.md`](actor-crash-while-connected-untested.md) — Test gap: both tests `R-VHDXM`
  cites (`manager.rs:16585`, `:15506`) have no live client when the actor ends, so removing the withdrawal at
  `manager.rs:2561` would pass.

- [`restart-reply-clears-new-blocked-report.md`](restart-reply-clears-new-blocked-report.md) — Restart's reply
  (`sessions.rs:3788`) and an older session list (`manager.rs:6928`) clear a blocked mark without checking its age, so a
  report made as the session starts is lost with its alert.

- [`container-auto-start-spent-on-busy-host.md`](container-auto-start-spent-on-busy-host.md) — The Stopped arm
  (`manager.rs:5412`) marks the automatic start as attempted before `lifecycle.rs:29` can refuse it as `HostBusy`, so a
  container that stops during an update is never started (`R-3B3G0`).

- [`container-second-stop-not-auto-started.md`](container-second-stop-not-auto-started.md) — `StoppedEpisode.attempted`
  (`manager.rs:5100`) resets only on Connected or Suspended, so a version-skewed container that was started once stays
  stopped after its next stop, with no reason shown (`R-3B3G0`).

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

- [`linger-timeout-fails-update.md`](linger-timeout-fails-update.md) — A timeout of the optional
  `loginctl enable-linger` step is an error, not a degraded step (`provisioning/backend.rs:3408`), so a host whose login
  manager hangs keeps its old supervisor with the new files installed (hang unverified).

- [`host-owner-name-forges-log-lines.md`](host-owner-name-forges-log-lines.md) — `owner_refusal`
  (`provisioning/service.rs:554`) copies the owner name a host reports into refusals unescaped, and the automatic
  updater logs them, so a name with line breaks forges helm log lines (`R-GZX6D`, `R-JY959`).

- [`uninstall-leaves-host-tunnels-listening.md`](uninstall-leaves-host-tunnels-listening.md) — Uninstall's last step
  (`provisioning/service.rs:4063`) forgets the host without closing its sessions' tunnels, as Remove does, so a dead
  port keeps listening on the user's Mac with no control left to close it (`R-790N1`).

- [`release-download-outlasts-ssh-sign-in.md`](release-download-outlasts-ssh-sign-in.md) — Setup and Update sign in,
  then download the release (`provisioning/service.rs:3867`); if that outlasts the 60 s shared connection, the first
  step cannot ask again and the run fails right after the user answered.

- [`uninstall-accepts-unresolvable-unit-path.md`](uninstall-accepts-unresolvable-unit-path.md) — Uninstall compares the
  loaded service file with the planned one only when its path resolves (`provisioning/service.rs:2701`), so a service
  loaded from an unresolvable foreign path is stopped as Farhelm's own (`R-ESM6M`).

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

- [`staged-payload-race-test-not-forced.md`](staged-payload-race-test-not-forced.md) — Test gap:
  `directory_payloads_concurrent_first_use_both_succeed` (`provisioning.rs:17463`) releases two tasks together but does
  not force the lookup-before-create race, so the old bug could pass.

- [`unit-guard-failure-cleanup-untested.md`](unit-guard-failure-cleanup-untested.md) — Test gap:
  `teardown_guard_runs_on_failure` (`provisioning.rs:15880`) calls the clean-up before its planted failure, so it passes
  even if clean-up on failure does nothing and test supervisors are left running.

- [`staging-sweep-hard-link-test-too-fresh.md`](staging-sweep-hard-link-test-too-fresh.md) — Test gap:
  `directory_payloads_sweeps_only_idle_farhelm_staging_files` (`provisioning.rs:16489`) plants a fresh hard link and
  symlink, which the age check keeps, so the shared-file rule could be removed unnoticed.

- [`address-change-spends-automatic-update.md`](address-change-spends-automatic-update.md) — `refused`
  (`provisioning/automatic.rs:401`) counts an automatic update dropped because the host's address changed as a failed
  attempt at the new address, so that host is not updated automatically until it reconnects.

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

- [`host-state-refusal-test-covers-six-states.md`](host-state-refusal-test-covers-six-states.md) — Test gap:
  `refusal_text_names_every_non_connected_state` (`sessions_tests.rs:10089`) compares its own list's length with 6, so
  five host states have no refusal test and a new one would not fail it.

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

- [`bindings-table-migration-test-masked.md`](bindings-table-migration-test-masked.md) — Test gap:
  `migrating_to_v42_drops_the_agent_create_bindings_table` (`store.rs:21652`) checks the table after step 41 to 42 drops
  it, so step 38 to 39 creating it again would pass.

- [`aliased-host-add-refused-for-destination.md`](aliased-host-add-refused-for-destination.md) —
  `register_probed_ssh_host_with_mode` (`store.rs:8831`) checks a new host's destination against other hosts' names even
  when it has its own alias, refusing it after contact and setup (`R-4V6T5`).

- [`joined-failed-rebuild-fails-host-setup.md`](joined-failed-rebuild-fails-host-setup.md) — `ensure_snapshot`
  (`tensorlake/build.rs:616`) returns a joined rebuild's failure before looking at the snapshot that was kept, so Add
  host fails although running setup again works at once.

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

- [`held-resume-dial-test-cannot-fail.md`](held-resume-dial-test-cannot-fail.md) — Test gap:
  `lifecycle_resume_holds_its_direction_until_the_api_finishes` (`tensorlake/hosts_tests.rs:2980`) counts dials before
  the actor can run, so it passes even if Retry ignores the hold.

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

- [`deleted-recipe-rollback-untested.md`](deleted-recipe-rollback-untested.md) — Test gap: the
  recipe-deleted-during-Create-sandbox test (`tensorlake_add_tests.rs:4350`) stops at an earlier check, so the recheck
  after registration and its rollback could be removed unnoticed.

- [`dropped-connection-reported-as-copied-farhelm.md`](dropped-connection-reported-as-copied-farhelm.md) —
  `check_copied_state` (`tensorlake_backend.rs:202`) reports a dropped SSH connection as 'already contains Farhelm
  supervisor state', telling the user to replace an image that is fine.

- [`failed-connection-read-bound-test-too-weak.md`](failed-connection-read-bound-test-too-weak.md) — Test gap:
  `the_last_reading_of_a_failed_connection_is_bounded` (`terminal-host/src/host.rs:3865`) checks only that the client
  was dropped, so it would normally pass with no read limit in `close_client`.

- [`host-flush-deadline-wakeup-untested.md`](host-flush-deadline-wakeup-untested.md) — Test gap: no test covers
  `flush_deadline` in `poll_timeout` (`terminal-host/src/host.rs:426`, `agent-host/src/host.rs:553`); the tests of that
  limit force the deadline or run in a mode that wakes every 20 ms.

- [`terminal-host-late-discard-acknowledgement.md`](terminal-host-late-discard-acknowledgement.md) — `Host::step`
  (`terminal-host/src/host.rs:407`) can take in input for a closed pty after its last write pass, so its discard
  acknowledgement waits for an unrelated wakeup; the agent host already avoids this.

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

- [`input-ack-order-assertion-cannot-fail.md`](input-ack-order-assertion-cannot-fail.md) — Test gap: the "inputs
  resolved out of order" assertion in `inputs_are_acknowledged_in_order` (`farhelm/tests/terminal_host_client.rs:652`)
  is true for any counts, so it cannot fail.

- [`refused-termination-check-on-stopped-host.md`](refused-termination-check-on-stopped-host.md) — Test gap:
  `a_stopped_host_times_out_and_is_terminated_...` (`farhelm/tests/terminal_host_client.rs:350`) looks for a stray
  signal while the host is stopped, where a SIGTERM stays pending and unseen (`R-BY6RJ`).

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

- [`installer-reports-ready-after-app-moved.md`](installer-reports-ready-after-app-moved.md) — After `update()` follows
  an app moved during a Terminal run, `run()` (`installation/install.rs:351`) places the link by path and reports
  success although `~/Applications` holds no updated app (`R-0SAFR`).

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

- [`installer-app-management-advice-unreachable.md`](installer-app-management-advice-unreachable.md) — The App
  Management advice (`installation/install.rs:1009`) is only on the unreachable rebuild path; a blocked update would say
  just "Re-run the installer" (that macOS blocks it is unverified; `R-0GZCQ`).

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

- [`recipe-package-trailing-hyphen-removes.md`](recipe-package-trailing-hyphen-removes.md) — `package_word_is_valid`
  (`recipes.rs:743`) accepts a trailing hyphen, which apt-get reads as 'remove this package', so a typo such as
  `python3-` can build an image that silently lacks software.

- [`recipe-package-dotted-name-as-pattern.md`](recipe-package-dotted-name-as-pattern.md) — Recipe builds pass package
  names straight to apt-get (`tensorlake/build_script.rs:148`), which treats an unknown name with a dot as a search
  pattern and installs every match instead of failing.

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

- [`placeholder-in-test-brackets-refused.md`](placeholder-in-test-brackets-refused.md) — `is_argument`
  (`command_shell.rs:289`) does not count words of `[ ]`, `[[ ]]` or a `for` list as arguments, so a correctly placed
  `{cwd}` there is refused with 'write {cwd} unquoted as its own word'.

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

- [`claude-trust-edit-overwrites-in-place-save.md`](claude-trust-edit-overwrites-in-place-save.md) — The Claude trust
  edit (`agent_kind/claude/trust.rs:333`) compares only device and inode before its rename, so an unlocked in-place save
  by another program is lost; `R-RBSN0` accepts this only for Claude's own exit save.

- [`legacy-codex-hooks-table-not-recognized.md`](legacy-codex-hooks-table-not-recognized.md) — `steers_hook_tables`
  (`agent_kind/codex.rs:311`) misses `-c hooks={...}`, so a legacy Codex Restart still appends Farhelm's hooks against
  `R-KRQ5X`; the test claims every spelling but lists only dotted keys.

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

- [`attachment-orphan-test-has-no-orphan.md`](attachment-orphan-test-has-no-orphan.md) — Test gap:
  `reconciliation_removes_orphans_and_quarantined_directories` (`attachments.rs:760`) quarantines its only orphan before
  reconciling, so the orphan branch never runs (an e2e test does cover it).

- [`large-upload-final-flush-times-out.md`](large-upload-final-flush-times-out.md) — `commit_upload`
  (`service/uploads.rs:1219`) flushes the whole file in one step bounded at 30 s, so a multi-gigabyte upload to a slow
  disk can fail every time and leave a full copy per attempt.

- [`upload-tests-miss-their-property.md`](upload-tests-miss-their-property.md) — Test gap: three tests in
  `e2e/attachment_uploads.rs` (`:507`, `:1914`, `:2141`) do not observe that overrun bytes are never written, that a
  commit keeps its slot, or that Delete waits for every upload.

- [`tunnel-drops-early-server-response.md`](tunnel-drops-early-server-response.md) — `bridge()`
  (`service/tcp_relays.rs:352`) ends the relay on a failed write, and the helm then drops response bytes it has not
  written yet, so an early HTTP error can show as a reset (frequency unverified).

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

- [`renamed-interrupted-create-refuses-its-retry.md`](renamed-interrupted-create-refuses-its-retry.md) — After a
  supervisor crash mid-create, renaming the unstarted session makes the agent's identical keyed retry refuse with a
  false reason, spend its key and remove the session (`validate_retry`, `service/core.rs:10556`).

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
  `the_persisted_fingerprint_encoding_is_pinned` (`service/core.rs:29605`) checks a literal only for the plain form, so
  changing the named-start or prompt encoding `R-W1XCE` freezes would pass.

- [`checkout-plan-read-failure-hides-session.md`](checkout-plan-read-failure-hides-session.md) — If reading the checkout
  plan fails right after a managed-checkout create is saved, `launch_reserved` returns without publishing the session
  (`service/core.rs:11976`), hiding it until a retry or a supervisor restart.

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
  launch without a scope an unmarked agent could outlive the rollback (route not shown).

- [`closed-run-carry-test-never-closes.md`](closed-run-carry-test-never-closes.md) — Test gap:
  `a_restart_carries_the_prompts_still_held` (`direct_agent/runtime/tests.rs:3559`) never closes the run, and no test
  covers an event after the close or a clear that changes conversation during a Restart.

- [`failed-create-sweeps-without-root.md`](failed-create-sweeps-without-root.md) — A failed create sweeps with no
  process root (`service/core.rs:12729`) and then removes the row, so without systemd containment an unmarked agent that
  ignores hangup survives; no shipped agent was shown to do both.

- [`reload-first-stage-test-stand-in-unsignalable.md`](reload-first-stage-test-stand-in-unsignalable.md) — Test gap:
  `a_reload_leaves_an_unconfirmed_launch_whose_first_stage_still_runs` (`service/core/tests/direct_agents.rs:7032`) uses
  a `sleep` that `terminate_verified` never signals, so it passes even if a start ends launches.

- [`failed-terminal-restart-sweeps-without-root.md`](failed-terminal-restart-sweeps-without-root.md) —
  `unwind_failed_host_relaunch` (`service/core/host_restart.rs:797`) ends the new host without pinning its agent, so
  without systemd containment an unmarked agent that ignores hangup survives; no shipped agent was shown to do both.

- [`delete-misses-job-of-dropped-unscoped-tab.md`](delete-misses-job-of-dropped-unscoped-tab.md) — On Linux, a
  background job from an unscoped shell tab that ended while the supervisor was down can survive Delete, which reports
  success (`adopt_tab_hosts`, `service/core/host_tabs.rs:1604`; `R-GVF5A`).

- [`missing-socket-file-judged-gone.md`](missing-socket-file-judged-gone.md) — Tab re-adoption, reload and the
  spare-claim check judge a terminal gone on a missing socket file alone (`service/core/host_tabs.rs:1292`), against
  `R-HQRVS`; automatic cleanup then ends a live shell (no shipped removal was found).

- [`agent-protocol-version-not-checked.md`](agent-protocol-version-not-checked.md) — `on_response` opens the session
  without reading the `protocolVersion` the agent answered (`direct_agent/acp.rs:3509`), so an incompatible agent is
  driven as version 1 instead of refused (`R-EF0DR`; no such agent shown).

- [`permission-after-turn-hides-reported-action.md`](permission-after-turn-hides-reported-action.md) —
  `cancel_running_calls` at the turn's end drops each call's kept action (`direct_agent/acp.rs:3436`), so a later
  permission request about such a call can show only its summary with Allow (`highest` if an agent sends one).

- [`superseded-model-pick-not-saved.md`](superseded-model-pick-not-saved.md) — When a second `/model` or `/effort` pick
  is refused after the agent took the first, neither saves the pair (`direct_agent/acp.rs:3674`), so Restart silently
  reverts; `R-QHC43` and `R-A6JEC` disagree.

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

- [`typing-contention-test-sees-only-busy.md`](typing-contention-test-sees-only-busy.md) — Test gap:
  `declared_nonblocking_requests_process_the_following_frame_under_contention` (`service/handlers.rs:11128`) holds all
  management slots, so rename, tab, browse and trash requests are refused before the locks it tests.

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

- [`attach-size-wait-untested.md`](attach-size-wait-untested.md) — Test gap: neither test R-M37BD cites reaches
  `await_attach_size` (`service/grid_stream.rs:505`): the unit test passes no size, and the e2e test attaches at the
  size the host already has.

- [`grok-prerelease-version-refused.md`](grok-prerelease-version-refused.md) — `is_grok_build_2` (`launch.rs:2227`)
  accepts only plain `2.x.y`, so `2.1.0-beta.1` or `2.1` is refused at start and Restart, while `R-XQKAZ` refuses only
  versions not starting with `2.` (vendor prereleases unconfirmed).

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

- [`nested-agent-overwrites-waiting-switch.md`](nested-agent-overwrites-waiting-switch.md) — A nested Grok or Codex's
  report replaces the session agent's waiting one in the same slot (`hook_report.rs:321`) and is then refused, so
  Restart resumes the conversation the user left (`R-H7ARM` may accept it; `TODO.md` has the Grok half).

- [`slash-command-triggers-silent-hook-warning.md`](slash-command-triggers-silent-hook-warning.md) — `submits_a_line`
  counts any Enter (`service/capture.rs:262`), so in Codex, Muse or Antigravity a first line that is a slash command
  raises a false silent-hook warning a minute later (`R-C7QWK`, `R-JWRWJ` need the same change).

- [`older-supervisor-says-database-needs-upgrade.md`](older-supervisor-says-database-needs-upgrade.md) — `apply_schema`
  (`supervisor/src/store.rs:1825`) checks the missing right to migrate before the direction, so an older supervisor
  beside a newer one says the newer database 'needs upgrading' to the older version.

- [`session-outcome-policy-test-not-exhaustive.md`](session-outcome-policy-test-not-exhaustive.md) — Test gap:
  `transition_policy_covers_every_state_and_transition` (`supervisor/src/store.rs:8248`) claims to be exhaustive but is
  a hand-written list missing 12 of 36 pairs, and a new variant would still compile.

- [`create-retry-resets-notification-numbers.md`](create-retry-resets-notification-numbers.md) —
  `restart_pending_launch` (`supervisor/src/store.rs:4767`) deletes the session's notifications, so numbering restarts
  at 1 while the helm keeps its read and cleared marks, hiding the next warning (`R-X3CFR`; needs a crash).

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

- [`rebooted-session-refused-without-manager.md`](rebooted-session-refused-without-manager.md) — Delete, Restart and
  Stop still demand proof that a pre-reboot launch's systemd scope is gone (`service/teardown.rs:505`), so they refuse
  while the user manager is unusable, although the reboot ended the scope.

- [`refused-archive-trust-test-reads-early.md`](refused-archive-trust-test-reads-early.md) — Test gap:
  `claude_trust_survives_a_refused_archive` (`service/teardown.rs:2444`) reads `.claude.json` without waiting for the
  background trust worker, so the regression it guards against (R-TG45F) can pass.

- [`failed-delete-drops-podman-warning.md`](failed-delete-drops-podman-warning.md) — `finish_teardown_steps`
  (`service/teardown.rs:730`) reads the Podman warning only for a successful reply, so a Delete that fails after the
  sweep drops it and the retry cannot find the container again (R-WJ1HG).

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

- [`cursor-report-ignores-origin-mode.md`](cursor-report-ignores-origin-mode.md) — `device_status`
  (`farhelm-terminal-emulator/src/queries.rs:390`) answers the cursor position with an absolute row under origin mode,
  while addressing is relative to the scroll region (`R-C4TV8`).

- [`restart-joins-old-line-to-new-output.md`](restart-joins-old-line-to-new-output.md) — `paint_history`
  (`snapshot/v1/paint.rs:404`) keeps the wrap flag on the newest history row of a Restart seed, so copying, link
  detection and widening join it to the new run's first line (`R-N0G1M`).

- [`screen-text-tab-over-styled-blanks.md`](screen-text-tab-over-styled-blanks.md) — `is_blank`
  (`farhelm-terminal-emulator/src/screen.rs:122`) treats a space with a link or underline color as not blank, so a tab
  over it prints as spaces in the screen text (`R-DRWQE`; no known effect).

- [`newline-mode-reported-but-ignored.md`](newline-mode-reported-but-ignored.md) — `mode_state`
  (`farhelm-terminal-emulator/src/queries.rs:280`) reports newline mode (`CSI 20 h`) as set, but nothing in the vendored
  parser acts on it, so output staircases (`R-C4TV8`, `R-CAP7W`).

- [`clipboard-write-naming-two-selections-lost.md`](clipboard-write-naming-two-selections-lost.md) — The vendored parser
  reads only the first letter of an OSC 52 target (`vendor/vte/src/ansi.rs:1553`), so a write to `pc` or `sc` never
  reaches the system clipboard and no notice appears (`R-FARNY`).

- [`snapshot-reader-accepts-impossible-cells.md`](snapshot-reader-accepts-impossible-cells.md) — `Reader::cell`
  (`snapshot/v1/wire.rs:609`) accepts control characters, letters as combining marks and impossible flag combinations,
  although `R-2YXHK` allows only cells that live output can make.

- [`named-color-test-iterates-its-own-table.md`](named-color-test-iterates-its-own-table.md) — Test gap:
  `every_named_color_round_trips` (`snapshot/v1/wire.rs:811`) loops over the hand-written table it guards, so a color
  missing from the table, which would panic the encoder, goes unnoticed.

- [`malformed-snapshot-cases-refused-too-early.md`](malformed-snapshot-cases-refused-too-early.md) — Test gap: five
  cases of `malformed_v1_blobs_are_refused` (`farhelm-terminal-emulator/tests/snapshot.rs:799`) are refused by the
  record-count check, never by the color, character, flag or boolean check they name.

- [`snapshot-fuzz-omits-emoji-and-jamo-input.md`](snapshot-fuzz-omits-emoji-and-jamo-input.md) — Test gap: the operation
  list in `farhelm-terminal-emulator/tests/snapshot_fuzz.rs:26` has no emoji selector or jamo continuation, the patched
  inputs that edit neighboring cells directly (`R-4QTDA`).

- [`cut-wide-character-blanks-left-neighbor.md`](cut-wide-character-blanks-left-neighbor.md) — `write_at_cursor`
  (`vendor/alacritty_terminal/src/term/mod.rs:1304`) treats a wide lead cut off in the last column as a spacer and
  blanks the unrelated character to its left (`R-CAP7W`).

- [`lost-host-drops-unfinished-screen-update.md`](lost-host-drops-unfinished-screen-update.md) — `Runtime::run`
  (`farhelm-supervisor/src/hosts/terminal.rs:3115`) ends without `flush_sync` when the terminal host is lost, so output
  held in an open synchronized update is never drawn (`R-K1786`).

- [`insert-mode-blanks-character-before-cursor.md`](insert-mode-blanks-character-before-cursor.md) — In insert mode
  `Term::input` (`vendor/alacritty_terminal/src/term/mod.rs:1572`) rotates a stale wide-character spacer to the cursor,
  so the write that follows blanks the character on its left (`R-CAP7W`).

- [`delete-characters-overrun-erases-left.md`](delete-characters-overrun-erases-left.md) — `delete_chars`
  (`vendor/alacritty_terminal/src/term/mod.rs:2043`) limits the count to the full width, not to what remains right of
  the cursor, so an over-large `CSI P` also blanks text left of it (`R-CAP7W`).

- [`resizes-end-history-trimmed-notice-early.md`](resizes-end-history-trimmed-notice-early.md) — `trim_remaining`
  (`farhelm-terminal-emulator/src/emulator.rs:330`) counts lines that a resize scrolls as new output, so repeated height
  changes end the history-trimmed mark early (`R-H5R7V`).
