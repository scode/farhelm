# Bound Decompressed Stream and Reject Extended Tar Headers on Bundle Unpack

Wrap GzDecoder in config_bundle::unpack() with a bounded Read adapter failing with InvalidData -> Malformed past member
caps plus framing overhead, and reject PAX/GNU extended headers.

## Goal

Execute the recorded triage outcome `## trailing-config-bundle-unpack-oom-bomb.md` (`fix code`) in `TRIAGE_OUTCOMES.md`
following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one reviewable commit,
bookmark `plan/config-bundle-unpack-oom-cap/01-bundle-unpack-oom-cap`, and draft PR on `scode/farhelm`.

`unpack()` in `crates/farhelm-helm/src/store/config_bundle.rs` feeds `GzDecoder` directly to `tar::Archive` without
bounding total decompressed bytes, letting a crafted `.tar.gz` under 64 MiB trigger unbounded `read_to_end` allocations
inside `tar 0.4.46` on PAX/GNU extended headers. Wrap `GzDecoder` in a small bounded `Read` adapter returning
`io::ErrorKind::InvalidData` (not `Read::take`, which returns silent EOF) above
`MAX_MANIFEST_BYTES + MAX_DATABASE_BYTES + 16 KiB`, reject PAX/GNU extended headers, and add a unit test.

### Acceptance criteria

- Wrap `GzDecoder` in `unpack()` (`crates/farhelm-helm/src/store/config_bundle.rs`) with a ~10-line bounded `Read`
  adapter returning `io::Error::new(io::ErrorKind::InvalidData, ...)` (mapped to `ConfigBundleError::Malformed`) once
  total decompressed bytes exceed `MAX_MANIFEST_BYTES + MAX_DATABASE_BYTES + 16 * 1024` (do NOT use
  `std::io::Read::take`, whose silent EOF `tar::Archive` can treat as clean end-of-archive).
- Reject tar entries carrying PAX or GNU extended headers, GNU long-name and long-link headers included, with fixed
  `ConfigBundleError::Malformed` sentences omitting bundle values and decoder diagnostics (`R-TD045`). Read the entries
  in raw mode (`.raw(true)` on what `archive.entries()` returns), so that each extended header arrives as an entry of
  its own and the existing regular-file check refuses it. `entry.pax_extensions()` isn't enough: it reports PAX headers
  only, and outside raw mode `tar 0.4.46` consumes GNU long-name and long-link headers itself and yields only the member
  after them (2026-12-22, second planning page).
- Add a unit test in `crates/farhelm-helm/src/store/config_bundle.rs` with a crafted compressed PAX/GNU longname bomb
  confirming fast refusal without unbounded allocation.
- Add cases to `hostile_archives_and_databases_are_refused`: an otherwise valid bundle with one **small** GNU long-name
  header, and one with a small PAX header, each refused as "this configuration file holds something other than plain
  files". The headers must be small, so that only the header check can refuse them, not the size limit. The other way
  round, raw mode refuses a bomb at its header before the size limit applies, so test the bounded `Read` adapter on its
  own too, with a small limit: input at the limit reads through, and one byte more returns `InvalidData` (2026-12-22,
  second planning page).
- Remove `review_feedback_queue/trailing-config-bundle-unpack-oom-bomb.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-config-bundle-unpack-oom-bomb.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

- **Size gate (`TRIAGE_OUTCOMES.md`):** If the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines, block per
  `plans/.agents/executing.md`, "Executing one plan", step 10. The lines for the GNU header check, its two test cases
  and the adapter's own test don't count towards the gate: the maintainer asked on 2026-12-22 that plans be gated by
  unexpected complexity, not by a line count.

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-config-bundle-unpack-oom-bomb.md` (`fix code`, clearly-settled rule, ~100-line size gate).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.
- **Second planning page (2026-12-22):** The maintainer agreed to correct this plan so that its header check also sees
  GNU long-name headers, and accepted that a configuration file repacked with an ordinary archive tool can be refused.

### Binding repository constraints

- `crates/farhelm-helm/src/store/CONTRACT.md` (`R-XQSR9`), `CONTRACT/security.md` (`R-GTD84`), `CONTRACT/global.md`
  (`R-569FE`, `R-BN9KY`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Use a ~10-line custom `Read` adapter returning `InvalidData` rather than `std::io::Read::take` (verified in planning
  review).

## Implementation outline

Add a small bounded `Read` wrapper around `GzDecoder` and reject PAX/GNU extended headers in `unpack()`
(`crates/farhelm-helm/src/store/config_bundle.rs`), plus a bomb regression test.

### Planned paths

- `crates/farhelm-helm/src/store/config_bundle.rs`

### Planned PR

1. **`plan/config-bundle-unpack-oom-cap/01-bundle-unpack-oom-cap`** — implements
   `## trailing-config-bundle-unpack-oom-bomb.md` (`fix code`), including any listed spec/manifest/history updates,
   regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog
   fragment (if required).

### Validation

- Run targeted config-bundle tests in `farhelm-helm` via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/config-bundle-unpack-oom-cap` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/config-bundle-unpack-oom-cap/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-config-bundle-unpack-oom-cap-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/config-bundle-unpack-oom-cap` record directory). Watch
the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/config-bundle-unpack-oom-cap/01-bundle-unpack-oom-cap`. Keep the PR a
draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/config-bundle-unpack-oom-cap` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/config-bundle-unpack-oom-cap`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/config-bundle-unpack-oom-cap/01-bundle-unpack-oom-cap` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-helm/src/store/config_bundle.rs
```

### Must honor

- `R-XQSR9` (`store/CONTRACT.md`), `R-GTD84` (`CONTRACT/security.md`), `R-5CAC5`
  (`CONTRACT/durability-and-upgrades.md`): Untrusted bundle unpack stays strictly bounded with fixed, diagnostic-free
  refusal text (`R-TD045`).
- `R-YDKKK` (`store/CONTRACT.md`), `R-CC2S1` (`CONTRACT/durability-and-upgrades.md`): every bundle Farhelm exports stays
  importable by the same version.

### Must change

None.

### Concern answers

- Root triggers: `R-ZM4W8` **Yes** (import now refuses a bundle whose archive has PAX or GNU headers, which it accepts
  today; Farhelm's own exports never have them; opened `store/CONTRACT.md`, `farhelm-supervisor/src/store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`, `CONTRACT/settings-and-preferences.md`); `R-3BX7G`, `R-6D400`, `R-RDJKN`,
  `R-QMPWJ`, `R-C5698` **No**.
- Path-independent checklist: persisted file format **Yes** (as above); trust/destructive action **Yes** (hardens
  untrusted bundle decompression boundary; opened `CONTRACT/security.md`, `store/CONTRACT.md`); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
