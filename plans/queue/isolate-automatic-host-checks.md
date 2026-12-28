# Keep all four interactive host checks available during automatic updates

## Settled request

- **Keep all four interactive host checks available during automatic updates.** Use a separate bounded multi-slot budget
  for background planning and automatic checks after sign-in. Neither may queue or time out a manual setup, Update or
  Uninstall behind maintenance. Preserve the run limits and R-5PK8W, R-R4XDT and R-WWEPC. From plan
  `rules-hosts-and-app`.

## Implementation and acceptance

In `crates/farhelm-helm/src/provisioning/service.rs`, add one bounded automatic planning semaphore in both constructors.
Use four permits to retain the present maximum automatic check concurrency. That number is an implementation choice.
Select it in `plan_update_owned` by the existing automatic flag. Both the scan and the Ready continuation in
`automatic.rs` set it, but only the scan supplies sign-in intent. Retain the permit on the owned task through probe
cleanup and release before waiting for sign-in. Correct stale sharing comments. Keep setup, manual Update, Uninstall and
other interactive checks on the existing four slots. Preserve per-host exclusion, deadlines, opt-out, attempts, the four
interactive runs and the single automatic run with the existing successful sign-in exception. No new scheduler.

Use the held probe and admission gates in `tests/automatic_sign_in.rs`. With all interactive places held, prove a scan
and a resumed check on another host progress together. With maintenance full, prove four unrelated interactive checks
can start including setup, Update and Uninstall. Show the next of each kind waits only for its own budget and resumes on
release. Use signals for ordering. Retain successful sign-in overlap with a running automatic update including success
without a prompt. Verify failure and cancellation release capacity only after cleanup. Dropping the caller must leave
the owned probe holding its place. Apply both edits below with the code and record the superseded shared-check decision
in `spec-lore/HISTORY.md`.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/isolate-automatic-host-checks` with `cargo xtask records path plan/isolate-automatic-host-checks` and invoke
`agent-resumeable` on the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all and
reconcile with the current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's `notes/`.
Follow `plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-isolate-automatic-host-checks-watchdog.json` in the parent directory of the executing checkout, outside
the record. Reconcile prior monitors from the log. Verify alert, exit and stale delivery on throwaway files at five
seconds. Arm the observer before the sampler (Codex wake-on-exit or Claude Code Monitors, logged background fallback for
unavailable or failed delivery). Sample every 60 seconds at default thresholds. Watch checkout, home, system temporary
directory, status directory, session scratch and additional worktree or build filesystems. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before every launch and at boundaries. Pause launches on
shortages or failed monitoring until recovered and checked, reclaiming only owned resources. Log persistent blockers.
Stop owned monitors at close.

No-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider bounded same-model, same-effort
help if faster at equal quality, using separate workspaces for writers. Integrate their work yourself. Delegates leave
new mechanisms outside the outline unbuilt and report dependencies, checks and unfinished work. Reviews retain their
required models. Exempt the resume check, question and report cold reads, spec-compliance and applicable user-facing
text reviews under `plans/AGENTS.md`, "Sub-agents this file requires". Use native agents or `scode-harness-shellout`
when the required model is unavailable natively.

### Scope reassessment

Before a substantial departure or another round of repeated repairs, have a fresh reader at your own model and effort
reassess necessity. Reuse a suitable checkpoint. Supply the request, decisions, constraints, existing paths, outline,
diff, proposed departure, why it is needed and simpler alternative ruled out. Give this charter.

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

Never ask the maintainer in conversation, even to offer extra work. Decide routine forks, including in-scope reuse
choices after reassessment, and log consequential choices and alternatives as DECISION. Drop needless machinery. For
scope expansion, weaker guarantees or omitted requirements without a settled fallback, continue independent work and
block under step 10. Neither review nor logging grants permission. Apply later scope reductions to code and checks. Put
caveats and follow-ups in the report.

### Draft PR and review

Aim for one small PR. Own a linear `jjstack` stack on `main@origin` or resume only this plan's open PRs per step 6. Stay
on that base through delivery. Use `plan/isolate-automatic-host-checks/<nn>-<short-name>`. Restructure even earlier
runs' PRs to fold corrections into their owners. Verify the claim with `queue status` and push records before every
bookmark push per step 9. Keep PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Supply
`.agents/test-authoring.md` verbatim to the reviewer for test changes. Leave `plans/`, `website/src/content/docs/` and
`scripts/docs-shots/` alone. Use the queue script for state. Remove the covered `TODO.md` entry in the last code PR. For
any open feedback item fixed, follow `review_feedback_queue/AGENTS.md` and remove its file and index entry in the fixing
PR.

Require one fresh-context **Opus high** review per PR before finishing it. Give the reviewer no author conversation.
Supply the executing checkout root, range or bookmark, goal and a private findings file. Review for correctness, bugs,
unhandled cases, broken invariants, acceptance criteria, design fit, simpler solutions and idiomatic code. Write
findings only to that file, most severe first, with file, quoted code, problem and smallest fix. Change no source or VCS
state. Resolve findings before moving on.

Done when every PR exists as an open draft, passes its gate and together they meet the goal and latest `## Decisions`,
which override conflicting instructions here. Delivery and close follow under steps 11–12.

## Spec compliance

### Must honor

- R-WWEPC and R-5PK8W retain run limits and same-kind waits with the planning edits below.
- R-R4XDT and R-ZEAR5 keep fleet scan serialization, bounded waits and immediate sign-in continuation alongside a held
  run.
- R-8R68W, R-6F85B, R-ZXJSR and R-VCJH0 keep sign-in, attempt and opt-out semantics.
- R-NNKM3, R-RTNHX, R-P94FS and R-39HEM keep existing ownership and admission checks.
- R-N7GHQ, R-AHFM9 and R-09A25 preserve unrelated host service and removal.
- R-SMCM7, R-F64VS and R-4DGJ9 keep the supersession scoped and documented.
- R-QDBET and R-7NVTN keep the semaphore process-local.
- R-S6GA7, R-CWTPV, R-PPPBX, R-97TAW and R-1ZM6T keep accepted probes owned through cleanup even on caller loss.
- R-2N1JJ, R-CZJE4, R-R9RPJ, R-1QVQG, R-T7TZV and R-F7JYD protect unrelated hosts, terminal I/O and listing.
- R-MBSGY, R-MBRDM, R-JC44E, R-MQHGT, R-V13MW and R-CGPVE keep bounded replies and sign-in handoff.
- R-89MR5, R-XERNH and R-B4PFN retain automatic batch mode and one sign-in per route.
- R-67TBP, R-WXT75, R-FPR86, R-SX9JE, R-3ZEX9, R-320WH and R-YG39B keep manual planning and confirmation semantics.
- R-1JVBZ, R-E14TW, R-4VKET, R-V7QP7, R-C4QBW, R-WP8W5 and R-E9DEE preserve eligibility and local checks.
- R-X5NMP, R-RF83A, R-NS3AP and R-P734W preserve replay, cancellation and route locks.

### Must change

The explicit TODO supersedes the shared planning budget recorded in `spec-lore/HISTORY.md` on 2026-12-13 and clarified
on 2026-12-24. These replacements follow directly from it. Keep all other text and enforcement unchanged.

**R-WWEPC** in `CONTRACT/host-operation-waits.md`. Current summary clause

> up to four host probes or planning checks may run at once

Proposed

> up to four interactive host probes or planning checks may run at once, automatic planning and replanning after sign-in
> share a separate bounded budget with multiple slots

Current detail clause

> and host probes and planning checks share a separate four-slot limit.

Proposed

> and interactive host probes and planning checks share a separate four-slot limit. Automatic planning and replanning
> after sign-in share their own bounded multi-slot limit and never take an interactive check slot.

**R-5PK8W** in `crates/farhelm-helm/src/provisioning/CONTRACT.md`. Current summary clause

> with background automatic updates kept in a separate 1-host-at-a-time budget (R-R4XDT)

Proposed

> with automatic planning and replanning after sign-in isolated from interactive checks in their own bounded multi-slot
> budget and background runs kept in a separate 1-host-at-a-time budget (R-R4XDT)

Current detail opening

> Beyond R-WWEPC: an automatic update takes only the automatic slot,

Proposed

> Beyond R-WWEPC: automatic checks, including replanning after sign-in, use only their own planning budget. At run
> admission an automatic update takes only the automatic run slot,

### Concern checks

R-ZM4W8 is no. No persisted format, default, snapshot, field meaning or restart behavior changes. R-3BX7G and R-6D400
are no. No component wire, stored launch or running host handoff changes. R-QMPWJ is no. Existing sessions and resumed
conversations need nothing new after upgrade. R-RDJKN and R-C5698 are no. Release site, feedback endpoint, installer,
updater and Mac bundle stay unchanged. No agent CLI or terminal output changes, new connections, credentials, trust
decisions, destructive actions or harness or provider branches.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, "Executing one plan", step 11, from
the step-6 base to tip. Apply `.agents/spec-compliance-review.md`, "Repeating a review", to all subsequent edits.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks. An unlisted rule change needing the maintainer without a covering decision blocks at step 10. Follow step 11 for
any final wording review.

## Release note

No release note now; ask during the release.
