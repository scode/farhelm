# Dismissible session errors and unreachable Retry button

Make session error lines dismissible, clean up leftover rename refusals, let compact rows and the details bar show full
launch errors, give the unreachable-session card a working **Try now** button (sharing live probe progress and
availability with Hosts' **Retry**) and clearer host-state wording, and rewrite program-oriented Restart and
half-finished Replace refusals into plain next steps.

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` or `.jj` directory). That is the
innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that a remote of that nearest checkout points at `scode/farhelm` (comparing host,
owner, and repository name; SSH and HTTPS URLs match, with or without `.git`). If it does not, stop before the resume
protocol, write nothing (including the log), and tell the caller to run from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Dependencies

Wait for `session-list-nav-switcher.md` to land on `main` before starting this plan
(`(after session-list-nav-switcher.md)`). Both plans touch `crates/gui/farhelm-gui/src/session_list/row.rs` and
`crates/gui/farhelm-gui/src/session_list/status.rs`.

Note also that `held-click-consent-changes.md` (in flight at planning time) edits `session_list/outcome.rs`,
`session_pane/header.rs`, `session_pane/card.rs`, and `session_pane/unavailable.rs` to require
`ActionFrame::shown_before_press(cx)` on single-session controls; build the new **Dismiss** and **Try now** controls
with the same presentation guard (`R-G9KB0`).

## Goal

Resolve seven findings from `efforts/user-experience-tweaks/` across three focused draft PRs in one linear stack:

1. **`action-error-line-cannot-be-dismissed.md` (partial — remaining scope only):** The 20-second host reply timeout
   (`504` with `HelmMarker::HostReplyBound`) already draws as a neutral waiting line (`Tone::ReplyBound`) and clears
   automatically on pushed state (`R-0AM7N`, `R-FYHV7`, `R-S3ZQR`). What remains is a manual **Dismiss** control on
   session outcome lines so a user can clear any lingering refusal, partial result, recovery notice, or waiting line
   without having to start another operation on that session.
2. **`cancelled-rename-leaves-unlabelled-error.md`:** When a session rename is refused and the open modal Rename dialog
   displays the refusal, forget that refusal from the operation store so cancelling or closing the dialog leaves no red
   error line behind on the session row, header, or menu (while preserving `Tone::ReplyBound` 20-second timeout waiting
   lines on the row/header). Also give `Work::Rename` a `"Rename: "` prefix in `session_list::outcome::prefix` so any
   unshown Rename refusal that reaches the row names the action that failed.
3. **`compact-row-cuts-launch-error.md`:** Use paragraph hover help (`HoverHelp::paragraphs`, up to 440 px wide with no
   8-line clamp, `R-VVCRW`) for ended session statuses that quote host text (such as launch failures with terminal/agent
   output excerpts) on both compact rows' ended marks and the session pane details bar's ended badge, so the end of the
   failure output is not truncated.
4. **`unreachable-host-rows-name-supervisor.md`:** Replace `"Waiting for supervisor"` in session-list stale cause
   wording with plain host-centered words that match the Hosts panel: `"Connecting to host"` while connecting,
   `"Host unreachable, retrying"` while unreachable and re-probing, `"Local supervisor not running"` for the local
   no-supervisor case (`LOCAL_SUPERVISOR_NOT_RUNNING`), and `"Host disconnected"` for `HostStateView::Retired`. Extend
   the existing `CauseWords { name, help }` pairing so hover help for connecting/unreachable hosts explains that this is
   the session's last-known state, that Farhelm keeps trying, and that **Hosts** has the details (reusing
   `phase::remedy`'s sentence for the local no-supervisor case per `R-PJQMQ`, and keeping confirmed-missing environments
   ahead of the phase check so they never say Farhelm keeps trying).
5. **`unreachable-card-offers-no-retry.md`:** Add a neutral **Try now** button on the `Session unavailable` card for
   ordinary unreachable hosts (not local no-supervisor, not confirmed-missing environments, and not waiting on SSH
   sign-in) that invokes the existing `hosts::remedies::retry` path (`POST /api/hosts/{id}/retry`). Expose a single
   optional explicit-retry probe state on `HostView` (`retry_probe: Option<RetryProbe>` with `Running` / `Failed`)
   without changing `HostState::Unreachable` (`R-DG7E9`, `R-PGBW2`,
   `retry_now_on_an_unreachable_host_is_a_single_probe`). Share availability and running-probe progress across **Try
   now** and the Hosts menu's **Retry** (`R-KJ5VF`), showing live progress on both the unavailable card and the host's
   row in Hosts.
6. **`restart-refusals-address-programs.md`:** Rewrite program-oriented Restart refusals across `farhelm-supervisor` to
   drop non-existent `"refresh the session"` / `"re-present the offer"` / `"send the restart again with that consent"` /
   `"unattributed legacy identity"` jargon and give plain user-facing next steps that work in both the desktop app and
   the CLI (`farhelm agent restart --stop-if-running`, qualifying app-only actions with `"in the app"`, respecting
   legacy session limits per `R-EY4Z6`, and accurately reporting when `OfferChanged` already stopped a running agent).
   Surface the transcript path and OS error reason from the existing error chain on Codex transcript read failures, add
   launch-aware next steps to `resume_withdrawn_text` (`R-S25PS`), and align Pi and OMP pre-resume file verification
   with `R-816JY` (withdrawing and notifying on missing files, withdrawing silently on mismatched headers, symlinks,
   FIFOs, sockets, and other non-regular files, and refusing without withdrawing on transient OS read errors, matching
   Codex and Grok).
7. **`half-finished-replace-names-raw-ids.md`:** Replace raw `<entry-uuid>:<session-id>` strings in half-finished
   Replace failure messages with clear, surface-neutral human wording (`"the original (older) session"`, never
   `"this one"`) that holds on the session row, in the **Replace with…** launcher, and in the late **Notifications**
   bell, while logging both session IDs once the replacement exists (and the original's when the create is unconfirmed)
   as structured fields via `tracing::warn!`.

### Acceptance criteria

1. **Dismissible session outcome lines (PR 1):**
   - Every session outcome line shown on a session row (`session_list/outcome.rs::row_line`), below the open session
     header (`session_pane/header.rs`), on the recovery card (`session_pane/card.rs`), and for a refused Resume on the
     unavailable card (`session_pane/unavailable.rs`) has a compact, keyboard-reachable **Dismiss** control
     (`IconButton` with `Icon::Close`, tooltip and accessible name `"Dismiss"`, modeled on
     `session_pane/input_warning.rs` with `.keeps_focus_on_press()` and `.first_click_only(true)`). `menu_line` stays
     read-only for context inside the row menu.
   - Pressing **Dismiss** acts only when `ActionFrame::shown_before_press(cx)` holds, the UI session still matches, and
     the rendered contents of the line are unchanged: `work`, `message`, `detail`, `bulk_skip`, the YOLO-setting
     sentence (`note_yolo_allowed`), and the tone kind (with the host or waiting request it belongs to). Do **not**
     compare whole `Failure` values with `==` and do **not** add a monotonic per-record ID: exclude `ReplyBound::seen`
     from the comparison (since `forget_settled` can learn an unknown baseline without redrawing, which would make
     whole-`Failure` equality ignore valid Dismiss clicks), while ensuring an appended `bulk_skip` or YOLO sentence is
     never discarded by a click from an older frame (`R-G9KB0`, `R-DT3YT`).
   - Pressing **Dismiss** calls `Operations::forget(&OpKey::session(key), cx)` without opening the row or changing marks
     (`R-TH1N5`).
   - Swallow later clicks of a double-click on a session outcome line's **Dismiss** so they never reach a newly
     uncovered row or control (on a row, below the header, or on a card), while the next independent click works
     immediately (`R-6V6DF`). Add tests verifying that double-clicking a row's Dismiss opens no adjacent row and keeps
     marks, and that double-clicking the recovery card's Dismiss triggers no Restart.
   - When the **Dismiss** control held keyboard focus, removing the line lets the focus coordinator return focus home
     (`R-S0XCJ`).
   - Recovery lines (`Tone::RecoverSuspend`) place **Dismiss** cleanly beside the **Suspend** button without clipping
     wrapping text.
   - Add unit tests for both guard edge cases: (a) a waiting line whose `ReplyBound::seen` baseline is learned after
     drawing can still be dismissed, and (b) a `bulk_skip` appended after drawing is not dismissed by a stale click on
     the older frame.
2. **Cancelled rename cleanup and prefix (PR 1):**
   - In `crates/gui/farhelm-gui/src/session_list/rename.rs`, when a `DraftInput::save` completion delivers a
     non-`ReplyBound` refusal (`Outcome::Refused`) to the still-open modal `RenameEditor`, it forgets that refusal from
     `Operations` under `editor.subject.key()`. Cancelling or closing the editor afterward leaves no red failure line on
     the session row, header, or menu.
   - A 20-second `Tone::ReplyBound` timeout on Rename is not forgotten by that completion, so its neutral waiting line
     still follows `R-0AM7N`, `R-FYHV7`, and `R-XRY0V`.
   - `session_list::outcome::prefix(Work::Rename)` returns `Some("Rename: ")`, so any Rename refusal that arrives with
     no editor open and reaches the row carries its operation label.
3. **Unclamped compact and details-bar launch-error tooltips (PR 1):**
   - In `crates/gui/farhelm-gui/src/session_list/row.rs` (`ended_mark`) and
     `crates/gui/farhelm-gui/src/session_pane/details.rs` (`badge` for `Status::Ended`), any ended wording that quotes
     host text (`words.host.is_some()` / `ended.host.is_some()`) uses `HoverHelp::paragraphs([sentence])` instead of
     `HoverHelp::sentence(sentence)`.
   - A 700-character launch failure with terminal or agent output renders in the 440 px paragraph tooltip with no 8-line
     cut in both compact rows and the details bar, while short ended statuses without host text remain short help
     (`R-AVV1M`, `R-VVCRW`, `R-FPF2W`).
4. **Clearer unreachable-host cause wording (PR 2):**
   - `crates/gui/farhelm-gui/src/session_list/status.rs::cause` returns `"Connecting to host"` for non-sign-in
     `HostStateView::Connecting`, `"Local supervisor not running"` for `HostStateView::Unreachable` with
     `cause == LOCAL_SUPERVISOR_NOT_RUNNING`, `"Host unreachable, retrying"` for all other `HostStateView::Unreachable`,
     and `"Host disconnected"` for `HostStateView::Retired`. Keep the confirmed-missing environment check ahead of the
     phase check so confirmed-missing rows keep their own cause and never say Farhelm keeps trying.
   - The `Session unavailable` card heading derives from the same `status::cause`
     (`"Session unavailable — connecting to host"`, `"Session unavailable — host unreachable, retrying"`,
     `"Session unavailable — local supervisor not running"`).
   - Extend the existing `CauseWords { name, help }` pairing so hover help for `Connecting` and remote `Unreachable`
     says this is the session's last-known state, that Farhelm keeps trying, and that **Hosts** has the details; reuse
     `phase::remedy`'s sentence for the local no-supervisor case (`R-PJQMQ`) so there is no third wording of it.
5. **Working Try now button and shared Retry probe progress (PR 2):**
   - **Helm & UI channel (`HostView`):** Add a single optional field `retry_probe: Option<RetryProbe>` (`Running` |
     `Failed`, `#[serde(default, skip_serializing_if = "Option::is_none")]`) on `ActorStatus`
     (`crates/farhelm-helm/src/manager.rs`) and `HostView` (`crates/farhelm-proto/src/ui_channel.rs`). Keep
     `HostState::Unreachable` unchanged during the probe (preserving `R-DG7E9`, `R-PGBW2`, and
     `retry_now_on_an_unreachable_host_is_a_single_probe`).
   - **Explicit user-retry lifecycle:**
     - Only the `POST /api/hosts/{id}/retry` route sets `retry_probe = Some(RetryProbe::Running)` (and only while the
       host's state is `HostState::Unreachable`, before sending the nudge, bumping the fleet feed per `R-3FF5Q`).
       Internal `retry_now` callers (`provisioning/service.rs`, `hosts.rs`, `manager.rs`) and automatic background
       probes never set it.
     - Reuse `HostActor::run`'s existing `after_interrupt` (`nudge.interrupt_seen != last_settled_interrupt`) instead of
       building a second tracker. In the `AttemptOutcome::Failed` arm, transition `Some(Running)` to `Some(Failed)` when
       `after_interrupt` is true (bumping the fleet feed, without clearing `connection_failure` per `R-FNM4N` and
       without logging a phase transition per `R-AXV8P`).
     - Clear `retry_probe` to `None` (never `Failed`) whenever the attempt is superseded or interrupted by a host edit,
       removal, hold (`hold_connection`), takeover, or actor replacement (`R-2K0SM`), or whenever the host leaves
       `HostState::Unreachable` for any other state (`Connected`, `SignInNeeded` per `R-ZE16Y`, `VersionSkew`,
       `Suspended`, etc.). An interrupted or superseded attempt is never reported as failed.
     - Update the pinned contract fixture `crates/farhelm-helm/http-contract/host-list.json` and
       `crates/farhelm-helm/src/http_contract_tests.rs` so a host carries `retry_probe`, and verify
       `farhelm-desktop/src/local_host.rs` still decodes it.
     - Add helm tests for a failed user retry (`Running` -> `Failed`), an interrupted/superseded user retry (`Running`
       -> `None`, e.g. on host edit or hold), and an actor-replaced host.
   - **Shared GUI availability & Hosts row progress (`R-KJ5VF`, `R-X9EF2`, `R-JPHQX`):**
     - **Try now** on the unavailable card and **Retry** in the Hosts menu take their availability and unavailable
       reason from ONE shared helper covering: `host.retry_probe == Some(RetryProbe::Running)`, in-flight host work
       (`OpKey::host`), an active provisioning run (`hosts::offers`), and a pending session launch (`launch_in_flight`).
     - While `retry_probe == Some(RetryProbe::Running)`, **Try now** is disabled/busy with `"Trying now…"` (keeping
       keyboard focus on the button so focus is not bumped, matching `R-48MNQ`'s pattern), the Hosts menu's **Retry** is
       also unavailable with the same reason (so a second press cannot interrupt a slow dial), and the host's row in
       Hosts indicates the running attempt (e.g. `"Unreachable, trying now…"`) while keeping its phase `Unreachable`.
       Add these words only where the Hosts row draws its phase (`crates/gui/farhelm-gui/src/hosts.rs`, `phase_status`),
       or via `hosts/progress.rs::status` (updating its comment if used). Leave `phase::words` and `phase::host_words`
       unchanged so the attention list (`R-JPHQX`), the host rail, and the launcher keep `"Unreachable, retrying"`.
   - **Unavailable card presentation and submission:**
     - For an ordinary unreachable host (`HostStateView::Unreachable { .. }`) that is neither
       `LOCAL_SUPERVISOR_NOT_RUNNING`, nor a confirmed-missing environment, nor waiting on SSH sign-in, the
       `Session unavailable` card renders a neutral **Try now** button (guarded with
       `ActionFrame::shown_before_press(cx)` per `R-G9KB0`).
     - Pressing **Try now** calls `hosts::remedies::retry(host.id, false, Mark::take(cx), window, cx)` directly — no
       card-owned inline refusal line and no duplicate request builder (`R-KJ5VF`, `R-G9KB0`, `R-1AZV3`:
       `hosts::remedies::retry` already enforces `drawn_deleting`, opens the host refusal dialog over whatever is on
       screen when the request is refused, forgets the record, and announces via `status::announce` if the user moved
       on).
     - When `retry_probe == Some(RetryProbe::Failed)`, the card shows that the latest attempt still could not connect
       (alongside the updated diagnostics) until the user tries again, an edit, takeover, or hold clears it, or the host
       leaves `Unreachable` (surviving a window reset because the helm still reports `Failed`, `R-J5DDH`, `R-XC6EG`),
       and **Try now** is re-enabled. If the host connects, the card disappears as usual.
     - Add GUI tests verifying that **Try now** and the Hosts menu's **Retry** agree on availability and reason during
       an explicit probe, a provisioning run, and a pending launch, and that a refused **Try now** opens the host
       refusal dialog or announces via `R-1AZV3` when the user leaves.
6. **Human-readable Restart refusals and Pi/OMP exact-target handling (PR 3):**
   - No Restart refusal in `crates/farhelm-supervisor/src/` (including `service/core.rs`,
     `service/core/direct_agents.rs` including around line 4167, `service/core/vendor/codex.rs`,
     `service/core/vendor/grok.rs`, and `agent_kind/mod.rs`) tells the user to `"refresh the session"`,
     `"re-present the offer"`, or `"send the restart again with that consent"`, or uses `"unattributed legacy identity"`
     jargon.
   - **Working-agent unconsented Restart refusal** (`service/core.rs::refuse_unconsented_stop_reading`): works in both
     the desktop app and `farhelm agent restart` (`R-CRBR1`, `R-K9R36`, `R-2AHS7`), e.g.:
     `"This session's agent is working, so nothing was restarted. To stop it and restart, choose Restart again in the app to confirm, or pass --stop-if-running to farhelm agent restart."`
   - **Unavailable-offer refusals** (`service/core.rs`, `service/core/direct_agents.rs`): omit `"refresh the session"`
     and add no timing claims to direct agents (`R-C34JG`). For the direct-agent refusal near line 4167
     (`service/core/direct_agents.rs`), replace it with the same reason and next steps as `direct_not_captured_reason`
     in `crates/farhelm-proto/src/lib.rs` (dropping `"yet"` and giving actionable next steps per `R-0GZCQ` and
     `R-C34JG`).
   - **`OfferChanged` refusals** (`service/core.rs`, `service/core/direct_agents.rs`): both occur _after_ any running
     agent has already been stopped, so never say `"nothing was stopped"`. Say that the conversation changed while
     Restart was being prepared, any running agent was stopped and no new one started, and to try Restart again (with no
     timing claim for direct agents, `R-C34JG`).
   - **Missing-file, unreadable-file, and unverified-resume refusals & `resume_withdrawn_text`:**
     - Codex transient transcript read errors (`service/core/vendor/codex.rs`): format the existing error chain (which
       `open_regular_file` and `read_start` already annotate with `"opening <path>"` / `"reading <path>"` and the OS
       reason) and tell the user to try Restart again.
     - Missing-file refusals name the file path (critical for Pi/OMP where withdrawal clears the stored path) and never
       offer `"put the file back"` as a standalone fix (since restoring the file alone never reinstates Resume); pair it
       with `"then in the app use Restart with… to name this conversation, or use Replace to start over"` (tailored by
       launch capability below). Update `service/core/vendor/grok.rs` for the new `resume_withdrawn_text` signature and
       ensure its missing-file refusal matches these rules.
     - `unverified_resume_refusal` (`agent_kind/mod.rs`) covers legacy Codex identities and changed records as well as
       missing files, so it must not claim a file is missing; explain in plain language that nothing was stopped or
       relaunched and give accurate next steps.
     - **Launch-capability gating (`R-EY4Z6`, `R-S25PS`, `R-RAFEN`):** Legacy sessions are pointed only to **Replace
       with…** (never plain Replace or Restart with…). **Restart with…** is mentioned only when the launch is an agent
       launch whose harness `offers_named_conversation()`. Every mention of **Replace**, **Replace with…**, or **Restart
       with…** qualifies it as `"in the app"` (since `farhelm agent` has no replace command).
     - `resume_withdrawn_text` (`service/notifications.rs`) takes the launch (not only the agent name) so its actionable
       next steps match the launch capabilities, stay true after resolution (`R-S25PS`), and omit
       `"or no longer matched"` (since `R-816JY` allows this notification only for missing files). Add unit tests
       covering an agent launch, a command launch, and a legacy session.
   - **Pi and OMP `verify_report_only_resume` (`service/core.rs`):**
     - A missing file (`NotFound` on open) withdraws the durable resume offer via conditional compare-and-replace and
       records a single `NotificationKind::ResumeWithdrawn` session notification only when the conditional write wins
       (`R-GPBTV`, `R-H13YT`, `R-8CRM9`). Keep missing files (`NotFound`) distinct from unrecognized content so only
       missing files notify.
     - A mismatched ID, invalid header, symlink, FIFO, socket, or any other non-regular file fails closed and withdraws
       the durable resume offer silently with no notification (`R-ATR1C`, `R-A4311`). For Pi and OMP only, when opening
       the file fails with an error other than `NotFound`, inspect the path itself without following symlinks (do not
       decide by an errno list such as `ELOOP`/`ENXIO`, which misses sockets on macOS): if something that is not a
       regular file is there, the check failed and the offer is withdrawn silently; otherwise it is a transient OS read
       error and the offer stays. Leave `record_read_is_transient`, `open_regular_file`, and their Codex and Grok
       callers unchanged (`R-GPBTV`, `R-WAVPT`, `R-ARERC`).
     - **Transient OS read errors:** Any other OS read error refuses that Restart with a retry message naming the file
       and OS error reason while preserving the Resume offer (`R-816JY`), matching Codex and Grok.
     - Add tests covering: (a) missing file records exactly one `ResumeWithdrawn` notification and none when a newer
       report wins the race, (b) table test over Pi and OMP for different ID, invalid header, symlink, FIFO, and socket
       (withdrawn, no notification), and (c) `assert_resume_read_failure_is_retryable` for Pi and OMP.
7. **Clearer half-finished Replace failure messages (PR 3):**
   - `crates/farhelm-helm/src/sessions.rs` logs both full session references in `finish_replacement`, and the original's
     alone in the create-unconfirmed wrapper in `replace_session_inner` (where no replacement ID is known), as
     structured fields via `tracing::warn!` (escaped via `manager::peer_text` / structured fields per `R-BN9KY`,
     `R-RJVZX`, `R-YNDD0`) and uses ONE surface-neutral wording (`"the original (older) session"`, never `"this one"`)
     that holds on the original's row/header, in the **Replace with…** launcher alert (`R-Q8HQG`), and in the late
     **Notifications** bell (`LateReport::problem`, `R-W9SPS`, `R-BBMQG`):
     - **Definite removal refusal (inline `delete_error`):**
       `"The new session started, but the original (older) session couldn't be removed: <reason>. Delete the original when you're ready."`
     - **Wrapped typed `DeleteNeedsForce` / `DeleteNeedsUnconditional` (`ReplacementExists` context, where `{e:#}`
       appends `: <reason>`):**
       `"The new session started. Delete the original (older) session when you're ready. Farhelm couldn't remove it"`
       (keeping the typed cause intact in the error chain for HTTP 409 and `HelmMarker::ReplacementExists`, without
       putting the closing instruction after the cause).
     - **Wrapped `inherit_viewer_state` error (`ReplacementExists` context, where `{e:#}` appends `: <reason>`):**
       `"The new session started. Delete the original (older) session when you're ready. Farhelm couldn't copy its group, pin or mute settings"`
     - **Lost / unknown removal outcome (never calling an unconfirmed outcome a failure, `R-BBMQG`, and never claiming
       contact was lost when an unclear reply left the connection up, `R-WBB7X`):**
       `"The new session started, but Farhelm couldn't confirm that the original (older) session was removed (<reason>). If the original is still listed once the host is connected, delete it."`
     - **Unconfirmed create (original untouched):** Keep `advise_unanswered` so the typed `CreateUnanswered` cause, HTTP
       504 (`R-JEEEJ`), and unconfirmed classification (`R-BBMQG`) survive. Pass the advice
       `"The original (older) session wasn't removed, but its replacement may have started. Check the session list before replacing it again"`
       (no inline `(<reason>)`, since `CreateUnanswered` appends `. The host didn't confirm the launch: <reason>`).
   - Verify the combined sandbox sentence with `environment_retained` (`R-MSM0D`) reads cleanly.
   - Rename `..._reports_both_ids` / `..._reports_both_ids_and...` tests and update their `enforced_by` citations in
     `R-5ET5A`, `R-FZD2N`, `R-WBB7X`, and `R-SBZ3E` (`CONTRACT/destructive-consent.md`, citation only). Update
     assertions in `sessions_tests.rs`, `notices.rs`, `lifecycle_tests.rs`, and `replace_with_tests.rs`, and add: (a) a
     table test over every half-finished Replace message verifying no raw IDs, no `"this one"`, and clean sentence/cause
     punctuation, (b) a launcher alert test for **Replace with…**, and (c) a late Notifications bell test confirming no
     `"this one"` and honest unconfirmed wording (`R-BBMQG`).
8. **Bookkeeping, specs, comments, queue items, and tests:**
   - Every spec and history edit listed under `## Spec compliance` (`### Must change`) is made in the PR whose code
     changes that behavior, with `enforced_by:` references updated:
     - **PR 1:** `CONTRACT/sessions-lifecycle.md` (`R-FYHV7`), `CONTRACT/sessions-delete.md` (`R-5ZTSZ`),
       `CONTRACT/keyboard-focus.md` (`R-6V6DF`), `CONTRACT/environments-sandbox-sessions.md` (`R-1CJK0`, `R-QNYE5`,
       `R-CCZG5`), `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-0AM7N`, `R-VFSWX`, `R-HTBMC`), and
       `spec-lore/HISTORY.md` (entries for `R-5ZTSZ`, `R-6V6DF`, and `R-1CJK0`).
     - **PR 2:** `CONTRACT/session-list.md` (`R-MYHGM`), `CONTRACT/session-view.md` (`R-08DR0`),
       `CONTRACT/launcher-flow.md` (`R-X9EF2`), `crates/farhelm-proto/src/gui_api/CONTRACT.md` (new `retry_probe` rule
       beside `R-ER9V6`), and `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-AGKEP`).
     - **PR 3:** `CONTRACT/harness-pi.md` (`R-ATR1C`), `CONTRACT/harness-omp.md` (`R-A4311`),
       `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` (`R-EXQ3H`),
       `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-8CRM9`), `CONTRACT/notifications-notices.md`
       (`R-H13YT`), `CONTRACT/sessions-lifecycle.md` (`R-5ET5A`, `R-FZD2N`), `CONTRACT/destructive-consent.md`
       (`R-SBZ3E`, `enforced_by` citation only), `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-WBB7X`),
       `spec-lore/HISTORY.md` (entries for Pi/OMP read errors and Replace IDs), and
       `spec-lore/crates/farhelm-helm/src/sessions/HISTORY.md` (entry for `R-WBB7X`).
   - Update stale comments whose claims become false in the PR that changes each behavior:
     - **PR 1:** `operations.rs` (`Operations::forget`, `Operations::failure`), `session_list/outcome.rs` (module docs
       and `prefix` doc comment).
     - **PR 2:** `session_pane/unavailable.rs` (`Notice::cause`), `session_list/status.rs` (module docs),
       `session_list/row.rs` (`compact_help`, `detail_line`), `goldens/mod.rs` (quoting `"Waiting for supervisor"`),
       docs and assertions in `summary_tests.rs`, `row_tests.rs`, and `compact_tests.rs`, and
       `hosts/progress.rs::status` if PR 2 routes the Hosts-row progress words through it.
     - **PR 3:** `service/core.rs` (`verify_report_only_resume`, `relaunch_argv`), `sessions.rs` (`do_replace_session`,
       `replace_session_inner`, `finish_replacement`, `ReplacementExists::message`), and test docs in
       `crates/farhelm-helm/src/notices.rs` (line 1774) and `crates/farhelm-helm/src/sessions_tests.rs` (lines 8568,
       10280, 10282).
   - Update affected `review_feedback_queue/` items in the owning PR:
     - **PR 2:** Narrow `review_feedback_queue/retry-on-unreachable-host-shows-nothing.md` (and its
       `review_feedback_queue/INDEX.md` entry) to its remaining Take-over case (since Retry on an unreachable host now
       shows live progress and prevents a second press from cancelling the running attempt).
     - **PR 3:** Remove `review_feedback_queue/trailing-late-replace-test-missing-id.md` and its
       `review_feedback_queue/INDEX.md` entry (that test gap is moot now that raw session IDs are logged rather than
       surfaced in the failure text).
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its bullet in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - **PR 1:** `action-error-line-cannot-be-dismissed.md`, `cancelled-rename-leaves-unlabelled-error.md`,
       `compact-row-cuts-launch-error.md`
     - **PR 2:** `unreachable-host-rows-name-supervisor.md`, `unreachable-card-offers-no-retry.md`
     - **PR 3:** `restart-refusals-address-programs.md`, `half-finished-replace-names-raw-ids.md`
   - The last code PR (PR 3) removes this plan's entry from `TODO.md`.
   - Every PR adds or updates its changelog fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog
     fragments"), passes targeted runtime tests, `cargo clippy`, `python3 -B scripts/spec-for check`,
     `python3 releasing/check-changelog.py format`, and any affected GUI goldens (`scripts/check-gui-goldens.py`).
   - Do not edit `efforts/user-experience-tweaks.md` (leave `Status:`, direction, decisions, `## Review of ...`, and new
     TODOs to plan review; reassess the effort in the delivery report).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`; drop a brief factual
     pointer note in `website/docs-notes.d/` in PR 2 noting that `website/src/content/docs/docs/using/session-list.mdx`
     line 24 still quotes `"Waiting for supervisor"`.

## Decisions already made

- **Triage scope:** Keep changes tightly focused on the concrete UX bugs in these seven findings. Drop out-of-scope
  polish mentioned as casual ideas in the reports: do not add timestamps to session error lines, do not add
  host-reconnect auto-clear heuristics for historical session refusals, and do not add an arbitrary "long outage"
  threshold timer on the unavailable card.
- **No-workhorse mode (settled):** Explicit no-workhorse execution; stops `scode-galaxy-brain` if active.
- **Per-PR review gate (settled):** Option 1 — a single fresh-context reviewer on `opus` at `high` effort with the
  general review charter below before finishing each PR.
- **Half-finished Replace wording (settled with maintainer — do not reverse):** Use plain
  `"the original (older) session"` wording everywhere (session row, **Replace with…** launcher alert, and late
  **Notifications** bell) and log both full session IDs as structured `tracing::warn!` fields in the helm (and the
  original's alone when an unconfirmed create has no replacement ID) instead of displaying raw
  `<entry-uuid>:<session-id>` strings. Update `R-5ET5A`, `R-FZD2N`, and `R-WBB7X` accordingly (confirmed with the
  maintainer).
- **Pi/OMP transient read errors (settled with maintainer — do not reverse):** Keep Restart available on temporary OS
  read errors for Pi and OMP, matching Codex and Grok (`R-816JY`). A transient read error refuses that Restart with a
  retry message naming the file and reason while preserving the Resume offer; missing files still withdraw and notify
  (`R-H13YT`), and symlinks, FIFOs, sockets, non-regular files, invalid headers, and mismatched IDs still withdraw
  silently. This reverses the 2026-12-24 discard (`pi-omp-restart-lost-on-read-failure.md`) and updates `R-ATR1C`,
  `R-A4311`, and `R-EXQ3H` (confirmed with the maintainer); `R-816JY` stays unchanged with no Pi/OMP exception.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The seven `efforts/user-experience-tweaks/` findings assigned to this plan,
  the settled maintainer and triage decisions above, and any later `## Decisions` recorded on this file.
- **Binding repository constraints:**
  - `CONTRACT/sessions-lifecycle.md` (`R-FYHV7`, `R-XRY0V`, `R-5ET5A`, `R-FZD2N`), `CONTRACT/sessions-delete.md`
    (`R-5ZTSZ`, `R-CP3RF`, `R-BBMQG`, `R-FN8KY`, `R-69EG5`), `CONTRACT/destructive-consent.md` (`R-SBZ3E`),
    `CONTRACT/sessions-restart.md` (`R-2AHS7`, `R-816JY`, `R-S3ZQR`, `R-4D6R9`), `CONTRACT/session-status-row.md`
    (`R-FPF2W`, `R-AW509`), `CONTRACT/session-list.md` (`R-MYHGM`, `R-TH1N5`), `CONTRACT/session-view.md` (`R-08DR0`,
    `R-48MNQ`, `R-C34JG`), `CONTRACT/hosts-connection.md` (`R-HJNNB`, `R-5P8XB`, `R-FNM4N`, `R-K0SBY`, `R-8E43S`),
    `CONTRACT/hosts-ui.md` (`R-1AZV3`, `R-JPHQX`), `CONTRACT/launcher-flow.md` (`R-X9EF2`),
    `CONTRACT/environments-sandbox-sessions.md` (`R-1CJK0`, `R-QNYE5`, `R-CCZG5`, `R-MSM0D`),
    `CONTRACT/notifications-notices.md` (`R-H13YT`, `R-S25PS`, `R-W9SPS`), `CONTRACT/keyboard-focus.md` (`R-S0XCJ`,
    `R-6V6DF`, `R-R6TZG`), `CONTRACT/helm-connection.md` (`R-G9KB0`, `R-J5DDH`), `CONTRACT/global.md` (`R-0GZCQ`,
    `R-BN9KY`, `R-KJ5VF`), `CONTRACT/harness-codex.md` (`R-BBB1K`), `CONTRACT/harness-pi.md` (`R-ATR1C`),
    `CONTRACT/harness-omp.md` (`R-A4311`), `CONTRACT/agent-cli-core.md` (`R-CRBR1`, `R-B9YFG`, `R-RAFEN`),
    `CONTRACT/durability-and-upgrades.md` (`R-EY4Z6`), `INTERNALS.md` (`R-48XTJ`, `R-R73TB`, `R-RJVZX`, `R-YNDD0`,
    `R-S6GA7`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`).
  - Module contracts: `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-0AM7N`, `R-08Z5Q`, `R-VFSWX`,
    `R-HTBMC`), `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-AVV1M`, `R-VVCRW`),
    `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-4NHYT`, `R-XC6EG`, `R-H800G`),
    `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` (`R-PJQMQ`), `crates/farhelm-proto/src/gui_api/CONTRACT.md`
    (`R-ER9V6`, `R-D243J`, `R-NK265`, plus new `retry_probe` rule), `crates/farhelm-helm/CONTRACT.md` (`R-YFS7C`),
    `crates/farhelm-helm/INTERNALS.md` (`R-3FF5Q`), `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-WBB7X`,
    `R-JEEEJ`), `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-AGKEP`, `R-2K0SM`),
    `crates/farhelm-helm/src/manager/INTERNALS.md` (`R-DG7E9`, `R-PGBW2`, `R-AXV8P`),
    `crates/farhelm-supervisor/src/service/core/vendor/INTERNALS.md` (`R-WAVPT`),
    `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` (`R-ARERC`),
    `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-8CRM9`),
    `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` (`R-EXQ3H`), `crates/farhelm/src/agent/CONTRACT.md`
    (`R-K9R36`).
  - Repository rules: `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Code rules", "Tests and validation",
    "TODO.md and FLAKES.md"), `.agents/spec-compliance-review.md` ("Short UI operations", "Rules that need the
    maintainer", "Repeating a review"), `.agents/test-evidence.md`, `.agents/validation.md`,
    `.agents/user-facing-text-review.md`, `website/AGENTS.md` ("Regular changes do not edit docs pages"),
    `efforts/AGENTS.md`.
- **Planner-proposed implementation choices:**
  - **PR 1 (`01-dismiss-errors-rename-tooltips`)**:
    - Reuse `Operations::forget` (`crates/gui/farhelm-gui/src/operations.rs`) and `IconButton` with `Icon::Close` inside
      a shared helper in `crates/gui/farhelm-gui/src/session_list/outcome.rs` (generalizing `with_recovery` into an
      outcome-line row layout that accepts an optional recovery button and the Dismiss button, used by `row_line`,
      `header.rs`, `card.rs`, and `unavailable.rs`'s Resume refusal). Guard the Dismiss click with
      `ActionFrame::shown_before_press(cx)`, matching UI session, and a drawn-content comparison helper over `work`,
      `message`, `detail`, `bulk_skip`, YOLO-setting sentence, and tone kind (excluding `ReplyBound::seen`), plus
      double-click dismissal swallow protection (`R-6V6DF`, modeled on `session_pane/input_warning.rs`). Leave
      `menu_line` read-only for context inside the row menu.
    - Reuse `Operations::forget` inside `RenameEditor::save`'s `DraftInput::save` completion
      (`crates/gui/farhelm-gui/src/session_list/rename.rs`) whenever `Outcome::Refused` is not `Tone::ReplyBound`,
      matching `Operations::forget`'s documented timing contract. Update `prefix(Work::Rename)` to `Some("Rename: ")` in
      `session_list/outcome.rs`.
    - Reuse `HoverHelp::paragraphs` (`R-VVCRW`) in `crates/gui/farhelm-gui/src/session_list/row.rs` (`ended_mark`) and
      `crates/gui/farhelm-gui/src/session_pane/details.rs` (`badge`) when host text is quoted, rather than inventing a
      new tooltip form or changing `TOOLTIP_MAX_LINES`.
    - Apply PR 1's spec edits (`R-FYHV7`, `R-5ZTSZ`, `R-6V6DF`, `R-1CJK0`, `R-QNYE5`, `R-CCZG5`, `R-0AM7N`, `R-VFSWX`,
      `R-HTBMC`, `spec-lore/HISTORY.md` entries for `R-5ZTSZ`, `R-6V6DF`, and `R-1CJK0`), comment fixes, finding
      removals, and changelog fragment.
  - **PR 2 (`02-unreachable-labels-and-try-now`)**:
    - Update `status::cause` and extend `CauseWords { name, help }` in
      `crates/gui/farhelm-gui/src/session_list/status.rs` / `row.rs` (reusing `phase::remedy` for the local
      no-supervisor case and keeping confirmed-missing environments ahead of the phase check).
    - Add `retry_probe: Option<RetryProbe>` (`Running` | `Failed`,
      `#[serde(default, skip_serializing_if = "Option::is_none")]`) to `ActorStatus`
      (`crates/farhelm-helm/src/manager.rs`) and `HostView` (`crates/farhelm-proto/src/ui_channel.rs`), driven solely
      from the `POST /api/hosts/{id}/retry` user route while `HostState::Unreachable` and settled via `HostActor::run`'s
      existing `after_interrupt` (`nudge.interrupt_seen != last_settled_interrupt`). Update
      `crates/farhelm-helm/http-contract/host-list.json` and `http_contract_tests.rs`.
    - Add one shared Retry-availability helper across `crates/gui/farhelm-gui/src/hosts.rs` (`phase_status`),
      `hosts/offers.rs`, `hosts/menu.rs`, `hosts/remedies.rs`, `hosts/progress.rs`, and
      `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (`R-KJ5VF`, `R-X9EF2`, `R-JPHQX`). Have **Try now** call
      `hosts::remedies::retry(host.id, false, Mark::take(cx), window, cx)` directly (no card-owned inline refusal line),
      keep focus on **Try now** while `Running`, and show the running attempt on the host's row in Hosts only (leaving
      `phase::words` and `phase::host_words` unchanged so the attention list keeps `"Unreachable, retrying"`).
    - Apply PR 2's spec edits (`R-MYHGM`, `R-08DR0`, `R-X9EF2`, new `gui_api/CONTRACT.md` rule, `R-AGKEP`), comment
      fixes, `website/docs-notes.d/` pointer note, `review_feedback_queue/retry-on-unreachable-host-shows-nothing.md`
      narrowing, finding removals, and changelog fragment.
  - **PR 3 (`03-restart-and-replace-wording`)**:
    - Update Restart refusal strings in `crates/farhelm-supervisor/src/service/core.rs`,
      `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (including around line 4167 using
      `direct_not_captured_reason` wording and `OfferChanged`),
      `crates/farhelm-supervisor/src/service/core/vendor/codex.rs` (formatting the existing error chain),
      `crates/farhelm-supervisor/src/service/core/vendor/grok.rs` (updating its `resume_withdrawn_text` caller and
      missing-file refusal), `crates/farhelm-supervisor/src/agent_kind/mod.rs`, and
      `crates/farhelm-supervisor/src/service/notifications.rs` (passing launch info into `resume_withdrawn_text` for
      `R-EY4Z6` / `R-S25PS` / `R-RAFEN`).
    - In `verify_report_only_resume` (`crates/farhelm-supervisor/src/service/core.rs`), notify via
      `self.notify_session(..., NotificationKind::ResumeWithdrawn, ...)` only when conditional withdrawal wins on a
      missing file (`NotFound`, kept distinct from unrecognized content), keep symlinks, FIFOs, sockets, other
      non-regular files, invalid headers, and ID mismatches withdrawing silently (inspecting the path without following
      symlinks on non-`NotFound` open errors for Pi and OMP only, leaving `record_read_is_transient`,
      `open_regular_file`, and their Codex and Grok callers unchanged per `R-GPBTV`, `R-WAVPT`, `R-ARERC`), and refuse
      without withdrawing on transient OS read errors (matching Codex and Grok per `R-816JY`).
    - Update half-finished Replace messages in `crates/farhelm-helm/src/sessions.rs` (`finish_replacement` and
      `replace_session_inner`), logging both full session references in `finish_replacement` and the original's alone
      when the create is unconfirmed as structured `tracing::warn!` fields, keeping `advise_unanswered` for unconfirmed
      creates (`R-JEEEJ`, `R-BBMQG`), and keeping cause-final phrasing on the two `.context(ReplacementExists { ... })`
      branches. Update affected tests in `sessions_tests.rs`, `notices.rs`, `lifecycle_tests.rs`,
      `replace_with_tests.rs`, `codex_identity.rs`, and supervisor unit tests.
    - Apply PR 3's spec and history edits (`R-ATR1C`, `R-A4311`, `R-EXQ3H`, `R-8CRM9`, `R-H13YT`, `R-5ET5A`, `R-FZD2N`,
      `R-SBZ3E` `enforced_by` citation only, `R-WBB7X`, `spec-lore/HISTORY.md`,
      `spec-lore/crates/farhelm-helm/src/sessions/HISTORY.md`), comment fixes,
      `review_feedback_queue/trailing-late-replace-test-missing-id.md` removal, finding removals, `TODO.md` entry
      removal, and changelog fragment.

### Validation

Choose validation per `.agents/test-evidence.md` and `.agents/validation.md` (`## Finishing work` and applicable entries
for GUI unit/golden tests, helm unit and HTTP contract tests, supervisor unit tests, and e2e tests when touched). Run
runtime tests through `python3 scripts/record-test-run.py`. In addition, run `python3 -B scripts/spec-for check`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/check-test-sleeps.py` when Rust tests change, and
`scripts/check-gui-goldens.py` (updating and publishing goldens if rendered scenes such as stale rows, Hosts rows, or
the unavailable card intentionally change).

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with this exact charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the request, decisions, outline, current diff, and proposed departure (what changed, why it is necessary, and
which simpler alternative was ruled out). A close reuse-versus-duplication call within the agreed scope is a routine
fork: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Give any same-model sub-agent bounded units within the
outline; unapproved new mechanisms are outside its task.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by running
`cargo xtask records path plan/session-errors-and-retry` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"). The working log is `log.md` in the directory that command prints. Never put the log
beside the checkout.

Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists, read it in full and cross-check
it against reality (VCS state, open `plan/session-errors-and-retry/*` PRs on GitHub, and any `## Decisions` entries in
this plan file, per `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over. If `log.md`
does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed when they will finish the work sooner without costing quality, at your
  judgment. Concurrent sub-agents that would otherwise conflict may run in separate worktrees or jj workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the exact model and effort demanded under `## Review gate` (`opus` at `high` effort). Any
  scope reassessment runs at your own model and effort. When a demanded model is not available as a native sub-agent
  type, launch it through `scode-harness-shellout`.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the whole-stack spec-compliance review at step 11, and the step 11 user-facing text review) are
  exempt from any delegation restriction and are never routed through galaxy-brain.

## PR discipline

Build the work as a linear stack of draft PRs using the `jjstack` skill:

- Base the stack on `main@origin` (or on this plan's own open PRs when resuming, set up per
  `plans/.agents/executing.md`, "Executing one plan", step 6), never on another plan's PRs.
- Name bookmarks `plan/session-errors-and-retry/01-...`, `plan/session-errors-and-retry/02-...`,
  `plan/session-errors-and-retry/03-...`.
- Never rebase the stack onto `main@origin` mid-run or before delivery (`plans/.agents/executing.md`, steps 6, 8, and
  11). Restructure an earlier PR in this stack rather than stacking a fixup PR on top.
- Leave every PR as a draft; never mark one ready and never merge. Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" for commit messages and PR titles, and `AGENTS.md`, "Changelog fragments"
  for `releasing/changelog.d/` entries.

## Review gate

Before finishing each PR, run a single fresh-context reviewer on **`opus` at `high` effort** (explicit demand; launch
natively when available, otherwise via `scode-harness-shellout`). Supply the checkout root (filled in at run time), the
commit range or bookmark to review, the goal's acceptance criteria, and a private findings file in your scratch
directory. Give it this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address all findings before moving on.

Do **not** run a spec-compliance review per PR at step 8. Once the whole stack meets the done criterion, run:

1. One whole-stack spec-compliance review over `<stack-base>..<stack-tip>` per `plans/.agents/executing.md`, "Executing
   one plan", step 11 and `.agents/spec-compliance-review.md`.
2. One holistic user-facing text review over `<stack-base>..<stack-tip>` per `.agents/user-facing-text-review.md`
   (hard-coded to `gemini-4-neon` at `high` effort via Antigravity), since this stack changes user-visible in-app
   wording across session rows, cards, and refusal messages.

## Resource watchdog

Right after the resume protocol and before launching any sub-agent, start the `scode-build-goal` resource watchdog so
memory and disk stay monitored for the rest of the run.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time (never hardcode a home path). Put the status file at `farhelm-plan-session-errors-and-retry-watchdog.json`
  in the parent directory of the executing checkout (derived per `scode-build-goal`, "Placing the files", never inside
  the `plan/session-errors-and-retry` record directory).
- **Watched paths and thresholds:** Pass `--path` for the root of the executing checkout, the user's home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler when adding one; a removed path is
  measured at its nearest existing parent). Interval: 60 seconds. Use the script's default alert levels (filesystem
  under 5 GiB free or under a quarter of a <20 GiB filesystem, or under 10% free while also under 20 GiB; memory
  including cgroup limit under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum 30-minute timeout. Keep
  them in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run
  `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs through `skillette-codex-wake-on-exit`, then
  run `watchdog check --status <file>`. On an observer exit (status 10), acknowledge it, arm a fresh observer (and after
  `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm a new sampler),
  then run `check` and act.
- **Acting on alerts and failures:** On `ALERT`, `WORSE`, or a short `check`, stop launching new sub-agents, reclaim
  worktrees/caches this run owns, wait for or stop the sub-agent responsible, and resume only once `check` passes (if
  nothing this run owns can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a monitor exit,
  or a failing `check`, pause launches until monitoring is restored and `check` passes. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Verification:** Before starting the real monitors in each session, verify the mechanism on throwaway status files in
  your scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`; killing a sampler via its
  status-file `pid` reports an exit; `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals), then stop the throwaway runs.
- **Fallback and lifecycle:** If the harness has neither delivery mechanism or verification fails, log that, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries (never poll on a timer;
  without `deno`, launches pause until it is installed). Record handles, paths, and mechanism in `log.md`; on resume,
  stop any still-fresh earlier sampler before starting yours and run `check` before the first launch; stop your owned
  monitors when the plan closes.

## Decision logging and unattended fallback

Log major implementation decisions in `log.md` with a scannable `DECISION` label and the alternatives considered.

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — not even an optional question or offer. Resolve routine implementation forks within the agreed scope and
log them as `DECISION`. If you encounter a decision only the maintainer can make — such as an unlisted spec rule change
that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", a material scope expansion,
or a weakened guarantee — block per `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things
to know and possible follow-ups belong in the delivery report.

## Done criterion

Every PR in the stack exists as a draft on GitHub and has passed its `opus` `high` review gate, all seven findings are
removed from `efforts/user-experience-tweaks/` and `efforts/user-experience-tweaks/INDEX.md`, affected
`review_feedback_queue/` items are updated as specified above, this plan's `TODO.md` entry is removed in the last code
PR, and any `## Decisions` entry on this plan is satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`: Every failed operation surfaces a concrete, actionable error that works on every
  surface where it is read (row, launcher, bell, and CLI); dialogs never close as though a failed operation succeeded.
- `CONTRACT/global.md` `R-KJ5VF`: **Try now** and the Hosts menu's **Retry** behave identically, share the running-probe
  busy state and availability reason, and share one refusal presentation (`hosts::remedies::retry`); **Dismiss** acts on
  the single shared store record.
- `CONTRACT/global.md` `R-BN9KY`, `R-07RYQ`: Remote supervisor messages, host paths, and OS errors stay bounded and
  rendered escaped as host text.
- `CONTRACT/global.md` `R-X654M`: **Try now** adds no outbound destination.
- `CONTRACT/sessions-lifecycle.md` `R-XRY0V`: Rename refusal, late failure, or unconfirmed outcome leaves the draft and
  reason visible in the open editor; a 20-second host reply bound keeps the editor open with a neutral waiting message.
- `CONTRACT/sessions-lifecycle.md` `R-SA17S`, `R-DBKX9`: Rename cannot close while a Save is in flight.
- `CONTRACT/sessions-delete.md` `R-CP3RF`, `R-BBMQG`, `R-FN8KY`, `R-69EG5`: Late Replace outcomes reach the bell; an
  unconfirmed outcome is never called a failure; dismissing a row line never marks a bell entry read.
- `CONTRACT/destructive-consent.md` `R-SBZ3E`: Consent guards stay unchanged, and a failed Replace removal still reports
  both sessions (only its `enforced_by` test citation updates).
- `CONTRACT/sessions-restart.md` `R-2AHS7`, `R-ZHVGQ`, `R-4D6R9`, `R-816JY`, `R-S3ZQR`, `R-N3XXK`, `R-0ASFV`, `R-NWSAY`:
  Restart never fakes a resume, checks files only at Restart, asks before stopping work, keeps Resume on transient read
  errors (matching Codex and Grok), and keeps 20-second waiting-line triggers.
- `CONTRACT/harness-codex.md` `R-BBB1K`, `crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md` `R-GPBTV`,
  `crates/farhelm-supervisor/src/service/core/vendor/INTERNALS.md` `R-WAVPT`, and
  `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` `R-ARERC`: Missing or changed Codex evidence refuses
  Resume; notifications fire only when the conditional write wins; `record_read_is_transient` and Codex/Grok admission
  and Restart verification stay unchanged.
- `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-8J5JV`, `R-F9K19`, `R-VE4WN`, `R-RG0ME`: Restart refusal
  order and offers remain unchanged.
- `CONTRACT/harness-omp.md` `R-X27CD`, `R-4A28N`: Unverifiable or compressed OMP conversations still withdraw Resume.
- `CONTRACT/durability-and-upgrades.md` `R-EY4Z6`: Legacy sessions are pointed only to **Replace with…**, never plain
  Replace or Restart with….
- `CONTRACT/agent-cli-core.md` `R-CRBR1`, `R-B9YFG`, `R-RAFEN` and `crates/farhelm/src/agent/CONTRACT.md` `R-K9R36`: CLI
  working-agent consent is `--stop-if-running` (never inferred), and `farhelm agent` has no replace command.
- `CONTRACT/session-status-row.md` `R-FPF2W`, `R-AW509`: Compact ended rows carry full ended details (including launch
  failure details) in accessible text and tooltips without expanding the row; unreachable stays a cause, not a session
  status.
- `CONTRACT/session-list.md` `R-TH1N5`: **Dismiss** is a row control and never opens the row or clears marks.
- `CONTRACT/session-view.md` `R-48MNQ`, `R-C34JG`, `R-A8JR4`, `R-CA47T`, `R-ZW3YM`: Keep the calm unavailable-card
  aesthetic, busy-button focus preservation pattern, unchanged dropped-stream **Reconnect now**, unchanged recovery-card
  actions, and zero timing claims on direct-agent refusals.
- `CONTRACT/hosts-connection.md` `R-HJNNB`, `R-5P8XB`, `R-FNM4N`, `R-K0SBY`, `R-8E43S`: Automatic retries and periodic
  45-second re-probing continue unaffected; removing a gone host disposes of its cached sessions; `connection_failure`
  stays intact across probes; failed sign-in waiting and no-local-install rules stay unchanged.
- `CONTRACT/hosts-ui.md` `R-1AZV3`, `R-FAQTN`, `R-JPHQX`: A host command refusal that no visible surface shows is
  announced via a window notice; an explicit retry adds no attention row, cue, or amber edge; the attention list keeps
  `"Unreachable, retrying"`.
- `CONTRACT/environments-sandbox-sessions.md` `R-MSM0D`: A failed sandbox Replace still names the retained sandbox
  cleanly beside the new half-finished wording.
- `CONTRACT/notifications-notices.md` `R-S25PS`, `R-W6C2T`, `R-7SHMM`, `R-7WX44`, `R-EZETZ`, `R-W9SPS` and
  `crates/farhelm-supervisor/src/service/status/CONTRACT.md` `R-WBQ3F`: Notifications stay true after resolution and
  give actionable next steps; resolution follows the Resume offer; late bell entries name action, host, session, and
  reason with bounded, escaped text.
- `CONTRACT/keyboard-focus.md` `R-S0XCJ`, `R-QTNR6`, `R-RVVD7`, `R-KE5VJ`, `R-R6TZG`: Removing a focused control returns
  focus home; unavailable controls remain accessible and readable.
- `CONTRACT/helm-connection.md` `R-G9KB0`, `R-J5DDH` and `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-DT3YT`:
  Pointer and keyboard actions act only on the presented frame (`ActionFrame::shown_before_press(cx)` and
  rendered-content check); a window reset rebuilds from what the helm reports now (including `retry_probe`).
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-AVV1M`, `R-VVCRW`: Short help stays at 280 px / 8 lines
  (`R-AVV1M`); paragraph help (440 px, unclamped, clipped to window height minus 8 px, `R-VVCRW`) is used for long
  ended-status tooltips quoting host text.
- `crates/gui/farhelm-gui/src/store/CONTRACT.md` `R-4NHYT`, `R-XC6EG`, `R-H800G`: GUI branches on HTTP status and typed
  `HelmMarker` values, never on English refusal prose; UI resets rebuild from the new snapshot with no private copy of
  helm-pushed host state.
- `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` `R-PJQMQ`: Local no-supervisor remedy stays the app's own sentence
  alone, with dial failure as evidence.
- `crates/farhelm-proto/CONTRACT.md` `R-5MTN3` and `crates/farhelm-proto/src/gui_api/CONTRACT.md` `R-D243J`, `R-NK265`,
  `R-ER9V6`: New host fields exist once on `HostView`; retry paths use `ApiPath` without retargeting; a failed retry is
  never evidence that a sandbox or container is gone.
- `crates/farhelm-helm/CONTRACT.md` `R-YFS7C`, `crates/farhelm-helm/INTERNALS.md` `R-3FF5Q`, and
  `crates/farhelm-helm/src/sessions/CONTRACT.md` `R-JEEEJ` (and the unchanged parts of `R-WBB7X`): Client-steering
  signals come only from helm reasoning, fleet-feed bumps fire on probe start/end, and the 20-second host reply bound,
  `HelmMarker::HostReplyBound` / `HelmMarker::ReplacementExists`, HTTP 504 on unanswered creates, no rollback, no
  claimed success, known vs unknown separation, and not-found-as-success stay unchanged.
- `crates/farhelm-helm/src/notices/CONTRACT.md` `R-068V0`: Late problems keep their own bell entry with title, host, and
  outcome.
- `crates/farhelm-helm/src/manager/CONTRACT.md` `R-2K0SM`, `R-ZE16Y`, `R-SKZ9H`, `R-VDBMV` and
  `crates/farhelm-helm/src/manager/INTERNALS.md` `R-DG7E9`, `R-PGBW2`, `R-AXV8P`: One attempt with no fresh retry
  window, retired-host revival, sign-in transition, no false phase-transition log, and state/client read together.
- `INTERNALS.md` `R-48XTJ`, `R-R73TB`, `R-RJVZX`, `R-YNDD0`, `R-S6GA7`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`: Exhaustive
  per-harness dispatch, reasoned error translation, structured `tracing` fields for replacement IDs, actor-owned probe
  completion, and maintainer-confirmed decision history and reconciliation.

### Must change

1. **`CONTRACT/sessions-lifecycle.md` `R-FYHV7`** (PR 1, follows directly from settled behavior):
   - Current summary (sentences 2–3):
     `"A failure or partial result shows on the source row and at the top when reopened. Past the 20-second host reply bound, a neutral waiting line shows there until the action settles (exceptions in detail)."`
   - Current detail (waiting-line sentence):
     `"It goes on success, when the action's late notice arrives, on the session's next operation, on a window reset or when the session is gone."`
   - Planned new summary (sentences 2–3):
     `"A failure or partial result shows on the source row and at the top when reopened until the user dismisses it, starts another operation on the session or the window resets, except a Rename refusal that its open editor showed. Past the 20-second host reply bound, a neutral waiting line shows there until the action settles or the user dismisses it (exceptions in detail)."`
   - Planned new detail: Add paragraph after the first:
     `"The user can dismiss any of these lines on the row, below the header or on the session's card. That changes nothing about the action or its late report in the bell. The Rename editor keeps showing its own refusal (R-XRY0V), so the row and header don't repeat it, even after Cancel. A refusal that arrives with no editor open to show it still goes on the row."`
     And update the waiting-line sentence to include `"when the user dismisses it,"`.
2. **`crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-0AM7N`** (PR 1, follows directly from settled behavior):
   - Current summary:
     `"Clear on newer evidence for that session, action and, for a close, tab (missing rows, removals and accepted gaps in detail)."`
   - Current detail: `"The session's next operation clears the session's line, and a reset clears all lines."`
   - Planned new summary:
     `"Clear on newer evidence for that session, action and, for a close, tab, or when the user dismisses a session's line (missing rows, removals and accepted gaps in detail)."`
   - Planned new detail:
     `"The user's Dismiss or the session's next operation clears the session's line, and a reset clears all lines."`
3. **`CONTRACT/sessions-delete.md` `R-5ZTSZ`** (PR 1, follows directly from settled behavior — plus
   `spec-lore/HISTORY.md` entry under "Deleting sessions"):
   - Current summary: `"After a failed Delete, the cleanup failure stays visible."`
   - Planned new summary:
     `"After a failed Delete, the cleanup failure stays visible until the user dismisses it, starts another operation on the session, or the window resets (R-FYHV7)."`
   - Planned new detail:
     `"This holds whichever viewer outcome R-69EG5 produces. Apart from a window reset, Farhelm never hides the failure on its own while the session remains (R-FYHV7)."`
   - History entry in `spec-lore/HISTORY.md`: note narrowing the confirmed "cleanup failure kept visible" so the user
     can dismiss the line, citing plan `session-errors-and-retry`.
4. **`CONTRACT/keyboard-focus.md` `R-6V6DF`** (PR 1, follows directly from settled behavior — plus
   `spec-lore/HISTORY.md` entry):
   - Current summary: closed list ending with `"the upload messages it dismissed in a terminal or chat (R-EDBS2)"`.
   - Planned new summary: insert `", a session's outcome line that it dismissed (R-FYHV7)"` after `(R-EDBS2)`.
   - Planned new detail: add paragraph:
     `"The later clicks of a double-click on Dismiss for a session's outcome line reach nothing that moved into its place, on the row, below the header or on a card. The next independent click works at once."`
   - History entry in `spec-lore/HISTORY.md` citing this plan (matching the 2026-12-28 upload-message Dismiss entry).
5. **`CONTRACT/environments-sandbox-sessions.md` `R-1CJK0`, `R-QNYE5`, `R-CCZG5`** (PR 1, follows directly from settled
   behavior — plus `spec-lore/HISTORY.md` entry for `R-1CJK0`):
   - `R-1CJK0` summary: insert `"the user dismisses it,"` after `"until"`
     (`"...until the user dismisses it, the session leaves the list, its sandbox is being deleted or is gone, another action starts on the session, or the window resets"`).
   - `R-1CJK0` history entry in `spec-lore/HISTORY.md`: the user can now dismiss the 20-second notice that the
     2026-12-26 decision keeps on a session whose Delete carries on. Farhelm still never removes it early on its own.
     Source: plan `session-errors-and-retry`.
   - `R-QNYE5` summary: `"until the user dismisses it, the host is suspended/deleting or another action starts"`;
     detail: `"or when the user dismisses it or starts another action on the session"`.
   - `R-CCZG5` detail:
     `"It clears when the host is suspended or deleting, or when the user dismisses it or starts another action on the session. Suspend stays in the menu."`
6. **`crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-VFSWX` and `R-HTBMC`** (PR 1, follows directly from
   settled behavior):
   - `R-VFSWX` detail:
     `"Clear recovery on Suspended, Deleting, the user's dismissal or the next session action (R-CCZG5)."`
   - `R-HTBMC` detail: `"...until the user dismisses it or the session's next operation (R-FYHV7)."`
7. **`CONTRACT/session-list.md` `R-MYHGM`** (PR 2, follows directly from settled behavior):
   - Current detail: ``"The cause mark reads, for example, \``Waiting for supervisor\` or \`Host needs update\`."`
   - Planned new detail: ``"The cause mark reads, for example, \``Host unreachable, retrying\` or \`Host needs
     update\`."`
8. **`CONTRACT/session-view.md` `R-08DR0`** (PR 2, follows directly from settled behavior):
   - Current summary & detail: Describes the calm unavailable card with cause, remedy, diagnostics, offline message
     Copy, and confirmed-missing environment deletion advice, without naming an immediate retry control.
   - Planned new summary (after first sentence):
     `"For an ordinary unreachable host it offers a neutral **Try now** that makes one connection attempt at once and says how it ended (exceptions in detail)."`
   - Planned new detail (new paragraph after the first):
     `"**Try now** is the host menu's Retry (R-AGKEP) and shares its availability and refusal handling (R-KJ5VF, R-X9EF2, R-1AZV3). While the attempt runs, the button says why it's unavailable, keeps focus and ignores presses. The host stays unreachable meanwhile. If it still can't be reached, the card says so until the user tries again, the host leaves Unreachable or something else clears the report (R-AGKEP). Leave the button out when no supervisor runs on the helm's own machine (R-PJQMQ), when the provider has confirmed the sandbox or container gone, and while SSH sign-in is needed."`
9. **`CONTRACT/launcher-flow.md` `R-X9EF2`** (PR 2, follows directly from settled behavior):
   - Current detail: lists `"the host menu's Retry, Adopt, ..."` among controls disabled during a pending launch.
   - Planned new detail: change to
     `"the host menu's Retry and the same action on the unavailable-session card (**Try now**), the host menu's Adopt, ..."`.
10. **New rule in `crates/farhelm-proto/src/gui_api/CONTRACT.md`** (PR 2, follows directly from settled behavior —
    placed under "Other shared shapes" beside `R-ER9V6`, minting a fresh rule ID during PR 2):
    - Current text: no current rule.
    - Planned new summary:
      `"The host view reports a user's Retry of an unreachable host separately from the connection phase: whether that attempt is running, or that the latest one ended without connecting. Automatic probes and internal retries never set it. The running state ends however the attempt ends, including when something supersedes it. Leaving Unreachable clears it. Absent establishes nothing. Omit when unset and default on receipt."`
    - Planned new detail:
      `"A new press transitions from absent or failed to running, and a failed settled dial transitions from running to failed, so repeated failed attempts with identical diagnostics remain distinguishable without a counter. This changes no phase and no retry cadence (R-AGKEP)."`
    - Planned `enforced_by`: the updated HTTP contract test, the new helm tests for a failed, an interrupted, and an
      actor-replaced user retry, and `review`.
11. **`crates/farhelm-helm/src/manager/CONTRACT.md` `R-AGKEP`** (PR 2, follows directly from settled behavior):
    - Current summary:
      `"An explicit retry makes one attempt and returns to the re-probe cadence; on a connected host it is a real reconnect."`
    - Current detail: `"A retry is the same restart as an edit without the fresh active window."`
    - Planned new summary:
      `"An explicit retry makes one attempt and returns to the re-probe cadence; on a connected host it is a real reconnect. While a user's retry of an unreachable host runs, the host stays unreachable and the hosts list reports that the attempt is running, then whether it ended without connecting."`
    - Planned new detail (addition after the sentence above, citing the new `gui_api` rule):
      `"Only the user's own retry reports progress, not one the helm sends itself. The progress ends when the attempt ends in any state, when an edit, a removal, a takeover or a hold interrupts it, or when the host's actor is replaced. An interrupted attempt is not reported as a failed one."`
12. **`CONTRACT/notifications-notices.md` `R-H13YT` and `crates/farhelm-supervisor/src/service/status/CONTRACT.md`
    `R-8CRM9`** (PR 3, follows directly from settled behavior; read-error sentence in `R-8CRM9` reflects the
    maintainer-confirmed Pi/OMP decision):
    - `R-H13YT` current summary (first sentence):
      `"A notification covers a terminal Codex or Grok conversation record that Restart finds missing, which withdraws the resume offer."`
    - `R-H13YT` planned new summary (first sentence):
      `"A notification covers a terminal Codex, Grok, Pi or OMP conversation record that Restart finds missing, which withdraws the resume offer."`
      Update its detail heading to `"A missing conversation record found by Restart"`.
    - `R-8CRM9` current summary (first sentence):
      `"Terminal Codex and Grok warn only on withdrawal for missing evidence."`
    - `R-8CRM9` planned new summary (first sentence):
      `"Terminal Codex, Grok, Pi and OMP warn only on withdrawal for missing evidence."`
    - `R-8CRM9` planned new detail (first paragraph):
      `"Farhelm reads an admitted record again only at Restart (R-4D6R9, R-EXQ3H). For terminal Codex, Grok, Pi and OMP, only the Restart that commits withdrawal for missing evidence may notify (R-816JY, R-GPBTV, R-ATR1C). Mismatched evidence withdraws silently. A read error leaves the offer intact."`
13. **`CONTRACT/harness-pi.md` `R-ATR1C`, `CONTRACT/harness-omp.md` `R-A4311`, and
    `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` `R-EXQ3H`** (PR 3, **confirmed with the maintainer** —
    reverses the 2026-12-24 discard `pi-omp-restart-lost-on-read-failure.md`; plus `spec-lore/HISTORY.md` entry;
    `CONTRACT/sessions-restart.md` `R-816JY` stays unchanged):
    - `R-ATR1C` planned new summary:
      `"A Pi report without a session file withdraws the old resume target. Before a resume the exact file's first record must match, or the offer is withdrawn and the stale request refused. A read error only refuses that Restart (R-816JY). Neither ever launches fresh."`
    - `R-ATR1C` planned new detail:
      `"Before a Pi resume, Farhelm reads the bounded first record of that exact file without following symlinks and requires its session ID to match. A missing file, a symlink, anything else that isn't a regular file, an invalid header and a different ID all fail the check. A failed check withdraws the durable resume offer, which makes Restart unavailable, and rejects the stale Resume request. Only a missing file also notifies (R-H13YT). Any other OS error while opening or reading the file refuses that Restart with a retry message and keeps the offer (R-816JY). No outcome launches fresh under that request."`
    - `R-A4311` planned new summary:
      `"Before an OMP resume, the reported file's header (after at most one title slot) must be a version-3 session header with the reported ID, or the offer is withdrawn and the request refused. A read error only refuses that Restart (R-816JY). Neither ever launches fresh."`
    - `R-A4311` planned new detail (replacing `"anything else refuses. The refusal fails closed [...] rejected."`):
      `"any other content fails the check. What counts as a failed check, what withdraws the offer and what notifies are as for Pi (R-ATR1C)."`
    - ``R-EXQ3H`` planned new summary: ``"Only Resume opens the Pi file and checks its first \``type=session\` record. A
      failed check, but not a read error (R-ATR1C), compare-and-replaces the exact locator and generation with a same-ID
      fileless one."`
    - ``R-EXQ3H`` planned new detail (replacing the last two sentences):
      ``"When the check fails, the supervisor compare-and-replaces that exact locator and generation with a same-ID locator that names no file. Because the replacement is conditional, a concurrent newer report wins. A missing file notifies only if the replacement won. The stale resume request is refused with a \``Conflict\`,
      never a silent fresh launch."`
    - Record a `spec-lore/HISTORY.md` entry for `R-ATR1C`, `R-A4311`, and `R-EXQ3H` citing the maintainer's decision in
      plan `session-errors-and-retry` that reverses the 2026-12-24 discard `pi-omp-restart-lost-on-read-failure.md` so
      Pi and OMP match Codex and Grok (`R-816JY`).
14. **`CONTRACT/sessions-lifecycle.md` `R-5ET5A` & `R-FZD2N`, `crates/farhelm-helm/src/sessions/CONTRACT.md` `R-WBB7X`,
    and `CONTRACT/destructive-consent.md` `R-SBZ3E` (`enforced_by` citation only)** (PR 3, **confirmed with the
    maintainer** for `R-5ET5A`, `R-FZD2N`, and `R-WBB7X`; mechanical citation update for `R-SBZ3E`; plus
    `spec-lore/HISTORY.md` and `spec-lore/crates/farhelm-helm/src/sessions/HISTORY.md` entries):
    - Current `R-5ET5A` summary:
      `"Replace creates before it deletes, so a failed create leaves the source untouched; if the following removal fails, the reply (past the reply deadline, the notice in the notices bell) names both sessions and the user resolves it by hand (accepted gap in detail). A source already gone by then counts as removed."`
    - Current `R-FZD2N` detail:
      `"It has the same asymmetry as R-5ET5A: an untouched source on a failed create, both ids named on a failed removal."`
    - Current `R-WBB7X` summary (first three sentences):
      `"If Delete fails after Replace creates, name both sessions by ID. A refused or unsent Delete leaves both. After a lost or unclear reply, say the replacement exists and the original must be checked before another Delete or retry."`
    - Planned new `R-5ET5A` summary:
      `"Replace creates before it deletes, so a failed create leaves the source untouched; if the following removal fails, the reply (past the reply deadline, the notice in the notices bell) says that the new session started and that the original was not removed or may still exist, and the user resolves it by hand (accepted gap in detail). A source already gone by then counts as removed."`
    - Planned new `R-5ET5A` detail (first paragraph, sentences 2–3):
      `"If the create succeeds and the removal that follows fails, the reply says that the new session started and what is known of the original. Past the reply deadline, the notice in the notices bell says so instead and names the original (R-CP3RF, R-W9SPS). The words must identify the original without relying on the row they appear on, because Replace with… also shows them in the launcher. Neither shows a session ID. The helm logs both full IDs."`
    - Planned new `R-FZD2N` detail:
      `"It has the same asymmetry as R-5ET5A: an untouched source on a failed create, and the same report on a failed removal."`
    - Planned new `R-WBB7X` summary (first three sentences; rest unchanged):
      `"If Delete fails after Replace creates, say that the new session started and tell the user what to do about the original, in words that hold on its row, in the launcher and in the notices bell. Log both session IDs instead of showing them. A refused or unsent Delete leaves both; after a lost or unclear reply, say that the original's removal is unconfirmed and that it is to be deleted only if it is still listed once the host is connected."`
    - Planned new `R-WBB7X` detail (replacing the first detail paragraph up to `"Neither shape rolls the create back"`;
      rest unchanged):
      `"Beyond R-5ET5A (the reply says that the new session started and what is known of the original): an explicit supervisor refusal other than not-found, or a delete that never reached the wire, is definite: the original was not removed, and the reply says so, gives the reason and tells the user to delete the original. A delete that reached the wire and then lost its answer (the connection dying after the frame was sent, or any other post-send ending the client cannot interpret) is not definite, since the supervisor may have completed it: the reply says that the new session started, that the removal is unconfirmed, and that the original is to be deleted only if it is still listed once the host is connected. An answer the client cannot interpret can leave the connection up, so the words do not claim that contact was lost. They call the source the original, older session and never \"this session\", because they also show in the launcher and in the notices bell. They show no session ID; the helm logs both full IDs."`
    - `CONTRACT/destructive-consent.md` `R-SBZ3E` (`enforced_by` citation only; rule text unchanged): update
      `test:crates/farhelm-helm/src/sessions_tests.rs::a_delete_failure_after_a_successful_create_reports_both_ids_and_leaves_both_rows`
      to the renamed test.
    - Record history entries in `spec-lore/HISTORY.md` and `spec-lore/crates/farhelm-helm/src/sessions/HISTORY.md`
      citing the maintainer's decision in plan `session-errors-and-retry`.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No. No helm↔supervisor protocol messages, framing, hello, grid, direct-agent stream,
  or stored launches change. Pi/OMP reuses the existing `ResumeWithdrawn` notification kind.
- **`R-6D400` (terminal and agent host wire):** No. Terminal hosts and agent hosts are untouched.
- **`R-RDJKN` (release site and web):** No. No update/announcement/feedback endpoints or website fetches change.
- **`R-ZM4W8` (persisted state):** No. `retry_probe` lives in helm memory only; Pi/OMP notifications use the existing
  stored notification kind.
- **`R-QMPWJ` (running sessions across builds):** No. Running sessions, locators, and accepted headers see no format or
  path changes (`R-ATR1C`, `R-A4311`).
- **`R-C5698` (installer and updater layout):** No. Installer, updater, Mac bundle, and release layout are untouched.
- **Wire/persisted compatibility across older/newer components:** Yes, narrowly — `HostView` on the embedded helm→GUI UI
  channel gains optional `retry_probe` with `#[serde(default, skip_serializing_if = "Option::is_none")]`, and its pinned
  fixture `crates/farhelm-helm/http-contract/host-list.json` is updated (verifying `farhelm-desktop/src/local_host.rs`
  still decodes it). `gui_api` is routed and updated.
- **Restart survival / running sessions after update:** No. A helm restart forgets transient retry-probe progress, which
  is expected.
- **Installer/updater/Mac bundle/release site:** No.
- **CLI surface agents are taught / what an agent sees in its terminal:** Yes (wording only) — supervisor Restart
  refusal wording (`service/core.rs`, `service/core/direct_agents.rs`, `vendor/codex.rs`, `vendor/grok.rs`,
  `agent_kind/mod.rs`) is returned verbatim to `farhelm agent restart`; opened `CONTRACT/sessions-restart.md`,
  `CONTRACT/session-view.md` (`R-C34JG`), `CONTRACT/agent-cli-core.md` (`R-CRBR1`, `R-B9YFG`, `R-RAFEN`), and
  `crates/farhelm/src/agent/CONTRACT.md` (`R-K9R36`). Working-agent refusals now name `--stop-if-running`, and app-only
  actions are qualified with `"in the app"`. No flags, exit codes, or JSON fields change.
- **Outbound connections, credentials, trust decisions, destructive actions:** Yes, narrowly for destructive actions —
  half-finished Replace failure wording guides the user to delete the original session rather than the new replacement
  (`R-SBZ3E` opened and preserved; surface-neutral `"the original (older) session"` phrasing prevents ambiguity in the
  launcher and Notifications bell). No new outbound connection, credential flow, or trust decision is added (**Try now**
  reuses `hosts::remedies::retry` / `POST /api/hosts/{id}/retry`, `R-X654M`).
- **Per-harness or per-provider branch outside `AGENTS.md`, "Code rules":** No. Codex/Grok/Pi/OMP resume verification
  stays inside the existing exhaustive dispatch in `service/core.rs::verify_report_only_resume` and
  `agent_kind/mod.rs::unverified_resume_refusal` (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`):**
  - **Dismiss** on session outcome lines is a synchronous local UI-session state clear (`Operations::forget`),
    completing immediately with no async overlap.
  - **Rename** stays inside its existing modal dialog (`RenameEditor`, `R-SA17S`, `R-DBKX9`), which already prevents
    overlap while a Save is in flight.
  - **Try now** on the `Session unavailable` card sends `POST /api/hosts/{id}/retry`, which the helm answers at once.
    The probe it starts is a network connection attempt of up to 20 seconds, which the helm also makes on its own while
    the user works elsewhere. `HostView.retry_probe == Some(Running)` makes both **Try now** and Hosts' **Retry**
    unavailable (keeping focus on **Try now** while busy) until the probe ends, so the user cannot start a second probe
    over it (`R-KJ5VF`, `R-AGKEP`).

### Execution-time review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 and `.agents/spec-compliance-review.md`, and handle any follow-up edits under
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change discovered during execution that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.

## Decisions

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim cfe7f6).
>
> Users still have to start another session action to clear an old error. The first change adds Dismiss and fixes
> lingering Rename errors and clipped launch details. It cannot pass the required repository check before opening a
> draft.
>
> On both the untouched starting revision and the first change, `python3 -B scripts/spec-for check` reports only the
> same two errors. A separate plan for terminal input and scrolling twice cites a rule about keeping the terminal at the
> bottom that has no definition on main yet (`plans/queue/terminal-input-and-scroll.md`, the reading-place rule). This
> executor cannot edit another plan or move this work to a newer base mid-run. No change to terminal scrolling is needed
> here.
>
> I recommend correcting the references through the planning flow first and resuming from the saved patches on that
> base. This delays Dismiss, retrying an unreachable host and clearer Restart and Replace errors, but preserves the
> check on each draft. Allowing those two errors for drafts would let review start sooner, but landing would still wait
> for a clean check and the exception would have to exclude any new errors.
>
> Should this plan restart on a corrected main, or may its three drafts proceed with only those two existing errors?

The maintainer's answer:

The landing monitor is answering under the blocked-plan delegation. Resume on corrected main using the saved patches.
The repository check now passes on main after #7373. Run it on the restored work and fix any errors before opening
drafts. No exception is needed. Include the original check failure and resolution in the report.
