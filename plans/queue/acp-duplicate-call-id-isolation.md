# Key ACP Tool-Call Actions by Resolved CallRef Index

Key call_action, note_report, keep_action, and on_request's unshowable check by resolved CallRef index so duplicate
call.id entries from adopted/older checkpoints stay isolated.

## Goal

Execute the recorded triage outcome `## trailing-acp-adopted-call-id-collision.md` (`fix code`) in `TRIAGE_OUTCOMES.md`
following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one reviewable commit,
bookmark `plan/acp-duplicate-call-id-isolation/01-acp-key-by-call-index`, and draft PR on `scode/farhelm`.

`AcpDriver` currently scans `self.state.calls` by stream `id` inside `call_action`, `note_report`, `keep_action`, and
`on_request`'s `unshowable` check, letting a format 1/2 adopted call colliding on `c0000000000000000-0` (or duplicate
`call.id` entries in format 3–6 checkpoints) borrow another call's benign `CallAction` and bypass the 256 KiB / 512 KiB
action budget. Key those lookups by the resolved `usize` index into `self.state.calls` while keeping duplicate `call.id`
accepted on format 3–6 restore (`R-AE47K`).

### Acceptance criteria

- Key `call_action`, `note_report`, `keep_action` (summing `others` over all entries except the target index), and
  `on_request`'s `unshowable` check in `crates/farhelm-supervisor/src/direct_agent/acp.rs` by the resolved `usize` index
  into `self.state.calls` rather than scanning by `call.id`.
- Do NOT reject duplicate `call.id` on format 3–6 restore (`R-AE47K`).
- Add unit tests in `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs` covering both format 1/2 `open_tools`
  collision with `c0000000000000000-0` and duplicate-`id` format 3–6 checkpoint restore (including cancellation and
  `others` byte-budget accounting).
- Remove `review_feedback_queue/trailing-acp-adopted-call-id-collision.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-acp-adopted-call-id-collision.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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
  `plans/.agents/executing.md`, "Executing one plan", step 10.

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-acp-adopted-call-id-collision.md` (`fix code`, clearly-settled rule, ~100-line size gate).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`, `R-HADPJ`, `R-2G0T3`) &
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-5B6V2`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Use resolved `usize` index into `self.state.calls` directly; no checkpoint format changes or extra maps.

## Implementation outline

Switch `call_action`, `note_report`, `keep_action`, and `on_request`'s `unshowable` lookup in
`crates/farhelm-supervisor/src/direct_agent/acp.rs` from stream `id` scans to resolved `usize` index, and add unit tests
in `acp/tests.rs`.

### Planned paths

- `crates/farhelm-supervisor/src/direct_agent/acp.rs`
- `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`

### Planned PR

1. **`plan/acp-duplicate-call-id-isolation/01-acp-key-by-call-index`** — implements
   `## trailing-acp-adopted-call-id-collision.md` (`fix code`), including any listed spec/manifest/history updates,
   regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog
   fragment (if required).

### Validation

- Run targeted tests in `farhelm-supervisor` (`direct_agent::acp::tests`) via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/acp-duplicate-call-id-isolation` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/acp-duplicate-call-id-isolation/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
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
`farhelm-plan-acp-duplicate-call-id-isolation-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files" — never inside the `plan/acp-duplicate-call-id-isolation` record directory).
Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the
executing session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second
interval with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor
pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run
`watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal`
requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/acp-duplicate-call-id-isolation/01-acp-key-by-call-index`. Keep the PR a
draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/acp-duplicate-call-id-isolation` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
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

Record consequential implementation choices in `plan/acp-duplicate-call-id-isolation`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/acp-duplicate-call-id-isolation/01-acp-key-by-call-index` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp.rs
```

### Must honor

- `R-AE47K`, `R-HADPJ` (`direct_agent/CONTRACT.md`): Keep format 1–6 checkpoints readable (duplicate `call.id`
  accepted); adopted format 1/2 calls keep no action and cancel permission requests until updated whole.
- `R-2G0T3` (`direct_agent/CONTRACT.md`): Enforce 256 KiB / 512 KiB action budget across all other indices and isolate
  `action` / `unshowable` per `CallRef`.
- `R-5B6V2` (`farhelm-proto/src/direct_agent/CONTRACT.md`): Preserve pre-format-3 adoption exception.

### Must change

None.

### Concern answers

- Root triggers: `R-6D400`, `R-ZM4W8`, `R-QMPWJ` **Yes** (fixes runtime lookup over adopted format 1–6 checkpoints
  without changing format; opened `direct_agent/CONTRACT.md`, `agent-host/CONTRACT.md`, `SHARED/running-sessions.md`);
  `R-3BX7G`, `R-RDJKN`, `R-C5698` **No**.
- Path-independent checklist: restart/adoption compatibility **Yes** (format 1–6 checkpoints stay readable and safer);
  all others **No**.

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

## Decisions

### 2026-12-22: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-22 (claim b4cd2a).
>
> ### The question
>
> The fix for this plan is finished, but it is about 250 changed lines, and the plan says to stop and ask when it passes
> about 100. Is it all right to land it at that size?
>
> The fix is in a draft PR ([#5958](https://github.com/scode/farhelm/pull/5958/changes)). All 305 tests of this part of
> Farhelm pass with it, the two new tests fail without it, and both reviews the plan requires found nothing to fix.
>
> ### What the fix is for
>
> In an Antigravity (ACP) session, the agent asks for approval before it runs something, and Farhelm shows what it wants
> to do beside **Allow**. When Farhelm doesn't know the details of what is being asked about, it must turn the request
> down instead of showing it.
>
> There was a case where it showed the wrong details. A session could be left running by an early v0.47.0 prerelease and
> picked up by a newer version. Farhelm gives each running command an internal name. If the agent in such a session had
> already used that same name for one of its own commands, a request about that command showed the details of a
> different, newer one. You could then allow something you never saw. It takes an unusual coincidence, or an agent doing
> it on purpose. No stable release left sessions in that state.
>
> The same mistake let a tampered saved session go past the limit on how much detail Farhelm keeps for running commands,
> which costs memory and has no other effect.
>
> Triage recorded this as a code fix without asking you, because the rules already say what should happen (R-2G0T3,
> R-AE47K). Because you weren't asked, the plan has to check with you if the change grows past about 100 lines, in case
> it turns out to be more than a small fix.
>
> ### What was built
>
> Farhelm now keeps track of each command by its own entry, not by a name two commands can share. Nothing else about
> approvals changes, no rule changes its meaning, and sessions already running can still be picked up.
>
> The count is 153 lines added and 96 removed:
>
> - About 90 of the added lines are two new tests and the comments explaining them. The triage record asked for both.
> - Most of the removed lines are the old lookups by name. The code itself ends up about 35 lines shorter.
>
> Nothing turned out more complicated than the plan expected, and it adds no new mechanism.
>
> ### Options
>
> 1. **Land it as it is (recommended).** The size comes from the tests and from deleting the old lookups, not from extra
>    scope.
> 2. **Shrink it.** Leaving some functions as they were and cutting the tests' comments would save some lines. It would
>    still be over 100, and it would leave the shared name in places where the same mistake could come back.
> 3. **Split it in two**, with the tests in a second PR. The first PR would still be about 160 changed lines, over the
>    limit, and it would land without its tests. The total would be the same.
>
> If the answer is to land it, nothing is left to build. The next step is the delivery report.

The maintainer's answer:

The landing monitor answered this on the maintainer's behalf (`plans/.agents/landing.md`, "Answering blocks").

Land the fix at its current size of about 250 changed lines (option 1). The limit of about 100 lines was there to catch
a fix that turns out to be more than a small one, and this one isn't: it adds no mechanism, the code itself gets
shorter, and most of the added lines are the two tests that triage asked for. Shrinking or splitting it would leave the
same total or a weaker fix.

Nothing is left to build. Write the delivery report and deliver.

If the maintainer later sees this differently, that is a follow-up, not a reason to stop the plan.
