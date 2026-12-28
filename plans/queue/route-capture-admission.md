# Expose conversation report admission rules to agent checks

## Settled request

- **Expose conversation report admission rules to agent checks.** Move R-BT97N, R-3ZMF0 and R-E88T9 intact into the
  capture contract. Verify routing to core and its vendor checks with one definition each. From plan
  `rules-reach-their-code`.

## Implementation and acceptance

Under `crates/farhelm-supervisor/src/service/`, move the three rules below from capture internals into the capture
contract. Core and its vendor checks already depend on capture. Correct the five-step pointers in
`capture/INTERNALS.md`, `core/CONTRACT.md` and `core/vendor/INTERNALS.md`. In the vendor introduction distinguish the
admission steps now in the capture contract from default attribution and Claude and Antigravity rules still in capture
internals. Preserve unrelated pointers whatever their current destinations. Keep the interleaved refresh and Restart
rules private. Leave admission, tests, harness dispatch and manifests alone.

Run `scripts/spec-for --index` separately on `crates/farhelm-supervisor/src/service/core.rs` and each admission
implementation under `crates/farhelm-supervisor/src/service/core/vendor/` (including `codex.rs` and `positional.rs`).
Require all three IDs under the capture contract each time. Check capture itself with `--summaries`. Compare each moved
block with its base, check history and live citations, require one summary and detail per ID, and run
`python3 -B scripts/spec-for check`. No retirement, wider budget or runtime change.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/route-capture-admission` with `cargo xtask records path plan/route-capture-admission` and invoke
`agent-resumeable` on the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all and
reconcile with the current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's `notes/`.
Follow `plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-route-capture-admission-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile prior monitors from the log. Verify alert, exit and stale delivery on throwaway files at five seconds.
Arm the observer before the sampler (Codex wake-on-exit or Claude Code Monitors, logged background fallback for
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
on that base through delivery. Use `plan/route-capture-admission/<nn>-<short-name>`. Restructure even earlier runs' PRs
to fold corrections into their owners. Verify the claim with `queue status` and push records before every bookmark push
per step 9. Keep PRs drafts. Never mark ready or merge.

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

- R-BT97N, R-3ZMF0 and R-E88T9 keep their full meaning across the move.
- R-NNE7T and R-JX26X keep report and refresh claims distinct from lifecycle work.
- R-SV9JJ and R-QV0F7 keep refresh and Restart fences.
- R-8XGJP and R-KT7XW keep admission outcomes and per-kind checks intact.
- R-BD3SZ, R-T2GB1, R-TN3Y6 and R-NVQND preserve anchored file admission independent of hook exit.
- R-ARM0G, R-HT2Y6, R-WY4BR, R-RVEBF and R-VFKDN keep the write and correction atomic.
- R-H4XZZ, R-A01NM, R-1Q22S, R-G1VV8 and R-4D6R9 retain identity proof boundaries.
- R-F4K1G, R-KX083 and R-EZETZ distinguish capture rejection from a mismatch notice.
- R-48XTJ, R-765KA, R-STXSN and R-DCCV6 keep dispatch, exceptions, product precedence and the fault model.
- R-ZWC3B, R-5JY58, R-J5WYD, R-AZTQ6 and R-8FZZA retain Grok and custom-agent checks.
- R-X4A5H and R-BJG3D keep per-kind proofs and Grok readiness checks.

### Must change

Move these rules intact from `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` to
`crates/farhelm-supervisor/src/service/capture/CONTRACT.md` in this PR. The TODO settles the new homes. For each ID the
current and proposed text is identical, quoted once below (summary followed by detail and enforcement). Keep the
original headings too.

#### R-BT97N

```text
Report admission runs five ordered steps: cheap gating, the capture claim plus reload, chain proofs, one atomic compare-and-swap commit, then the mirror (list in detail).

1. Cheap envelope, kind and generation gating with no vendor I/O: the report file's discriminator check re-applied
   against the fenced resolution, plus raw event, source and agent-identity validation before diagnostic sanitation.
2. The capture claim (one shared session-keyed `capture_locks` registry for report admission and readiness refresh,
   never the lifecycle claim; R-E88T9) and a reload comparing kind, generation and the complete prior binding.
3. The mutation-free runtime and vendor-root proofs over the recorded chain. Evidence recorded when the report was made
   cannot change during verification, so there is no repeat walk.
4. The atomic generation-plus-complete-binding compare-and-swap committing identity, locator, provenance, source and the
   readiness reset, and for pinned kinds the replacement pin and any correction notification, together, with the exact
   prior pin as an additional fence.
5. The mirror of only the committed result into the matching current-generation entry under the same claim.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::admitting_a_proven_binding_commits_version_atomically_with_cas, review
```

#### R-3ZMF0

```text
A report rejected at any step before the write changes nothing durable, in memory, pending or offered.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_preserves_all_state_on_evidence_validation_and_write_failures,
test:crates/farhelm-supervisor/src/service/core.rs::a_codex_report_without_an_owned_host_changes_nothing
```

#### R-E88T9

```text
The report capture claim has no time limit; a slow wait is only logged.

Why: every operation under the claim is local and no hook waits on it.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::claude_report_survives_the_former_claim_deadline,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_survives_the_former_claim_deadline
```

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

No release note needed.
