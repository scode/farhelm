# Plan: Record ten accepted triage edge cases and rationales in the specification

Execute the ten `fix spec` triage outcomes from the 2026-12-28 `highest` batch in `TRIAGE_OUTCOMES.md` as one linear
stack of ten spec-only draft PRs (one PR per outcome, in `TRIAGE_OUTCOMES.md` ledger order), following
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` directory or `.jj` directory). That
is the innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that a remote of that nearest checkout points at `scode/farhelm` (comparing host,
owner, and repository name; SSH and HTTPS URLs match, with or without `.git`). If it does not, stop before the resume
protocol, write nothing (including the log), and tell the caller to run from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by running
`cargo xtask records path plan/highest-triage-spec-clarifications` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). The working log is `log.md` in the directory that
command prints.

Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists, read it in full and cross-check
it against reality (VCS state, open `plan/highest-triage-spec-clarifications/*` PRs on GitHub, and any `## Decisions`
entries in this plan file, per `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over. If
`log.md` does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed when they will finish the work sooner without costing quality, at your
  judgment. Concurrent sub-agents that would otherwise conflict may run in separate worktrees or jj workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the exact model and effort demanded under `## Review gate` below (`opus` at `high`
  effort). Any scope reassessment runs at your own model and effort. When a demanded model is not available as a native
  sub-agent type, launch it through `scode-harness-shellout`.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the whole-stack spec-compliance review at step 11, and the step 11 user-facing text review when
  applicable) are exempt from any delegation restriction and are never routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before launching any sub-agent, start the `scode-build-goal` resource watchdog so
memory and disk stay monitored for the rest of the run.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-highest-triage-spec-clarifications-watchdog.json` in the parent
  directory of the executing checkout (derived per `scode-build-goal`, "Placing the files", never inside the
  `plan/highest-triage-spec-clarifications` record directory).
- **Watched paths and thresholds:** Pass `--path` for the root of the executing checkout, the user's home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restarting the sampler when adding one; a removed path is
  measured at its nearest existing parent). Sample every 60 seconds using the script's default alert levels (a
  filesystem under 5 GiB free, or under a quarter of its size below 20 GiB, or under 10% free while under 20 GiB;
  memory, including any cgroup limit, under 10% available while under 4 GiB).
- **Verification:** In each session, before starting the real monitors, verify the delivery mechanism on throwaway
  status files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`, a
  sampler killed via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by an
  observer armed first delivers `STALE` within two intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum 30-minute timeout. Keep
  them in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On an observer exit (status 10),
  acknowledge it, re-arm the observer, and on `STALE` stop the hung sampler via `wake-on-exit stop`, act on any alert in
  its `stdout.log`, arm a fresh sampler, and run `watchdog check --status <file>`. Stop your own runs only through their
  handles.
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop new
  launches, reclaim run-owned worktrees or temp files, wait for or stop the offending sub-agent, and resume only once
  `check` passes. On `STALE`, `ERROR`, a monitor exit, or an unreadable source, pause launches until monitoring is
  restored and `check` passes (stopping any hung sampler first so two never share the status file). Log unrecoverable
  shortages or repeated monitor failures as blockers. Run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries.
- **Fallback and lifecycle:** If neither delivery mechanism is available or verification fails, record that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the interval). Without `deno`, launches stay paused until `deno` is available.
  Record handles, watched paths, and delivery mechanism in `log.md`; on resume, stop any still-fresh previous session's
  monitors before starting yours and run `check` before the first launch. Stop owned monitors when the run closes.

## Goal and acceptance criteria

### Goal

Record all ten accepted edge cases and rationales from the 2026-12-28 `highest` triage batch in the module and root
specification files, update the corresponding `spec-lore/` `HISTORY.md` entries (`R-SMCM7`), remove each item's feedback
file and `review_feedback_queue/INDEX.md` entry, and move each `TRIAGE_OUTCOMES.md` entry (with final `Execution`
metadata) to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`.

No production code, tests, scripts, manifests, or runtime behavior change in any of the ten PRs.

### Covered `TRIAGE_OUTCOMES.md` headings (in ledger order)

1. `moved-state-wrong-supervisor.md`
2. `trailing-later-rebuild-delete-snapshot-already.md`
3. `trailing-stop-end-older-live-shell.md`
4. `trailing-automatic-cleanup-end-live-adopted.md`
5. `trailing-child-permission-waits-hide-active.md`
6. `trailing-second-cold-supervisor-start-restored.md`
7. `trailing-recovered-chat-restart-stop-newly.md`
8. `refused-retry-no-launch-sign.md`
9. `nested-linux-supervisor-scope.md`
10. `hangup-helper-number-reuse.md`

### Acceptance criteria

1. All ten outcomes exist as ten separate `docs:` commits, bookmarks, and draft PRs in one linear stack in
   `TRIAGE_OUTCOMES.md` ledger order (no combined outcomes, no code changes, and no changelog fragments under
   `releasing/changelog.d/` because nothing user-visible changes).
2. Every edited rule matches the settled wording and invariants in `## Spec compliance`, keeps its `## Summary` line
   conservative and consistent with its detail section (`.agents/spec-compliance-review.md`, "Spec edits"), avoids
   introducing new history-word warnings in live rule text, and records its 2026-12-28 maintainer confirmation in
   `spec-lore/` `HISTORY.md` (`R-SMCM7`).
3. Each PR removes its own feedback file under `review_feedback_queue/`, removes its entry from
   `review_feedback_queue/INDEX.md`, and moves its entry (with final `Execution` change ID, bookmark, and PR URL) from
   `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` in that same commit (per
   `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes").
4. No files under `website/src/content/docs/`, `scripts/docs-shots/`, or `plans/` are edited.
5. Documentation-only validation passes across the stack (`python3 -B scripts/spec-for check`, `dprint check` on all
   changed Markdown files, and `python3 scripts/check-agents-md.py` if any headings or file paths changed). No Rust,
   JavaScript, desktop, installer, or provisioning runtime tests are run (`AGENTS.md`, "Tests and validation").

## Settled decisions

### From the planning questions page (2026-12-29)

- **Grouping:** All ten `fix spec` outcomes are grouped into this single plan (`highest-triage-spec-clarifications`),
  producing one linear 10-PR stack (one PR per outcome in ledger order).
- **Root `CONTRACT/global.md` `R-EF0DR` wording (PR 9 — confirmed with the maintainer):** Approved verbatim. Add to
  `R-EF0DR`'s `Exempt:` list:
  `and starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session (R-FF6BP, R-SRER9, R-XRXV5: unsupported; refuse with a clear error message where that is cheap and trivial, without adding significant complexity to deal with it)`
- **Symlink-repointed remote uninstall `R-Y1A56` wording (PR 1 — confirmed with the maintainer on follow-up planning
  page, 2026-12-29):** Still accept the symlink-repoint edge case in `crates/farhelm-helm/src/provisioning/CONTRACT.md`
  `R-Y1A56`, replacing the inaccurate `"modern sessions survive"` triage premise with accurate macOS vs Linux
  consequences (on macOS `launchctl bootout` leaves the other supervisor's terminal and agent hosts running; on Linux
  the unit's `KillMode=control-group` stop after `daemon-reload` ends that supervisor's terminal and agent hosts and
  hangs up their sessions), and note the premise correction in
  `spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md` and when archiving `moved-state-wrong-supervisor.md`.
- **Execution mode:** Explicit `no-workhorse` (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — single fresh-context reviewer on `opus` at `high` effort with the general charter.
- **Release note:** `No release note needed.`

### Verbatim triage decisions from `TRIAGE_OUTCOMES.md` (2026-12-28)

1. **`moved-state-wrong-supervisor.md`** (`fix spec`):
   - **Decision:** Maintainer chose "Accept this symlink-repoint edge case in the specification" (`fix spec`) on
     2026-12-28. Update `crates/farhelm-helm/src/provisioning/CONTRACT.md` R-Y1A56.
   - **Completion criteria:** Explicitly document in `crates/farhelm-helm/src/provisioning/CONTRACT.md` R-Y1A56 that
     repointing a running supervisor's symlinked state directory while starting a second supervisor on the new target is
     accepted as outside remote uninstall's service-matching guarantee, with its rationale (modern sessions survive, and
     remote live lock verification across platforms adds disproportionate complexity for an unsupported setup).
2. **`trailing-later-rebuild-delete-snapshot-already.md`** (`fix spec`):
   - **Decision:** Maintainer chose "Explicitly accept this gap in the specification with its billing rationale"
     (`fix spec`) on 2026-12-28, noting also that copying an unfinished snapshot out from under the hood via Tensorlake
     directly is an unsupported user path. Update `CONTRACT/environments-recipes.md` R-9ANMT (and align neighboring
     recipe cleanup rules).
   - **Completion criteria:** Explicitly mark the mid-build snapshot-copy gap in `CONTRACT/environments-recipes.md`
     R-9ANMT as accepted with its reasons (pulling an unfinished internal build snapshot directly from Tensorlake is
     unsupported, and sparing it would leave untracked Tensorlake billing charges), and cross-reference the exception
     from neighboring recipe cleanup rules (`R-0JKHE` / `R-G6YCY` if applicable).
3. **`trailing-stop-end-older-live-shell.md`** (`fix spec`):
   - **Decision:** One question settled 2 findings: "Live shell tab whose private connection file disappears: should
     Farhelm keep guarding against killing it, or treat a missing file as unsupported?" The maintainer chose "Treat
     missing private connection files as unsupported in the specification" on 2026-12-28. For this finding that means
     `fix spec` (clarify `R-JGQCF` / `R-7FHN1` under `CONTRACT/terminal-core.md` R-EQ4P1).
   - **Completion criteria:** Clarify `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-JGQCF and
     `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` R-7FHN1 that external removal of a live tab's
     private socket file is unsupported under `R-EQ4P1` (arbitrary corruption of Farhelm-owned state), and that the
     existing partial checks do not extend to Stop with another visible tab or already-adopted tabs.
4. **`trailing-automatic-cleanup-end-live-adopted.md`** (`fix spec`):
   - **Decision:** One question settled 2 findings: "Live shell tab whose private connection file disappears: should
     Farhelm keep guarding against killing it, or treat a missing file as unsupported?" The maintainer chose "Treat
     missing private connection files as unsupported in the specification" on 2026-12-28. For this finding that means
     `fix spec` (clarify `R-7FHN1` / `R-JGQCF` under `CONTRACT/terminal-core.md` R-EQ4P1).
   - **Completion criteria:** Clarify `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` R-7FHN1 and
     `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-JGQCF that external removal of a live tab's private
     socket file is unsupported under `R-EQ4P1` and that automatic cleanup of an already-adopted tab whose socket was
     externally removed is outside Farhelm's guarantees.
5. **`trailing-child-permission-waits-hide-active.md`** (`fix spec`):
   - **Decision:** Maintainer chose "Accept this in the specification" (`fix spec`) on 2026-12-28 (not worth the
     back-and-forth complexity on confirmed vs unconfirmed work checks). Update `CONTRACT/sessions-restart.md` R-ZHVGQ,
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-N0Z5E, and `crates/farhelm-proto/CONTRACT.md` R-SCEC9.
   - **Completion criteria:** Explicitly document in R-ZHVGQ / R-N0Z5E / R-SCEC9 that a main Codex turn running while
     only a subagent waits for permission approval (with no running subagents or background commands) reports Waiting
     without active work and is accepted as unprotected from unconfirmed Stop, Restart, or auto-suspend, with its
     rationale.
6. **`trailing-second-cold-supervisor-start-restored.md`** (`fix spec`):
   - **Decision:** Maintainer chose "Accept a second supervisor restart before first status in the specification"
     (`fix spec`) on 2026-12-28. Update `CONTRACT/session-status-row.md` R-A2A3P and
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-N0Z5E.
   - **Completion criteria:** Explicitly accept in R-A2A3P and R-N0Z5E that if the supervisor restarts a second time
     before a restored post-backup chat reports its first status, the session reverts to ordinary waiting-for-status
     until it reports or is confirmed gone, with its rationale (matching refused hosts on restart; restoring a
     supervisor database is unsupported manipulation of Farhelm-owned state and does not warrant a persistent SQLite
     schema migration).
7. **`trailing-recovered-chat-restart-stop-newly.md`** (`fix spec`):
   - **Decision:** Maintainer chose "Keep the single pre-verification check and document it in the specification"
     (`fix spec`) on 2026-12-28. Update `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` R-BB0YW and
     `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` R-BQ832.
   - **Completion criteria:** Explicitly document in R-BB0YW and R-BQ832 that when Restart recovers a chat with no live
     runtime (so no client can send input during conversation verification), Farhelm checks the surviving agent once
     before verifying the conversation and does not re-check afterwards, with its rationale.
8. **`refused-retry-no-launch-sign.md`** (`fix spec`):
   - **Decision:** Maintainer chose "Keep current behavior and add the reason to the specification" (`fix spec`) on
     2026-12-28. Update `crates/farhelm-supervisor/src/store/CONTRACT.md` R-DS43B.
   - **Completion criteria:** Add a concise, modest `Why:` to `crates/farhelm-supervisor/src/store/CONTRACT.md` R-DS43B
     explaining that reboots mark never-started creates as `interrupted` in the same way, and removing an untouched
     entry allows the retry reservation's refusal to be settled rather than left pending.
9. **`nested-linux-supervisor-scope.md`** (`fix spec`):
   - **Decision:** Maintainer chose "Explicitly accept this in the specification with its reason" (`fix spec`) on
     2026-12-28, with explicit instruction: "The spec needs to say that starting a Farhelm desktop application or any
     other component manually within a Farhelm session is simply unsupported. If we can cheaply and trivially refuse
     that with a nice error message, we do so, but we do not add significant complexity to deal with this case." Update
     `crates/farhelm-helm/src/provisioning/CONTRACT.md` R-FF6BP and
     `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-SRER9 (and root/desktop spec where appropriate).
   - **Completion criteria:** Add explicit `Accepted:` and `Why:` text to R-FF6BP and R-SRER9 (and any governing desktop
     rule) stating that starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm
     session is unsupported (if it can be trivially refused with a clear error message, that is fine, but no significant
     complexity is added to support it), and note that other sessions survive in their own scopes and reconnect on
     reopen.
10. **`hangup-helper-number-reuse.md`** (`fix spec`):
    - **Decision:** Maintainer chose "Add the missing explanation to the developer-tooling rule (R-JZ3D1)" (`fix spec`)
      on 2026-12-28. Update `INTERNALS.md` R-JZ3D1.
    - **Completion criteria:** Add a concise, accurate `Why:` to `INTERNALS.md` R-JZ3D1 explaining why same-run
      process-number cleanup is accepted in single-user development tooling (short exposure in tests makes wraparound
      vanishingly unlikely, and avoiding pervasive PID-identity checks across dev tools keeps tooling simple).

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer decisions:** The ten 2026-12-28 triage decisions in `TRIAGE_OUTCOMES.md` and the 2026-12-29 planning-page
  decisions (grouping into one plan, verbatim `R-EF0DR` exemption wording, no-workhorse mode, `opus` high review gate,
  no release note).
- **Binding repository constraints:** `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes"
  (one draft PR per outcome in ledger order; same-PR bookkeeping and archive graduation); `INTERNALS.md` `R-STXSN` (root
  product parts govern over module specs), `R-SMCM7` (record maintainer confirmations in `spec-lore/` `HISTORY.md`), and
  `R-4DGJ9` (reconcile detailed contracts when updating a maintainer decision); `.agents/spec-compliance-review.md`,
  "Spec edits" (conservative summary lines); `AGENTS.md`, "Tests and validation" (documentation-only checks, no runtime
  test suites); `website/AGENTS.md`, "Regular changes do not edit docs pages".
- **Planner choices (from planning scope and spec-compliance reviews):**
  - Keep PR 3 scoped strictly to `R-JGQCF` and PR 4 strictly to `R-7FHN1` (no preliminary edit to `R-7FHN1` in PR 3 and
    no unnecessary `R-7KBNE` edit in PR 4), avoiding two-PR churn while satisfying both triage outcomes cleanly.
  - Keep the canonical nested-session policy in `CONTRACT/global.md` `R-EF0DR` and have `R-FF6BP`, `R-SRER9`, and
    `R-XRXV5` carry concise `Accepted:` and `Why:` text citing `R-EF0DR` rather than re-paraphrasing the refusal clause
    in conflicting ways.
  - For PRs that touch root `CONTRACT/*.md` alongside module specs (PRs 5, 6, 7, 9), record the full 2026-12-28
    confirmation once in `spec-lore/HISTORY.md` citing every edited rule ID in that PR (with optional one-line pointers
    in module `HISTORY.md` files if helpful) to avoid copy-pasted paragraphs across files while satisfying `R-SMCM7`.
  - Include the five additional stale rules surfaced by the planning spec-compliance review (`R-AM9XZ`, `R-0QQ0X` in PR
    5; `R-6BT3F`, `R-BDDCN`, `R-PR742` in PR 6; `R-2AHS7` in PR 7) so no root product part or module contract
    contradicts the clarified rules.

### Existing files and mechanisms reused

- All edits land in existing root `CONTRACT/*.md`, `INTERNALS.md`, module `CONTRACT.md` / `INTERNALS.md`, and
  `spec-lore/**/HISTORY.md` files. No new rule IDs are minted, no rules are retired, and no module manifests change.
- `CONTRACT/global.md` `R-EF0DR` already hosts the canonical exempt list for unsupported configurations (reused in PR
  9).
- `CONTRACT/terminal-core.md` `R-EQ4P1` already states that external removal of a live host's socket is unsupported and
  outside Farhelm's guarantees (reused in PRs 3 and 4).

### PR stack (10 draft PRs, ledger order)

Use bookmark names `plan/highest-triage-spec-clarifications/<nn>-<short-name>`. Every PR updates only the spec files,
`spec-lore/` history, and triage bookkeeping listed for its outcome (removing its feedback file and
`review_feedback_queue/INDEX.md` entry, and moving its `TRIAGE_OUTCOMES.md` entry to the end of
`TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution` change ID, bookmark, and PR URL). Follow `AGENTS.md`,
"Conventional Commits", for commit messages and PR titles; add no changelog fragments (`docs:` commits with no
user-visible change).

1. `01-moved-state-wrong-supervisor` — `docs: accept symlink-repointed state directory in R-Y1A56`
   - Edit `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-Y1A56`, with the maintainer-confirmed accurate macOS vs
     Linux wording — replacing `"modern sessions survive"`).
   - Record the 2026-12-28 triage decision and 2026-12-29 follow-up confirmation (noting the Linux control-group
     correction) in `spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md`.
   - Triage bookkeeping for `moved-state-wrong-supervisor.md` (noting the 2026-12-29 Linux premise correction when
     archiving).
2. `02-mid-build-snapshot-base-gap` — `docs: mark mid-build recipe snapshot base gap accepted in R-9ANMT`
   - Edit `CONTRACT/environments-recipes.md`: `R-9ANMT` (summary and detail), `R-0JKHE` (summary and detail), and
     `R-G6YCY` (summary, detail paragraph 1, and detail paragraph 3 — removing the false claim that recipe deletion
     checks protected bases when deleting recorded retired or current snapshots).
   - Record confirmation in `spec-lore/HISTORY.md` citing `R-9ANMT`, `R-0JKHE`, and `R-G6YCY`.
   - Triage bookkeeping for `trailing-later-rebuild-delete-snapshot-already.md`.
3. `03-stop-missing-tab-socket-scope` — `docs: scope missing-socket tab check to zero-tab Stop in R-JGQCF`
   - Edit `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-JGQCF` only — do **not** edit `R-7FHN1` in this
     PR). Keep the `refuse_if_tabs_open` scope accurate: `refuse_if_tabs_open` covers both placeholders and
     already-adopted tabs whose socket disappeared; the limit is that Stop without `refuse_if_tabs_open` (a counted Stop
     when another tab is visible) and automatic cleanup of already-adopted tabs (`R-7FHN1`) do not carry that check.
   - Record confirmation in `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`.
   - Triage bookkeeping for `trailing-stop-end-older-live-shell.md`.
4. `04-auto-cleanup-adopted-tab-socket` — `docs: clarify external socket removal for adopted tab reap in R-7FHN1`
   - Edit `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` (`R-7FHN1` only — do **not** edit
     `R-7KBNE`).
   - Record confirmation in `spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`.
   - Triage bookkeeping for `trailing-automatic-cleanup-end-live-adopted.md`.
5. `05-codex-child-wait-active-root` — `docs: accept Codex child-only permission wait hiding active root turn`
   - Edit `CONTRACT/sessions-restart.md` (`R-ZHVGQ`, in plain product terms without internal wire field names, naming
     Stop, Restart, Suspend, and automatic suspension), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
     (`R-N0Z5E`, concise summary qualifier and detail naming Stop, Restart, Suspend, and automatic suspension and citing
     `R-ZHVGQ, R-SCEC9`), `crates/farhelm-proto/CONTRACT.md` (`R-SCEC9`, concise summary qualifier and detail citing
     `(R-ZHVGQ, R-N0Z5E, R-AM9XZ, R-0QQ0X)`), `CONTRACT/environments-sandbox-sessions.md` (`R-AM9XZ`, detail accepted
     gap), and `CONTRACT/tensorlake-hosts.md` (`R-0QQ0X`, summary qualifier and detail).
   - Record confirmation in `spec-lore/HISTORY.md` citing `R-ZHVGQ, R-N0Z5E, R-SCEC9, R-AM9XZ, R-0QQ0X`.
   - Triage bookkeeping for `trailing-child-permission-waits-hide-active.md`.
6. `06-second-cold-restart-restored` —
   `docs: accept second cold supervisor restart before first status on restored chat`
   - Edit `CONTRACT/session-status-row.md` (`R-A2A3P`, detail narrowed so it does not claim Skip-confirmations Delete
     and Replace never ask, and noting that an offline helm keeps its cached backup status, without introducing new
     `no longer` history-word warnings), `CONTRACT/durability-and-upgrades.md` (`R-6BT3F`, summary and detail),
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-N0Z5E`, summary and detail),
     `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-BDDCN`, detail), and
     `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-PR742`, detail).
   - Record confirmation in `spec-lore/HISTORY.md` citing `R-A2A3P, R-6BT3F, R-N0Z5E, R-BDDCN, R-PR742`.
   - Triage bookkeeping for `trailing-second-cold-supervisor-start-restored.md`.
7. `07-recovered-chat-single-check` — `docs: document single pre-verification check on no-runtime chat Restart`
   - Edit `CONTRACT/sessions-restart.md` (`R-2AHS7`, summary and detail),
     `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (`R-BB0YW`, summary and detail), and
     `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BQ832`, detail).
   - Record confirmation in `spec-lore/HISTORY.md` citing `R-2AHS7, R-BB0YW, R-BQ832`.
   - Triage bookkeeping for `trailing-recovered-chat-restart-stop-newly.md`.
8. `08-refused-retry-reboot-why` — `docs: add rationale to refused-retry reboot gap in R-DS43B`
   - Edit `crates/farhelm-supervisor/src/store/CONTRACT.md` (`R-DS43B`, detail `Why:`).
   - Record confirmation in `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`.
   - Triage bookkeeping for `refused-retry-no-launch-sign.md`.
9. `09-nested-farhelm-session-unsupported` — `docs: mark manually starting Farhelm inside a session unsupported`
   - Edit `CONTRACT/global.md` (`R-EF0DR`, adding the confirmed policy wording verbatim to `Exempt:`),
     `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-FF6BP`, concise `Accepted:` and `Why:` citing `R-EF0DR`),
     `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-SRER9`, concise `Accepted:` and `Why:` citing
     `R-FF6BP` and `R-EF0DR`), and `crates/farhelm-desktop/CONTRACT.md` (`R-XRXV5`, summary parenthetical plus concise
     `Accepted:` and `Why:` citing `R-FF6BP` and `R-EF0DR`).
   - Record confirmation in `spec-lore/HISTORY.md` citing `R-EF0DR, R-FF6BP, R-SRER9, R-XRXV5`.
   - Triage bookkeeping for `nested-linux-supervisor-scope.md`.
10. `10-dev-tooling-pid-reuse-why` — `docs: add rationale to single-user dev-tooling PID rule R-JZ3D1`
    - Edit `INTERNALS.md` (`R-JZ3D1`, detail `Why:` citing `R-AZJV7`).
    - Record confirmation in `spec-lore/HISTORY.md` citing `R-JZ3D1`.
    - Triage bookkeeping for `hangup-helper-number-reuse.md`.

### Validation

Follow `AGENTS.md`, "Tests and validation", and `.agents/validation.md` for documentation-only changes:

- `python3 -B scripts/spec-for check` (verifies rule IDs, citations, summary budgets, manifest integrity, and feedback
  queue references).
- `dprint check` on all changed Markdown files.
- `python3 scripts/check-agents-md.py` if any Markdown headings or file paths changed.
- Skip all Rust, JavaScript, desktop, installer, and provisioning runtime tests (pure Markdown/spec change that cannot
  affect compiled code, generated artifacts, or executable examples).
- Step 11 user-facing text review (`plans/.agents/executing.md`, "Executing one plan", step 11) is skipped because no
  user-visible in-app wording changes.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, changing production code, adding new
rule IDs, altering module manifests, or adding new files outside the spec and history updates planned here), run a
fresh-context review at your own model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that stays within agreed
scope is decided after reassessment and logged as `DECISION`. Repeated corrective reviews of the same change also
require reassessing necessity before another repair round. Give any same-model sub-agent bounded units within the
outline; if an unapproved mechanism is discovered mid-unit, leave it unimplemented and report the dependency back.

## PR discipline

- Follow `jjstack` and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, and 9).
- Base the stack on `main@origin` (or the plan's own open `plan/highest-triage-spec-clarifications/*` PRs when resuming,
  never another plan's PRs). Stay on the step-6 base; never rebase onto `main@origin` mid-run or before delivery.
- Bookmarks: `plan/highest-triage-spec-clarifications/<nn>-<short-name>`.
- Keep every PR a draft; never mark one ready and never merge.
- Restructure a PR that needs fixing rather than stacking a correction PR on top (including PRs built in an earlier
  run).
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing each PR in the stack, run an independent review using a single fresh-context agent on **`opus` at
`high` effort** (launched natively if available, otherwise through `scode-harness-shellout`, which owns the launch
mechanics). Address its findings before moving on to the next PR.

The review prompt must give the reviewer:

- The root of the executing checkout (filled in at run time).
- The commit range or bookmark for the PR under review.
- A private file path in your scratch directory where the reviewer writes its findings.
- This complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
  > first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** commission a per-PR spec-compliance review;
the single whole-stack spec-compliance review runs at step 11.

## Decision logging

Log every consequential judgment call in `log.md` as it happens with a scannable `DECISION` label and the alternatives
considered, especially phrasing or structure choices that could reasonably have gone another way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness question
prompts, no approval prompts, and no "should I ...?" offers (`plans/AGENTS.md`, "Unattended means no questions"). Every
fork goes one of two ways:

- Routine implementation or wording forks within the agreed scope: choose the option that best fits this plan, its
  `## Decisions`, and the specs, log it as `DECISION` with alternatives considered, and continue. Drop unnecessary
  planner-invented details when requested behavior and repository constraints still hold.
- Any material scope expansion, weakened guarantee, omitted required behavior, code discrepancy that invalidates a
  settled triage decision, or unlisted rule change that requires maintainer approval under
  `.agents/spec-compliance-review.md`, "Rules that need the maintainer": push everything that is consistent and block
  via `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10). A review finding or a `DECISION` log
  entry never authorizes an unapproved scope or rule change.

Things the maintainer should know and optional follow-ups go into the delivery report as statements, never as questions
or blocks.

## Done criterion

The goal is achieved when all ten draft PRs exist on GitHub in a linear stack, each has passed its `opus` `high` review
gate and documentation-only validation, all ten triage outcomes are archived with their feedback files and index entries
removed, and the latest `## Decisions` entry (if any) is satisfied. Running the step 11 whole-stack spec-compliance
review and delivering the report are the executor's closing steps (`plans/.agents/executing.md`, "Executing one plan",
step 11), not part of the goal itself. Merging belongs to the landing monitor.

## Spec compliance

### Routing commands

Paths command (all 19 edited spec files):

```sh
python3 -B scripts/spec-for \
  INTERNALS.md \
  CONTRACT/global.md \
  CONTRACT/environments-recipes.md \
  CONTRACT/environments-sandbox-sessions.md \
  CONTRACT/tensorlake-hosts.md \
  CONTRACT/durability-and-upgrades.md \
  CONTRACT/session-status-row.md \
  CONTRACT/sessions-restart.md \
  crates/farhelm-desktop/CONTRACT.md \
  crates/farhelm-helm/src/provisioning/CONTRACT.md \
  crates/farhelm-helm/src/session_list/CONTRACT.md \
  crates/farhelm-proto/CONTRACT.md \
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md \
  crates/farhelm-supervisor/src/direct_agent/INTERNALS.md \
  crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md \
  crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md \
  crates/farhelm-supervisor/src/service/status/CONTRACT.md \
  crates/farhelm-supervisor/src/service/sweep/CONTRACT.md \
  crates/farhelm-supervisor/src/store/CONTRACT.md
```

Relevant product-part commands: `--part environments-recipes`, `--part session-status-row`, `--part sessions-restart`,
`--part process-cleanup`, `--part terminal-core`, `--part hosts-provisioning`, `--part destructive-consent`.

### Must honor

- `INTERNALS.md` `R-STXSN`, `R-SMCM7`, `R-4DGJ9`, `R-AZJV7`: Root product parts stay consistent with module specs; every
  2026-12-28 maintainer confirmation is recorded in `spec-lore/` `HISTORY.md`; detailed contracts referencing updated
  decisions are reconciled; production PID-reuse limits stay distinct from `R-JZ3D1`.
- `CONTRACT/global.md` `R-765KA`, `R-0T985`, `R-569FE`, `R-GKP1N`, `R-Y06B7`: Qualify only the specific rules whose
  contracts carry the accepted edge cases; leave unrelated rules unqualified.
- `CONTRACT/terminal-core.md` `R-EQ4P1`, `R-6GBV1`, `R-X38E6` and `CONTRACT/terminal-tabs.md` `R-W8CDF`, `R-1TMAS`,
  `R-X6VMT`, `R-SQN98`: External removal of a live host's socket stays unsupported and outside guarantees while ordinary
  tab survival and cleanup remain intact.
- `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` `R-FECXS`, `R-JTD92`, `R-DMQQK`, `R-R9KTJ`,
  `host_launch/CONTRACT.md` `R-7KBNE`, `R-KW9AD`, `R-W9XEF`, `R-YDVED`, and `host_launch/INTERNALS.md` `R-P4JPM`:
  Delete's hidden-tab guard, verified-process checks, and tab close/retry rules remain intact.
- `CONTRACT/destructive-consent.md` `R-MSEN9`, `R-9BG71`, `R-T55JR`, `R-SBZ3E`, `R-7KJS4`, `R-CR7XB`, `R-HXPNJ`,
  `R-BTHWQ`, `R-G7ACS`, `CONTRACT/sessions-delete.md` `R-PAD9D`, `CONTRACT/sessions-restart.md` `R-9H18Q`,
  `CONTRACT/sessions-lifecycle.md` `R-94YRK`, `R-6S5D7`, `R-B6ZV0`, `R-PHXYW`, `R-CBH9A`, `R-19H3A`,
  `CONTRACT/session-list.md` `R-4B1FS`, `R-HEN3Y`, `CONTRACT/session-view.md` `R-3VXG8`: Destructive-consent guards,
  Skip-session-confirmations open-tab and draft prompts, and lifecycle delegation stay intact.
- `CONTRACT/session-status-row.md` `R-NDD3T`, `R-2FVZK`, `R-CYAAA`, `CONTRACT/harness-codex.md` `R-D2MYX`, `R-D5TWK`,
  `CONTRACT/agent-cli-core.md` `R-CRBR1`, `CONTRACT/agent-integration.md` `R-4MQ7F`, `R-4ANQM`,
  `crates/farhelm-helm/src/environment/CONTRACT.md` `R-4EN7D`, `CONTRACT/tensorlake-hosts.md` `R-655AB`,
  `CONTRACT/environments-sandbox-sessions.md` `R-N0VYH`, `crates/farhelm-proto/CONTRACT.md` `R-8F034`, `R-399SH`:
  Waiting precedence, agent CLI restart delegation, goal-consent checks, wire-field semantics, and Suspend/auto-suspend
  delegation stay intact with zero protocol changes.
- `CONTRACT/environments-recipes.md` `R-9JRSS`, `R-ZT96Z`, `R-TE2SD`, `R-NEGBF`, `R-AGMPB`, `R-JDKE0` and
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md` `R-6982A`, `R-REK0H`, `R-F9EQ8`: Sandbox sweeps keep sparing saved
  recipe bases; recorded-snapshot base refusal stays intact.
- `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-KA324`, `R-1F0W7`, `host_launch/CONTRACT.md` `R-RZ3CE`,
  `R-JBGB5`, `host_launch/INTERNALS.md` `R-FHJE0`, `R-HQJ57`, `host_handover/CONTRACT.md` `R-6EKEX`, `R-WQRM7`,
  `direct_agent/INTERNALS.md` `R-1PMHJ`, `store/CONTRACT.md` `R-FVQNC`, `R-TCFSK`, `R-C927G`, and
  `CONTRACT/session-creation.md` `R-2DHS2`, `R-J2SY6`, `R-Z4PSC`, `R-TC9Y9`, `R-WN0VK`, `R-158VX`: Codex probe, retry
  safety, unreadable-host refusal, and refusal-proof guarantees stay intact.
- `CONTRACT/process-cleanup.md` `R-TC54G`, `CONTRACT/durability-and-upgrades.md` `R-5519D`, `R-CZ0W6`,
  `CONTRACT/hosts-provisioning.md` `R-SJSYW`, `R-X4H7J`, `R-D9RM5`, `R-8TA7N`, `R-8E8F5`, `R-C8FF5`,
  `CONTRACT/hosts-supported-setup.md` `R-FNKWQ`, `R-PQN2N`, `R-HNJRC`,
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-K8PV2`, `R-69HF6`, `R-KZKK4`, `R-NX6ZY`, `R-7YS6V`,
  `crates/farhelm-supervisor/src/installation/CONTRACT.md` `R-A1T96`, `crates/farhelm-desktop/CONTRACT.md` `R-V1563`,
  `R-SY6RS`, `R-6DCDH`, `R-S96Z9`, `R-8A7GJ`, `crates/farhelm-supervisor/INTERNALS.md` `R-4RH4T`,
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md` `R-70EK9`, `crates/terminal-host/CONTRACT.md`, and
  `crates/terminal-host/SPEC.md`: Session survival, remote/local uninstall separation, ordinary desktop lifecycle, and
  terminal-host contracts stay untouched.

### Must change

1. **`R-Y1A56`** (`crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 1) — **confirmed with the maintainer on the
   follow-up planning questions page (2026-12-29)** (correcting the `"modern sessions survive"` premise from
   `moved-state-wrong-supervisor.md` for Linux `KillMode=control-group` stops).
   - **Current:** Summary ends with `(narrow accepted gap in detail).` Detail reads:
     `Accepted gap: a service that is just failing to start on the directory a hand-started supervisor already holds can match for a moment.`
   - **Planned:** Summary ends with `(narrow accepted gaps in detail).` Detail reads:
     `Accepted gaps: a service that is just failing to start on the directory a hand-started supervisor already holds can match for a moment; and repointing a running supervisor's symlinked state directory to another folder while starting a second supervisor by hand on the new target is outside remote uninstall's service-matching guarantee, because remote inspection resolves the service's --state-dir through today's symlink. On macOS launchctl bootout leaves the other supervisor's terminal and agent hosts running (R-KZKK4, R-NX6ZY); on Linux the unit's control-group stop after daemon-reload ends that supervisor's terminal and agent hosts and hangs up their sessions (R-69HF6, R-VFTYR, R-SCDAF), accepted because running two supervisors on one account while repointing a live state-directory symlink is an unsupported setup (R-S2AWK) and remote live lock verification across platforms adds disproportionate complexity.`
2. **`R-9ANMT`** (`CONTRACT/environments-recipes.md`, PR 2) — _follows directly from settled 2026-12-28 triage decision
   (`trailing-later-rebuild-delete-snapshot-already.md`)._
   - **Current:** Summary ends with `(unrecorded builder and preparer snapshots and a known gap in detail).` Detail
     says:
     `One gap remains. If the build or preparation goes on to record that snapshot as its own, a later rebuild, preparation or deletion of that recipe deletes it.`
   - **Planned:** Summary ends with
     `(unrecorded builder and preparer snapshots and an accepted mid-build gap in detail).` Detail replaces those two
     sentences with a dedicated paragraph:
     `Accepted gap: if the build or preparation goes on to record that snapshot as its own, a later rebuild, preparation or deletion of that recipe deletes it without rechecking recipe bases. Pulling an unfinished internal build or preparation snapshot directly from Tensorlake is an unsupported path, and sparing recorded recipe snapshots during retirement or deletion would leave untracked Tensorlake billing charges.`
3. **`R-0JKHE`** (`CONTRACT/environments-recipes.md`, PR 2) — _follows directly from settled 2026-12-28 triage
   decision._
   - **Current:** Summary says `A snapshot a recipe on this helm uses as its base is kept.` Detail says
     `sparing snapshots a recipe on this helm uses as its base.`
   - **Planned:** Qualify both with `(except the mid-build snapshot-copy gap accepted in R-9ANMT)`.
4. **`R-G6YCY`** (`CONTRACT/environments-recipes.md`, PR 2) — _follows directly from settled 2026-12-28 triage
   decision._
   - **Current:** Summary and detail paragraph 1 say `Spare recipe bases under R-NEGBF and R-9ANMT.` Summary and detail
     paragraph 3 say `delete reachable current snapshots other than protected bases before removing the recipe`.
   - **Planned:**
     - Summary: replace `Spare recipe bases under R-NEGBF and R-9ANMT.` with
       `Spare recipe bases during sandbox sweeps under R-NEGBF (recorded snapshots follow R-9ANMT's accepted mid-build gap).`
       and replace `delete reachable current snapshots other than protected bases before removing the recipe.` with
       `delete reachable current snapshots without rechecking bases (R-9ANMT) before removing the recipe.`
     - Detail paragraph 1: replace `Spare recipe bases under R-NEGBF and R-9ANMT.` with
       `Spare recipe bases during build and preparation sandbox sweeps under R-NEGBF; recorded retired and current snapshots are deleted without rechecking recipe bases under the mid-build snapshot-copy gap accepted in R-9ANMT.`
     - Detail paragraph 3: replace
       `delete reachable current snapshots other than protected bases before removing the recipe, whether or not another question was needed.`
       with
       `delete reachable current snapshots without rechecking recipe bases (R-9ANMT) before removing the recipe, whether or not another question was needed.`
5. **`R-JGQCF`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 3) — _follows directly from settled
   2026-12-28 triage decision (`trailing-stop-end-older-live-shell.md`)._
   - **Current:** Summary excerpt: `Uncertainty about even a hidden tab refuses (detail).` Detail excerpt:
     `StopSession.refuse_if_tabs_open requires a successful listing with no open tabs. A tab hidden because its socket disappeared still counts as open until its host is confirmed gone or its shell has exited.`
   - **Planned:** Summary excerpt:
     `Under refuse_if_tabs_open, uncertainty about even a hidden tab refuses (R-EQ4P1 limit in detail).` Detail addition
     directly after that sentence:
     `Externally removing a live tab's private socket file is unsupported (CONTRACT/terminal-core.md, R-EQ4P1): this Stop hidden-tab check covers only refuse_if_tabs_open (not a counted Stop when another visible tab leaves refuse_if_tabs_open false), and automatic tab cleanup's live-placeholder restoration does not extend to already-adopted tabs whose socket was removed (R-7FHN1).`
6. **`R-7FHN1`** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, PR 4) — _follows directly from
   settled 2026-12-28 triage decision (`trailing-automatic-cleanup-end-live-adopted.md`)._
   - **Current:** Summary:
     `Automatic tab cleanup is checked under the lifecycle claim before signalling; an old exit observation alone never authorizes ending a shell that is live now. A hidden placeholder found live is listed again.`
   - **Planned:** Summary appends `(external socket removal is outside guarantees under R-EQ4P1).` Detail adds after the
     placeholder re-adoption paragraph:
     `External removal of a live tab's private socket file is unsupported under CONTRACT/terminal-core.md R-EQ4P1 (no shipped Farhelm code removes a live tab host's socket). Automatic cleanup of an already-adopted tab whose socket was externally removed (turning its runtime handle to gone while keeping the adopted process) is outside Farhelm's guarantees; the placeholder restoration check above does not extend to that unsupported state (see also R-JGQCF for Stop's refuse_if_tabs_open limit).`
7. **`R-ZHVGQ`** (`CONTRACT/sessions-restart.md`, PR 5) — _follows directly from settled 2026-12-28 triage decision
   (`trailing-child-permission-waits-hide-active.md`)._
   - **Current:** Summary excerpt:
     `Restart asks before stopping work, including confirmed background work while Waiting.`
   - **Planned:** Summary excerpt:
     `Restart asks before stopping work, including confirmed background work while Waiting (accepted Codex child-permission gap in detail).`
     Detail adds beside existing `Accepted gap:`:
     `Accepted gap: in Codex (Farhelm), while only a subagent awaits permission approval (with no other running subagents or outliving background commands), the session reads Waiting without confirmed background work even if the main Codex turn is actively running or steered (R-N0Z5E, R-SCEC9). Unconfirmed Stop, Restart, Suspend, or automatic suspension in that state is accepted because tracking an independently active root behind a child-only wait across confirmed and unconfirmed work checks adds disproportionate complexity.`
8. **`R-N0Z5E`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 5 and PR 6) — _follows directly from
   settled 2026-12-28 triage decisions (`trailing-child-permission-waits-hide-active.md` and
   `trailing-second-cold-supervisor-start-restored.md`)._
   - **Current (PR 5):** Summary excerpt:
     `Report confirmed background work separately even while Waiting, and incomplete coverage separately again.`
   - **Planned (PR 5):** Summary excerpt:
     `Report confirmed background work separately even while Waiting (accepted Codex child-permission gap in detail), and incomplete coverage separately again.`
     Detail adds after paragraph 2:
     `Accepted gap: in Codex (Farhelm), while only a linked subagent awaits permission approval (with no other running subagent or outliving command), the session reads Waiting with has_background_work false even while the main turn is actively working or steered, so Stop, Restart, Suspend, and automatic suspension do not treat it as working (R-ZHVGQ, R-SCEC9; avoids separate root-activity tracking across confirmed and unconfirmed checks).`
   - **Current (PR 6):** Summary excerpt: `until a later launch found after a restore first reports`
   - **Planned (PR 6):** Summary excerpt:
     `until a later launch found after a restore first reports (in memory; second-restart gap in detail)` Detail adds
     after the restored-row paragraph:
     `Accepted gap: this awaiting-first-state mark is held in memory only; a second cold supervisor restart before the restored post-backup chat reports its first status reverts it to provisional Unknown until it reports or is confirmed gone (matching refused hosts on restart, R-A2A3P), because restoring an older supervisor database is unsupported manipulation of Farhelm-owned state and does not warrant a persistent schema migration.`
9. **`R-SCEC9`** (`crates/farhelm-proto/CONTRACT.md`, PR 5) — _follows directly from settled 2026-12-28 triage
   decision._
   - **Current:** Summary:
     `SessionInfo carries confirmed background work and incomplete child observations separately. Waiting can coexist with either. Stop clears both flags. Both default to false and are omitted when false.`
   - **Planned:** Summary adds `(Codex child-wait gap in detail)` after `separately` (keeping summary growth minimal
     under the existing cap allowance). Detail appends to paragraph 2:
     `Accepted gap: has_background_work counts only running subagents and outliving commands, not an active main Codex turn behind a child-only permission wait, so reports_work is false in that state (R-ZHVGQ, R-N0Z5E, R-AM9XZ, R-0QQ0X).`
10. **`R-AM9XZ`** (`CONTRACT/environments-sandbox-sessions.md`, PR 5) — _follows directly from settled 2026-12-28 triage
    decision._
    - **Current:** Summary stays unchanged (`(blocking activity and timer resets in detail)`). Detail ends paragraph
      with `Otherwise Waiting, Idle, Exited, Error and Interrupted permit suspension.`
    - **Planned:** Append to that detail paragraph:
      `Accepted gap: in Codex (Farhelm), an active main turn behind a child-only permission wait (with no other running subagents or outliving commands) reads Waiting without confirmed background work and does not block auto-suspend (R-ZHVGQ, R-N0Z5E, R-SCEC9).`
11. **`R-0QQ0X`** (`CONTRACT/tensorlake-hosts.md`, PR 5) — _follows directly from settled 2026-12-28 triage decision._
    - **Current:** Summary ends with `(Stop and suspend exception in detail).` Detail includes
      `Confirmed background work counts even while a direct agent is Waiting.`
    - **Planned:** Summary ends with `(Stop and suspend exception and accepted Codex child-permission gap in detail).`
      Detail appends after that sentence:
      `Work follows R-SCEC9 and R-ZHVGQ, including the accepted Codex (Farhelm) gap where an active main turn behind a child-only permission wait reads Waiting without confirmed background work and does not trigger Suspend's question.`
12. **`R-A2A3P`** (`CONTRACT/session-status-row.md`, PR 6) — _follows directly from settled 2026-12-28 triage decision
    (`trailing-second-cold-supervisor-start-restored.md`)._
    - **Current:** Summary unchanged (`(blocked, Error and restart cases in detail)` stays accurate). Detail ends with
      `The same holds for a directly integrated agent found after a restored backup until it reports its status (R-N0Z5E).`
    - **Planned:** Detail appends:
      `Accepted gap: if the supervisor restarts a second time before that restored post-backup chat reports its first status, the in-memory awaiting-first-state mark is lost and the session reverts to ordinary provisional waiting-for-status until the host reports or is confirmed gone (matching refused hosts on restart), so it ceases to drop a cached backup status on its own or force Delete and Replace to ask on that account when Skip session confirmations is on. Why: restoring an older supervisor database is unsupported manipulation of Farhelm-owned state and does not warrant a persistent SQLite schema migration.`
13. **`R-6BT3F`** (`CONTRACT/durability-and-upgrades.md`, PR 6) — _follows directly from settled 2026-12-28 triage
    decision._
    - **Current:** Summary final sentence:
      `A directly integrated agent found this way shows as unknown until it reports its status.`
    - **Planned:** Summary final sentence:
      `A directly integrated agent found this way shows as unknown until it reports its status (accepted second-restart gap in detail).`
      Detail paragraph 1 appends:
      `Accepted gap: if the supervisor restarts a second time before that chat reports its first status, the session reverts to ordinary provisional waiting-for-status until it reports or is confirmed gone (R-A2A3P, R-N0Z5E).`
14. **`R-BDDCN`** (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`, PR 6) — _follows directly from settled
    2026-12-28 triage decision._
    - **Current:** Summary unchanged (`(direct-agent exceptions in detail)` stays accurate). Detail sentence:
      `A later launch's Unknown is authoritative until the runtime restores its first state or finds the host gone (R-N0Z5E).`
    - **Planned:** Replace that detail sentence with:
      `A later launch's Unknown is authoritative in memory until the runtime restores its first state or finds the host gone, reverting to provisional Unknown on a second cold supervisor restart before first state (accepted gap, R-N0Z5E).`
15. **`R-PR742`** (`crates/farhelm-helm/src/session_list/CONTRACT.md`, PR 6) — _follows directly from settled 2026-12-28
    triage decision._
    - **Current:** Summary unchanged (cites `(R-N0Z5E)`). Detail sentence:
      `The last ends once that agent reports or its host is found gone.`
    - **Planned:** Replace that detail sentence with:
      `The last ends once that agent reports or its host is found gone, or if the supervisor restarts again before it reports (the awaiting-first-state mark is in memory only, R-N0Z5E, R-A2A3P).`
16. **`R-2AHS7`** (`CONTRACT/sessions-restart.md`, PR 7) — _follows directly from settled 2026-12-28 triage decision
    (`trailing-recovered-chat-restart-stop-newly.md`)._
    - **Current:** Summary:
      `The supervisor rechecks the agent and its background work before stopping, including on a recovered chat. If work started after an unconfirmed click and is still in progress, the supervisor refuses Restart. Check the goal separately (R-D5TWK).`
    - **Planned:** Summary:
      `The supervisor rechecks the agent and its background work before stopping, including on a recovered chat (single pre-verification check without a live runtime in detail). If work started after an unconfirmed click and is still in progress, the supervisor refuses Restart. Check the goal separately (R-D5TWK).`
      Detail paragraph 3 appends:
      `Accepted gap: when Restart recovers a chat with no live runtime to accept client input, it checks the surviving agent once before verifying the conversation and does not re-check it afterwards before stopping (R-BB0YW, R-BQ832).`
17. **`R-BB0YW`** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, PR 7) — _follows directly from
    settled 2026-12-28 triage decision._
    - **Current:** Summary excerpt:
      `Beyond R-2AHS7, Restart repeats the consent check right before the stop, after that settle;` Detail final
      paragraph:
      `With no runtime to close, Restart checks the newest settled host it reads before stopping anything. A refusal reconnects the agent (R-BQ832).`
    - **Planned:** Summary excerpt:
      `Beyond R-2AHS7, Restart repeats the consent check right before the stop, after that settle (recovered chats with no live runtime check once before conversation verification; detail);`
      Detail final paragraph:
      `With no runtime to close, Restart checks the newest settled host once before verifying the conversation (including any Codex probe under R-KA324) and does not re-check that host after verification before stopping it. Accepted gap: because no live runtime is attached to accept client input during conversation verification, checking the surviving agent once beforehand is accepted rather than adding a second journal read before sweeping. A refusal reconnects the agent (R-BQ832).`
18. **`R-BQ832`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 7) — _follows directly from settled
    2026-12-28 triage decision._
    - **Current:** Summary unchanged. Detail excerpt:
      `If the agent is working without consent to stop it, Restart refuses before comparing conversations or stopping anything (R-2AHS7).`
    - **Planned:** Append after that sentence:
      `Accepted gap: with no live runtime to accept client input during conversation verification (including a Codex probe), Restart relies on this single pre-verification reading of the settled host and does not re-check the host afterwards before sweeping (R-BB0YW).`
19. **`R-DS43B`** (`crates/farhelm-supervisor/src/store/CONTRACT.md`, PR 8) — _follows directly from settled 2026-12-28
    triage decision (`refused-retry-no-launch-sign.md`)._
    - **Current:** Summary unchanged. Detail ends paragraph 2 with
      `Known gap: a session that ran can show none of them, for example when a reboot interrupted it before its launch was confirmed, and is then removed.`
    - **Planned:** Append directly after that sentence:
      `Why: a reboot marks never-started creates as interrupted in the same way, so the two cannot be told apart from the row alone, and removing an untouched entry allows the retry reservation's refusal to be settled rather than left pending.`
20. **`R-EF0DR`** (`CONTRACT/global.md`, PR 9) — **confirmed with the maintainer on the planning questions page
    (2026-12-29).**
    - **Current:** Summary unchanged. Detail `Exempt:` list ends with
      `and hand-edited Farhelm service units (R-8PRTJ, with plists under R-E9WDY).`
    - **Planned:** Replace that ending with:
      `hand-edited Farhelm service units (R-8PRTJ, with plists under R-E9WDY); and starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session (R-FF6BP, R-SRER9, R-XRXV5: unsupported; refuse with a clear error message where that is cheap and trivial, without adding significant complexity to deal with it).`
21. **`R-FF6BP`** (`crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 9) — _follows directly from settled 2026-12-28
    triage decision and confirmed `R-EF0DR`._
    - **Current:** Summary unchanged (already carries `(accepted)`). Detail describes Linux shared-scope termination
      with no `Accepted:` or `Why:`.
    - **Planned:** Add concise `Accepted:` and `Why:` paragraphs:
      - `Accepted: on Linux, stopping a session's systemd scope ends a desktop app and supervisor started manually inside that session, along with any terminal or agent hosts that nested supervisor spawned inside that scope (R-SCDAF); other sessions whose hosts live outside that scope survive in their own scopes and reconnect when Farhelm reopens.`
      - `Why: starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session is unsupported (R-EF0DR); Farhelm does not add significant complexity to support nested runs or isolate their scopes.`
22. **`R-SRER9`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 9) — _follows directly from settled
    2026-12-28 triage decision and confirmed `R-EF0DR`._
    - **Current:** Summary unchanged (already carries `(accepted)`). Detail `Why:` says:
      `Why: a sweep that signals its own supervisor stops or freezes the service that manages every other session. On Linux a supervisor started from inside a session is in that session's scope, and there this does not help (R-FF6BP).`
    - **Planned:** Replace with concise `Accepted:` and `Why:` paragraphs:
      - `Accepted: on Linux, stopping a session's systemd scope still ends a supervisor started manually inside that session, along with any terminal or agent hosts that nested supervisor spawned inside that scope (R-SCDAF); other sessions whose hosts live outside that scope survive in their own scopes and reconnect when Farhelm reopens (R-FF6BP).`
      - `Why: a sweep that signals its own supervisor stops or freezes the service that manages every other session, so the portable sweep excludes it cheaply. Starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session is unsupported (R-EF0DR), so Farhelm does not add significant complexity to handle nested runs or isolate their scopes.`
23. **`R-XRXV5`** (`crates/farhelm-desktop/CONTRACT.md`, PR 9) — _follows directly from settled 2026-12-28 triage
    decision and confirmed `R-EF0DR`._
    - **Current:** Summary lists the stripped environment variables; detail points to `R-FF6BP` without `Accepted:` or
      `Why:`.
    - **Planned:** Append `(cheap safeguard only; manual nested runs inside a Farhelm session are unsupported, detail)`
      to summary. Add concise `Accepted:` and `Why:` paragraphs after
      `R-FF6BP says what removing the markers protects.`:
      - `Accepted: on Linux, stopping the enclosing session's systemd scope still ends a desktop app and local supervisor started manually inside that session, along with any terminal or agent hosts that nested supervisor spawned inside that scope (R-SCDAF); other sessions whose hosts live outside that scope survive in their own scopes and reconnect when Farhelm reopens (R-FF6BP).`
      - `Why: starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session is unsupported (R-EF0DR). Stripping these variables is a cheap safeguard, not support for nested runs or scope isolation.`
24. **`R-JZ3D1`** (`INTERNALS.md`, PR 10) — _follows directly from settled 2026-12-28 triage decision
    (`hangup-helper-number-reuse.md`; exempt from Category 2 maintainer gating)._
    - **Current:** Summary unchanged. Detail ends with
      `Tooling may recognise its own files and processes by naming convention, such as a run's private path in a command line or the demo recorder's still-image names, and may act on whatever matches.`
    - **Planned:** Append:
      `Why: single-user development tooling and tests hold recorded process numbers over short runs where OS wraparound is vanishingly unlikely (R-AZJV7), and avoiding pervasive PID-identity rechecks across test harnesses and scripts keeps maintainer tooling simple.`

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:** `R-3BX7G` (supervisor wire) — No; `R-6D400` (terminal/agent host wire) — No;
  `R-RDJKN` (release site/web) — No; `R-ZM4W8` (persisted state) — No; `R-QMPWJ` (running sessions) — No; `R-C5698`
  (installer/updater layout) — No. All 10 PRs are spec-only clarifications of existing behavior.
- **Path-independent concerns:**
  1. Older/newer component compatibility: No.
  2. Restart survival or running-session update needs: No behavioral change (documents existing restart limits).
  3. Installer/updater layout, Mac bundle, release site: No.
  4. Agent CLI surface or terminal output: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** (documentation of accepted
     limits on destructive-action consent and cleanup guards) — opened `CONTRACT/destructive-consent.md`,
     `CONTRACT/sessions-restart.md`, `CONTRACT/session-status-row.md`, `CONTRACT/durability-and-upgrades.md`,
     `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/tensorlake-hosts.md`, `CONTRACT/environments-recipes.md`,
     `CONTRACT/global.md`, `CONTRACT/terminal-core.md`, `CONTRACT/process-cleanup.md`,
     `crates/farhelm-helm/src/provisioning/CONTRACT.md`, `crates/farhelm-helm/src/session_list/CONTRACT.md`,
     `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-desktop/CONTRACT.md`,
     `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`,
     `crates/farhelm-supervisor/src/service/core/host_launch/{CONTRACT,INTERNALS}.md`,
     `crates/farhelm-supervisor/src/service/status/CONTRACT.md`,
     `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, `crates/farhelm-supervisor/src/store/CONTRACT.md`, and
     `INTERNALS.md`. No new destructive action or runtime relaxation is coded; every documented exception was settled by
     the maintainer.
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (spec-only).
- **Short UI operations:** Not applicable (spec-only).

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (sharded as `scripts/spec-for` directs), and follow `.agents/spec-compliance-review.md`, "Repeating a review",
for any follow-up fixes. Any rule change not listed under `### Must change` above that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected checks.

## Release note

No release note needed.
