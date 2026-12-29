# Keep returned `/clear` messages literal when a file upload finishes during IME composition

## Goal

Execute triage outcome `trailing-cancelling-composition-upload-turn-returned.md` per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": stop an asynchronous file upload (or any
other draft sync) that completes while an input method (IME) holds provisional marked text in a directly integrated
agent chat from degrading a returned message (such as a returned `/clear`) or a picked slash command into
`DraftKind::Typed`, while keeping voice-recording instruction offset tracking and `PromptDrafts` remount consistency
intact.

### Acceptance criteria

1. In `crates/gui/farhelm-gui/src/components/text_input.rs`:
   - Change `TextInputState::holds_marked_text(&self, cx: &App) -> bool` to delegate to Kit's read-only `is_composing()`
     (matching `BlockCaret::of`, `EditReveal::observe_composition`, `subscribe_composer_edits`, and `watch_spelling`),
     and update its call sites (`components/text_input.rs`, `direct_agent/view.rs`,
     `direct_agent/view/question_dock.rs`, `terminal/set/tests.rs`, `launcher/view_tests.rs`).
   - Widen existing `TextInputState::cancel_composition_for_test` from `pub(super)` to `pub(crate)` so
     `direct_agent/tests.rs` reuses it directly.
2. In `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
   - Keep `self.slash.draft` and `self.recordings` strictly at their committed state while
     `composer.state.holds_marked_text(cx)` is true — add no `committed_draft_text` shadow field and make no changes to
     `apply_draft_edit` or `crates/gui/farhelm-gui/src/direct_agent/slash.rs`.
   - Guard `DirectAgentView::sync_draft(&mut self, cx: &App)` to return early whenever
     `composer.state.holds_marked_text(cx)` is true. This single guard covers `DirectAgentView::uploaded`,
     `remove_chip`, `dismiss_slash`, and `offer` during a history walk so none of them run `draft.kind.edit`, clear
     `draft.reopen`, clear `rendered_ask.pick`, or mutate `self.recordings` on provisional marked text.
   - In `DirectAgentView::keep_current_ranges(&self, cx: &mut App)`, when `self.history.is_none()` and
     `composer.state.holds_marked_text(cx)` is true, apply the provisional composer text **only to the cloned
     `PromptDraft`** passed to `drafts::keep_prompt`:
     - run `follow_instructions(&mut draft.recordings, &draft.draft.text, &text)`, and
     - if `draft.draft.text != text.as_ref()`, also reconcile the cloned snapshot's meaning
       (`draft.draft.kind.edit(&before, &text, None)` and `draft.draft.reopen = false`) before setting
       `draft.draft.text = text.to_string()`.

     This preserves `an_upload_keeps_recording_ranges_current_during_composition` while ensuring `PromptDrafts` never
     persists an inconsistent `(text, kind, reopen)` triple (preventing a remount from running built-in `/clear` on
     `"/clear日"`, treating provisional `"/clear"` over `"hello"` as `Message`, or panicking in `DraftKind::run` via
     out-of-bounds slicing on a shortened Tab-completed agent command).
   - In `DirectAgentView::composer_moved` (`observe_composer`), when `!composer.state.holds_marked_text(cx)` and
     `self.history.is_none()`, reconcile via `self.keep_draft(cx)` whenever the editor text differs from
     `self.slash.draft.text` (commit by unmarking without `composer_changed`) or `PromptDrafts` diverged from
     `self.shown_draft()` (composition cancelled back to the committed text without `composer_changed` after a
     mid-composition upload wrote provisional text to `PromptDrafts`). That reconciles both `self.slash.draft` and
     `PromptDrafts` immediately before any session switch or remount.
3. End-to-end behavior:
   - Returned `/clear` + async file upload finishing during IME composition + cancelling composition + pressing `Enter`
     sends `/clear` as a literal prompt (`Run::Prompt("/clear")`), never built-in `Run::NewConversation`, and keeps
     undelivered prompts in `Up` history intact.
   - Returned `/clear` + async file upload finishing during IME composition + committing an extending suffix
     (`/clear日`, whether via committed edit or via unmarking `compose_for_test(None)`) transitions `DraftKind::Message`
     to `DraftKind::Typed` as `R-51AQN` requires.
   - Voice-recording instruction ranges stay accurate during and after composition
     (`an_upload_keeps_recording_ranges_current_during_composition` and `a_recording_follows_text_accepted_by_unmarking`
     keep passing).
4. Regression tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (reusing `compose_for_test` and
   `cancel_composition_for_test`) cover:
   - Returned `/clear` + file upload finishing mid-composition + `cancel_composition_for_test` + `Enter` sends
     `Run::Prompt("/clear")` and preserves undelivered prompts in `Up` history.
   - Returned `/clear` + file upload finishing mid-composition + committing `/clear日` (both via committed edit and via
     `compose_for_test(None)` unmarking) transitions `DraftKind::Message` to `DraftKind::Typed`.
   - Returned `/clear` + file upload finishing mid-composition + cancelling composition + remounting / reading
     `PromptDrafts` yields clean `"/clear"` with `DraftKind::Message` (no stranded provisional text).
   - Tab-completed built-in `/clear` and Tab-completed agent `/clear` + file upload finishing mid-composition (extending
     or replacing/shortening with provisional text) + remounting mid-composition produces a consistent
     `(text, kind, reopen)` triple in `PromptDrafts` with no stale `Picked` action and no `DraftKind::run` slice panic.
   - Wire the new regression test names into `enforced_by` on `R-51AQN` and `R-F8PMQ` in
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (trivial wiring per `plans/AGENTS.md`, "Trivial fixes go in
     the work, not the report").
5. Complete triage bookkeeping in the same single PR per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute
   triage outcomes": delete `review_feedback_queue/trailing-cancelling-composition-upload-turn-returned.md`, remove its
   entry from `review_feedback_queue/INDEX.md`, move its entry (with updated `Execution:` recording change ID, bookmark,
   and PR URL) from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a `kind: fixed` changelog
   fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").

## Decisions already made

### Maintainer's request and settled decisions (from `TRIAGE_OUTCOMES.md` and planning)

- **Triage outcome (`trailing-cancelling-composition-upload-turn-returned.md`):** `fix code`.
- **Decision (verbatim):** Maintainer chose "Keep returned-message meaning tied only to committed edits during
  composition" (`fix code`) on 2026-12-28.
- **Completion criteria (verbatim):** Prevent an async upload finishing during active IME composition
  (`holds_marked_text`) from changing a returned message's (or picked command's) `DraftKind` while preserving
  voice-recording offset tracking during composition. Add a regression test covering a returned `/clear` with an upload
  finishing mid-composition followed by cancelling composition and pressing Enter.
- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort.
- **Release note:** `No release note needed.` (settled on the planning questions page; the PR still leaves a
  `kind: fixed` changelog fragment for the folded full list).

### Binding repository constraints

- `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": one PR per outcome; record change ID,
  bookmark, and PR URL in `TRIAGE_OUTCOMES_ARCHIVE.md` in the same PR.
- `plans/.agents/executing.md`, "Executing one plan": stay on the step-6 base without rebasing mid-run or before
  delivery; no per-PR spec-compliance review at step 8; run one whole-stack spec-compliance review at step 11. Step 11's
  user-facing text review is skipped because this change alters no user-visible in-app wording.
- `plans/AGENTS.md`, "Editing rules" and `website/AGENTS.md`, "Regular changes do not edit docs pages": never edit
  `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.
- `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`,
  and `docs/test-sleep-check.md`: run tests via `python3 scripts/record-test-run.py` (using boats or the SSH test worker
  per `plans/.agents/outside-files.md`, "The maintainer's settings"), apply `.agents/test-authoring.md` and supply it
  verbatim to the PR reviewer, and run `python -B scripts/check-test-sleeps.py`.

### Planner-proposed implementation choices

- **Drop the `committed_draft_text` shadow field** and keep `self.slash.draft` and `self.recordings` strictly committed
  while composing. `self.slash.draft` already plays the committed-state role (live-text readers read
  `composer.state.text(cx)` directly), so projecting provisional text onto the cloned `PromptDraft` inside
  `keep_current_ranges` eliminates ~10 programmatic-replacement reset sites, prevents provisional text from permanently
  dropping `self.recordings[i].instruction` on cancel, and leaves `apply_draft_edit` and `slash.rs` untouched.
- **Reconcile `kind` and `reopen` on the cloned `PromptDraft` in `keep_current_ranges`** and reconcile `PromptDrafts` in
  `composer_moved` once composition ends. This directly fixes the `R-F8PMQ` remount bugs (inconsistent `(text, kind)`
  causing wrong `/clear` dispatch or a `DraftKind::run` slice panic, and stranded cancelled provisional text across
  session switch/remount).
- **Make `TextInputState::holds_marked_text(&self, cx: &App)` window-free via Kit's `is_composing()`** so one guard in
  `sync_draft` protects `uploaded`, `remove_chip`, `dismiss_slash`, and `offer` without plumbing `&mut Window`, and
  widen `cancel_composition_for_test` to `pub(crate)` to reuse the existing Linux cancellation test helper.

## Implementation outline and requirement sources

### Existing paths and mechanisms reused

- `crates/gui/farhelm-gui/src/components/text_input.rs`:
  - `is_composing()` (already read in `BlockCaret::of`, `EditReveal::observe_composition`, `subscribe_composer_edits`,
    and `watch_spelling`; Kit clears `ime_marked_range` to `None` when empty, matching
    `marked_text_range(...).is_some_and(|r| !r.is_empty())`).
  - `cancel_composition_for_test` (already models Linux composition cancellation via empty replacement over the marked
    range; widen from `pub(super)` to `pub(crate)`).
- `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
  - `DirectAgentView::sync_draft` (shared entry point called by `uploaded`, `remove_chip`, `dismiss_slash`, `offer`,
    `keep_draft`, `slash_target`, and `interrupt`): return early when `holds_marked_text(cx)` is true.
  - `DirectAgentView::keep_current_ranges`: already clones `self.shown_draft()` before calling `drafts::keep_prompt`;
    when `self.history.is_none()` and `holds_marked_text(cx)` is true, run `follow_instructions`, reconcile `draft.kind`
    and `draft.reopen`, and set `draft.text` on that cloned snapshot only.
  - `DirectAgentView::composer_moved`: reconcile via `self.keep_draft(cx)` once composition ends (`!holds_marked_text`)
    whenever the editor text differs from `self.slash.draft.text` or `PromptDrafts` diverged from `self.shown_draft()`.
  - `DirectAgentView::voice_prompt` already appends a new `PromptRecording` with `instruction: None` and returns early
    when composing without mutating `self.slash.draft`, so it composes cleanly.
- `crates/gui/farhelm-gui/src/direct_agent/slash.rs`: `DraftKind::edit` stays untouched as the single source of truth
  for committed draft meaning transitions.

### PR slicing and validation

- **Single PR:** `plan/ime-cancel-upload-returned-clear/01-ime-upload-draft-kind`
  (`fix: preserve returned prompt meaning across uploads during IME composition` or equivalent Conventional Commit title
  per `AGENTS.md`, "Conventional Commits"). Contains the code changes, regression tests, changelog fragment, and triage
  bookkeeping.
- **Validation:** choose and report checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
  `.agents/validation.md`, running slow builds/tests on boats or the SSH test worker when configured
  (`plans/.agents/outside-files.md`, "The maintainer's settings"):
  - `python3 scripts/record-test-run.py nextest -p farhelm-gui --lib -E 'test(an_upload_keeps_recording_ranges_current_during_composition) | test(a_recording_follows_text_accepted_by_unmarking) | test(direct_agent::tests::draft_kind) | test(components::tests::) | test(terminal::set::tests::) | test(launcher::view_tests::)'`
    (plus all new IME-cancel/commit/remount regression tests)
  - `cargo clippy -p farhelm-gui --all-targets -- -D warnings`
  - `cargo fmt --check`
  - `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
  - `python3 -B scripts/spec-for check`
  - `python3 releasing/check-changelog.py format`
  - `dprint check` on touched Markdown files
  - Step 11 whole-stack spec-compliance review (user-facing text review skipped since no user-visible wording changes).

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
it is necessary, and what simpler alternative was ruled out). A new parser, shadow-state machine, recovery protocol,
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
`cargo xtask records path plan/ime-cancel-upload-returned-clear` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory (never create a log file beside the
checkout). If `log.md` already exists or open `plan/ime-cancel-upload-returned-clear/*` PRs exist, read the whole log,
the open PRs, and any `## Decisions`, write the "where this stands" entry, and run the required sub-agent resume check
per `plans/.agents/executing.md`, "Executing one plan", step 7 before resuming where the previous holder left off. If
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
`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity — skipped here
unless user-visible wording changes).

## PR discipline

- Build a linear stack using the `jjstack` skill, starting from the step-6 base (`main@origin`, or this plan's own open
  PRs on resume — never another plan's PRs; do not rebase onto `main@origin` mid-run or before delivery per
  `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmark `plan/ime-cancel-upload-returned-clear/01-ime-upload-draft-kind` (`plan/<slug>/<nn>-<short-name>`).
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
  run time. Put the status file at `farhelm-plan-ime-cancel-upload-returned-clear-watchdog.json` in the parent directory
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

Log major design decisions in the plan's working log (`log.md` in `plan/ime-cancel-upload-returned-clear`) as they
happen, tagged with `DECISION`, naming the alternatives considered and why the chosen path won.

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

The goal is achieved when the single draft PR (`plan/ime-cancel-upload-returned-clear/01-ime-upload-draft-kind`) exists
on GitHub, satisfies every acceptance criterion and any latest `## Decisions` entry, passes all required validation
checks, and has passed its `opus` (`high`) review gate. Running step 11's whole-stack spec-compliance review and
delivering the report are the executor's closing steps (`plans/.agents/executing.md`, "Executing one plan", steps
11–12), not part of the goal itself.

## Spec compliance

### Planning routing commands

- **Planned paths (1 shard; 174.1 KB must-read specs, 0 legacy bytes; plus mechanical signature-update test call sites
  in `terminal/set/tests.rs` and `launcher/view_tests.rs` routed automatically by `--diff` at step 11):**
  `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/components/text_input.rs`
- **Affected product parts (1 shard each):**
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part attachments`
  - `python3 -B scripts/spec-for --part voice-dictation`

### Must honor

- `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep `DraftKind::Message` and `DraftKind::Picked`
  tied solely to committed edits; never let provisional IME marked text degrade draft meaning or run menu actions, while
  still transitioning to `Typed` when a committed edit (including commit-by-unmarking) alters the protected leading word
  or command name.
- `R-F8PMQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep `PromptDrafts` consistent with the draft's
  text, meaning (`DraftKind`), chips, and recordings across remounts and restarts — never persisting an inconsistent
  `(text, kind)` pair or leaving cancelled provisional text stranded in `PromptDrafts`.
- `R-04EA0` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep voice-recording instruction byte ranges
  tracking text changes during and after composition (`an_upload_keeps_recording_ranges_current_during_composition` and
  `a_recording_follows_text_accepted_by_unmarking`).
- `R-1S9PD` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Preserve 32-slot attachment accounting, chip
  insertion, and history-walk upload targeting.
- `R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): `Enter` follows the settled draft meaning
  (`Message`, `Picked`, or `Typed`) and sends unrecognized or altered text as typed.
- `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Preserve returned-prompt placement, history recall,
  and put-back note retirement semantics.
- `R-QHC43` (`CONTRACT/direct-agents.md`): A returned prompt stays a message until its first word is edited; built-in
  `/clear` clears old undelivered prompts from `Up` only on an intentional clear.
- `R-ATSYP` (`CONTRACT/direct-agents.md`): Undelivered prompts stay recallable under `Up` until an intentional `/clear`
  opens a new conversation.
- `R-FSQB0` (`CONTRACT/attachments.md`): Uploads never block typing and add their chip on completion.
- `R-27FD6` (`CONTRACT/voice-dictation.md`): Voice uploads finishing during IME composition leave marked text intact,
  attach only the WAV with explanation, and never mutate `DraftKind` from provisional text.
- `R-RBT5F`, `R-9K1CK` (`CONTRACT/keyboard-focus.md`): Background upload completion never changes what the user is
  typing or its committed meaning; a held or composing `Enter` answers nothing new.
- `R-3K9DF` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`) & `R-67S0N`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Returned messages keep escaped leading slash words and raw
  editing behavior.
- `R-G645K` (`crates/gui/INTERNALS.md`), `R-WKWRY` (`crates/INTERNALS.md`), & `R-48XTJ` (`INTERNALS.md`): No
  `unwrap`/`expect` or panicking slices on GUI callback paths,
  `cargo clippy -p farhelm-gui --all-targets -- -D warnings` stays green, and behavior stays harness-agnostic.

### Must change

None. (`TRIAGE_OUTCOMES.md` records `Outcome: fix code`. Adding the new regression test names to `enforced_by` on
`R-51AQN` and `R-F8PMQ` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` is trivial wiring, not a rule change.)

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No (`PromptDrafts` / `DraftKind` live in UI-session memory only, `R-F8PMQ`).
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component compatibility: No.
  - Restart survival or running sessions after update: No.
  - Installer/updater layout, Mac bundle, or release site: No.
  - CLI surface agents are taught or terminal view: No.
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes** (destructive-action guard
    preservation) — opened `CONTRACT/direct-agents.md` (`R-QHC43`, `R-ATSYP`), `CONTRACT/destructive-consent.md`
    (`R-MSEN9`, `R-CR7XB`), `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-P8XKC`, `R-A70GF`), and
    `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`, `R-F8PMQ`). Prevents accidental dispatch of
    built-in `/clear` that would clear undelivered prompts from `Up` history.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies. File uploads in the
  direct-agent composer are already asynchronous background transfers (`R-FSQB0`, `R-1S9PD`, `R-04EA0`, `R-27FD6`)
  explicitly specified to overlap typing and IME composition; this fix introduces no new overlap.

### Execution-time review rule

Run the execution-time spec-compliance review once for the whole stack at step 11 (`plans/.agents/executing.md`,
"Executing one plan", step 11), governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change
not listed under `### Must change` above that needs the maintainer under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
