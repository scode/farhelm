# Keep a voice recording on its bar if its draft moved to prompt history

## Goal

Execute triage outcome `trailing-recording-delivered-history-loses-local.md` per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": when a voice dictation upload finishes
in a directly integrated agent chat and its owning draft is in prompt history (not the active draft shown in the prompt
box or set aside during an active history walk), keep the local recording on the session's saved-recording bar (reusing
the already-uploaded host file on a later **Send** to the same session) instead of attaching it only to prompt history
and deleting the local copy. Update `CONTRACT/voice-dictation.md` (`R-3J7J9`, `R-27FD6`),
`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-04EA0`, `R-1S9PD`), their `spec-lore/` history entries, and
regression tests.

### Acceptance criteria

1. In `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`DirectAgentView::uploaded`), when `uploaded.recording()` is
   `Some(id)` and `uploaded.history.is_some()` (the owning draft is still in prompt history when the upload finishes,
   even if currently viewed during an `Up` history walk without having been brought back to the active draft):
   - Attach nothing to `prompt_history[index]` (no WAV chip, no preamble) and do not call
     `recordings::delivered(id, cx)`.
   - Call `recordings::not_sent(id, Undelivered::DraftMoved, cx)` so the recording stays on the session's
     saved-recording bar with its already-uploaded host path (`Description::uploaded`, already persisted by
     `recordings::upload_ended`).
   - A later **Send** from the saved-recording bar in the same session reuses the already-uploaded host file without
     uploading a second copy (unless the user added audio via **Continue** since). Sending to a different session (for
     example, a replacement session after Replace) uploads the intact local samples to the new session.
2. Active-draft and ordinary-upload paths keep their existing behavior:
   - Uploading into the active prompt box (`uploaded.history.is_none() && self.history.is_none()`) delivers and calls
     `recordings::delivered` as before.
   - Uploading into the active draft temporarily set aside during a history walk
     (`uploaded.history.is_none() && self.history.is_some()`) still attaches to `walk.draft` and persists via
     `self.keep_current_ranges(cx)` (`drafts::keep_prompt`), so `Down` restores it and Quit/Replace protect it
     (`voice_preserves_the_draft_set_aside_during_a_walk` keeps passing).
   - Recalling a displaced draft with `Up` and returning it to the active draft before the upload finishes (edit, submit
     with `Enter`, clear with `Ctrl+C`, or command exit in `DirectAgentView::replace_draft`) still calls
     `queue.resume_uploads(index)`, setting `history` back to `None` so the upload delivers into the active draft (or
     its successor on submit) without auto-sending (`voice_generation` stays bumped).
   - Ordinary non-voice file uploads (`uploaded.recording().is_none()`) keep their existing prompt-history attachment
     behavior (`R-1S9PD`, `an_upload_finishing_on_the_recalled_draft_goes_out_with_it`,
     `a_late_file_only_entry_does_not_move_the_walk`).
3. Remove the four coupled dead pieces left in `DirectAgentView::uploaded`'s
   `if uploaded.history.is_some() || self.history.is_some()` branch once `uploaded.recording().is_some()` returns early
   on `uploaded.history.is_some()`:
   - `let marked = shown && ...;`
   - `let mut instruction = None;` and `if shown { instruction = Some((preamble, record.clone())); }`
   - the `if !marked` guard around `append_instruction(&mut draft.draft, preamble, &mut record)`
   - the `if let Some((preamble, mut record)) = instruction { ... }` block inside `if shown`

   Also update the docstring on `DirectAgentView::uploaded` to note that displaced-to-history recordings stay on their
   bar (citing `R-27FD6` and `R-3J7J9`) and remove the obsolete dictation-during-composition comment next to the removed
   `shown`-history recording branch.
4. In `crates/gui/farhelm-gui/src/voice/files.rs`, add `Undelivered::DraftMoved` (`#[serde(rename_all = "snake_case")]`
   -> `"draft_moved"`) with a clear bar reason (for example, `"Not sent because you moved on to another draft."`), keep
   `const VERSION: u32 = 1`, and update `version_one_descriptions_stay_readable` in
   `crates/gui/farhelm-gui/src/voice/tests.rs` so existing `version: 1` descriptions remain readable (`R-37E83`).
5. Update specs and history in the same PR (exact planned wording in `## Spec compliance`, `### Must change`):
   - `CONTRACT/voice-dictation.md`: `R-3J7J9` and `R-27FD6`
   - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: `R-04EA0` and `R-1S9PD`
   - Wire updated and new regression test names into `enforced_by` on `R-3J7J9`, `R-27FD6`, `R-04EA0`, and `R-1S9PD`.
   - Append dated 2026-12-28 decision entries to `spec-lore/HISTORY.md` (citing `R-3J7J9`, `R-27FD6`) and
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (citing `R-04EA0`, `R-1S9PD`) pointing to
     `trailing-recording-delivered-history-loses-local.md`.
6. Update and add lightweight regression tests in `crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs` without
   adding new sidebar-Replace or window-notice harness glue:
   - Update `a_late_recording_follows_the_displaced_draft` to assert the recording stays on the saved-recording bar
     (`Stopped::NotSent(Undelivered::DraftMoved)`, `host_path` preserved, nothing added to prompt history) and that a
     later **Send** from the bar delivers it into the active prompt box reusing the uploaded host file without
     re-uploading.
   - Update or replace `a_late_recording_preserves_a_command_fill` to assert that viewing a displaced entry with `Up` /
     command fill without returning it to the active draft still keeps the recording on the bar, while recalling and
     editing — and also recalling and submitting with `Enter` — before the upload finishes calls `resume_uploads` and
     delivers into the active draft (or its successor) without auto-sending.
   - Add a lightweight Quit and Replace protection test in `direct_agent/tests/undelivered.rs`: open a temp folder with
     `recordings::open`, displace a voice upload into history, clear the active draft with `Ctrl+C` (asserting
     `drafts::unfinished` is empty, the precondition for silent Quit and skipped Replace), finish the upload, and assert
     both (a) **Quit survival**: the recording stays saved (`DraftMoved`, `host_path == Some(...)`) and survives a
     simulated restart (`recordings::install` + `recordings::open` on the same folder) with intact local samples, and
     (b) **Replace safety (cross-session re-upload)**: sending that kept recording to a different session (`"s2"`) does
     not reuse `"s1"`'s uploaded host path and uploads the intact local WAV bytes to `"s2"`.
7. Complete triage bookkeeping in the same single PR per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute
   triage outcomes": delete `review_feedback_queue/trailing-recording-delivered-history-loses-local.md`, remove its
   entry from `review_feedback_queue/INDEX.md`, move its entry (with updated `Execution:` recording change ID, bookmark,
   and PR URL) from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a `kind: fixed` changelog
   fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").

## Decisions already made

### Maintainer's request and settled decisions (from `TRIAGE_OUTCOMES.md` and planning)

- **Triage outcome (`trailing-recording-delivered-history-loses-local.md`):** `fix spec+code`.
- **Decision (verbatim):** Maintainer chose "Keep the local recording in the saved-recording bar until it reaches an
  active prompt box" (`fix spec+code`) on 2026-12-28 (because the fix is simple). Update `CONTRACT/voice-dictation.md`
  R-3J7J9 / R-27FD6 and `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` R-04EA0 / R-1S9PD.
- **Completion criteria (verbatim):** When a voice upload finishes and its owning draft is in prompt history (not the
  active draft shown in the prompt box), keep the recording in the saved-recording bar (reusing the already-uploaded
  host file on a later Send) instead of attaching it only to hidden history and calling `recordings::delivered`. Update
  R-3J7J9, R-27FD6, R-04EA0, R-1S9PD, and `a_late_recording_follows_the_displaced_draft` (plus a test for Replace/Quit
  protection).
- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort.
- **Release note:** `No release note needed.` (settled on the planning questions page; the PR still leaves a
  `kind: fixed` changelog fragment for the folded full list).

### Binding repository constraints

- `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": one PR per outcome; never split
  `fix spec+code` across PRs; record change ID, bookmark, and PR URL in `TRIAGE_OUTCOMES_ARCHIVE.md` in the same PR.
- `plans/.agents/executing.md`, "Executing one plan": stay on the step-6 base without rebasing mid-run or before
  delivery; no per-PR spec-compliance review at step 8; run one whole-stack spec-compliance review and one holistic
  user-facing text review (`gemini-4-neon`, `high`, `.agents/user-facing-text-review.md`, because
  `Undelivered::DraftMoved` adds user-visible bar text) at step 11.
- `plans/AGENTS.md`, "Editing rules" and `website/AGENTS.md`, "Regular changes do not edit docs pages": never edit
  `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.
- `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`,
  and `docs/test-sleep-check.md`: run tests via `python3 scripts/record-test-run.py` (using boats or the SSH test worker
  per `plans/.agents/outside-files.md`, "The maintainer's settings"), apply `.agents/test-authoring.md` and supply it
  verbatim to the PR reviewer, and run `python -B scripts/check-test-sleeps.py`.

### Planner-proposed implementation choices

- **Reuse `Attachments::displace` and `Attachments::resume_uploads` unchanged** instead of eagerly detaching voice
  recordings during displacement. Checking `uploaded.history.is_some()` in `DirectAgentView::uploaded` avoids splitting
  `displace` and `HistoryExit::apply` by upload kind, preserves `resume_uploads` when the user brings a displaced draft
  back to the active prompt box before upload completion, and keeps 32-slot accounting exact.
- **Guard `uploaded.history.is_some()` unconditionally for recordings (including when `shown == true`)** rather than
  carving out a recalled-but-unedited entry viewed during a history walk. Viewing without editing stays in prompt
  history (excluded from Quit/Replace), so keeping `uploaded.history.is_some()` unconditional closes the loss loophole
  and deletes the ~25-line `marked`/`instruction`/`shown` recording path in `DirectAgentView::uploaded`.
- **Add `Undelivered::DraftMoved` under `VERSION = 1`** in `crates/gui/farhelm-gui/src/voice/files.rs` rather than
  reusing an inaccurate existing variant (`Switched`, `Waiting`, etc.) or bumping `VERSION`. Existing `version: 1`
  descriptions stay readable (`R-37E83`), and older builds encountering `"draft_moved"` log and leave the file untouched
  on disk (`R-14F9Q`).
- **Keep Quit/Replace regression testing inside `direct_agent/tests/undelivered.rs`** rather than building multi-module
  sidebar-Replace or window-notice harness glue; `session_list/lifecycle_tests.rs` and `session_pane/tests.rs` already
  cover skipped Replace ignoring history and deleted-session voice notices.

## Implementation outline and requirement sources

### Existing paths and mechanisms reused

- `crates/gui/farhelm-gui/src/voice/recordings.rs`: `upload_ended()` already persists
  `recording.description.uploaded = Some(HostCopy { session, path })` before calling `queue.recording_ended`. Calling
  `recordings::not_sent(id, Undelivered::DraftMoved, cx)` retains `description.uploaded` so the next **Send** in the
  same session hits `Recording::landed()` and reuses the host path without a second upload, while sending to a
  replacement session (different session key) re-uploads local PCM samples automatically.
- `crates/gui/farhelm-gui/src/direct_agent/view.rs`: `DirectAgentView::uploaded` already handles
  `closed()/composer.is_none()`, `self.inert`, and `self.hidden` before the history branch. Adding
  `if uploaded.history.is_some() { recordings::not_sent(id, Undelivered::DraftMoved, cx); return; }` inside
  `if let Some(id) = uploaded.recording()` routes every displaced voice upload to the bar, preserves set-aside active
  draft delivery (`uploaded.history.is_none() && self.history.is_some()`), and lets the four dead
  `marked`/`instruction`/`if !marked`/`if let Some(...) = instruction` pieces be removed.
  `DirectAgentView::replace_draft` continues calling `queue.resume_uploads(index)` on walk exits.
- `crates/gui/farhelm-gui/src/voice/files.rs`: add `DraftMoved` to `enum Undelivered`
  (`#[serde(rename_all = "snake_case")]`) and its static `Stopped::reason` text; `Stopped::may_be_uploaded` and
  `Stopped::microphone` already match `Self::NotSent(_) => false`. `voice/overlay.rs` and `voice/notice.rs` render
  `Stopped::sentence()` generically.

### PR slicing and validation

- **Single PR:** `plan/voice-upload-in-prompt-history/01-keep-displaced-recording`
  (`fix: keep displaced voice recordings on the saved-recording bar` or equivalent Conventional Commit title per
  `AGENTS.md`, "Conventional Commits"). Contains the code change, spec updates, `HISTORY.md` entries, tests, changelog
  fragment, and triage bookkeeping.
- **Validation:** choose and report checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
  `.agents/validation.md`, running slow builds/tests on boats or the SSH test worker when configured
  (`plans/.agents/outside-files.md`, "The maintainer's settings"):
  - `python3 scripts/record-test-run.py nextest -p farhelm-gui --lib -E 'test(direct_agent::tests::undelivered::) | test(voice::tests::) | test(voice_preserves_the_draft_set_aside_during_a_walk)'`
  - `cargo clippy -p farhelm-gui --all-targets -- -D warnings`
  - `cargo fmt --check`
  - `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
  - `python3 -B scripts/spec-for check`
  - `python3 releasing/check-changelog.py format`
  - `dprint check` on touched Markdown files
  - Step 11 whole-stack spec-compliance review and holistic user-facing text review (`gemini-4-neon`, `high`,
    `.agents/user-facing-text-review.md`).

## Scope reassessment

Before implementing any substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this exact charter:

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

Supply the original triage request, settled decisions, outline, current diff, and proposed departure (what changed, why
it is necessary, and what simpler alternative was ruled out). A new parser, state cache, recovery protocol,
compatibility layer, new mechanism duplicating an existing one, or unplanned generalization signals such a departure
(examples, not a blacklist). A close reuse-versus-duplication call that planning did not foresee is a routine fork when
every option stays within agreed scope: decide it after reassessment and log it as `DECISION`. Repeated corrective
reviews of the same component also require reassessing its necessity before another repair round. Reuse an existing
review checkpoint rather than scheduling periodic swarms or reviewing every helper. Give any same-model sub-agent
bounded units within the outline; unapproved new mechanisms are outside its task, and if discovered mid-unit it leaves
that part unimplemented and reports the dependency honestly.

## The checkout

This goal runs inside a checkout of `scode/farhelm` (never named by path). The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory; never fall
back to an enclosing checkout). Before starting the resume protocol, confirm that at least one remote of that nearest
checkout points to `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs with or without
`.git` match). If it does not, stop immediately, write nothing (not even a log), and report that the session must start
from a checkout of `scode/farhelm`. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/voice-upload-in-prompt-history` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory (never create a log file beside the
checkout). If `log.md` already exists or open `plan/voice-upload-in-prompt-history/*` PRs exist, read the whole log, the
open PRs, and any `## Decisions`, write the "where this stands" entry, and run the required sub-agent resume check per
`plans/.agents/executing.md`, "Executing one plan", step 7 before resuming where the previous holder left off. If
`log.md` does not exist and no open PRs exist, treat this as a fresh start and open the claim with an entry naming your
slot and claim id.

## Execution mode

This goal runs in explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a
lower effort than your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
point. If `scode-galaxy-brain` is already active when the run starts, this explicit `no-workhorse` choice is the
maintainer's express instruction to stop it.

Sub-agents at your own model and effort are allowed and worth considering when they will finish the work sooner without
costing quality, at your judgment (using separate worktrees or jj workspaces if concurrent writers could otherwise
conflict, merging results back while you own the `jjstack` stack and every PR). The scope reassessment review runs at
your own model and effort, and the per-PR review gate keeps its demanded model and effort (`opus` at `high` effort).
Whenever a needed model is not available as a native sub-agent type, launch it through `scode-harness-shellout`.

The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
any delegation restriction and are never routed through galaxy-brain: the resume check (step 7), cold reads of Blocked
questions and delivery reports (steps 10 and 11), the whole-stack spec-compliance review (step 11,
`.agents/spec-compliance-review.md`, on your own model), and the holistic user-facing text review (step 11,
`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity).

## PR discipline

- Build a linear stack using the `jjstack` skill, starting from the step-6 base (`main@origin`, or this plan's own open
  PRs on resume — never another plan's PRs; do not rebase onto `main@origin` mid-run or before delivery per
  `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmark `plan/voice-upload-in-prompt-history/01-keep-displaced-recording` (`plan/<slug>/<nn>-<short-name>`).
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure a PR in place rather than stacking a corrective commit on top (including across resumed runs).
- Never edit `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits", `AGENTS.md`, "Changelog fragments", and
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
- Never edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"). Leave a brief factual pointer note in `website/docs-notes.d/` only if a
  subtle gotcha would otherwise be missed from the diff and `CONTRACT/`.

## Review gate

Before finishing any PR in the stack, delegate a review of its changes to a single fresh-context agent on **`opus`** at
**`high`** reasoning effort (no skill), launched natively if available or through `scode-harness-shellout` (never copy a
launch command into the plan or invent custom shell-out flags; follow `scode-harness-shellout`). Supply the full charter
below, the root of the executing checkout (filled in at run time), the commit range or bookmark to review,
`.agents/test-authoring.md` verbatim (since tests change), and a private findings file path inside your scratch
directory:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address all valid findings in the PR before moving on. Do **not** run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); the single whole-stack spec-compliance review runs at
step 11.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-voice-upload-in-prompt-history-watchdog.json` in the parent directory
  of the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the `plan/<slug>` record
  directory, per `plans/.agents/outside-files.md`). Pass `--path` for: the executing checkout root (added at run time),
  the user's home directory, the system temporary directory, the directory holding the status file, the executing
  session's own scratch directory (added at run time), and any worktree or build directory created later on another
  filesystem (restart the sampler with it added). Use the 60-second interval and default alert levels (filesystem under
  5 GiB free — or under a quarter of its size for one smaller than 20 GiB — or under 10% free while under 20 GiB; memory
  including any cgroup limit under 10% available while under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`; killing the sampler via its
  status-file `pid` reports an exit; `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals), then stop the throwaway runs.
- **Harness wiring:**
  - **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool and
    `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
    observer first, keeping both in step whenever either is restarted or re-armed, then run
    `watchdog check --status <file>`.
  - **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` as two
    separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
    acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, inspect its
    `stdout.log`, and re-arm both.
  - **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run the sampler as a plain
    background process, and run `watchdog check --status <file>` before every new workload launch and at natural
    boundaries (never poll on a timer or lengthen the interval). Missing `deno` is a dead monitor: pause launches until
    it is installed.
- **Acting and lifecycle:** An `ALERT`/`WORSE` or failing `check` pauses new launches until owned worktrees/caches or
  offending delegates are cleaned up and `check` passes (or logs a blocker if nothing owned can free enough). A
  `STALE`/`ERROR` or monitor exit pauses launches until monitoring is restored and `check` passes (stopping any hung
  sampler before restarting). Record monitor handles, paths, and mechanism in `log.md`; on resume, stop any still-fresh
  earlier sampler before starting yours and run `check` before the first launch. Stop owned monitors when the run ends.

## Decision logging

Log major design decisions in the plan's working log (`log.md` in `plan/voice-upload-in-prompt-history`) as they happen,
tagged with `DECISION`, naming the alternatives considered and why the chosen path won.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not a direct question, not a harness
question tool prompt, not an optional offer, and not a menu of next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope, log consequential choices as `DECISION`, and drop
unnecessary planner-invented machinery whenever agreed behavior and repository constraints still hold.

Every fork that only the maintainer can decide — a material scope expansion, weakened guarantee, omitted required
behavior without an agreed fallback, or an unlisted spec rule change requiring the maintainer under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" — is a block per `plans/.agents/executing.md`,
"Executing one plan", step 10 (push consistent work, write and cold-read the Blocked question, push records, run
`queue block`, and close). Things the maintainer should know and possible follow-ups go into the delivery report, not
conversation.

## Done criterion

The goal is achieved when the single draft PR (`plan/voice-upload-in-prompt-history/01-keep-displaced-recording`) exists
on GitHub, satisfies every acceptance criterion and any latest `## Decisions` entry, passes all required validation
checks, and has passed its `opus` (`high`) review gate. Running step 11's whole-stack spec-compliance review, running
step 11's holistic user-facing text review, and delivering the report are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", steps 11–12), not part of the goal itself.

## Spec compliance

### Planning routing commands

- **Planned paths (2 shards; 181.5 KB must-read specs, size warning emitted; 0 legacy bytes):**
  `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs crates/gui/farhelm-gui/src/voice/files.rs crates/gui/farhelm-gui/src/voice/tests.rs CONTRACT/voice-dictation.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
- **Affected product parts (1 shard each):**
  - `python3 -B scripts/spec-for --part voice-dictation`
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part attachments`

### Must honor

Joined across planning review Shards 1 and 2:

- `R-MC1DX` (`CONTRACT/voice-dictation.md`): Keep the local recording until delivery and reuse its uploaded host file on
  a later **Send** to the same session unless audio was added since (re-uploading to a different session such as after
  Replace).
- `R-2P4J5` (`CONTRACT/voice-dictation.md`): Never discard speech except on explicit Cancel, plain Escape while
  recording, Discard, or held-modifier cancel.
- `R-D30DP` (`CONTRACT/voice-dictation.md`): Preserve terminal dictation delivery and host-copy reuse semantics.
- `R-37E83` (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`): Keep all existing `version: 1` recording descriptions
  readable on start, preserve `HostCopy` when keeping a not-sent recording, and ensure older builds encountering unknown
  newer variants log and leave the files untouched on disk.
- `R-06NS4` (`crates/gui/farhelm-gui/src/voice/INTERNALS.md`): Quit stops capture without waiting for uploads and keeps
  saved undelivered recordings on disk.
- `R-F8PMQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep set-aside active drafts (including voice
  uploads finishing during an ongoing history walk) persisted for the UI session and protected across Quit/Replace,
  while keeping already-delivered recordings attached to recalled history entries.
- `R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Keep voice auto-send disabled after a history
  displacement (`voice_generation` stays bumped) even if the displaced draft is recalled and returned to the active
  draft before upload completion.
- `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Keep returned prompts' existing chips and
  already-delivered recordings intact in history and under `Up`.
- `R-PRYFD`, `R-PGWZB`, `R-FSQB0` (`CONTRACT/attachments.md`): Preserve 32-attachment slot accounting and ordinary file
  uploads' prompt-history delivery.
- `R-WP6AH`, `R-A24HN` (`CONTRACT/attachments.md`) & `R-MSEN9`, `R-CR7XB` (`CONTRACT/destructive-consent.md`): Keep
  prompt history excluded from Quit/Replace warnings while ensuring undelivered voice recordings survive Quit and
  skipped Replace on disk via `R-3J7J9`.
- `R-14F9Q`, `R-W79B6` (`CONTRACT/durability-and-upgrades.md`): Introduce no data loss on upgrade or downgrade when
  adding `Undelivered::DraftMoved`.
- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-7NVTN` (`INTERNALS.md`): Reconcile product-part
  (`CONTRACT/voice-dictation.md`) and module (`direct_agent/INTERNALS.md`) specs together, record the 2026-12-28
  maintainer decision in `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, and
  add or widen no startup sweep or inter-process locking.
- `R-0GZCQ`, `R-BN9KY` (`CONTRACT/global.md`): Surface the explicit `Undelivered::DraftMoved` reason on the
  saved-recording bar using static `HostSentence` wording with no untrusted host text.
- `R-Q6JN1`, `R-MQ6EB`, `R-X1SRH` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`,
  `crates/farhelm-proto/src/gui_api/CONTRACT.md`): Keep `PromptRecording` wire fields and valid instruction byte ranges
  intact, reuse `HostCopy` only for the same session key, and leave shared file-transfer JSON shapes unchanged.

### Must change

All four edits are explicit steps in PR 1 (`plan/voice-upload-in-prompt-history/01-keep-displaced-recording`), follow
directly from the maintainer's 2026-12-28 triage decision in `TRIAGE_OUTCOMES.md`
(`trailing-recording-delivered-history-loses-local.md`), and require no separate maintainer approval:

1. **`R-3J7J9`** (`CONTRACT/voice-dictation.md` + `spec-lore/HISTORY.md`) — _follows directly from settled triage
   decision_
   - **Current summary (opening sentence):**
     `A recording kept after it stopped stays, across switching, quitting and crashes, until it is delivered (the host has the file, and it is in the agent's terminal or the session's chat draft) or the user discards it.`
   - **Planned summary (opening sentence):**
     `A recording kept after it stopped stays, across switching, quitting and crashes, until it is delivered (the host has the file, and it is in the agent's terminal or the session's active chat draft, not prompt history) or the user discards it.`
   - **Current detail (second paragraph, opening sentence):**
     `Delivered means that the host has the file and the prompt is in the agent's terminal (R-D30DP) or in the chat view's draft (R-27FD6; during composition, only the file). Then delete the copy on this computer.`
   - **Planned detail (second paragraph, opening sentence):**
     `Delivered means that the host has the file and the prompt is in the agent's terminal (R-D30DP) or in the chat view's active draft — either shown in the prompt box or set aside during an active history walk, never an entry in prompt history (R-27FD6; during composition, only the file). Then delete the copy on this computer.`

2. **`R-27FD6`** (`CONTRACT/voice-dictation.md` + `spec-lore/HISTORY.md`) — _follows directly from settled triage
   decision_
   - **Current summary (opening sentences):**
     `For a directly integrated agent, check the attachment limit before recording. Preserve drafts and IME composition. Adding audio leaves the caret and selections in place, including on a recalled draft. Attach the WAV as a removable chip, or keep the recording if the agent has ended, the chat isn't shown or is inert, or no slot is left (R-3J7J9).`
   - **Planned summary (opening sentences):**
     `For a directly integrated agent, check the attachment limit before recording. Preserve drafts and IME composition. Adding audio leaves the caret and selections in place, including when the draft is set aside during a history walk. Attach the WAV as a removable chip, or keep the recording if the agent has ended, the chat isn't shown or is inert, its owning draft is in prompt history when the upload finishes, or no slot is left (R-3J7J9).`
   - **Current detail (opening sentences, keeping the 32-attachment sentence):**
     `Check for room under the 32-attachment limit (R-PRYFD) before opening the microphone. After upload, add the WAV as a removable chip and append the preamble without replacing draft text. Keep each caret and selection where it was just before the append, including selection direction, whether the receiving draft is shown, recalled or set aside. If the agent ended during the upload or no slot is left, add nothing to the draft and keep the recording with the reason. A new Send attaches the uploaded file, or uploads the whole recording again if the user has added audio since (R-D30DP).`
   - **Planned detail (opening sentences, keeping the 32-attachment sentence):**
     `Check for room under the 32-attachment limit (R-PRYFD) before opening the microphone. After upload, add the WAV as a removable chip and append the preamble without replacing draft text. Keep each caret and selection where it was just before the append, including selection direction, whether the receiving active draft is shown or set aside during a history walk. If the agent ended during the upload, the owning draft is in prompt history when the upload finishes (even while being viewed in a history walk without returning to the active draft), or no slot is left, add nothing to the draft or history and keep the recording with the reason on its bar (R-3J7J9). A new Send attaches the uploaded file, or uploads the whole recording again if the user has added audio since (R-D30DP).`

3. **`R-04EA0`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` +
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`) — _follows directly from settled triage decision_
   - **Summary:** unchanged.
   - **Current detail (final paragraph):**
     `The shown entry and the set-aside draft each keep their own chips, recordings and ranges (R-F8PMQ). During a walk, reserve a new recording's slot on the set-aside draft. Insert the instruction with the recording on the draft that owns that slot (R-1S9PD).`
   - **Planned detail (final paragraph):**
     `The shown entry and the set-aside draft each keep their own chips, recordings and ranges (R-F8PMQ). During a walk, reserve a new recording's slot on the set-aside draft. Insert the instruction with the recording only while that slot belongs to the active draft (shown or set aside); if the owning draft is in prompt history when the upload finishes, insert nothing into history and keep the recording on its bar (R-27FD6, R-3J7J9, R-1S9PD).`

4. **`R-1S9PD`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` +
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`) — _follows directly from settled triage decision_
   - **Current summary (final sentence):**
     `A history walk keeps each upload and its slot with its receiving draft, even if that draft moves into history.`
   - **Planned summary (final sentence):**
     `A history walk keeps each upload and its slot with its receiving draft, even if that draft moves into history, except that a voice upload whose owning draft is still in history when it finishes makes no chip there and stays on the saved-recording bar instead (R-27FD6).`
   - **Current detail:**
     `Completing an ordinary upload while browsing history appends its chip once to the draft that reserved it. If the draft moves to history first, keep its place even for an upload alone until it finishes. Submitting that draft itself leaves its pending uploads for its successor. During a walk check dictation's slot on the set-aside draft (R-04EA0, R-27FD6).`
   - **Planned detail:**
     `Completing an ordinary upload while browsing history appends its chip once to the draft that reserved it. If the draft moves to history first, keep its place even for an upload alone until it finishes. Submitting that draft itself leaves its pending uploads for its successor. During a walk check dictation's slot on the set-aside draft (R-04EA0, R-27FD6). If a voice upload's owning draft is in prompt history when the upload finishes (not brought back to the active draft before completion), it makes no chip in history and stays on the saved-recording bar for a new Send (R-27FD6, R-3J7J9).`

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): **Yes** — opened `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (`R-37E83`) and
    `CONTRACT/durability-and-upgrades.md` (`R-14F9Q`, `R-W79B6`). Adding `Undelivered::DraftMoved` (`"draft_moved"`)
    keeps `VERSION = 1` readable for all existing files, and older builds log and leave unknown-variant files untouched
    on disk.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component compatibility: **Yes** (new `"draft_moved"` JSON variant under `Stopped::NotSent` in
    `<id>.json`; backward-compatible with `version: 1` per `R-37E83`, `R-14F9Q`).
  - Restart survival or running sessions after update: **Yes** — opened `CONTRACT/voice-dictation.md` (`R-3J7J9`) and
    `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (`R-37E83`); displaced recordings now survive Quit/restart on disk.
  - Installer/updater layout, Mac bundle, or release site: No.
  - CLI surface agents are taught or terminal view: No.
  - Outbound connection, credential flow, trust decision, or destructive action: No new outbound connection, credential
    flow, trust decision, or destructive action; protects local speech behind Quit (`R-WP6AH`) and skipped Replace
    (`R-MSEN9`).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies / N/A. Voice uploads
  are already asynchronous by contract (`R-FSQB0`, `R-MC1DX`, `R-27FD6`); this plan adds no new UI action or overlap.

### Execution-time review rule

Run the execution-time spec-compliance review once for the whole stack at step 11 (`plans/.agents/executing.md`,
"Executing one plan", step 11), governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change
not listed under `### Must change` above that needs the maintainer under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
