# Preserve queued chat messages for reboot recovery as soon as catch-up starts

Execute triage outcome `trailing-reboot-during-catch-up-loses.md` per
`review_feedback_queue/.agents/execute-outcomes.md`: save the complete waiting prompt queue for reboot recovery as soon
as a validated direct-agent `Snapshot` arrives during catch-up, rather than waiting for `Prompts { last: true }`, while
keeping `forget_returned` on `Prompts { last: true }` and live updates.

## Checkout

This goal runs in the checkout the executing session starts in, which must be a checkout of `scode/farhelm`. The
checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts as
well as a `.git` directory); never fall back to an enclosing checkout if the nearest one fails.

Your first action is to verify that at least one remote of that nearest checkout points to `scode/farhelm`, comparing
host, owner, and repository name (SSH and HTTPS URLs match, with or without `.git`). If not, stop before the resume
protocol, write nothing (including the working log), and report that this goal must start from a checkout of
`scode/farhelm`.

Every project path in this file is relative to the executing checkout's root.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/reboot-during-chat-catch-up` (`plans/.agents/outside-files.md`, "Files outside the
repository"): `log.md` in the directory that command prints is the working log, and `notes/` beside it holds artifacts
for later claimers. Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path.

If `log.md` already exists or open `plan/reboot-during-chat-catch-up/*` PRs exist on GitHub, read the entire log, the
open PRs, and any `## Decisions` section on this plan file, cross-check against GitHub and VCS state (GitHub is
authoritative for what was pushed), and resume from where the earlier run left off per `plans/.agents/executing.md`,
"Executing one plan", step 7. If neither `log.md` nor open plan PRs exist, this is a fresh start. Push records before
every GitHub-mutating step per `plans/.agents/outside-files.md`, "When records are pushed", and
`plans/.agents/executing.md`, "Executing one plan", step 9.

## Execution mode

This plan runs in explicit **no-workhorse mode** (settled by the maintainer on 2026-12-29):

- Do not delegate any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit `no-workhorse` choice is the maintainer's instruction to stop it
  immediately before continuing.
- Sub-agents at your own model and effort are allowed and worth considering when independent work can finish sooner
  without costing quality, at your judgment. Concurrent writers that might conflict may use separate Git worktrees or jj
  workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with
  explicit model and effort where supported, and use `scode-harness-shellout` when a required model is not available
  natively.
- Exempt reviews and required sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded in
  the Review gate section; scope reassessment runs at your own model and effort; and every sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of a Blocked question or report, the
  whole-stack spec-compliance review at step 11, and — if any user-visible in-app wording changes — the holistic
  user-facing text review) is exempt from any delegation ban and never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` watchdog immediately after the resume protocol and before any delegation, and keep it
running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-reboot-during-chat-catch-up-watchdog.json` in the parent directory
  of the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the outermost
  `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take its parent
  directory) — never inside the `plan/reboot-during-chat-catch-up` record directory (`plans/.agents/outside-files.md`,
  "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restart the sampler with it added). Use the 60-second interval and default alert levels (filesystem under 5 GiB free
  or under a quarter of its size for filesystems smaller than 20 GiB, or under 10% free while also under 20 GiB; memory,
  including any cgroup limit, under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first,
  then run `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample` as two separate
  `skillette-codex-wake-on-exit` runs (`skillette` skill), then run `check`. On exit 10, acknowledge and arm a fresh
  observer; after `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`,
  and arm a new sampler; then run `check` and act. (`codex exec` uses the fallback below.)
- **Verification:** Once per session before starting the real monitors, prove the mechanism on throwaway status files in
  your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing a sampler via its
  status-file `pid` reports an exit, and `--stall-after 2` with an observer armed first produces `STALE` within two
  sample intervals. Stop the throwaway runs afterwards.
- **Acting on it:** On `ALERT`, `WORSE`, or a failing `check`: stop launching new delegates, remove gated worktrees and
  build caches this run owns, wait for or kill the delegate most likely responsible, and resume launches only once
  `check` passes. If nothing the run owns can free enough, log the shortage as a blocker (and unclaim per
  `plans/.agents/executing.md` if disk cannot be cleared). On `STALE`, `ERROR`, monitor exit, or a failed heartbeat or
  source check: pause launches until monitoring is restored and `check` passes (kill any hung sampler before starting a
  replacement; if it dies again before writing a sample or a source stays unreadable, log a blocker and keep launches
  paused). `RECOVERED` or `FRESH` needs only `check`. Run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither delivery mechanism or verification fails, log that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches pause
  until available. Record monitor handles, status and watched paths, and delivery mechanism in `log.md` and handoff
  notes. If the status file's heartbeat is still fresh when a session starts, stop the earlier session's monitors (via
  recorded handles or the status file's `pid`) before starting yours, and run `check` before the first launch on resume.
  Stop owned monitors when the plan closes (`plans/.agents/executing.md`, step 12).

## Goal, requirement sources, and acceptance criteria

### Source 1: Maintainer request and settled decisions

From `TRIAGE_OUTCOMES.md`, section `trailing-reboot-during-catch-up-loses.md`:

- **Outcome:** `fix code`
- **Decision:** Maintainer chose "Save the waiting queue for reboot recovery as soon as it arrives" (`fix code`) on
  2026-12-28 (chosen because the fix is tiny and simple).
- **Completion criteria (verbatim):** Call `waiting.replace_messages(&snapshot.queued_prompts)` (including when empty)
  as soon as `Snapshot` is applied in `direct_agent/view.rs`, while keeping `forget_returned` on
  `Prompts { last: true }` and live updates. Add a regression test covering a disconnect/reboot after `Snapshot` and
  before `Prompts { last: true }`.

Planning-page decisions settled on 2026-12-29:

- Execution mode is explicit `no-workhorse`.
- Per-PR review gate is a single fresh-context agent with the general charter on `opus` at `high` effort.
- Release note is `No release note needed.` (recorded in `## Release note` below).

### Source 2: Binding repository constraints

- Triage outcome execution and single-PR bookkeeping rules: `review_feedback_queue/.agents/execute-outcomes.md`.
- Plan execution, no mid-run rebase, push fencing, and step 11 whole-stack reviews: `plans/.agents/executing.md` and
  `plans/AGENTS.md`.
- Direct-agent catch-up and reboot-recovery rules: `CONTRACT/direct-agents.md` (`R-ATSYP`, `R-0HQSX`),
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`, `R-A70GF`, `R-48NJ4`, `R-CZFGC`),
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-F8PMQ`), `CONTRACT/attachments.md` (`R-WP6AH`),
  `CONTRACT/app-updates.md` (`R-R5MY8`), `CONTRACT/destructive-consent.md` (`R-MSEN9`), `CONTRACT/helm-connection.md`
  (`R-KD04V`), `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-PFA82`),
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-6A50T`), and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-ZE9PQ`, `R-ACCKR`).
- Regular code PRs never edit `plans/` (`plans/AGENTS.md`, "Editing rules") and never edit user-facing docs under
  `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Test rules and validation: `AGENTS.md`, "Tests and validation", `.agents/test-authoring.md`, `.agents/validation.md`,
  and `.agents/test-evidence.md`.

### Acceptance criteria

1. When `DirectAgentView::output` in `crates/gui/farhelm-gui/src/direct_agent/view.rs` applies a validated
   `DirectAgentOutput::Snapshot(snapshot)` (after the existing `self.attachment.is_none()`,
   `snapshot != self.awaiting_snapshot`, and `self.catch_up.is_some()` guards), it immediately calls
   `self.waiting.borrow_mut().replace_messages(&snapshot.queued_prompts)` — including when `snapshot.queued_prompts` is
   empty, so an empty snapshot clears previously observed waiting messages.
2. `Snapshot` application does **not** run `forget_returned` against the previous attachment's stale
   `self.transcript.undelivered()` list; outbox settlement, action notes, recall reconciliation, and `observe_initial`
   stay gated on `Prompts { last: true }` (`R-A70GF`, `R-48NJ4`).
3. On `Prompts { last: true }` in `DirectAgentView::prompt_record` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`,
   around line 4379), call `self.forget_returned(&mut self.waiting.borrow_mut())` directly (matching the live `Prompts`
   path ~35 lines above instead of calling `remember_queue` and cloning the queue a second time) after
   `self.transcript.remember(parts.undelivered)` installs the new attachment's undelivered list. Update the stale
   comment above that call to explain why `forget_returned` runs here now that `Snapshot` already saved the waiting
   queue.
4. Regression tests in `crates/gui/farhelm-gui/src/terminal/set/tests.rs` (reusing
   `crate::direct_agent::tests::{snapshot, queue}` rather than copy-pasting `DirectAgentSnapshot` struct literals)
   cover:
   - A reconnect whose `Snapshot` carries new queued prompts and then drops / host reboots (`Interrupted`) before
     `Prompts { last: true }` arrives — verifying `drafts::last_queue` holds the new snapshot's messages and the
     interruption card renders `Copy` buttons for them instead of stale earlier messages;
   - A reconnect whose `Snapshot` carries an empty `queued_prompts` after an earlier non-empty queue and then drops /
     host reboots before `Prompts { last: true }` — verifying stale earlier messages are cleared and not offered on the
     interruption card;
   - `Prompts { last: true }` arriving after `Snapshot` still filters returned prompt IDs via `forget_returned` and does
     not prematurely filter against a prior attachment's `self.transcript.undelivered()` list.
5. Single-PR bookkeeping per `review_feedback_queue/.agents/execute-outcomes.md`: delete
   `review_feedback_queue/trailing-reboot-during-catch-up-loses.md`, remove its entry from
   `review_feedback_queue/INDEX.md`, move the `trailing-reboot-during-catch-up-loses.md` entry with its final
   `Execution:` field (change ID, bookmark, and PR URL) from `TRIAGE_OUTCOMES.md` to the end of
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a `kind: fixed` changelog fragment under `releasing/changelog.d/`.

## Implementation outline (planner-proposed choices)

### Existing mechanisms reused

- `crates/gui/farhelm-gui/src/drafts.rs` (unchanged): `LastQueue::replace_messages` already handles non-empty and empty
  replacements and updates `hidden.queued` when no earlier prompt ID survives; `DirectAgentView::deliver` still calls
  `drafts::settled_input` at batch end.
- `crates/gui/farhelm-gui/src/session_pane/card.rs` (unchanged): `waiting_messages()` reads `drafts::last_queue`
  directly.
- `crates/gui/farhelm-gui/src/terminal/set/tests.rs`: reuse `crate::direct_agent::tests::{snapshot, queue}` alongside
  the existing reboot-queue test helpers (`open_direct`, `attach_direct_holding`, `agent_says`, `push_direct_a`,
  `drawn`, `CARD`).

### Planned edits

- **`crates/gui/farhelm-gui/src/direct_agent/view.rs`:**
  - Combine `Snapshot` and `QueueUpdated` at the queue-persistence branch in `DirectAgentView::output` (around lines
    4103–4105) into a single `match &output` so both queue-saving contracts sit side by side:
    - `DirectAgentOutput::Snapshot(snapshot)` calls
      `self.waiting.borrow_mut().replace_messages(&snapshot.queued_prompts)` (with a brief local comment citing
      `R-6A50T` and `R-F20D9` explaining why `forget_returned` waits for `Prompts { last: true }`).
    - `DirectAgentOutput::QueueUpdated { prompts, .. }` keeps calling `self.remember_queue(prompts)`.
  - In `DirectAgentView::prompt_record` (around line 4379), replace `self.remember_queue(self.transcript.held())` with
    `self.forget_returned(&mut self.waiting.borrow_mut())` and update the stale comment above it. Keep the 4-line
    `remember_queue` helper for its remaining `QueueUpdated` caller.
- **`crates/gui/farhelm-gui/src/terminal/set/tests.rs`:** Add the three regression scenarios in Acceptance criterion 4
  using `crate::direct_agent::tests::{snapshot, queue}`.
- **No spec text edits required:** Outcome is `fix code`; `R-ATSYP` and `R-F20D9` already specify the behavior.
  Appending the new test name(s) to `enforced_by` on `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`)
  and/or `R-ATSYP` (`CONTRACT/direct-agents.md`) is optional routine maintenance (if done, run
  `python3 -B scripts/spec-for check`).

### PR slicing and validation

- **Single PR:** `plan/reboot-during-chat-catch-up/01-save-queue-on-snapshot`
  (`fix: save waiting chat queue for reboot recovery on snapshot`), per
  `review_feedback_queue/.agents/execute-outcomes.md`.
- **Validation** (following `AGENTS.md`, "Tests and validation", `.agents/validation.md`, `.agents/test-evidence.md`,
  and `.agents/test-authoring.md`):
  - `python3 scripts/record-test-run.py ... -- cargo nextest run -p farhelm-gui --lib -E 'test(reboot_queue) | test(direct_agent::tests::undelivered::)'`
  - `cargo clippy -p farhelm-gui --all-targets -- -D warnings`
  - `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
  - `python3 -B scripts/spec-for check` (required if `enforced_by` is edited)
  - `python3 releasing/check-changelog.py format`
  - `dprint check` on touched Markdown files; `cargo fmt --check`
  - No user-visible in-app wording changes are planned, so Step 11 user-facing text review does not apply unless
    execution changes user-visible wording.

## Scope reassessment

Before implementing a substantial departure from the outline above — or if the same component needs repeated corrective
reviews — run a fresh-context review at your own model and effort with this charter verbatim:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A new parser, registry, recovery protocol,
or compatibility layer, or a new mechanism overlapping an existing one, signals such a departure. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. Apply the Unattended fallback boundary for anything outside agreed scope. Keep any same-model sub-agents
to bounded units within the outline; unapproved new mechanisms are outside their task and are reported back honestly
rather than invented to satisfy completion.

## PR discipline

- Build one draft PR using the `jjstack` skill on the base set up in `plans/.agents/executing.md`, "Executing one plan",
  step 6 (`main@origin`, or this plan's own open PR when resuming — never another plan's PRs). Stay on that step-6 base
  without rebasing onto `main@origin` mid-run or before delivery.
- Use bookmark `plan/reboot-during-chat-catch-up/01-save-queue-on-snapshot`. Keep PRs as drafts; never mark ready,
  enable auto-merge, or merge.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your
  claim id via `queue status`, push `plan/reboot-during-chat-catch-up` and `executor` records first, push the bookmark,
  then log pushed commits).
- If the PR needs correction, restructure it in place rather than stacking a fixup PR on top (including across resumed
  runs).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", and
  `review_feedback_queue/.agents/execute-outcomes.md` (record change ID and bookmark in the archived outcome before
  creating the PR, then add the PR URL to the same change and update the PR).
- Never edit `plans/`, and never edit user-facing docs under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Per-PR review gate

Before finishing the PR, run an independent review with **a single fresh-context agent with the general charter below on
`opus` at `high` effort** (explicit demand — do not substitute another model or effort). Launch natively when `opus` at
`high` effort is available as a native sub-agent, or via `scode-harness-shellout` otherwise.

Supply the reviewer with:

- The full charter below,
- The executing checkout's root (resolved at run time),
- The commit range or bookmark to review,
- The full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests and validation"), and
- A private findings file path in your scratch directory.

**Review charter:** Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. Check test changes against the
supplied `.agents/test-authoring.md` rules. Report findings to the named file, most severe first, with the file, the
quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address every finding before marking the PR finished. Do not run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); the whole-stack spec-compliance review runs once at step
11.

## Decision logging

Record consequential design and implementation decisions in `log.md` as they happen with a scannable `DECISION` label
and the alternatives considered.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery if the agreed behavior and repository constraints
still hold. Fold small, obvious, unambiguous cleanups into the PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not
the report").

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question tool, no approval prompt, and no optional offers. Every fork is
either decided within scope and logged as `DECISION`, or blocked per `plans/.agents/executing.md`, "Executing one plan",
step 10 (push consistent work, write a self-contained Blocked question per `plans/.agents/maintainer-writing.md`,
cold-read it with a sub-agent, push records, run `queue block`, and close without notifying). A material scope
expansion, weakened guarantee, omitted required behavior, or unapproved rule change needing the maintainer is a block.
Things the maintainer should know and genuine follow-ups go into the delivery report.

## Done criterion

The goal is achieved when the draft PR exists on `plan/reboot-during-chat-catch-up/01-save-queue-on-snapshot`, passes
its validation checks and `opus` `high` review gate, and satisfies the latest `## Decisions` entry (if any). Running
step 11 whole-stack reviews, writing and cold-reading the delivery report, delivering, and closing are the executor's
closing steps per `plans/.agents/executing.md`, "Executing one plan", steps 11–12.

## Spec compliance

### Must honor

- `R-ATSYP` (`CONTRACT/direct-agents.md`): Keep the last waiting prompt queue observed in memory for the current UI
  session (`R-KD04V`) and offer copyable text on an interrupted session after a host reboot without resending.
- `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Replace the stored recovery queue on every complete
  queue observation (including empty queues and new runs), exclude returned prompts by ID, and never resend
  automatically.
- `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Keep outbox settlement, interrupted-action notes,
  recall reconciliation, and initial-prompt observation gated on the complete prompt record and undelivered list
  (`Prompts { last: true }`), separate from saving the observed waiting queue.
- `R-48NJ4` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Enforce catch-up shape strictly — reject
  out-of-order or duplicate snapshots before mutating `self.waiting`, and never mark the surface live before
  `Prompts { last: true }`.
- `R-F8PMQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep the recovery queue in UI-session-scoped
  `drafts::PromptDrafts` so quit/exit loss checks (`R-WP6AH`) and hidden-session label cleanup (`drafts::settled_input`)
  stay accurate and drop on reset (`R-KD04V`, `R-PFA82`).
- `R-WP6AH` (`CONTRACT/attachments.md`), `R-R5MY8` (`CONTRACT/app-updates.md`), `R-MSEN9`
  (`CONTRACT/destructive-consent.md`): Ensure quit, window close, Restart to update, and Replace loss checks reflect the
  latest observed waiting queue and clear stale hidden-queue warnings when replaced by different IDs or an empty queue.
- `R-6A50T` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-ZE9PQ` & `R-ACCKR`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Rely on `Snapshot.queued_prompts` being the complete
  waiting queue without altering wire or supervisor behavior.
- `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-ZW3YM` & `R-2ASCV` (`CONTRACT/session-view.md`),
  `R-75PZX` (`crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`), `R-0HQSX` (`CONTRACT/direct-agents.md`), `R-8D35C`
  & `R-2DFP2` (`CONTRACT/durability-and-upgrades.md`): Keep parking rules, ended-surface draft handling, and interrupted
  card framing intact.

### Must change

None (`Outcome: fix code`; existing `R-ATSYP` and `R-F20D9` already state the required behavior).

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:** `R-3BX7G` (supervisor wire): No (`Snapshot.queued_prompts` already carries the full
  queue per `R-6A50T`). `R-6D400` (terminal/agent host wire): No. `R-RDJKN` (release site/web): No. `R-ZM4W8` (persisted
  state): No (`drafts::LastQueue` is strictly in-memory for the current UI session). `R-QMPWJ` (running sessions): No.
  `R-C5698` (installer/updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Older/newer component compatibility (wire, protocol, persisted row/file, default, snapshot fixture): No.
  2. Restart survival / running sessions after update: No (in-memory UI-session recovery only).
  3. Installer/updater/Mac bundle/release site: No.
  4. CLI surface agents are taught / terminal view: No.
  5. Outbound connection / credential flow / trust decision / destructive action: No.
  6. Per-harness or per-provider branch outside `AGENTS.md` maps: No (applies uniformly to all directly integrated
     agents).
- **Short UI operations:** N/A (passive stream catch-up handling; no user-initiated UI operation added or changed).
- **Pre-existing unrelated warning note:** `scripts/spec-for check --warnings` emits one pre-existing unrelated warning
  on `crates/gui/farhelm-gui/src/terminal/set/tests.rs` citing `R-0762X` (`launcher-flow`, from an unrelated test); this
  plan does not touch `R-0762X` and `terminal` does not implement `launcher-flow`.

### Execution-time review

Before delivery, run the whole-stack spec-compliance review once per `plans/.agents/executing.md`, "Executing one plan",
step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up fixes. Any rule change
not listed under Must change above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block at step 10. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
