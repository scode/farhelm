# Plan: Bound non-listening voice recording waits against unbounded sandbox billing

## Goal

Keep active voice dictation preventing idle auto-suspend on billed sandboxes, but add a fixed **10-minute** wall-clock
timeout in the desktop GUI's voice controller for non-listening waiting states where zero audio samples are arriving —
specifically `Phase::Opening` (waiting for macOS microphone permission or a stalled input start, including while
re-opening during a live microphone switch) and paused capture after a microphone error waiting for a replacement input.
When that timeout fires, cancel the stalled recording with an actionable error, discard any saved segments, release the
helm's `RecordingActivity` hold immediately so idle auto-suspend resumes its normal interval, and reject any late
permission grant or audio callback.

Verbatim TODO entry addressed (remove in the PR):

> **Revisit keeping a Tensorlake sandbox awake while a voice recording is open.** On 2026-12-21 the landing monitor
> answered a block on your behalf. Idle auto-suspend did not count an open voice recording as activity, so a sandbox
> could suspend while the user was speaking and the recording was thrown away without a word. The plan now has the
> desktop app tell the helm while a recording is open, and idle auto-suspend waits until it ends. That costs a protocol
> bump and billed sandbox time with no limit of its own: a hands-free recording left waiting for microphone permission
> or a replacement input keeps the sandbox awake until the user sends or cancels it. The alternative was to accept the
> gap and only show a notice when a suspension discards a recording. From plan `voice-dictated-prompts`.

### Acceptance criteria

1. A fixed 10-minute wall-clock timeout (`ticker::after`, stored as a `ticker::Deadline` on `Capture`) arms whenever
   capture enters a non-listening wait:
   - initial `Phase::Opening` (waiting for microphone permission or the first nonempty PCM buffer);
   - re-entering `Phase::Opening` during a live microphone switch; and
   - paused capture (`stream: None`, `Phase::Error(...)`) after a microphone error with earlier recorded samples.
2. When `VoiceEvent::Ready` arrives on the current stream (entering `Phase::Listening`), the non-listening wait deadline
   is cleared so normal speech keeps the full 10-minute PCM sample budget (`R-EX0PX`, `9,600,000` samples) unaffected by
   ordinary opening time.
3. If the 10-minute non-listening timeout fires while still waiting (including while the window is inactive, since
   `ticker::after` fires in inactive windows), `Controller` cancels the capture, drops `Capture` (releasing
   `Capture._activity` / `RecordingActivity` immediately so `ClientMessage::VoiceRecording { host: None }` goes to the
   helm and restarts the full idle interval), discards any earlier recorded segments (including on a live switch's
   `Opening` timeout), prevents any late permission grant or stream event from starting or reviving capture (`R-22S1P`),
   and posts a concrete, actionable window notice (`Notice::VoiceInputFailed`) that persists past 8 seconds even if the
   timeout fired while the window was inactive (`R-0GZCQ`, `R-EF4P7`, `R-M97AP`).
4. No new persisted user setting, database migration, or wire-protocol change is introduced.
5. `CONTRACT/environments-sandbox-sessions.md` (`R-AM9XZ`), `CONTRACT/voice-dictation.md` (`R-2P4J5`, `R-PPJJJ`),
   `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, and `spec-lore/HISTORY.md` (`R-SMCM7`) are updated in the same PR.
6. Deterministic GPUI tests using the seeded scheduler and `ticker` clock advancement (no real sleeps) verify all four
   cases (hands-free `Opening` timeout including inactive window + late `Ready` ignored, paused retry timeout, normal
   `Listening` clearing the non-listening deadline, and live-switch `Opening` timeout discarding prior segments), and
   the covered TODO entry is removed from `TODO.md`.

## Decisions already made

1. **Direction (maintainer choice, 2026-12-21):** Option B — keep the voice-recording keep-awake hold for active
   recording, and add a fixed wall-clock timeout on non-listening waits (`Opening` and paused microphone retry) so
   forgotten macOS permission dialogs or stalled inputs cannot keep a billed sandbox awake indefinitely.
2. **Fixed 10-minute constant (maintainer choice, 2026-12-21):** Use a fixed 10-minute constant in the desktop GUI
   controller (not a persisted user preference in Settings or `helm.db`).
3. **Live device-switch `Opening` timeout (maintainer choice, 2026-12-21):** If re-opening a replacement microphone
   during a live switch hits the 10-minute wait timeout while earlier segments exist, discard the earlier segments
   immediately with an error and release the keep-awake hold (do not loop back into another paused wait).
4. **Silently wedged `Listening` stream (maintainer choice, 2026-12-21):** If a stream delivers its first nonempty PCM
   buffer and then stops delivering buffers forever without reporting an error, leave that as an explicitly accepted gap
   in `R-AM9XZ`.
5. **Delegation mode:** No-workhorse mode.
6. **Per-PR review gate (maintainer choice, 2026-12-21):** Single fresh-context **Opus 5.5** agent at **high** effort
   with the general review charter below.
7. **Release note (maintainer choice, 2026-12-21):** `No release note needed.` (recorded verbatim in `## Release note`).

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and settled decisions:** Original TODO entry above plus the 2026-12-21 planning answers: Option
  B, fixed 10-minute constant for `Opening` and paused retry, discard earlier segments on switch-open timeout, silently
  wedged `Listening` stream accepted in `R-AM9XZ`, Opus 5.5 high review gate, and `No release note needed.`.
- **Binding repository constraints:**
  - `ticker::after` (`ticker::Deadline` stored on `Capture`) for GUI timers that must fire even in inactive windows and
    be tested deterministically under GPUI's seeded scheduler without real sleeps (`R-8MRC4`, `R-4K6V3`, `R-S3PJN`,
    `R-2HHWP`, `R-PFA82`, `R-HSMRA`, `.agents/test-authoring.md`).
  - Provider neutrality (`R-48XTJ`, `R-0404Z`) — the GUI stays provider-neutral and simply drops `RecordingActivity`.
  - Cancellation drops the native stream handle and invalidates `self.serial` (or checks capture identity) so late
    permission grants or callbacks never start capture (`R-22S1P`), and surfaces any shutdown warning (`R-2P4J5`).
  - Ordinary microphone-opening time still costs zero recording time against the 9,600,000-sample limit (`R-EX0PX`,
    `R-MC1DX`); amber `Opening` never turns into green `Listening` on elapsed time (`R-EF4P7`).
  - Reconcile all affected product parts, module contracts, and `spec-lore/HISTORY.md` (`R-4DGJ9`, `R-SMCM7`).
- **Planner-proposed implementation choices:**
  - Single PR (`plan/voice-recording-suspend-cap/01-bound-voice-wait`) because the timeout lives entirely in
    `crates/gui/farhelm-gui/src/voice/controller.rs` alongside its spec updates and deterministic GPUI tests.
  - Reuse the existing `ticker::after` / `ticker::Deadline` mechanism already used in `controller.rs` (for `TAP` and
    `message` expiration) rather than introducing a new timer task or helm-side watchdog.
  - Store `wait_timeout: Option<ticker::Deadline>` on `Capture` (arming it in `open()` and in `failed()` when entering
    paused retry, clearing it in `event()` on `VoiceEvent::Ready`, and clearing it in
    `Capture::stop(Intent::Send, ...)`). Rely on `ticker::Deadline`'s synchronous drop-cancellation (matching
    `Capture.tap`) rather than adding a separate capture-id counter or misusing stream-scoped `Controller.serial`.

### Single PR breakdown

**PR 1 (`plan/voice-recording-suspend-cap/01-bound-voice-wait`):**

1. In `crates/gui/farhelm-gui/src/voice/controller.rs`:
   - Add a `NON_LISTENING_TIMEOUT: Duration = Duration::from_secs(10 * 60)` constant and a
     `wait_timeout: Option<ticker::Deadline>` field on `Capture`.
   - Arm `wait_timeout` in `Controller::open` (covering both initial `Opening` and switch re-`Opening`) and in
     `Controller::failed` when transitioning to paused retry (`stream: None`, keeping earlier samples).
   - Clear `wait_timeout` when `VoiceEvent::Ready` enters `Phase::Listening`, and when `Capture::stop` receives
     `Intent::Send`.
   - On timeout expiry, take and drop `self.capture` (notifying its target, releasing `_activity: RecordingActivity`,
     and dropping any pending stream handle), and post a concrete, actionable window notice via
     `notices::post(Notice::VoiceInputFailed(...), cx)` (matching `suspended_notice()` / `disconnected_notice()`, so the
     message survives past 8 seconds when the timeout fires in an inactive window instead of being auto-cleared by
     `self.message(...)`; e.g., for `Opening`: microphone did not become ready within 10 minutes — check macOS
     microphone permission or choose another input and try again; for paused retry: paused recording timed out after 10
     minutes without a replacement microphone and was discarded). Keep any macOS shutdown-confirmation warning intact
     (`R-2P4J5`).
2. Update the spec files listed in `## Spec compliance` (`### Must change`):
   - `CONTRACT/environments-sandbox-sessions.md` (`R-AM9XZ`)
   - `CONTRACT/voice-dictation.md` (`R-2P4J5`, `R-PPJJJ`)
   - `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (overview prose, `R-22S1P`, and adding `"R-Y35VV"` to
     `implements_rules`)
   - `spec-lore/HISTORY.md` (`R-SMCM7`)
3. Add deterministic GPUI tests in `crates/gui/farhelm-gui/src/session_pane/tests.rs` (reusing its `live(cx)` harness)
   covering:
   - hands-free `Opening` timing out after 10 minutes (including while the window is inactive), posting a
     `Notice::VoiceInputFailed` notice that persists past 8 seconds, sending
     `ClientMessage::VoiceRecording { host: None }`, and ignoring a subsequent late `VoiceEvent::Ready`;
   - paused capture after a failed switch timing out after 10 minutes, discarding earlier segments, posting
     `Notice::VoiceInputFailed`, and releasing `RecordingActivity`;
   - `VoiceEvent::Ready` arriving before 10 minutes clearing the wait timeout so a normal recording past 10 minutes
     wall-clock (e.g., 5 minutes opening + 8 minutes listening) is not cut short by the wait timer;
   - live device-switch `Opening` timing out after 10 minutes discarding earlier segments immediately (not looping back
     into paused), posting `Notice::VoiceInputFailed`, and releasing `RecordingActivity`.
4. Run narrow voice/session_pane tests (`python3 scripts/record-test-run.py`), `python -B scripts/check-test-sleeps.py`,
   `cargo clippy --all-targets -- -D warnings` (never `--workspace`, per `R-WKWRY`), and
   `python3 -B scripts/spec-for check`.
5. Remove the covered TODO entry from `TODO.md`. Follow `AGENTS.md`, "Changelog fragments" for amending unreleased work:
   voice dictation has not shipped yet (`releasing/changelog.d/voice-dictation.md`), so update that unreleased fragment
   rather than adding a second entry, and validate with `python3 releasing/check-changelog.py format`.

## Scope reassessment

Before implementing a substantial departure from the outline, use a fresh-context review (at the executing agent's own
model and effort) with this exact planning charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure. Repeated corrective
reviews of the same component also require reassessing its necessity before another repair round. Same-model sub-agents
receive bounded units within the outline; unapproved new mechanisms are outside their task.

## The checkout

This goal runs inside a checkout of the `scode/farhelm` GitHub repository (any remote pointing at `scode/farhelm`,
whether SSH or HTTPS, with or without `.git`). The checkout is the nearest Git worktree or jj workspace containing the
executing session's working directory (a `.git` file counts as well as a `.git` directory). Confirm this before the
resume protocol; if the nearest checkout is not `scode/farhelm`, stop, write nothing, and report the mismatch. Every
project file path in this plan is relative to the checkout root the executing session runs in.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, resolve the plan's record
directory with `cargo xtask records path plan/voice-recording-suspend-cap` (`plans/.agents/outside-files.md`, "Files
outside the repository"). Invoke the `agent-resumeable` skill with that directory's `log.md`. If `log.md` already
exists, read it in full and cross-check it against GitHub (`plan/voice-recording-suspend-cap/*` PRs) and local VCS state
per `plans/.agents/executing.md`, steps 5–7, rather than starting over. If it does not exist, this is a fresh start.

## Execution mode

No-workhorse mode applies for the entire run. Do not send any unit of the executing agent's own decomposition to a
weaker model or a lower effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` at any point (if `scode-galaxy-brain` is already active when the run starts, this explicit
no-workhorse choice is the maintainer's instruction to stop it).

Same-model, same-effort sub-agents are allowed when useful for speed without costing quality; launch them natively or
via `scode-harness-shellout`. The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
check, cold reads of Blocked questions and reports, the spec-compliance review, and the user-facing text review) are
exempt from any delegation restriction and are never routed through `scode-galaxy-brain`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md` (steps 6, 8, 9, and 11).
- Build on `main@origin` from step 6 (or this plan's own open PRs on resume, never another plan's PRs); do not rebase
  onto `main@origin` mid-run or before delivery.
- Use bookmark `plan/voice-recording-suspend-cap/01-bound-voice-wait`. Keep PRs as drafts; never mark a PR ready and
  never merge. Restructure existing PRs of this plan instead of stacking fixups on top.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (including
  `python3 scripts/record-test-run.py`, `.agents/test-authoring.md`, `python -B scripts/check-test-sleeps.py`, and
  `python3 -B scripts/spec-for check`).
- Never edit `plans/`. Never edit user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md`
  when relevant) or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Remove the covered TODO entry from `TODO.md` in the final code PR.

## Review gate

Before finishing the PR, run an independent review by a single fresh-context **Opus 5.5** agent at **high** effort
(explicit pinned-model demand, launched natively when available or via `scode-harness-shellout` without hardcoding a
launch command here). Give the reviewer no conversation context — only the checkout root, commit range/bookmark, private
findings output path in scratch space, and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding before moving on.

## Resource watchdog

Right after the resume protocol and before any build, test, or delegation, start the `scode-build-goal` skill's
`scripts/watchdog` script (resolved with `realpath` at run time) to monitor memory and disk for the rest of the run:

- **Status file:** `farhelm-plan-voice-recording-suspend-cap-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files" — never inside the `plan/voice-recording-suspend-cap`
  record directory).
- **Watched paths:** `--path` for the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory under `/tmp/farhelm-tmp/<id>/`, and any worktree/build directory on
  another filesystem. Interval: 60 seconds; default alert thresholds.
- **Harness mechanics & verification:** Follow the `scode-build-goal` skill's "Resource watchdog" section for the
  executing harness (Claude Code Monitor, Codex `skillette-codex-wake-on-exit`, or plain background fallback), verifying
  on throwaway scratch files with `--interval 5` before starting the real monitors. Run `watchdog check --status <file>`
  before every workload launch and at natural boundaries. Act immediately on `ALERT`, `WORSE`, `STALE`, or `ERROR` per
  the skill, and stop the owned monitors at plan close (`plans/.agents/executing.md`, step 12).

## Decision logging

Log any consequential implementation decision in `plan/voice-recording-suspend-cap`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

## Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — no direct questions, no harness question-tool prompts, no optional follow-up offers, and no waiting for
confirmation. Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION`.
If a required decision exceeds the agreed scope, weakens a guarantee, or requires a maintainer-gated spec change not
listed in `## Spec compliance`, push consistent work and block per `plans/.agents/executing.md`, step 10. Record things
the maintainer should know and non-blocking follow-ups as statements in the delivery report.

## Done criterion

The goal is done when the single draft PR (`plan/voice-recording-suspend-cap/01-bound-voice-wait`) exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), and has passed its Opus 5.5 high review
gate, required validation, spec-compliance review, and user-facing text review (`plans/.agents/executing.md`, steps 8
and 11). Delivering the report is the executor's closing step, not part of this goal.

## Spec compliance

Reviewed at planning against
`scripts/spec-for crates/gui/farhelm-gui/src/voice/controller.rs crates/gui/farhelm-gui/src/voice/CONTRACT.md CONTRACT/environments-sandbox-sessions.md CONTRACT/voice-dictation.md`,
`scripts/spec-for --part voice-dictation`, and `scripts/spec-for --part environments-sandbox-sessions`.

During execution, follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review" (for this one-PR plan, one spec review commissioned for both
step 8 and step 11 scopes satisfies both steps). Any unlisted rule change that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-Y8JWQ` (`INTERNALS.md`): Do not distort wire shapes to avoid a protocol bump (none is needed here).
- `R-48XTJ` (`INTERNALS.md`), `R-0404Z` (`crates/farhelm-helm/src/environment/CONTRACT.md`): Keep GUI voice code
  provider-neutral; idle-suspension eligibility stays an exhaustive provider decision in the helm.
- `R-4DGJ9`, `R-SMCM7` (`INTERNALS.md`): Reconcile every detailed contract and test citing `R-AM9XZ`, `R-2P4J5`, and
  `R-PPJJJ`, and record the maintainer's confirmation in `spec-lore/HISTORY.md`.
- `R-0GZCQ` (`CONTRACT/global.md`), `R-EF4P7` (`CONTRACT/voice-dictation.md`), `R-M97AP`
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Timeout cancellation posts a concrete, actionable window notice
  (`Notice::VoiceInputFailed`) that persists when fired in an inactive window; never turn amber `Opening` into green
  `Listening` on elapsed time.
- `R-22S1P` (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`): Cancellation on timeout discards audio, prevents late
  permission grants or audio callbacks from starting capture, and preserves any macOS shutdown warning.
- `R-EX0PX` (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`), `R-MC1DX` (`CONTRACT/voice-dictation.md`): Keep the
  9,600,000-sample (10-minute) recording cap counting PCM samples so ordinary opening time costs no recording time.
- `R-06NS4` (`crates/gui/farhelm-gui/src/voice/INTERNALS.md`): Quit still cancels pending opens immediately without
  waiting; only a local user action starts capture.
- `R-8MRC4`, `R-4K6V3` (`crates/gui/INTERNALS.md`), `R-S3PJN`, `R-2HHWP`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-PFA82` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`),
  `R-HSMRA` (`crates/gui/farhelm-gui/INTERNALS.md`): Use `ticker::after` (`ticker::Deadline` stored on `Capture`) so the
  timer fires even in inactive windows, drops cleanly on cancel/UI-session reset, and runs deterministically under
  GPUI's seeded scheduler.
- `R-4EN7D` (`crates/farhelm-helm/src/environment/CONTRACT.md`), `R-0AT2H`
  (`CONTRACT/environments-sandbox-sessions.md`), `R-655AB` (`CONTRACT/tensorlake-hosts.md`), `R-QC2AG`
  (`CONTRACT/security.md`): Preserve idle auto-suspend timing, live-listing verification, and Tensorlake API call
  boundaries.
- `R-Y35VV`, `R-REG31` (`CONTRACT/keyboard-focus.md`): Once a timed-out recording is cancelled, dictation is inactive so
  Escape returns to the terminal as specified.
- `R-43VDK` (`crates/gui/farhelm-gui/src/desktop/CONTRACT.md`), `R-D81RN` (`CONTRACT/global.md`): Keep the existing
  window-to-embedded-helm UI channel contract intact.

### Must change

Every rule edit below is executed in PR 1 (`plan/voice-recording-suspend-cap/01-bound-voice-wait`):

1. **`R-AM9XZ`** (`CONTRACT/environments-sandbox-sessions.md`) — _confirmed with maintainer on planning page_:
   - **Current (detail):** "The hold has no time limit of its own: a hands-free recording left waiting for microphone
     permission or a replacement input keeps the sandbox awake and billing while connected until the user sends or
     cancels it (accepted)."
   - **Planned new text (detail):** State that non-listening waits (`Opening` the microphone, including during a live
     switch, and paused capture waiting for a replacement input) time out and cancel after 10 minutes, releasing the
     keep-awake hold and restarting the full idle interval (`R-2P4J5`), while a silently wedged `Listening` stream that
     stops producing audio buffers after its first buffer without reporting an error keeps the hold until cancelled or
     disconnected (accepted).
2. **`R-2P4J5`** (`CONTRACT/voice-dictation.md`) — _confirmed with maintainer on planning page_:
   - **Current (summary & detail):** Lists Cancel, plain Escape, host suspend, losing target, UI reset, displacement,
     quit, and window deactivation during hold or paused retry; states that the desktop app keeps the sandbox awake
     while opening, listening, or waiting for a replacement input without mentioning a wait timeout.
   - **Planned new text (summary & detail):** Add to both summary and detail that non-listening waits (opening the
     microphone, including during a live switch, and waiting for a replacement input after a failed switch) time out
     after 10 minutes, discarding the recording (and any earlier segments) with an actionable error and releasing the
     keep-awake hold (`R-AM9XZ`).
3. **`R-PPJJJ`** (`CONTRACT/voice-dictation.md`) — _confirmed with maintainer on planning page_:
   - **Current (summary & detail):** "After a failed switch keep earlier segments for an explicit hands-free retry until
     cancellation, including loss of window activation (R-2P4J5)." / "Escape, losing window activation or losing the
     target discards the saved segments."
   - **Planned new text (summary & detail):** Add that waiting for a replacement input (whether paused or re-opening a
     replacement microphone during a live switch) also times out after 10 minutes and discards the saved segments with
     an error (`R-2P4J5`).
4. **`crates/gui/farhelm-gui/src/voice/CONTRACT.md`** (overview prose, `R-22S1P`, and manifest `implements_rules`) —
   _follows directly from settled behavior_:
   - **Current (overview lines 23–25):** "Report activity to the helm from the start of the recording until cancellation
     or handoff. The recording keeps its host awake even while waiting for microphone permission or a replacement
     input." Manifest `implements_rules` omits `"R-Y35VV"`.
   - **Planned new text:** Update the overview and `R-22S1P` to state that non-listening waits (`Opening`, including on
     live switch, and paused retry) are bounded by a 10-minute `ticker::Deadline` that cancels the recording, discards
     earlier segments, posts a `Notice::VoiceInputFailed` window notice, releases `RecordingActivity`, and rejects any
     late permission grant or stream callback; and add `"R-Y35VV"` to `implements_rules` in the manifest.
5. **`spec-lore/HISTORY.md`** — _follows directly from settled behavior_:
   - Record the 2026-12-21 maintainer confirmation (`R-SMCM7`) of the 10-minute fixed non-listening wait timeout and the
     accepted silently-wedged-`Listening`-stream gap for `R-AM9XZ`, `R-2P4J5`, and `R-PPJJJ`.

### Planning checklist of concerns

- `R-3BX7G` (helm–supervisor wire protocol): no — desktop GUI timer only; rides the existing window-to-embedded-helm UI
  channel (`R-59V36`, `R-43VDK`).
- `R-6D400` (terminal/agent host wire): no.
- `R-RDJKN` (release site / feedback fetches): no.
- `R-ZM4W8` (restart persistence / schema / defaults): no — fixed 10-minute constant, no persisted setting or schema
  change.
- `R-QMPWJ` (older session / resumed conversation compatibility): no.
- `R-C5698` (installer / updater / Mac bundle / release site): no.
- Wire/storage/snapshot cross-version formats: no.
- Restart survival / update handoff: no (recording state is already transient in memory; `R-PFA82`, `R-RVNEP`).
- Installer/updater/Mac bundle/release site: no.
- CLI surface / agent terminal: no.
- Outbound connections / credentials / trust / destructive actions: no (idle auto-suspend's Tensorlake call is already
  governed by `R-QC2AG` and `R-AM9XZ`; no new outbound connection, credential flow, trust decision, or destructive
  consent rule).
- Per-harness or per-provider branches outside `AGENTS.md`, "Code rules": no (provider-neutral via `RecordingActivity`).

## Release note

No release note needed.
