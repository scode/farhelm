# Let Delete stop leftover earlier agent runs automatically

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `delete-leftover-agent-runs`
- Dependencies: none.

## The goal

Remove the Delete (and Replace) consent deadlock caused by unreachable leftover earlier agent runs — for **both**
directly integrated agents (`earlier_direct_run_alive`) and terminal-host agents (`agent_alive()`) — so Delete and
Replace automatically sweep and end verified unreachable leftover agent runs while keeping every real fail-closed safety
refusal, every open-tab guard, and every current-run / unconfirmed-launch consent guard intact.

Source `TODO.md` entry (verbatim):

> **Let Delete stop leftover earlier agent runs instead of refusing or telling the user to Restart first.** PR #5374 (in
> `agent-run-cleanup`) added recorded earlier-run direct agent hosts to Delete's consent guard (`R-PEZB3`), creating a
> UI deadlock when the displayed latest run shows Exited or Error while an earlier run from a botched Restart is still
> alive: the app only knows about the latest run, so Delete keeps refusing and tells the user to Restart first (or
> leaves the session undeletable from the app when Restart is unavailable). The maintainer decided (2026-12-13,
> reviewing `agent-run-cleanup`) that Delete should stop unreachable leftover earlier runs automatically — treating a
> half-started or leftover past agent the user never had a chance to interact with (or can no longer attach to) like a
> leftover background job (`R-A4QZ1`) rather than requiring separate consent. Keep real fail-closed safety refusals
> (foreign session tags, unreadable or corrupt launch records, unsafe socket directories), remove the
> Restart-before-Delete workaround (`earlier_direct_run_alive`, `R-PEZB3`, and the earlier-run paragraph of `R-1P2ZG` in
> `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`), and note the exception in
> `CONTRACT/destructive-consent.md` (`R-MSEN9`, `R-9BG71`). Check whether terminal hosts hit the same earlier-generation
> deadlock in `agent_alive()` and align both if so.

### Acceptance criteria

1. **Direct agents:**
   - Remove `SessionHosts::earlier_direct_run_alive` (`crates/farhelm-supervisor/src/service/session_hosts.rs`) and
     `direct_agents::restart_ends_earlier_runs` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`), and
     remove their call sites in `Supervisor::still_alive_for_delete` (`crates/farhelm-supervisor/src/service/core.rs`).
   - Keep `Supervisor::session_hosts` preflighting every recorded direct-agent host before teardown without displacing
     the active runtime (`R-QNMRT`, `R-K6QFQ`), preserving all fail-closed safety refusals (foreign session tags,
     unreadable/corrupt launch records, unsafe/refused socket directories, unresponsive/unverified unheld agent hosts,
     unpinnable running children, and `undeletable_direct_host` for a runtime whose own host tag was found foreign or
     unreadable).
   - Keep pinning each verified earlier host's running child as a sweep root and holding its verified `AgentConnection`
     so Delete/Replace sweeps its process tree and shuts down the host cleanly.
   - Keep current-run consent guards unchanged (`entry.direct.status().agent_running()` for `AgentEnded`/`NothingAlive`,
     `check_failed_run(entry, run)` for `FailedRun`, and `terminal_less_launch_may_be_live(entry)` for unconfirmed
     `Launching` rows without a runtime).

2. **Terminal hosts (aligned via Option A — full symmetry):**
   - Remove `SessionHosts::agent_alive()` (`crates/farhelm-supervisor/src/service/session_hosts.rs`) and its call sites
     in `Supervisor::still_alive_for_delete` (`crates/farhelm-supervisor/src/service/core.rs`), so Delete and Replace
     guard the current runtime (`entry.terminal.probe()` for held/placeholder main terminals,
     `entry.direct.status().agent_running()` for held direct runtimes, and `terminal_less_launch_may_be_live(entry)` for
     unconfirmed `Launching` rows without a runtime), open tabs (`hosts.live_tabs()`), and unreadable/unverifiable
     recorded hosts (`hosts.untold()`, foreign tags, corrupt records, refused socket directories), while automatically
     rooting, sweeping, and shutting down verified unheld recorded agent hosts (terminal or direct-agent).
   - Clean up leftover PR #5374 scaffolding that becomes dead once `earlier_direct_run_alive` and `agent_alive()` are
     removed: in `DeleteGuard::FailedRun`'s `!require_ended && !refuse_if_tabs_open` branch
     (`crates/farhelm-supervisor/src/service/core.rs`), return `Ok((None, None))` (matching `Unconditional`, letting
     `prepare_teardown` run fail-closed `session_hosts()` preflight before any teardown or seal), and delete
     `GuardedDelete::recheck` (`crates/farhelm-supervisor/src/service/teardown.rs`), restoring
     `let guarded = found.is_some();`. Keep `AgentEnded` settling in `still_alive_for_delete` so `hosts.untold()` still
     refuses unreadable terminal hosts on guarded Delete (`R-JTD92`, `R-NNGTQ`).
   - Update stale comments in `crates/farhelm-supervisor/src/service/handlers.rs`, `session_hosts.rs`, `core.rs`,
     `teardown.rs`, and `crates/farhelm-supervisor/src/hosts/terminal.rs`.

3. **Tests:**
   - In `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`:
     - Remove `assert_earlier_run_refusal` and `the_restart_an_earlier_runs_refusal_names_lets_the_delete_through`.
     - Replace/invert `an_ended_agent_delete_refuses_an_earlier_run_still_alive_in_its_agent_host` and
       `a_failed_run_delete_refuses_an_earlier_run_still_alive_with_or_without_tabs` so they assert that guarded Delete
       (`AgentEnded`, `NothingAlive`, and `FailedRun` with `refuse_if_tabs_open: true` and `false`) succeeds, reaps the
       earlier run's process tree, shuts down both hosts, and removes both launch records — while wrong `FailedRun` IDs
       and open tabs still refuse.
     - Keep all fail-closed safety refusal tests unchanged (including
       `delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down`, which asserts
       `LinkWatch::assert_stayed_connected` on a refused Delete for `R-K6QFQ`,
       `an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown`,
       `a_delete_counts_an_earlier_host_that_died_after_its_check_as_ended`, and
       `delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts`).
   - In `crates/farhelm/tests/e2e/host_terminals.rs`:
     - Update `delete_ends_another_generations_recorded_host_and_no_other_sessions` and
       `delete_finds_the_host_of_a_session_without_a_terminal` (preserving the test name cited by `R-SQ25T` or updating
       `R-SQ25T`'s `enforced_by` to match) so guarded `AgentEnded` Delete succeeds, reaps the leftover host's child and
       hangup-immune grandchild, ends the host, and leaves other sessions' hosts untouched.
     - Keep `delete_guards_roots_and_ends_a_host_agent` (live current run still refuses) and
       `a_stopped_recorded_host_is_guarded_and_then_signalled` (unreadable recorded host still refuses guarded Delete
       via `untold()`) intact.

4. **Specs, history, changelog fragment, and TODO removal:**
   - Apply every spec edit and `spec-lore/` history entry listed under `## Spec compliance` `### Must change`
     (reproducing the maintainer-confirmed wording for `R-MSEN9` and `R-9BG71` verbatim and recording
     `retired: R-PEZB3`).
   - Amend the unreleased PR #5374 paragraph in `releasing/changelog.d/antigravity-acp.md` so it describes automatic
     cleanup of leftover earlier runs with fail-closed safety refusals rather than the Restart-before-Delete workaround
     (`AGENTS.md`, "Changelog fragments").
   - Remove the `TODO.md` entry in the same PR.
   - Pass `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
     `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`), and
     targeted supervisor unit + E2E tests via `python3 scripts/record-test-run.py`.

## Decisions already made

### Requirement sources

- **User request & maintainer planning answers (2026-12-13 review + planning page):**
  - Execution mode: explicit **No-workhorse mode**.
  - Per-PR review gate: single fresh-context **Opus 5.5** agent at **high** effort with the general review charter.
  - Terminal-host alignment: **Option A** — remove `SessionHosts::agent_alive()` completely for full symmetry with
    direct agents (every live held runtime, startup placeholder, and unconfirmed `Launching` row is already guarded
    before unheld launch records are inspected; verified unheld recorded agent hosts stop automatically).
  - Category 1 destructive-consent rule confirmation (`CONTRACT/destructive-consent.md`, `R-MSEN9` and `R-9BG71`):
    maintainer explicitly approved the exact proposed summary and detail wording covering both **Delete** and
    **Replace** (including Replace with, bulk Delete, and skipped confirmations), reproduced word for word in
    `## Spec compliance` `### Must change` below.
  - Release note: `No release note needed.` (amends unreleased PR #5374; uncommon edge case for terminal hosts).
- **Binding repository constraints:**
  - `CONTRACT/destructive-consent.md` (`R-MSEN9`, `R-9BG71`) is a Category 1 security-critical file: reproduce the
    confirmed wording verbatim and record the maintainer confirmation in `spec-lore/HISTORY.md` (`R-SMCM7`).
  - Retiring `R-PEZB3` requires `retired: R-PEZB3` in `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`
    and explicit preservation of its two retained obligations (counting unheld recorded `HostRole::Tab` hosts as open
    tabs, and pinning children / ending verified unheld recorded terminal hosts over their checked connections).
  - PR #5374 is unreleased on `main`, so per `AGENTS.md`, "Changelog fragments", amend
    `releasing/changelog.d/antigravity-acp.md` instead of adding a second fragment.
- **Planner-proposed implementation choices (reviewed by fresh-context scope & spec reviews):**
  - Single atomic PR (`01-delete-stops-leftover-earlier-runs`) since the code, tests, specs, history, changelog
    amendment, and TODO removal form one cohesive behavior change strictly inside `crates/farhelm-supervisor/` and its
    E2E tests (zero wire protocol, helm, GUI, or CLI changes).
  - Remove dead PR #5374 scaffolding (`GuardedDelete::recheck` and `FailedRun`'s pre-settlement block) in the same PR.
  - Point `R-K6QFQ`'s `enforced_by` to `delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down`
    (which asserts `LinkWatch::assert_stayed_connected` on a refused Delete) rather than asserting `LinkWatch` across a
    succeeding Delete that intentionally closes the runtime.

## Implementation outline and requirement sources

### Existing mechanisms reused

- Existing `Supervisor::session_hosts` fail-closed record settling (`R-M9NRD`, `R-MARCS`, `R-EEMBV`, `R-JTD92`,
  `R-9K9QQ`), `SessionHosts::sweep_roots`, `SessionHosts::live_tabs`, `SessionHosts::untold`, `SessionAgentHosts::end`,
  and `SessionHosts::end`.
- Existing current-run and unconfirmed-launch guards: `entry.terminal.probe()`, `entry.direct.status().agent_running()`,
  `check_failed_run`, `terminal_less_launch_may_be_live`, and `undeletable_direct_host`.

### Planned PR stack

1. **PR 01 (`plan/delete-leftover-agent-runs/01-delete-stops-leftover-earlier-runs`):**
   - Remove `SessionHosts::earlier_direct_run_alive`, `SessionHosts::agent_alive`, and
     `direct_agents::restart_ends_earlier_runs`; simplify `DeleteGuard::FailedRun` in
     `Supervisor::still_alive_for_delete` and delete `GuardedDelete::recheck` in `teardown.rs`; update stale doc
     comments (`session_hosts.rs`, `core.rs`, `handlers.rs`, `teardown.rs`, `hosts/terminal.rs`).
   - Update unit and E2E tests in `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs` and
     `crates/farhelm/tests/e2e/host_terminals.rs`.
   - Apply all spec edits and `spec-lore/` history entries listed in `## Spec compliance` `### Must change` (including
     `CONTRACT/destructive-consent.md`, `sweep/CONTRACT.md`, `hosts/CONTRACT.md`, `hosts/terminal/CONTRACT.md`,
     `direct_agent/INTERNALS.md`, and `service/core/host_launch/INTERNALS.md`).
   - Amend `releasing/changelog.d/antigravity-acp.md` and remove the `TODO.md` entry.

## Scope reassessment

Before implementing any substantial departure from the outline above — such as changing wire protocol types in
`farhelm-proto`, touching helm/GUI/CLI code, or adding new persistence or startup cleanup — run a fresh-context review
at the executing session's own model and effort with this charter verbatim:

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

Supply the original request, decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is
decided after reassessment and logged as `DECISION`. Repeated corrective reviews of the same component also require
reassessing its necessity before another repair round. Any same-model sub-agents receive bounded units within the
outline and report unapproved dependencies instead of building them.

## The checkout

This goal runs inside the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory; never fall back to an enclosing checkout). Before doing anything else, confirm
that one of its remotes points at `scode/farhelm` (comparing host, owner, and name; SSH and HTTPS with or without `.git`
match). If not, stop before the resume protocol, write nothing (no log), and report the mismatch. Every repository path
in this file is relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log via
`cargo xtask records path plan/delete-leftover-agent-runs` per `plans/.agents/outside-files.md`, "Files outside the
repository", and invoke the `agent-resumeable` skill with that record's `log.md`. If the log already exists (or open
`plan/delete-leftover-agent-runs/*` PRs exist), read it in full, cross-check against GitHub and VCS state (GitHub is
authoritative for what was pushed), and perform the resume check per `plans/.agents/executing.md`, "Executing one plan",
step 7 rather than starting over. Keep handoff notes in the record's `notes/` directory beside `log.md`.

## Execution mode

Explicit **No-workhorse mode**. Do not send any unit of the executing agent's own decomposition to a weaker model or a
lower effort than its own (the review gate below keeps the exact model and effort it demands, and scope reassessment
runs at the executing session's own model and effort). Do not invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` at any point; if `scode-galaxy-brain` is already active when the run starts, this goal file is the
user's express instruction to stop it.

Sub-agents at the executing session's own model and effort are fine at the executing agent's judgment (using separate
worktrees or jj workspaces if concurrent writers could conflict, with the executing agent owning `jjstack` and every
PR). Launch models not available natively through `scode-harness-shellout`. The sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" (resume check, cold reads of Blocked questions and reports, and spec-compliance reviews)
are mandatory and exempt from any no-delegation restriction.

## PR discipline

- Build a linear stack (one PR here) of draft PRs using the `jjstack` skill on the step-6 base (`main@origin`, or the
  plan's own open PR when resuming per `plans/.agents/executing.md`, "Executing one plan", step 6). Stay on the step-6
  base for the entire run; do not rebase onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`,
  steps 6, 8, and 11).
- Use bookmark `plan/delete-leftover-agent-runs/01-delete-stops-leftover-earlier-runs`.
- Keep the PR a draft; never mark it ready and never merge.
- Restructure the PR in place rather than stacking a corrective fix PR on top (including an open PR from an earlier
  run).
- Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (amend unreleased
  `releasing/changelog.d/antigravity-acp.md`), and "Tests and validation" (plus `.agents/test-evidence.md`,
  `.agents/test-authoring.md`, and `.agents/validation.md`).
- Confirm claim ownership via `queue status` and push records before every bookmark push (`plans/.agents/executing.md`,
  step 9).
- Remove the `TODO.md` entry in the PR.

## Review gate

Before finishing the PR (and before launching step 8's spec-compliance review), delegate an independent fresh-context
review of the PR's changes as an **explicit demand** for a single fresh-context **Opus 5.5** agent at **high** effort
(launched natively if available, otherwise via `scode-harness-shellout`; do not hardcode a launch command). Give the
reviewer no prior conversation context, supplying the repo root, the commit range or bookmark, the private findings file
path in the executor's scratch directory, the verbatim text of `.agents/test-authoring.md` (since tests change), and
this charter verbatim:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno watchdog script
(resolved at run time via `realpath` on `scripts/watchdog` next to the `scode-build-goal` `SKILL.md`; Deno is required)
with its status file at `farhelm-plan-delete-leftover-agent-runs-watchdog.json` in the parent directory of the executing
checkout (never inside the `plan/delete-leftover-agent-runs` record directory, per `plans/.agents/outside-files.md`).
Watch the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, the executor's scratch
directory, and any worktree or build directory on another filesystem, at a 60-second interval with the script's default
alert thresholds. Verify the delivery mechanism on throwaway status files in the scratch directory first (`--interval 5`
with `--synthetic-alert`, killed `pid`, and `--stall-after 2`), then arm the real observer and sampler (using Claude
Code Monitor, Codex `skillette-codex-wake-on-exit`, or the plain background fallback with `watchdog check` before
launches and at natural boundaries), act on any `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles/paths in `log.md`, and
stop owned monitors at close.

## Decision logging

Log major design and edge-case decisions in the working log as they happen with a scannable `DECISION` label, stating
the alternatives considered and why the chosen path won.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness question
tool prompts, no optional offers, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope and log consequential choices as `DECISION`. If a
fork requires a maintainer decision (a material scope expansion, weakened guarantee, omitted required behavior, or an
unlisted rule change meeting `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push consistent
work and block via `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10). Things the maintainer
should know and optional follow-ups go into the closing report as statements.

## Done criterion

The goal is achieved when the draft PR exists on GitHub, has passed its Opus 5.5 high review gate, has satisfied its
combined step-8/step-11 spec-compliance review and validation checks, removes the `TODO.md` entry, and satisfies the
latest `## Decisions` entry (if any). Delivering the report and closing are the executor's closing steps
(`plans/.agents/executing.md`, steps 11 and 12), not part of the goal.

## Spec compliance

Reviewed at planning across 2 path shards plus `--part destructive-consent`, `--part sessions-delete`, and
`--part process-cleanup` (joined below). During execution, follow `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11 (for this one-PR plan, a single spec-compliance review commissioned for both step 8 and step 11 scopes
satisfies both), and `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that
meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (`plans/.agents/executing.md`,
step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

### Must honor

- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9` (`INTERNALS.md`): keep module specs reconciled with
  `CONTRACT/destructive-consent.md` and record the maintainer's 2026-12-13 confirmation in `spec-lore/HISTORY.md` and
  module `HISTORY.md` files.
- `R-48XTJ`, `R-S6GA7`, `R-7NVTN`, `R-CH45P`, `R-NVVVC`, `R-AZJV7` (`INTERNALS.md`): no per-harness branches in shared
  code, server-owned Delete/Replace execution, no new or widened start-up sweeps or inter-process locks, start-time
  verified `ProcessRoot` pinning.
- `R-765KA`, `R-AXJCJ`, `R-KJ5VF`, `R-0GZCQ`, `R-0T985`, `R-569FE` (`CONTRACT/global.md`): shared
  `still_alive_for_delete` behavior across Delete/Replace surfaces, concrete actionable errors on real fail-closed
  safety refusals.
- `R-A4QZ1`, `R-SBZ3E` (`CONTRACT/destructive-consent.md`): leftover background jobs exception unchanged (Stop does not
  widen to earlier hosts); any remaining consent refusal leaves live agents and open tabs untouched.
- `R-K3WPG`, `R-PAD9D`, `R-W1MDY`, `R-1N89H`, `R-QV14R`, `R-69EG5`, `R-5ZTSZ`, `R-NGMQG`, `R-FKDYP`
  (`CONTRACT/sessions-delete.md`): open-tab confirmation and `live_tabs()` guards intact; process trees rooted and
  stopped with grace before removing the session row.
- `R-6EZDQ`, `R-690V3`, `R-91B8Y`, `R-VWAAM`, `R-SB991`, `R-M5PQW`, `R-A2RY0`, `R-TMNM3`
  (`CONTRACT/process-cleanup.md`): verified leftover hosts' running children stay pinned as sweep roots, scoped/unscoped
  cleanup stays complete, and unconfirmed cleanup still fails visibly.
- `R-DCQ1C`, `R-CKFZJ`, `R-M9NRD`, `R-MARCS`, `R-FDKYK`, `R-EEMBV`, `R-JTD92`, `R-1THJK`, `R-GPRZM`, `R-6BWN3`,
  `R-75GZX`, `R-JGQCF`, `R-2ABHP`, `R-5HNEH`, `R-S3E58`, `R-BDF96`
  (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`): every real fail-closed safety refusal (unreadable/corrupt
  launch records, foreign/unreadable tags, refused socket dirs, unreadable unheld agent hosts, unreadable terminal hosts
  on guarded Delete via `hosts.untold()`, unpinnable running children, `undeletable_direct_host`, current-run
  `FailedRun` mismatch, `terminal_less_launch_may_be_live`), Stop guards, and environment Delete preflight-before-seal
  stay intact.
- `R-E9QT5`, `R-GVF5A`, `R-QTPAC`, `R-7Z3VW` (`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`): sweep rooting
  and fallback sweep rules stay intact.
- `R-K6QFQ`, `R-NFG8B`, `R-2BWZ4` (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`) and `R-KQHJK`
  (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`): Delete preflight never opens a second connection to an
  active runtime's host; running children pinned over verified connections.
- `R-1PMHJ`, `R-BQ832`, `R-KMFRF`, `R-45HRB` (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-SQ25T`,
  `R-RZ3CE` (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`), `R-6EKEX`
  (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`): direct-agent adoption, Restart settle,
  startup reclaim, unconfirmed `Launching` guards, and startup-placeholder `probe()` refusals stay intact.
- `R-399SH`, `R-M429Y`, `R-6Z86Z`, `R-X6EM7`, `R-XSZ2K`, `R-YJHT6`, `R-WEFWM`, `R-2RM4X`, `R-ZAA63`, `R-5939G`,
  `R-N0Z5E`: wire guards, agent/terminal host protocols, CLI delete, GUI freezing, and environment Delete stay intact.

### Must change

Every spec edit below is an explicit step in PR 01 (`01-delete-stops-leftover-earlier-runs`):

1. **`R-MSEN9`** (`CONTRACT/destructive-consent.md`) — **[confirmed word for word with the maintainer on the 2026-12-13
   planning questions page]**:
   - Current summary:
     `A destructive confirmation authorizes only what the prompt on screen at the click said; a skipped prompt authorizes only the state the screen showed (exceptions: R-A4QZ1, R-M5PQW).`
   - Current detail (final sentence):
     `The exceptions are leftover background jobs after the main program exited (R-A4QZ1) and processes that ignored hangup after the session read as ended (CONTRACT/process-cleanup.md, R-M5PQW).`
   - Planned new summary:
     `A destructive confirmation authorizes only what the prompt on screen at the click said; a skipped prompt authorizes only the state the screen showed (exceptions: R-A4QZ1, R-M5PQW, and verified unreachable leftover agent runs on Delete or Replace, R-9BG71).`
   - Planned new detail (final sentence):
     `The exceptions are leftover background jobs after the main program exited (R-A4QZ1), processes that ignored hangup after the session read as ended (CONTRACT/process-cleanup.md, R-M5PQW), and verified unreachable leftover agent runs (earlier or half-started runs not held by the displayed session) stopped by Delete or Replace (R-9BG71).`
   - History: append a dated entry in `spec-lore/HISTORY.md` recording the maintainer's 2026-12-13 confirmation of
     `R-MSEN9` and `R-9BG71` (Option A + Delete and Replace) per `R-SMCM7`.

2. **`R-9BG71`** (`CONTRACT/destructive-consent.md`) — **[confirmed word for word with the maintainer on the 2026-12-13
   planning questions page]**:
   - Current summary:
     `Destructive requests carry the shown state as a precondition (verified no-tabs on Delete/Replace showing no tabs; same failed run on Stop/Delete/Replace for non-ended direct Errors), enforced in bulk and with confirmations skipped (warnings and exceptions in detail).`
   - Current detail (direct-Error sentence):
     `While the agent is not shown as ended, Stop, session Delete and Replace (including Replace with) may stop that displayed run only, including in a batch or when confirmation is skipped; if the run has changed or cannot be identified, refuse before teardown (the same run having since ended still matches).`
   - Planned new summary:
     `Destructive requests carry the shown state as a precondition (verified no-tabs on Delete/Replace showing no tabs; same failed run on Stop/Delete/Replace for non-ended direct Errors), enforced in bulk and with confirmations skipped; Delete/Replace ended-agent and failed-run preconditions cover the displayed run (and unconfirmed launches) without refusing verified unreachable leftover agent runs (warnings and Restart exception in detail).`
   - Planned new detail: update the direct-Error sentence to
     `While the agent is not shown as ended, Stop, session Delete and Replace (including Replace with) may stop that displayed run (plus any verified unreachable leftover agent runs on Delete or Replace), including in a batch or when confirmation is skipped; if the displayed run has changed or cannot be identified, refuse before teardown (the same run having since ended still matches).`
     and add the exception paragraph:
     `Exception for Delete and Replace: ended-agent and failed-run preconditions on Delete and Replace (including Replace with, bulk actions, and skipped confirmations) guard the displayed current run (or an unconfirmed launch with no runtime) and open tabs, not verified unreachable leftover agent runs — earlier or half-started runs in recorded hosts no runtime holds — which Delete and Replace verify fail-closed and stop automatically alongside leftover background jobs (R-A4QZ1). Foreign session tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded hosts, and open terminal tabs still refuse before teardown.`

3. **`R-PEZB3`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) — **[follows directly from settled behavior
   and explicit TODO instruction]**:
   - Current: counts a recorded host whose tag names the session in Delete's guard as a live agent (of any launch
     generation) or an open terminal tab, pins its child as a sweep root, and ends the host over that same connection.
   - Planned: remove `R-PEZB3` from `## Summary` and `## Rules`, record `retired: R-PEZB3` with a dated explanation in
     `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`, and transfer its retained obligations into
     `R-FECXS`, `R-FYA95`, `R-QNMRT`, `R-DMQQK`, and `R-NNGTQ` below.

4. **`R-FECXS`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) — **[follows directly from retiring
   `R-PEZB3`]**:
   - Current: covers tab runtimes and notes a tab's startup placeholder is settled from its record.
   - Planned: update summary and detail so verified unheld recorded terminal hosts whose tag names a tab
     (`HostRole::Tab`) are explicitly counted as open tabs while their shell runs, pinned as sweep roots, and ended over
     their checked connections (`R-FYA95`).

5. **`R-FYA95`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) — **[follows directly from retiring
   `R-PEZB3`]**:
   - Current: details `Shutdown`/verified-signal shutdown for held terminal runtimes and checked-connection shutdown for
     direct-agent hosts without stating checked-connection shutdown for verified unheld recorded terminal hosts.
   - Planned: add to summary/detail that verified unheld recorded terminal hosts tagged for this session have their
     running children pinned as sweep roots beforehand (`R-KQHJK`, `R-E9QT5`) and are shut down over those same checked
     connections (never targeting a replacement).

6. **`R-QNMRT`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) — **[follows directly from settled behavior
   and retiring `R-PEZB3`]**:
   - Current: covers checking launch records before teardown and cites the two old earlier-run refusal tests in
     `enforced_by`.
   - Planned: note that verified unheld recorded agent hosts (terminal or direct-agent) are rooted and shut down over
     their checked connections without refusing Delete/Replace's ended-agent or failed-run consent guard
     (`CONTRACT/destructive-consent.md`, `R-9BG71`), replace the two old refusal tests in `enforced_by` with the updated
     automatic-teardown tests, and retain `delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts` (moved
     from retired `R-PEZB3`).

7. **`R-DMQQK`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) — **[follows directly from retiring
   `R-PEZB3`]**:
   - Current: unrecorded placeholder answered with session's tag is _"counted, rooted and shut down like a recorded host
     of the session"_.
   - Planned: clarify _"counted as an open tab if its tag names a tab (`R-FECXS`), rooted (`R-QNMRT`) and shut down over
     that same checked connection (`R-FYA95`)"_.

8. **`R-1P2ZG`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) — **[follows directly from settled behavior
   and explicit TODO instruction]**:
   - Current: paragraph 3 (lines 380–386) and two `enforced_by` lines document live earlier direct-agent runs keeping
     Delete/Replace refusing and naming Restart as the workaround.
   - Planned: remove paragraph 3 and those two `enforced_by` lines (keeping paragraphs 1–2 and all real fail-closed
     safety states intact), and append a dated history note in
     `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`.

9. **`R-NNGTQ`** (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`) — **[follows directly from retiring
   `R-PEZB3`]**:
   - Current: _"Count the host by its role and keep the checked connection through shutdown (R-PEZB3)."_
   - Planned: _"Count a tab-role host as an open tab (`R-FECXS`) and keep the checked connection through shutdown
     (`R-QNMRT`, `R-FYA95`)."_

10. **`R-BYFGV`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`) — **[follows directly from settled
    behavior]**:
    - Current: detail states _"A run still alive in another recorded host is a live agent for Delete's guard"_ and cites
      the two old refusal tests.
    - Planned: replace that clause to state that verified leftover runs still alive in other recorded hosts (earlier or
      half-started runs no runtime holds) do not refuse Delete's consent guard and are rooted, swept, and ended
      automatically (`CONTRACT/destructive-consent.md`, `R-9BG71`), while unverifiable records or hosts still refuse
      before teardown; update `enforced_by` to the updated automatic-teardown tests; append a dated entry in
      `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.

11. **`R-SQ6T4`** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`) — **[follows directly from
    settled behavior (`R-4DGJ9`)]**:
    - Current: detail ends with _"; a Delete whose consent covers only an ended agent or the failed run on screen
      refuses instead while that host's agent still runs (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`,
      R-1P2ZG)."_
    - Planned: remove that trailing clause so the sentence ends after _"(R-BQ832, R-BYFGV)."_, and append a dated entry
      in `spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`.

12. **`R-K6QFQ`** (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`) — **[follows directly from test updates]**:
    - Current: `enforced_by` cites only the two old earlier-run refusal tests plus `review`.
    - Planned: point `enforced_by` to
      `test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down`
      (which asserts `LinkWatch::assert_stayed_connected` across a refused Delete preflight) plus `review`.

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): No — no protocol messages, fields, or error kinds change.
- `R-6D400` (terminal and agent host wire): No — host frames, tags, and adoption are unchanged.
- `R-RDJKN` (release site and web): No.
- `R-ZM4W8` (persisted state): No — launch records and database schema are unchanged.
- `R-QMPWJ` (running sessions): Yes — changes how Delete/Replace handles leftover recorded terminal and agent hosts from
  earlier/half-started runs; opened `SHARED/running-sessions.md`, `CONTRACT/sessions-delete.md`,
  `CONTRACT/destructive-consent.md`, `CONTRACT/process-cleanup.md`,
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`,
  and `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`.
- `R-C5698` (installer and updater layout): No.
- Path-independent concerns:
  - Older/newer wire or persisted format: No.
  - Survives restart/update: Yes (narrow) — leftover recorded hosts after a restart/crash are now cleaned up by
    Delete/Replace instead of deadlocking, while fail-closed checks on unreadable/newer-format records (`R-M9NRD`) and
    foreign/unreadable tags (`R-EEMBV`, `R-JTD92`, `R-FYA95`) stay intact.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal output: No.
  - Outbound connection / credential / trust / destructive action: Yes — Category 1 destructive-consent rules `R-MSEN9`
    and `R-9BG71` in `CONTRACT/destructive-consent.md`, explicitly confirmed word for word by the maintainer on the
    2026-12-13 planning questions page.
  - Per-harness or per-provider branch outside named maps: No.

## Release note

No release note needed.
