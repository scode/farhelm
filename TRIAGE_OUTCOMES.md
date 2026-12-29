# Triage outcomes

## trailing-clearing-blank-screen-evicts-resize.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading `vendor/alacritty_terminal/src/grid/mod.rs:449-520`,
  `crates/farhelm-supervisor/src/grid_output.rs:760-767, 1049-1064`, and `service/grid_stream.rs:849-850`, not
  reproduced. After shrinking a full terminal onto a blank viewport, `clear_viewport` (`CSI 2 J`) calls
  `scroll_up(&region, 0)`, which still calls `account_history(budget, 0, limit)` and evicts resize-kept scrollback
  surplus without incrementing `lines_scrolled_into_history`, leaving attached viewers holding stale lines until
  reattach. Contradicts `CONTRACT/session-view.md` R-KXZG3 ("If shrinking the screen pushes more into history than fits,
  keep it until output scrolls again.") and `CONTRACT/terminal-core.md` R-1Q9ZE ("The viewer drops the same oldest rows
  as the host when output displaces them."). Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-KXZG3 and R-1Q9ZE state the required behavior directly with no `open-question:`, HEAD contradicts them, and
  the fix follows directly.
- Completion criteria: Skip history budget accounting in `vendor/alacritty_terminal/src/grid/mod.rs` (`Grid::scroll_up`)
  when `positions == 0`, update its patch file under `vendor/`, and add regression tests covering a full-history height
  shrink onto a blank screen followed by `CSI 2 J` on both an attached viewer and reattach. If this takes more than
  about 100 lines of diff (code, tests, and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog
  fragment), block and bring the item back to the user.
- Execution: planned in `plans/queue/resize-scrollback-surplus.md`

## trailing-ctrl-cancel-turn-commands-blocking.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:1971-2007, 5280-5299, 5375-5403`, `view/question_dock.rs:344-346`,
  `prompt.rs:1522-1539`, and `crates/farhelm-supervisor/src/direct_agent/acp.rs:4734-4755`, not reproduced. When a
  minimized blocking question is withdrawn mid-turn before the updated screen is shown, `Stoppable` omits
  blocking-question state (only tracking `form = self.dock_open()`), so `interrupt()` checks live
  `self.blocking_question()` (now false) and sends a turn stop that cancels the turn and ends running commands
  (`R-7SXR6`). Contradicts `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` R-DBDAA ("Escape, Ctrl+C and Stop turn
  go by the frame on screen (R-TS3VJ)... While a blocking form waits (R-YC4WY), open or put away, and even if a
  permission request waits as well, Ctrl+C clears the draft's text and sends or arms no stop.") and
  `CONTRACT/direct-agents.md` R-ATSYP. Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-DBDAA and R-ATSYP state the required behavior directly with no `open-question:`, HEAD contradicts them, and
  the fix follows directly.
- Completion criteria: Include blocking-question state in `Stoppable` (and `OfflineStop::from_frame`), suppress `Ctrl+C`
  turn stops in `interrupt()` when either the shown frame or live state has a waiting blocking form, and add a test
  covering `Ctrl+C` arriving between withdrawal of a minimized blocking question and frame presentation, then after
  presentation. If this takes more than about 100 lines of diff (code, tests, and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment), block and bring the item back to the user.
- Execution: planned in `plans/queue/ctrl-c-cancel-turn-commands.md`

## trailing-trash-delete-all-rebuilds-checkout.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/trash/dialog.rs:205-268, 546-565, 777, 898` and `trash/listing.rs:250-311`, not
  reproduced. `Handles::ask` for Delete all and Delete all on `<host>` captures only `Option<i64>` (unlike row Delete
  ten lines below, which uses `ShownAction`) and `TrashDialog::ask` rebuilds batches from live `snapshot(cx)` without
  checking `self.settled`, allowing a refresh before the press to substitute different checkouts under identical
  host/count/size totals. Contradicts `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` R-DT3YT ("The same rule (act on
  what was shown) starts at the control that asks the question or sends the request directly, not at the question
  alone.") and R-2TZ5M ("Beyond the shown-frame check (R-TS3VJ), live state may also refuse a missing or unavailable
  target, for every control that asks a question or sends a request... A question or request that goes ahead uses the
  snapshot that admitted the press."). Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-DT3YT and R-2TZ5M state the required behavior directly with no `open-question:`, HEAD contradicts them, and
  the fix follows the sibling `ShownAction` pattern in the same file.
- Completion criteria: Bind Delete all and Delete all on `<host>` to the presented batches (hosts, incarnations, and
  eligible checkout IDs) via `ShownAction`, refuse the press if the live eligible set or host incarnation changed (or is
  unsettled) while preserving `R-ADFJ2` exclusion of ongoing removals, and add tests covering a listing refresh
  substituting checkouts with identical totals before the press. If this takes more than about 100 lines of diff (code,
  tests, and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment), block and bring the
  item back to the user.
- Execution: planned in `plans/queue/trash-delete-all-snapshot.md`

## trailing-cancelling-quit-tunnel-warning-expires.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/layers.rs:1563, 1767-1788, 1954-1966` and `focus.rs:2772-2790`, not reproduced. When the
  Quit question outlives an expiring tunnel warning opened from an approval card, `close_as` copies `from_card` onto
  Quit but not card-warning provenance (`above_region` stays `false` on Quit), so cancelling Quit returns focus directly
  to a kept voice recording's **Discard** button where a fresh Enter deletes the recording. Contradicts
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` R-9B0KF ("The exit question (R-WP6AH) is about the whole app, so it
  stays open when the layer under it closes, and then belongs to the layer that one was opened from, if any, and returns
  focus where that one would have."), `CONTRACT/keyboard-focus.md` R-DK175, and `layers/CONTRACT.md` R-EN4P4 ("Use the
  same safe order when a warning opened from a card would return to a control that discards unsaved work, withdraws
  unsent answers or deletes a kept recording, including in an editor or on the page."). Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-9B0KF, R-DK175, and R-EN4P4 state the required behavior directly with no `open-question:`, HEAD contradicts
  them, and the fix follows directly.
- Completion criteria: Preserve card-warning provenance separately from `above_region` when `close_as` reparents an
  outliving layer, use that provenance when selecting `focus::ReturnTo::CardWarning`, and add a test covering Quit
  opened over an expiring tunnel warning returning safely away from kept-recording Discard. If this takes more than
  about 100 lines of diff (code, tests, and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog
  fragment), block and bring the item back to the user.
- Execution: planned in `plans/queue/quit-tunnel-warning-timer.md`

## trailing-early-tunnel-expiry-leave-enter.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/layers.rs:600-611, 1572-1574, 1901-1914, 3063-3073`,
  `focus.rs:1895-1903, 2820-2845, 3043-3055`, and `vendor/gpui/src/window.rs:4366-4371`, not reproduced. If a tunnel
  warning opened from an approval card over a confirmation expires before its first paint, `close_taking` sees
  `layer.container.contains_focused` as false (undrawn) and `window.focused` as `Some(start)` (not `None`), skipping
  `focus::return_to`; when `start` drops, lost-focus recovery lands on the confirmation dialog's container where a fresh
  Enter runs its main confirming action (e.g. **Discard and quit**). Contradicts `CONTRACT/keyboard-focus.md` R-DK175
  ("When a dialog or warning opened from an approval card closes over a confirmation or menu, follow R-EN4P4 whether it
  opened by mouse or keyboard and whether it closed by dismissal, expiry or completion of a background save... Never
  return to a destructive control.") and `layers/CONTRACT.md` R-EN4P4 ("Try the last control that had focus there (never
  the container itself)... however opened or closed (R-DK175)."). Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-DK175 and R-EN4P4 state the required behavior directly with no `open-question:`, HEAD contradicts them, and
  the fix follows directly.
- Completion criteria: Treat focus still on a closed layer's opening `start` handle as focus inside that layer in
  `close_taking` even before its first frame draws, so safe return runs on pre-paint expiry (while still respecting a
  user focus move away from `start`), and add a regression test expiring a card warning before its first frame over a
  Quit/Delete confirmation. If this takes more than about 100 lines of diff (code, tests, and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment), block and bring the item back to the user.
- Execution: planned in `plans/queue/quit-tunnel-warning-timer.md`

## trailing-first-uncovered-frame-leave-focus.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/gui/farhelm-gui/src/focus.rs:1346-1366, 2772-2799`,
  `layers.rs:1954-1966`, `session_list/marking.rs:1098-1122`, and `session_list/bulk.rs:1308-1345`, not reproduced. When
  a card warning closes back to a persistent focus handle (such as the marked-session bar's **Delete**) whose `discards`
  flag flips from `false` to `true` on the first uncovered frame (e.g., an asking row drops out leaving only an unasked
  stopped session with a draft), `settle_home` sees `is_drawn(&focused)` is still true and clears `card_return` without
  rechecking `discards(&focused, window, cx)`. Contradicts `CONTRACT/keyboard-focus.md` R-DK175 and
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` R-EN4P4 ("Use the same safe order when a warning opened from a card
  would return to a control that discards unsaved work, withdraws unsent answers or deletes a kept recording, including
  in an editor or on the page."). Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-DK175 and R-EN4P4 state the required behavior directly with no `open-question:`, HEAD contradicts them, and
  the fix follows directly.
- Completion criteria: When `settle_home` settles a `CardReturn` with `check_discard == true` on a still-drawn focus
  handle, recheck `discards(&focused, window, cx)` and move focus safely via `return_from_card` if it now discards work;
  add a regression test covering a marked-session **Delete** button flipping `discards` to `true` on the first uncovered
  frame after a tunnel warning closes. If this takes more than about 100 lines of diff (code, tests, and docs, not
  counting `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment), block and bring the item back to the
  user.
- Execution: planned in `plans/queue/quit-tunnel-warning-timer.md`

## rename-reverts-status-loss.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-supervisor/src/service/handlers.rs:515-520, 2830-2899`,
  `crates/farhelm-helm/src/sessions.rs:4446-4460`, `manager.rs:2998-3157`, `store.rs:11649-11652`,
  `session_cache.rs:141-195` (`retain_provisional_status` copies status/background flags but omits
  `unknown_authoritative`), and `crates/gui/farhelm-gui/src/session_list/delete.rs:422-460`, not reproduced. A delayed
  rename reply sampled while status was provisional `Unknown` can commit after a concurrent session-list refresh reports
  permanent status loss (`unknown_authoritative: true`), clearing the flag until the next refresh and letting Delete or
  Replace run unconfirmed with Skip session confirmations on. Bucket: `highest`.
- Decision: Maintainer chose "Preserve the permanent status-loss mark across late rename replies" (`fix spec+code`) on
  2026-12-28. Keep the fix small and simple; update `crates/farhelm-helm/src/session_list/CONTRACT.md` R-PR742.
- Completion criteria: Preserve `unknown_authoritative` when merging same-connection provisional-`Unknown` mutation
  replies in both durable and in-memory helm session caches (or avoid overwriting status on title-only rename updates),
  while still clearing it on a fresh supervisor restart per R-A2A3P. Update R-PR742 and add tests covering both cache
  paths and supervisor restart.
- Execution: planned in `plans/queue/rename-preserves-status-loss.md`

## linux-manual-neighbor-removal.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm/src/uninstall/ownership.rs:125-171, 235-259, 708-735` (contrast
  `crates/farhelm/src/uninstall/locks.rs:95-103`), not reproduced. `remove_by_hand` lists `.farhelm-installation`,
  `.farhelm-install.lock`, and `.farhelm.old` based solely on `symlink_metadata().is_ok()` and tells the user to delete
  them unconditionally without checking type/ownership or warning about an active install. Bucket: `highest`.
- Decision: One question settled 3 findings: "Uninstall telling you to delete files by hand: should Farhelm check or
  qualify what it names?" The maintainer chose "Fix all three (qualify Linux and Mac advice; check Antigravity folder
  type)" on 2026-12-28. For this finding that means `fix spec+code` (update `CONTRACT/install-local.md`).
- Completion criteria: Qualify Linux manual-removal refusal advice in `ownership.rs` so it instructs the user to delete
  `.farhelm-installation`, `.farhelm-install.lock`, and `.farhelm.old` only if they belong to this Farhelm installation
  and no install or update is running (noting what `.farhelm.old` is), update `CONTRACT/install-local.md` and
  `docs/install_uninstall.md` to match, and update/add tests.
- Execution: planned in `plans/queue/uninstall-manual-advice.md`

## dedicated-hook-receipt-check.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/farhelm-supervisor/src/agent_kind/antigravity.rs:23-33`
  (setup refuses non-directories), `persistent_hooks.rs:106-120`,
  `crates/farhelm-helm/src/provisioning/backend.rs:4176`, `service.rs:2890-2926`, and
  `crates/farhelm-proto/src/lib.rs:2378-2385`, not reproduced. Local and remote uninstall check existence only and print
  `"The hooks Farhelm set up for Antigravity stay in <path>. Delete that folder to remove them."` even when the path is
  a user's regular file or symlink. Bucket: `highest` (or `other`).
- Decision: One question settled 3 findings: "Uninstall telling you to delete files by hand: should Farhelm check or
  qualify what it names?" The maintainer chose "Fix all three (qualify Linux and Mac advice; check Antigravity folder
  type)" on 2026-12-28. For this finding that means `fix spec+code` (update `CONTRACT/install-local.md` R-S2GM6 and
  `CONTRACT/hosts-provisioning.md` R-D9RM5).
- Completion criteria: Check in both local (`persistent_hooks.rs`) and remote (`provisioning/backend.rs`, `service.rs`)
  uninstall detectors that the Antigravity plugin path is an actual directory (not a regular file or symlink) before
  attributing it to Farhelm and printing the removal note. Update R-S2GM6 / R-D9RM5 if needed and add tests covering a
  file and symlink at the Antigravity hook path locally and remotely.
- Execution: planned in `plans/queue/uninstall-manual-advice.md`

## trailing-manual-uninstall-says-delete-preview.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/farhelm/src/uninstall.rs:450-505` and
  `crates/farhelm/src/uninstall/locks.rs:185-187, 208-219, 519-534`, not reproduced. On a lockless Mac volume,
  `unsupported_refusal` returns before post-confirmation recheck and tells the user to reboot and
  `"Then delete <app.root> by hand."` unconditionally, qualifying only `~/.local/bin/farhelm` in the next sentence.
  Bucket: `highest`.
- Decision: One question settled 3 findings: "Uninstall telling you to delete files by hand: should Farhelm check or
  qualify what it names?" The maintainer chose "Fix all three (qualify Linux and Mac advice; check Antigravity folder
  type)" on 2026-12-28. For this finding that means `fix spec+code` (update `CONTRACT/install-local.md` R-99RQA).
- Completion criteria: Qualify the Mac manual-removal app deletion step in `locks.rs::unsupported_refusal` (and
  `uninstall.rs::cannot_lock` if shared) to tell the user to verify after rebooting that the named path is still the
  Farhelm app they meant to remove before deleting it by hand. Update `CONTRACT/install-local.md` R-99RQA,
  `docs/install_uninstall.md`, and unit tests.
- Execution: planned in `plans/queue/uninstall-manual-advice.md`

## moved-state-wrong-supervisor.md

- Outcome: `fix spec`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/farhelm-supervisor/src/service/core.rs:1549-1575`,
  `crates/farhelm-helm/src/provisioning/service.rs:2725-2785, 3048-3056`, `backend.rs:4235-4255, 4377-4379, 4548-4552`,
  and `macos.rs:312-355`, not reproduced. Repointing a symlinked state directory while the installed system supervisor
  keeps holding its lock on the old folder and starting a second supervisor by hand on the new target lets remote
  uninstall resolve `--state-dir` through today's symlink and stop the unchecked system supervisor. Modern scoped
  sessions survive; active session loss is not established. Bucket: `highest`.
- Decision: Maintainer chose "Accept this symlink-repoint edge case in the specification" (`fix spec`) on 2026-12-28.
  Update `crates/farhelm-helm/src/provisioning/CONTRACT.md` R-Y1A56.
- Completion criteria: Explicitly document in `crates/farhelm-helm/src/provisioning/CONTRACT.md` R-Y1A56 that repointing
  a running supervisor's symlinked state directory while starting a second supervisor on the new target is accepted as
  outside remote uninstall's service-matching guarantee, with its rationale (modern sessions survive, and remote live
  lock verification across platforms adds disproportionate complexity for an unsupported setup).
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## cross-project-pending-host-name.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:159-180, 530, 895`,
  `tensorlake/hosts.rs:679, 724-741, 954-1071`, and `tensorlake/reach.rs:143-199`, not reproduced live. Generated
  Tensorlake sandbox names use only a 4-hex-character random suffix (1-in-65,536 collision per same-named forgotten
  sandbox), and name-only recovery accepts `Ok(info)` under a switched API key without checking `binding.key`. Bucket:
  `highest`.
- Decision: Maintainer chose "Lengthen the random suffix (4 → 12 hex chars)" (`fix spec+code`) on 2026-12-28, keeping
  same-project key rotation working. Update the Tensorlake naming spec rule(s) if they specify suffix/slug length.
- Completion criteria: Widen the random suffix in `sandbox_name` (`tensorlake_add.rs`, shared by host and session
  sandboxes) from 4 to 12 hex characters while trimming the readable slug cap to stay within Tensorlake's 63-byte name
  limit, keep same-project key rotation working on name-based recovery, update any spec rule citing the suffix/slug
  length, and update/add tests.
- Execution: planned in `plans/queue/cross-project-sandbox-name.md`

## trailing-click-begun-restart-authorize-stop.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/launcher/view.rs:2017-2025, 2965-2986, 3625-3645, 4369-4405` and
  `vendor/gpui/src/elements/div.rs:2708-2711`, not reproduced. `"launcher-launch"` calls `source_action.shown()` instead
  of `shown_before_press(cx)`, so a mouse press begun on **Restart** in **Restart with…** and released after the button
  changes to **Stop and restart** stops the working agent. Bucket: `highest`.
- Decision: One question settled 4 findings: "Holding the mouse button down on Restart, Replace, Stop, or Save again
  while what it acts on changes: should releasing that click be ignored?" The maintainer chose "Ignore held clicks
  across changes in all four places" on 2026-12-28. For this finding that means `fix code`.
- Completion criteria: Check `source` consent on `"launcher-launch"` with `shown_before_press(cx)` while keeping button
  `available` separate so clicking Launch after typing a model name still commits the model and launches. Add a
  held-click test covering **Restart** changing to **Stop and restart** while mouse-down.
- Execution: planned in `plans/queue/held-click-consent-changes.md`

## trailing-held-stop-acquire-consent-close.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/session_pane/header.rs:640-645, 1190-1203` and `session_list/stop.rs:108-114`, not
  reproduced. `action_button` (shared by header Stop, Restart, Replace, Delete) calls `captured.shown()` instead of
  `captured.shown_before_press(cx)`, so with Skip session confirmations on, a click begun on **Stop** with zero tabs and
  released after a late tab appears closes that tab too. Bucket: `highest`.
- Decision: One question settled 4 findings: "Holding the mouse button down on Restart, Replace, Stop, or Save again
  while what it acts on changes: should releasing that click be ignored?" The maintainer chose "Ignore held clicks
  across changes in all four places" on 2026-12-28. For this finding that means `fix code`.
- Completion criteria: Change `session_pane/header.rs` `action_button` from `captured.shown()` to
  `captured.shown_before_press(cx)` (covering Stop, Restart, Replace, and Delete in the header; verify row menu parity)
  and add a held-click test covering a late terminal tab appearing while **Stop** is held with confirmations skipped.
- Execution: planned in `plans/queue/held-click-consent-changes.md`

## trailing-held-save-again-overwrite-newly.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/settings/custom_agents.rs:448-450, 883-888, 918-936` (unlike
  `settings/editing.rs:924, 945`), not reproduced. Custom agent footer **Save** / **Save again** (and **Discard**) calls
  `action.shown()` instead of `action.shown_before_press(cx)`, allowing a held press on **Save again** to become `PUT`
  and overwrite a newly registered custom agent under the same ID. Bucket: `highest`.
- Decision: One question settled 4 findings: "Holding the mouse button down on Restart, Replace, Stop, or Save again
  while what it acts on changes: should releasing that click be ignored?" The maintainer chose "Ignore held clicks
  across changes in all four places" on 2026-12-28. For this finding that means `fix code`.
- Completion criteria: Switch Custom agents footer **Save**/**Save again** (and **Discard**) in
  `settings/custom_agents.rs` from `action.shown()` to `action.shown_before_press(cx)` and add a test holding a press
  across same-ID re-registration then confirming a fresh click saves.
- Execution: planned in `plans/queue/held-click-consent-changes.md`

## trailing-replace-accept-held-click-began.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) on the same `crates/gui/farhelm-gui/src/launcher/view.rs:4369-4405`
  `source_action.shown()` check as `trailing-click-begun-restart-authorize-stop.md` (not covered by
  `keep-replace-warnings-visible.md`, whose PR 2 covers inline questions only), not reproduced. A click begun on
  **Replace** in **Replace with…** with no warning and released after Restart becomes available (or the session starts
  running / gains a tab) deletes the session under the new warning without a fresh click. Bucket: `highest`.
- Decision: One question settled 4 findings: "Holding the mouse button down on Restart, Replace, Stop, or Save again
  while what it acts on changes: should releasing that click be ignored?" The maintainer chose "Ignore held clicks
  across changes in all four places" on 2026-12-28. For this finding that means `fix code`.
- Completion criteria: Guard `source` consent (including Replace warnings, delete guard, and Restart availability) on
  `"launcher-launch"` with `shown_before_press(cx)` separate from `available`, and add a held-click test covering a late
  Restart offer or newly live source while **Replace** is held.
- Execution: planned in `plans/queue/held-click-consent-changes.md`

## trailing-guarded-desktop-stop-accept-turn.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/gui/farhelm-gui/src/session_list/stop.rs:108-114`,
  `crates/farhelm-supervisor/src/service/handlers.rs:800-824, 924-937, 997-1131`, `direct_agent/runtime.rs:4980-5088`,
  and `service/sweep.rs:2572-2590`, not reproduced. Unlike Restart's `close_if`, Stop releases `shared.state` after
  `status_for_stop()` and leaves incoming chat messages unblocked during the durable stop write and up to 5-second exit
  grace, so a racing message can start a turn and be killed immediately without consent. Bucket: `highest`.
- Decision: Maintainer chose "Reject new chat messages once Stop passes its idle check" (`fix spec+code`) on 2026-12-28.
  Update `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-JGQCF and
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` R-BYFGV.
- Completion criteria: Take a scoped input-blocking reservation on `DirectAgentHandle` atomically with the work check
  when Stop commits (keeping the transcript readable, and releasing automatically via drop guard if Stop refuses or
  fails), so racing chat messages are refused and remain recoverable instead of starting a turn that Stop immediately
  kills. Update R-JGQCF / R-BYFGV and add tests for both successful and failed Stops.
- Execution: planned in `plans/queue/idle-chat-stop-reject-message.md`

## trailing-stop-card-drop-zero-tab.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/approvals/model.rs:200-205, 331-334, 961-989`, `approvals/card.rs:146-195, 220-231`,
  `approvals/region.rs:479-481, 584-628`, and `approvals/answers.rs:188-195`, not reproduced visually. On an agent Stop
  approval card, `open terminal tabs: 0` and the zero-tab refusal promise sit at the top of the scrollable body; if the
  user scrolls down to read Always-allow notes and a tab opens, the safeguard disappears above the fold while **Allow**
  re-enables after 700 ms and closes the new tab. Bucket: `highest`.
- Decision: Maintainer chose "Pin a live tab-closing summary beside the answer buttons" (`fix spec+code`) on 2026-12-28.
  Update `CONTRACT/agent-cli-approvals.md` R-ZGZWJ and `CONTRACT/agent-cli-core.md` R-1K60C.
- Completion criteria: Pin a compact live tab-closing summary directly above the **Deny / Allow / Always allow** answer
  bar on Stop approval cards showing the current tab status (current, last-known, or unavailable) and whether Stop will
  close all open tabs or refuse if any tab is open, scrolling it into view if the window is too short to pin. Update
  R-ZGZWJ / R-1K60C and add tests covering a scrolled Stop card when a tab opens from 0 to 1.
- Execution: planned in `plans/queue/stop-card-pinned-tab-summary.md`

## trailing-save-remove-newly-recreated-template.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/gui/farhelm-gui/src/templates/dialog.rs:708-756`,
  `templates/editor.rs:991-996, 1485-1505`, `crates/farhelm-helm/src/agent_requests.rs:3955-3988`, and
  `store.rs:7483-7521`, not reproduced. `editor.save` re-checks live `self.stored(cx).is_some()` at click time, so if
  the original template disappears while editing and is recreated under the same name (e.g., via an approval card while
  the leave question is open), clicking **Save** sends a rename that permanently deletes the newly created template and
  moves its shortcuts. Bucket: `highest`.
- Decision: Maintainer chose "Detach the draft as a new template once the original disappears" (`fix spec+code`) on
  2026-12-28. Update `crates/gui/farhelm-gui/src/templates/CONTRACT.md` R-Y3VFW.
- Completion criteria: Once a readable template-catalog update shows the original template being edited has disappeared
  (never on a failed read or disconnect), detach the open editor draft from `previous` so it becomes a new template
  (showing that state in the editor) and both footer **Save** and the leave question create via `PUT` without ever
  deleting or stealing shortcuts from a recreated template of the old name. Update R-Y3VFW and add tests.
- Execution: planned in `plans/queue/save-template-recreated-original.md`

## trailing-enter-launch-agent-higher-permissions.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/gui/farhelm-gui/src/components/radio_group.rs:621-624`,
  `launcher/view/choices.rs:147-205, 530-583`, `launcher/view.rs:2076-2280`, and `vendor/gpui/src/window.rs:7254-7256`,
  not reproduced. Selecting a YOLO-default agent with Space or a click calls `choose_harness`/`choose_custom_agent`
  without bumping `launch_revision`, so an Enter arriving before the updated frame is presented triggers GPUI's pre-key
  dirty draw and launches YOLO without ever displaying YOLO on screen. Bucket: `highest`.
- Decision: One question settled 2 findings: "Picking a YOLO-default agent in New session: should Farhelm always show
  the higher permission mode in view before Enter can launch?" The maintainer chose "Fix both — wait for display on any
  pick, and show a compact permission label beside Launch" on 2026-12-28. For this finding that means `fix spec+code`
  (update `CONTRACT/launcher-composer.md` R-YPHS5).
- Completion criteria: Bump the presentation guard whenever any agent selection (Space, click, or Enter) automatically
  raises permissions to a higher danger group, ignoring Enter and Launch clicks until the updated permission mode has
  been presented on screen. Update R-YPHS5 and add a test for Space/click + immediate pre-presentation Enter.
- Execution: planned in `plans/queue/launcher-yolo-visible-before-enter.md`

## trailing-first-enter-leave-higher-mode.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/launcher/view.rs:133, 3087-3126, 3625, 4084-4106, 4482-4493` and
  `launcher/view/choices.rs:452-583`, not visually measured. In a short window or with many custom agents registered,
  Permissions sits below the scrolling fold; on a first agent pick (no top red banner per R-5RZZ4), pressing Enter
  switches Permissions to YOLO offscreen and a second Enter launches YOLO unseen. Bucket: `highest`.
- Decision: One question settled 2 findings: "Picking a YOLO-default agent in New session: should Farhelm always show
  the higher permission mode in view before Enter can launch?" The maintainer chose "Fix both — wait for display on any
  pick, and show a compact permission label beside Launch" on 2026-12-28. For this finding that means `fix spec+code`
  (update `CONTRACT/launcher-composer.md` R-YPHS5).
- Completion criteria: Show a compact permission label (e.g. `Permissions: YOLO` or the matching custom-flags label)
  beside **Launch** in the launcher's fixed footer whenever launching would use YOLO or custom permissions (covering
  custom agents as well, without scrolling the focused agent chip offscreen), and require that footer label to be
  presented before Enter/Launch starts the session. Update R-YPHS5 and add tests (including short window / scrolled
  form).
- Execution: planned in `plans/queue/launcher-yolo-visible-before-enter.md`

## trailing-following-agent-advice-deletes-legacy.md

- Outcome: `discard`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-helm/src/agent_requests.rs:3717, 3837-3850, 4004-4040` and
  `crates/farhelm/src/agent_instructions.rs:269-272`, not reproduced. Refusal advice tells agents to delete and recreate
  an agent template to add commands even when its legacy name contains spaces, `/` or `\` that `template create`
  forbids. Bucket: `highest`.
- Decision: Maintainer chose "Drop without changes" (`discard`) on 2026-12-28: tiny number of users (possibly zero)
  affected, and legacy-named templates with spaces/slashes probably don't exist in practice.
- Completion criteria: Remove `review_feedback_queue/trailing-following-agent-advice-deletes-legacy.md` and its
  `review_feedback_queue/INDEX.md` entry with no code or spec change.
- Execution: pending

## trailing-restart-discard-recoverable-scrollback-restored.md

- Outcome: `discard`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-supervisor/src/service/core/host_handover.rs:1423-1581, 2084-2265`, `host_restart.rs:584-705`, and
  `service/core.rs:14998-15001`, not reproduced. After restoring an older supervisor database backup while an earlier
  terminal stays alive and a newer one hangs and dies, clicking Restart before restarting the supervisor starts empty
  and discards the earlier terminal's scrollback. Bucket: `highest` (borderline `high`).
- Decision: Maintainer chose "Drop without changes" (`discard`) on 2026-12-28: restoring a supervisor database is an
  unsupported manipulation of Farhelm-owned state, not worth code or spec churn.
- Completion criteria: Remove `review_feedback_queue/trailing-restart-discard-recoverable-scrollback-restored.md` and
  its `review_feedback_queue/INDEX.md` entry with no code or spec change.
- Execution: pending

## trailing-wayland-attach-different-file-first.md

- Outcome: `discard`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:584-613`, `Cargo.lock` (`url 2.5.8`), and
  `crates/gui/farhelm-gui/src/terminal/attachments.rs:208-224`, not reproduced on live COSMIC. Pasting a file from a
  root-level `/<letter>|/` folder via an unescaped Wayland URI rewrites `|` to `:`, failing or uploading
  `/<letter>:/...` if that twin exists. Bucket: `highest` (extremely rare trigger).
- Decision: Maintainer chose "Drop without changes" (`discard`) on 2026-12-28.
- Completion criteria: Remove `review_feedback_queue/trailing-wayland-attach-different-file-first.md` and its
  `review_feedback_queue/INDEX.md` entry with no code or spec change.
- Execution: pending

## trailing-later-rebuild-delete-snapshot-already.md

- Outcome: `fix spec`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/settings/recipes/editor.rs:1166-1180`,
  `crates/farhelm-helm/src/environment/recipes.rs:953-982`, and `tensorlake/build.rs:888-901, 1599-1640, 2506-2520`, not
  reproduced live. `CONTRACT/environments-recipes.md` R-9ANMT describes the mid-build snapshot-copy gap without stating
  that it is accepted or why, even though the maintainer already agreed to accept it on 2026-12-28. Bucket: `highest`.
- Decision: Maintainer chose "Explicitly accept this gap in the specification with its billing rationale" (`fix spec`)
  on 2026-12-28, noting also that copying an unfinished snapshot out from under the hood via Tensorlake directly is an
  unsupported user path. Update `CONTRACT/environments-recipes.md` R-9ANMT (and align neighboring recipe cleanup rules).
- Completion criteria: Explicitly mark the mid-build snapshot-copy gap in `CONTRACT/environments-recipes.md` R-9ANMT as
  accepted with its reasons (pulling an unfinished internal build snapshot directly from Tensorlake is unsupported, and
  sparing it would leave untracked Tensorlake billing charges), and cross-reference the exception from neighboring
  recipe cleanup rules (`R-0JKHE` / `R-G6YCY` if applicable).
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## trailing-held-cancel-discards-resumed-speech.md

- Outcome: `discard`
- Assessment: Confirmed as possible on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/voice/overlay.rs:321, 405-434, 668-678, 888-946`,
  `voice/controller.rs:519-824, 1132-1139`, and `vendor/gpui/src/elements/div.rs:3138-3165, 3285-3320`, never observed
  live. Holding Cancel across a zero-redraw microphone-failure + preference-save swap while continuing to dictate
  discards speech added after the switch (earlier saved audio survives). Bucket: `highest` (borderline).
- Decision: Maintainer chose "Drop without changes (consistent with your 2026-12-28 decision on Send)" (`discard`) on
  2026-12-28.
- Completion criteria: Remove `review_feedback_queue/trailing-held-cancel-discards-resumed-speech.md` and its
  `review_feedback_queue/INDEX.md` entry with no code or spec change.
- Execution: pending

## trailing-stop-end-older-live-shell.md

- Outcome: `fix spec`
- Assessment: Confirmed code path on main (`2f226eacb`) in
  `crates/farhelm-supervisor/src/service/core/host_tabs.rs:216-226, 1375-1421, 1515-1585, 1763-1825`,
  `service/handlers.rs:878, 1333-1336`, and `service/core.rs:16404-16503`, not run live. Trigger requires external
  deletion of a live tab's private socket file (`R-EQ4P1`), which no shipped Farhelm action performs. Bucket: `highest`
  if reachable (`other` under `R-EQ4P1`).
- Decision: One question settled 2 findings: "Live shell tab whose private connection file disappears: should Farhelm
  keep guarding against killing it, or treat a missing file as unsupported?" The maintainer chose "Treat missing private
  connection files as unsupported in the specification" on 2026-12-28. For this finding that means `fix spec` (clarify
  `R-JGQCF` / `R-7FHN1` under `CONTRACT/terminal-core.md` R-EQ4P1).
- Completion criteria: Clarify `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-JGQCF and
  `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` R-7FHN1 that external removal of a live tab's
  private socket file is unsupported under `R-EQ4P1` (arbitrary corruption of Farhelm-owned state), and that the
  existing partial checks do not extend to Stop with another visible tab or already-adopted tabs.
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## trailing-automatic-cleanup-end-live-adopted.md

- Outcome: `fix spec`
- Assessment: Partly correct on main (`2f226eacb`): cleanup path confirmed in
  `crates/farhelm-supervisor/src/service/core/host_tabs.rs:1487-1580, 1762-1820` and
  `hosts/terminal.rs:2143-2150, 2321-2323`, not run live, but no shipped Farhelm code removes a live tab host's socket
  file (`CONTRACT/terminal-core.md` R-EQ4P1). Bucket: `other` (listed in `highest`).
- Decision: One question settled 2 findings: "Live shell tab whose private connection file disappears: should Farhelm
  keep guarding against killing it, or treat a missing file as unsupported?" The maintainer chose "Treat missing private
  connection files as unsupported in the specification" on 2026-12-28. For this finding that means `fix spec` (clarify
  `R-7FHN1` / `R-JGQCF` under `R-EQ4P1`).
- Completion criteria: Clarify `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` R-7FHN1 and
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-JGQCF that external removal of a live tab's private socket
  file is unsupported under `R-EQ4P1` and that automatic cleanup of an already-adopted tab whose socket was externally
  removed is outside Farhelm's guarantees.
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## trailing-repeated-primary-screen-redraws-across.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `vendor/alacritty_terminal/src/grid/resize.rs:28-55, 141-152, 365-424`,
  `crates/farhelm-terminal-emulator/src/snapshot/mod.rs:686-692`, and `emulator.rs:134-141`, not run live. Live resizing
  passes `usize::MAX` (leaving live memory unbounded on repeated zero-scroll full-screen redraws + resizes), while
  checkpoint restore caps resize surplus at 1,000,000 cells. Bucket: `highest` (borderline `high`/`other`).
- Decision: Maintainer chose "Apply the same 1-million-character resize-surplus cap live too" (`fix spec+code`) on
  2026-12-28. Update `CONTRACT/session-view.md` R-KXZG3 and `crates/farhelm-terminal-emulator/CONTRACT.md` R-GW0RR /
  R-B1E1E.
- Completion criteria: Cap resize-kept scrollback surplus at 1,000,000 cells during live resizing in
  `vendor/alacritty_terminal/src/grid/resize.rs` (updating its patch file under `vendor/`), matching recovery and viewer
  bounds and setting the trimmed-history notice if ever exceeded, without losing history on ordinary resizing or a
  single full-screen resize at max geometry. Update the spec rules and add tests.
- Execution: planned in `plans/queue/resize-scrollback-surplus.md`

## trailing-quit-lose-saved-queued-prompt.md

- Outcome: `discard`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/gui/farhelm-gui/src/direct_agent/outbox.rs:84-99`,
  `view.rs:4042-4056`, `drafts.rs:1229-1249`, `desktop/quit.rs:88-126`, and
  `crates/farhelm-supervisor/src/direct_agent/codex/input.rs:281-291, 406-424, 653-657`,
  `runtime.rs:2595-2615, 5336-5385`, not run live. Quitting after Codex rejects a saved queued message (or expires a
  held steer) and before the refusal reaches the desktop exits without warning and loses the text. Bucket: `highest`.
- Decision: Maintainer chose "Drop without changes" (`discard`) on 2026-12-28: extreme edge case with limited impact,
  not worth fixing.
- Completion criteria: Remove `review_feedback_queue/trailing-quit-lose-saved-queued-prompt.md` and its
  `review_feedback_queue/INDEX.md` entry with no code or spec change.
- Execution: pending

## trailing-child-permission-waits-hide-active.md

- Outcome: `fix spec`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-supervisor/src/direct_agent/codex/tests.rs:1256-1289`, `codex/children.rs:695-703`,
  `direct_agent/runtime.rs:3190-3200, 3987-4001`, `crates/farhelm-proto/src/lib.rs:1053-1056`, and the GUI/helm stop,
  restart, and auto-suspend checks, not run with live Codex. While only a subagent awaits permission and the main Codex
  turn is active with `background_count == 0`, the session reports `(Waiting, false)` and is not treated as working.
  Bucket: `highest`.
- Decision: Maintainer chose "Accept this in the specification" (`fix spec`) on 2026-12-28 (not worth the back-and-forth
  complexity on confirmed vs unconfirmed work checks). Update `CONTRACT/sessions-restart.md` R-ZHVGQ,
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-N0Z5E, and `crates/farhelm-proto/CONTRACT.md` R-SCEC9.
- Completion criteria: Explicitly document in R-ZHVGQ / R-N0Z5E / R-SCEC9 that a main Codex turn running while only a
  subagent waits for permission approval (with no running subagents or background commands) reports Waiting without
  active work and is accepted as unprotected from unconfirmed Stop, Restart, or auto-suspend, with its rationale.
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## trailing-queued-focus-request-whose-target.md

- Outcome: `discard`
- Assessment: Confirmed on main (`2f226eacb`) by reading `vendor/gpui/src/window.rs:2106-2136, 4519, 4638, 8342-8353`,
  `crates/gui/farhelm-gui/src/focus.rs:479-481, 525-531, 912-928`, `actions.rs:707-725`, and `trash/dialog.rs:205-295`,
  not tested with a live screen reader. A Linux Wayland screen-reader focus request to a background row that vanishes
  mid-redraw skips `a11y_focus_filter`, leaving the one-frame key guard unarmed against an immediate Enter on an open
  confirmation. Bucket: `highest`.
- Decision: Maintainer chose "Drop without changes (defer to future accessibility pass)" (`discard`) on 2026-12-28.
- Completion criteria: Remove `review_feedback_queue/trailing-queued-focus-request-whose-target.md` and its
  `review_feedback_queue/INDEX.md` entry with no code or spec change.
- Execution: pending

## trailing-reboot-during-catch-up-loses.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-supervisor/src/service/direct_stream.rs:233-247`,
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:4103-4140, 4247-4251, 4379-4380, 4570`, `transcript.rs:936`, and
  `session_pane/card.rs:475-550`, not run live. Waiting until `Prompts { last: true }` to call `remember_queue` drops a
  complete waiting queue that already arrived in `Snapshot` if the host reboots mid-catch-up. Bucket: `highest`.
- Decision: Maintainer chose "Save the waiting queue for reboot recovery as soon as it arrives" (`fix code`) on
  2026-12-28 (chosen because the fix is tiny and simple).
- Completion criteria: Call `waiting.replace_messages(&snapshot.queued_prompts)` (including when empty) as soon as
  `Snapshot` is applied in `direct_agent/view.rs`, while keeping `forget_returned` on `Prompts { last: true }` and live
  updates. Add a regression test covering a disconnect/reboot after `Snapshot` and before `Prompts { last: true }`.
- Execution: planned in `plans/queue/reboot-during-chat-catch-up.md`

## trailing-recording-delivered-history-loses-local.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2592-2645, 6250-6289, 7155-7225`, `drafts.rs:822-842, 1203-1251`,
  `voice/recordings.rs:488-490, 668-675`, and existing test `a_late_recording_follows_the_displaced_draft`
  (`direct_agent/tests/undelivered.rs:974-1002`), not run chained with skipped Replace. When a voice upload finishes
  after its draft was moved into prompt history, Farhelm attaches it only to hidden history and deletes the local saved
  recording, so Quit forgets the in-app path and a later skipped Replace deletes the host file too. Bucket: `highest`
  (via Replace; `high` for Quit alone).
- Decision: Maintainer chose "Keep the local recording in the saved-recording bar until it reaches an active prompt box"
  (`fix spec+code`) on 2026-12-28 (because the fix is simple). Update `CONTRACT/voice-dictation.md` R-3J7J9 / R-27FD6
  and `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` R-04EA0 / R-1S9PD.
- Completion criteria: When a voice upload finishes and its owning draft is in prompt history (not the active draft
  shown in the prompt box), keep the recording in the saved-recording bar (reusing the already-uploaded host file on a
  later Send) instead of attaching it only to hidden history and calling `recordings::delivered`. Update R-3J7J9,
  R-27FD6, R-04EA0, R-1S9PD, and `a_late_recording_follows_the_displaced_draft` (plus a test for Replace/Quit
  protection).
- Execution: planned in `plans/queue/voice-upload-in-prompt-history.md`

## trailing-cancelling-composition-upload-turn-returned.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:4930, 6416-6439, 6900-6960, 7235`,
  `slash.rs:861-876, 936, 1038-1065`, `vendor/gpui_platform_linux/src/linux/wayland/window.rs:1512-1515`, and supervisor
  `runtime.rs:2407, 2642-2644, 3426`, not run live with an IME. A file upload finishing during IME composition after a
  returned `/clear` runs `sync_draft` on provisional marked text, permanently switching `DraftKind::Message` to
  `DraftKind::Typed`, so cancelling composition and pressing Enter runs built-in `/clear` and erases host-only
  undelivered prompts. Bucket: `highest`.
- Decision: Maintainer chose "Keep returned-message meaning tied only to committed edits during composition"
  (`fix code`) on 2026-12-28.
- Completion criteria: Prevent an async upload finishing during active IME composition (`holds_marked_text`) from
  changing a returned message's (or picked command's) `DraftKind` while preserving voice-recording offset tracking
  during composition. Add a regression test covering a returned `/clear` with an upload finishing mid-composition
  followed by cancelling composition and pressing Enter.
- Execution: planned in `plans/queue/ime-cancel-upload-returned-clear.md`

## trailing-replace-silently-strand-writing-added.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/session_list/replace.rs:381-403, 559-575, 618-648`, `session_pane.rs:854-863`,
  `direct_agent/view.rs:6381-6398`, and `drafts.rs:873-882, 1244-1305`, not run live. While Replace is in flight on an
  open chat with an empty prompt box, the old editor stays editable and anything typed or pasted is silently discarded
  when Replace finishes. Bucket: `highest`.
- Decision: One question settled 2 findings: "Typing a new message in a chat session while Replace is running or waiting
  on its YOLO question: should Farhelm block editing or warn again?" The maintainer chose "Make the old prompt box
  read-only through both Replace and its waiting YOLO question" on 2026-12-28. For this finding that means
  `fix spec+code` (update `CONTRACT/sessions-lifecycle.md` / `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`).
- Completion criteria: Make a chat session's prompt box read-only from the moment Replace (plain, launcher, or bulk) is
  confirmed until it finishes, fails, or is cancelled — blocking typing, pasting, dictation, attachments, and sending
  while keeping existing text selectable/copyable and showing a short status note explaining why (preserving the lock
  across session switches and showing a clear note if Replace times out). Update the spec and add tests.
- Execution: planned in `plans/queue/replace-readonly-prompt-box.md`

## trailing-earlier-draft-consent-covers-completely.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/session_list/replace.rs:206-208, 408-413, 446-450` and `replace_yolo.rs:268-283, 344-360`,
  not run live. Because `Sent.had_draft` is a boolean, after confirming loss of an earlier draft or failed-message copy,
  the editor stays editable while the inline **Confirm YOLO launch** question sits open and any newly written draft is
  discarded without warning when answered. Bucket: `highest`.
- Decision: One question settled 2 findings: "Typing a new message in a chat session while Replace is running or waiting
  on its YOLO question: should Farhelm block editing or warn again?" The maintainer chose "Make the old prompt box
  read-only through both Replace and its waiting YOLO question" on 2026-12-28. For this finding that means
  `fix spec+code` (update `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` R-WCVME and direct-agent/lifecycle
  specs).
- Completion criteria: Keep the old chat prompt box read-only while Replace's inline YOLO confirmation question is open
  as well (blocking typing, pasting, dictation, attachments, and sending while keeping existing text copyable), show a
  short note beside the box with a **Cancel** action that cancels the waiting YOLO question and unlocks editing
  immediately, and keep checking for newly arrived failed-message recovery text before completing a YOLO answer. Update
  the spec and add tests.
- Execution: planned in `plans/queue/replace-readonly-prompt-box.md`

## trailing-quit-warns-waiting-clone-message.md

- Outcome: `discard`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/launcher/launch.rs:354-393, 1325-1360, 1699-1779`, `entry.rs:110, 171, 262-280`, and
  `desktop/quit.rs:150-163, 205-225`, not run live. After dismissing a failed Clone/Replace launch notice and deleting
  the original session, Quit warns about the waiting first message and points to routes that no longer exist. Bucket:
  `highest` (uncertain; Quit warns, not silent).
- Decision: Maintainer chose "Drop without changes (matches your 2026-12-28 review)" (`discard`) on 2026-12-28.
- Completion criteria: Remove `review_feedback_queue/trailing-quit-warns-waiting-clone-message.md` and its
  `review_feedback_queue/INDEX.md` entry with no code or spec change.
- Execution: pending

## trailing-second-cold-supervisor-start-restored.md

- Outcome: `fix spec`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:679-705`,
  `service/core.rs:8035-8038, 8204-8231, 16189-16282`, `service/status.rs:893-898`, `session_cache.rs:141-149`, and
  `session_list/delete.rs:422-459`, not run live. Because `LaunchRecovery::AwaitingFirstState` is in-memory only, a
  second cold supervisor restart before a restored post-backup chat reports status drops the mandatory-confirmation flag
  under Skip session confirmations (while stale `Exited` remains server-guarded). Bucket: `highest`.
- Decision: Maintainer chose "Accept a second supervisor restart before first status in the specification" (`fix spec`)
  on 2026-12-28. Update `CONTRACT/session-status-row.md` R-A2A3P and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-N0Z5E.
- Completion criteria: Explicitly accept in R-A2A3P and R-N0Z5E that if the supervisor restarts a second time before a
  restored post-backup chat reports its first status, the session reverts to ordinary waiting-for-status until it
  reports or is confirmed gone, with its rationale (matching refused hosts on restart; restoring a supervisor database
  is unsupported manipulation of Farhelm-owned state and does not warrant a persistent SQLite schema migration).
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## trailing-recovered-chat-restart-stop-newly.md

- Outcome: `fix spec`
- Assessment: Mechanism confirmed on main (`2f226eacb`) in
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:2944-2964, 3040-3046, 4315-4396, 4464`,
  `direct_agent/runtime.rs:1043-1045, 6201-6236`, and `resume_goal.rs:217-295`; unverified whether a live disconnected
  idle/blocked Codex agent spontaneously starts background work during `claim_resume`. Bucket: `highest` (conditional on
  unverified trigger).
- Decision: Maintainer chose "Keep the single pre-verification check and document it in the specification" (`fix spec`)
  on 2026-12-28. Update `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` R-BB0YW and
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` R-BQ832.
- Completion criteria: Explicitly document in R-BB0YW and R-BQ832 that when Restart recovers a chat with no live runtime
  (so no client can send input during conversation verification), Farhelm checks the surviving agent once before
  verifying the conversation and does not re-check afterwards, with its rationale.
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## refused-retry-no-launch-sign.md

- Outcome: `fix spec`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/farhelm-supervisor/src/service/core.rs:11548-11610, 12398-12438` and `store.rs:3786-3796, 7349-7407`, not
  reproduced live. `#7223` added `later_launch_evidence`; `store/CONTRACT.md` R-DS43B already names the reboot known gap
  and `store/HISTORY.md` records maintainer acceptance on 2026-12-24 and 2026-12-28, but R-DS43B's own detail text lacks
  a `Why:`. Bucket: `high` (listed in `highest`).
- Decision: Maintainer chose "Keep current behavior and add the reason to the specification" (`fix spec`) on 2026-12-28.
  Update `crates/farhelm-supervisor/src/store/CONTRACT.md` R-DS43B.
- Completion criteria: Add a concise, modest `Why:` to `crates/farhelm-supervisor/src/store/CONTRACT.md` R-DS43B
  explaining that reboots mark never-started creates as `interrupted` in the same way, and removing an untouched entry
  allows the retry reservation's refusal to be settled rather than left pending.
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## nested-linux-supervisor-scope.md

- Outcome: `fix spec`
- Assessment: Confirmed on main (`2f226eacb`) by reading `crates/farhelm-desktop/src/lib.rs:1418-1495` and
  `crates/farhelm-supervisor/src/service/sweep.rs:710`, not run live. Starting the Linux desktop build from inside a
  Farhelm session places both app and spawned local supervisor in that session's systemd scope; other sessions survive
  in their own scopes. `R-FF6BP` and `R-SRER9` have summary-only `(accepted)` labels without detail-section acceptance
  or rationale. Bucket: `high` (listed in `highest`).
- Decision: Maintainer chose "Explicitly accept this in the specification with its reason" (`fix spec`) on 2026-12-28,
  with explicit instruction: "The spec needs to say that starting a Farhelm desktop application or any other component
  manually within a Farhelm session is simply unsupported. If we can cheaply and trivially refuse that with a nice error
  message, we do so, but we do not add significant complexity to deal with this case." Update
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` R-FF6BP and
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-SRER9 (and root/desktop spec where appropriate).
- Completion criteria: Add explicit `Accepted:` and `Why:` text to R-FF6BP and R-SRER9 (and any governing desktop rule)
  stating that starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session is
  unsupported (if it can be trivially refused with a clear error message, that is fine, but no significant complexity is
  added to support it), and note that other sessions survive in their own scopes and reconnect on reopen.
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`

## trailing-completed-replacement-clear-receive-held.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:4415-4514, 6731`, `outbox.rs:344-351, 495-561`,
  `session_pane/unavailable.rs:365-375` (`OwnedElsewhere`), `drafts.rs:517-527`, and supervisor `runtime.rs:2642`,
  `acp.rs:3368-3405`, not run live. When another Farhelm installation takes over an SSH host mid-`/clear`, the first
  desktop window keeps its in-memory `/clear`-held prompt alive across `OwnedElsewhere`, so taking the host back later
  sees `conversation_count == N + 1` and auto-sends the old held prompt into the other installation's conversation (or
  into a conversation already worked in elsewhere). Bucket: assessed `high` (listed in `highest`).
- Decision: Maintainer chose "Return `/clear`-held messages as unsent drafts whenever another installation takes over"
  (`fix spec+code`) on 2026-12-28 (submitted 2026-12-29T05:04Z), with explicit complexity gate: "If this turns out
  significantly more complicated during implementation, the plan should simply stop, and as a follow-up item, inform
  that it was not taken because of complexity." Update `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` R-A70GF.
- Completion criteria: When a host disconnects because another installation took it over (`OwnedElsewhere`), return all
  locally held `/clear` prompts across affected sessions to each session's prompt box (or Up history if the user has
  since typed something else), while preserving normal auto-sending across ordinary network disconnects. Update R-A70GF
  and add regression tests. Complexity gate: if implementation turns out significantly more complicated than the
  expected GUI-only change (~30–50 lines), stop and report as a follow-up that it was not taken due to complexity.
- Execution: planned in `plans/queue/host-takeover-mid-clear-hold.md`

## hangup-helper-number-reuse.md

- Outcome: `fix spec`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/agent-host/tests/host_lifecycle.rs:1035-1036, 1068-1069, 1093, 1124-1128` and `common/mod.rs:528-555`, reuse
  never observed. `INTERNALS.md` R-JZ3D1 explicitly permits single-user development tooling to signal same-run PIDs
  without rechecking (enacted 2026-10-10, `#1801`), but omits its own `Why:` sentence (the short-window rationale sits
  in R-AZJV7 below it). Bucket: `other` (listed in `highest`).
- Decision: Maintainer chose "Add the missing explanation to the developer-tooling rule (R-JZ3D1)" (`fix spec`) on
  2026-12-28. Update `INTERNALS.md` R-JZ3D1.
- Completion criteria: Add a concise, accurate `Why:` to `INTERNALS.md` R-JZ3D1 explaining why same-run process-number
  cleanup is accepted in single-user development tooling (short exposure in tests makes wraparound vanishingly unlikely,
  and avoiding pervasive PID-identity checks across dev tools keeps tooling simple).
- Execution: planned in `plans/queue/highest-triage-spec-clarifications.md`
